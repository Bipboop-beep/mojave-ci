//! Differential checks for Havok geometry, animation and solver entry points.
use engine as _;
use engine_core::{prelude::*, typed::diff::Diff};
use engine_typed::havok::{mopp_queries as havok, HAVOK};
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
fn buffers(e: &mut Engine) -> [u32; 8] {
    e.map(0x0100_0000, 0x0030_0000);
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
#[test]
fn query_frames_intersects_obb() {
    Diff::new(entry!(0x00e5_cf00,havok::query_frames::intersects_obb(Ptr, Ptr, Ptr, Ptr) -> bool))
        .goes_by_address(&[0x00e647e0])
        .stack_bytes(16)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let [a, b, c, d, _, _, _, _] = buffers(e);
            e.mem.set_u32(a + 32, b);
            let hit = case.word(0) as u8;
            e.register_double(0x00e647e0, move |e, a| {
                e.mem.set_u8(a[1], hit);
                a[1].into_ret()
            });
            args![a, b, c, d].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn query_frames_collect_bounds() {
    Diff::new(entry!(
        0x00e5_cf40,
        havok::query_frames::collect_bounds(u32, u32, u32)
    ))
    .goes_by_address(&[0x00e64f00])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e64f00, |_, _| Ret::default());
        args![a, b, c + case.word(0) * 16].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_collect_mesh() {
    Diff::new(entry!(
        0x00e5_cf70,
        havok::query_frames::collect_mesh(Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00e65e70, 0x00e65d90, 0x00e65ea0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e65e70, |_, _| Ret::default());
        e.register_double(0x00e65d90, |_, _| Ret::default());
        e.register_double(0x00e65ea0, |_, _| Ret::default());
        args![a, b, c + case.word(0) * 16].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_collect_property() {
    Diff::new(entry!(
        0x00e5_cfb0,
        havok::query_frames::collect_property(Ptr, u32)
    ))
    .goes_by_address(&[0x00e65ee0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, _, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e65ee0, |_, _| Ret::default());
        args![a, 42u32 + case.word(0)].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_query_obb() {
    Diff::new(entry!(
        0x00e5_cfe0,
        havok::query_frames::query_obb(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .goes_by_address(&[0x00dd1bf0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00dd1bf0, |_, _| Ret::default());
        args![a, b, c, 0.25f32 - case.word(0) as f32, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_query_aabb() {
    Diff::new(entry!(
        0x00e5_d010,
        havok::query_frames::query_aabb(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00dd1da0])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00dd1da0, |_, _| Ret::default());
        args![a, b, c + case.word(0) * 16].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn query_frames_modify_aabb() {
    Diff::new(entry!(
        0x00e5_d040,
        havok::query_frames::modify_aabb(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00e67230])
    .stack_bytes(16)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, _, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.register_double(0x00e67230, |_, _| Ret::default());
        args![a, b, c + case.word(0) * 16].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_collection_child() {
    Diff::new(entry!(0x00e6_0690,havok::mesh_pieces::collection_child(Ptr, u32, Ptr) ->u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, _] = buffers(e);
            e.mem.set_u32(a + 32, b);
            e.mem.set_u32(a + 36, c);
            e.mem.set_u32(a + 40, 1);
            e.mem.set_u32(b + 16, d);
            e.mem.set_u32(d + 20, 0x0200_0000);
            e.mem.set_u32(c, 7 + case.word(0));
            e.mem.set_u32(u, v);
            e.register_double(0x0200_0000, move |_, _| u.into_ret());
            e.mem.set_u32(a + 12, b);
            e.mem.set_u32(a + 16, c);
            args![a, 0u32, w].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_indexed_vertices() {
    Diff::new(entry!(
        0x00e6_0730,
        havok::mesh_pieces::indexed_vertices(Ptr, Ptr, i32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.mem.set_u32(a + 36, c);
        e.mem.set_u32(a + 40, 1);
        e.mem.set_u32(b + 16, d);
        e.mem.set_u32(d + 20, 0x0200_0000);
        e.mem.set_u32(c, 7);
        e.mem.set_u32(u, v);
        e.register_double(0x0200_0000, move |_, _| u.into_ret());
        e.mem.set_u16(w, 2);
        values(e, u + 64, &[1., 2., 3., 4.]);
        args![a, w, 2i32 - case.word(0) as i32, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_support() {
    Diff::new(entry!(
        0x00e6_08d0,
        havok::mesh_pieces::support(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.mem.set_u32(a + 36, c);
        e.mem.set_u32(a + 40, case.word(0));
        e.mem.set_u32(b + 16, d);
        e.mem.set_u32(d + 20, 0x0200_0000);
        e.mem.set_u32(c, 7);
        e.mem.set_u32(u, v);
        e.register_double(0x0200_0000, move |_, _| u.into_ret());
        e.mem.set_u32(v + 56, 0x0200_0010);
        e.mem.set_f32(w, 1.);
        e.register_double(0x0200_0010, |e, a| {
            e.mem.set_f32(a[2], 5.);
            Ret::default()
        });
        args![a, w, x].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_cast() {
    Diff::new(entry!(0x00e6_09c0,havok::mesh_pieces::cast(Ptr, Ptr, Ptr, Ptr) ->Ptr))
        .family(&HAVOK)
        .local_at(0x0200_0010, 1, 1)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let [a, b, c, d, u, v, w, x] = buffers(e);
            e.mem.set_u32(a + 32, b);
            e.mem.set_u32(a + 36, c);
            e.mem.set_u32(a + 40, case.word(0));
            e.mem.set_u32(b + 16, d);
            e.mem.set_u32(d + 20, 0x0200_0000);
            e.mem.set_u32(c, 7);
            e.mem.set_u32(u, v);
            e.register_double(0x0200_0000, move |_, _| u.into_ret());
            e.mem.set_u32(v + 32, 0x0200_0010);
            e.register_double(0x0200_0010, |e, a| {
                e.mem.set_u8(a[1], 1);
                a[1].into_ret()
            });
            args![a, w, x, c].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_collect() {
    Diff::new(entry!(
        0x00e6_0b00,
        havok::mesh_pieces::collect(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, v, w, x] = buffers(e);
        e.mem.set_u32(a + 32, b);
        e.mem.set_u32(a + 36, c);
        e.mem.set_u32(a + 40, case.word(0));
        e.mem.set_u32(b + 16, d);
        e.mem.set_u32(d + 20, 0x0200_0000);
        e.mem.set_u32(c, 7);
        e.mem.set_u32(u, v);
        e.register_double(0x0200_0000, move |_, _| u.into_ret());
        e.mem.set_u32(v + 36, 0x0200_0010);
        e.register_double(0x0200_0010, |_, _| Ret::default());
        args![a, w, x, c].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mesh_pieces_destroy_collection() {
    Diff::new(entry!(0x00e6_0c20,havok::mesh_pieces::destroy_collection(Ptr, u8) ->Ptr))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let [a, _, _, _, _, _, _, _] = buffers(e);

            args![a + 20, 2 * case.word(0) as u8].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_spheres() {
    Diff::new(entry!(0x00e6_06e0,havok::mesh_pieces::spheres(Ptr, Ptr) ->u32))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let [a, b, c, _, _, _, _, _] = buffers(e);
            e.mem.set_u32(a + 24, b);
            e.mem.set_u32(a + 28, 2);
            e.mem.set_f32(a + 16, 0.5 + case.word(0) as f32);
            values(e, b, &[1., 2., 3., 0., -2., 4., 5., 1.]);
            args![a, c].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn mesh_pieces_world_bounds() {
    Diff::new(entry!(
        0x00e6_0800,
        havok::mesh_pieces::world_bounds(Ptr, Ptr, f32, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, _, _, _, _] = buffers(e);
        e.mem.set_u32(a + 24, b);
        e.mem.set_u32(a + 28, 2);
        e.mem.set_f32(a + 16, 0.5);
        values(e, b, &[1., 2., 3., 0., -2., 4., 5., 1.]);
        for k in 0..3 {
            e.mem.set_f32(c + 20 * k, 1.);
        }
        args![a, c, 0.25f32 + case.word(0) as f32, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_query_planes() {
    Diff::new(entry!(
        0x00e5_d070,
        havok::mopp_regions::query_planes(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1. + case.word(0) as f32);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_split_planes() {
    Diff::new(entry!(
        0x00e5_d360,
        havok::mopp_regions::split_planes(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1. + case.word(0) as f32);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_query_sphere() {
    Diff::new(entry!(
        0x00e5_d650,
        havok::mopp_regions::query_sphere(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1. + case.word(0) as f32);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_split_sphere() {
    Diff::new(entry!(
        0x00e5_d710,
        havok::mopp_regions::split_sphere(Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, _, _, _] = buffers(e);
        e.mem.set_f32(a + 28, 1.);
        e.mem.set_u32(a + 32, u);
        e.mem.set_f32(b + 12, 1. + case.word(0) as f32);
        array(e, c, 0);
        array(e, d, 0);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
fn plane_walk(e: &mut Engine, case: &engine_core::typed::diff::Case) -> Vec<u32> {
    let [machine, state, code, bounds, hits, _, _, _] = buffers(e);
    e.mem.set_u32(machine, hits);
    array(e, hits, 0);
    e.mem.set_u32(state, 7);
    e.mem.set_u32(state + 20, 2);
    e.mem.set_f32(machine + 16, 0.25);
    e.mem.set_u32(machine + 48, 1);
    values(e, machine + 64, &[1.; 4]);
    values(e, machine + 576, &[1.; 4]);
    values(e, machine + 112, &[-8.; 4]);
    let stream: &[u8] = match case.word(0) {
        0 => &[52],
        1 => &[53],
        2 => &[9, 1, 10, 2, 3, 80, 29],
        3 => &[11, 0, 2, 3, 4, 96, 11, 81, 1, 7],
        4 => &[5, 1, 0, 6, 0, 1, 0, 7, 0, 0, 1, 0, 83, 1, 2, 3, 4],
        5 => &[19, 0, 0, 1, 52, 53],
        6 => &[38, 2, 7, 39, 1, 6, 40, 3, 9, 54],
        7 => &[1, 2, 3, 4, 38, 6, 9, 55],
        _ => &[41, 0, 0, 8, 0, 0, 20, 82, 1, 2, 3],
    };
    for (i, &byte) in (0..).zip(stream) {
        e.mem.set_u8(code + i, byte);
    }
    args![machine, state, code, bounds].to_vec()
}

#[test]
fn mopp_regions_walk_planes() {
    Diff::new(entry!(
        0x00e5_d7d0,
        havok::mopp_regions::walk_planes(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[engine_core::typed::diff::Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8,
    ])])
    .setup(plane_walk)
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_partition_planes() {
    Diff::new(entry!(
        0x00e5_e430,
        havok::mopp_regions::partition_planes(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[engine_core::typed::diff::Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8,
    ])])
    .setup(plane_walk)
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_walk_sphere() {
    Diff::new(entry!(
        0x00e5_f070,
        havok::mopp_regions::walk_sphere(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a, u);
        e.mem.set_u32(a + 16, v);
        array(e, u, 0);
        array(e, v, 0);
        e.mem.set_u8(c, 52 + case.word(0) as u8);
        e.mem.set_u32(b, 7);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn mopp_regions_partition_sphere() {
    Diff::new(entry!(
        0x00e5_fb50,
        havok::mopp_regions::partition_sphere(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
    .setup(|e, case| {
        let [a, b, c, d, u, v, _, _] = buffers(e);
        e.mem.set_u32(a, u);
        e.mem.set_u32(a + 16, v);
        array(e, u, 0);
        array(e, v, 0);
        e.mem.set_u8(c, 52 + case.word(0) as u8);
        e.mem.set_u32(b, 7);
        args![a, b, c, d].to_vec()
    })
    .run()
    .assert_same();
}
mod quaternion_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::quaternion_dispatch;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const COLORS_READY: u32 = 0x0126_efb8;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    #[test]
    fn compute_packed_nurbs_offsets() {
        Diff::new(entry!(0x00e5_2fa0, quaternion_dispatch::compute_packed_nurbs_offsets(u32, Ptr, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case| {
                e.map(0x0101_0000, 0x2_0000);
                e.map(0x010e_0000, 0x1_0000);
                e.map(0x0126_e000, 0x2000);
                for lane in 0..4 {
                    e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
                }
                e.mem.set_f64(HALF_DOUBLE, 0.5);
                e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
                e.mem.set_f32(ZERO_FLOAT, 0.0);
                e.mem.set_f32(THREE_FLOAT, 3.0);
                e.mem.set_f32(HALF_FLOAT, 0.5);
                e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
                e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
                e.mem
                    .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
                e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
                e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
                e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
                e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
                e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
                e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
                e.register(FTOL, |_, a| Ret {
                    eax: arg_f64(a).trunc() as i32 as u32,
                    ..Ret::default()
                });
                e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
                e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
                e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
                e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
                e.register(ATAN2_APPROXIMATION, |_, a| {
                    st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
                });
                e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

                let table = alloc_ptr(e, 16);
                e.mem.set_u32(table.addr() + 8, 0x1000);
                e.mem.set_u8(COLORS_READY, 1);

                args![0x20u32, table, 2u32, 0x8000_0005u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}

mod quaternion_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::quaternion_group;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn put_quaternion(e: &mut Engine, values: [f32; 4]) -> Ptr {
        let at = e.mem.alloc(16);
        for (lane, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        Ptr::new(at)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    fn unit(values: [f32; 4]) -> [f32; 4] {
        let length = values.iter().map(|v| v * v).sum::<f32>().sqrt();
        values.map(|v| v / length)
    }
    #[test]
    fn pack_40_and_its_unpacker_round_trip() {
        Diff::new(entry!(
            0x00e5_2c30,
            quaternion_group::pack_40_and_its_unpacker_round_trip(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            let values = [
                [0.5, 0.5, 0.5, 0.5],
                [-0.1, 0.7, -0.3, 0.64],
                [0.2, -0.3, 0.8, -0.5],
                [0.3, 0.2, -0.4, -0.8],
                [-0.9, 0.1, 0.2, 0.3],
            ][case.word(0) as usize];

            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let values = unit(values);
            let quat = put_quaternion(e, values);
            let packed = alloc_ptr(e, 8);
            e.call(0x00e5_2590, &args![quat, packed]);
            let back = alloc_ptr(e, 16);
            args![packed, back].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pack_48_and_its_unpacker_round_trip() {
        Diff::new(entry!(
            0x00e5_2d90,
            quaternion_group::pack_48_and_its_unpacker_round_trip(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            let values = [
                [0.5, 0.5, 0.5, 0.5],
                [-0.1, 0.7, -0.3, 0.64],
                [0.2, -0.3, 0.8, -0.5],
                [0.3, 0.2, -0.4, -0.8],
                [-0.9, 0.1, 0.2, 0.3],
            ][case.word(0) as usize];

            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let values = unit(values);
            let quat = put_quaternion(e, values);
            let packed = alloc_ptr(e, 8);
            e.call(0x00e5_26f0, &args![quat, packed]);
            let back = alloc_ptr(e, 16);
            args![packed, back].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod quaternion_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::quaternion_link;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn put_quaternion(e: &mut Engine, values: [f32; 4]) -> Ptr {
        let at = e.mem.alloc(16);
        for (lane, value) in values.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        Ptr::new(at)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    #[test]
    fn pack_32_writes_the_sign_bits_alone_when_xyz_are_zero() {
        Diff::new(entry!(
            0x00e5_2320,
            quaternion_link::pack_32_writes_the_sign_bits_alone_when_xyz_are_zero(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let quat = put_quaternion(
                e,
                [-0.0, 0.0, 0.0, if case.word(0) == 0 { -1.0 } else { 1.0 }],
            );
            let out = alloc_ptr(e, 4);
            e.mem.set_u32(out.addr(), 0x1234_5678);
            args![quat, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pack_40_makes_the_12_bit_fields_by_hand() {
        Diff::new(entry!(
            0x00e5_2590,
            quaternion_link::pack_40_makes_the_12_bit_fields_by_hand(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040, 0x00ec_62c0])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let quat = put_quaternion(
                e,
                if case.word(0) == 0 {
                    [0.1, -0.2, 0.9, 0.3]
                } else {
                    [-0.9, 0.1, -0.2, 0.3]
                },
            );
            let out = alloc_ptr(e, 8);
            args![quat, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pack_48_makes_the_15_bit_fields_by_hand() {
        Diff::new(entry!(
            0x00e5_26f0,
            quaternion_link::pack_48_makes_the_15_bit_fields_by_hand(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040, 0x00ec_62c0])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let quat = put_quaternion(
                e,
                if case.word(0) == 0 {
                    [0.1, -0.2, 0.9, 0.3]
                } else {
                    [-0.9, 0.1, -0.2, 0.3]
                },
            );
            let out = alloc_ptr(e, 8);
            args![quat, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn unpack_32_builds_the_polar_form_and_applies_the_signs() {
        Diff::new(entry!(
            0x00e5_2a70,
            quaternion_link::unpack_32_builds_the_polar_form_and_applies_the_signs(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040, 0x00ec_62c0, 0x00ec_a0a0, 0x00ec_9f70])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let word = (511u32 << 0x12) | (100 + 5 + case.word(0));
            let packed = alloc_ptr(e, 4);
            e.mem.set_u32(packed.addr(), word);
            let out = alloc_ptr(e, 16);
            args![packed, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod subtree {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::subtree;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
    const ERR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
    type Log = crate::Observations<(u32, Vec<u32>)>;
    const STATE_OFFSET: u32 = 0x100;
    fn walker_args(e: &mut Engine, bytes: &[u8]) -> Vec<u32> {
        e.map(0x0, 0x1000);
        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            sink.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, size, capacity) = (a[1], e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8));
            let data = e.mem.alloc((capacity + 4) * 4);
            for i in 0..size {
                let word = e.mem.u32(e.mem.u32(array) + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity + 4);
            Ret::default()
        });
        for address in [ERR_STREAM_CONSTRUCT, OSTREAM_WRITE_TEXT, OSTREAM_DESTRUCT] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let array = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, 4);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, array);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, STATE_OFFSET);
        e.mem.set_u32(state + 4, 0xaa);
        let code = e.mem.alloc(0x100);
        e.mem.write(code, bytes);
        e.mem.set_u32(array + 4, 0);
        args![this, state, code].to_vec()
    }
    #[test]
    fn a_property_makes_the_local_record_current() {
        Diff::new(entry!(
            0x00e6_5ee0,
            subtree::a_property_makes_the_local_record_current(Ptr, Ptr, Ptr)
        ))
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| walker_args(e, &[0x60, 5 + case.word(0) as u8, 0x09, 1, 0x30]))
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
    #[test]
    fn walk_far_subtree() {
        Diff::new(entry!(
            0x00e6_6290,
            subtree::walk_far_subtree(Ptr, Ptr, Ptr)
        ))
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            walker_args(
                e,
                &[
                    0x24,
                    0,
                    0,
                    0,
                    1,
                    0,
                    3,
                    0x32,
                    0x31,
                    0x35,
                    0x36 + case.word(0) as u8,
                ],
            )
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
    #[test]
    fn walk_near_subtree() {
        Diff::new(entry!(
            0x00e6_6600,
            subtree::walk_near_subtree(Ptr, Ptr, Ptr)
        ))
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            walker_args(
                e,
                &[
                    0x24,
                    0,
                    0,
                    0,
                    1,
                    0,
                    3,
                    0x32,
                    0x31,
                    0x35,
                    0x36 + case.word(0) as u8,
                ],
            )
        })
        .goes_by_address(&[0x00c8_5750])
        .run()
        .assert_same();
    }
}

mod quantize {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::quantize;
    use std::cell::RefCell;
    use std::rc::Rc;
    const QUERY_SPHERE_ON_TREE: u32 = 0x00e6_4870;
    fn point(e: &mut Engine, v: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (index, value) in v.iter().enumerate() {
            e.mem.set_f32(at + 4 * index as u32, *value);
        }
        at
    }
    fn query_double(e: &mut Engine) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(QUERY_SPHERE_ON_TREE, move |e, a| {
            let block = (0..10).map(|index| e.mem.i32(a[1] + 4 * index)).collect();
            log.borrow_mut().push((a.to_vec(), block));
            Ret::default()
        });
        seen
    }
    fn source(e: &mut Engine, origin: [f32; 3], scale: f32) -> u32 {
        let source = e.mem.alloc(0x30);
        for (index, value) in origin.iter().enumerate() {
            e.mem.set_f32(source + 0x10 + 4 * index as u32, *value);
        }
        e.mem.set_f32(source + 0x1c, scale);
        e.mem.set_u32(source + 0x20, 0x7777);
        source
    }
    type Seen = crate::Observations<(Vec<u32>, Vec<i32>)>;
    #[test]
    fn axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled() {
        Diff::new(entry!(
            0x00e6_4f00,
            quantize::axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            let _seen = query_double(e);
            let source = source(e, [1.0, 2.0, 3.0], 4.0);

            let at = point(e, [2.5, 2.125, -1.0, 1.5]);
            let this = e.mem.alloc(0x40);
            args![this, source, at, 0x1234u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00e6_4870])
        .run()
        .assert_same();
    }
}

mod quaternion_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::quaternion_object;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    #[test]
    fn unpack_16_scales_the_four_nibbles_and_normalizes() {
        Diff::new(entry!(
            0x00e5_2880,
            quaternion_object::unpack_16_scales_the_four_nibbles_and_normalizes(Ptr, Ptr)
        ))
        .goes_by_address(&[0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let packed = alloc_ptr(e, 2);
            e.mem
                .write(packed.addr(), &[0x9a, 0x3c + case.word(0) as u8]);
            let out = alloc_ptr(e, 16);
            e.mem.set_f32(out.addr() + 12, 99.0);
            args![packed, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod quaternion_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::quaternion_sdk;
    const ABS_MASK: u32 = 0x0101_7d10;
    const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
    const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
    const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;
    const FTOL: u32 = 0x00ec_62c0;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const HALF_FLOAT: u32 = 0x0101_6248;
    const NIBBLE_STEP_DOUBLE: u32 = 0x010e_c958;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
    const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
    const SCALE_ROOT_ARGUMENT: u32 = 0x0101_1590;
    const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
    const STEPS_2047_DOUBLE: u32 = 0x010e_c948;
    const STEPS_63_DOUBLE: u32 = 0x010e_c930;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const X87_ACOS: u32 = 0x00ec_a1d0;
    const X87_COS: u32 = 0x00ec_9f70;
    const X87_SIN: u32 = 0x00ec_a0a0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const ZERO_FLOAT: u32 = 0x0101_1d78;
    fn alloc_ptr(e: &mut Engine, size: u32) -> Ptr {
        Ptr::new(e.mem.alloc(size))
    }
    fn arg_f64(words: &[u32]) -> f64 {
        f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32)
    }
    fn st0(value: f64) -> Ret {
        Ret {
            st0: value,
            ..Ret::default()
        }
    }
    #[test]
    fn unpack_24_decodes_seven_bit_fields_around_the_largest() {
        Diff::new(entry!(
            0x00e5_2920,
            quaternion_sdk::unpack_24_decodes_seven_bit_fields_around_the_largest(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ec_6040])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x2_0000);
            e.map(0x010e_0000, 0x1_0000);
            e.map(0x0126_e000, 0x2000);
            for lane in 0..4 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(SCALE_ROOT_ARGUMENT, 2.0);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(ACOS_LIMIT_FLOAT, 1.0);
            e.mem.set_f32(ACOS_OF_MINUS_ONE_FLOAT, std::f32::consts::PI);
            e.mem
                .set_f64(ANGLE_UNIT_DOUBLE, f64::from(std::f32::consts::PI));
            e.mem.set_f64(POLAR_RADIUS_STEPS_DOUBLE, 511.0);
            e.mem.set_f64(POLAR_ANGLE_STEPS_DOUBLE, 1023.0);
            e.mem.set_f64(STEPS_63_DOUBLE, 63.0);
            e.mem.set_f64(STEPS_2047_DOUBLE, 2047.0);
            e.mem.set_f64(STEPS_16383_DOUBLE, 16383.0);
            e.mem.set_f64(NIBBLE_STEP_DOUBLE, f64::from(1.0f32 / 7.0));
            e.register(FTOL, |_, a| Ret {
                eax: arg_f64(a).trunc() as i32 as u32,
                ..Ret::default()
            });
            e.register(X87_SQRT, |_, a| st0(arg_f64(a).sqrt()));
            e.register(X87_COS, |_, a| st0(arg_f64(a).cos()));
            e.register(X87_SIN, |_, a| st0(arg_f64(a).sin()));
            e.register(X87_ACOS, |_, a| st0(arg_f64(a).acos()));
            e.register(ATAN2_APPROXIMATION, |_, a| {
                st0(f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))))
            });
            e.register(NORMALIZE_QUATERNION, |_, _| Ret::default());

            let packed = alloc_ptr(e, 4);
            e.mem.write(
                packed.addr(),
                &[
                    0x80 | (0x3f + 20 + case.word(0) as u8),
                    0x80 | (0x3f - 10),
                    0x80 | (0x3f + 5),
                ],
            );
            let out = alloc_ptr(e, 16);
            args![packed, out].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod property_lookup {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_queries::property_lookup;
    const STRING_CASE_COMPARE: u32 = 0x00cb_0fe0;
    fn string(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 8);
        e.mem.set_cstr(at, text);
        at
    }
    fn table(e: &mut Engine, entries: &[(u32, &[u8])]) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * entries.len() as u32 + 8);
        for (index, (value, text)) in entries.iter().enumerate() {
            let at = string(e, text);
            e.mem.set_u32(data + 8 * index as u32, *value);
            e.mem.set_u32(data + 8 * index as u32 + 4, at | 1);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, entries.len() as u32);
        this
    }
    #[test]
    fn first_case_insensitive_match_gives_its_value() {
        Diff::new(entry!(0x00e6_3ec0, property_lookup::first_case_insensitive_match_gives_its_value(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00cb_0fe0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1])]).setup(|e,case|{


        e.register(STRING_CASE_COMPARE, |e, a| {
            let left = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });

        let this = table(e, &[(10, b"Alpha"), (20, b"Beta"), (30, b"BETA")]);
        let name = string(e, if case.word(0)==0 {b"bEtA"}else{b"missing"});
        let out = e.mem.alloc(8);
args![this, name, out].to_vec()
}).run().assert_same();
    }
}
