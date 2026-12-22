//! Differential tests for the 40 `PathSmoother` functions of batch `unplaced-a-011`
//! (`engine_typed::pathing::unplaced_a_011`).

#[path = "../gamebryo/configure.rs"]
mod configure;
use configure::Configure;

#[path = "../bs_test_support/unplaced.rs"]
mod support;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::{
    ai, animation, cell_refs, dispatch, draw_f, extra_data, forms,
    pathing::{self, unplaced_a_011},
    scene, scripts,
};
use std::cell::Cell;
use std::rc::Rc;
use support::{alloc_filled, CallCount};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

const START_LOCATION: u32 = 0x08;
const GOAL_LOCATION: u32 = 0x14;
const TRIANGLES: u32 = 0x20;
const EDGES: u32 = 0x24;
const SOLUTION: u32 = 0x28;
const SMOOTHING_RADIUS: u32 = 0x2c;
const LEFT_VERTS: u32 = 0x40;
const RIGHT_VERTS: u32 = 0x54;
const LEFT_EDGES: u32 = 0x68;
const RIGHT_EDGES: u32 = 0x7c;
const PATH_EDGES: u32 = 0x90;
const STRAIGHTENED_PATH: u32 = 0xa4;

const DOUBLE_ZERO: u32 = 0x0101_2060;
const ANGLE_OFFSET: u32 = 0x0101_ff40;
const ANGLE_FACTOR: u32 = 0x0101_1588;
const STRAIGHT_LIMIT: u32 = 0x0102_17d8;
const RADIUS_FACTOR: u32 = 0x0101_6ff0;
const BEND_LIMIT: u32 = 0x0101_8a90;
const MIDPOINT_FACTOR: u32 = 0x0101_6248;
const SPREAD_FACTOR: u32 = 0x0101_3ea4;
const INSERT_PUSH_FACTOR: u32 = 0x0101_e2bc;
const NEAR_FACTOR: u32 = 0x0106_682c;
const TRIANGLE_TOLERANCE: u32 = 0x0106_b158;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const PROBE_OFFSET: u32 = 0x011a_946c;
const SIDE_AXIS: u32 = 0x011a_9484;
const ZERO_POINT: u32 = 0x011f_426c;

/// Fractional asymmetric vertices used for edge endpoint lookup (`(first << 4) | second`).
const POINTS: [[f32; 3]; 8] = [
    [-1.375, 0.125, -0.25],
    [0.125, 1.375, 0.375],
    [-0.125, -1.625, -0.125],
    [1.375, -1.125, 0.625],
    [1.625, 1.25, -0.375],
    [3.375, -0.375, 1.125],
    [2.125, 1.875, 0.25],
    [2.375, -1.75, -0.5],
];

fn get_pt(e: &Engine, at: u32) -> [f32; 3] {
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}

fn set_pt(e: &mut Engine, at: u32, p: [f32; 3]) {
    e.mem.set_f32(at, p[0]);
    e.mem.set_f32(at + 4, p[1]);
    e.mem.set_f32(at + 8, p[2]);
}

fn make_pt(e: &mut Engine, p: [f32; 3]) -> u32 {
    let at = alloc_filled(e, 0xc);
    set_pt(e, at, p);
    at
}

fn make_word_array(e: &mut Engine, at: u32) {
    let buf = alloc_filled(e, 4 * 64);
    e.mem.set_u32(at + 4, buf);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0xc, 64);
}

fn push_fixture_word(e: &mut Engine, array: u32, value: u32) {
    let count = e.mem.u32(array + 8);
    let buf = e.mem.u32(array + 4);
    e.mem.set_u32(buf + 4 * count, value);
    e.mem.set_u32(array + 8, count + 1);
}

fn read_words(e: &Engine, array: u32) -> Vec<u32> {
    let count = e.mem.u32(array + 8);
    let buf = e.mem.u32(array + 4);
    (0..count).map(|i| e.mem.u32(buf + 4 * i)).collect()
}

fn add_search_rec(e: &mut Engine, this: u32, field: u32, mesh: u32, tri: u16, word: u32) {
    let array = e.mem.u32(this + field);
    let count = e.mem.u32(array + 8);
    let stride = if field == TRIANGLES { 0x14 } else { 0xc };
    let rec = e.mem.u32(array + 4) + stride * count;
    e.mem.set_u32(rec, mesh);
    e.mem.set_u16(rec + 4, tri);
    e.mem.set_u32(rec + 8, word);
    e.mem.set_u32(array + 8, count + 1);
}

fn init_smoother_world(e: &mut Engine) {
    e.map(0x0101_0000, 0x0002_0000);
    e.map(0x0106_0000, 0x0001_0000);
    setup_small_alloc_world(e, true);
    e.map(0x011a_9000, 0x1000);
    e.map(0x011c_1000, 0x1000);
    crate::angle_tables::install(e);
    e.map(0x011f_4000, 0x1000);

    e.set_global::<f64>(DOUBLE_ZERO, 0.0);
    e.set_global::<f64>(0x0101_7cf8, f64::from(1.0e-6f32));
    e.set_global::<f64>(ANGLE_OFFSET, f64::from_bits(0x4009_21fb_6000_0000));
    e.set_global::<f64>(ANGLE_FACTOR, 0.5);
    e.set_global::<f64>(STRAIGHT_LIMIT, f64::from_bits(0x3fe9_9999_a000_0000));
    e.set_global::<f64>(RADIUS_FACTOR, 1.5);
    e.set_global::<f64>(BEND_LIMIT, f64::from_bits(0x3fc9_9999_a000_0000));
    e.mem.set_u32(MIDPOINT_FACTOR, 0.5f32.to_bits());
    e.mem.set_u32(SPREAD_FACTOR, 0x3c23_d70a);
    e.mem.set_u32(INSERT_PUSH_FACTOR, 0x3dcc_cccd);
    e.mem.set_u32(NEAR_FACTOR, 0x3f7d_70a4);
    e.mem.set_u32(TRIANGLE_TOLERANCE, 180.0f32.to_bits());
    set_pt(e, SIDE_AXIS, [0.0, 0.0, 1.0]);
    set_pt(e, PROBE_OFFSET, [1.0, 0.0, 0.0]);
    set_pt(e, ZERO_POINT, [0.0, 0.0, 0.0]);

    e.register_double(0x006f_25d0, |_, _| Ret::default());
    e.register_double(0x007c_b2e0, |e, a| {
        let val = e.mem.u32(a[1]);
        push_fixture_word(e, a[0], val);
        (e.mem.u32(a[0] + 8) - 1).into_ret()
    });
    e.register_double(0x006f_23d0, |e, a| {
        let val = e.mem.u32(a[2]);
        let buf = e.mem.u32(a[0] + 4);
        let count = e.mem.u32(a[0] + 8);
        let mut i = count;
        while i > a[1] {
            let moved = e.mem.u32(buf + 4 * (i - 1));
            e.mem.set_u32(buf + 4 * i, moved);
            i -= 1;
        }
        e.mem.set_u32(buf + 4 * a[1], val);
        e.mem.set_u32(a[0] + 8, count + 1);
        Ret::default()
    });
    e.register_double(0x006f_2290, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register_double(0x0084_b5c0, |_, _| Ret::default());
    e.register_double(0x0084_54f0, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        Ret::default()
    });

    // NavMesh & handle doubles.
    e.register_double(0x0068_efb0, |_, a| (a[0].wrapping_add(0x1000)).into_ret());
    e.register_double(0x0068_f0c0, |e, a| {
        let f = ((a[2] >> 4) & 7) as usize;
        let s = (a[2] & 7) as usize;
        set_pt(e, a[3], POINTS[f]);
        set_pt(e, a[4], POINTS[s]);
        true.into_ret()
    });
    e.register_double(0x0069_71e0, |e, a| {
        let tri = a[2] & 3;
        let n = match tri {
            0 => [0.0, 0.0, 1.0],
            1 => [0.125, -0.0625, 0.9901475],
            2 => [-0.1875, 0.125, 0.9742786],
            _ => [0.0625, 0.1875, 0.9802685],
        };
        set_pt(e, a[1], n);
        a[1].into_ret()
    });
    e.register_double(0x0055_82f0, |_, a| (a[1] + 0x7000).into_ret());
    e.register_double(0x0068_f200, |_, a| ((a[1] & 1) == 0).into_ret());
    // A location's position starts after its vtable. Current nodes embed a location at +4.
    for address in [0x006d_cf20, 0x006d_cee0] {
        e.register_double(address, |e, a| {
            let pt = get_pt(e, a[1]);
            set_pt(e, a[0] + 4, pt);
            if let Some(&world) = a.get(3) {
                e.mem.set_u32(a[0] + 0x18, a[2]);
                e.mem.set_u32(a[0] + 0x1c, world);
            } else {
                e.mem.set_u32(a[0] + 0x10, a[2]);
            }
            a[0].into_ret()
        });
    }
    e.register_double(0x006d_cbb0, |e, a| {
        set_pt(e, a[0] + 4, [0.0, 0.0, 0.0]);
        a[0].into_ret()
    });
    e.register_double(0x0069_f920, |e, a| {
        let n = e.mem.u32(a[0] + 0x28);
        assert!(n < e.mem.u32(a[0] + 0x2c));
        let node = e.mem.u32(a[0] + 0x24) + 0x3c * n;
        let pt = get_pt(e, a[1] + 4);
        set_pt(e, node + 8, pt);
        e.mem.set_u32(a[0] + 0x28, n + 1);
        n.into_ret()
    });
    e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x006c_f1b0, |e, a| {
        let n = e.mem.u32(a[0] + 8);
        assert!(n < e.mem.u32(a[0] + 0xc));
        let dest = e.mem.u32(a[0] + 4) + 0x28 * n;
        let mut item = [0; 0x28];
        e.mem.read(a[1], &mut item);
        e.mem.write(dest, &item);
        e.mem.set_u32(a[0] + 8, n + 1);
        n.into_ret()
    });
    e.register_double(0x0069_0800, |_, a| (a[0] + 0x10).into_ret());
    e.register_double(0x006b_7770, |_, a| (a[0] + 0x20).into_ret());
    e.register_double(0x006d_7350, |_, _| true.into_ret());
    e.register_double(0x006d_7490, |_, _| true.into_ret());
    e.register_double(0x0057_dd70, |_, a| {
        let v = f64::from(f32::from_bits(a[0]));
        f64::from(v.tan() as f32).into_ret()
    });
    e.register_double(0x0043_90c0, |e, a| {
        (get_pt(e, a[0]) == get_pt(e, a[1])).into_ret()
    });
    e.register_double(0x0040_8840, |_, a| {
        f64::from(f32::from_bits(a[0]).abs()).into_ret()
    });
    e.register_double(0x006b_a550, |e, a| {
        let l = get_pt(e, a[1]);
        let r = get_pt(e, a[2]);
        set_pt(
            e,
            a[0],
            [
                (l[0] + r[0]) * 0.5,
                (l[1] + r[1]) * 0.5,
                (l[2] + r[2]) * 0.5,
            ],
        );
        a[0].into_ret()
    });
    e.register_double(0x0069_6540, |_, _| false.into_ret());
}

fn make_smoother(e: &mut Engine) -> u32 {
    let this = alloc_filled(e, 0xc0);
    e.mem.set_u32(this, 0);
    let request = alloc_filled(e, 0xa0);
    e.mem.set_u32(this + 4, request);
    e.mem.set_f32(request + 0x68, 0.375);
    e.mem.set_f32(request + 0x88, 0.25);
    e.mem.set_u32(request + 0x94, 0);
    set_pt(e, this + START_LOCATION, POINTS[0]);
    set_pt(e, this + GOAL_LOCATION, POINTS[5]);
    for off in [LEFT_VERTS, RIGHT_VERTS, LEFT_EDGES, RIGHT_EDGES, PATH_EDGES] {
        make_word_array(e, this + off);
    }
    for field in [TRIANGLES, EDGES] {
        let arr = alloc_filled(e, 0x10);
        let buf = alloc_filled(e, 0x14 * 16);
        e.mem.set_u32(arr + 4, buf);
        e.mem.set_u32(arr + 8, 0);
        e.mem.set_u32(this + field, arr);
    }
    let locations = alloc_filled(e, 16 * 0x28);
    e.mem.set_u32(this + STRAIGHTENED_PATH + 4, locations);
    e.mem.set_u32(this + STRAIGHTENED_PATH + 8, 0);
    e.mem.set_u32(this + STRAIGHTENED_PATH + 0xc, 16);
    let solution = alloc_filled(e, 0x44);
    let nodes = alloc_filled(e, 16 * 0x3c);
    e.mem.set_u32(solution + 0x24, nodes);
    e.mem.set_u32(solution + 0x28, 0);
    e.mem.set_u32(solution + 0x2c, 16);
    e.mem.set_u32(this + SOLUTION, solution);
    e.mem.set_f32(this + SMOOTHING_RADIUS, 0.375);
    this
}

/// Builds a 3-edge corridor on `this` directly in memory (with shrunk locations initialized).
fn build_corridor_fixture(e: &mut Engine, this: u32) {
    let make_vert = |e: &mut Engine, loc: [f32; 3], shrunk: [f32; 3], tri: u16| -> u32 {
        let v = alloc_filled(e, 0x40);
        set_pt(e, v, loc);
        set_pt(e, v + 0xc, shrunk);
        set_pt(
            e,
            v + 0x18,
            [shrunk[0] - loc[0], shrunk[1] - loc[1], shrunk[2] - loc[2]],
        );
        e.mem.set_u32(v + 0x24, 0x1200);
        e.mem.set_u16(v + 0x28, tri);
        make_word_array(e, v + 0x2c);
        v
    };
    let make_bounds = |e: &mut Engine, s: u32, end: u32, open: u8, idx: u32| -> u32 {
        let b = alloc_filled(e, 0x1c);
        e.mem.set_u32(b, s);
        e.mem.set_u32(b + 4, end);
        e.mem.set_u32(b + 8, 0x1200);
        e.mem.set_u16(b + 0xc, idx as u16);
        e.mem.set_u32(b + 0x10, 1);
        e.mem.set_u8(b + 0x14, open);
        e.mem.set_u32(b + 0x18, idx);
        b
    };
    let make_path = |e: &mut Engine,
                     lv: u32,
                     rv: u32,
                     pl: u32,
                     pr: u32,
                     idx: u32,
                     tri: u16,
                     delta: f32|
     -> u32 {
        let p = alloc_filled(e, 0x58);
        e.mem.set_u32(p, lv);
        e.mem.set_u32(p + 4, rv);
        let ls = get_pt(e, lv + 0xc);
        let rs = get_pt(e, rv + 0xc);
        set_pt(e, p + 0x20, ls);
        set_pt(e, p + 0x2c, rs);
        let ctr = [
            (ls[0] + rs[0]) * 0.5,
            (ls[1] + rs[1]) * 0.5,
            (ls[2] + rs[2]) * 0.5,
        ];
        set_pt(e, p + 8, ctr);
        set_pt(e, p + 0x14, ctr);
        e.mem.set_f32(p + 0x38, delta);
        e.mem.set_u32(p + 0x3c, 0x1200);
        e.mem.set_u16(p + 0x40, tri);
        e.mem.set_u32(p + 0x44, idx);
        e.mem.set_u32(p + 0x48, idx);
        e.mem.set_u32(p + 0x4c, pl);
        e.mem.set_u32(p + 0x50, pr);
        e.mem.set_u32(p + 0x54, 0);
        push_fixture_word(e, lv + 0x2c, p);
        push_fixture_word(e, rv + 0x2c, p);
        p
    };

    for (word, tri) in [(0x12u32, 1u16), (0x13, 2), (0x43, 3)] {
        add_search_rec(e, this, EDGES, 0x200, tri, word);
    }
    for tri in 0..4u16 {
        add_search_rec(e, this, TRIANGLES, 0x300, tri, 0);
    }

    let v_start = make_vert(e, POINTS[0], POINTS[0], 0);
    let vl1 = make_vert(e, POINTS[1], [0.25, 1.0, 0.375], 1);
    let vl2 = make_vert(e, POINTS[4], [1.5, 0.875, -0.375], 3);
    let vr1 = make_vert(e, POINTS[2], [0.0, -1.25, -0.125], 1);
    let vr2 = make_vert(e, POINTS[3], [1.25, -0.75, 0.625], 2);
    let v_goal = make_vert(e, POINTS[5], POINTS[5], 3);

    for v in [v_start, vl1, vl2, v_goal] {
        push_fixture_word(e, this + LEFT_VERTS, v);
    }
    for v in [v_start, vr1, vr2, v_goal] {
        push_fixture_word(e, this + RIGHT_VERTS, v);
    }

    let lb0 = make_bounds(e, v_start, vl1, 1, 0);
    let lb1 = make_bounds(e, vl1, vl2, 0, 1);
    let lb2 = make_bounds(e, vl2, v_goal, 1, 2);
    for b in [lb0, lb1, lb2] {
        push_fixture_word(e, this + LEFT_EDGES, b);
    }

    let rb0 = make_bounds(e, v_start, vr1, 1, 0);
    let rb1 = make_bounds(e, vr1, vr2, 1, 1);
    let rb2 = make_bounds(e, vr2, v_goal, 1, 2);
    for b in [rb0, rb1, rb2] {
        push_fixture_word(e, this + RIGHT_EDGES, b);
    }

    let p0 = make_path(e, vl1, vr1, lb0, rb0, 0, 1, 0.9125);
    let p1 = make_path(e, vl1, vr2, lb0, rb1, 1, 2, 0.84375);
    let p2 = make_path(e, vl2, vr2, lb1, rb1, 2, 3, 0.78125);
    for p in [p0, p1, p2] {
        push_fixture_word(e, this + PATH_EDGES, p);
    }
}

fn with_all_smoother_families(d: Diff) -> Diff {
    d.control_words(ROUNDING_BY_THREAD)
        .translation_calls_plainly(&[0x0040_19d0, 0x006e_8f80])
        // The CRT square root performs the finite load and root in place.
        .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
        .family(&engine_typed::crt::CRT)
        .family_with_doubles(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&animation::ANIMATION)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&draw_f::DRAW_F)
        .family_with_doubles(&extra_data::EXTRA_DATA)
        .family_with_doubles(&forms::FORMS)
        .family_with_doubles(&scene::SCENE)
        .family_with_doubles(&scripts::SCRIPTS)
}

fn setup_small_alloc_world(e: &mut Engine, allow_alloc: bool) {
    e.map(0x010a_2000, 0x1000);
    e.set_global::<u32>(SCRAP_ALIGNMENT, 4);
    e.register_double(0x00aa_54a0, move |e, a| {
        if allow_alloc {
            alloc_filled(e, a[1].max(4)).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register_double(0x006f_2510, |e, a| {
        make_word_array(e, a[0]);
        a[0].into_ret()
    });
    e.register_double(0x0062_40d0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        a[0].into_ret()
    });
}

#[test]
fn smoother_small_helpers_and_allocators() {
    Diff::new(entry!(
        0x006e_d510,
        unplaced_a_011::unique_vert_destruct(Ptr)
    ))
    .family(&pathing::PATHING)
    .family_with_doubles(&ai::AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        e.register_double(0x006f_25d0, |_, _| Ret::default());
        vec![alloc_filled(e, 0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_2270,
        unplaced_a_011::array_last_element(Ptr) -> u32
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 3, 7])])
    .setup(|e, c| {
        let arr = alloc_filled(e, 0x10);
        make_word_array(e, arr);
        e.mem.set_u32(arr + 8, c.word(0));
        vec![arr]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_dc40,
        unplaced_a_011::alloc_unique_vert(Ptr) -> u32
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_small_alloc_world(e, c.word(0) != 0);
        vec![make_smoother(e)]
    })
    .goes_by_address(&[0x006f_2510])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_dce0,
        unplaced_a_011::unique_vert_construct(Ptr, u32) -> Ptr
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, c| {
        setup_small_alloc_world(e, true);
        vec![alloc_filled(e, 0x40), c.word(0)]
    })
    .goes_by_address(&[0x006f_2510])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_dfc0,
        unplaced_a_011::alloc_bounds_edge(Ptr) -> u32
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_small_alloc_world(e, c.word(0) != 0);
        vec![make_smoother(e)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_e050,
        unplaced_a_011::bounds_edge_construct(Ptr) -> Ptr
    ))
    .family(&pathing::PATHING)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        setup_small_alloc_world(e, true);
        vec![alloc_filled(e, 0x1c)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_e070,
        unplaced_a_011::alloc_path_edge(Ptr) -> u32
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_small_alloc_world(e, c.word(0) != 0);
        vec![make_smoother(e)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_e100,
        unplaced_a_011::path_edge_construct(Ptr) -> Ptr
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        setup_small_alloc_world(e, true);
        vec![alloc_filled(e, 0x58)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_fd50,
        unplaced_a_011::bad_edge_record_construct(Ptr) -> Ptr
    ))
    .family(&pathing::PATHING)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        setup_small_alloc_world(e, true);
        vec![alloc_filled(e, 0x24)]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_solution_appends() {
    Diff::new(entry!(
        0x006e_d7a0,
        unplaced_a_011::append_location_to_solution(Ptr, u32)
    ))
    .family_with_doubles(&pathing::PATHING)
    .inputs(&[Input::Of(&[0x4444, 0x5555])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        let loc = alloc_filled(e, 0x28);
        set_pt(e, loc + 4, POINTS[2]);
        e.mem.set_u32(loc + 0x10, c.word(0));
        vec![this, loc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_d730,
        unplaced_a_011::add_point_to_solution(Ptr, u32, u32)
    ))
    .family_with_doubles(&pathing::PATHING)
    .family_with_doubles(&forms::FORMS)
    .inputs(&[Input::Of(&[0x1200, 0x1300])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        let pt = make_pt(e, [1.25, -2.375, 0.625]);
        vec![this, pt, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_corridor_building() {
    Diff::new(entry!(0x006e_dbc0, unplaced_a_011::add_start_vertex(Ptr)))
        .with(with_all_smoother_families)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            init_smoother_world(e);
            let this = make_smoother(e);
            add_search_rec(e, this, TRIANGLES, 0x300, 2, 0);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x006e_dd30,
        unplaced_a_011::add_first_edge(Ptr, u32, u32)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        add_search_rec(e, this, TRIANGLES, 0x300, 0, 0);
        add_search_rec(e, this, TRIANGLES, 0x300, 1, 0);
        add_search_rec(e, this, EDGES, 0x200, 1, 0x12);
        if c.word(0) != 0 {
            // The first accessor can replace the triangle array before the mesh read.
            let initial = e.mem.u32(this + TRIANGLES);
            let replacement = alloc_filled(e, 0x10);
            e.mem.set_u32(this + TRIANGLES, replacement);
            let data = alloc_filled(e, 0x28);
            e.mem.set_u32(replacement + 4, data);
            e.mem.set_u32(replacement + 8, 0);
            add_search_rec(e, this, TRIANGLES, 0x340, 3, 0);
            add_search_rec(e, this, TRIANGLES, 0x340, 4, 0);
            e.mem.set_u32(this + TRIANGLES, initial);
            e.register_double(0x006d_ad90, move |e, a| {
                assert_eq!(a[0], e.mem.u32(this + TRIANGLES));
                e.mem.set_u32(this + TRIANGLES, replacement);
                (e.mem.u32(a[0] + 4) + 0x14 * a[1]).into_ret()
            });
        }
        let v0 = alloc_filled(e, 0x40);
        set_pt(e, v0, POINTS[0]);
        push_fixture_word(e, this + LEFT_VERTS, v0);
        push_fixture_word(e, this + RIGHT_VERTS, v0);
        vec![this, make_pt(e, POINTS[1]), make_pt(e, POINTS[2])]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();

    let side_case = |d: Diff| {
        with_all_smoother_families(d)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                init_smoother_world(e);
                let this = make_smoother(e);
                build_corridor_fixture(e, this);
                vec![this, make_pt(e, POINTS[6]), c.word(0) + 1]
            })
    };
    Diff::new(entry!(
        0x006e_e150,
        unplaced_a_011::add_left_vertex(Ptr, u32, u32)
    ))
    .with(side_case)
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006e_e390,
        unplaced_a_011::add_right_vertex(Ptr, u32, u32)
    ))
    .with(side_case)
    .run()
    .assert_same();

    Diff::new(entry!(0x006e_e5d0, unplaced_a_011::add_goal_vertex(Ptr)))
        .with(with_all_smoother_families)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            init_smoother_world(e);
            let this = make_smoother(e);
            build_corridor_fixture(e, this);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x006e_d850,
        unplaced_a_011::build_corridor_lists(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        match c.word(0) {
            0 => {
                // First edge z <= 0, then a==left, b==right, a==right, b==left.
                for (w, t) in [(0x12u32, 1u16), (0x13, 2), (0x43, 3), (0x36, 4), (0x76, 5)] {
                    add_search_rec(e, this, EDGES, 0x200, t, w);
                }
                for t in 0..6u16 {
                    add_search_rec(e, this, TRIANGLES, 0x300, t, 0);
                }
            }
            1 => {
                // Flipped first edge so cross product z > 0.
                for (w, t) in [(0x21u32, 1u16), (0x31, 2)] {
                    add_search_rec(e, this, EDGES, 0x200, t, w);
                }
                for t in 0..3u16 {
                    add_search_rec(e, this, TRIANGLES, 0x300, t, 0);
                }
            }
            mode => {
                // Fallback GetMatchingEdge_ov3 path (both last_right == c and last_right != c).
                for (w, t) in [(0x12u32, 1u16), (0x67, 2)] {
                    add_search_rec(e, this, EDGES, 0x200, t, w);
                }
                for t in 0..3u16 {
                    add_search_rec(e, this, TRIANGLES, 0x300, t, 0);
                }
                let match_word = if mode == 2 { 0x26u32 } else { 0x62u32 };
                e.register_double(0x0068_f460, move |e, a| {
                    e.mem.set_u32(a[3], 0x200);
                    e.mem.set_u16(a[4], 1);
                    e.mem.set_u32(a[5], match_word);
                    true.into_ret()
                });
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_splits_and_inserts() {
    Diff::new(entry!(
        0x006e_ec00,
        unplaced_a_011::insert_bounds_edge(Ptr, u32, u32, u8)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let edge = alloc_filled(e, 0x1c);
        vec![this, c.word(0), edge, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_ecc0,
        unplaced_a_011::insert_path_edge(Ptr, u32, u32)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let edge = alloc_filled(e, 0x58);
        vec![this, c.word(0), edge]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_e740,
        unplaced_a_011::split_corridor_vertex(Ptr, u32, u8, Ptr, Ptr) -> u32
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        let left = u32::from(mode < 3);
        let separated = (mode % 2) == 1;
        e.register_double(0x0069_6540, move |_, _| separated.into_ret());
        let index = if mode == 2 || mode == 5 { 2 } else { 1 };
        let old_s = make_pt(e, [0.375, 0.9375, 0.125]);
        let new_s = make_pt(e, [0.625, 1.1875, -0.125]);
        vec![this, index, left, old_s, new_s]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_ed30,
        unplaced_a_011::split_bounds_edge(Ptr, u32, u8) -> u32
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        let left = u32::from(mode < 2);
        // Index 0 has v_start (empty edge list); index 1 has vl1/vr1 (non-empty edge list).
        let index = mode & 1;
        vec![this, index, left]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();
}

#[test]
fn smoother_shrinking_and_validation() {
    Diff::new(entry!(
        0x006f_0050,
        unplaced_a_011::place_open_shrunk_vertex(Ptr, Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let mode = c.word(0);
        e.register_double(0x0069_0800, |_, a| (a[0] + 0x10).into_ret());
        e.register_double(0x006b_7770, |_, a| (a[0] + 0x20).into_ret());
        let clear = mode != 0;
        e.register_double(0x006d_7350, move |e, a| {
            set_pt(e, a[2] + 4, [7.375, -2.625, 1.125]);
            clear.into_ret()
        });
        let los_count = Rc::new(Cell::new(0u32));
        e.register_double(0x006d_7490, move |_, _| {
            let n = los_count.get();
            los_count.set(n + 1);
            let ok = match mode {
                1 => false,
                2 => n == 0,
                _ => true,
            };
            ok.into_ret()
        });
        let this = make_smoother(e);
        let vert = make_pt(e, [1.125, 2.375, -0.625]);
        let shrunk = alloc_filled(e, 0xc);
        let push = make_pt(e, [0.4375, -0.3125, 0.0]);
        let prev = make_pt(e, [-0.5, 0.25, 0.0]);
        let next = make_pt(e, [2.5, -0.75, 0.0]);
        vec![this, vert, shrunk, 0x1200, 1, push, prev, next]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_f0c0,
        unplaced_a_011::shrink_vertex(Ptr, u32, f32, u8) -> u32
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        let left = u32::from(mode < 4);
        let radius = if (mode & 1) == 0 {
            0.375f32
        } else {
            0.73125f32
        };
        e.register_double(0x0069_0800, |_, a| a[0].into_ret());
        e.register_double(0x006b_7770, |_, a| a[0].into_ret());
        e.register_double(0x006d_7350, |_, _| false.into_ret());
        e.register_double(0x006d_7490, |_, _| true.into_ret());

        match mode & 3 {
            0 => {
                // Closed edges, no crossing.
                let arr = if left != 0 { LEFT_EDGES } else { RIGHT_EDGES };
                for b in read_words(e, this + arr) {
                    e.mem.set_u8(b + 0x14, 0);
                }
            }
            1 => {
                // Open edges + crossing fixup.
                let arr = if left != 0 { LEFT_EDGES } else { RIGHT_EDGES };
                for b in read_words(e, this + arr) {
                    e.mem.set_u8(b + 0x14, 1);
                }
                e.register_double(0x0069_6540, |_, _| true.into_ret());
            }
            2 => {
                // Sharp hairpin corner triggering split_corridor_vertex (`along >= 0.8` & dot product > 0).
                let verts = read_words(e, this + if left != 0 { LEFT_VERTS } else { RIGHT_VERTS });
                set_pt(e, verts[0], [-2.125, 0.0, 0.0]);
                set_pt(e, verts[1], [0.0, 0.0, 0.0]);
                set_pt(e, verts[2], [-2.0, 0.125, 0.0]);
                // Make edge_direction point along +Y / -Y so both normals dot > 0.
                let other_verts =
                    read_words(e, this + if left != 0 { RIGHT_VERTS } else { LEFT_VERTS });
                set_pt(e, other_verts[1], [0.0, -3.5, 0.0]);
            }
            _ => {
                // Degenerate zero `before` / `after` fallback at index 2 (requires index > 1 and < count - 2).
                let verts = read_words(e, this + if left != 0 { LEFT_VERTS } else { RIGHT_VERTS });
                let extra = alloc_filled(e, 0x40);
                set_pt(e, extra, [5.125, 0.375, 0.0]);
                push_fixture_word(
                    e,
                    this + if left != 0 { LEFT_VERTS } else { RIGHT_VERTS },
                    extra,
                );
                let v1 = get_pt(e, verts[1]);
                set_pt(e, verts[2], v1);
                set_pt(e, verts[3], v1);
                return vec![this, 2, radius.to_bits(), left];
            }
        }
        vec![this, 1, radius.to_bits(), left]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_ef80,
        unplaced_a_011::shrink_all_vertices(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0x3ec0_0000, 0x3f3b_3333])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        e.mem.set_u32(this + SMOOTHING_RADIUS, c.word(0));
        for arr in [LEFT_EDGES, RIGHT_EDGES] {
            for b in read_words(e, this + arr) {
                e.mem.set_u8(b + 0x14, 0);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_fd80,
        unplaced_a_011::check_bounds_edge_clearance(Ptr, u32, u32, u8) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        let seg_count = Rc::new(Cell::new(0u32));
        e.register_double(0x0069_6540, move |_, _| {
            let n = seg_count.get();
            seg_count.set(n + 1);
            match mode {
                0 => false,
                1 => n == 1,
                _ => true,
            }
            .into_ret()
        });
        let los_count = Rc::new(Cell::new(0u32));
        e.register_double(0x006d_7490, move |_, _| {
            let n = los_count.get();
            los_count.set(n + 1);
            match mode {
                2 => false,
                3 => n == 0,
                4 => n < 2,
                _ => true,
            }
            .into_ret()
        });
        let right_edges = read_words(e, this + RIGHT_EDGES);
        let left_edges = read_words(e, this + LEFT_EDGES);
        vec![this, right_edges[1], left_edges[0], 0]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_f920,
        unplaced_a_011::validate_shrunk_corridor(Ptr) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let bad_nodes = alloc_filled(e, 0x10);
        make_word_array(e, bad_nodes);
        let mode = c.word(0);
        e.mem.set_u32(this, if mode == 4 { 0 } else { bad_nodes });
        e.register_double(0x0042_fb00, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        e.register_double(0x0042_fa40, |_, _| Ret::default());
        let resolve_ok = mode != 3;
        e.register_double(0x0069_ad00, move |e, a| {
            if resolve_ok {
                e.mem.set_u32(a[1], a[0] + 0x10);
            }
            resolve_ok.into_ret()
        });
        e.register_double(0x006c_f4c0, |e, a| {
            let n = e.mem.u32(a[0] + 8);
            let mut record = [0; 12];
            e.mem.read(a[1], &mut record);
            e.mem.write(e.mem.u32(a[0] + 4) + 12 * n, &record);
            e.mem.set_u32(a[0] + 8, n + 1);
            n.into_ret()
        });
        e.register_double(0x006d_7490, |_, _| false.into_ret());
        let seg_count = Rc::new(Cell::new(0u32));
        e.register_double(0x0069_6540, move |_, _| {
            let n = seg_count.get();
            seg_count.set(n + 1);
            match mode {
                0 => false,
                1 => true,   // fails on first check (left == prev_left)
                2 => n >= 2, // passes first, fails on second (right == prev_right)
                _ => n >= 4, // passes first loop, fails on second loop crossing
            }
            .into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_edge_points_water_straighten_and_avoidance() {
    Diff::new(entry!(
        0x006f_02e0,
        unplaced_a_011::sync_path_edge_shrunk_points(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_03a0,
        unplaced_a_011::compute_path_edge_centers(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_0450,
        unplaced_a_011::compute_best_edge_points(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        // Weight sign variations.
        let weight = if (mode & 1) == 0 {
            0.3125f32
        } else {
            -0.4375f32
        };
        e.mem.set_f32(e.mem.u32(this + 4) + 0x88, weight);
        match mode {
            0 => {}
            1 => {
                // Lands on left endpoint (non-parallel).
                e.register_double(0x006b_a550, |e, a| {
                    let l = get_pt(e, a[1]);
                    set_pt(e, a[0], l);
                    a[0].into_ret()
                });
            }
            2 => {
                // Lands on right endpoint (non-parallel).
                e.register_double(0x006b_a550, |e, a| {
                    let r = get_pt(e, a[2]);
                    set_pt(e, a[0], r);
                    a[0].into_ret()
                });
            }
            _ => {
                // Lands on left endpoint and is parallel (`abs(dot) > 0.8`), hitting both distance branches.
                e.register_double(0x006b_a550, |e, a| {
                    let l = get_pt(e, a[1]);
                    set_pt(e, a[0], l);
                    a[0].into_ret()
                });
                e.register_double(0x0040_8840, |_, _| 0.9375f64.into_ret());
                let paths = read_words(e, this + PATH_EDGES);
                if mode == 3 {
                    set_pt(e, paths[0] + 0x14, [0.25, 1.0, 0.0]);
                } else {
                    set_pt(e, paths[0] + 0x14, [1.25, -0.75, 0.0]);
                }
            }
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_0d20,
        unplaced_a_011::mark_and_interpolate_water(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let paths = read_words(e, this + PATH_EDGES);
        set_pt(e, paths[0] + 0x14, [0.125, 0.25, 0.375]);
        set_pt(e, paths[1] + 0x14, [1.375, -0.125, 9.1875]);
        set_pt(e, paths[2] + 0x14, [2.625, 0.5, 4.8125]);
        let mode = c.word(0);
        e.register_double(0x006f_2ca0, |e, a| {
            let buf = e.mem.alloc(a[1] + 4);
            e.mem.set_u32(a[0] + 4, buf);
            e.mem.set_u32(a[0] + 8, a[1]);
            a[0].into_ret()
        });
        e.register_double(0x006c_f700, |e, a| {
            let buf = e.mem.u32(a[0] + 4);
            let count = e.mem.u32(a[0] + 8);
            let val = e.mem.u8(a[1]);
            (a[2]..count)
                .find(|i| e.mem.u8(buf + i) == val)
                .unwrap_or(u32::MAX)
                .into_ret()
        });
        e.register_double(0x006c_f610, |_, _| Ret::default());
        e.register_double(0x0042_fb00, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        e.register_double(0x0042_fa40, |_, _| Ret::default());
        let resolve_ok = mode != 3;
        e.register_double(0x0069_ad00, move |e, a| {
            if resolve_ok {
                e.mem.set_u32(a[1], 0x300);
            }
            resolve_ok.into_ret()
        });
        e.register_double(0x0055_82f0, |_, a| a[1].into_ret());
        e.register_double(0x006a_5ec0, move |_, a| {
            let is_water = match mode {
                0 => a[0] == 2,              // middle only
                1 => a[0] == 1 || a[0] == 3, // two runs touching start and end
                2 => true,                   // entire path in water
                _ => false,
            };
            is_water.into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();

    let crossings = CallCount::default();
    let counts = crossings.clone();
    Diff::new(entry!(
        0x006e_d7d0,
        unplaced_a_011::segment_crosses_edge_range(Ptr, u32, u32, u32, u32) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let paths = read_words(e, this + PATH_EDGES);
        let second_left = paths[1] + 0x20;
        let mode = c.word(0);
        let record = counts.expect([2, 3, 0][mode as usize]);
        e.register_double(0x0069_6540, move |_, a| {
            record();
            (mode == 1 || a[0] != second_left).into_ret()
        });
        let (first, last) = if mode == 2 { (3u32, 2u32) } else { (0, 2) };
        vec![
            this,
            first,
            last,
            make_pt(e, POINTS[0]),
            make_pt(e, POINTS[5]),
        ]
    })
    .run()
    .assert_same();
    crossings.assert_complete();

    Diff::new(entry!(
        0x006f_10d0,
        unplaced_a_011::straighten_corridor_path(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let paths = read_words(e, this + PATH_EDGES);
        match c.word(0) {
            0 => {
                // Small bends, no water, all segments cross -> keep only start & goal.
                for p in &paths {
                    e.mem.set_f32(p + 0x38, 0.96875);
                }
                e.register_double(0x0069_6540, |_, _| true.into_ret());
            }
            1 => {
                // Cumulative bend > 0.2 triggers keep.
                e.mem.set_f32(paths[0] + 0x38, 0.875);
                e.mem.set_f32(paths[1] + 0x38, 0.8125);
                e.register_double(0x0069_6540, |_, _| true.into_ret());
            }
            2 => {
                // Water transition at edge 1 triggers keep.
                for p in &paths {
                    e.mem.set_f32(p + 0x38, 0.99);
                }
                e.mem.set_u32(paths[1] + 0x54, 1);
                e.register_double(0x0069_6540, |_, _| true.into_ret());
            }
            _ => {
                // Segment miss triggers keep.
                for p in &paths {
                    e.mem.set_f32(p + 0x38, 0.99);
                }
                e.register_double(0x0069_6540, |_, _| false.into_ret());
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn smoother_avoidance_corridor_and_top_level() {
    Diff::new(entry!(
        0x006f_1bc0,
        unplaced_a_011::point_inside_avoid_circle(Ptr, u32) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let node = alloc_filled(e, 0x10);
        set_pt(e, node, [0.375, -0.625, 0.125]);
        e.mem.set_f32(node + 0xc, 1.375);
        let pt = match c.word(0) {
            0 => make_pt(e, [1.125, 0.125, 0.25]),
            1 => make_pt(e, [1.75, -0.625, 0.125]),
            2 => make_pt(e, [2.125, 1.25, -0.375]),
            _ => make_pt(e, [0.375, -0.625, 0.125]),
        };
        vec![node, pt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_1c10,
        unplaced_a_011::append_straightened_to_solution(Ptr, u8, u8)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let buffer = e.mem.u32(this + STRAIGHTENED_PATH + 4);
        e.mem.set_u32(this + STRAIGHTENED_PATH + 8, 4);
        for (i, p) in [POINTS[0], [0.5, 0.125, 0.25], [1.75, -0.25, 0.5], POINTS[5]]
            .into_iter()
            .enumerate()
        {
            set_pt(e, buffer + 0x28 * i as u32 + 4, p);
        }
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    let fetches = CallCount::default();
    let visits = fetches.clone();
    Diff::new(entry!(
        0x006f_1d30,
        unplaced_a_011::compute_solution_tangents(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        let sol = e.mem.u32(this + SOLUTION);
        let buffer = e.mem.u32(sol + 0x24);
        for (i, pt) in [
            [-1.375f32, 0.25, 0.125],
            [0.625, 0.875, -0.25],
            [1.875, -0.375, 0.5],
            [3.375, 0.625, 1.125],
        ]
        .into_iter()
        .enumerate()
        {
            set_pt(e, buffer + 0x3c * i as u32 + 8, pt);
        }
        let n = if c.word(0) == 0 { 2 } else { 4 };
        e.mem.set_u32(sol + 0x28, n);
        // Each interior node fetches its own location twice and both neighbours.
        let record = visits.expect(4 * (n as usize - 2));
        e.register_double(0x0071_7e50, move |_, a| {
            record();
            (a[0] + 4).into_ret()
        });
        vec![this]
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
    fetches.assert_complete();

    Diff::new(entry!(
        0x006f_1ed0,
        unplaced_a_011::segment_clears_bounds(Ptr, u32, u32) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        let calls = Rc::new(Cell::new(0u32));
        e.register_double(0x0069_6540, move |_, _| {
            let n = calls.get();
            calls.set(n + 1);
            match mode {
                0 => false,
                1 => n == 1, // fails on left bounds
                _ => n == 4, // fails on right bounds
            }
            .into_ret()
        });
        vec![this, make_pt(e, POINTS[0]), make_pt(e, POINTS[5])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_1fc0,
        unplaced_a_011::point_in_corridor(Ptr, u32) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        let mode = c.word(0);
        if mode != 0 {
            build_corridor_fixture(e, this);
        }
        let calls = Rc::new(Cell::new(0u32));
        if mode == 6 {
            e.mem.set_u32(TRIANGLE_TOLERANCE, 0x7f80_1234);
        }
        e.register_double(0x006b_9cf0, move |e, a| {
            if mode == 6 {
                let expected = if calls.get() == 0 {
                    0x7fc0_1234
                } else {
                    0.1875f32.to_bits()
                };
                assert_eq!(&a[5..7], &[expected, expected]);
                e.mem.set_f32(TRIANGLE_TOLERANCE, 0.1875);
            }
            let n = calls.get();
            calls.set(n + 1);
            ((1..=4).contains(&mode) && n == mode - 1).into_ret()
        });
        vec![this, make_pt(e, [0.375, -0.125, 0.25])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_1e90,
        unplaced_a_011::segment_fits_corridor(Ptr, u32, u32) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        e.register_double(0x006b_9cf0, move |_, _| (mode != 0).into_ret());
        e.register_double(0x0069_6540, move |_, _| (mode == 1).into_ret());
        vec![this, make_pt(e, POINTS[0]), make_pt(e, [0.375, 0.125, 0.0])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006f_1440,
        unplaced_a_011::apply_obstacle_avoidance(Ptr)
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        build_corridor_fixture(e, this);
        let mode = c.word(0);
        if mode == 0 {
            return vec![this];
        }
        let obs_list = alloc_filled(e, 0x10);
        e.mem.set_u32(obs_list + 8, 1);
        e.mem.set_u32(obs_list + 0xc, 1);
        let obs = alloc_filled(e, 0x24);
        set_pt(e, obs, [0.875, 0.125, 0.0]);
        e.mem.set_u32(e.mem.u32(this + 4) + 0x94, obs_list);
        e.mem.set_u32(obs_list + 4, obs);
        e.register_double(0x004a_7bd0, |_, _| 0.75f64.into_ret());
        e.register_double(0x006f_2d80, |e, a| {
            let buffer = alloc_filled(e, 0x10);
            e.mem.set_u32(a[0] + 4, buffer);
            e.mem.set_u32(a[0] + 8, 0);
            e.mem.set_u32(a[0] + 0xc, 1);
            a[0].into_ret()
        });
        e.register_double(0x006f_2d20, |e, a| {
            let mut item = [0; 0x10];
            e.mem.read(a[1], &mut item);
            e.mem.write(e.mem.u32(a[0] + 4), &item);
            e.mem.set_u32(a[0] + 8, 1);
            0u32.into_ret()
        });
        e.register_double(0x006f_2e40, |_, _| Ret::default());
        e.register_double(0x006d_d0d0, |e, a| {
            let p = get_pt(e, a[1]);
            set_pt(e, a[0] + 4, p);
            a[0].into_ret()
        });
        // A012 moves actual 40-byte records in place. Only construction, destruction
        // and assignment of a record are isolated from the array operations.
        for addr in [0x006d_00a0, 0x006a_c070] {
            e.register_double(addr, |_, _| Ret::default());
        }
        e.register_double(0x006d_cce0, |e, a| {
            let mut item = [0; 0x28];
            e.mem.read(a[1], &mut item);
            e.mem.write(a[0], &item);
            a[0].into_ret()
        });

        // Straightened path: start outside, middle point inside obstacle, end outside.
        let pts = if mode == 2 {
            vec![[-1.0f32, 0.0, 0.0], [0.875, 0.125, 0.0]]
        } else {
            vec![
                [-1.375f32, 0.0, 0.0],
                [0.875, 0.125, 0.0],
                [3.375, 0.0, 0.0],
            ]
        };
        let path = this + STRAIGHTENED_PATH;
        let buffer = e.mem.u32(path + 4);
        e.mem.set_u32(path + 8, pts.len() as u32);
        for (i, p) in pts.into_iter().enumerate() {
            set_pt(e, buffer + 0x28 * i as u32 + 4, p);
        }

        let hit = mode != 1;
        e.register_double(0x006b_a9e0, move |_, _| hit.into_ret());
        let tan_calls = Rc::new(Cell::new(0u32));
        e.register_double(0x006b_a8c0, move |e, a| {
            let n = tan_calls.get();
            tan_calls.set(n + 1);
            if mode == 3 && n < 2 {
                return false.into_ret();
            }
            // Opposite signs of Y identify the two detours at both ends.
            if n == 0 {
                set_pt(e, a[3], [0.5, 0.875, 0.125]);
                set_pt(e, a[4], [0.5, -1.75, -0.25]);
            } else {
                let (lower, upper) = if mode == 7 {
                    (-1.625, 2.5)
                } else {
                    (-0.5, 1.0)
                };
                set_pt(e, a[3], [1.5, lower, -0.25]);
                set_pt(e, a[4], [1.5, upper, 0.125]);
            }
            true.into_ret()
        });
        e.register_double(0x006b_9cf0, move |e, a| {
            // A rejected point may be tested against several triangles.
            let y = e.mem.f32(a[3] + 4);
            match mode {
                4 => false,
                5 => y > 0.0,
                6 => y < 0.0,
                _ => true,
            }
            .into_ret()
        });
        vec![this]
    })
    .goes_by_address(&[0x0062_40d0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x006e_d530,
        unplaced_a_011::smooth_path(Ptr, u32, u32, u32, Ptr, Ptr, u32, u32, u8) -> u8
    ))
    .with(with_all_smoother_families)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_smoother_world(e);
        let this = make_smoother(e);
        let mode = c.word(0);
        if mode == 0 {
            add_search_rec(e, this, TRIANGLES, 0x300, 4, 0);
        } else {
            for (w, t) in [(0x12u32, 1u16), (0x13, 2), (0x43, 3)] {
                add_search_rec(e, this, EDGES, 0x200, t, w);
            }
            for t in 0..4u16 {
                add_search_rec(e, this, TRIANGLES, 0x300, t, 0);
            }
            e.register_double(0x0068_f200, |_, _| false.into_ret());
            e.register_double(0x006f_2ca0, |e, a| {
                let buf = e.mem.alloc(a[1] + 4);
                e.mem.set_u32(a[0] + 4, buf);
                e.mem.set_u32(a[0] + 8, a[1]);
                a[0].into_ret()
            });
            e.register_double(0x006c_f700, |_, _| u32::MAX.into_ret());
            e.register_double(0x006c_f610, |_, _| Ret::default());
            e.register_double(0x0042_fb00, |_, a| a[0].into_ret());
            e.register_double(0x0042_fa40, |_, _| Ret::default());
            e.register_double(0x0069_ad00, |_, _| false.into_ret());
        }
        let bad_nodes = alloc_filled(e, 0x10);
        make_word_array(e, bad_nodes);
        if mode == 2 {
            push_fixture_word(e, bad_nodes, 1);
        }
        let req = e.mem.u32(this + 4);
        let tris = e.mem.u32(this + TRIANGLES);
        let edges = e.mem.u32(this + EDGES);
        let sol = e.mem.u32(this + SOLUTION);
        let start = make_pt(e, POINTS[0]);
        let goal = make_pt(e, POINTS[5]);
        let always_finish = u32::from(mode == 1);
        vec![
            this,
            req,
            tris,
            edges,
            start,
            goal,
            sol,
            bad_nodes,
            always_finish,
        ]
    })
    .run()
    .assert_same();
}
