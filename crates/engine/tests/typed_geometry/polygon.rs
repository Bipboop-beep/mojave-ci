use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{polygon, GEOMETRY};

use engine_typed::{pathing::layout::SimpleArray, shader::layout::NiTArray};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family(&leaf::LEAVES)
        // The native array movers copy the elements directly instead of calling memmove.
        .ignore_calls(&[0x00ec_7230])
        .family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn array(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    let p = e.mem.alloc(16);
    let buf = e.mem.alloc(128);
    let table = e.mem.alloc(12);
    e.mem.set_u32(p, table);
    e.mem.set_u32(table + 4, 0x0304_7000);
    e.mem.set_u32(table + 8, 0x0304_7010);
    e.register(0x0304_7000, |e, _| ret(e.mem.alloc(128)));
    e.register(0x0304_7010, |_, _| ret(0));
    e.mem.set_u32(p + 4, buf);
    e.mem.set_u32(p + 8, size);
    e.mem.set_u32(p + 12, capacity);
    for i in 0..32 {
        e.mem.set_u32(buf + 4 * i, 0x7130_0000 + i);
    }
    p
}
fn init(e: &mut Engine, a: &[u32]) -> Ret {
    let buf = e.mem.alloc(64);
    e.mem.set_u32(a[0] + 4, buf);
    e.mem.set_u32(a[0] + 8, 0);
    e.mem.set_u32(a[0] + 12, 8);
    ret(a[0])
}
fn world(e: &mut Engine, mode: u32) -> u32 {
    for (addr, value) in [(0x0101_1588, 0.5f64), (0x0101_1590, 2.), (0x0101_2060, 0.)] {
        e.map(addr, 8);
        e.mem.set_u64(addr, value.to_bits());
    }
    e.map(0x011f_426c, 12);
    e.map(0x0101_6410, 4);
    e.mem.set_f32(0x0101_6410, 2.5);
    for a in [0x00aa_1070, 0x00aa_13e0] {
        e.register(a, |e, a| ret(e.mem.alloc(a[0].max(4))));
    }
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
    for a in [0x0069_17d0, 0x0069_2290, 0x006b_3eb0] {
        e.register(a, init);
    }
    e.register(0x0069_1820, |e, a| {
        let n = e.mem.u32(a[0] + 8);
        let b = e.mem.u32(a[0] + 4);
        let v = e.mem.u16(a[1]);
        e.mem.set_u16(b + 2 * n, v);
        e.mem.set_u32(a[0] + 8, n + 1);
        ret(n)
    });
    e.register(0x007c_b2e0, |e, a| {
        let n = e.mem.u32(a[0] + 8);
        let b = e.mem.u32(a[0] + 4);
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(b + 4 * n, v);
        e.mem.set_u32(a[0] + 8, n + 1);
        ret(n)
    });
    e.register(0x0069_dee0, |e, a| {
        let buf = e.mem.u32(a[0] + 4);
        let key = e.mem.u16(a[1]);
        ret(u32::from(
            (0..e.mem.u32(a[0] + 8)).any(|i| e.mem.u16(buf + 2 * i) == key),
        ))
    });
    e.register(0x0043_90c0, |e, a| {
        ret(u32::from(e.mem.bytes(a[0], 12) == e.mem.bytes(a[1], 12)))
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    for a in [
        0x0043_8690,
        0x00a7_4480,
        0x00a7_b630,
        0x00aa_10f0,
        0x0040_1030,
        0x0304_7020,
        0x0304_7030,
    ] {
        e.register(a, |_, a| ret(a[0]));
    }
    e.register(0x00a5_ecb0, |e, a| {
        let table = e.mem.alloc(0xe0);
        e.mem.set_u32(a[0], table);
        e.mem.set_u32(table + 0xdc, 0x0304_7020);
        ret(a[0])
    });
    let p = e.mem.alloc(64);
    let n = match mode {
        0 => 0,
        1 => 3,
        4 => 5,
        _ => 4,
    };
    let points = array(e, n, 6);
    let b = e.mem.u32(points + 4);
    let v = e.mem.u32(points);
    e.mem.set_u32(v, 0x0304_7030);
    let mut xy = [(0., 0.), (0., 4.), (4., 4.), (4., 0.), (2., 0.)];
    if mode == 3 {
        xy[..4].reverse();
    }
    if mode == 5 {
        xy[3] = (1., 3.);
    }
    for (i, (x, y)) in (0..).zip(xy) {
        e.mem.set_f32(b + 12 * i, x);
        e.mem.set_f32(b + 12 * i + 4, y);
        e.mem.set_f32(b + 12 * i + 8, 1.25);
    }
    e.mem.set_u32(p, points);
    e.mem.set_u32(p + 0x24, n);
    p
}
fn indices(e: &mut Engine, p: u32, offset: u32, ids: &[u16]) {
    let a = array(e, u32::try_from(ids.len()).unwrap(), 8);
    let b = e.mem.u32(a + 4);
    for (i, &v) in (0..).zip(ids) {
        e.mem.set_u16(b + 2 * i, v);
    }
    e.mem.set_u32(p + offset, a);
}
#[test]
fn projection_and_area() {
    Diff::new(entry!(
        0x00c4_c530,
        polygon::transform_points(Ptr, u32, Ptr, Ptr, Ptr, Ptr)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 2]), Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let m = e.mem.alloc(52);
        for i in 0..13 {
            e.mem.set_u32(m + 4 * i, 0x3f12_3456 + i * 311);
        }
        if c.word(3) != 0 {
            e.mem.set_u32(m + 4, 0x7fa0_1234);
        }
        let points = e.mem.alloc(48);
        for i in 0..12 {
            e.mem.set_u32(points + 4 * i, 0xbf80_0000 + i * 311);
        }
        vec![
            m,
            c.word(0),
            points,
            e.mem.alloc(24) * c.word(1),
            points + 24,
            e.mem.alloc(24) * c.word(2),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_dcf0,
        polygon::orientation(Ptr, f32, f32, f32, f32, f32, f32, f32, f32, f32) -> i32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 0xbf80_0000, 0x3f80_0000, 0x7fa0_1234])])
    .setup(|_, c| vec![0, 0, 0, 1, 1.0f32.to_bits(), 0, 2, 0, c.word(0), 3])
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_d9d0, polygon::signed_area(Ptr) -> f32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_cf00, polygon::flatten(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_ce00, polygon::center(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_cdc0, polygon::prepare(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_db20, polygon::build_outline(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            if c.word(0) == 1 {
                indices(e, p, 4, &[]);
            }
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_e900, polygon::reverse(Ptr<SimpleArray>)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            vec![e.mem.u32(p)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_da80, polygon::triangle_area(Ptr, u32, u32, u32) -> f32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| vec![world(e, 2), 0, c.word(0), 2])
        .run()
        .assert_same();
}
#[test]
fn clipping() {
    Diff::new(entry!(0x00c4_dd60, polygon::is_ear(Ptr, u32, u32, u32) -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let p = world(e, 5);
            let id = c.word(0);
            match id {
                5 => (),
                4 => indices(e, p, 4, &[]),
                _ => indices(e, p, 4, &[u16::try_from(id).unwrap()]),
            }
            vec![p, 1, 0, 2]
        })
        .run()
        .assert_same();

    Diff::new(
        entry!(0x00c4_de80, polygon::contains_triangle(Ptr, f32, f32, u32, u32, u32) -> bool),
    )
    .with(check)
    .inputs(&[
        Input::Of(&[0, 0x3f80_0000, 0x4040_0000, 0x40a0_0000]),
        Input::Of(&[0xbf80_0000, 0x4000_0000, 0x40a0_0000]),
    ])
    .setup(|e, c| {
        let p = world(e, 2);
        indices(e, p, 8, &[0, 1, 2, 2, 3, 0]);
        e.mem.set_u32(p + 0x28, 2);
        vec![p, c.word(0), c.word(1), 0, 1, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_e0a0, polygon::contains(Ptr, f32, f32) -> bool))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 0x3f80_0000, 0x4040_0000, 0x40a0_0000]),
            Input::Of(&[0xbf80_0000, 0x4000_0000, 0x40a0_0000]),
        ])
        .setup(|e, c| {
            let p = world(e, 2);
            indices(e, p, 8, &[0, 1, 2, 2, 3, 0]);
            e.mem.set_u32(p + 0x28, 2);
            vec![p, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_cf80, polygon::triangulate(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[1, 2, 4, 5]), Input::Flag])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            if c.word(1) != 0 {
                // In the concave polygon, vertex 3 lies inside the first candidate ear.
                let outline: &[u16] = if c.word(0) == 5 { &[3] } else { &[0, 2] };
                indices(e, p, 4, outline);
            }
            vec![p]
        })
        .goes_by_address(&[0x0043_90c0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_e160, polygon::make_shape(Ptr, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = world(e, 1);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![p, 0x600]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_e1e0, polygon::make_data(Ptr) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[0x4020_0000, 0x7fa0_1234])])
        .setup(|e, c| {
            let p = world(e, 2);
            e.mem.set_u32(0x0101_6410, c.word(1));
            indices(e, p, 8, &[0, 1, 2]);
            e.mem.set_u32(p + 0x28, 1);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![p]
        })
        .run()
        .assert_same();
}
#[test]
fn lifetime() {
    Diff::new(entry!(0x00c4_ca80, polygon::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| vec![world(e, 2)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_cba0, polygon::with_points(Ptr, Ptr) -> Ptr))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let p = world(e, c.word(0));
            vec![e.mem.alloc(64), e.mem.u32(p)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_ccd0, polygon::destroy(Ptr)))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = world(e, 1);
            let o = e.mem.alloc(8);
            let v = e.mem.alloc(8);
            e.mem.set_u32(o, v);
            e.mem.set_u32(v + 4, 0x0304_7040);
            e.register(0x0304_7040, |_, _| ret(0));
            let refs = c.word(0);
            e.register_double(0x00fd_f1c4, move |_, _| ret(refs));
            e.mem.set_u32(p + 0x30, o);
            e.mem.set_u32(p + 0x28, refs);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0049_e3e0, polygon::delete(Ptr, u32) -> Ptr))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = world(e, 1);
            let o = e.mem.alloc(8);
            let v = e.mem.alloc(8);
            e.mem.set_u32(o, v);
            e.mem.set_u32(v + 4, 0x0304_7040);
            e.register(0x0304_7040, |_, _| ret(0));
            let refs = c.word(0);
            e.register_double(0x00fd_f1c4, move |_, _| ret(refs));
            e.mem.set_u32(p + 0x30, o);
            e.mem.set_u32(p + 0x28, refs);
            vec![p, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn array_changes() {
    Diff::new(entry!(
        0x00c4_e760,
        polygon::remove_point(Ptr<SimpleArray>, u32, u8)
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[4, 16, 0x401, 0x801, 0x804]),
        Input::Of(&[0, 1, 3]),
        Input::Flag,
    ])
    .setup(|e, c| vec![array(e, 4, c.word(0)), c.word(1), c.word(2)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_e9b0,
        polygon::remove_order(Ptr<SimpleArray>, u32, u8)
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[4, 16, 0x401, 0x801, 0x804]),
        Input::Of(&[0, 1, 3]),
        Input::Flag,
    ])
    .setup(|e, c| vec![array(e, 4, c.word(0)), c.word(1), c.word(2)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_eb50,
        polygon::remove_index(Ptr<SimpleArray>, u32, u8)
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[4, 16, 0x401, 0x801, 0x804]),
        Input::Of(&[0, 1, 3]),
        Input::Flag,
    ])
    .setup(|e, c| vec![array(e, 4, c.word(0)), c.word(1), c.word(2)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_c8d0,
        polygon::append(Ptr<NiTArray>, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e, 0);
        let a = array(e, 3, 4);
        e.mem.set_u16(a + 8, 4);
        e.mem.set_u16(a + 10, if c.word(0) == 0 { 4 } else { 3 });
        e.mem.set_u16(a + 12, 2);
        e.mem.set_u16(a + 14, 2);
        let b = e.mem.u32(a + 4);
        e.mem.set_u32(b + 4, 0);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_c920, polygon::resize(Ptr<NiTArray>, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 4, 6])])
        .setup(|e, c| {
            world(e, 0);
            let a = array(e, 3, 4);
            e.mem.set_u16(a + 8, 4);
            e.mem.set_u16(a + 10, if c.word(0) == 0 { 4 } else { 3 });
            e.mem.set_u16(a + 12, 2);
            e.mem.set_u16(a + 14, 2);
            let b = e.mem.u32(a + 4);
            e.mem.set_u32(b + 4, 0);
            vec![a, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn extra_data() {
    Diff::new(entry!(0x00c5_4040, polygon::copy_marks(Ptr, Ptr, Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            let p = e.mem.alloc(64);
            let marks = e.mem.alloc(48);
            e.mem.set_u32(p + 16, marks);
            e.mem.set_u16(p + 24, u16::try_from(c.word(0)).unwrap());
            e.mem.set_u32(p + 32, 73);
            e.register(0x00a7_b330, |_, _| ret(0));
            e.register(0x00c5_4b70, |_, _| ret(0));
            vec![p, e.mem.alloc(64), e.mem.alloc(16)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_4dd0, polygon::copy_bounds(Ptr, Ptr, Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            let p = e.mem.alloc(64);
            let marks = e.mem.alloc(48);
            e.mem.set_u32(p + 16, marks);
            e.mem.set_u16(p + 24, u16::try_from(c.word(0)).unwrap());
            e.mem.set_u32(p + 32, 73);
            e.register(0x00a7_b330, |_, _| ret(0));
            e.register(0x00c5_4b70, |_, _| ret(0));
            vec![p, e.mem.alloc(64), e.mem.alloc(16)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_ced0, polygon::scissor_shape(Ptr, u32, u32, u32, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(0x00a7_44a0, |_, a| ret(a[0]));
            vec![e.mem.alloc(0xd4), 2, 5, 8, 11]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_3ab0, polygon::decal_data(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(0x00a7_b2e0, |_, a| ret(a[0]));
            let p = e.mem.alloc(64);
            e.mem.write(p, &[0xff; 64]);
            vec![p, 42]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_4640, polygon::decal_group(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_426c, 12);
            e.mem.write(0x011f_426c, b"abcdefghijkl");
            vec![e.mem.alloc(0xc4)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_4710, polygon::clear_list(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            let l = e.mem.alloc(12);
            let mut next = 0;
            for i in 0..c.word(0) {
                let n = e.mem.alloc(12);
                e.mem.set_u32(n, next);
                e.mem.set_u32(n + 8, 17 + i);
                next = n;
            }
            e.mem.set_u32(l, next);
            e.mem.set_u32(l + 4, next);
            e.mem.set_u32(l + 8, c.word(0));
            e.register(0x00aa_4060, |_, _| ret(0));
            vec![l]
        })
        .run()
        .assert_same();
}
