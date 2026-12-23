const OCCLUSION_PLANE_RTTI: u32 = 0x0120_30b0;
const ROTATION: u32 = 0x1c;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_PLANE_CONSTRUCT: u32 = 0x00a6_9940;
const NI_PLANE_FROM_POINTS: u32 = 0x00a6_99d0;
const NI_FRUSTUM_PLANES_CONSTRUCT: u32 = 0x0045_c620;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const MATRIX_INVERSE: u32 = 0x004b_46a0;
const TRI_LIST: u32 = 0x00a7_b850;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const DEFAULT_CENTER: u32 = 0x011f_426c;
const DEFAULT_HALF_EXTENT: u32 = 0x0101_b268;
const DEFAULT_ROTATION: u32 = 0x011a_9448;
const PLANE_TOLERANCE: u32 = 0x010c_0f58;
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
const DISTANCE_LOWER_LIMIT: u32 = 0x0107_2f80;
const DISTANCE_UPPER_LIMIT: u32 = 0x0102_0998;
const DEBUG_FAR_DISTANCE: u32 = 0x0105_00cc;
const DEBUG_MARKER_LENGTH: u32 = 0x0101_8f5c;
const DEBUG_VALUE_LOW: u32 = 0x0101_e2bc;
const DEBUG_VALUE_HIGH: u32 = 0x0101_8238;
const DEBUG_VALUE_DIM: u32 = 0x0103_0ff4;
const DEBUG_MARKER_COLOR: u32 = 0x011a_9be0;
const DEBUG_TRIANGLE_ALPHA_SET: u32 = 0x0101_df44;
const RTTI_TARGET: u32 = 0x00de_0001;
const FAKE_VTABLE: u32 = 0x7100_0000;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{occlusion, GEOMETRY};

use occlusion::{BSOcclusionPlane, Plane};
use std::collections::BTreeSet;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        // scene::maths::zero writes the three columns in place.
        .ignore_calls(&[0x004b_4660])
        .family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family(&leaf::LEAVES)
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn vec3(e: &Engine, at: u32) -> [f32; 3] {
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}
fn put3(e: &mut Engine, at: u32, value: [f32; 3]) {
    for (n, component) in value.iter().enumerate() {
        e.mem
            .set_f32(at + 4 * u32::try_from(n).unwrap(), *component);
    }
}
fn dot3(a: [f32; 3], b: [f32; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| *x as f64 * y as f64).sum()
}
fn flat_plane(e: &mut Engine) -> Plane {
    let plane: Plane = e.new_object();
    e.set(plane, BSOcclusionPlane::kHalfExtentX, 10.0);
    e.set(plane, BSOcclusionPlane::kHalfExtentY, 5.0);
    let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (n, value) in identity.iter().enumerate() {
        e.mem.set_f32(
            plane.addr() + ROTATION + 4 * u32::try_from(n).unwrap(),
            *value,
        );
    }
    e.set(plane, BSOcclusionPlane::bDirtyVertices, true);
    e.set(plane, BSOcclusionPlane::bDirtyPlanes, true);
    plane
}
fn geometry(e: &mut Engine, vertices: u32) -> (Ptr, u32, u32, u32) {
    let object = Ptr::new(e.mem.alloc(0x100));
    let data = e.mem.alloc(0x50);
    let positions = e.mem.alloc(12 * vertices);
    let colors = e.mem.alloc(16 * vertices);
    let line_flags = e.mem.alloc(2 * vertices);
    e.mem.set_u32(object.addr() + 0xb8, data);
    e.mem.set_u32(data + 0x20, positions);
    e.mem.set_u32(data + 0x28, colors);
    e.mem.set_u32(data + 0x40, line_flags);
    (object, positions, colors, line_flags)
}
fn set_rtti(e: &mut Engine, plane: Plane, exact: bool) {
    e.put_vtable(FAKE_VTABLE, &[0, 0, RTTI_TARGET]);
    e.mem.set_u32(plane.addr(), FAKE_VTABLE);
    if exact {
        e.register(RTTI_TARGET, |_, _| ret(OCCLUSION_PLANE_RTTI));
    } else {
        e.register(RTTI_TARGET, |_, _| ret(0x1234));
    }
}
fn world(e: &mut Engine) -> u32 {
    let globals = [
        0x010f_2a98,
        DEFAULT_CENTER,
        DEFAULT_HALF_EXTENT,
        DEFAULT_ROTATION,
        PLANE_TOLERANCE,
        ZERO,
        ONE,
        DISTANCE_LOWER_LIMIT,
        DISTANCE_UPPER_LIMIT,
        DEBUG_FAR_DISTANCE,
        DEBUG_MARKER_LENGTH,
        DEBUG_VALUE_LOW,
        DEBUG_VALUE_HIGH,
        DEBUG_VALUE_DIM,
        DEBUG_MARKER_COLOR,
        DEBUG_TRIANGLE_ALPHA_SET,
    ];
    let pages: BTreeSet<u32> = globals.iter().map(|g| g & !0xfff).collect();
    for page in pages {
        e.map(page, 0x1000);
    }
    e.mem.set_u16(0x010f_2a98, 0x027f);
    e.set_global(PLANE_TOLERANCE, -0.0001f64);
    e.set_global(ZERO, 0.0f64);
    e.set_global(ONE, 1.0f64);
    e.set_global(DISTANCE_LOWER_LIMIT, -5.0f64);
    e.set_global(DISTANCE_UPPER_LIMIT, 5.0f64);
    e.set_global(DEBUG_FAR_DISTANCE, 2500.0f32);
    e.set_global(DEBUG_MARKER_LENGTH, 30.0f32);
    e.set_global(DEBUG_VALUE_LOW, 0.1f32);
    e.set_global(DEBUG_VALUE_HIGH, 0.7f32);
    e.set_global(DEBUG_VALUE_DIM, 0.15f32);
    e.set_global(DEBUG_MARKER_COLOR + 0x0c, 0.5f32);
    e.set_global(DEBUG_TRIANGLE_ALPHA_SET, 0.2f32);

    e.register(NI_OBJECT_CONSTRUCT, |_, _| Ret::default());
    e.register(NI_PLANE_CONSTRUCT, |_, _| Ret::default());
    e.register(NI_FRUSTUM_PLANES_CONSTRUCT, |_, _| Ret::default());
    e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register(NI_PLANE_FROM_POINTS, |e, a| {
        let (p0, p1, p2) = (vec3(e, a[1]), vec3(e, a[2]), vec3(e, a[3]));
        let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let length = dot3(n, n).sqrt() as f32;
        let n = [n[0] / length, n[1] / length, n[2] / length];
        put3(e, a[0], n);
        e.mem.set_f32(a[0] + 0x0c, dot3(n, p0) as f32);
        ret(a[0])
    });
    e.register(MATRIX_TIMES_POINT, |e, a| {
        let v = vec3(e, a[2]);
        let row = |e: &Engine, n: u32| vec3(e, a[0] + 12 * n);
        let result = [
            dot3(row(e, 0), v) as f32,
            dot3(row(e, 1), v) as f32,
            dot3(row(e, 2), v) as f32,
        ];
        put3(e, a[1], result);
        ret(a[1])
    });
    // Rotations only: the inverse is the transpose.
    e.register(MATRIX_INVERSE, |e, a| {
        for row in 0..3u32 {
            for column in 0..3u32 {
                let value = e.mem.f32(a[0] + 4 * (3 * row + column));
                e.mem.set_f32(a[1] + 4 * (3 * column + row), value);
            }
        }
        ret(1)
    });

    e.register(TRI_LIST, |e, _| ret(e.mem.alloc(60)));
    e.register(POINT_NORMALIZE, |e, a| {
        let v = vec3(e, a[0]);
        let l = dot3(v, v).sqrt() as f32;
        put3(e, a[0], v.map(|x| x / l));
        ret(0)
    });
    let p = flat_plane(e);
    set_rtti(e, p, true);
    p.addr()
}
fn vector(e: &mut Engine, xyz: [f32; 3]) -> u32 {
    let p = e.mem.alloc(16);
    put3(e, p, xyz);
    p
}
fn planes(e: &mut Engine, mode: u32) -> u32 {
    let p = e.mem.alloc(100);
    for (i, n) in (0..).zip([
        [0., 1., 0.],
        [0., -1., 0.],
        [1., 0., 0.],
        [-1., 0., 0.],
        [0., 0., 1.],
        [0., 0., -1.],
    ]) {
        let at = p + 16 * i;
        put3(e, at, n);
        let limit = match mode {
            1 => 12.,
            2 => -15.,
            3 => -2.,
            4 if i == 3 => -12.,
            5 if i == 2 => -12.,
            6 if i == 4 => -12.,
            7 if i == 5 => -12.,
            _ => -1.,
        };
        e.mem.set_f32(at + 12, limit);
    }
    e.mem.set_u32(p + 96, if mode == 0 { 0 } else { 60 });
    p
}
#[test]
fn construction_and_cache() {
    Diff::new(entry!(0x00c3_35d0, occlusion::construct(Plane) -> Plane))
        .with(check)
        .setup(|e, _| {
            let p = world(e);
            e.mem.write(p, &[0x55; 0xfc]);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_3730, occlusion::clone_plane(Plane, u32) -> Plane))
        .with(check)
        .setup(|e, _| vec![world(e), 0x555])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_37c0,
        occlusion::copy_members(Plane, Plane, u32)
    ))
    .with(check)
    .setup(|e, _| vec![world(e), e.mem.alloc(0xfc), 0x555])
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_5c10, occlusion::get_vertices(Plane, Ptr)))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let p = world(e);
            e.mem.set_u8(p + 0xe4, c.word(0).to_le_bytes()[0]);
            e.mem.set_f32(p + 0xa8, 7.0);
            vec![p, e.mem.alloc(48)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_3870,
        occlusion::frustum_planes(Plane, f32, f32, f32, Ptr)
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Of(&[0, 0xc100_0000, 0x4100_0000])])
    .setup(|e, c| {
        let p = world(e);
        e.mem.set_u8(p + 0xe5, c.word(0).to_le_bytes()[0]);
        e.mem.set_f32(p + 0x44, 12.);
        vec![p, 0, c.word(1), 0, e.mem.alloc(100)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_58a0, occlusion::viewer_side(Plane, f32, f32, f32) -> bool))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[0, 0xc100_0000, 0x4100_0000])])
        .setup(|e, c| {
            let p = world(e);
            e.mem.set_u8(p + 0xea, c.word(0).to_le_bytes()[0]);
            vec![p, 0, c.word(1), 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_5980, occlusion::joined_type(Plane) -> i32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 15])])
        .setup(|e, c| {
            let p = world(e);
            for i in 0..4 {
                e.mem.set_u32(p + 0xec + 4 * i, c.word(0) & (1 << i));
            }
            vec![p]
        })
        .run()
        .assert_same();
}
#[test]
fn clipping() {
    Diff::new(entry!(0x00c3_59d0, occlusion::crosses_pair(Plane, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 3]),
            Input::Of(&[0xc000_0000, 0xbf80_0000, 0x4000_0000]),
            Input::Of(&[0, 0x4120_0000, 0xc120_0000]),
        ])
        .setup(|e, c| {
            let p = world(e);
            let f = planes(e, c.word(0));
            let end = f32::from_bits(c.word(1));
            let x = f32::from_bits(c.word(2));
            let v = vector(e, [x, -2., 0.]);
            let w = vector(e, [x, end, 0.]);
            let cut = vector(e, [0., 1., 0.]);
            vec![p, v, w, cut, f + 32, f + 48]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_5ae0, occlusion::crosses_frustum(Plane, Ptr, Ptr, Ptr, Ptr) -> bool))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 3, 8]),
            Input::Of(&[0xc000_0000, 0xbf80_0000, 0x4000_0000]),
            Input::Of(&[0, 0x4120_0000, 0xc120_0000]),
        ])
        .setup(|e, c| {
            let p = world(e);
            let f = planes(e, c.word(0));
            if c.word(0) == 8 {
                e.set_global(PLANE_TOLERANCE, 1.0f64);
                e.mem.set_f32(f + 32 + 12, -f32::from_bits(0x3300_0000));
                e.mem.set_u32(f + 96, 1 << 2);
            }
            let end = f32::from_bits(c.word(1));
            let x = if c.word(0) == 8 {
                1.
            } else {
                f32::from_bits(c.word(2))
            };
            let v = vector(e, [x, -2., 0.]);
            let w = vector(e, [x, end, 0.]);
            let cut = vector(e, [0., 1., 0.]);
            vec![p, v, w, cut, f]
        })
        .run()
        .assert_same();

    Diff::new(
        entry!(0x00c3_3cf0, occlusion::within_frustum(Plane, Ptr, u8, f32, f32, f32) -> bool),
    )
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Flag,
        Input::Of(&[0, 0x42fa_0000]),
    ])
    .setup(|e, c| vec![world(e), planes(e, c.word(0)), c.word(1), c.word(2), 0, 0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_4350, occlusion::full_test(Plane, Ptr) -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| vec![world(e), planes(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_47d0, occlusion::all_in_front(Plane, Ptr) -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| vec![world(e), planes(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_44c0, occlusion::covers_point(Plane, Ptr, Ptr) -> bool))
        .with(check)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x4200_0000]),
            Input::Of(&[0, 0x4180_0000]),
        ])
        .setup(|e, c| {
            let p = world(e);
            set_rtti(e, Ptr::new(p), c.word(0) != 0);
            vec![
                p,
                planes(e, 3),
                vector(
                    e,
                    [f32::from_bits(c.word(1)), f32::from_bits(c.word(2)), 0.],
                ),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_4890, occlusion::intersects_bound(Plane, Ptr) -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .setup(|e, c| {
            let p = world(e);
            let v = vector(
                e,
                match c.word(0) {
                    0 => [0., 0., 0.],
                    1 => [12., 0., 0.],
                    2 => [0., 3., 0.],
                    3 => [0., 0., 7.],
                    4 => [10.8, 0.9, 0.],
                    _ => [0., 0.9, 5.8],
                },
            );
            e.mem.set_f32(v + 12, 1.);
            if c.word(1) == 0 {
                e.register(MATRIX_INVERSE, |_, _| ret(0));
            }
            vec![p, v]
        })
        .run()
        .assert_same();
}
#[test]
fn geometry_buffers() {
    Diff::new(entry!(
        0x00c3_4ad0,
        occlusion::debug_geometry(Plane, f32, f32, f32, Ptr, Ptr, f32, f32, f32, f32, u8)
    ))
    .with(check)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0x3f66_6666, 0x7fa0_1234]),
    ])
    .setup(|e, c| {
        let p = world(e);
        set_rtti(e, Ptr::new(p), c.word(0) != 0);
        e.mem.set_u32(p + 0x40, c.word(1));
        e.mem.set_u8(p + 0xe6, 1);
        let l = geometry(e, 16).0;
        let t = geometry(e, 30).0;
        vec![
            p,
            0,
            100f32.to_bits(),
            0,
            l.addr(),
            t.addr(),
            0.2f32.to_bits(),
            0.3f32.to_bits(),
            0.4f32.to_bits(),
            c.word(3),
            c.word(2),
        ]
    })
    .run()
    .assert_same();
}
