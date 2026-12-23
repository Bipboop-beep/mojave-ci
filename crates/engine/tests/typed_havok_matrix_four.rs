//! Four-by-four matrix operations, intersections and constraint registry entries.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{matrix_four, HAVOK};
fn matrices(e: &mut Engine, mode: u32) -> [u32; 4] {
    for p in [0x0104_da4c, 0x0101_1d78, 0x010c_7160] {
        e.map(p, 16);
    }
    e.mem.set_f32(0x0104_da4c, 1.192_092_9e-7);
    let a = e.mem.alloc(64);
    let b = e.mem.alloc(64);
    let c = e.mem.alloc(64);
    let out = e.mem.alloc(64);
    for i in 0..16 {
        let bits = match mode {
            0 => {
                if i % 5 == 0 {
                    0x3f80_0000
                } else {
                    0
                }
            }
            1 => 0x4000_0000,
            2 => {
                if i % 5 == 0 {
                    0x4040_0000
                } else {
                    0x3eaa_aaab + i * 33
                }
            }
            3 => [0x7f80_0001, 0x8000_0000, 0x3f80_0000, 0x3f00_0000][(i % 4) as usize],
            _ => {
                if i % 5 == 0 {
                    0x4000_0000
                } else {
                    0x3f00_0000
                }
            }
        };
        e.mem.set_u32(a + i * 4, bits);
        e.mem.set_u32(
            b + i * 4,
            if i % 5 == 0 {
                0x3f80_0000
            } else {
                0x3d00_0000 + i
            },
        );
        e.mem.set_u32(c + i * 4, 0x3f00_0000 + i * 0x1234);
        e.mem.set_u32(out + i * 4, 0xa5a5_a5a5);
    }
    [a, b, c, out]
}
fn planes(e: &mut Engine, mode: u32) -> Vec<u32> {
    let [a, b, c, out] = matrices(e, mode);
    for (p, lane) in [(a, 0), (b, 1), (c, 2)] {
        for i in 0..4 {
            e.mem.set_f32(
                p + 4 * i,
                if i == 3 {
                    -2.0
                } else if i == lane && mode != 1 {
                    1.0
                } else {
                    0.0
                },
            );
        }
    }
    e.register_double(0x00cd_4f10, move |_, _| Ret {
        eax: u32::from(mode == 1),
        ..Ret::default()
    });
    vec![a, b, c, out]
}

#[test]
fn scale_into() {
    Diff::new(entry!(0x00de_88a0, matrix_four::scale_into(Ptr, Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, b, c, _] = matrices(e, mode);
            vec![a, if mode == 4 { a } else { c }, b]
        })
        .run()
        .assert_same();
}

#[test]
fn invert_four() {
    Diff::new(entry!(0x00de_8910, matrix_four::invert_four(Ptr, f32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, _, _] = matrices(e, mode);
            vec![a, 0x3586_37bd]
        })
        .run()
        .assert_same();
}

#[test]
fn add_four() {
    Diff::new(entry!(0x00de_8c90, matrix_four::add_four(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, b, _, _] = matrices(e, mode);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn subtract_four() {
    Diff::new(entry!(0x00de_8ce0, matrix_four::subtract_four(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, b, _, _] = matrices(e, mode);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn scale_rows() {
    Diff::new(entry!(0x00de_8d30, matrix_four::scale_rows(Ptr, Ptr)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let [a, _, c, _] = matrices(e, mode);
            vec![a, c]
        })
        .run()
        .assert_same();
}

#[test]
fn product_four() {
    Diff::new(entry!(
        0x00de_8da0,
        matrix_four::product_four(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, out] = matrices(e, mode);
        vec![if mode == 4 { b } else { out }, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn inverse_transform_product() {
    Diff::new(entry!(
        0x00de_9140,
        matrix_four::inverse_transform_product(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, out] = matrices(e, mode);
        vec![out, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn product_inverse() {
    Diff::new(entry!(
        0x00de_9270,
        matrix_four::product_inverse(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let [a, b, _, out] = matrices(e, mode);
        vec![out, a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn intersect_planes() {
    Diff::new(entry!(0x00de_92d0, matrix_four::intersect_planes(Ptr, Ptr, Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            planes(e, mode)
        })
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .run()
        .assert_same();
}
