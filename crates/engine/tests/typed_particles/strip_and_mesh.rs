//! Differential tests for `BSStripParticleSystem`, `BSStripPSysData`, `NiMeshParticleSystem` and
//! `NiMeshPSysData` (`gamebryo-041`: 70 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{mesh_data, mesh_system, strip_data, strip_system};

pub(super) fn make_strip_data(
    e: &mut Engine,
    count: u16,
    max_pts: u16,
    active: u16,
    has_color: bool,
) -> u32 {
    let data = e.mem.alloc(0x90);
    e.mem.set_u16(data + 8, count);
    e.mem.set_u16(data + 0x50, active);
    e.mem.set_u16(data + 0x80, max_pts);
    e.mem.set_u32(data + 0x84, 1.5f32.to_bits());
    e.mem.set_u32(data + 0x88, 2.25f32.to_bits());
    e.mem.set_u8(data + 0x8c, 1);

    let verts = e.mem.alloc(0x0c * u32::from(count).max(1));
    let sizes = e.mem.alloc(4 * u32::from(count).max(1));
    let radii = e.mem.alloc(4 * u32::from(count).max(1));
    let infos = e.mem.alloc(0x1c * u32::from(count).max(1));
    for i in 0..u32::from(count) {
        e.mem.set_u32(verts + 0x0c * i, (1.25 + i as f32).to_bits());
        e.mem
            .set_u32(verts + 0x0c * i + 4, (-0.5 + i as f32).to_bits());
        e.mem
            .set_u32(verts + 0x0c * i + 8, (2.0 + i as f32).to_bits());
        e.mem
            .set_u32(sizes + 4 * i, (0.75 + 0.25 * i as f32).to_bits());
        e.mem
            .set_u32(radii + 4 * i, (1.5 + 0.1 * i as f32).to_bits());
        e.mem.set_u32(infos + 0x1c * i + 0x0c, 0.5f32.to_bits());
        e.mem.set_u32(infos + 0x1c * i + 0x10, 2.0f32.to_bits());
    }
    e.mem.set_u32(data + 0x20, verts);
    e.mem.set_u32(data + 0x4c, radii);
    e.mem.set_u32(data + 0x54, sizes);
    e.mem.set_u32(data + 0x70, infos);
    if has_color {
        let colors = e.mem.alloc(0x10 * u32::from(count).max(1));
        for i in 0..u32::from(count) {
            e.mem.set_u32(colors + 0x10 * i, 0x3f00_0000 + i);
            e.mem.set_u32(colors + 0x10 * i + 4, 0x3f40_0000 + i);
            e.mem.set_u32(colors + 0x10 * i + 8, 0x3f80_0000 + i);
            e.mem.set_u32(colors + 0x10 * i + 0x0c, 0x3f80_0000);
        }
        e.mem.set_u32(data + 0x28, colors);
    }

    let strips = e.mem.alloc(0x20 * u32::from(count).max(1));
    for i in 0..u32::from(count) {
        let s = strips + 0x20 * i;
        let pts = e.mem.alloc(0x84 * u32::from(max_pts).max(1));
        for p in 0..u32::from(max_pts) {
            let pt = pts + 0x84 * p;
            e.mem.set_u32(pt + 0x7c, (0.6 + 0.1 * p as f32).to_bits());
            e.mem.set_u32(pt + 0x80, (1.3 + 0.2 * p as f32).to_bits());
        }
        e.mem.set_u32(s, pts);
        e.mem.set_u16(s + 4, 1);
        e.mem.set_u16(s + 6, 3);
        e.mem.set_u32(s + 8, u32::from(max_pts));
        e.mem.set_u32(s + 0x0c, u32::from(max_pts));
        e.mem.set_u32(s + 0x10, u32::from(max_pts));
        e.mem.set_u32(s + 0x14, 0);
        e.mem.set_u32(s + 0x18, 1);
        e.mem.set_u32(s + 0x1c, (0.25 + i as f32).to_bits());
    }
    e.mem.set_u32(data + 0x7c, strips);
    data
}

fn make_mesh_data(e: &mut Engine, pool_count: u16, active: u16, vertices: u16) -> (u32, u32) {
    let (data, _) = make_vtable_object(e, 0x98, 0);
    let (meshes, meshes_vt) = make_vtable_object(e, 0xc0, 1);
    let children = e.mem.alloc(0x40);
    for i in 0..4u32 {
        let child = e.mem.alloc(0x40);
        e.mem.set_u32(child + 0x30, 0x17);
        e.mem
            .set_u32(children + 4 * i, if i == 1 { 0 } else { child });
    }
    e.mem.set_u32(meshes + 0xa0, children);
    e.mem.set_u32(meshes + 4, 2);

    e.mem.set_u16(data + 8, vertices);
    let block = e.mem.alloc(0x0c * u32::from(vertices).max(1));
    e.mem.set_u32(data + 0x20, block);
    let block = e.mem.alloc(4 * u32::from(vertices).max(1));
    e.mem.set_u32(data + 0x4c, block);
    e.mem.set_u16(data + 0x50, active);
    let block = e.mem.alloc(4 * u32::from(vertices).max(1));
    e.mem.set_u32(data + 0x54, block);
    let infos = e.mem.alloc(0x1c * u32::from(vertices).max(1));
    for i in 0..u32::from(vertices) {
        e.mem
            .set_u16(infos + 0x1c * i + 0x18, (i as u16) % pool_count.max(1));
    }
    e.mem.set_u32(data + 0x70, infos);
    e.mem.set_u32(data + 0x7c, meshes);
    e.mem.set_u8(data + 0x80, 1);
    e.mem.set_u32(data + 0x84, 4);

    let table = e.mem.alloc(4 * u32::from(pool_count).max(1));
    for i in 0..u32::from(pool_count) {
        if i == 1 && pool_count > 2 {
            e.mem.set_u32(table + 4 * i, 0);
            continue;
        }
        let (pool, _) = make_vtable_object(e, 0x14, 0);
        let objs = e.mem.alloc(0x10);
        let (obj, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(objs, obj);
        e.mem.set_u32(objs + 4, 0);
        e.mem.set_u32(pool + 4, objs);
        e.mem.set_u16(pool + 8, 4);
        e.mem.set_u16(pool + 0x0a, 2);
        e.mem.set_u32(table + 4 * i, pool);
    }
    e.mem.set_u32(data + 0x8c, table);
    e.mem.set_u16(data + 0x90, pool_count);
    e.mem.set_u16(data + 0x92, pool_count);
    e.mem.set_u16(data + 0x94, pool_count);
    e.mem.set_u16(data + 0x96, 1);
    (data, meshes_vt)
}

// ---- strip_system (11 functions) ----

#[test]
fn strip_system_rtti_and_dtor_match_translation() {
    Diff::new(entry!(0x00c2_57c0, strip_system::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_b9b0,
        strip_system::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x110), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn strip_system_thunks_and_rendering_match_translation() {
    Diff::new(entry!(
        0x00c2_1940,
        strip_system::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let sys = e.mem.alloc(0x110);
        let stream = make_stream(e, 0x0a03_0005, &[1]);
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1950,
        strip_system::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x110);
        let b = e.mem.alloc(0x110);
        e.mem.set_u8(a + 0xc4, 1);
        e.mem.set_u8(b + 0xc4, case.word(1) as u8);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_56f0,
        strip_system::on_visible(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x110), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5700,
        strip_system::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x110);
        let stream = make_stream(e, 0x0a03_0005, &[case.word(0)]);
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5710,
        strip_system::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x18, case.word(0));
        let (m, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(CP9_SCRATCH + 0x20, m);
        let sys = e.mem.alloc(0x110);
        let stream = make_stream(e, 0x0a03_0005, &[]);
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5720,
        strip_system::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x110);
        e.mem.set_u8(sys + 0xc4, case.word(0) as u8);
        let stream = make_stream(e, 0x0a03_0005, &[]);
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5730,
        strip_system::render_immediate(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x110);
        let (renderer, _) = make_vtable_object(e, 0x220, 0);
        e.mem.set_u32(renderer + 0x200, case.word(0));
        e.mem.set_u8(renderer + 0x208, case.word(1) as u8);
        vec![sys, renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5770,
        strip_system::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x110);
        let data = e.mem.alloc(0x80);
        e.mem.set_u16(data + 8, 12);
        e.mem.set_u16(data + 0x50, 5);
        e.mem.set_u32(sys + 0xb8, data);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![sys, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_57d0,
        strip_system::create_clone(Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x110);
        let (data, _) = make_vtable_object(e, 0x80, 0);
        e.mem.set_u32(sys + 0xb8, data);
        e.mem.set_u8(sys + 0xc4, case.word(0) as u8);
        e.mem.set_u8(sys + 0xd9, case.word(0) as u8);
        vec![sys, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();
}

// ---- strip_data (24 functions) ----

#[test]
fn strip_data_queries_and_equality_match_translation() {
    Diff::new(entry!(0x00c2_5ee0, strip_data::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_17a0, strip_data::link_object(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x90), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_17b0,
        strip_data::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x90), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5cd0,
        strip_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = make_strip_data(e, 2, 4, 2, true);
        let b = make_strip_data(e, 2, 4, 2, true);
        match case.word(1) {
            1 => e.mem.set_u16(b + 0x80, 5),
            2 => e.mem.set_u32(b + 0x84, 9.0f32.to_bits()),
            3 => e.mem.set_u32(b + 0x88, f32::NAN.to_bits()),
            4 => e.mem.set_u8(b + 0x8c, 0),
            5 => {
                e.mem.set_u32(a + 0x84, f32::NAN.to_bits());
                e.mem.set_u32(b + 0x84, f32::NAN.to_bits());
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5d40,
        strip_data::initialize_point(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 0x1_0001])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_strip_data(e, 3, 4, 2, false), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5db0,
        strip_data::point_count(Ptr<_>, u32) -> u16
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_strip_data(e, 3, 4, 2, false), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5dd0,
        strip_data::max_point_count(Ptr<_>) -> u16
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[4, 16])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_strip_data(e, 2, case.word(0) as u16, 1, false)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5de0,
        strip_data::last_time(Ptr<_>, u32) -> f64
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_strip_data(e, 2, 4, 2, false), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5e00,
        strip_data::point_at(Ptr<_>, u32, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            make_strip_data(e, 2, 4, 2, false),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5e20,
        strip_data::point_size(Ptr<_>, u32, u32) -> f64
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            make_strip_data(e, 2, 4, 2, false),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5e40,
        strip_data::point_radius(Ptr<_>, u32, u32) -> f64
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            make_strip_data(e, 2, 4, 2, false),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5e70,
        strip_data::point_vertex(Ptr<_>, u32, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            make_strip_data(e, 2, 4, 2, false),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5e90,
        strip_data::point_normal(Ptr<_>, u32, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            make_strip_data(e, 2, 4, 2, false),
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5eb0,
        strip_data::highest_point_step(Ptr<_>, u32) -> f64
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[2, 3, 7, 13])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let data = make_strip_data(e, 2, 4, 2, false);
        let strip = e.mem.u32(data + 0x7c);
        e.mem.set_u16(strip + 6, case.word(0) as u16);
        vec![data, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_6350,
        strip_data::point_color(Ptr<_>, u32, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            make_strip_data(e, 2, 4, 2, case.word(0) != 0),
            case.word(1),
            1,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn strip_data_mutations_and_serialization_match_translation() {
    Diff::new(entry!(0x00c2_5ef0, strip_data::destruct(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, case| {
            setup_cp9_world(e);
            vec![make_strip_data(e, case.word(0) as u16, 2, 1, false)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_6380,
        strip_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_strip_data(e, 2, 2, 1, false), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_5f40,
        strip_data::remove_particle(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[1, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let data = make_strip_data(e, 3, 4, 2, true);
        let strip = e.mem.u32(data + 0x7c) + (case.word(0) << 5);
        e.mem.set_u16(strip + 4, case.word(1) as u16);
        vec![data, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_6000,
        strip_data::copy_members(Ptr<_>, Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let src = make_strip_data(e, case.word(0) as u16, 3, 1, false);
        let dst = e.mem.alloc(0x90);
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_6120, strip_data::add_point(Ptr<_>, u32, u32)))
        .with(cp9_float_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let data = make_strip_data(e, 2, 3, 2, case.word(1) != 0);
            let info = e.mem.u32(data + 0x70);
            if case.word(2) != 0 {
                e.mem.set_u32(info + 0x10, 0.2f32.to_bits());
            }
            let strip = e.mem.u32(data + 0x7c);
            e.mem.set_u16(strip + 4, case.word(0) as u16);
            e.mem.set_u32(strip + 0x18, case.word(0) % 3);
            vec![data, 0, 0]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_63b0,
        strip_data::create_clone(Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.register(0x00a9_63f0, |_, _| Ret::default());
        vec![
            make_strip_data(e, case.word(0) as u16, 2, 1, false),
            e.mem.alloc(0x20),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_6410, strip_data::load_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let data = e.mem.alloc(0x90);
            e.mem.set_u16(data + 8, case.word(0) as u16);
            let stream = make_stream(e, 0x0a03_0005, &[3, 1.5f32.to_bits(), 2.5f32.to_bits(), 1]);
            e.mem.set_u32(stream + 4, 19);
            vec![data, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_6570, strip_data::save_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let data = make_strip_data(e, 2, 4, 1, false);
            let stream = make_stream(e, 0x0a03_0005, &[]);
            vec![data, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_6630,
        strip_data::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 10])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let data = make_strip_data(e, 2, 4, 1, false);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![data, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- mesh_system (15 functions) ----

#[test]
fn mesh_system_passes_and_lifecycle_match_translation() {
    Diff::new(entry!(0x00c2_1e10, mesh_system::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_1900,
        mesh_system::set_model_data(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x118), e.mem.alloc(0x98)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1960,
        mesh_system::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x30, case.word(0));
        let cb_addr = 0x00ff_7c10u32;
        e.register(cb_addr, |_, _| Ret::default());
        e.mem
            .set_u32(0x011a_c2ac, if case.word(1) != 0 { cb_addr } else { 0 });
        let sys = e.mem.alloc(0x118);
        let stream = make_stream(e, 0x0a03_0005, &[1]);
        e.mem
            .set_u8(stream + 8, if case.word(2) != 0 { b'A' } else { 0 });
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1a10,
        mesh_system::purge_renderer_data_for_pools(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (data, _) = make_mesh_data(e, case.word(0) as u16, 2, 4);
        vec![data, 0x1234]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1a80,
        mesh_system::update_downward_pass(Ptr<_>, Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (sys, _) = make_vtable_object(e, 0x118, 0);
        let prop_item = e.mem.alloc(0x10);
        let (prop, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(prop + 0x0c, 1);
        e.mem.set_u32(prop_item + 8, prop);
        e.mem.set_u32(sys + 0x24, prop_item);

        let rtti_last = e.mem.alloc(8);
        e.mem.set_u32(rtti_last + 4, 0x0120_2690);
        let (c1, c1_vt) = make_vtable_object(e, 0x38, 0);
        set_slot_answer(e, c1_vt, 8, rtti_last);
        let (c2, _) = make_vtable_object(e, 0x38, 0);
        e.mem.set_u32(c1 + 0x30, c2);
        e.mem.set_u32(sys + 0x0c, c1);

        let upd = e.mem.alloc(0x10);
        e.mem.set_u32(upd, 3.5f32.to_bits());
        e.mem.set_u8(upd + 4, case.word(1) as u8);
        e.mem.set_u8(upd + 5, case.word(0) as u8);
        vec![sys, upd, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1b60,
        mesh_system::update_properties_downward(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x118);
        let (data, _) = make_mesh_data(e, 1, 1, 2);
        e.mem.set_u32(sys + 0xb8, data);
        vec![sys, 0x5555]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_1b90, mesh_system::on_visible(Ptr<_>, u32)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let sys = e.mem.alloc(0x118);
            let (data, _) = make_mesh_data(e, 1, 1, 2);
            e.mem.set_u32(sys + 0xb8, data);
            vec![sys, 0x6666]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_1bb0,
        mesh_system::set_selective_update_flags(Ptr<_>, u32, u32, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x118);
        let (data, _) = make_mesh_data(e, 1, 1, 2);
        let meshes = e.mem.u32(data + 0x7c);
        e.mem.set_u32(meshes + 0x30, 0x3f);
        e.mem.set_u32(sys + 0xb8, data);
        let sel = e.mem.alloc(4);
        let rigid = e.mem.alloc(4);
        e.mem.set_u8(rigid, 1);
        vec![sys, sel, 0, rigid]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1bf0,
        mesh_system::update_world_data(Ptr<_>, u32)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(
        const { &[(-2.5f32).to_bits(), 1.75f32.to_bits(), (-0.0f32).to_bits()] },
    )])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x118);
        let (data, _) = make_mesh_data(e, 1, 1, 2);
        e.mem.set_u32(sys + 0xb8, data);
        for i in 0..12u32 {
            e.mem
                .set_u32(sys + 0x68 + 4 * i, (i as f32 + 0.5).to_bits());
        }
        e.mem.set_u32(sys + 0x98, case.word(0));
        vec![sys, 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_1c60, mesh_system::update_world_bound(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let sys = e.mem.alloc(0x118);
            let (data, _) = make_mesh_data(e, 1, 1, 2);
            let meshes = e.mem.u32(data + 0x7c);
            e.mem.set_u32(sys + 0xb8, data);
            let dst_bound = e.mem.alloc(0x10);
            e.mem.set_u32(sys + 0x20, dst_bound);
            if case.word(0) != 0 {
                let src_bound = e.mem.alloc(0x10);
                words(
                    e,
                    src_bound,
                    &[
                        1.0f32.to_bits(),
                        2.0f32.to_bits(),
                        3.0f32.to_bits(),
                        4.0f32.to_bits(),
                    ],
                );
                e.mem.set_u32(meshes + 0x20, src_bound);
            } else {
                words(e, 0x011f_4288, &[ONE, TWO, HALF, QUARTER]);
            }
            vec![sys]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_1cb0,
        mesh_system::purge_renderer_data(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x118);
        if case.word(0) != 0 {
            let (data, _) = make_mesh_data(e, 2, 1, 2);
            e.mem.set_u32(sys + 0xb8, data);
        }
        let (m1, m1_vt) = make_vtable_object(e, 0x70, 0);
        set_slot_answer(e, m1_vt, 8, 0x0120_2500);
        let a1 = e.mem.alloc(8);
        let (o1, _) = make_vtable_object(e, 0x10, 0);
        e.mem.set_u32(a1, o1);
        e.mem.set_u32(m1 + 0x58, a1);
        e.mem.set_u16(m1 + 0x60, 2);

        let (m2, m2_vt) = make_vtable_object(e, 0x30, 0);
        set_slot_answer(e, m2_vt, 8, 0x0120_2530);
        let a2 = e.mem.alloc(8);
        let (o2, _) = make_vtable_object(e, 0x10, 0);
        e.mem.set_u32(a2, o2);
        e.mem.set_u32(m2 + 0x1c, a2);
        e.mem.set_u16(m2 + 0x22, 1);

        let n1 = e.mem.alloc(0x0c);
        let n2 = e.mem.alloc(0x0c);
        let n3 = e.mem.alloc(0x0c);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 8, m1);
        e.mem.set_u32(n2, n3);
        e.mem.set_u32(n2 + 8, 0);
        e.mem.set_u32(n3 + 8, m2);
        e.mem.set_u32(sys + 0xc8, n1);
        vec![sys, 0x8888]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1dc0,
        mesh_system::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x118);
        let (data, _) = make_mesh_data(e, 1, 2, 4);
        e.mem.set_u32(sys + 0xb8, data);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![sys, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1e20,
        mesh_system::create_clone(Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x118);
        let (data, _) = make_mesh_data(e, 1, 1, 2);
        e.mem.set_u32(sys + 0xb8, data);
        e.mem.set_u32(sys + 0x110, 4.25f32.to_bits());
        e.mem.set_u8(sys + 0x114, case.word(0) as u8);
        vec![sys, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_1e90, mesh_system::factory() -> u32))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_1ed0,
        mesh_system::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x118), case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- mesh_data (20 functions) ----

#[test]
fn mesh_data_lifecycle_and_pools_match_translation() {
    Diff::new(entry!(0x00c3_0a80, mesh_data::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_0bd0,
        mesh_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (data, _) = make_mesh_data(e, 2, 1, 2);
        vec![data, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_08d0,
        mesh_data::set_active_vertex_count(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2, 5, 0x1_0001])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (data, _) = make_mesh_data(e, 1, 3, 4);
        vec![data, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_0920, mesh_data::process_clone(Ptr<_>, u32)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let (data, _) = make_mesh_data(e, 1, 1, 2);
            vec![data, e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_0940,
        mesh_data::register_streamables(Ptr<_>, u32) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let (data, _) = make_mesh_data(e, 1, 1, 2);
        vec![data, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_0970,
        mesh_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let (a, vt) = make_mesh_data(e, 1, 1, 2);
        set_slot_answer(e, vt, 0x5c, case.word(1));
        let (b, _) = make_mesh_data(e, 1, 1, 2);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_09a0,
        mesh_data::pool_array_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let arr = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, block);
        vec![arr, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_09d0, mesh_data::destruct(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let (data, _) = make_mesh_data(e, case.word(0) as u16, 1, 2);
            vec![data]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_0a90,
        mesh_data::resolve_added_particles(Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (data, _) = make_mesh_data(e, 1, 1, 4);
        e.mem.set_u16(data + 0x78, case.word(0) as u16);
        e.mem.set_u16(data + 0x7a, 0);
        vec![data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_0ae0,
        mesh_data::copy_members(Ptr<_>, Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (src, vt) = make_mesh_data(e, 1, 1, 2);
        let (copied_mesh, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(copied_mesh + 4, 1);
        set_slot_answer(e, vt, 0x48, if case.word(0) != 0 { copied_mesh } else { 0 });
        let (dst, _) = make_mesh_data(e, 1, 1, 2);
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_0b70, mesh_data::link_object(Ptr<_>, u32)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let (data, _) = make_mesh_data(e, 1, 1, 2);
            let (obj, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(obj + 4, 1);
            e.mem
                .set_u32(CP9_SCRATCH + 0x20, if case.word(0) != 0 { obj } else { 0 });
            vec![data, e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_0c00, mesh_data::construct(Ptr<_>) -> Ptr<_>))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            e.register(0x00a9_63f0, |_, _| Ret::default());
            vec![e.mem.alloc(0x98)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_0c50,
        mesh_data::create_clone(Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        e.register(0x00a9_63f0, |_, _| Ret::default());
        let (data, vt) = make_mesh_data(e, 1, 1, 2);
        let (copy, _) = make_vtable_object(e, 0xc0, 0);
        set_slot_answer(e, vt, 0x48, copy);
        vec![data, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_0ca0, mesh_data::factory() -> u32))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            e.register(0x00a9_63f0, |_, _| Ret::default());
            e.mem.set_u32(CP9_SCRATCH, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_0cc0, mesh_data::save_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let (data, _) = make_mesh_data(e, case.word(0) as u16, 1, 2);
            let stream = make_stream(e, 0x0a03_0005, &[]);
            vec![data, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_0df0,
        mesh_data::return_to_pool(Ptr<_>, u32, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 5]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (data, _) = make_mesh_data(e, 3, 2, 4);
        let (obj, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(obj + 4, 1);
        vec![data, case.word(0), if case.word(1) != 0 { obj } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_0e80, mesh_data::remove_particle(Ptr<_>, u32)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let (data, _) = make_mesh_data(e, 2, 2, 3);
            vec![data, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_0f90,
        mesh_data::set_num_generations(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2, 4]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 4, case.word(1));
        let (data, _) = make_mesh_data(e, 2, 1, 2);
        vec![data, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_1090, mesh_data::load_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0x0a01_0000, 0x0a02_0000])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let (data, _) = make_mesh_data(e, 0, 1, 4);
            let stream = make_stream(e, case.word(0), &[6, 1, 2, 0, 3]);
            e.mem.set_u32(stream + 4, 19);
            vec![data, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_1210,
        mesh_data::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (data, _) = make_mesh_data(e, 1, 1, 2);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![data, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
