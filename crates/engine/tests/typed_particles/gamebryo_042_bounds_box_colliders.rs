//! Differential tests for `gamebryo-042` part 2 (48 functions): `NiPSysBoundUpdateModifier` (11),
//! `NiPSysBoxEmitter` (11), `NiPSysCollider` (13), and `NiPSysColliderManager` (13).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{
    bound_update, box_emitter, collider_base, collider_manager, NiPSysBoundUpdateModifier,
    NiPSysData,
};

fn f(v: f32) -> u32 {
    v.to_bits()
}

#[test]
fn bound_update_modifier_all_11_functions_match_translation() {
    Diff::new(entry!(0x00c2_d710, bound_update::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_d6d0,
        bound_update::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x20), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d6e0,
        bound_update::is_equal(
            Ptr<NiPSysBoundUpdateModifier>,
            Ptr<NiPSysBoundUpdateModifier>,
        ) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[2, 5])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.mem.set_u16(a + 0x18, 2);
        e.mem.set_u16(b + 0x18, c.word(1) as u16);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_dc70,
        bound_update::set_system_pointer(Ptr<NiPSysBoundUpdateModifier>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x20);
        if c.word(0) != 0 {
            let old_sys = e.mem.alloc(0xe0);
            e.mem.set_u8(old_sys + 0xd9, 1);
            e.mem.set_u32(this + 0x10, old_sys);
        }
        let new_sys = if c.word(1) != 0 { e.mem.alloc(0xe0) } else { 0 };
        vec![this, new_sys]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_dca0,
        bound_update::scalar_deleting_destructor(
            Ptr<NiPSysBoundUpdateModifier>,
            u32,
        ) -> Ptr<NiPSysBoundUpdateModifier>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x1c, 0x9999);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_dec0,
        bound_update::create_clone(
            Ptr<NiPSysBoundUpdateModifier>,
            Ptr<_>,
        ) -> Ptr<NiPSysBoundUpdateModifier>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, 3);
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    // 00c2d880 strip_bound_update (ROUNDING_BY_THREAD)
    Diff::new(entry!(
        0x00c2_d880,
        bound_update::strip_bound_update(Ptr<NiPSysBoundUpdateModifier>, f32, Ptr<NiPSysData>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0xffff, 1, 3]), Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        let bounds = e.mem.alloc(0x10 * 4);
        for i in 0..4u32 {
            words(
                e,
                bounds + 0x10 * i,
                &[f(0.1), f(0.2), f(0.3), f(if i == 1 { 0.0 } else { 1.0 })],
            );
        }
        e.mem.set_u32(this + 0x1c, bounds);

        let data = e.mem.alloc(0x90);
        let active = 15u16;
        e.mem.set_u16(data + 8, 20);
        e.mem.set_u16(data + 0x50, active);
        let vertices = e.mem.alloc(12 * 20);
        let sizes = e.mem.alloc(4 * 20);
        let radii = e.mem.alloc(4 * 20);
        words(e, vertices, &[f(0.3), f(-0.7), f(1.1)]);
        e.mem.set_u32(sizes, f(1.3));
        e.mem.set_u32(radii, f(0.7));
        let strips = e.mem.alloc(0x20 * 20);
        for i in 0..20u32 {
            let strip = strips + 0x20 * i;
            let pts = e.mem.alloc(0x84 * 2);
            if c.word(1) != 0 {
                words(e, pts + 0x0c, &[f(0.3 + i as f32 * 0.17), f(-0.7), f(1.1)]);
                e.mem.set_u32(pts + 0x7c, f(0.333_333_34));
                e.mem.set_u32(pts + 0x80, f(1.7));
                e.mem.set_u16(strip + 4, 1);
            } else {
                e.mem.set_u16(strip + 4, 0);
            }
            e.mem.set_u32(strip, pts);
            e.mem.set_u32(strip + 0x10, 2);
        }
        e.mem.set_u32(data + 0x20, vertices);
        e.mem.set_u32(data + 0x4c, radii);
        e.mem.set_u32(data + 0x54, sizes);
        e.mem.set_u32(data + 0x7c, strips);
        vec![this, f(1.0), data]
    })
    .run()
    .assert_same();

    // 00c2dce0 mesh_bound_update (ROUNDING_BY_THREAD)
    Diff::new(entry!(
        0x00c2_dce0,
        bound_update::mesh_bound_update(Ptr<NiPSysBoundUpdateModifier>, f32, Ptr<NiPSysData>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0xffff, 2, 4]), Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        let bounds = e.mem.alloc(0x10 * 5);
        for i in 0..5u32 {
            words(
                e,
                bounds + 0x10 * i,
                &[f(0.0), f(0.0), f(0.0), f(if i == 1 { 1.5 } else { 0.0 })],
            );
        }
        e.mem.set_u32(this + 0x1c, bounds);

        let data = e.mem.alloc(0x90);
        e.mem.set_u16(data + 8, 25);
        e.mem.set_u16(data + 0x50, 22);
        let sizes = e.mem.alloc(4);
        let radii = e.mem.alloc(4);
        e.mem.set_u32(sizes, f(1.3));
        e.mem.set_u32(radii, f(0.7));
        let root = e.mem.alloc(0xa8);
        let target_bound = e.mem.alloc(0x10);
        let children = e.mem.alloc(4 * 25);
        for i in 0..25u32 {
            let child = e.mem.alloc(0x28);
            if c.word(1) != 0 && i % 3 != 0 {
                let cb = e.mem.alloc(0x10);
                words(e, cb, &[f(i as f32), f(0.5), f(-0.5), f(1.0)]);
                e.mem.set_u32(child + 0x20, cb);
            }
            e.mem.set_u32(children + 4 * i, child);
        }
        e.mem.set_u32(root + 0x20, target_bound);
        e.mem.set_u32(root + 0xa0, children);
        e.mem.set_u32(data + 0x4c, radii);
        e.mem.set_u32(data + 0x54, sizes);
        e.mem.set_u32(data + 0x7c, root);
        vec![this, f(1.0), data]
    })
    .run()
    .assert_same();

    // 00c2e370 LoadBinary, 00c2e3f0 SaveBinary, 00c2e430 GetViewerStrings
    Diff::new(entry!(
        0x00c2_e370,
        bound_update::load_binary(Ptr<NiPSysBoundUpdateModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0064, 0x0a01_0065])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let stream = make_stream(e, c.word(0), &[0x0003_0002]);
        vec![e.mem.alloc(0x20), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_e3f0,
        bound_update::save_binary(Ptr<NiPSysBoundUpdateModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, 4);
        vec![this, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_e430,
        bound_update::get_viewer_strings(Ptr<NiPSysBoundUpdateModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0xffff, 4])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        vec![this, make_viewer_strings(e, 16, 0, 1)]
    })
    .run()
    .assert_same();
}

#[test]
fn box_emitter_all_11_functions_match_translation() {
    Diff::new(entry!(0x00c2_01c0, box_emitter::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_fdd0,
        box_emitter::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        vec![e.mem.alloc(0x64), make_vtable_object(e, 0x20, 0).0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0150,
        box_emitter::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x64);
        let clone = e.mem.alloc(0x64);
        e.mem
            .set_u32(this + 0x54, if c.word(0) != 0 { 0x8888 } else { 0 });
        let process = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(process, block);
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        vec![this, process]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0160,
        box_emitter::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x6666])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x18, c.word(0));
        vec![e.mem.alloc(0x64), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0170,
        box_emitter::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(c.word(0) != 0));
        let a = e.mem.alloc(0x64);
        let b = e.mem.alloc(0x64);
        words(e, a + 0x58, &[f(2.0), f(3.0), f(4.0)]);
        words(e, b + 0x58, &[f(2.0), f(3.0), f(4.0)]);
        match c.word(0) {
            2 => e.mem.set_u32(b + 0x58, f(9.0)),
            3 => e.mem.set_u32(b + 0x5c, 0x7fc0_0000),
            4 => e.mem.set_u32(b + 0x60, f(5.0)),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_02f0,
        box_emitter::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let this = e.mem.alloc(0x64);
        words(e, this + 0x58, &[0x7f80_0001, f(2.5), f(3.5)]);
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_0350, box_emitter::factory() -> Ptr<_>))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, c.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_0390,
        box_emitter::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x64), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_03b0,
        box_emitter::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(
            e,
            0x1401_0001,
            &[
                f(1.0),
                f(0.1),
                f(0.2),
                f(0.3),
                f(0.4),
                f(0.5),
                f(1.0),
                f(1.0),
                f(1.0),
                f(1.0),
                f(2.0),
                f(0.5),
                f(3.0),
                f(0.2),
                f(10.0),
                f(20.0),
                f(30.0),
            ],
        );
        vec![e.mem.alloc(0x64), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_0440,
        box_emitter::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x64);
        words(e, this + 0x58, &[f(10.0), f(20.0), f(30.0)]);
        vec![this, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_04d0,
        box_emitter::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 32])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x64);
        words(e, this + 0x58, &[f(10.0), f(20.0), f(30.0)]);
        vec![this, make_viewer_strings(e, c.word(0) as u16, 0, 1)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn collider_base_and_manager_all_26_functions_match_translation() {
    // ---- NiPSysCollider (13 functions) ----
    Diff::new(entry!(0x00c3_27e0, collider_base::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_2450,
        collider_base::resolve(Ptr<_>, f32, u32, u32, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            let next = make_vtable_object(e, 0x2c, 0).0;
            set_slot_answer(e, e.mem.u32(next), 0x8c, 0x4321);
            e.mem.set_u32(this + 0x28, next);
        }
        vec![this, 0x7f80_0001, e.mem.alloc(4), e.mem.alloc(0x80), 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2490,
        collider_base::update(Ptr<_>, f32, u32, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        words(e, this + 0x14, &[f(1.0), f(2.0), f(3.0)]);
        e.mem.set_u32(this + 0x20, f(0.5));
        e.mem.set_u8(this + 0x0c, c.word(0) as u8);
        e.mem.set_u8(this + 0x0d, c.word(1) as u8);
        let spawn = make_vtable_object(e, 0x20, 0).0;
        let manager = e.mem.alloc(0x1c);
        e.mem.set_u32(manager + 0x10, 0x6789);
        e.mem.set_u32(this + 0x10, spawn);
        e.mem.set_u32(this + 0x24, manager);
        let data = make_vtable_object(e, 0x80, 0).0;
        let vertices = e.mem.alloc(12 * 4);
        e.mem.set_u32(data + 0x20, vertices);
        vec![this, f(1.25), data, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2510,
        collider_base::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x2c);
        let dst = e.mem.alloc(0x2c);
        e.mem.set_u32(src + 8, 0x7f80_0001);
        e.mem.set_u8(src + 0x0c, 1);
        e.mem.set_u8(src + 0x0d, 1);
        if c.word(0) != 0 {
            let next = make_vtable_object(e, 0x2c, 0).0;
            let next_clone = make_vtable_object(e, 0x2c, 0).0;
            set_slot_answer(e, e.mem.u32(next), 0x48, next_clone);
            e.mem.set_u32(src + 0x28, next);
            let old_dst_next = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(old_dst_next + 4, 1);
            e.mem.set_u32(dst + 0x28, old_dst_next);
        }
        vec![src, dst, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2580,
        collider_base::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        let clone = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x10, 0x4111);
            e.mem.set_u32(this + 0x24, 0x4222);
            let value = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(this + 0x28, value);
        }
        let process = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(process, block);
        e.mem.set_u32(CP9_SCRATCH + 0x10, c.word(1));
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        vec![this, process]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2610,
        collider_base::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        let linked = if c.word(0) != 0 {
            make_vtable_object(e, 0x2c, 0).0
        } else {
            0
        };
        e.mem.set_u32(CP9_SCRATCH + 0x18, linked);
        vec![this, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2680,
        collider_base::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        let this = e.mem.alloc(0x2c);
        if c.word(1) != 0 {
            let value = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(this + 0x28, value);
        }
        vec![this, make_vtable_object(e, 0x20, 0).0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_26b0,
        collider_base::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(c.word(0) != 0));
        let a = e.mem.alloc(0x2c);
        let b = e.mem.alloc(0x2c);
        e.mem.set_u32(a + 8, f(0.5));
        e.mem
            .set_u32(b + 8, if c.word(0) == 2 { f(0.8) } else { f(0.5) });
        if c.word(0) == 3 {
            e.mem.set_u8(a + 0x0c, 1);
        }
        if c.word(0) == 4 {
            let sp = make_vtable_object(e, 0x20, 0).0;
            e.mem.set_u32(a + 0x10, sp);
        }
        if c.word(0) == 5 {
            e.mem.set_u32(a + 0x24, 0x1111);
        }
        if c.word(0) == 6 {
            let nx = make_vtable_object(e, 0x2c, 0).0;
            set_slot_answer(e, e.mem.u32(nx), 0x5c, 1);
            e.mem.set_u32(a + 0x28, nx);
            e.mem.set_u32(b + 0x28, nx);
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2780,
        collider_base::construct(Ptr<_>, f32, u8, u8, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x3f40_0000, 0x7f80_0001]), Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x2c), c.word(0), c.word(1), 1, 0x5555]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_27f0,
        collider_base::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            let next = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(next + 4, 1);
            e.mem.set_u32(this + 0x28, next);
        }
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2840,
        collider_base::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(e, 0x1401_0001, &[f(0.6), 0x0000_0200]);
        vec![e.mem.alloc(0x2c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2900,
        collider_base::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        e.mem.set_u32(this + 8, f(0.8));
        e.mem.set_u8(this + 0x0c, 1);
        e.mem.set_u8(this + 0x0d, 1);
        e.mem.set_u32(this + 0x10, 0x1111);
        e.mem.set_u32(this + 0x24, 0x2222);
        e.mem.set_u32(this + 0x28, 0x3333);
        vec![this, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_29c0,
        collider_base::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            let sp = e.mem.alloc(0x10);
            e.mem.set_u32(sp + 8, 0x010c_0ce4);
            e.mem.set_u32(this + 0x10, sp);
        }
        if c.word(1) != 0 {
            let value = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(this + 0x28, value);
        }
        vec![this, make_viewer_strings(e, 16, 0, 1)]
    })
    .run()
    .assert_same();

    // ---- NiPSysColliderManager (13 functions) ----
    Diff::new(entry!(0x00c2_d540, collider_manager::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_cf90,
        collider_manager::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x1c), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d300,
        collider_manager::update(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x1c);
        let system = e.mem.alloc(0xe0);
        e.mem.set_u32(system + 0xd4, f(0.5));
        e.mem.set_u32(this + 0x10, system);
        if c.word(1) != 0 {
            let col = make_vtable_object(e, 0x2c, 0).0;
            if c.word(2) != 0 {
                set_slot_answer(e, e.mem.u32(col), 0x8c, col);
            }
            e.mem.set_u32(this + 0x18, col);
        }
        let data = e.mem.alloc(0x80);
        e.mem.set_u16(data + 0x50, c.word(0) as u16);
        let block = e.mem.alloc(0x1c * 3);
        e.mem.set_u32(data + 0x70, block);
        vec![this, f(1.75), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d3b0,
        collider_manager::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x1c);
        let dst = e.mem.alloc(0x1c);
        if c.word(0) != 0 {
            let col = make_vtable_object(e, 0x2c, 0).0;
            let col_clone = make_vtable_object(e, 0x2c, 0).0;
            set_slot_answer(e, e.mem.u32(col), 0x48, col_clone);
            e.mem.set_u32(src + 0x18, col);
        }
        vec![src, dst, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d410,
        collider_manager::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let clone = e.mem.alloc(0x1c);
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        let this = e.mem.alloc(0x1c);
        if c.word(0) != 0 {
            let value = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(this + 0x18, value);
        }
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d440,
        collider_manager::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let linked = if c.word(0) != 0 {
            make_vtable_object(e, 0x2c, 0).0
        } else {
            0
        };
        e.mem.set_u32(CP9_SCRATCH + 0x18, linked);
        vec![e.mem.alloc(0x1c), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d4a0,
        collider_manager::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        let this = e.mem.alloc(0x1c);
        if c.word(1) != 0 {
            let value = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(this + 0x18, value);
        }
        vec![this, make_vtable_object(e, 0x20, 0).0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d4d0,
        collider_manager::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u32(this + 0x18, 0x4444);
        vec![this, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d4f0,
        collider_manager::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(c.word(0) != 0));
        let a = e.mem.alloc(0x1c);
        let b = e.mem.alloc(0x1c);
        if c.word(0) >= 2 {
            let col = make_vtable_object(e, 0x2c, 0).0;
            set_slot_answer(e, e.mem.u32(col), 0x5c, u32::from(c.word(0) == 3));
            e.mem.set_u32(a + 0x18, col);
            if c.word(0) == 3 {
                e.mem.set_u32(b + 0x18, col);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d550,
        collider_manager::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        vec![e.mem.alloc(0x1c), e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_d5b0, collider_manager::factory() -> Ptr<_>))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, c.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_d5e0,
        collider_manager::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x1c);
        if c.word(0) != 0 {
            let col = make_vtable_object(e, 0x2c, 0).0;
            e.mem.set_u32(col + 4, 1);
            e.mem.set_u32(this + 0x18, col);
        }
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d630,
        collider_manager::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 16])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x1c);
        let value = make_vtable_object(e, 0x2c, 0).0;
        e.mem.set_u32(this + 0x18, value);
        vec![this, make_viewer_strings(e, c.word(0) as u16, 0, 1)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
