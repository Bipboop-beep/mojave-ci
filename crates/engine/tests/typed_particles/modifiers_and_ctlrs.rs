//! Differential tests for `NiPSysModifier`, `NiPSysModifierCtlr`, `NiPSysModifierActiveCtlr`,
//! `NiPSysModifierBoolCtlr`, `NiPSysModifierFloatCtlr` and `NiPSysPositionModifier`
//! (`gamebryo-046`: 57 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{
    modifier_active_ctlr, modifier_base, modifier_bool_ctlr, modifier_ctlr, modifier_float_ctlr,
    position_modifier,
};

/// Allocates a pooled `NiFixedString` handle with a refcount word at `handle - 8`.
fn make_pooled_name(e: &mut Engine, ref_count: u32) -> u32 {
    let block = e.mem.alloc(0x18);
    e.mem.set_u32(block, ref_count);
    block + 8
}

/// Allocates a minimal `NiParticleSystem` with a modifier list of `(name_handle, order)` entries.
fn make_target_system(e: &mut Engine, mods: &[(u32, u32)], particle_rtti: bool) -> u32 {
    let (sys, vt) = make_vtable_object(e, 0x110, 0);
    if particle_rtti {
        let rtti = e.mem.alloc(8);
        e.mem.set_u32(rtti + 4, 0x0120_24e0);
        set_slot_answer(e, vt, 8, rtti);
    }
    let mut prev = 0u32;
    let mut head = 0u32;
    for &(name, order) in mods {
        let (modifier, _) = make_vtable_object(e, 0x20, 1);
        e.mem.set_u32(modifier + 8, name);
        e.mem.set_u32(modifier + 0x0c, order);
        let node = e.mem.alloc(0x0c);
        e.mem.set_u32(node + 4, prev);
        e.mem
            .set_u32(node + 8, if order == u32::MAX { 0 } else { modifier });
        if prev != 0 {
            e.mem.set_u32(prev, node);
        } else {
            head = node;
        }
        prev = node;
    }
    e.mem.set_u32(sys + 0xc8, head);
    e.mem.set_u32(sys + 0xcc, prev);
    e.mem.set_u32(sys + 0xd0, mods.len() as u32);
    sys
}

// ---- modifier_base (13 functions) ----

#[test]
fn modifier_base_methods_match_translation() {
    Diff::new(entry!(0x00c3_1710, modifier_base::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_1650,
        modifier_base::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x20), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1670,
        modifier_base::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let (stream, _) = make_vtable_object(e, 0x40, 0);
        vec![e.mem.alloc(0x20), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_16a0,
        modifier_base::construct_named(Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 0x1000])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        let name_slot = e.mem.alloc(4);
        let handle = if case.word(0) != 0 {
            make_pooled_name(e, 2)
        } else {
            0
        };
        e.mem.set_u32(name_slot, handle);
        vec![obj, name_slot, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1720,
        modifier_base::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_1750, modifier_base::destruct(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let obj = e.mem.alloc(0x20);
            if case.word(0) != 0 {
                let handle = make_pooled_name(e, 3);
                e.mem.set_u32(obj + 8, handle);
            }
            vec![obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_1780,
        modifier_base::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x20);
        let dst = e.mem.alloc(0x20);
        let h1 = make_pooled_name(e, 2);
        let h2 = make_pooled_name(e, 2);
        match case.word(0) {
            1 => {
                e.mem.set_u32(src + 8, h1);
                e.mem.set_u32(dst + 8, h1);
            }
            2 => {
                e.mem.set_u32(src + 8, h1);
                e.mem.set_u32(dst + 8, h2);
            }
            _ => {}
        }
        e.mem.set_u32(src + 0x0c, 0x0fa0);
        e.mem.set_u8(src + 0x14, 1);
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_17e0,
        modifier_base::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        let clone = e.mem.alloc(0x20);
        let target = e.mem.alloc(0x20);
        let target_clone = e.mem.alloc(0x20);
        e.mem.set_u32(obj + 0x10, target);
        let proc_obj = e.mem.alloc(0x10);
        e.mem.set_u32(proc_obj, 0x3333);
        e.mem.set_u32(CP9_SCRATCH + 0x60, obj);
        e.mem.set_u32(CP9_SCRATCH + 0x64, clone);
        e.mem.set_u32(CP9_SCRATCH + 0x68, target);
        e.mem.set_u32(
            CP9_SCRATCH + 0x6c,
            if case.word(0) != 0 { target_clone } else { 0 },
        );
        e.register(0x00a5_3c30, |e, a| {
            let key = a[1];
            if key == e.mem.u32(CP9_SCRATCH + 0x60) {
                e.mem.set_u32(a[2], e.mem.u32(CP9_SCRATCH + 0x64));
                ret_u32(1)
            } else if key == e.mem.u32(CP9_SCRATCH + 0x68) {
                let out = e.mem.u32(CP9_SCRATCH + 0x6c);
                e.mem.set_u32(a[2], out);
                ret_u32(u32::from(out != 0))
            } else {
                e.mem.set_u32(a[2], 0);
                ret_u32(0)
            }
        });
        vec![obj, proc_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1830,
        modifier_base::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.mem.set_u32(a + 8, 0x1111);
        e.mem.set_u32(b + 8, 0x1111);
        e.mem.set_u32(a + 0x0c, 0x2000);
        e.mem.set_u32(b + 0x0c, 0x2000);
        e.mem.set_u8(a + 0x14, 1);
        e.mem.set_u8(b + 0x14, 1);
        match case.word(1) {
            1 => e.mem.set_u32(b + 8, 0x2222),
            2 => e.mem.set_u32(b + 0x0c, 0x3000),
            3 => e.mem.set_u8(b + 0x14, 0),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1870,
        modifier_base::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        if case.word(0) != 0 {
            let handle = make_pooled_name(e, 2);
            e.mem.set_u32(obj + 8, handle);
        }
        vec![obj, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_18b0,
        modifier_base::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[
        Input::Of(&[0x1401_0000, 0x1401_0001]),
        Input::Of(&[0, 1, 7]),
    ])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        let stream = make_stream(e, case.word(0), &[0x1964, case.word(1)]);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1950,
        modifier_base::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        e.mem.set_u32(obj + 0x0c, 0x1964);
        e.mem.set_u32(obj + 0x10, 0x4444);
        e.mem.set_u8(obj + 0x14, case.word(0) as u8);
        let stream = make_stream(e, 0x1401_0001, &[]);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_19e0,
        modifier_base::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 5]), Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        e.mem.set_u32(obj + 8, 0x010c_0a70);
        e.mem.set_u32(obj + 0x0c, 0x1964);
        e.mem.set_u8(obj + 0x14, case.word(0) as u8);
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![obj, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- modifier_ctlr (15 functions) ----

#[test]
fn modifier_ctlr_methods_match_translation() {
    Diff::new(entry!(0x00c3_1290, modifier_ctlr::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_7630,
        modifier_ctlr::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_7780,
        modifier_ctlr::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a3_8ef0,
        modifier_ctlr::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x40);
        let dst = e.mem.alloc(0x40);
        let (interp, _) = make_vtable_object(e, 0x20, 0);
        let (old_dst, _) = make_vtable_object(e, 0x20, 0);
        let (cloned, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_dst + 4, 1);
        e.mem.set_u32(cloned + 4, 1);
        if case.word(0) != 0 {
            e.mem.set_u32(src + 0x34, interp);
        }
        if case.word(1) != 0 {
            e.mem.set_u32(dst + 0x34, old_dst);
        }
        e.mem.set_u32(
            CP9_SCRATCH + 0x4c,
            if case.word(2) != 0 { cloned } else { 0 },
        );
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_7130,
        modifier_ctlr::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        e.mem.set_u32(ctlr + 0x38, 0x1234);
        vec![ctlr, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_71a0,
        modifier_ctlr::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x1401_0000, 0x1401_0001])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let stream = make_stream(e, case.word(0), &[]);
        vec![ctlr, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1340,
        modifier_ctlr::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let clone = e.mem.alloc(0x40);
        let modifier = e.mem.alloc(0x20);
        let mod_clone = e.mem.alloc(0x20);
        if case.word(0) != 0 {
            e.mem.set_u32(ctlr + 0x2c, 0x5555);
        }
        if case.word(1) != 0 {
            e.mem.set_u32(clone + 0x2c, 0x6666);
        }
        e.mem.set_u32(ctlr + 0x3c, modifier);
        let proc_obj = e.mem.alloc(0x10);
        e.mem.set_u32(proc_obj, 0x3333);
        e.mem.set_u32(CP9_SCRATCH + 0x60, ctlr);
        e.mem.set_u32(CP9_SCRATCH + 0x64, clone);
        e.mem.set_u32(CP9_SCRATCH + 0x68, modifier);
        e.mem.set_u32(CP9_SCRATCH + 0x6c, mod_clone);
        e.register(0x00a5_3c30, |e, a| {
            let key = a[1];
            if key == e.mem.u32(CP9_SCRATCH + 0x60) {
                e.mem.set_u32(a[2], e.mem.u32(CP9_SCRATCH + 0x64));
                ret_u32(1)
            } else if key == e.mem.u32(CP9_SCRATCH + 0x68) {
                e.mem.set_u32(a[2], e.mem.u32(CP9_SCRATCH + 0x6c));
                ret_u32(1)
            } else {
                e.mem.set_u32(a[2], 0);
                ret_u32(0)
            }
        });
        vec![ctlr, proc_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_13a0,
        modifier_ctlr::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x40);
        let b = e.mem.alloc(0x40);
        e.mem.set_u32(a + 0x38, 0x100);
        e.mem.set_u32(b + 0x38, 0x100);
        let (m1, m1_vt) = make_vtable_object(e, 0x20, 1);
        let (m2, _) = make_vtable_object(e, 0x20, 1);
        match case.word(1) {
            1 => e.mem.set_u32(a + 0x3c, m1),
            2 => e.mem.set_u32(b + 0x3c, m2),
            3 => {
                e.mem.set_u32(a + 0x3c, m1);
                e.mem.set_u32(b + 0x3c, m2);
            }
            4 => {
                set_slot_answer(e, m1_vt, 0x5c, 0);
                e.mem.set_u32(a + 0x3c, m1);
                e.mem.set_u32(b + 0x3c, m2);
            }
            5 => e.mem.set_u32(b + 0x38, 0x200),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_1400, modifier_ctlr::find_modifier(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let sys = match case.word(0) {
                0 => make_target_system(e, &[], true),
                _ => make_target_system(e, &[(0x0, u32::MAX), (0x100, 10), (0x200, 20)], true),
            };
            let ctlr = e.mem.alloc(0x40);
            e.mem.set_u32(ctlr + 0x2c, sys);
            let wanted = match case.word(0) {
                1 => 0x100,
                2 => 0x200,
                _ => 0x999,
            };
            e.mem.set_u32(ctlr + 0x38, wanted);
            e.mem.set_u32(ctlr + 0x3c, 0xdead);
            vec![ctlr]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_1440,
        modifier_ctlr::construct_named(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let name_slot = e.mem.alloc(4);
        let handle = if case.word(0) != 0 {
            make_pooled_name(e, 2)
        } else {
            0
        };
        e.mem.set_u32(name_slot, handle);
        vec![ctlr, name_slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_14a0,
        modifier_ctlr::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        if case.word(0) != 0 {
            let handle = make_pooled_name(e, 2);
            e.mem.set_u32(ctlr + 0x38, handle);
        }
        if case.word(1) != 0 {
            let (interp, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(interp + 4, 1);
            e.mem.set_u32(ctlr + 0x34, interp);
        }
        vec![ctlr, case.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1500,
        modifier_ctlr::set_target(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = make_target_system(e, &[(0x100, 10)], true);
        let ctlr = e.mem.alloc(0x40);
        e.mem.set_u32(ctlr + 0x38, 0x100);
        e.mem.set_u32(ctlr + 0x3c, 0x7777);
        if case.word(0) != 0 {
            e.mem.set_u32(ctlr + 0x2c, sys);
        }
        vec![ctlr, sys]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1530,
        modifier_ctlr::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let sys = make_target_system(e, &[(0x100, 10)], case.word(0) != 1);
        let target = if case.word(0) == 0 { 0 } else { sys };
        match case.word(0) {
            2 => e.mem.set_u32(ctlr + 0x38, 0),
            3 => {
                e.mem.set_u32(ctlr + 0x38, 0x100);
                e.mem.set_u32(ctlr + 0x2c, 0);
            }
            4 => {
                e.mem.set_u32(ctlr + 0x38, 0x999);
                e.mem.set_u32(ctlr + 0x2c, sys);
            }
            _ => {
                e.mem.set_u32(ctlr + 0x38, 0x100);
                e.mem.set_u32(ctlr + 0x2c, sys);
            }
        }
        vec![ctlr, target]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1590,
        modifier_ctlr::post_link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let sys = make_target_system(e, &[(0x100, 10)], true);
        if case.word(0) != 0 {
            e.mem.set_u32(ctlr + 0x2c, sys);
        }
        e.mem.set_u32(ctlr + 0x38, 0x100);
        vec![ctlr, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_15b0,
        modifier_ctlr::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        e.mem.set_u32(ctlr + 0x38, 0x010c_099c);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![ctlr, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- modifier_active_ctlr (5 functions) ----

#[test]
fn modifier_active_ctlr_methods_match_translation() {
    Diff::new(entry!(
        0x00c2_9d30,
        modifier_active_ctlr::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let stream = make_stream(e, case.word(0), &[]);
        vec![ctlr, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9d50,
        modifier_active_ctlr::get_target_bool_value(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let modifier = e.mem.alloc(0x20);
        e.mem.set_u8(modifier + 0x14, case.word(0) as u8);
        e.mem.set_u32(ctlr + 0x3c, modifier);
        let out = e.mem.alloc(4);
        vec![ctlr, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9d80,
        modifier_active_ctlr::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(0));

        vec![e.mem.alloc(0x40), e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9dd0,
        modifier_active_ctlr::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let sys = make_target_system(e, &[(0x100, 10)], case.word(0) != 0);
        e.mem.set_u32(ctlr + 0x2c, sys);
        e.mem
            .set_u32(ctlr + 0x38, if case.word(0) == 2 { 0x100 } else { 0x999 });
        vec![ctlr, sys]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9e00,
        modifier_active_ctlr::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![ctlr, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- modifier_bool_ctlr (10 functions) ----

#[test]
fn modifier_bool_ctlr_methods_match_translation() {
    Diff::new(entry!(0x00c3_2be0, modifier_bool_ctlr::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_1220,
        modifier_bool_ctlr::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_4cd0,
        modifier_bool_ctlr::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2df0,
        modifier_bool_ctlr::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_fbd0,
        modifier_bool_ctlr::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let stream = make_stream(e, case.word(0), &[]);
        vec![e.mem.alloc(0x40), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2bf0,
        modifier_bool_ctlr::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(1));
        let ctlr = e.mem.alloc(0x40);
        let (old_interp, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_interp + 4, 1);
        e.mem.set_u32(ctlr + 0x34, old_interp);
        let stream = make_stream(e, case.word(0), &[]);
        vec![ctlr, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2b80,
        modifier_bool_ctlr::create_pose_interpolator(Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(0));
        let (ctlr, _) = make_vtable_object(e, 0x40, 0);
        vec![ctlr, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2bc0,
        modifier_bool_ctlr::interpolator_is_correct_type(Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (interp, vt) = make_vtable_object(e, 0x20, 0);
        set_slot_answer(e, vt, 0xa4, case.word(0));
        vec![e.mem.alloc(0x40), interp, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2c70,
        modifier_bool_ctlr::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x48, case.word(1));
        let (ctlr, _) = make_vtable_object(e, 0x40, 0);
        let interp = if case.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        vec![ctlr, interp, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2d30,
        modifier_bool_ctlr::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![e.mem.alloc(0x40), strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- modifier_float_ctlr (7 functions) ----

#[test]
fn modifier_float_ctlr_methods_match_translation() {
    Diff::new(entry!(0x00c3_2e00, modifier_float_ctlr::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a3_a710,
        modifier_float_ctlr::interpolator_is_correct_type(Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (interp, vt) = make_vtable_object(e, 0x20, 0);
        set_slot_answer(e, vt, 0xa8, case.word(0));
        vec![e.mem.alloc(0x40), interp, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2da0,
        modifier_float_ctlr::create_pose_interpolator(Ptr<_>, u32) -> u32
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(0));
        let (ctlr, _) = make_vtable_object(e, 0x40, 0);
        vec![ctlr, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2e10,
        modifier_float_ctlr::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(1));
        let ctlr = e.mem.alloc(0x40);
        let (old_interp, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_interp + 4, 1);
        e.mem.set_u32(ctlr + 0x34, old_interp);
        let stream = make_stream(e, case.word(0), &[]);
        vec![ctlr, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2e90,
        modifier_float_ctlr::synchronize_pose_interpolator(Ptr<_>, Ptr<_>, u32)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x48, case.word(1));
        let (ctlr, _) = make_vtable_object(e, 0x40, 0);
        let interp = if case.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        vec![ctlr, interp, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2ee0,
        modifier_float_ctlr::update(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (ctlr, _) = make_vtable_object(e, 0x40, 0);
        let (interp, interp_vt) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(ctlr + 0x28, 2.25f32.to_bits());
        e.mem.set_u32(ctlr + 0x2c, 0x7777);
        let time_slot = e.mem.alloc(4);
        e.mem.set_u32(time_slot, 3.5f32.to_bits());
        match case.word(0) {
            0 => {
                // Bit 5 set, null interpolator -> sets scaled_time to UNSET_TIME and returns.
                e.mem.set_u16(ctlr + 8, 1 << 5);
            }
            1 => {
                // Bit 5 set, non-null interpolator, Update returns 1 -> calls SetTargetFloatValue.
                e.mem.set_u16(ctlr + 8, 1 << 5);
                e.mem.set_u32(ctlr + 0x34, interp);
                set_slot_answer(e, interp_vt, 0x9c, 1);
            }
            2 => {
                // Bit 5 clear, dont_do_update true, null interpolator -> returns early.
                e.mem.set_u32(CP9_SCRATCH + 0x3c, 1);
            }
            3 => {
                // Bit 5 clear, dont_do_update true, interpolator inactive -> returns early.
                e.mem.set_u32(CP9_SCRATCH + 0x3c, 1);
                e.mem.set_u32(ctlr + 0x34, interp);
                set_slot_answer(e, interp_vt, 0xd4, 0);
            }
            4 => {
                // Bit 5 clear, dont_do_update true, interpolator active, Update returns 1.
                e.mem.set_u32(CP9_SCRATCH + 0x3c, 1);
                e.mem.set_u32(ctlr + 0x34, interp);
                set_slot_answer(e, interp_vt, 0xd4, 1);
                set_slot_answer(e, interp_vt, 0x9c, 1);
            }
            5 => {
                // Bit 5 clear, dont_do_update false, interpolator Update returns 0.
                e.mem.set_u32(CP9_SCRATCH + 0x3c, 0);
                e.mem.set_u32(ctlr + 0x34, interp);
                set_slot_answer(e, interp_vt, 0x9c, 0);
            }
            _ => {
                // Bit 5 clear, dont_do_update false, interpolator Update returns 1.
                e.mem.set_u32(CP9_SCRATCH + 0x3c, 0);
                e.mem.set_u32(ctlr + 0x34, interp);
                set_slot_answer(e, interp_vt, 0x9c, 1);
            }
        }
        vec![ctlr, time_slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_2f60,
        modifier_float_ctlr::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![e.mem.alloc(0x40), strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- position_modifier (7 functions) ----

#[test]
fn position_modifier_methods_match_translation() {
    Diff::new(entry!(0x00c2_8b90, position_modifier::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_8b50,
        position_modifier::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x1401_0000, 0x1401_0001])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let stream = make_stream(e, case.word(0), &[0x0fa0, 1]);
        vec![e.mem.alloc(0x20), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8b70,
        position_modifier::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        e.mem.set_u32(obj + 0x0c, 0x0fa0);
        e.mem.set_u8(obj + 0x14, 1);
        let stream = make_stream(e, 0x1401_0001, &[]);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8b80,
        position_modifier::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x20), e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8ba0,
        position_modifier::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x20), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8c60,
        position_modifier::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        e.mem.set_u32(obj + 0x0c, 0x0fa0);
        e.mem.set_u8(obj + 0x14, 1);
        vec![obj, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_8cb0,
        position_modifier::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![e.mem.alloc(0x20), strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
