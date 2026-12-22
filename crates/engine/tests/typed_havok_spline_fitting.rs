//! Differential checks for Havok geometry, animation and solver entry points.
use engine as _;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::havok::spline_fitting as havok;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
fn buffers(e: &mut Engine) -> [u32; 8] {
    // Only the pages of the constants: each logged call compares every mapped page.
    for page in [
        0x0100_0000,
        0x0101_2000,
        0x0101_4000,
        0x0101_6000,
        0x0101_7000,
        0x0102_1000,
        0x0102_9000,
        0x0104_d000,
        0x0104_e000,
        0x0104_f000,
        0x0107_1000,
        0x0109_1000,
        0x0109_5000,
        0x010c_4000,
        0x010c_7000,
        0x010c_d000,
        0x010d_4000,
        0x010e_c000,
        0x011b_6000,
    ] {
        e.map(page, 0x1000);
    }
    for (p, n) in [
        (0x0101_2068, 1.),
        (0x0101_6248, 0.5),
        (0x0101_7718, 3.),
        (0x0104_da48, f32::MAX),
        (0x0104_e148, -f32::MAX),
        (0x0104_da4c, f32::EPSILON),
        (0x0107_18c0, 0.00001),
        (0x0104_f498, 1.4),
    ] {
        e.mem.set_f32(p, n);
    }
    for i in 0..4 {
        e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
        e.mem.set_u32(0x0101_7d10 + 4 * i, 0x7fff_ffff);
    }
    e.mem.set_f32(0x0109_59f4, 1e-6);
    e.mem.set_f64(0x0102_17d0, 65535.);
    e.mem.set_f32(0x010c_d644, f32::from_bits(0x5a0e_1bca));
    e.mem.set_f32(0x010d_4080, f32::from_bits(0x3780_0080));
    for i in 0..4 {
        e.mem.set_f32(0x010c_7170 + 4 * i, 1.);
        e.mem
            .set_f32(0x011b_6de0 + 4 * i, f32::from_bits(0x3780_0080));
        e.mem.set_f32(0x010c_71c0 + 4 * i, 3.);
        e.mem.set_f32(0x010c_71d0 + 4 * i, 0.5);
        e.mem
            .set_u32(0x010c_4c10 + 4 * i, if i < 3 { u32::MAX } else { 0 });
    }
    let stream = e.mem.alloc(64);
    e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
    std::array::from_fn(|_| e.mem.alloc(0x1800))
}
fn array(e: &mut Engine, p: u32, len: u32) {
    e.mem.set_u32(p, p + 64);
    e.mem.set_u32(p + 4, len);
    e.mem.set_u32(p + 8, 0x8000_0080);
}
fn values(e: &mut Engine, p: u32, data: &[f32]) {
    for (k, v) in data.iter().enumerate() {
        e.mem.set_f32(p + 4 * u32::try_from(k).unwrap(), *v);
    }
}
fn spline_fixture(e: &mut Engine, variant: u32) -> [u32; 8] {
    let buffers = buffers(e);
    let [a, b, c, d, u, v, w, _] = buffers;
    heap(e);
    crt(e);
    constants(e);
    array(e, a, 10);
    let delta = variant as f32 * 0.25;
    values(
        e,
        a + 64,
        &[0., 0., 0., 0., 1. - delta, 2. + delta, 3., 3., 3., 3.],
    );
    array(e, b, 6);
    array(e, c, 6);
    array(e, d, 10);
    array(e, u, 0);
    array(e, v, 0);
    for k in 0..6 {
        values(
            e,
            b + 64 + 16 * k,
            &[k as f32, (k % 2) as f32, delta * k as f32, 0.],
        );
        e.mem.set_f32(c + 64 + 4 * k, 0.6 * k as f32);
    }
    e.mem.set_u32(w, 5);
    buffers
}

// Vector temporaries occupy 16 bytes. The byte returned by the span query is output only.
trait SplineCase {
    fn spline_case(self) -> Diff;
}
impl SplineCase for Diff {
    fn spline_case(self) -> Diff {
        self.local_at(0x7100_1000, 1, 4)
            .local_at(0x00e5_3160, 0, 16)
            .local_at(0x00e5_4630, 0, 16)
            .local_at(0x00e5_38a0, 4, 16)
            .local_at(0x00e5_48f0, 0, 0)
            .local_at(0x00e5_3300, 1, 16)
            .local_at(0x00e5_33a0, 0, 16)
            .local_at(0x00e5_32b0, 1, 16)
            .local_at(0x00e5_3350, 1, 16)
            .local_at(0x00e5_3260, 1, 16)
            .stack_bytes(16)
            .allow_nan_payloads()
            .max_calls(20_000)
    }
}
#[test]
fn spline_basis_basis() {
    Diff::new(entry!(
        0x00e5_38a0,
        havok::spline_basis::basis(i32, f32, i32, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, _, _, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![4i32, 1.5f32, 3i32, a, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn spline_basis_basis_derivatives() {
    Diff::new(entry!(
        0x00e5_3a80,
        havok::spline_basis::basis_derivatives(i32, f32, i32, i32, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, _, _, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![4i32, 1.5f32, 3i32, 2i32, a, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn spline_basis_single_basis() {
    Diff::new(entry!(
    0x00e5_4110,
    havok::spline_basis::single_basis(i32, i32, Ptr, i32, f32) ->f32
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, _, _, _, _, _, _, _] = spline_fixture(e, case.word(0));
        args![3i32, 9i32, a, 3i32, 1.5f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn spline_basis_curve_derivatives() {
    Diff::new(entry!(
        0x00e5_44c0,
        havok::spline_basis::curve_derivatives(i32, i32, Ptr, Ptr, f32, i32, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![5i32, 3i32, a, b, 1.5f32, 2i32, x].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3830,
        0x00e5_3a80,
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_31a0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_basis_curve_point() {
    Diff::new(
        entry!(0x00e5_4630,havok::spline_basis::curve_point(Ptr, i32, i32, Ptr, Ptr, f32) ->Ptr),
    )
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![x, 5i32, 3i32, a, b, 1.5f32].to_vec()
    })
    .goes_by_address(&[0x00e5_3830, 0x00e5_38a0, 0x00e5_33a0, 0x00e5_31a0])
    .run()
    .assert_same();
}
#[test]
fn spline_basis_sample_curve() {
    Diff::new(entry!(
        0x00e5_46e0,
        havok::spline_basis::sample_curve(i32, i32, Ptr, Ptr, i32, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, 3i32, a, b, 5i32, c, d].to_vec()
    })
    .goes_by_address(&[0x00e5_4630, 0x00e5_3180])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_closest() {
    Diff::new(entry!(
    0x00e5_4cb0,
    havok::spline_distance::closest(i32, i32, Ptr, Ptr, Ptr, i32, i32, f32, f32) ->f32
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, 3i32, a, b, b + 96, 8i32, 3i32, 0.01f32, 0.01f32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_4630,
        0x00e5_4b20,
        0x00e5_3160,
        0x00e5_44c0,
        0x00e5_31d0,
        0x00e5_4ae0,
        0x00e5_4b50,
        0x00e5_35a0,
        0x00e5_4ad0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_distances() {
    Diff::new(entry!(
        0x00e5_4fa0,
        havok::spline_distance::distances(
            i32, Ptr, i32, i32, Ptr, Ptr, Ptr, Ptr, i32, i32, f32, f32, u8
        )
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, b, 5i32, 3i32, a, b, d, c, 8i32, 3i32, 0.01f32, 0.01f32, 0u8].to_vec()
    })
    .goes_by_address(&[0x00e5_4630, 0x00e5_32b0, 0x00e5_4ae0])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_uniform() {
    Diff::new(entry!(
    0x00e5_5080,
    havok::spline_distance::uniform(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, f32) -> Ptr
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![x, 5i32, 3i32, b, a, 5i32, b, c, 0.1f32].to_vec()
    })
    .goes_by_address(&[0x00e5_4630, 0x00e5_4b20])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_individual() {
    Diff::new(entry!(
    0x00e5_5140,
    havok::spline_distance::individual(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, Ptr) -> Ptr
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, _, _, _, x] = spline_fixture(e, case.word(0));
        args![x, 5i32, 3i32, b, a, 5i32, b, c, d].to_vec()
    })
    .goes_by_address(&[0x00e5_4630, 0x00e5_4b20])
    .run()
    .assert_same();
}
#[test]
fn spline_distance_search() {
    Diff::new(entry!(
    0x00e5_5200,
    havok::spline_distance::search(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, f32) -> Ptr
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![x, 5i32, 3i32, b, a, 5i32, b, 0.1f32].to_vec()
    })
    .goes_by_address(&[0x00e5_4cb0, 0x00e5_4630, 0x00e5_4b20])
    .run()
    .assert_same();
}
#[test]
fn spline_arrays_chord_parameters() {
    Diff::new(entry!(
        0x00e5_68f0,
        havok::spline_arrays::chord_parameters(i32, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [_, b, _, d, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, b, d].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_32b0, 0x00e5_4ae0])
    .run()
    .assert_same();
}
#[test]
fn spline_arrays_repeat_knots() {
    Diff::new(entry!(
    0x00e5_7210,
    havok::spline_arrays::repeat_knots(Ptr, i32) ->i32
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, _, _, _, _, _, _, _] = spline_fixture(e, case.word(0));
        args![a, 9i32].to_vec()
    })
    .goes_by_address(&[0x00e5_4840, 0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn spline_arrays_compact_knots() {
    Diff::new(entry!(
    0x00e5_7370,
    havok::spline_arrays::compact_knots(Ptr, i32) ->i32
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, _, _, _, _, _, _, _] = spline_fixture(e, case.word(0));
        args![a, 9i32].to_vec()
    })
    .goes_by_address(&[0x00c8_5750])
    .run()
    .assert_same();
}
#[test]
fn spline_arrays_spans_covered() {
    Diff::new(entry!(
    0x00e5_7490,
    havok::spline_arrays::spans_covered(Ptr, i32, i32, Ptr, i32, Ptr, f32) -> Ptr
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, _, c, _, _, _, _, x] = spline_fixture(e, case.word(0));
        args![x, 5i32, 3i32, a, 5i32, c, 0.05f32].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_3830, 0x00e5_48f0, 0x00ec_61c0])
    .run()
    .assert_same();
}
#[test]
fn spline_input_by_chords() {
    Diff::new(entry!(
        0x00e5_8210,
        havok::spline_input::by_chords(i32, Ptr, i32, f32, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [_, b, _, _, u, v, w, _] = spline_fixture(e, case.word(0));
        args![5i32, b, 2i32, 0.2f32, w, u, v].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_68f0, 0x00e5_7d60])
    .run()
    .assert_same();
}
#[test]
fn spline_input_by_parameters() {
    Diff::new(entry!(
        0x00e5_8310,
        havok::spline_input::by_parameters(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [_, b, c, _, u, v, w, _] = spline_fixture(e, case.word(0));
        args![5i32, b, c, 2i32, 0.2f32, w, u, v].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_7d60])
    .run()
    .assert_same();
}
#[test]
fn spline_input_fit_arrays() {
    Diff::new(entry!(
        0x00e5_8440,
        havok::spline_input::fit_arrays(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .local_at(0x00e5_8310, 5, 0)
    .local_at(0x00e5_7d60, 6, 0)
    .local_at(0x00e5_6a00, 0, 4)
    .local_at(0x00e5_5cf0, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [_, b, c, _, u, v, w, x] = spline_fixture(e, case.word(0));
        args![6i32, c + 64, b + 64, 2i32, 0.2f32, w, u, x, v].to_vec()
    })
    .goes_by_address(&[0x00c8_5750, 0x00e5_3160, 0x00e5_3590, 0x00e5_8310])
    .run()
    .assert_same();
}
#[test]
fn spline_input_fit_points() {
    Diff::new(entry!(
        0x00e5_8740,
        havok::spline_input::fit_points(i32, Ptr, Ptr, i32, f32, Ptr, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [_, b, c, _, u, v, w, x] = spline_fixture(e, case.word(0));
        args![6i32, c + 64, b + 64, 2i32, 0.2f32, w, u, x, v].to_vec()
    })
    .goes_by_address(&[0x00e5_8440])
    .run()
    .assert_same();
}
#[test]
fn spline_removal_trial() {
    Diff::new(
        entry!(0x00e5_52f0,havok::spline_removal::trial(i32, i32, Ptr, Ptr, f32, i32, i32) ->f32),
    )
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, 3i32, a, b, 1.0f32, 4i32, 1i32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_32b0,
        0x00e5_3350,
        0x00e5_3260,
        0x00e5_4ba0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_removal_errors() {
    Diff::new(entry!(
        0x00e5_55f0,
        havok::spline_removal::errors(i32, i32, Ptr, Ptr, Ptr, i32, i32)
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, d, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, 3i32, a, b, d, 4i32, 5i32].to_vec()
    })
    .goes_by_address(&[0x00e5_48f0, 0x00e5_47d0, 0x00e5_52f0])
    .run()
    .assert_same();
}
#[test]
fn spline_removal_remove() {
    Diff::new(entry!(
    0x00e5_56f0,
    havok::spline_removal::remove(i32, i32, Ptr, Ptr, f32, i32, i32, i32, f32) ->i32
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, _] = spline_fixture(e, case.word(0));
        args![5i32, 3i32, a, b, 1.0f32, 4i32, 1i32, 1i32, 1.0f32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_32b0,
        0x00e5_3350,
        0x00e5_3260,
        0x00e5_4ba0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_fit_least_squares() {
    Diff::new(entry!(
    0x00e5_7620,
    havok::spline_fit::least_squares(Ptr, i32, i32, Ptr, Ptr, i32, Ptr, Ptr, f32, f32) -> Ptr
    ))
    .spline_case()
    .local_at(0x00e5_7490, 0, 0)
    .local_at(0x00e5_90f0, 0, 0)
    .local_at(0x00e5_5080, 0, 0)
    .local_at(0x00c9_08c0, 1, 12)
    .local_at(0x00e5_5080, 3, 12)
    .local_at(0x00d9_ec10, 1, 12)
    .local_at(0x00e5_4630, 4, 12)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, _, _, v, _, x] = spline_fixture(e, case.word(0));
        args![x, 5i32, 3i32, v, a, 5i32, b, c, 0.1f32, 0.01f32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_8b50,
        0x00e5_4110,
        0x00e5_8c30,
        0x00e5_8cf0,
        0x00c8_5750,
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_32b0,
        0x00e5_31a0,
        0x00e5_3590,
        0x00e5_8780,
        0x00e5_7490,
        0x00e5_87a0,
        0x00e5_8d90,
        0x00e5_3580,
        0x00e5_90f0,
        0x00c9_08c0,
        0x00e5_5080,
        0x00d9_ec10,
        0x00c7_b0f0,
        0x00e5_8b90,
        0x00cc_0760,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_fit_reduce() {
    Diff::new(entry!(
    0x00e5_6a00,
    havok::spline_fit::reduce(Ptr, i32, Ptr, Ptr, i32, Ptr, Ptr, f32, u32) ->i32
    ))
    .spline_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, _, _, w, _] = spline_fixture(e, case.word(0));
        args![w, 3i32, a, b, 5i32, c, d, 0.1f32, 0u32].to_vec()
    })
    .goes_by_address(&[
        0x00c8_5750,
        0x00e5_55f0,
        0x00e5_4930,
        0x00e5_47d0,
        0x00e5_4750,
        0x00e5_4110,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_fit_fit() {
    Diff::new(entry!(
        0x00e5_7d60,
        havok::spline_fit::fit(i32, Ptr, Ptr, u8, i32, f32, Ptr, Ptr, Ptr)
    ))
    .spline_case()
    .local_at(0x00e5_7620, 0, 0)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [_, b, c, _, u, v, w, _] = spline_fixture(e, case.word(0));
        args![5i32, b, c, 0u8, 2i32, 0.2f32, w, u, v].to_vec()
    })
    .goes_by_address(&[
        0x00c8_5750,
        0x00e5_3160,
        0x00e5_3180,
        0x00e5_6a00,
        0x00e5_7210,
        0x00e5_7620,
        0x00e5_7370,
        0x00e5_5cf0,
        0x00e5_4fa0,
    ])
    .run()
    .assert_same();
}
#[test]
fn spline_fit_elevate() {
    Diff::new(entry!(
        0x00e5_5cf0,
        havok::spline_fit::elevate(Ptr, i32, Ptr, Ptr, i32)
    ))
    .spline_case()
    .local_at(0x00d9_ec10, 0, 12)
    .local_at(0x00d9_ec10, 1, 12)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, w, _] = spline_fixture(e, case.word(0));
        args![w, 3i32, a, b, 1i32].to_vec()
    })
    .goes_by_address(&[
        0x00e5_3160,
        0x00e5_4840,
        0x00c8_5750,
        0x00e5_3130,
        0x00e5_3180,
        0x00e5_33a0,
        0x00e5_3260,
        0x00d9_ec10,
    ])
    .run()
    .assert_same();
}
const ROUTER: u32 = 0x7100_0000;
const ALLOCATOR: u32 = 0x7100_0100;
const ALLOCATOR_TABLE: u32 = 0x7100_0200;
const ALLOCATE: u32 = 0x7100_1000;
const FREE: u32 = 0x7100_1010;
const REALLOCATE: u32 = 0x7100_1020;
const BLOCK_FREE: u32 = 0x7100_1030;

fn heap(e: &mut Engine) {
    e.map(ROUTER, 0x1000);
    e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
    e.mem.set_u32(ALLOCATOR, ALLOCATOR_TABLE);
    e.mem.set_u32(ALLOCATOR_TABLE + 8, BLOCK_FREE);
    e.mem.set_u32(ALLOCATOR_TABLE + 0xc, ALLOCATE);
    e.mem.set_u32(ALLOCATOR_TABLE + 0x10, FREE);
    e.mem.set_u32(ALLOCATOR_TABLE + 0x14, REALLOCATE);
    e.register_double(0x00c8_5750, |_, _| Ret {
        eax: ROUTER,
        ..Ret::default()
    });
    e.register_double(ALLOCATE, |e, a| {
        let bytes = e.mem.u32(a[1]);
        Ret {
            eax: e.mem.alloc(bytes.max(4)),
            ..Ret::default()
        }
    });
    e.register_double(FREE, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(BLOCK_FREE, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(REALLOCATE, |e, a| {
        let fresh = e.mem.alloc(e.mem.u32(a[3]).max(4));
        let old = e.mem.bytes(a[1], a[2]);
        e.mem.write(fresh, &old);
        e.mem.free(a[1]);
        Ret {
            eax: fresh,
            ..Ret::default()
        }
    });
    // `hkArrayUtil::_reserve` (allocator, array, capacity, element size) and the growth
    // routine `00c90940` (allocator, array, element size): the array gets a block of the new
    // capacity with its elements copied.
    e.register_double(0x00c9_08c0, |e, a| {
        grow(e, a[1], a[2], a[3]);
        Ret::default()
    });
    e.register_double(0x00c9_0940, |e, a| {
        let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
        grow(e, a[1], (capacity * 2).max(4), a[2]);
        Ret::default()
    });
    e.register_double(0x00cc_0760, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0xc),
        ..Ret::default()
    });
    e.register_double(0x00db_bc00, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0x24),
        ..Ret::default()
    });
    e.register_double(0x00ec_61c0, |e, a| {
        for k in 0..a[2] {
            e.mem.set_u8(a[0] + k, a[1] as u8);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(0x00d9_ec10, |e, a| {
        // swaps the three words (data, size, capacity) of two array records
        for k in 0..3 {
            let mine = e.mem.u32(a[0] + 4 * k);
            let theirs = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, theirs);
            e.mem.set_u32(a[1] + 4 * k, mine);
        }
        Ret::default()
    });
    e.register_double(0x00c7_b0f0, |e, a| {
        // clearing a local array record (the exe's `00c7b0f0`): size 0, storage freed
        let data = e.mem.u32(a[0]);
        let capacity = e.mem.u32(a[0] + 8);
        if capacity & 0x8000_0000 == 0 && data != 0 {
            e.mem.free(data);
        }
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0x8000_0000);
        Ret::default()
    });
}

fn grow(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let old_capacity = e.mem.u32(array + 8);
    let fresh = e.mem.alloc((capacity * element_size).max(4));
    let old = e.mem.bytes(data, size * element_size);
    e.mem.write(fresh, &old);
    if old_capacity & 0x8000_0000 == 0 && data != 0 {
        e.mem.free(data);
    }
    e.mem.set_u32(array, fresh);
    e.mem.set_u32(array + 8, capacity);
}

/// `ceil` (`00ec9e10`, a `double` on the stack) and the square root (`00ec6040`, `ST0`).
fn crt(e: &mut Engine) {
    e.register_double(0x00ec_9e10, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).ceil(),
        ..Ret::default()
    });
    e.register_double(0x00ec_6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
}

/// The exe's constants the code reads (the data sections are not mapped in tests): the large
/// float `0x7f7fffee` and its negative, the same as doubles, 1e-5, 1e-6, 1e-4, the sign mask,
/// 16777216.0, and the widened 1.1 and 0.001.
fn constants(e: &mut Engine) {
    for (address, bits) in [
        (0x010e_c990u32, 0x7f7f_ffeeu32),
        (0x0104_da48, 0x7f7f_ffee),
        (0x0104_e148, 0xff7f_ffee),
        (0x0107_18c0, 0x3727_c5ac),
        (0x0109_59f4, 0x3586_37bd),
        (0x0101_41cc, 0x38d1_b717),
    ] {
        e.mem.set_u32(address, bits);
    }
    for (address, bits) in [
        (0x0104_e138u32, 0x47ef_fffd_c000_0000u64),
        (0x0104_e140, 0xc7ef_fffd_c000_0000),
        (0x0109_1c00, 0x4170_0000_0000_0000),
        (0x0102_90f8, 0x3ff1_9999_a000_0000),
        (0x0101_6978, 0x3f50_624d_e000_0000),
    ] {
        e.mem.set_u64(address, bits);
    }

    for k in 0..4 {
        e.mem.set_u32(0x0101_7d10 + 4 * k, 0x7fff_ffff);
    }
}

mod span {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{spline_fitting::span, HAVOK};
    pub(crate) fn cubic_curve(e: &mut Engine) -> (Ptr, Ptr) {
        let knots = float_record(e, &[0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0]);
        let controls = vector_record(
            e,
            &[
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 2.0, 0.0, 0.0],
                [2.0, 3.0, 1.0, 0.0],
                [3.0, 1.0, 2.0, 0.0],
                [4.0, 0.0, 1.0, 0.0],
                [5.0, 1.0, 0.0, 0.0],
            ],
        );
        (knots, controls)
    }
    pub(crate) fn float_record(e: &mut Engine, values: &[f32]) -> Ptr {
        let words: Vec<u32> = values.iter().map(|v| v.to_bits()).collect();
        record(e, &words)
    }
    pub(crate) fn vector_record(e: &mut Engine, points: &[[f32; 4]]) -> Ptr {
        let mut words = Vec::new();
        for p in points {
            words.extend(p.iter().map(|v| v.to_bits()));
        }
        let rec = record(e, &words);
        e.mem.set_u32(rec.addr() + 4, points.len() as u32);
        e.mem.set_u32(rec.addr() + 8, points.len() as u32);
        rec
    }
    pub(crate) fn record(e: &mut Engine, words: &[u32]) -> Ptr {
        let data = e.mem.alloc(4 * words.len() as u32 + 16);
        for (k, w) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *w);
        }
        let rec = e.mem.alloc(0x40);
        e.mem.set_u32(rec, data);
        e.mem.set_u32(rec + 4, words.len() as u32);
        e.mem.set_u32(rec + 8, words.len() as u32);
        Ptr::new(rec)
    }
    #[test]
    fn knot_span_search() {
        Diff::new(entry!(
        0x00e5_3830,
        span::knot_span_search(i32, i32, f32, Ptr) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let (knots, _) = cubic_curve(e);
            args![5i32, 3i32, 1.5f32 + case.word(0) as f32, knots].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod factorial {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{spline_fitting::factorial, HAVOK};

    #[test]
    fn factorial_table_and_product() {
        Diff::new(entry!(
        0x00e5_3090,
        factorial::factorial_table_and_product(i32) -> i32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|_, case| args![[-1i32, 0, 5, 6, 10, 13][case.word(0) as usize]].to_vec())
        .run()
        .assert_same();
    }
}

mod dense_matrix {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{spline_fitting::dense_matrix as matrix, HAVOK};
    fn dense(e: &mut Engine, values: [f32; 6]) -> Ptr {
        let m = e.mem.alloc(20);
        let data = e.mem.alloc(24);
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, v.to_bits());
        }
        e.mem.set_u32(m, data);
        e.mem.set_u32(m + 4, 6);
        e.mem.set_u32(m + 8, 6);
        e.mem.set_u32(m + 12, 2);
        e.mem.set_u32(m + 16, 3);
        Ptr::new(m)
    }
    fn heap(e: &mut Engine) {
        const ROUTER: u32 = 0x7100_0000;
        e.map(ROUTER, 0x1000);
        let router = ROUTER;
        let heap = e.mem.alloc(4);
        let table = e.mem.alloc(20);
        e.mem.set_u32(router + 16, heap);
        e.mem.set_u32(heap, table);
        e.mem.set_u32(table + 16, 0x7100_1010);
        e.register(0x00c8_5750, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });
        e.register(0x00c9_08c0, |e, a| {
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register(0x00cc_0760, |e, a| Ret {
            eax: e.mem.u32(a[0] + 12),
            ..Ret::default()
        });
        e.register(0x00db_bc00, |e, a| Ret {
            eax: e.mem.u32(a[0] + 36),
            ..Ret::default()
        });
        e.register(0x00c7_b0f0, |e, a| {
            let data = e.mem.u32(a[0]);
            if data != 0 {
                e.mem.free(data);
            }
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0x8000_0000);
            Ret::default()
        });
        e.register(0x7100_1010, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
    }
    fn sparse(e: &mut Engine) -> Ptr {
        let m = e.mem.alloc(44);
        for (off, pair) in [
            (0, [2.0f32.to_bits(), (-3.0f32).to_bits()]),
            (12, [0, 1]),
            (24, [1, 0]),
        ] {
            let data = e.mem.alloc(12);
            e.mem.set_u32(data, pair[0]);
            e.mem.set_u32(data + 4, pair[1]);
            e.mem.set_u32(m + off, data);
            e.mem.set_u32(m + off + 4, 2);
            e.mem.set_u32(m + off + 8, 3);
        }
        e.mem.set_u32(m + 36, 2);
        e.mem.set_u32(m + 40, 2);
        Ptr::new(m)
    }
    #[test]
    fn element_address() {
        Diff::new(entry!(
        0x00e5_8780,
        matrix::element_address(Ptr, i32, i32) -> Ptr
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            args![a, 1i32, 2i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn columns() {
        Diff::new(entry!(
        0x00e5_87a0,
        matrix::columns(Ptr) -> u32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            e.mem.set_u32(a.addr() + 16, 3 - case.word(0));
            args![a].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn flat_address() {
        Diff::new(entry!(
        0x00e5_87b0,
        matrix::flat_address(Ptr, i32) -> Ptr
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            args![a, 3i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn element() {
        Diff::new(entry!(
        0x00e5_87c0,
        matrix::element(Ptr, i32, i32) -> f32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            args![a, 1i32, 2i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn subtract() {
        Diff::new(entry!(0x00e5_87e0, matrix::subtract(Ptr, Ptr)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn fill() {
        Diff::new(entry!(0x00e5_8820, matrix::fill_matrix(Ptr, Ptr)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let scale = e.mem.alloc(4);
                e.mem
                    .set_u32(scale, (-2.5f32 + case.word(0) as f32).to_bits());
                args![a, scale].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn flat_value() {
        Diff::new(entry!(
        0x00e5_8880,
        matrix::flat_value(Ptr, i32) -> f32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            args![a, 4i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn element_count() {
        Diff::new(entry!(
        0x00e5_8890,
        matrix::element_count(Ptr) -> i32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0, 2.0, -3.0, 4.0, 0.0, 1.0]);
            e.mem.set_u32(a.addr() + 4, 6 - 3 * case.word(0));
            e.mem.set_u32(a.addr() + 12, 2 - case.word(0));
            args![a].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn dot() {
        Diff::new(entry!(
        0x00e5_88a0,
        matrix::dot(Ptr, Ptr) -> f32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn multiply_add() {
        Diff::new(entry!(
            0x00e5_8900,
            matrix::multiply_add(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            let scale = e.mem.alloc(4);
            e.mem.set_u32(scale, (-2.5f32).to_bits());
            let c = dense(e, [8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
            args![a, b, scale, c].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn scaled_add() {
        Diff::new(entry!(0x00e5_8960, matrix::scaled_add(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                let scale = e.mem.alloc(4);
                e.mem.set_u32(scale, (-2.5f32).to_bits());
                args![a, scale, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn negate_into() {
        Diff::new(entry!(0x00e5_89a0, matrix::negate_into(Ptr, Ptr)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
                let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn negate() {
        Diff::new(entry!(0x00e5_89e0, matrix::negate(Ptr)))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
                args![a].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn new_sparse() {
        Diff::new(entry!(0x00e5_8b50, matrix::new_sparse(Ptr, u32, u32) -> Ptr))
            .family(&HAVOK)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                args![out, 2u32, 3u32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn clear_sparse() {
        Diff::new(entry!(0x00e5_8b90, matrix::clear_sparse(Ptr)))
            .goes_by_address(&[0x00c8_5750])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                let out: Ptr = Ptr::new(e.mem.alloc(44));
                heap(e);
                for off in [0, 12, 24] {
                    let p = out.addr() + off;
                    let data = e.mem.alloc(16);
                    e.mem.set_u32(p, data);
                    e.mem.set_u32(p + 4, 2);
                    e.mem.set_u32(
                        p + 8,
                        if off == 12 && case.word(0) == 0 {
                            0x8000_0004
                        } else {
                            4
                        },
                    );
                }
                args![out].to_vec()
            })
            .run()
            .assert_same();
    }
    #[test]
    fn filled() {
        Diff::new(entry!(
        0x00e5_8cf0,
        matrix::filled(Ptr, i32, i32, u32) -> Ptr
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            args![out, 2i32, 3i32 + case.word(0) as i32, 0xc020_0000u32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn unfilled() {
        Diff::new(entry!(
        0x00e5_8d90,
        matrix::unfilled(Ptr, i32, i32) -> Ptr
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            args![out, 3i32 + case.word(0) as i32, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn copy_matrix() {
        Diff::new(entry!(
        0x00e5_8df0,
        matrix::copy_matrix(Ptr, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00e5_8890, 0x00c8_5750, 0x00c9_08c0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            args![out, a].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn difference() {
        Diff::new(entry!(
        0x00e5_8e80,
        matrix::difference(Ptr, Ptr, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00e5_8df0, 0x00e5_87e0])
        .control_words(super::ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = dense(
                e,
                [
                    if case.word(0) == 0 {
                        f32::from_bits(0x3f80_0000)
                    } else {
                        f32::from_bits(0xbf80_0000)
                    },
                    f32::from_bits(0x3f80_0001),
                    -2.5,
                    f32::from_bits(0x4b00_0001),
                    f32::from_bits(0xbf80_0001),
                    1.375,
                ],
            );
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            let b = dense(
                e,
                [
                    f32::from_bits(0x3380_0000),
                    f32::from_bits(0x33c0_0000),
                    2.5,
                    f32::from_bits(0x3f00_0000),
                    f32::from_bits(0x3380_0000),
                    0.125,
                ],
            );
            args![a, out, b].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn append_sparse() {
        Diff::new(entry!(
        0x00e5_8c30,
        matrix::append_sparse(Ptr, u32, u32, f32) -> u32
        ))
        .goes_by_address(&[0x00c8_5750])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let sp = sparse(e);
            heap(e);
            args![sp, 1u32, 0u32, 0.5f32 - case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn normal_product() {
        Diff::new(entry!(
            0x00e5_8a20,
            matrix::normal_product(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        // Compare the scalar or first matrix word without adjacent caller arguments.
        .stack_bytes(4)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let sp = sparse(e);
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            let c = dense(e, [8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
            args![sp, a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn cleared_product() {
        Diff::new(entry!(
            0x00e5_8b10,
            matrix::cleared_product(Ptr, Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        // Compare the scalar or first matrix word without adjacent caller arguments.
        .stack_bytes(4)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let sp = sparse(e);
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            let c = dense(e, [8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
            args![sp, a, b, c].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn new_product() {
        Diff::new(entry!(
        0x00e5_8ea0,
        matrix::new_product(Ptr, Ptr, Ptr) -> Ptr
        ))
        // Compare the scalar or first matrix word without adjacent caller arguments.
        .stack_bytes(4)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let sp = sparse(e);
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            args![sp, out, a].to_vec()
        })
        .goes_by_address(&[
            0x00e5_87a0,
            0x00e5_8cf0,
            0x00db_bc00,
            0x00e5_8a20,
            0x00c7_b0f0,
            0x00cc_0760,
        ])
        .run()
        .assert_same();
    }
    #[test]
    fn solve() {
        Diff::new(entry!(
        0x00e5_8f10,
        matrix::solve(Ptr, Ptr, Ptr, Ptr, i32, f32) -> Ptr
        ))
        // Compare the scalar or first matrix word without adjacent caller arguments.
        .stack_bytes(4)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let sp = sparse(e);
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            e.mem.set_u32(a.addr() + 16, 1);
            e.mem.set_u32(b.addr() + 16, 1);
            args![out, sp, a, b, 8i32, 0.001f32].to_vec()
        })
        .goes_by_address(&[
            0x00e5_8ea0,
            0x00e5_8e80,
            0x00c7_b0f0,
            0x00e5_8df0,
            0x00e5_8d90,
            0x00db_bc00,
            0x00e5_88a0,
            0x00e5_8b10,
            0x00e5_8960,
            0x00e5_8900,
            0x00cc_0760,
        ])
        .run()
        .assert_same();
    }
    #[test]
    fn solve_columns() {
        Diff::new(entry!(
        0x00e5_90f0,
        matrix::solve_columns(Ptr, Ptr, Ptr, Ptr, i32, f32) -> Ptr
        ))
        // The convergence flag occupies one byte next to an unrelated temporary float.
        .stack_bytes(1)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let sp = sparse(e);
            let a = dense(e, [5.0 + case.word(0) as f32, 2.0, -3.0, 4.0, 0.0, 1.0]);
            let out: Ptr = Ptr::new(e.mem.alloc(44));
            heap(e);
            let b = dense(e, [1.0, -1.0, 2.5, 0.25, 4.0, 8.0]);
            args![out, sp, a, b, 8i32, 0.001f32].to_vec()
        })
        .goes_by_address(&[
            0x00e5_8d90,
            0x00e5_87a0,
            0x00e5_8780,
            0x00e5_87b0,
            0x00e5_87c0,
            0x00e5_8f10,
            0x00c7_b0f0,
            0x00cc_0760,
        ])
        .run()
        .assert_same();
    }
}

mod knot_search {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{spline_fitting::knot_search as knots, HAVOK};
    fn knots_table(e: &mut Engine) -> Ptr {
        let a = e.mem.alloc(32);
        let table = e.mem.alloc(12);
        e.mem.set_u32(table, a);
        e.mem.set_u32(table + 4, 8);
        e.mem.set_u32(table + 8, 8);
        for (i, v) in [0.0f32, 0.0, 0.25, 0.5, 0.5, 0.5, 1.0, 1.0]
            .iter()
            .enumerate()
        {
            e.mem.set_u32(a + 4 * i as u32, v.to_bits());
        }
        Ptr::new(table)
    }
    #[test]
    fn lower_bound() {
        Diff::new(entry!(
        0x00e5_4750,
        knots::lower_bound(f32, Ptr, i32) -> i32
        ))
        .family(&HAVOK)
        .float_sweep(32)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let t = knots_table(e);
            args![0.5f32 + case.word(0) as f32, t, 7i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn multiplicity() {
        Diff::new(entry!(
        0x00e5_47d0,
        knots::multiplicity(i32, i32, Ptr) -> i32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let t = knots_table(e);
            args![4i32 - case.word(0) as i32, 7i32, t].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn distinct_count() {
        Diff::new(entry!(
        0x00e5_4840,
        knots::distinct_count(Ptr, i32) -> i32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let t = knots_table(e);
            args![t, 7i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn mark_change() {
        Diff::new(entry!(
        0x00e5_48f0,
        knots::mark_change(Ptr, i32, Ptr, i32) -> Ptr
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let t = knots_table(e);
            let out: Ptr = Ptr::new(e.mem.alloc(1));
            args![out, 5i32 - case.word(0) as i32, t, 7i32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn minimum_index() {
        Diff::new(entry!(
        0x00e5_4930,
        knots::minimum_index(Ptr, i32) -> i32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let t = knots_table(e);
            args![t, 8i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::spline_fitting::vector as vectors;
    use engine_typed::havok::{spline_fitting::vector, HAVOK};
    pub(crate) fn vector(e: &mut Engine, lanes: [f32; 4]) -> Ptr {
        let p = e.mem.alloc(16);
        for (k, v) in lanes.iter().enumerate() {
            e.mem.set_f32(p + 4 * k as u32, *v);
        }
        Ptr::new(p)
    }

    pub(crate) fn crt(e: &mut Engine) {
        e.register(0x00ec_9e10, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).ceil(),
            ..Ret::default()
        });
        e.register(0x00ec_6040, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
            ..Ret::default()
        });
    }
    pub(crate) fn float_record(e: &mut Engine, values: &[f32]) -> Ptr {
        let words: Vec<u32> = values.iter().map(|v| v.to_bits()).collect();
        record(e, &words)
    }
    pub(crate) fn record(e: &mut Engine, words: &[u32]) -> Ptr {
        let data = e.mem.alloc(4 * words.len() as u32 + 16);
        for (k, w) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * k as u32, *w);
        }
        let rec = e.mem.alloc(0x40);
        e.mem.set_u32(rec, data);
        e.mem.set_u32(rec + 4, words.len() as u32);
        e.mem.set_u32(rec + 8, words.len() as u32);
        Ptr::new(rec)
    }
    #[test]
    fn add_components() {
        Diff::new(entry!(
        0x00e5_31a0,
        vectors::add_components(Ptr, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.5 - case.word(0) as f32, -2.0, 0.0, 8.0]);
            let b = vector(e, [0.25, 0.5, -4.0, 0.75]);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn subtract_components() {
        Diff::new(entry!(
        0x00e5_31d0,
        vectors::subtract_components(Ptr, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.5 - case.word(0) as f32, -2.0, 0.0, 8.0]);
            let b = vector(e, [0.25, 0.5, -4.0, 0.75]);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn scale_components() {
        Diff::new(entry!(
        0x00e5_3200,
        vectors::scale_components(Ptr, f32) -> Ptr
        ))
        .family(&HAVOK)
        .float_sweep(32)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.5 - case.word(0) as f32, -2.0, 0.0, 8.0]);
            args![a, -2.0f32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn divide_components() {
        Diff::new(entry!(
        0x00e5_3230,
        vectors::divide_components(Ptr, f32) -> Ptr
        ))
        .family(&HAVOK)
        .float_sweep(32)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.5 - case.word(0) as f32, -2.0, 0.0, 8.0]);
            args![a, -2.0f32].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn dot_product() {
        Diff::new(entry!(
        0x00e5_35a0,
        vectors::dot_product(Ptr, Ptr) -> f32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.5 - case.word(0) as f32, -2.0, 0.0, 8.0]);
            let b = vector(e, [0.25, 0.5, -4.0, 0.75]);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    }
    #[test]
    fn angle_cosine() {
        Diff::new(entry!(
        0x00e5_4b50,
        vectors::angle_cosine(Ptr, Ptr)->f32
        ))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            crt(e);
            let first = vector(e, [1.0 - case.word(0) as f32, 0.0, 0.0, 0.0]);
            let second = vector(e, [1.0, 1.0, 0.0, 0.0]);
            args![first, second].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vector_sum_into_a_result() {
        Diff::new(entry!(
        0x00e5_3260,
        vector::vector_sum_into_a_result(Ptr, Ptr, Ptr) -> Ptr
        ))
        .family(&HAVOK)
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(
                e,
                [
                    if case.word(0) == 0 {
                        f32::from_bits(0x3f80_0000)
                    } else {
                        f32::from_bits(0xbf80_0000)
                    },
                    f32::from_bits(0x3f80_0001),
                    f32::from_bits(0x4b00_0001),
                    f32::from_bits(0xbf80_0001),
                ],
            );
            let b = vector(
                e,
                [
                    f32::from_bits(0x3380_0000),
                    f32::from_bits(0x33c0_0000),
                    f32::from_bits(0x3f00_0000),
                    f32::from_bits(0xb380_0000),
                ],
            );
            let r = vector(e, [0.0; 4]);
            args![a, r, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vector_difference_into_a_result() {
        Diff::new(
            entry!(0x00e5_32b0, vector::vector_difference_into_a_result(Ptr, Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(
                e,
                [
                    if case.word(0) == 0 {
                        f32::from_bits(0x3f80_0000)
                    } else {
                        f32::from_bits(0xbf80_0000)
                    },
                    f32::from_bits(0x3f80_0001),
                    f32::from_bits(0x4b00_0001),
                    f32::from_bits(0xbf80_0001),
                ],
            );
            let b = vector(
                e,
                [
                    f32::from_bits(0x3380_0000),
                    f32::from_bits(0x33c0_0000),
                    f32::from_bits(0x3f00_0000),
                    f32::from_bits(0x3380_0000),
                ],
            );
            let r = vector(e, [0.0; 4]);
            args![a, r, b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vector_times_scalar_into_a_result() {
        Diff::new(
            entry!(0x00e5_3300, vector::vector_times_scalar_into_a_result(Ptr, Ptr, f32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.0 - case.word(0) as f32, 2.0, 3.0, 4.0]);
            let r = vector(e, [0.0; 4]);
            args![a, r, 3.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vector_over_scalar_into_a_result() {
        Diff::new(
            entry!(0x00e5_3350, vector::vector_over_scalar_into_a_result(Ptr, Ptr, f32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let a = vector(e, [1.0 - case.word(0) as f32, 2.0, 3.0, 4.0]);
            let r = vector(e, [0.0; 4]);
            args![a, r, 4.0f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn vector_ceiling_calls_the_crt_from_the_last_component() {
        Diff::new(entry!(
        0x00e5_34c0,
        vector::vector_ceiling_calls_the_crt_from_the_last_component(Ptr, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00ec_9e10])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            crt(e);
            let a = vector(e, [0.2 - case.word(0) as f32, -0.5, 1.0, 2.1]);
            let d = vector(e, [0.0; 4]);
            args![a, d].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn next_changed_knot() {
        Diff::new(entry!(
        0x00e5_4bd0,
        vector::next_changed_knot(i32, Ptr, i32) -> i32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let knots = float_record(e, &[0.125, 0.125, 1.375, 1.375, 2.625]);
            args![case.word(0) * 2, knots, 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_a_word_from_an_array() {
        Diff::new(entry!(
            0x00e5_4c10,
            vector::remove_a_word_from_an_array(i32, Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let a = record(e, &[10, 20, 30, 40]);
            args![1 + case.word(0), a].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod binomial {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{spline_fitting::binomial, HAVOK};

    #[test]
    fn binomial_coefficient() {
        Diff::new(entry!(
        0x00e5_3130,
        binomial::binomial_coefficient(i32, i32) -> i32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|_, case| args![5 + case.word(0), 2].to_vec())
        .run()
        .assert_same();
    }
}

mod vector_set {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::{spline_fitting::vector_set, HAVOK};
    pub(crate) fn vector(e: &mut Engine, lanes: [f32; 4]) -> Ptr {
        let p = e.mem.alloc(16);
        for (k, v) in lanes.iter().enumerate() {
            e.mem.set_f32(p + 4 * k as u32, *v);
        }
        Ptr::new(p)
    }

    #[test]
    fn vector_set_stores_the_four_components_and_quiets_nans() {
        Diff::new(entry!(
0x00e5_3160,
vector_set::vector_set_stores_the_four_components_and_quiets_nans(Ptr, f32, f32, f32, f32) -> Ptr
)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[Input::Of(&[0,1])]).setup(|e,case|{
        let v = vector(e, [9.0; 4]);
        args![v, 1.0f32-case.word(0) as f32, 2.0f32, 3.0f32, f32::from_bits(0x7f80_0001)].to_vec()
}).run().assert_same();
    }
}
