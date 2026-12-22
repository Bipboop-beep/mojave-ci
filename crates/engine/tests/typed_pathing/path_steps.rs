//! The safe straight line's solver, the points near a location off the mesh, and the flood that
//! finds a border point near a location. The two linked meshes of [`world`] are real, so the
//! edges, links and centres are the mesh's own; the arrays are plain buffers that hold what is added.
use super::answers::{in_turn, stand_ins as answer, writes, ROUNDING_BY_THREAD};
use super::*;
use engine_typed::pathing::pathfind_steps;

const SWEEP: usize = 24;

/// The steps' families and callees, under every rounding.
trait StepsDiff {
    fn steps(self) -> Diff;
}

impl StepsDiff for Diff {
    fn steps(self) -> Diff {
        self.goes_by_address(LOCKFREE_HELPERS)
            .common()
            .family_with_doubles(&EXTRA_DATA)
            .goes_by_address(&[
                0x0040_1970,
                0x0040_3e20,
                0x0040_f6e0,
                0x0045_8b50,
                0x0045_bb20,
                0x0046_4ff0,
                0x0048_d150,
                0x0050_7610,
                0x0076_b610,
                0x008b_6800,
                0x00ec_6f20,
            ])
            .control_words(ROUNDING_BY_THREAD)
    }
}

/// An array class of `size`-byte elements: its constructor gives it a buffer of 32, its add
/// appends, its destructor is only seen.
fn array_class(e: &mut Engine, [construct, add, destruct]: [u32; 3], size: u32) {
    e.register_double(construct, move |e, a| {
        let buffer = e.mem.alloc(32 * size);
        for (k, word) in [0x0106_b1cc, buffer, 0, 32].into_iter().enumerate() {
            e.mem.set_u32(a[0] + 4 * k as u32, word);
        }
        ret(a[0])
    });
    e.register_double(add, move |e, a| {
        let index = e.mem.u32(a[0] + 8);
        assert!(index < 32, "the array is full");
        let element = e.mem.u32(a[0] + 4) + size * index;
        for offset in 0..size {
            let byte = e.mem.u8(a[1] + offset);
            e.mem.set_u8(element + offset, byte);
        }
        e.mem.set_u32(a[0] + 8, index + 1);
        ret(index)
    });
    answer(e, &[destruct], 0);
}

/// The world with the arrays, the constants and `listed` as the navmeshes near any location.
fn step_world(e: &mut Engine, radius: f32, listed: fn(&World) -> Vec<u32>) -> World {
    let w = world(e);
    e.map(0x0104_e000, 0x1000);
    e.mem.set_f64(0x0106_b9f0, -64.0);
    e.mem.set_f64(0x0104_ed58, 180.0);
    e.mem.set_f32(0x0101_e2bc, 0.1);
    e.mem.set_f32(0x011d_74dc + 4, radius);
    for mesh in [w.mesh, w.other] {
        // References enough that no holder's end destroys it.
        e.mem.set_u32(mesh + 0x20, 0x100);
    }
    e.register_double(0x0042_fb00, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    // The distance to a segment, whose two versions have frames of their own (its test runs both).
    e.register_double(0x006b_9b10, |e, a| {
        let [p, start, end] =
            [a[0], a[1], a[2]].map(|at| [0, 4, 8].map(|offset| f64::from(e.mem.f32(at + offset))));
        let along = |q: [f64; 3]| {
            (0..3)
                .map(|k| (q[k] - start[k]) * (end[k] - start[k]))
                .sum::<f64>()
        };
        let share = (along(p) / along(end)).clamp(0.0, 1.0);
        let squared: f64 = (0..3)
            .map(|k| (p[k] - start[k] - share * (end[k] - start[k])).powi(2))
            .sum();
        ret_f(f64::from(squared.sqrt() as f32))
    });
    array_class(e, [0x006d_b3b0, 0x006d_b400, 0x006d_b3e0], 0x20);
    array_class(e, [0x006c_f200, 0x006d_b450, 0x006c_f230], 0x18);
    array_class(e, [0x006d_b4a0, 0x006d_b4f0, 0x006d_b4d0], 0xc);
    array_class(e, [0x0069_b2c0, 0x0069_b310, 0x0069_b2f0], 0xc);
    let listed = listed(&w);
    let entries = e.mem.alloc(0x10);
    for (k, mesh) in listed.iter().enumerate() {
        e.mem.set_u32(entries + 4 * k as u32, *mesh);
    }
    let count = listed.len() as u32;
    writes(e, 0x0042_f800, 0, &[0x0101_59d4, 0, 0, 0], 0);
    answer(e, &[0x0042_f830], 0);
    e.register_double(0x006d_8a00, move |e, a| {
        e.mem.set_u32(a[2] + 4, entries);
        e.mem.set_u32(a[2] + 8, count);
        ret(1)
    });
    e.register_double(0x006d_d6f0, |_, _| ret(0));
    e.register_double(0x0062_40d0, |_, a| ret(a[0]));
    w
}

fn both_meshes(w: &World) -> Vec<u32> {
    vec![w.mesh, w.other]
}

fn no_mesh(_: &World) -> Vec<u32> {
    Vec::new()
}

/// Where the locations stand: over the first mesh, past its left border, over the second one, and
/// far below (out of the height band the candidates are sorted by).
const PLACES: [[f32; 3]; 4] = [
    [3.137, 4.271, 0.593],
    [-1.719, 5.337, 2.117],
    [23.411, 2.713, -0.377],
    [12.913, -0.671, -71.31],
];

fn stand(e: &mut Engine, location: u32, place: u32, shift: u32) {
    let mut p = PLACES[place as usize].map(f32::to_bits);
    if shift != 0 {
        p[0] = shift;
    }
    point_at(e, location + 4, p);
}

/// Edges without a neighbour within the setting's radius become candidates, sorted (in the height
/// band first, then the nearest) and cut at the limit; a location on a triangle answers 1.
#[test]
fn points_near_a_location_off_the_mesh() {
    Diff::new(entry!(
        0x006d_4120,
        pathfind_steps::nearby_points(Ptr<_>, u32, Ptr<_>) -> u32
    ))
    .steps()
    .plain(0x006d_4120)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 3, 40]),
        Input::Of(
            const {
                &[
                    0.31_f32.to_bits(),
                    4.777_f32.to_bits(),
                    33.31_f32.to_bits(),
                    f32::NAN.to_bits(),
                ]
            },
        ),
        Input::Of(&[0, 1, 2]),
        Input::F32Swept(0),
    ])
    .float_sweep(SWEEP)
    .setup(|e, case| {
        let listed = if case.word(3) == 1 {
            no_mesh
        } else {
            both_meshes
        };
        let w = step_world(e, f32::from_bits(case.word(2)), listed);
        stand(e, w.location, case.word(0), case.f32(4).to_bits());
        if case.word(3) != 2 {
            e.mem.set_u16(w.location + 0x24, 0xffff);
        }
        let out = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(32 * 0x18);
        e.mem.set_u32(out + 4, buffer);
        vec![w.location, case.word(1), out]
    })
    .run()
    .assert_same();
}

/// The flood from the location's triangle over the edges nearer than the radius, across the link
/// into the second mesh, and the nearest border edge it met. A small radius meets none.
#[test]
fn border_point_near_a_location() {
    Diff::new(entry!(
        0x006d_4570,
        pathfind_steps::point_near(Ptr<_>, f32, Ptr<_>) -> bool
    ))
    .steps()
    .plain(0x006d_4570)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::F32Swept(33.31_f32.to_bits()),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(
            const {
                &[
                    0.0137_f32.to_bits(),
                    4.777_f32.to_bits(),
                    11.93_f32.to_bits(),
                    61.7_f32.to_bits(),
                ]
            },
        ),
    ])
    .float_sweep(SWEEP)
    .setup(|e, case| {
        let start = case.word(2);
        let listed = if start == 5 { no_mesh } else { both_meshes };
        let w = step_world(e, 33.31, listed);
        stand(e, w.location, case.word(0), 0);
        match start {
            // Off the mesh: the nearest point the other step finds, or none.
            4 | 5 => e.mem.set_u16(w.location + 0x24, 0xffff),
            triangle => e.mem.set_u16(w.location + 0x24, triangle as u16),
        }
        let swept = case.f32(1).to_bits();
        let radius = if swept == 33.31_f32.to_bits() {
            case.word(3)
        } else {
            swept
        };
        let out = e.mem.alloc(0x18);
        vec![w.location, radius, out]
    })
    .run()
    .assert_same();
}

/// A location whose triangle's mesh does not resolve: the arrays and the holder go, and it fails.
#[test]
fn border_point_without_a_mesh() {
    Diff::new(entry!(
        0x006d_4570,
        pathfind_steps::point_near(Ptr<_>, f32, Ptr<_>) -> bool
    ))
    .steps()
    .plain(0x006d_4570)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w = step_world(e, 33.31, both_meshes);
        answer(e, &[0x006d_d640], case.word(0));
        writes(e, 0x006d_d640, 1, &[w.mesh], case.word(0));
        let out = e.mem.alloc(0x18);
        vec![w.location, 13.71_f32.to_bits(), out]
    })
    .run()
    .assert_same();
}

/// Each step of the solver fails in turn; the last ones reach the walk along the solution and the
/// close point's random search. The node count goes past what a float holds.
#[test]
fn safe_straight_line_steps() {
    Diff::new(entry!(
        0x006d_3b40,
        pathfind_steps::safe_straight_line_find(Ptr<_>, Ptr<_>) -> bool
    ))
    .steps()
    .plain(0x006d_3b40)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        // The step that ends it: 7 is the close point found, 8 not.
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[0, 1, 8, 0x0100_0002, 0x0200_0004, 0x8000_0081]),
        Input::F32Swept(0x4123_4567),
        Input::F32Swept(0xc2f1_2345),
    ])
    .float_sweep(SWEEP)
    .setup(|e, case| {
        let w = step_world(e, 1.0, no_mesh);
        let step = case.word(0);
        in_turn(
            e,
            0x006d_dc00,
            &[u32::from(step != 0), u32::from(step != 2)],
        );
        let mut call = 0;
        let mesh = w.mesh;
        e.register_double(0x006d_d640, move |e, a| {
            call += 1;
            e.mem.set_u32(a[1], mesh);
            e.mem.set_u16(a[2], 0x1230 + call);
            ret(u32::from(step != u32::from(2 * call - 1)))
        });
        e.register_double(0x006a_c0e0, |_, a| ret(a[0]));
        e.register_double(0x006a_c220, move |e, a| {
            point_at(e, a[0] + 0x20cc, [0x3f91_2345, 0xc0a1_2345, 0x4212_3456]);
            // The mesh and triangle of both ends.
            for end in [a[2], a[3]] {
                assert_eq!(e.mem.u32(end), mesh);
                assert_eq!(e.mem.u16(end + 4) & 0xfff0, 0x1230);
            }
            ret(u32::from(step == 4))
        });
        answer(
            e,
            &[
                0x006d_91d0,
                0x006a_c1b0,
                0x006e_2420,
                0x006e_2750,
                0x006e_7650,
                0x006e_2620,
                0x006e_7720,
                0x006e_3f30,
                0x006d_3ac0,
                0x006d_ad70,
            ],
            0,
        );
        answer(e, &[0x006d_0b10], u32::from(step != 5));
        answer(e, &[0x006e_7e70], u32::from(step == 6));
        answer(e, &[0x006d_34d0], u32::from(step == 7));
        answer(e, &[0x008b_6800], case.word(1));
        let request = super::answers::floats(e, 0xc0);
        e.mem.set_u32(request + 0xb0, case.f32(2).to_bits());
        e.mem.set_u32(request + 0xb4, case.f32(3).to_bits());
        let out = e.mem.alloc(0x10);
        vec![request, out]
    })
    .run()
    .assert_same();
}
