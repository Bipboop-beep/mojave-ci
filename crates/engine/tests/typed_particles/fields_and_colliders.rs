//! Differential tests for `NiPSysRadialFieldModifier`, `NiPSysPlanarCollider` and
//! `NiPSysMeshUpdateModifier` (`gamebryo-046`: 42 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{mesh_update, planar_collider, radial_field};

fn f(v: f32) -> u32 {
    v.to_bits()
}

/// Writes an `NiTransform` (3x3 rotation + translation + scale = 13 words) at `addr`.
fn write_transform(e: &mut Engine, addr: u32, rot: [f32; 9], pos: [f32; 3], scale: f32) {
    for (i, &r) in rot.iter().enumerate() {
        e.mem.set_u32(addr + 4 * i as u32, f(r));
    }
    for (i, &p) in pos.iter().enumerate() {
        e.mem.set_u32(addr + 0x24 + 4 * i as u32, f(p));
    }
    e.mem.set_u32(addr + 0x30, f(scale));
}

/// Allocates an `NiPSysData` with `positions`, `velocities` and `last_updates`.
fn make_field_data(
    e: &mut Engine,
    positions: &[[f32; 3]],
    velocities: &[[f32; 3]],
    last_updates: &[f32],
) -> u32 {
    let data = e.mem.alloc(0x80);
    let count = positions.len();
    e.mem.set_u16(data + 0x50, count as u16);
    let verts = e.mem.alloc((count.max(1) * 12) as u32);
    let infos = e.mem.alloc((count.max(1) * 0x1c) as u32);
    for i in 0..count {
        for c in 0..3 {
            e.mem
                .set_u32(verts + (i * 12 + c * 4) as u32, f(positions[i][c]));
            e.mem
                .set_u32(infos + (i * 0x1c + c * 4) as u32, f(velocities[i][c]));
        }
        e.mem
            .set_u32(infos + (i * 0x1c + 0x14) as u32, f(last_updates[i]));
    }
    e.mem.set_u32(data + 0x20, verts);
    e.mem.set_u32(data + 0x70, infos);
    data
}

/// Allocates a `NiPSysRadialFieldModifier` wired to a target system and field `NiAVObject`.
fn make_radial_field(e: &mut Engine, with_field_object: bool) -> u32 {
    let modifier = e.mem.alloc(0x34);
    let system = e.mem.alloc(0x110);
    write_transform(
        e,
        system + 0x68,
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [0.125, -0.25, 0.5],
        1.0,
    );
    e.mem.set_u32(modifier + 0x10, system);
    if with_field_object {
        let field_obj = e.mem.alloc(0x100);
        write_transform(
            e,
            field_obj + 0x68,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [0.375, -0.75, 1.125],
            1.0,
        );
        e.mem.set_u32(modifier + 0x18, field_obj);
    }
    e.mem.set_u32(modifier + 0x1c, f(2.333_333_3));
    e.mem.set_u32(modifier + 0x20, f(1.5));
    e.mem.set_u8(modifier + 0x24, 1);
    e.mem.set_u32(modifier + 0x2c, f(50.0));
    e.mem.set_u32(modifier + 0x30, f(0.75));
    modifier
}

/// Allocates a `NiPSysPlanarCollider` with a valid plane, axes, bounds and transform.
fn make_planar_collider(e: &mut Engine) -> u32 {
    let col = e.mem.alloc(0x100);
    e.mem.set_u32(col + 0x08, f(0.75)); // bounce
    e.mem.set_u32(col + 0x20, f(1.0)); // collision_time
    e.mem.set_u32(col + 0x30, f(6.0)); // width
    e.mem.set_u32(col + 0x34, f(4.0)); // height
                                       // x_axis = (1, 0, 0), y_axis = (0, 1, 0)
    words(e, col + 0x38, &[f(1.0), f(0.0), f(0.0)]);
    words(e, col + 0x44, &[f(0.0), f(1.0), f(0.0)]);
    e.mem.set_u32(col + 0x50, f(9.0)); // half_width^2
    e.mem.set_u32(col + 0x54, f(4.0)); // half_height^2
                                       // plane: z = 0 -> normal (0, 0, 1), constant 0
    words(e, col + 0x58, &[f(0.0), f(0.0), f(1.0), f(0.0)]);
    // plane origin (0, 0, 0) & identity rotation at +0x74
    words(e, col + 0x68, &[f(0.0), f(0.0), f(0.0)]);
    words(
        e,
        col + 0x74,
        &[
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
        ],
    );
    col
}

/// Allocates a `NiPSysMeshUpdateModifier` with an `NiTArray` of `meshes` at `+0x18`.
fn make_mesh_update_modifier(e: &mut Engine, meshes: &[u32], max_size: u16) -> u32 {
    let modifier = e.mem.alloc(0x28);
    let array = modifier + 0x18;
    let buf = e
        .mem
        .alloc((meshes.len().max(usize::from(max_size)).max(1) * 4) as u32);
    let mut non_null = 0u16;
    for (i, &m) in meshes.iter().enumerate() {
        e.mem.set_u32(buf + 4 * i as u32, m);
        if m != 0 {
            non_null += 1;
        }
    }
    e.mem.set_u32(array + 4, buf);
    e.mem.set_u16(array + 8, max_size.max(meshes.len() as u16));
    e.mem.set_u16(array + 0x0a, meshes.len() as u16);
    e.mem.set_u16(array + 0x0c, non_null);
    e.mem.set_u16(array + 0x0e, 2);
    modifier
}

/// Allocates a `NiTArray` pool containing `items` (with refcount `3` on non-null items).
fn make_pool(e: &mut Engine, items: &[u32], max_size: u16) -> u32 {
    let pool = e.mem.alloc(0x10);
    let buf = e
        .mem
        .alloc((items.len().max(usize::from(max_size)).max(1) * 4) as u32);
    let mut non_null = 0u16;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(buf + 4 * i as u32, item);
        if item != 0 {
            non_null += 1;
        }
    }
    e.mem.set_u32(pool + 4, buf);
    e.mem.set_u16(pool + 8, max_size);
    e.mem.set_u16(pool + 0x0a, items.len() as u16);
    e.mem.set_u16(pool + 0x0c, non_null);
    e.mem.set_u16(pool + 0x0e, 1);
    pool
}

// ---- radial_field (8 functions) ----

#[test]
fn radial_field_methods_match_translation() {
    Diff::new(entry!(0x00c2_85c0, radial_field::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_7770,
        radial_field::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let m = make_radial_field(e, true);
        let stream = make_stream(e, 0x1401_0001, &[]);
        vec![m, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_85a0,
        radial_field::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x34), e.mem.alloc(0x34)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_85d0,
        radial_field::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(0));

        vec![make_radial_field(e, true), e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8620,
        radial_field::update_no_attenuation_no_dir_no_dist(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = make_radial_field(e, true);
        let data = if case.word(0) == 0 {
            make_field_data(e, &[], &[], &[])
        } else {
            make_field_data(
                e,
                &[
                    [1.1, -2.3, 3.7],
                    [4.2, 5.1, -6.9],
                    [-0.333_333_34, 7.777_777_7, 1.0 / 3.0],
                ],
                &[[0.5, -0.25, 1.25], [0.0, 0.0, 0.0], [-1.5, 2.5, -3.5]],
                &[1.25, 2.5, 0.7],
            )
        };
        vec![m, f(2.5), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8760,
        radial_field::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(e, 0x1401_0001, &[f(0.85)]);
        vec![e.mem.alloc(0x34), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_87a0,
        radial_field::update(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = make_radial_field(e, case.word(0) != 2);
        let data = if case.word(0) == 1 {
            make_field_data(e, &[], &[], &[])
        } else {
            make_field_data(
                e,
                &[
                    [0.375, -0.75, 1.125],           // squared == 0 (unattenuated)
                    [1.7, -2.1, 3.3],                // within max_distance_sqr
                    [20.0, 20.0, 20.0],              // beyond max_distance_sqr
                    [-0.333_333_34, 1.0 / 7.0, 2.9], // elapsed == 0 skip
                ],
                &[
                    [0.25, -0.5, 0.75],
                    [1.1, -2.2, 3.3],
                    [0.1, 0.2, 0.3],
                    [4.0, 5.0, 6.0],
                ],
                &[1.0, 0.3, 1.0, 2.5],
            )
        };
        match case.word(0) {
            0 => e.mem.set_u32(m + 0x1c, f(0.0)), // magnitude == 0
            3 => {
                // Fast-path: !use_max_distance && attenuation == 0
                e.mem.set_u8(m + 0x24, 0);
                e.mem.set_u32(m + 0x20, f(0.0));
            }
            4 => {
                // Fast-path: !use_max_distance && radial_type == 0
                e.mem.set_u8(m + 0x24, 0);
                e.mem.set_u32(m + 0x30, f(0.0));
            }
            5 => {
                // General path with use_max_distance=1, attenuation=0 (unattenuated branch)
                e.mem.set_u8(m + 0x24, 1);
                e.mem.set_u32(m + 0x20, f(0.0));
            }
            6 => {
                // General path with use_max_distance=1, attenuation=1.5 (attenuated + beyond + squared==0)
                e.mem.set_u8(m + 0x24, 1);
                e.mem.set_u32(m + 0x20, f(1.5));
            }
            7 => {
                // General path with use_max_distance=0, attenuation!=0 && radial_type!=0
                e.mem.set_u8(m + 0x24, 0);
                e.mem.set_u32(m + 0x20, f(1.25));
                e.mem.set_u32(m + 0x30, f(0.6));
            }
            _ => {}
        }
        vec![m, f(2.5), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8a90,
        radial_field::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = make_radial_field(e, true);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![m, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- planar_collider (15 functions) ----

#[test]
fn planar_collider_lifecycle_and_io_match_translation() {
    Diff::new(entry!(0x00c2_99d0, planar_collider::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_8d00,
        planar_collider::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x100), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_7ac0,
        planar_collider::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x5555])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x20, case.word(0));
        vec![e.mem.alloc(0x100), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9450,
        planar_collider::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let col = e.mem.alloc(0x100);
        let clone = e.mem.alloc(0x100);
        let obj = e.mem.alloc(0x20);
        let obj_clone = e.mem.alloc(0x20);
        if case.word(0) != 0 {
            e.mem.set_u32(col + 0x2c, obj);
        }
        let proc_obj = e.mem.alloc(0x10);
        e.mem.set_u32(proc_obj, 0x3333);
        e.mem.set_u32(CP9_SCRATCH + 0x60, col);
        e.mem.set_u32(CP9_SCRATCH + 0x64, clone);
        e.mem.set_u32(CP9_SCRATCH + 0x68, obj);
        e.mem.set_u32(CP9_SCRATCH + 0x6c, obj_clone);
        e.mem
            .set_u32(CP9_SCRATCH + 0x70, u32::from(case.word(0) == 2));
        e.register(0x00a5_3c30, |e, a| {
            let key = a[1];
            if key == e.mem.u32(CP9_SCRATCH + 0x60) {
                e.mem.set_u32(a[2], e.mem.u32(CP9_SCRATCH + 0x64));
                ret_u32(1)
            } else if key == e.mem.u32(CP9_SCRATCH + 0x68) {
                let found = e.mem.u32(CP9_SCRATCH + 0x70);
                if found != 0 {
                    e.mem.set_u32(a[2], e.mem.u32(CP9_SCRATCH + 0x6c));
                }
                ret_u32(found)
            } else {
                e.mem.set_u32(a[2], 0);
                ret_u32(0)
            }
        });
        vec![col, proc_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9770,
        planar_collider::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(e, 0x1401_0001, &[f(0.75), 0x0001_0101, f(5.0), f(3.5)]);
        vec![e.mem.alloc(0x100), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9900,
        planar_collider::construct(
            Ptr<_>,
            f32,
            u32,
            u32,
            u32,
            u32,
            f32,
            f32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<_>
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![
            e.mem.alloc(0x100),
            f(0.8),
            1,
            0,
            0x2222,
            0x3333,
            f(4.5),
            f(2.25),
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
            f(0.0),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_99e0,
        planar_collider::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let col = e.mem.alloc(0x100);
        if case.word(0) != 0 {
            let (next, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(next + 4, 1);
            e.mem.set_u32(col + 0x28, next);
        }
        vec![col, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9a30,
        planar_collider::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let col = make_planar_collider(e);
        vec![col, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_9af0, planar_collider::factory() -> Ptr<_>))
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
        0x00c2_97f0,
        planar_collider::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let col = make_planar_collider(e);
        e.mem.set_u32(col + 0x2c, 0x4444);
        let stream = make_stream(e, 0x1401_0001, &[]);
        vec![col, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9870,
        planar_collider::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = make_planar_collider(e);
        let b = make_planar_collider(e);
        let (o1, o1_vt) = make_vtable_object(e, 0x20, 1);
        let (o2, _) = make_vtable_object(e, 0x20, 1);
        match case.word(1) {
            1 => e.mem.set_u32(a + 0x2c, o1),
            2 => {
                e.mem.set_u32(a + 0x2c, o1);
                e.mem.set_u32(b + 0x2c, o2);
                set_slot_answer(e, o1_vt, 0x5c, 0);
            }
            3 => {
                e.mem.set_u32(a + 0x2c, o1);
                e.mem.set_u32(b + 0x2c, o2);
            }
            4 => e.mem.set_u32(b + 0x30, f(9.0)),
            5 => e.mem.set_u32(b + 0x34, f(9.0)),
            6 => e.mem.set_u32(CP9_SCRATCH + 0x34, 1),
            7 => {
                // First `0043_9090` call returns 0 (x_axis equal), second returns 1 (y_axis differs).
                e.mem.set_u32(CP9_SCRATCH + 0x60, 0);
                e.register(0x0043_9090, |e, _| {
                    let n = e.mem.u32(CP9_SCRATCH + 0x60);
                    e.mem.set_u32(CP9_SCRATCH + 0x60, n + 1);
                    ret_u32(n)
                });
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9b70,
        planar_collider::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 20])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let col = make_planar_collider(e);
        if case.word(0) != 0 {
            let obj = e.mem.alloc(0x20);
            e.mem.set_u32(obj + 8, 0x010b_e8cc);
            e.mem.set_u32(col + 0x2c, obj);
        }
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![col, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn planar_collider_math_methods_match_translation() {
    Diff::new(entry!(
        0x00c2_9320,
        planar_collider::update(Ptr<_>, f32, Ptr<_>, u32)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let col = make_planar_collider(e);
        // Non-axis-aligned normal for rounding-sensitive dot products.
        words(
            e,
            col + 0x58,
            &[f(0.267_261_24), f(0.534_522_5), f(0.801_783_7), f(0.0)],
        );
        e.mem.set_u32(col + 0x08, f(0.733_333_35));
        e.mem.set_u32(col + 0x20, f(1.5));
        let vel = match case.word(0) {
            0 => [-0.1, -0.2, -0.3], // d < 0 < epsilon, now == collision_time -> sliding branch
            1 => [1.3, 2.7, 3.9],    // d > epsilon, now == collision_time -> bounce branch
            _ => [-1.3, 0.7, -2.1],  // now != collision_time -> bounce branch
        };
        let data = make_field_data(e, &[[0.0, 0.0, 0.0]], &[vel], &[0.0]);
        let time = if case.word(0) == 2 { 2.0 } else { 1.5 };
        vec![col, f(time), data, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_94b0,
        planar_collider::set_resolve_constants(Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let col = make_planar_collider(e);
        let manager = e.mem.alloc(0x20);
        let system = e.mem.alloc(0x110);
        write_transform(
            e,
            system + 0x68,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [0.5, -0.5, 0.25],
            1.0,
        );
        e.mem.set_u32(manager + 0x10, system);
        e.mem.set_u32(col + 0x24, manager);
        let obj = e.mem.alloc(0x100);
        write_transform(
            e,
            obj + 0x68,
            [0.8, -0.6, 0.0, 0.6, 0.8, 0.0, 0.0, 0.0, 1.0],
            [1.25, -2.5, 3.75],
            1.5,
        );
        let (next, _) = make_vtable_object(e, 0x20, 0);
        match case.word(0) {
            0 => {
                // Zero plane, no collider object -> recomputes without object branch.
                words(e, col + 0x58, &[0, 0, 0, 0]);
                e.mem.set_u32(col + 0x28, next);
            }
            1 => {
                // Zero plane, with collider object -> full transform + normal rotation path.
                words(e, col + 0x58, &[0, 0, 0, 0]);
                e.mem.set_u32(col + 0x2c, obj);
                e.mem.set_u32(col + 0x28, next);
            }
            2 => {
                // Non-zero plane, no collider object -> skips recompute.
            }
            3 => {
                // Non-zero plane, with collider object, transforms equal -> skips recompute.
                e.mem.set_u32(col + 0x2c, obj);
                e.mem.set_u32(CP9_SCRATCH + 0x38, 0);
            }
            4 => {
                // Non-zero plane, with collider object, first transform differs -> recomputes.
                e.mem.set_u32(col + 0x2c, obj);
                e.mem.set_u32(CP9_SCRATCH + 0x38, 1);
            }
            _ => {
                // Non-zero plane, first transform equal, second (system) differs -> recomputes.
                e.mem.set_u32(col + 0x2c, obj);
                e.mem.set_u32(CP9_SCRATCH + 0x60, 0);
                e.register(0x00a8_6c30, |e, _| {
                    let n = e.mem.u32(CP9_SCRATCH + 0x60);
                    e.mem.set_u32(CP9_SCRATCH + 0x60, n + 1);
                    ret_u32(n)
                });
            }
        }
        vec![col]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8d10,
        planar_collider::resolve(Ptr<_>, f32, Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let col = make_planar_collider(e);
        let end_time = e.mem.alloc(4);
        e.mem.set_u32(end_time, f(2.0));
        // Default: nudge guard already initialized for most cases, cleared on case 5.
        e.mem.set_u32(0x0120_26c4, 1);
        e.mem.set_u32(0x0120_26c0, f(0.000_000_476_837_16));
        let (pos, vel) = match case.word(0) {
            0 => ([1.0, 0.5, 0.0001], [0.0, 0.0, -1.0]), // on-plane inside bounds -> returns `col`
            1 => ([10.0, 0.5, 0.0001], [0.0, 0.0, -1.0]), // on-plane outside half_width
            2 => ([1.0, 10.0, 0.0001], [0.0, 0.0, -1.0]), // on-plane outside half_height
            3 => ([1.0, 0.5, 2.0], [0.0, 0.0, 1.0]),     // off-plane moving away
            4 => ([1.0, 0.5, 1.0], [0.0, 0.0, -1.0]),    // off-plane landing within epsilon of 0
            5 => {
                // Crossing from positive side, NUDGE_GUARD == 0 -> runs `ci_pow` init, collides.
                e.mem.set_u32(0x0120_26c4, 0);
                ([0.5, -0.5, 1.0], [0.25, 0.5, -3.0])
            }
            6 => {
                // Crossing from positive side, next collider's `Resolve` returns non-zero override.
                let next = make_vtable_object(e, 0x2c, 0).0;
                set_slot_answer(e, e.mem.u32(next), 0x8c, 0x9999);
                e.mem.set_u32(col + 0x28, next);
                ([0.5, -0.5, 1.0], [0.25, 0.5, -3.0])
            }
            7 => {
                // Crossing from positive side with slanted plane to trigger positive-side nudge.
                words(
                    e,
                    col + 0x58,
                    &[f(0.267_261_24), f(0.534_522_5), f(0.801_783_7), f(0.3)],
                );
                e.mem.set_u32(col + 0x50, f(100.0));
                e.mem.set_u32(col + 0x54, f(100.0));
                ([0.333_333_34, 1.7, 2.9], [-0.7, -1.1, -4.3])
            }
            8 => {
                // Crossing from negative side with slanted plane to trigger negative-side nudge.
                words(
                    e,
                    col + 0x58,
                    &[f(0.267_261_24), f(0.534_522_5), f(0.801_783_7), f(-0.3)],
                );
                e.mem.set_u32(col + 0x50, f(100.0));
                e.mem.set_u32(col + 0x54, f(100.0));
                ([-0.333_333_34, -1.7, -2.9], [0.7, 1.1, 4.3])
            }
            9 => ([10.0, 0.5, 1.0], [0.0, 0.0, -3.0]), // crossing outside half_width
            _ => ([0.5, 10.0, 1.0], [0.0, 0.0, -3.0]), // crossing outside half_height
        };
        let data = make_field_data(e, &[pos], &[vel], &[0.0]);
        vec![col, f(1.0), end_time, data, 0]
    })
    .run()
    .assert_same();
}

// ---- mesh_update (19 functions) ----

#[test]
fn mesh_update_methods_match_translation() {
    Diff::new(entry!(0x00c2_1720, mesh_update::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_1840,
        mesh_update::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 12])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![make_mesh_update_modifier(e, &[], 0), strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0f00,
        mesh_update::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(e, 0x1401_0001, &[0x1000, 1]);
        vec![make_mesh_update_modifier(e, &[], 0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0f30,
        mesh_update::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (m1, _) = make_vtable_object(e, 0x20, 0);
        let modifier = if case.word(0) != 0 {
            make_mesh_update_modifier(e, &[0, m1], 2)
        } else {
            make_mesh_update_modifier(e, &[], 0)
        };
        let clone = e.mem.alloc(0x28);
        let proc_obj = e.mem.alloc(0x10);
        e.mem.set_u32(proc_obj, 0x3333);
        e.mem.set_u32(CP9_SCRATCH + 0x10, 1);
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        vec![modifier, proc_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0f80,
        mesh_update::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let (m1, _) = make_vtable_object(e, 0x20, 0);
        let (stream, _) = make_vtable_object(e, 0x40, 0);
        vec![make_mesh_update_modifier(e, &[0, m1], 2), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0fd0,
        mesh_update::array_pop_back(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (elem, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(elem + 4, 2);
        let pool = match case.word(0) {
            0 => make_pool(e, &[], 2),
            1 => make_pool(e, &[0], 2),
            _ => make_pool(e, &[elem], 2),
        };
        let out = e.mem.alloc(4);
        vec![pool, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1080,
        mesh_update::update(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let data = e.mem.alloc(0xa0);
        let active = if case.word(0) == 0 { 0u16 } else { 2u16 };
        e.mem.set_u16(data + 0x50, active);
        let verts = e.mem.alloc(24);
        words(
            e,
            verts,
            &[f(1.0), f(2.0), f(3.0), f(-4.5), f(5.25), f(-6.75)],
        );
        let sizes = e.mem.alloc(8);
        words(e, sizes, &[f(2.333_333_3), f(-1.7)]);
        let radii = e.mem.alloc(8);
        words(e, radii, &[f(0.6), f(1.333_333_4)]);
        let infos = e.mem.alloc(0x38);
        e.mem.set_u32(infos + 0x0c, f(0.25));
        e.mem.set_u32(infos + 0x1c + 0x0c, f(1.75));
        let node = e.mem.alloc(0xb0);
        let children = e.mem.alloc(8);
        let (mesh0, _) = make_vtable_object(e, 0x80, 0);
        let (mesh1, _) = make_vtable_object(e, 0x80, 0);
        e.mem.set_u32(children, mesh0);
        e.mem.set_u32(children + 4, mesh1);
        e.mem.set_u32(node + 0xa0, children);
        e.mem.set_u32(data + 0x20, verts);
        e.mem.set_u32(data + 0x4c, radii);
        e.mem.set_u32(data + 0x54, sizes);
        e.mem.set_u32(data + 0x70, infos);
        e.mem.set_u32(data + 0x7c, node);
        if case.word(0) == 2 {
            let angles = e.mem.alloc(8);
            words(e, angles, &[f(0.5), f(-1.25)]);
            let axes = e.mem.alloc(24);
            words(e, axes, &[f(1.0), f(0.0), f(0.0), f(0.0), f(1.0), f(0.0)]);
            e.mem.set_u32(data + 0x5c, angles);
            e.mem.set_u32(data + 0x60, axes);
        }
        vec![make_mesh_update_modifier(e, &[], 0), f(1.0), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_11c0,
        mesh_update::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let modifier = if case.word(0) != 0 {
            make_mesh_update_modifier(e, &[0x1111, 0x2222], 2)
        } else {
            make_mesh_update_modifier(e, &[], 0)
        };
        let stream = make_stream(e, 0x1401_0001, &[]);
        vec![modifier, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1230,
        mesh_update::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let (m1, m1_vt) = make_vtable_object(e, 0x20, 1);
        let (m2, _) = make_vtable_object(e, 0x20, 1);
        let (a, b) = match case.word(1) {
            0 => (
                make_mesh_update_modifier(e, &[], 0),
                make_mesh_update_modifier(e, &[], 0),
            ),
            1 => (
                make_mesh_update_modifier(e, &[m1], 1),
                make_mesh_update_modifier(e, &[], 0),
            ),
            2 => (
                make_mesh_update_modifier(e, &[0], 1),
                make_mesh_update_modifier(e, &[m2], 1),
            ),
            3 => (
                make_mesh_update_modifier(e, &[m1], 1),
                make_mesh_update_modifier(e, &[0], 1),
            ),
            4 => {
                set_slot_answer(e, m1_vt, 0x5c, 0);
                (
                    make_mesh_update_modifier(e, &[m1], 1),
                    make_mesh_update_modifier(e, &[m2], 1),
                )
            }
            5 => (
                make_mesh_update_modifier(e, &[0, m1], 2),
                make_mesh_update_modifier(e, &[0, m2], 2),
            ),
            _ => (
                make_mesh_update_modifier(e, &[m1], 1),
                make_mesh_update_modifier(e, &[m2], 1),
            ),
        };
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_update_pools_and_cloning_match_translation() {
    Diff::new(entry!(
        0x00c2_12b0,
        mesh_update::fill_pool(Ptr<_>, u32, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let data = e.mem.alloc(0xa0);
        let pools = e.mem.alloc(8);
        e.mem.set_u32(data + 0x8c, pools);
        e.mem.set_u16(data + 0x92, 2);
        let empty_pool = make_pool(e, &[], 0);
        let sized_pool = make_pool(e, &[], 2);
        let (clone, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(clone + 4, 2);
        let (idx, pool_ptr) = match case.word(0) {
            0 => (2u32, 0u32),       // index >= pool_count
            1 => (0u32, 0u32),       // null pool
            2 => (0u32, empty_pool), // pool max_size == 0
            3 => {
                // pool max_size == 2, clone_default returns 0
                e.mem.set_u32(CP9_SCRATCH + 0x4c, 0);
                (0u32, sized_pool)
            }
            _ => {
                // pool max_size == 2, clone_default returns non-null
                e.mem.set_u32(CP9_SCRATCH + 0x4c, clone);
                (0u32, sized_pool)
            }
        };
        e.mem.set_u32(pools, pool_ptr);
        vec![data, idx, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1340,
        mesh_update::remove_from_pool(Ptr<_>, u32, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let data = e.mem.alloc(0xa0);
        let pools = e.mem.alloc(8);
        e.mem.set_u32(data + 0x8c, pools);
        e.mem.set_u16(data + 0x92, 1);
        let (old_res, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_res + 4, 1);
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, old_res);
        let (item, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(item + 4, 3);
        let idx = match case.word(0) {
            0 => 2u32, // index >= pool_count
            1 => 0u32, // null pool
            2 => {
                let p = make_pool(e, &[], 2);
                e.mem.set_u32(pools, p);
                0u32
            }
            _ => {
                let p = make_pool(e, &[item], 2);
                e.mem.set_u32(pools, p);
                0u32
            }
        };
        vec![data, idx, result]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1400,
        mesh_update::initialize(Ptr<_>, Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (src_mesh, _) = make_vtable_object(e, 0x80, 0);
        let modifier = make_mesh_update_modifier(e, &[src_mesh], 1);
        let system = e.mem.alloc(0x110);
        e.mem.set_u32(modifier + 0x10, system);
        let data = e.mem.alloc(0xa0);
        let infos = e.mem.alloc(0x1c);
        e.mem
            .set_u16(infos + 0x18, if case.word(0) == 2 { 5 } else { 0 });
        e.mem.set_u32(data + 0x70, infos);
        let (node, _) = make_vtable_object(e, 0x40, 0);
        e.mem.set_u32(data + 0x7c, node);
        let pools = e.mem.alloc(4);
        e.mem.set_u32(data + 0x8c, pools);
        e.mem.set_u16(data + 0x92, 1);
        let (pooled_mesh, _) = make_vtable_object(e, 0x80, 0);
        e.mem.set_u32(pooled_mesh + 4, 3);
        let (cloned_mesh, _) = make_vtable_object(e, 0x80, 0);
        e.mem.set_u32(cloned_mesh + 4, 2);
        if case.word(0) == 0 {
            let p = make_pool(e, &[pooled_mesh], 1);
            e.mem.set_u32(pools, p);
        } else {
            // Empty pool -> falls back to `clone_default`.
            let p = make_pool(e, &[], 1);
            e.mem.set_u32(pools, p);
            e.mem.set_u32(CP9_SCRATCH + 0x4c, cloned_mesh);
        }
        vec![modifier, data, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_14c0,
        mesh_update::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x18, case.word(0));
        let (m1, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(m1 + 4, 2);
        // First link ID is consumed by `modifier_base::link_object`, next two by loop.
        e.mem.set_u32(CP9_SCRATCH + 0x20, 0);
        e.mem.set_u32(CP9_SCRATCH + 0x24, 0);
        e.mem.set_u32(CP9_SCRATCH + 0x28, m1);
        vec![make_mesh_update_modifier(e, &[], 0), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1550,
        mesh_update::post_link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (m1, _) = make_vtable_object(e, 0x20, 0);
        let modifier = make_mesh_update_modifier(e, &[0, m1], 2);
        let system = e.mem.alloc(0x110);
        let (data, _) = make_vtable_object(e, 0xa0, 0);
        let pools = e.mem.alloc(12);
        let p1 = make_pool(e, &[], 1);
        e.mem.set_u32(pools + 4, p1);
        e.mem.set_u32(data + 0x8c, pools);
        e.mem.set_u16(data + 0x92, 3); // 3 > max_size (2) tests both bounds checks
        e.mem.set_u8(data + 0x80, u8::from(case.word(0) == 2));
        let (clone, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(clone + 4, 2);
        e.mem.set_u32(CP9_SCRATCH + 0x4c, clone);
        e.mem.set_u32(system + 0xb8, data);
        e.mem.set_u32(modifier + 0x10, system);
        let version = if case.word(0) == 0 {
            0x0a01_0000
        } else {
            0x1401_0001
        };
        let stream = make_stream(e, version, &[]);
        vec![modifier, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_15d0,
        mesh_update::set_mesh_at(Ptr<_>, u32, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (old_m, _) = make_vtable_object(e, 0x20, 0);
        let (new_m, _) = make_vtable_object(e, 0x20, 0);
        let (cur_res, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_m + 4, 2);
        e.mem.set_u32(new_m + 4, 2);
        e.mem.set_u32(cur_res + 4, 2);
        let result = e.mem.alloc(4);
        let (modifier, index, mesh_arg) = match case.word(0) {
            0 => {
                // index < size, old != 0, new != 0, current != old
                e.mem.set_u32(result, cur_res);
                (make_mesh_update_modifier(e, &[old_m], 2), 0, new_m)
            }
            1 => {
                // index < size, old == 0, new == 0, current != 0 -> returns early when old == 0
                e.mem.set_u32(result, cur_res);
                (make_mesh_update_modifier(e, &[0], 2), 0, 0)
            }
            2 => {
                // index < size, current == old -> skips assignment branch, releases old
                e.mem.set_u32(result, old_m);
                (make_mesh_update_modifier(e, &[old_m], 2), 0, new_m)
            }
            3 => {
                // index >= size, index < max_size, new != 0, current != 0
                e.mem.set_u32(result, cur_res);
                (make_mesh_update_modifier(e, &[old_m], 3), 1, new_m)
            }
            4 => {
                // index >= size, index >= max_size (grows array), new != 0
                e.mem.set_u32(result, cur_res);
                (make_mesh_update_modifier(e, &[old_m], 1), 2, new_m)
            }
            5 => {
                // index >= size, index >= max_size, new == 0, current == 0
                (make_mesh_update_modifier(e, &[], 0), 0, 0)
            }
            _ => {
                // index < size, old != 0, current == 0
                (make_mesh_update_modifier(e, &[old_m], 2), 0, 0)
            }
        };
        vec![modifier, index, mesh_arg, result]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1730,
        mesh_update::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_mesh_update_modifier(e, &[], 2), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_1770,
        mesh_update::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (m1, m1_vt) = make_vtable_object(e, 0x20, 0);
        let (m1_clone, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(m1_clone + 4, 2);
        set_slot_answer(e, m1_vt, 0x48, m1_clone);
        let src = if case.word(0) != 0 {
            make_mesh_update_modifier(e, &[0, m1], 2)
        } else {
            make_mesh_update_modifier(e, &[], 0)
        };
        let (old_dst, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_dst + 4, 2);
        let dst = make_mesh_update_modifier(e, &[0, old_dst], 2);
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_17f0, mesh_update::factory() -> Ptr<_>))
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
        0x00c2_1890,
        mesh_update::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let (m1, m1_vt) = make_vtable_object(e, 0x20, 0);
        let (m1_clone, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(m1_clone + 4, 2);
        set_slot_answer(e, m1_vt, 0x48, m1_clone);
        let src = make_mesh_update_modifier(e, &[m1], 1);
        vec![src, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();
}
