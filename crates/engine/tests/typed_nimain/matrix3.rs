//! Differential tests for `NiMatrix3` (`00a582f0`..`00a59a90`), including 24-bit vs 53-bit
//! rounding coverage across the matrix arithmetic and eigensolver routines.

use super::math::map_atan2_constants;
use super::math_world::{constants, crt, with_cw, ROUNDING_BY_THREAD, WORKER_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{matrix3, NIMAIN};

const ONE_DOUBLE: u32 = 0x0101_2070;
const FOUR_DOUBLE: u32 = 0x0101_db80;
const ANGLE_OFFSET_DOUBLE: u32 = 0x0101_2060;
const PI_FLOAT: u32 = 0x0109_afc0;
const HALF_PI_FLOAT: u32 = 0x011a_9444;
const AXIS_EPSILON: u32 = 0x0109_59f4;
const ZERO_EPSILON: u32 = 0x0109_afc4;

const CRT_SQRT: u32 = 0x00ec_6040;
const CRT_ASIN: u32 = 0x00ec_9650;
const CRT_ACOS: u32 = 0x00ec_a1d0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const FAKE_READ: u32 = 0x00ff_29d0;
const FAKE_WRITE: u32 = 0x00ff_29d4;

fn map_matrix3_constants(e: &mut Engine) {
    constants(e);
    map_atan2_constants(e);
    for page in [0x0101_2000u32, 0x0101_d000, 0x0109_5000, 0x011a_9000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    e.mem.set_f64(FOUR_DOUBLE, 4.0);
    e.mem.set_f64(ANGLE_OFFSET_DOUBLE, 0.0);
    e.mem.set_f32(PI_FLOAT, std::f32::consts::PI);
    e.mem.set_f32(HALF_PI_FLOAT, std::f32::consts::FRAC_PI_2);
    e.mem.set_f32(AXIS_EPSILON, 1.0e-6);
    e.mem.set_f32(ZERO_EPSILON, 1.0e-8);
}

fn write_f32s(e: &mut Engine, at: u32, vals: &[f32]) {
    for (i, &v) in vals.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, v);
    }
}

#[test]
fn matrix3_transform_vertices_and_transpose_times() {
    Diff::new(entry!(
        0x00a5_82f0,
        matrix3::transform_vertices(Ptr, Ptr, u32, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 5]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let m = e.mem.alloc(0x24);
        write_f32s(
            e,
            m,
            &[
                0.7123456,
                -0.33333334,
                0.6180339,
                0.2345678,
                0.9123456,
                -0.14159265,
                -0.456789,
                0.5678901,
                0.8765432,
            ],
        );
        let t = e.mem.alloc(0xc);
        write_f32s(e, t, &[10.123456, -20.654321, 30.333334]);
        let count = c.word(0);
        let src = e.mem.alloc(12 * count.max(1));
        for i in 0..count.max(1) {
            write_f32s(
                e,
                src + 12 * i,
                &[
                    1.1 + i as f32 * 0.37,
                    -2.2 + i as f32 * 0.71,
                    3.3 - i as f32 * 0.19,
                ],
            );
        }
        let dst = if c.word(1) == 0 {
            e.mem.alloc(12 * count.max(1))
        } else {
            src
        };
        vec![m, t, count, src, dst]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_88a0,
        matrix3::transpose_times(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let a = e.mem.alloc(0x24);
        let b = e.mem.alloc(0x24);
        write_f32s(
            e,
            a,
            &[
                0.7123456,
                -0.33333334,
                0.6180339,
                0.2345678,
                0.9123456,
                -0.14159265,
                -0.456789,
                0.5678901,
                0.8765432,
            ],
        );
        write_f32s(
            e,
            b,
            &[
                0.9876543,
                0.1234567,
                -0.22222222,
                0.44444445,
                0.7777778,
                0.11111111,
                -0.33333334,
                0.6666667,
                0.5555556,
            ],
        );
        let res = if c.word(0) == 0 { e.mem.alloc(0x24) } else { a };
        vec![a, res, b]
    })
    .run()
    .assert_same();
}

#[test]
fn matrix3_to_angle_axis() {
    Diff::new(entry!(
        0x00a5_8550,
        matrix3::to_angle_axis(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_SQRT, CRT_ACOS])
    .control_words(ROUNDING_BY_THREAD)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        map_matrix3_constants(e);
        crt(e);
        let m = e.mem.alloc(0x24);
        let vals: [f32; 9] = match c.word(0) {
            // General rotation
            0 => [
                0.8660254,
                -0.3535534,
                0.3535534,
                0.5,
                0.61237246,
                -0.61237246,
                0.0,
                0.70710677,
                0.70710677,
            ],
            // Identity (trace >= 3, angle = 0)
            1 => [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            // Half-turn around (0.6, 0.8, 0) -> no negation needed
            2 => [-0.28, 0.96, 0.0, 0.96, 0.28, 0.0, 0.0, 0.0, -1.0],
            // Half-turn around (0.6, 0.0, -0.8) -> needs z negated
            3 => [-0.28, 0.0, -0.96, 0.0, -1.0, 0.0, -0.96, 0.0, 0.28],
            // Half-turn around (0.6, -0.48, -0.64) -> needs z and y negated
            4 => [
                -0.28, -0.576, -0.768, -0.576, -0.5392, 0.6144, -0.768, 0.6144, -0.1808,
            ],
            // Trace <= -1 (clamped to pi)
            5 => [-1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0],
            // NaN entry
            _ => [f32::NAN, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        };
        write_f32s(e, m, &vals);
        let angle = e.mem.alloc(4);
        let x = e.mem.alloc(4);
        let y = e.mem.alloc(4);
        let z = e.mem.alloc(4);
        vec![m, angle, x, y, z]
    })
    .run()
    .assert_same();
}

#[test]
fn matrix3_tridiagonalize_ql_and_eigen_solve() {
    Diff::new(entry!(
        0x00a5_8990,
        matrix3::tridiagonalize(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_SQRT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        map_matrix3_constants(e);
        crt(e);
        let m = e.mem.alloc(0x24);
        let vals: [f32; 9] = match c.word(0) {
            // |m02| < 1e-8
            0 => [2.0, 1.5, 1.0e-10, 1.5, 3.0, 0.5, 1.0e-10, 0.5, 4.0],
            // |m02| >= 1e-8 (Householder rotation)
            1 => [
                2.123456, 1.3333334, 0.7123456, 1.3333334, 3.618_034, -0.9876543, 0.7123456,
                -0.9876543, 4.2345678,
            ],
            // NaN m02
            _ => [1.0, 2.0, f32::NAN, 2.0, 3.0, 4.0, f32::NAN, 4.0, 5.0],
        };
        write_f32s(e, m, &vals);
        let d = e.mem.alloc(0xc);
        let s = e.mem.alloc(0x8);
        vec![m, d, s]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_8b00,
        matrix3::ql_algorithm(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_SQRT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        map_matrix3_constants(e);
        crt(e);
        let m = e.mem.alloc(0x24);
        write_f32s(e, m, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        let d = e.mem.alloc(0xc);
        let s = e.mem.alloc(0x8);
        match c.word(0) {
            // e0 negligible, e1 non-negligible, d1 > d2
            0 => {
                write_f32s(e, d, &[1.0, 5.0, 2.0]);
                write_f32s(e, s, &[0.0, 1.5]);
            }
            // e0 negligible, e1 negligible
            1 => {
                write_f32s(e, d, &[1.0, 2.0, 3.0]);
                write_f32s(e, s, &[0.0, 0.0]);
            }
            // e1 negligible, e0 non-negligible, d0 < d1
            2 => {
                write_f32s(e, d, &[1.0, 4.0, 7.0]);
                write_f32s(e, s, &[2.0, 0.0]);
            }
            // Full multi-iteration implicit shift (g >= 0)
            3 => {
                write_f32s(e, d, &[1.123456, 3.654321, 2.3333334]);
                write_f32s(e, s, &[0.7123456, -1.2345679]);
            }
            // Full multi-iteration implicit shift (g < 0)
            4 => {
                write_f32s(e, d, &[4.5, 1.25, 3.75]);
                write_f32s(e, s, &[1.3333334, 0.8765432]);
            }
            // NaN causes all 32 iterations to run and return false
            _ => {
                write_f32s(e, d, &[f32::NAN, 1.0, 2.0]);
                write_f32s(e, s, &[1.0, 1.0]);
            }
        }
        vec![m, d, s]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9980,
        matrix3::eigen_solve_symmetric(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_SQRT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        map_matrix3_constants(e);
        crt(e);
        let m = e.mem.alloc(0x24);
        let vals: [f32; 9] = if c.word(0) == 0 {
            [2.0, 0.5, 0.0, 0.5, 3.0, 0.25, 0.0, 0.25, 4.0]
        } else {
            [
                2.123456, 1.3333334, 0.7123456, 1.3333334, 3.618_034, -0.9876543, 0.7123456,
                -0.9876543, 4.2345678,
            ]
        };
        write_f32s(e, m, &vals);
        let evals = e.mem.alloc(0xc);
        let evecs = e.mem.alloc(0x24);
        vec![m, evals, evecs]
    })
    .run()
    .assert_same();
}

#[test]
fn matrix3_euler_angles() {
    Diff::new(entry!(
        0x00a5_92c0,
        matrix3::to_euler_angles_xyz(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_ASIN])
    .control_words(ROUNDING_BY_THREAD)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        map_matrix3_constants(e);
        if c.word(1) != 0 {
            e.mem.set_f64(ANGLE_OFFSET_DOUBLE, 0.25);
        }
        crt(e);
        let m = e.mem.alloc(0x24);
        let vals: [f32; 9] = match c.word(0) {
            0 => [
                0.7123456,
                -0.33333334,
                0.5123456,
                0.2345678,
                0.9123456,
                -0.14159265,
                -0.456789,
                0.5678901,
                0.8765432,
            ],
            1 => [0.0, 0.0, 1.0, 0.5, 0.8660254, 0.0, -0.8660254, 0.5, 0.0],
            2 => [0.0, 0.0, -1.0, 0.5, 0.8660254, 0.0, 0.8660254, -0.5, 0.0],
            _ => [1.0, 0.0, f32::NAN, 0.5, 0.5, 0.0, 0.0, 0.0, 1.0],
        };
        write_f32s(e, m, &vals);
        let x = e.mem.alloc(4);
        let y = e.mem.alloc(4);
        let z = e.mem.alloc(4);
        vec![m, x, y, z]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9400,
        matrix3::to_euler_angles_zxy(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CRT_ASIN])
    .control_words(ROUNDING_BY_THREAD)
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        map_matrix3_constants(e);
        if c.word(1) != 0 {
            e.mem.set_f64(ANGLE_OFFSET_DOUBLE, 0.25);
        }
        crt(e);
        let m = e.mem.alloc(0x24);
        let vals: [f32; 9] = match c.word(0) {
            0 => [
                0.7123456,
                -0.33333334,
                0.5123456,
                0.2345678,
                0.9123456,
                -0.14159265,
                -0.456789,
                0.4123456,
                0.8765432,
            ],
            1 => [0.8660254, 0.0, 0.5, 0.0, 0.0, 1.0, 0.5, 1.0, 0.0],
            2 => [0.8660254, 0.0, 0.5, 0.0, 0.0, -1.0, 0.5, -1.0, 0.0],
            _ => [1.0, 0.0, 0.5, 0.0, 1.0, 0.0, 0.0, f32::NAN, 1.0],
        };
        write_f32s(e, m, &vals);
        let z = e.mem.alloc(4);
        let x = e.mem.alloc(4);
        let y = e.mem.alloc(4);
        vec![m, z, x, y]
    })
    .run()
    .assert_same();

    const ANGLES: &[u32] = &[
        0.0f32.to_bits(),
        0.33333334f32.to_bits(),
        (-0.7123456f32).to_bits(),
        1.5707964f32.to_bits(),
    ];
    Diff::new(entry!(
        0x00a5_9540,
        matrix3::from_euler_angles_xyz(Ptr, f32, f32, f32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0043_f8d0, 0x0068_15c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(ANGLES), Input::Of(ANGLES), Input::Of(ANGLES)])
    .setup(|e, c| vec![e.mem.alloc(0x24), c.word(0), c.word(1), c.word(2)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9660,
        matrix3::from_euler_angles_zxy(Ptr, f32, f32, f32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0043_f8d0, 0x0068_15c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(ANGLES), Input::Of(ANGLES), Input::Of(ANGLES)])
    .setup(|e, c| vec![e.mem.alloc(0x24), c.word(0), c.word(1), c.word(2)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9780,
        matrix3::from_euler_angles_zyx(Ptr, f32, f32, f32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0043_f8d0, 0x0068_15c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(ANGLES), Input::Of(ANGLES), Input::Of(ANGLES)])
    .setup(|e, c| vec![e.mem.alloc(0x24), c.word(0), c.word(1), c.word(2)])
    .run()
    .assert_same();
}

#[test]
fn matrix3_snap_viewer_and_binary_io() {
    Diff::new(entry!(0x00a5_98a0, matrix3::snap(Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            map_matrix3_constants(e);
            let m = e.mem.alloc(0x24);
            let words: [u32; 9] = [
                0.0f32.to_bits(),
                (-0.0f32).to_bits(),
                1.0e-9f32.to_bits(),
                (-1.0e-8f32).to_bits(),
                1.1e-8f32.to_bits(),
                1.0f32.to_bits(),
                f32::NAN.to_bits(),
                f32::INFINITY.to_bits(),
                (-5.0e-9f32).to_bits(),
            ];
            for (i, &w) in words.iter().enumerate() {
                e.mem.set_u32(m + 4 * i as u32, w);
            }
            vec![m]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_98f0,
        matrix3::get_viewer_string(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let m = e.mem.alloc(0x24);
        write_f32s(e, m, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        let prefix = e.mem.alloc(0x10);
        e.mem
            .write(prefix, if c.word(0) == 0 { b"\0" } else { b"rot\0" });
        vec![m, prefix]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_9a30, matrix3::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let seq = std::rc::Rc::new(std::cell::Cell::new(0x3f80_0000u32));
            let s = seq.clone();
            e.register_double(FAKE_READ, move |e, a| {
                let v = s.get();
                s.set(v + 0x0010_0000);
                e.mem.set_u32(a[1], v);
                a[2].into_ret()
            });
            let m = e.mem.alloc(0x24);
            let stream = e.mem.alloc(0x260);
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + 4, 4);
            e.mem.set_u32(input + 8, FAKE_READ);
            e.mem.set_u32(stream + 0x24c, input);
            vec![m, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_9a90, matrix3::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            map_matrix3_constants(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let m = e.mem.alloc(0x24);
            write_f32s(e, m, &[1.0e-9, 1.0, 2.0, -5.0e-9, 3.0, 4.0, 5.0, 6.0, 7.0]);
            let stream = e.mem.alloc(0x260);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 4, 16);
            e.mem.set_u32(output + 0xc, FAKE_WRITE);
            e.mem.set_u32(stream + 0x250, output);
            vec![m, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn matrix3_distinguishes_24_bit_and_53_bit_rounding() {
    let run = |cw: u16| -> [u32; 3] {
        let mut e = Engine::new();
        let m = e.mem.alloc(0x24);
        write_f32s(
            &mut e,
            m,
            &[
                0.7123456,
                -0.33333334,
                0.6180339,
                0.2345678,
                0.9123456,
                -0.14159265,
                -0.456789,
                0.5678901,
                0.8765432,
            ],
        );
        let t = e.mem.alloc(0xc);
        write_f32s(&mut e, t, &[10.123456, -20.654321, 30.333334]);
        let src = e.mem.alloc(0xc);
        write_f32s(&mut e, src, &[1.1111112, -2.2222223, 3.3333335]);
        let dst = e.mem.alloc(0xc);
        with_cw(cw, || {
            matrix3::transform_vertices(
                &mut e,
                Ptr::new(m),
                Ptr::new(t),
                1,
                Ptr::new(src),
                Ptr::new(dst),
            );
        });
        [e.mem.u32(dst), e.mem.u32(dst + 4), e.mem.u32(dst + 8)]
    };
    assert_ne!(run(MAIN_THREAD), run(WORKER_THREAD));
}

#[test]
fn matrix3_scale_matches_translation() {
    Diff::new(entry!(0x00a8_5520, matrix3::scale(Ptr, Ptr, f32) -> Ptr))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(
            const {
                &[
                    0.0f32.to_bits(),
                    1.0f32.to_bits(),
                    (-2.333_333_3f32).to_bits(),
                    0.333_333_34f32.to_bits(),
                    0x7f80_0001,
                ]
            },
        )])
        .setup(|e, c| {
            let m = e.mem.alloc(0x24);
            let out = e.mem.alloc(0x24);
            write_f32s(
                e,
                m,
                &[
                    0.7123456,
                    -0.33333334,
                    0.6180339,
                    1.2345678,
                    -2.9123456,
                    0.14159265,
                    -0.456789,
                    3.5678901,
                    0.8765432,
                ],
            );
            vec![m, out, c.word(0)]
        })
        .run()
        .assert_same();
}
