//! The close-point and hide searches' steps, the weighted point of the nodes to avoid, the ground
//! under a line, and the search grid's load and copy. The navmesh is a set of stand-ins, so a case
//! chooses each edge's fate; the point arithmetic runs for real.
use super::answers::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::pathing::navmesh_grid::{self, NavMeshGrid};
use engine_typed::pathing::search_close_point::{
    self, AStarNodeNavMeshSearch, NavMeshSearchClosePoint,
};
use engine_typed::pathing::{
    ground_point, navmesh_grid_copy, search_hide, search_start, weighted_point, PATHING,
};

const SWEEP: usize = 24;

/// The callees outside the family; those a case does not answer for run as translations.
const CALLEES: &[u32] = &[
    0x0040_1000,
    0x0040_1080,
    0x0040_1460,
    0x0040_1680,
    0x0040_3e20,
    0x0040_4010,
    0x0040_7a90,
    0x0041_3f40,
    0x0045_7910,
    0x0045_bb20,
    0x0046_0140,
    0x0047_6b70,
    0x0048_39c0,
    0x0048_7f50,
    0x0048_d150,
    0x0049_41c0,
    0x004f_f7e0,
    0x0050_1d20,
    0x0050_1e50,
    0x0050_2450,
    0x0051_8000,
    0x0053_30e0,
    0x0053_d280,
    0x005c_3420,
    0x005e_eda0,
    0x0073_cb80,
    0x0076_b610,
    0x007c_b2e0,
    0x0088_5bd0,
    0x0098_4230,
    0x00ec_6054,
];

/// What the searches' tests set up alike.
trait SearchDiff {
    fn pathing(self) -> Diff;

    fn node_data(self) -> Diff;
}

impl SearchDiff for Diff {
    fn pathing(self) -> Diff {
        self.family_with_doubles(&PATHING)
            .family(&leaf::LEAVES)
            .goes_by_address(CALLEES)
            // The translations call the square root plainly.
            .translation_calls_plainly(&[0x0040_19d0])
            .control_words(ROUNDING_BY_THREAD)
    }

    fn node_data(self) -> Diff {
        self.pathing()
            .float_sweep(SWEEP)
            .inputs(&[
                Input::F32,
                POINT[0],
                POINT[1],
                POINT[2],
                Input::Of(&[5, 0xffff]),
            ])
            .setup(|e, c| {
                search_world(e);
                let mesh = mesh(e, 0x0301_0c55, point(c, 1));
                let node = floats(e, 0x40);
                vec![search(e, 0, c.f32(0)), node, mesh, c.word(4)]
            })
    }
}

/// The constants the searches read, and stand-ins for what they only pass words to.
fn search_world(e: &mut Engine) {
    // The C runtime's square root: a negative or NaN one would end in its error report.
    e.register_double(0x00ec_6054, |_, a| {
        ret_f(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt())
    });
    for page in [
        0x0101_2000_u32,
        0x0101_6000,
        0x0101_7000,
        0x0102_8000,
        0x0102_5000,
        0x011a_9000,
        0x011d_6000,
        0x011f_4000,
        0x0126_7000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_u64(0x0101_7cf8, 0x3eb0_c6f7_a000_0000);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f32(0x0101_6410, 7.3);
    e.mem.set_f64(0x0102_8338, 4096.0);
    e.mem.set_f32(0x011d_6ef0 + 4, 20.3);
    for (k, value) in [0.31_f32, -0.17, 0.83].into_iter().enumerate() {
        e.mem.set_f32(0x011f_426c + 4 * k as u32, value);
        e.mem.set_f32(0x011a_9484 + 4 * k as u32, 0.6 - value);
    }
    stand_ins(
        e,
        &[
            0x006a_7c90,
            0x006a_7d60,
            0x007c_b2e0,
            0x0050_1d20,
            0x0050_1e50,
        ],
        0,
    );
}

/// A mesh whose triangles' centres are the case's point: the third argument chooses the triangle,
/// so a wrong one shows.
fn mesh(e: &mut Engine, id: u32, point: [f32; 3]) -> u32 {
    let mesh = block(e, 0x100, &[]);
    e.mem.set_u32(mesh + 0xc, id);
    e.register_double(0x0055_8220, move |e, a| {
        for (k, value) in point.iter().enumerate() {
            let shifted = value + (a[2] & 0xff) as f32 * 0.217;
            // A NaN keeps its bits.
            let bits = if value.is_nan() {
                value.to_bits()
            } else {
                shifted.to_bits()
            };
            e.mem.set_u32(a[1] + 4 * k as u32, bits);
        }
        ret(a[1])
    });
    mesh
}

/// The search object: floats everywhere, then the request and the bound.
fn search(e: &mut Engine, request: u32, bound: f32) -> u32 {
    let search = floats(e, 0x2100);
    e.mem.set_u32(search + 0x2058, request);
    e.mem.set_u32(search + 0x20a4, request);
    e.mem.set_f32(search + 0x2098, bound);
    e.mem.set_f32(search + 0x20c8, bound);
    search
}

/// A request: floats, with or without nodes to avoid, whose cost and point are the case's.
fn request(e: &mut Engine, avoids: bool, cost: f32) -> u32 {
    let request = floats(e, 0x120);
    e.mem
        .set_u32(request + 0x94, u32::from(avoids) * 0x0301_0094);
    e.mem.set_u8(request + 0x98, 0);
    e.register_double(0x006d_c9f0, move |e, a| {
        for k in 0..3 {
            let value = f32::from_bits(e.mem.u32(a[1] + 4 * k)) * 0.71;
            e.mem.set_u32(a[2] + 4 * k, value.to_bits());
        }
        ret_f(f64::from(cost))
    });
    floats_in_turn(e, 0x006d_c990, &[f64::from(cost)]);
    request
}

fn start_location(e: &mut Engine, mesh: u32) -> u32 {
    block(
        e,
        0x14,
        &[mesh, 0x6b6b_0007, 0x3f12_3456, 0xc012_3456, 0x4212_3456],
    )
}

/// A node: its cost, heuristic, mesh, triangle, centre and parent.
fn node(e: &mut Engine, mesh: u32, cost: f32) -> u32 {
    let node = floats(e, 0x40);
    e.mem.set_f32(node, cost);
    e.mem.set_u32(node + 8, mesh);
    e.mem.set_u16(node + 0xc, 3);
    node
}

const POINT: [Input; 3] = [
    Input::F32Swept(0x4210_9043),
    Input::F32Swept(0xc2f6_e979),
    Input::F32Swept(0x3f9d_f3b6),
];

fn point(c: &Case, at: usize) -> [f32; 3] {
    [c.f32(at), c.f32(at + 1), c.f32(at + 2)]
}

#[test]
fn a_close_point_search_starts_from_a_random_distance() {
    Diff::new(entry!(0x006a_8b60, search_start::fn_006a8b60(Ptr, u32, Ptr, u32, u32) -> u32))
        .pathing()
        .float_sweep(SWEEP)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            POINT[0],
            POINT[1],
            POINT[2],
            Input::F32,
            Input::F32Swept(0x4123_4567),
        ])
        .setup(|e, c| {
            search_world(e);
            let request = request(e, c.word(0) != 0, c.f32(5));
            floats_in_turn(e, 0x0047_6b70, &[f64::from(c.f32(6)) + 1e-9]);
            let mesh = mesh(e, 0x0301_0c55, point(c, 2));
            let start = start_location(e, mesh);
            let results = block(e, 0x10, &[]);
            e.mem.set_u32(results + 8, c.word(1));
            vec![search(e, 0, 0.0), request, start, results, 0x0301_1177]
        })
        .run()
        .assert_same();
}

#[test]
fn a_hide_search_starts_and_answers_whether_it_found() {
    Diff::new(entry!(0x006a_9d80, search_hide::fn_006a9d80(Ptr, u32, Ptr, u32, u32) -> bool))
        .pathing()
        .float_sweep(SWEEP)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            POINT[0],
            POINT[1],
            POINT[2],
            Input::F32,
        ])
        .setup(|e, c| {
            search_world(e);
            let request = request(e, c.word(0) != 0, c.f32(5));
            let mesh = mesh(e, 0x0301_0c55, point(c, 2));
            let start = start_location(e, mesh);
            let results = block(e, 0x10, &[]);
            e.mem.set_u32(results + 8, c.word(1));
            vec![search(e, 0, 0.0), request, start, results, 0x0301_1177]
        })
        .run()
        .assert_same();
}

#[test]
fn a_nodes_heuristic_is_its_bounded_distance() {
    Diff::new(entry!(
        0x006a_8d20,
        search_close_point::nav_mesh_search_close_point_set_node_data(
            Ptr<NavMeshSearchClosePoint>,
            Ptr<AStarNodeNavMeshSearch>,
            Ptr,
            u16,
        )
    ))
    .node_data()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006a_9f60,
        search_hide::navmesh_search_hide_set_node_data(Ptr, Ptr, u32, u32)
    ))
    .node_data()
    .run()
    .assert_same();
}

/// What becomes of the middle edge; the other two lead on.
const EDGES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

/// The mesh around a node, with `kind` the fate of its second edge asked for.
fn neighbours(e: &mut Engine, kind: u32, status: u32, request: u32, neighbour: u32) {
    let mut asked = 0;
    e.register_double(0x0068_f460, move |e, a| {
        asked += 1;
        e.mem.set_u32(a[3], neighbour);
        // The two last outputs come in either order: the edge's word and the triangle's half.
        e.mem.set_u16(a[4], 0x11 + a[2] as u16);
        e.mem.set_u16(a[5], 0x11 + a[2] as u16);
        ret(0xface_0000 | u32::from(!(kind == 1 && asked == 2)))
    });
    let closed = block(e, 4, &[1]);
    let open = block(e, 4, &[2]);
    in_turn(
        e,
        0x0068_f230,
        &[
            0,
            if kind == 2 {
                closed
            } else if kind == 3 {
                open
            } else {
                0
            },
            0,
        ],
    );
    stand_ins(e, &[0x0055_82f0], 0x0301_82f0);
    let (door, blocked) = ((4..=8).contains(&kind), kind == 9 || kind == 10);
    e.register_double(0x0069_1140, move |_, a| {
        ret(0xface_0000 | u32::from(if a[1] == 0x1000 { door } else { blocked }))
    });
    e.mem.set_u8(request + 0x98, u8::from(kind == 4));
    let info = block(e, 8, &[0x0301_d00d]);
    stand_ins(e, &[0x0069_9af0], info);
    let base = block(e, 0x90, &[]);
    e.mem
        .set_u8(base + 0x84, if kind == 7 { 0x6b } else { 0x63 });
    let door = block(e, 0x40, &[]);
    e.mem.set_u32(door + 0x20, base);
    stand_ins(e, &[0x0048_39c0], if kind == 5 { 0 } else { door });
    stand_ins(e, &[0x0050_2450], 0xface_0000 | u32::from(kind != 6));
    // An actor wider than the setting for the blocked triangle.
    floats_in_turn(e, 0x0069_ef80, &[if kind == 10 { 20.0 } else { 33.7 }]);
    let made = [floats(e, 0x40), floats(e, 0x40), floats(e, 0x40)];
    let mut next = 0;
    e.register_double(0x006a_7e00, move |e, a| {
        e.mem.set_u32(a[3], made[next % 3]);
        next += 1;
        ret(if next == 2 {
            status
        } else {
            next as u32 - 1 & 1
        })
    });
}

#[test]
fn a_close_point_search_expands_a_node() {
    Diff::new(entry!(
        0x006a_8dc0,
        search_close_point::nav_mesh_search_close_point_get_node_connections(
            Ptr<NavMeshSearchClosePoint>,
            Ptr<AStarNodeNavMeshSearch>,
            Ptr,
        ) -> bool
    ))
    .pathing()
    .max_cases(240)
    .float_sweep(SWEEP)
    .inputs(&[
        EDGES,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 0xffff_fffb]),
        POINT[0],
        POINT[1],
        POINT[2],
        Input::F32Swept(0x4423_4567),
    ])
    .setup(|e, c| {
        search_world(e);
        let request = request(e, true, 1.0);
        let mesh = mesh(e, 0x0301_0c55, point(c, 3));
        stand_ins(e, &[0x0048_7f50], c.word(2));
        neighbours(e, c.word(0), c.word(1), request, mesh);
        vec![
            search(e, request, c.f32(6)),
            node(e, mesh, 3.3),
            0x0301_1157,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn a_hide_search_expands_a_node() {
    Diff::new(entry!(
        0x006a_a000,
        search_hide::navmesh_search_hide_get_node_connections(Ptr, Ptr, Ptr) -> bool
    ))
    .pathing()
    .max_cases(240)
    .float_sweep(4 * SWEEP)
    .inputs(&[
        EDGES,
        Input::Of(&[0, 1, 2]),
        // A node with a parent, nodes to avoid, and the threat at the node or at the neighbour.
        Input::Of(&[0, 1, 2, 3, 4, 7, 8, 0xb]),
        POINT[0],
        POINT[1],
        POINT[2],
        Input::F32Swept(0x4423_4567),
        Input::F32Swept(0x4012_3456),
        Input::F32Swept(0x3e12_3456),
    ])
    .setup(|e, c| {
        search_world(e);
        let flags = c.word(2);
        let request = request(e, flags & 2 != 0, c.f32(8));
        let mesh = mesh(e, 0x0301_0c55, point(c, 3));
        neighbours(e, c.word(0), c.word(1), request, mesh);
        let search = search(e, request, c.f32(6));
        let node = node(e, mesh, c.f32(7));
        e.mem.set_u32(node + 0x28, flags & 1);
        if flags & 4 != 0 {
            // The threat where the node stands: no way away from it.
            for k in 0..3 {
                let word = e.mem.u32(node + 0x10 + 4 * k);
                e.mem.set_u32(search + 0x20cc + 4 * k, word);
            }
        }
        if flags & 8 != 0 {
            // The threat behind the neighbour: the way leads to it.
            for k in 0..3 {
                e.mem
                    .set_f32(search + 0x20cc + 4 * k, c.f32(3 + k as usize) * 1.9);
            }
        }
        vec![search, node, 0x0301_1157]
    })
    .run()
    .assert_same();
}

#[test]
fn a_close_point_is_far_enough_and_costs_nothing() {
    Diff::new(entry!(
        0x006a_90a0,
        search_close_point::nav_mesh_search_close_point_is_goal_node(
            Ptr<NavMeshSearchClosePoint>,
            Ptr<AStarNodeNavMeshSearch>,
        ) -> bool
    ))
    .pathing()
    .float_sweep(SWEEP)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::F32,
        Input::Of(&[0x3f80_0000, 0x47c3_5000, 0x7fc0_0000]),
        POINT[0],
        POINT[1],
        POINT[2],
    ])
    .setup(|e, c| {
        search_world(e);
        let request = request(e, c.word(0) != 0, c.f32(2));
        stand_ins(e, &[0x006d_cf20], 0);
        stand_ins(e, &[0x006d_9480], 0xface_0000 | c.word(1));
        let mesh = mesh(e, 0x0301_0c55, [0.0; 3]);
        let node = node(e, mesh, 3.3);
        for (k, value) in point(c, 4).into_iter().enumerate() {
            e.mem.set_u32(node + 0x10 + 4 * k as u32, value.to_bits());
        }
        let search = search(e, request, 1.0);
        e.mem.set_u32(search + 0x2070, c.word(3));
        vec![search, node]
    })
    .run()
    .assert_same();
}

#[test]
fn a_hiding_place_faces_away_from_the_threat() {
    Diff::new(entry!(
        0x006a_a470,
        search_hide::navmesh_search_hide_is_goal_node(Ptr, Ptr) -> bool
    ))
    .pathing()
    .float_sweep(SWEEP)
    .max_cases(300)
    .inputs(&[
        // Cover, the two edges' bits and nodes to avoid.
        Input::Of(&[0xf, 0, 1, 3, 5, 7, 0xd, 9]),
        // The threat's place by the triangle's corners: which are negative.
        Input::Of(&[3, 0, 1, 2, 4]),
        Input::F32,
        Input::Of(&[0x3f80_0000, 0x47c3_5000, 0x7fc0_0000]),
        POINT[0],
        POINT[1],
        POINT[2],
    ])
    .setup(|e, c| {
        search_world(e);
        let flags = c.word(0);
        let request = request(e, flags & 8 != 0, c.f32(2));
        floats_in_turn(e, 0x0088_5bd0, &[f64::from(f32::from_bits(c.word(3)))]);
        let mesh = mesh(e, 0x0301_0c55, [0.0; 3]);
        let node = node(e, mesh, 3.3);
        for (k, value) in point(c, 4).into_iter().enumerate() {
            e.mem.set_u32(node + 0x10 + 4 * k as u32, value.to_bits());
        }
        stand_ins(e, &[0x006a_78d0], 0x0301_78d0);
        stand_ins(e, &[0x0069_0770], 0xface_0000 | (flags & 1));
        e.register_double(0x0069_8030, move |_, a| {
            // A half word: what is above it does not count.
            ret(0xface_0000 | ((flags >> (1 + a[1])) & 1) << 9)
        });
        e.register_double(0x006a_5b30, |e, a| {
            for k in 0..3 {
                e.mem.set_u16(a[1 + k], 0x21 + k as u16);
            }
            ret(0)
        });
        e.register_double(0x0068_f0a0, |_, a| ret(0x0301_0000 + 0xc * a[1]));
        let signs = c.word(1);
        e.register_double(0x006b_9790, move |e, a| {
            for k in 0..3 {
                let value = if signs == 4 {
                    f32::NAN
                } else if signs >> (k / 2) & 1 != 0 {
                    -0.3
                } else {
                    0.7
                };
                e.mem.set_f32(a[4] + 4 * k, value);
            }
            ret(0)
        });
        vec![search(e, request, 1.0), node]
    })
    .run()
    .assert_same();
}

/// No node, one of each kind, and a point before, along and past a line node.
#[test]
fn the_nodes_to_avoid_weigh_a_point() {
    Diff::new(entry!(0x006d_c9f0, weighted_point::fn_006dc9f0(Ptr, Ptr, Ptr) -> f32))
        .pathing()
        .float_sweep(4 * SWEEP)
        .inputs(&[
            Input::Of(&[2, 0, 1, 3]),
            Input::Of(&[0, 1, 2]),
            Input::F32Swept(0x3f01_2345),
            Input::F32Swept(0x3e98_7654),
            Input::F32Swept(0x3dcc_cccd),
            Input::F32,
        ])
        .setup(|e, c| {
            search_world(e);
            let count = c.word(0);
            let nodes = floats(e, 0x24 * 4);
            for k in 0..count {
                // A plain node and then lines.
                e.mem.set_u32(nodes + 0x24 * k + 0x20, u32::from(k != 1));
                e.mem.set_f32(nodes + 0x24 * k + 0x18, c.f32(4));
                e.mem.set_f32(nodes + 0x24 * k + 0x1c, c.f32(5));
            }
            // A point beside the first line at a part of its length.
            let part = [-1.3, 0.37, 2.9][c.word(1) as usize];
            let point = e.mem.alloc(0xc);
            for k in 0..3 {
                let from = e.mem.f32(nodes + 4 * k);
                let to = e.mem.f32(nodes + 0xc + 4 * k);
                let aside = [c.f32(2), c.f32(3), 0.0][k as usize] * 0.1;
                e.mem
                    .set_f32(point + 4 * k, from + (to - from) * part + aside);
            }
            let array = block(e, 0x10, &[0, nodes, count, 4]);
            let out = block(e, 0x10, &[]);
            vec![array, point, out]
        })
        .run()
        .assert_same();
}

#[test]
fn the_ground_is_cast_for_twice() {
    Diff::new(entry!(0x006e_6f90, ground_point::fn_006e6f90(Ptr, Ptr, Ptr, Ptr) -> bool))
        .pathing()
        .float_sweep(2 * SWEEP)
        .inputs(&[
            Input::Of(&[2, 0, 1]),
            Input::F32,
            Input::F32Swept(0x4223_4567),
            Input::F32Swept(0x3eaa_aaab),
            POINT[0],
            POINT[1],
            POINT[2],
        ])
        .setup(|e, c| {
            search_world(e);
            stand_ins(e, &[0x0062_a2b0, 0x0062_a290, 0x004a_3da0, 0x004a_3eb0], 0);
            let world = block(e, 0x10, &[]);
            vtable(e, world, 1, &[(0xc8, 0)]);
            // Something in the way, nothing below, or ground.
            let casts: &[u32] = match c.word(0) {
                0 => &[0xface_0001],
                1 => &[0xface_0100, 0xface_0100],
                _ => &[0xface_0100, 0xface_0001],
            };
            in_turn(e, slot_address(1, 0xc8), casts);
            let hit = floats(e, 0x40);
            e.mem.set_u32(hit + 0x10, c.f32(3).to_bits());
            e.mem.set_u32(hit + 0x20, c.f32(3).to_bits());
            let caster = block(e, 0xa0, &[]);
            e.mem.set_u32(caster + 0x7c, world);
            e.mem.set_u32(caster + 0x80, 0x0301_0080);
            e.mem.set_u32(caster + 0x84, hit);
            e.mem.set_u32(caster + 0x88, u32::MAX);
            e.mem.set_u32(caster + 0x8c, c.f32(2).to_bits());
            e.mem.set_u32(caster + 0x90, c.f32(1).to_bits());
            let from = floats(e, 0xc);
            let to = e.mem.alloc(0xc);
            for (k, value) in point(c, 4).into_iter().enumerate() {
                e.mem.set_u32(to + 4 * k as u32, value.to_bits());
            }
            vec![caster, from, to, block(e, 0x10, &[])]
        })
        .run()
        .assert_same();
}

/// `operator new`, which can fail.
fn allocator(e: &mut Engine, works: bool) {
    e.register_double(0x0040_1000, move |e, a| {
        ret(if works {
            block(e, a[0].min(0x1000), &[])
        } else {
            0
        })
    });
}

/// Grids of 0, 1 and 2 cells a side, in either byte order, with an empty cell among the others.
#[test]
fn a_grid_loads_in_either_byte_order() {
    Diff::new(entry!(
        0x0069_da40,
        navmesh_grid::fn_0069da40(Ptr<NavMeshGrid>, u32, u32, Ptr) -> bool
    ))
    .pathing()
    .inputs(&[Input::Of(&[2, 0, 1]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        search_world(e);
        allocator(e, c.word(2) != 0);
        stand_ins(e, &[0x00ec_782f, 0x005e_ee80], 0);
        let swapped = c.word(1) != 0;
        stand_ins(e, &[0x0040_1680], 0xface_0000 | u32::from(swapped));
        // Each cell's triangles go to a place of their own.
        let places = block(e, 0x100, &[]);
        let mut next = 0;
        e.register_double(0x005e_eda0, move |_, _| {
            next += 0x10;
            ret(places + next)
        });
        let data = e.mem.alloc(0x80);
        let word = |w: u32| if swapped { w.swap_bytes() } else { w };
        let half = |h: u16| if swapped { h.swap_bytes() } else { h };
        e.mem.set_u32(data, word(c.word(0)));
        for k in 1..9 {
            e.mem.set_u32(data + 4 * k, word(0x4123_4500 + k));
        }
        let halves = [3u16, 0x102, 0x203, 0x304, 0, 1, 0x405, 2, 0x506, 0x607];
        for (k, value) in halves.into_iter().enumerate() {
            e.mem.set_u16(data + 0x24 + 2 * k as u32, half(value));
        }
        vec![block(e, 0x28, &[]), data, 0x5a5a, 0x0301_f11e]
    })
    .run()
    .assert_same();
}

#[test]
fn a_grid_copies_every_cell() {
    Diff::new(entry!(
        0x0069_dd50,
        navmesh_grid_copy::fn_0069dd50(Ptr, Ptr)
    ))
    .pathing()
    .inputs(&[Input::Of(&[2, 0, 1, 3]), Input::Flag, Input::F32])
    .setup(|e, c| {
        search_world(e);
        allocator(e, c.word(1) != 0);
        stand_ins(e, &[0x00ec_782f, 0x0069_d2d0, 0x0069_4f80], 0);
        let from = floats(e, 0x28);
        e.mem.set_u32(from, c.word(0));
        e.mem.set_u32(from + 4, c.f32(2).to_bits());
        e.mem.set_u32(from + 0x24, 0x0301_6000);
        vec![from, block(e, 0x28, &[])]
    })
    .run()
    .assert_same();
}
