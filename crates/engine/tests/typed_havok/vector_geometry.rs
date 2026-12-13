use super::words;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{entry, Engine, Ptr};
use engine_typed::havok::vector_geometry;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const WORD: u32 = 4;
const VECTOR: u32 = 4 * WORD;
const RECORD: u32 = 0x200;
const HEADROOM: u32 = 4 * VECTOR;
const BASE_VALUES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
const SAMPLE_WORDS: &[u32] = &[0x3f80_0001, 0x8000_0000, 0x7f80_0001];
const HALF: u32 = 0x3f00_0000;
const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const THREE: u32 = 0x4040_0000;
const SIGN: u32 = 0x8000_0000;
const NEG_ONE: u32 = SIGN | ONE;
const ZERO_POINT: [u32; 4] = [0; 4];
const X_AXIS: [u32; 4] = [ONE, 0, 0, 0];
const Y_AXIS: [u32; 4] = [0, ONE, 0, 0];
const Z_AXIS: [u32; 4] = [0, 0, ONE, 0];

fn constants(e: &mut Engine) {
    const PAGE: u32 = 0x1000;
    const SCALARS: &[(u32, u32)] = &[
        (0x0101_1d78, 0),
        (0x0101_2054, NEG_ONE),
        (0x0101_6248, HALF),
        (0x0101_622c, 0x3e80_0000),
        (0x0101_7718, THREE),
        (0x0104_ffb8, 0xba83_126f),
        (0x0104_da4c, 0x3586_37bd),
        (0x0106_c2e0, 0x3eaa_aaab),
    ];
    const VECTORS: &[(u32, u32)] = &[
        (0x0101_7d10, 0x7fff_ffff),
        (0x010c_7160, 0),
        (0x010c_71c0, THREE),
        (0x010c_71d0, HALF),
        (0x010c_71e0, TWO),
        (0x010e_c7f0, ONE),
    ];
    let mut mapped = std::collections::BTreeSet::new();
    for &(address, _) in SCALARS.iter().chain(VECTORS) {
        let page = address & !(PAGE - 1);
        if mapped.insert(page) {
            e.map(page, PAGE);
        }
    }
    for &(address, value) in SCALARS {
        e.mem.set_u32(address, value);
    }
    for &(address, value) in VECTORS {
        words(e, address, &[value; 4]);
    }
}

#[derive(Clone, Copy)]
enum Argument {
    Vectors,
    Scalar,
    Index,
    Ignored,
    Optional,
    Knots,
}

fn vector_block(e: &mut Engine, position: u32, seed: u32, sample: u32) -> u32 {
    let base = e.mem.alloc(RECORD + 2 * HEADROOM);
    let at = base + HEADROOM;
    let values = [ONE, NEG_ONE, 0, TWO, sample, 0x3f40_0001, 0x3eaa_aaab, HALF];
    for index in 0..(RECORD + 2 * HEADROOM) / WORD {
        e.mem.set_u32(
            base + index * WORD,
            values[((position + seed + index) % 8) as usize],
        );
    }
    at
}

fn geometry_case(e: &mut Engine, c: &Case, args: &[Argument]) -> Vec<u32> {
    constants(e);
    let seed = c.word(0);
    let sample = c.word(1);
    args.iter()
        .enumerate()
        .map(|(position, kind)| {
            let index = position as u32;
            match kind {
                Argument::Scalar => {
                    [0, ONE, NEG_ONE, HALF, sample, TWO, THREE, SIGN][seed as usize]
                }
                Argument::Index => (seed + index) % 3,
                Argument::Ignored => sample,
                Argument::Optional if seed & 1 == 0 => 0,
                Argument::Vectors | Argument::Optional => vector_block(e, index, seed, sample),
                Argument::Knots => {
                    let at = vector_block(e, index, seed, sample);
                    words(e, at, &[NEG_ONE, 0, ONE, TWO]);
                    at
                }
            }
        })
        .collect()
}

fn plane_case(e: &mut Engine, seed: u32, data: u32) {
    const NORMAL_ROW: u32 = 0xa2;
    e.mem.set_u8(data + NORMAL_ROW, (seed % 3) as u8);
}
fn transformed_pair(e: &mut Engine, seed: u32, owner: u32, sample: u32) {
    const FIRST_TRANSFORM: u32 = 0x38;
    const SECOND_TRANSFORM: u32 = 0x3c;
    for (i, offset) in [FIRST_TRANSFORM, SECOND_TRANSFORM].into_iter().enumerate() {
        let transform = vector_block(e, i as u32, seed, sample);
        e.mem.set_u32(owner + offset, transform);
    }
}
fn vehicle_data(e: &mut Engine, seed: u32, owner: u32, sample: u32) {
    const DATA: u32 = 0x1c;
    const MASS: u32 = 0x6c;
    let data = vector_block(e, 1, seed, sample);
    e.mem
        .set_u32(data + MASS, if seed == 0 { 0 } else { sample });
    e.mem.set_u32(owner + DATA, data);
}
fn row_arrays(e: &mut Engine, seed: u32, owner: u32) {
    const ROWS: [u32; 3] = [0x60, 0x64, 0x68];
    const INDEX: u32 = 0x6c;
    for slot in ROWS {
        let dest = e.mem.alloc((seed + 1) * VECTOR);
        e.mem.set_u32(owner + slot, dest);
    }
    e.mem.set_u32(owner + INDEX, seed);
}

fn segment(e: &mut Engine, seed: u32, sample: u32, v: &[u32]) {
    let point = [NEG_ONE, 0, HALF, ONE, TWO, sample, HALF, HALF][seed as usize];
    words(e, v[0], &[point, ONE, 0, 0]);
    words(e, v[1], &ZERO_POINT);
    words(e, v[2], if seed == 6 { &ZERO_POINT } else { &X_AXIS });
}
fn triangle(e: &mut Engine, seed: u32, sample: u32, v: &[u32]) {
    let fourth = 0x3e80_0000;
    let (x, y) = [
        (0, 0),
        (ONE, 0),
        (fourth, fourth),
        (ONE, ONE),
        (NEG_ONE, HALF),
        (HALF, NEG_ONE),
        (sample, ONE),
        (0, TWO),
    ][seed as usize];
    words(e, v[0], &[x, y, 0, 0]);
    words(e, v[1], &ZERO_POINT);
    words(e, v[2], &X_AXIS);
    words(e, v[3], &Y_AXIS);
}
fn quaternion_comparison(e: &mut Engine, seed: u32, sample: u32, v: &mut [u32]) {
    const ROTATION: u32 = VECTOR;
    const SCALE: u32 = 2 * VECTOR;
    let source = [X_AXIS, [0, 0, 0, ONE], [ONE, ONE, ONE, 0]];
    for (index, vector) in source.iter().enumerate() {
        for dest in [v[0], v[2]] {
            words(e, dest + index as u32 * VECTOR, vector);
        }
    }
    match seed {
        1 => e.mem.set_u32(v[2], TWO),
        2 => e.mem.set_u32(v[2] + SCALE, 0),
        3 => words(e, v[2] + ROTATION, &[0, 0, 0, NEG_ONE]),
        4 => words(e, v[2] + ROTATION, &Y_AXIS),
        5 => e.mem.set_u32(v[2] + ROTATION, sample),
        _ => {}
    }
    v[3] = if seed == 6 { 0 } else { HALF };
}
fn ray_pair(e: &mut Engine, seed: u32, sample: u32, v: &mut [u32]) {
    for pair in v[..6].chunks_exact(3) {
        words(e, pair[0], &ZERO_POINT);
        words(e, pair[1], &X_AXIS);
        words(e, pair[2], &X_AXIS);
    }
    match seed {
        1 => words(e, v[5], &Y_AXIS),
        2 => words(e, v[3], &Z_AXIS),
        3 => words(e, v[4], &Z_AXIS),
        4 => e.mem.set_u32(v[5], sample),
        5 => e.mem.set_u32(v[4], sample),
        _ => {}
    }
    v[6] = HALF;
    v[7] = if seed == 6 { 0 } else { HALF };
}

#[test]
fn geometry_set_transformed_inverse_pos() {
    Diff::new(entry!(
        0x00c7_f690,
        vector_geometry::set_transformed_inverse_pos(Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_rotate_scaled_vector() {
    Diff::new(entry!(
        0x00c7_f7a0,
        vector_geometry::rotate_scaled_vector(Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_perpendicular_unit_vector() {
    Diff::new(entry!(
        0x00cb_2700,
        vector_geometry::perpendicular_unit_vector(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
    .run()
    .assert_same();
}

#[test]
fn geometry_matrix3_get_determinant() {
    Diff::new(entry!(0x00cd_51c0, vector_geometry::matrix3_get_determinant(Ptr, Ptr) -> Ptr))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
        .run()
        .assert_same();
}

#[test]
fn geometry_normalise_quaternion_pair() {
    Diff::new(entry!(0x00ce_2a50, vector_geometry::normalise_quaternion_pair(Ptr, Ptr) -> Ptr))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
        .run()
        .assert_same();
}

#[test]
fn geometry_qs_transform_is_approximately_equal() {
    Diff::new(entry!(0x00ce_5120, vector_geometry::qs_transform_is_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr))
     .control_words(ROUNDING_BY_THREAD)
     .inputs(&[Input::Of(BASE_VALUES),Input::Of(SAMPLE_WORDS)])
     .setup(|e,c|{let mut params=geometry_case(e,c,&[Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Scalar]);quaternion_comparison(e,c.word(0),c.word(1),&mut params);params})
     .run().assert_same();
}

#[test]
fn geometry_swept_transform_util_warp_to_position() {
    Diff::new(entry!(
        0x00cf_20d0,
        vector_geometry::swept_transform_util_warp_to_position(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
    .run()
    .assert_same();
}

#[test]
fn geometry_keyframed_rigid_motion_get_projected_point_velocity() {
    Diff::new(entry!(
        0x00d1_e090,
        vector_geometry::keyframed_rigid_motion_get_projected_point_velocity(
            Ptr, Ptr, Ptr, Ptr, Ptr
        )
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_sphere_motion_apply_angular_impulse() {
    Diff::new(entry!(
        0x00d1_e4a0,
        vector_geometry::sphere_motion_apply_angular_impulse(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
    .run()
    .assert_same();
}

#[test]
fn geometry_sphere_motion_apply_force() {
    Diff::new(entry!(
        0x00d1_e4d0,
        vector_geometry::sphere_motion_apply_force(Ptr, f32, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Scalar, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_box_motion_apply_force() {
    Diff::new(entry!(
        0x00d1_e920,
        vector_geometry::box_motion_apply_force(Ptr, f32, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Scalar, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_box_motion_apply_point_impulse() {
    Diff::new(entry!(
        0x00d1_e9f0,
        vector_geometry::box_motion_apply_point_impulse(Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_box_motion_apply_angular_impulse() {
    Diff::new(entry!(
        0x00d1_eaf0,
        vector_geometry::box_motion_apply_angular_impulse(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
    .run()
    .assert_same();
}

#[test]
fn geometry_character_motion_apply_point_impulse() {
    Diff::new(entry!(
        0x00d1_eec0,
        vector_geometry::character_motion_apply_point_impulse(Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_character_motion_apply_force() {
    Diff::new(entry!(
        0x00d1_ef80,
        vector_geometry::character_motion_apply_force(Ptr, f32, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Scalar, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_character_motion_get_projected_point_velocity() {
    Diff::new(entry!(
        0x00d1_f050,
        vector_geometry::character_motion_get_projected_point_velocity(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_triangle_unit_normal() {
    Diff::new(entry!(
        0x00d1_ff80,
        vector_geometry::triangle_unit_normal(Ptr, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_triangle_edge_distances() {
    Diff::new(entry!(
        0x00d2_01a0,
        vector_geometry::triangle_edge_distances(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_line_segment_closest_point() {
    Diff::new(
        entry!(0x00d2_30e0, vector_geometry::line_segment_closest_point(Ptr, Ptr, Ptr, Ptr) -> u32),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        let params = geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        );
        segment(e, c.word(0), c.word(1), &params);
        params
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_project_point_onto_plane() {
    Diff::new(entry!(0x00d2_3480, vector_geometry::project_point_onto_plane(Ptr, Ptr, Ptr) -> Ptr))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| {
            geometry_case(
                e,
                c,
                &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn geometry_plane_from_bounds() {
    Diff::new(entry!(0x00d5_51d0, vector_geometry::plane_from_bounds(Ptr, u32, u32) -> Ptr))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| {
            geometry_case(
                e,
                c,
                &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn geometry_plane_from_half_extents() {
    Diff::new(
        entry!(0x00d5_5240, vector_geometry::plane_from_half_extents(Ptr, u32, u32, u32) -> Ptr),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_transform_contact_points() {
    Diff::new(entry!(
        0x00d6_c320,
        vector_geometry::transform_contact_points(u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        let params = geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        );
        transformed_pair(e, c.word(0), params[0], c.word(1));
        params
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_point_to_plane_set_in_body_space() {
    Diff::new(entry!(0x00d8_49a0, vector_geometry::point_to_plane_set_in_body_space(Ptr, u32, u32, u32) -> u32))
     .control_words(ROUNDING_BY_THREAD)
     .inputs(&[Input::Of(BASE_VALUES),Input::Of(SAMPLE_WORDS)])
     .setup(|e,c|{let params=geometry_case(e,c,&[Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Vectors]);plane_case(e,c.word(0),params[0]);params})
     .run().assert_same();
}

#[test]
fn geometry_scalar_triple_product() {
    Diff::new(entry!(0x00da_0bd0, vector_geometry::scalar_triple_product(u32, u32, u32) -> f32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| {
            geometry_case(
                e,
                c,
                &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn geometry_signed_squared_projection() {
    Diff::new(
        entry!(0x00da_82e0, vector_geometry::signed_squared_projection(u32, u32, u32) -> f32),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_copy_normal_and_project() {
    Diff::new(entry!(
        0x00da_8350,
        vector_geometry::copy_normal_and_project(u32, u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_write_box_feature_pair() {
    Diff::new(entry!(
        0x00db_0dc0,
        vector_geometry::write_box_feature_pair(Ptr, Ptr, Ptr, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Index,
                Argument::Index,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_box_feature_mask() {
    Diff::new(entry!(0x00db_0e50, vector_geometry::box_feature_mask(Ptr, u32) -> u32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Scalar]))
        .run()
        .assert_same();
}

#[test]
fn geometry_normalise_edge_cross_product() {
    Diff::new(entry!(
        0x00dd_d620,
        vector_geometry::normalise_edge_cross_product(u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_intersect_segment_and_plane() {
    Diff::new(entry!(0x00de_9410, vector_geometry::intersect_segment_and_plane(Ptr, Ptr, Ptr, Ptr) -> bool))
     .control_words(ROUNDING_BY_THREAD)
     .inputs(&[Input::Of(BASE_VALUES),Input::Of(SAMPLE_WORDS)])
     .setup(|e,c|geometry_case(e,c,&[Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Vectors]))
     .run().assert_same();
}

#[test]
fn geometry_squared_distance_to_line() {
    Diff::new(
        entry!(0x00de_94b0, vector_geometry::squared_distance_to_line(u32, u32, u32, u32) -> f32),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        let params = geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        );
        segment(e, c.word(0), c.word(1), &params);
        params
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_split_longest_axis() {
    Diff::new(entry!(
        0x00de_9590,
        vector_geometry::split_longest_axis(Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| geometry_case(e, c, &[Argument::Vectors]))
    .run()
    .assert_same();
}

/// Upper corners over a zero lower corner: halves rising to the third axis, then ties of
/// opposite sign between the second and third, the first and third, and the first and second
/// axes, where the axis 00de95d2 and 00de95e4 or 00de95fa keep decides the split's sign.
const SPLIT_CORNERS: [[u32; 4]; 4] = [
    [HALF, ONE, TWO, 0],
    [HALF, TWO, SIGN | TWO, 0],
    [TWO, ONE, SIGN | TWO, 0],
    [SIGN | TWO, TWO, ONE, 0],
];

#[test]
fn geometry_split_longest_axis_orders_and_ties() {
    Diff::new(entry!(
        0x00de_9590,
        vector_geometry::split_longest_axis(Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        constants(e);
        let bounds = vector_block(e, 0, 0, ONE);
        words(e, bounds, &ZERO_POINT);
        words(e, bounds + VECTOR, &SPLIT_CORNERS[c.word(0) as usize]);
        vec![bounds]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_blend_points() {
    Diff::new(entry!(
        0x00de_9b10,
        vector_geometry::blend_points(u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_triangle_centroid() {
    Diff::new(entry!(
        0x00de_9b50,
        vector_geometry::triangle_centroid(u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_tetrahedron_centroid() {
    Diff::new(entry!(
        0x00de_9b90,
        vector_geometry::tetrahedron_centroid(u32, u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_project_origin_onto_segment() {
    Diff::new(entry!(0x00de_9e10, vector_geometry::project_origin_onto_segment(u32, u32, u32, u32, u32) -> f32))
     .control_words(ROUNDING_BY_THREAD)
     .inputs(&[Input::Of(BASE_VALUES),Input::Of(SAMPLE_WORDS)])
     .setup(|e,c|{let params=geometry_case(e,c,&[Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Optional]);segment(e,c.word(0),c.word(1),&params);params})
     .run().assert_same();
}

#[test]
fn geometry_point_in_triangle() {
    Diff::new(
        entry!(0x00de_a6b0, vector_geometry::point_in_triangle(u32, u32, u32, u32, f32) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        let params = geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Scalar,
            ],
        );
        triangle(e, c.word(0), c.word(1), &params);
        params
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_nearest_feature_add_leaf() {
    Diff::new(entry!(0x00de_e640, vector_geometry::nearest_feature_add_leaf(Ptr, u32) -> f32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
        .run()
        .assert_same();
}

#[test]
fn geometry_write_tree_vector() {
    Diff::new(entry!(
        0x00df_3120,
        vector_geometry::write_tree_vector(u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Index, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_copy_tree_vector_and_index() {
    Diff::new(entry!(
        0x00df_32d0,
        vector_geometry::copy_tree_vector_and_index(u32, u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Index,
                Argument::Index,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_mesh_line_support() {
    Diff::new(entry!(
        0x00e2_1d40,
        vector_geometry::mesh_line_support(Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Vectors, Argument::Vectors],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_mesh_line_bounds() {
    Diff::new(entry!(0x00e2_1dd0, vector_geometry::mesh_line_bounds(Ptr, Ptr) -> Ptr))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
        .run()
        .assert_same();
}

#[test]
fn geometry_mesh_welding_add_leaf() {
    Diff::new(entry!(0x00e2_1e60, vector_geometry::mesh_welding_add_leaf(Ptr, Ptr) -> f32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
        .setup(|e, c| geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]))
        .run()
        .assert_same();
}

#[test]
fn geometry_bundle_rays_are_close() {
    Diff::new(entry!(0x00e2_9920, vector_geometry::bundle_rays_are_close(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32) -> bool))
     .control_words(ROUNDING_BY_THREAD)
     .inputs(&[Input::Of(BASE_VALUES),Input::Of(SAMPLE_WORDS)])
     .setup(|e,c|{let mut params=geometry_case(e,c,&[Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Vectors, Argument::Scalar, Argument::Scalar]);ray_pair(e,c.word(0),c.word(1),&mut params);params})
     .run().assert_same();
}

#[test]
fn geometry_sample_linear_spline() {
    Diff::new(entry!(
        0x00e3_3610,
        vector_geometry::sample_linear_spline(f32, u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Scalar,
                Argument::Ignored,
                Argument::Knots,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_sample_quadratic_spline() {
    Diff::new(entry!(
        0x00e3_3670,
        vector_geometry::sample_quadratic_spline(f32, u32, u32, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Scalar,
                Argument::Ignored,
                Argument::Knots,
                Argument::Vectors,
                Argument::Vectors,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_accumulate_vehicle_impulse() {
    Diff::new(entry!(
        0x00e3_76e0,
        vector_geometry::accumulate_vehicle_impulse(Ptr, f32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        let params = geometry_case(
            e,
            c,
            &[Argument::Vectors, Argument::Scalar, Argument::Vectors],
        );
        vehicle_data(e, c.word(0), params[0], c.word(1));
        params
    })
    .run()
    .assert_same();
}

/// Factors whose two x87 products (00e37701, 00e37704) round differently at 24 and 53 bits.
const VEHICLE_ROUNDING: [[u32; 3]; 3] = [
    [0x3fe3_ca82, 0x3fee_c9d2, 0x3f80_8a05],
    [0x3ffe_ed8d, 0x3fbb_ab6c, 0x3fd8_7fd2],
    [0x3fff_d631, 0x3fe4_b2d2, 0x3f88_d6af],
];

#[test]
fn geometry_accumulate_vehicle_impulse_rounds_by_thread() {
    const SCALE: u32 = 0xbc;
    const DATA: u32 = 0x1c;
    const MASS: u32 = 0x6c;
    Diff::new(entry!(
        0x00e3_76e0,
        vector_geometry::accumulate_vehicle_impulse(Ptr, f32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        constants(e);
        let [scale, mass, factor] = VEHICLE_ROUNDING[c.word(0) as usize];
        let this = vector_block(e, 0, 0, ONE);
        let output = vector_block(e, 2, 0, ONE);
        vehicle_data(e, 1, this, ONE);
        let data = e.mem.u32(this + DATA);
        e.mem.set_u32(this + SCALE, scale);
        e.mem.set_u32(data + MASS, mass);
        vec![this, factor, output]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_check_triangle_boundaries() {
    Diff::new(
        entry!(0x00e4_dc70, vector_geometry::check_triangle_boundaries(u32, u32, u32, u32) -> u32),
    )
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        geometry_case(
            e,
            c,
            &[
                Argument::Vectors,
                Argument::Vectors,
                Argument::Vectors,
                Argument::Ignored,
            ],
        )
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_append_basis_rows() {
    Diff::new(entry!(
        0x00e6_2c10,
        vector_geometry::append_basis_rows(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(BASE_VALUES), Input::Of(SAMPLE_WORDS)])
    .setup(|e, c| {
        let params = geometry_case(e, c, &[Argument::Vectors, Argument::Vectors]);
        row_arrays(e, c.word(0), params[0]);
        params
    })
    .run()
    .assert_same();
}
