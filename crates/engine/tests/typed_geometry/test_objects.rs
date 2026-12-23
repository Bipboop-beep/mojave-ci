const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const POINT_OPERATION_004A0C10: u32 = 0x004a_0c10;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const BOX_TRIANGLES: u32 = 0x010c_2c38;
const NI_NEW: u32 = 0x00aa_13e0;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
const BOX_CORNERS: u32 = 0x0120_31f0;
const BOX_CORNERS_GUARD: u32 = 0x0120_3250;
const HALF: u32 = 0x0101_6248;
const MINUS_HALF: u32 = 0x0102_295c;
const LINES_CONSTRUCT: u32 = 0x00a7_46e0;
const TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1c40;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const SET_NAME: u32 = 0x00a5_b950;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const POINT_ZERO: u32 = 0x011f_426c;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const DEFAULT_COLOR: u32 = 0x0120_32f8;
const UNIT_CROSS: u32 = 0x0053_d1a0;
const PI: u32 = 0x010c_2c34;
const TWO: u32 = 0x0101_1590;
const TWO_PI: u32 = 0x0101_ff48;
const SIX: u32 = 0x0103_4208;
const EIGHT: u32 = 0x0102_40b0;
const ARROW_WIDTH: u32 = 0x0107_0c80;
const ARROW_BACK: u32 = 0x0101_6264;
const MINUS_ONE: u32 = 0x0101_2054;
const FOUR: u32 = 0x0101_db80;
const ARROW_TRIANGLES: u32 = 0x010c_2d10;
const NI_MALLOC: u32 = 0x00aa_1070;
const ZERO_DOUBLE: u32 = 0x0101_2060;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{test_objects, GEOMETRY};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0040_19d0])
        .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
        .family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::particles::PARTICLES)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
fn world(e: &mut Engine) -> u32 {
    e.map(0x010f_2a98, 2);
    e.mem.set_u16(0x010f_2a98, 0x027f);
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    for f in [NI_NEW, NI_MALLOC] {
        e.register(f, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    }
    let table = e.mem.alloc(0xec);
    e.mem.set_u32(table + 0xdc, 0x0304_1000);
    e.mem.set_u32(table + 0xe8, 0x0304_1000);
    for f in [
        TRI_SHAPE_CONSTRUCT,
        TRI_STRIPS_CONSTRUCT,
        LINES_CONSTRUCT,
        NODE_CONSTRUCT,
    ] {
        e.register_double(f, move |e, a| {
            e.mem.set_u32(a[0], table);
            a[0].into_ret()
        });
    }
    for f in [
        0x0304_1000,
        SET_NAME,
        INTERLOCKED_DECREMENT,
        VECTOR_CONSTRUCT,
        POINT_OPERATION_004A0C10,
    ] {
        e.register(f, |_, _| Ret::default());
    }
    e.register(FIXED_STRING_CREATE, |e, _| (e.mem.alloc(16) + 8).into_ret());
    e.map(0x011a_946c, 36);
    for i in 0..3 {
        e.mem.set_f32(0x011a_946c + 16 * i, 1.);
    }
    e.register(UNIT_CROSS, |e, a| {
        let axis = e.mem.bytes(a[2], 12);
        e.mem.write(a[1], &axis);
        a[1].into_ret()
    });
    e.map(FIXED_STRING_EMPTY, 4);
    let floats_at = [
        (PI, std::f32::consts::PI),
        (HALF, 0.5),
        (MINUS_HALF, -0.5),
        (MINUS_ONE, -1.0),
        (ARROW_BACK, 0.75),
    ];
    for (address, value) in floats_at {
        e.map(address, 4);
        e.mem.set_f32(address, value);
    }
    let doubles_at = [
        (0x0101_7cf8, f64::from(1.0e-6f32)),
        (TWO, 2.0),
        (TWO_PI, std::f64::consts::TAU),
        (SIX, 6.0),
        (EIGHT, 8.0),
        (ARROW_WIDTH, f64::from(0.15f32)),
        (FOUR, 4.0),
        (ZERO_DOUBLE, 0.0),
    ];
    for (address, value) in doubles_at {
        e.map(address, 8);
        e.mem.set_f64(address, value);
    }
    e.map(BOX_CORNERS, 0x64);
    e.map(BOX_TRIANGLES, 0x48);
    e.map(ARROW_TRIANGLES, 0x30);
    e.map(POINT_ZERO, 0xc);
    e.map(IDENTITY_MATRIX, 0x24);
    for (k, value) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .enumerate()
    {
        e.mem
            .set_f32(IDENTITY_MATRIX + 4 * u32::try_from(k).unwrap(), *value);
    }
    e.map(DEFAULT_COLOR, 0x30);
    for k in 0..12u32 {
        e.mem.set_u32(DEFAULT_COLOR + 4 * k, 0x100 + k);
    }

    DEFAULT_COLOR
}
fn point(e: &mut Engine, v: [f32; 3]) -> u32 {
    let p = e.mem.alloc(12);
    for (i, x) in (0..).zip(v) {
        e.mem.set_f32(p + 4 * i, x);
    }
    p
}
#[test]
fn boxes() {
    Diff::new(entry!(0x00c5_5360, test_objects::square(f32, Ptr, Ptr) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![
                2.25f32.to_bits(),
                point(e, [1., 2., -3.]) * c.word(1),
                color,
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_5920, test_objects::box_shape(u32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            e.mem.set_u32(BOX_CORNERS_GUARD, c.word(1));
            vec![point(e, [1., 2., 3.]), color]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_5cd0, test_objects::point_box(u32, f32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![point(e, [1., -2., 4.]), 0.25f32.to_bits(), color]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c5_5d50,
        test_objects::oriented_box(Ptr, Ptr, f32, f32, f32, f32, Ptr, Ptr) -> u32
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let color = world(e) * c.word(0);
        vec![
            point(e, [1., -1., 0.]),
            point(e, [1., 4., 2.]),
            1f32.to_bits(),
            2f32.to_bits(),
            3f32.to_bits(),
            4f32.to_bits(),
            color,
            DEFAULT_COLOR * c.word(1),
        ]
    })
    .run()
    .assert_same();
}
#[test]
fn round_shapes() {
    Diff::new(entry!(0x00c5_6680, test_objects::sphere(f32, u16, u16, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[2, 4])])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![2f32.to_bits(), 4, c.word(1), color]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_7d70, test_objects::torus(f32, f32, u16, u16, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[2, 4])])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![1f32.to_bits(), 3f32.to_bits(), c.word(1), 3, color]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_84a0, test_objects::cylinder(f32, f32, f32, u16, u16, u32) -> u32))
        .with(check)
        .inputs(&[
            Input::Flag,
            Input::Of(&[2, 4]),
            Input::Of(&[0, 0x3f80_0000]),
        ])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![
                1f32.to_bits(),
                c.word(2),
                4f32.to_bits(),
                4,
                c.word(1),
                color,
            ]
        })
        .run()
        .assert_same();

    Diff::new(
        entry!(0x00c5_8d30, test_objects::capped_cylinder(f32, f32, f32, u16, u16, u32) -> u32),
    )
    .with(check)
    .inputs(&[Input::Flag, Input::Of(&[2, 4])])
    .setup(|e, c| {
        let color = world(e) * c.word(0);
        vec![
            2f32.to_bits(),
            1f32.to_bits(),
            4f32.to_bits(),
            4,
            c.word(1),
            color,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c5_8f00, test_objects::circle(f32, u16, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[2, 4])])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![2f32.to_bits(), c.word(1), color]
        })
        .run()
        .assert_same();
}
#[test]
fn arrows_and_axes() {
    Diff::new(entry!(0x00c5_9200, test_objects::coordinate_axes(f32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 0x3fa0_0000, 0xc040_0000])])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_9660, test_objects::arrow(f32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![3f32.to_bits(), color]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_9a50, test_objects::direction_arrow(u32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[0, 0x42c8_0000])])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![point(e, [f32::from_bits(c.word(1)), 1., 0.]), color]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_a0f0, test_objects::solid_arrow(u32, u32, f32, f32, u32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[0, 0x42c8_0000]), Input::Flag])
        .setup(|e, c| {
            let color = world(e) * c.word(0);
            vec![
                point(e, [0., 0., 0.]),
                point(e, [f32::from_bits(c.word(1)), 2., 0.]),
                1f32.to_bits(),
                2f32.to_bits(),
                color,
                (DEFAULT_COLOR + 16) * c.word(2),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_a800, test_objects::perpendicular(u32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            super::crt_thread::install(e);
            e.mem.set_u32(0x011c_2b60, 1);
            let v = match c.word(0) {
                0 => [1., 2., 0.],
                1 => [0., 1., 2.],
                2 => [2., 1., 0.],
                3 => [2., 0., 1.],
                _ => [f32::from_bits(0x7fa0_1234), 0., 1.],
            };
            vec![point(e, v), e.mem.alloc(12)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_c3c0, test_objects::emitter(Ptr, u32, u32, u16) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(0x00c1_c280, |_, a| a[0].into_ret());
            vec![e.mem.alloc(0x64), 13, 17, 0x1234_aaaa]
        })
        .run()
        .assert_same();
}
