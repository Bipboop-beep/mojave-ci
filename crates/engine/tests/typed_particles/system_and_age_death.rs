//! Differential tests for `NiParticleInfo`, `NiParticleSystem` and `NiPSysAgeDeathModifier`
//! (`gamebryo-041`: 28 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{age_death, particle_info, particle_system};

fn make_particle_system(e: &mut Engine, mod_orders: &[u32]) -> u32 {
    let sys = e.mem.alloc(0x110);
    let (data, _) = make_vtable_object(e, 0x80, 0);
    e.mem.set_u16(data + 8, 24);
    e.mem.set_u16(data + 0x50, 7);
    e.mem.set_u32(sys + 0xb8, data);
    e.mem.set_u8(sys + 0xc4, 1);
    e.mem.set_u32(sys + 0xd4, 1.5f32.to_bits());
    e.mem.set_u8(sys + 0xd9, 1);

    let mut prev = 0u32;
    let mut head = 0u32;
    for (idx, order) in mod_orders.iter().enumerate() {
        let (modifier, vt) = make_vtable_object(e, 0x20, 1);
        set_slot_answer(e, vt, 0x48, modifier);
        e.mem.set_u32(modifier + 4, 2);
        e.mem.set_u32(modifier + 8, 0x100 + idx as u32);
        e.mem.set_u32(modifier + 0x0c, *order);
        let node = e.mem.alloc(0x0c);
        e.mem.set_u32(node + 4, prev);
        e.mem.set_u32(node + 8, modifier);
        if prev != 0 {
            e.mem.set_u32(prev, node);
        } else {
            head = node;
        }
        prev = node;
    }
    e.mem.set_u32(sys + 0xc8, head);
    e.mem.set_u32(sys + 0xcc, prev);
    e.mem.set_u32(sys + 0xd0, mod_orders.len() as u32);
    sys
}

// ---- particle_info (2 functions) ----

#[test]
fn particle_info_is_equal_and_load_binary_match_translation() {
    Diff::new(entry!(
        0x00c3_1e90,
        particle_info::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let a = e.mem.alloc(0x1c);
        let b = e.mem.alloc(0x1c);
        for i in 0..6u32 {
            let bits = (i as f32 + 0.5).to_bits();
            e.mem.set_u32(a + 4 * i, bits);
            e.mem.set_u32(b + 4 * i, bits);
        }
        e.mem.set_u16(a + 0x18, 2);
        e.mem.set_u16(b + 0x18, 2);
        e.mem.set_u16(a + 0x1a, 5);
        e.mem.set_u16(b + 0x1a, 5);
        match case.word(0) {
            1 => e.mem.set_u32(b + 0x10, 9.0f32.to_bits()),
            2 => e.mem.set_u16(b + 0x18, 9),
            3 => e.mem.set_u16(b + 0x1a, 9),
            4 => {
                e.mem.set_u32(a + 0x0c, f32::NAN.to_bits());
                e.mem.set_u32(b + 0x0c, f32::NAN.to_bits());
            }
            5 => {
                e.mem.set_u32(a, 0.0f32.to_bits());
                e.mem.set_u32(b, (-0.0f32).to_bits());
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c3_1f10,
        particle_info::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a03_0004, 0x0a03_0005])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let info = e.mem.alloc(0x1c);
        let stream = make_stream(
            e,
            case.word(0),
            &[1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits(), 4, 5],
        );
        vec![info, stream]
    })
    .run()
    .assert_same();
}

// ---- particle_system (16 functions) ----

#[test]
fn particle_system_methods_match_translation() {
    Diff::new(entry!(
        0x00c1_ad80,
        particle_system::set_model_data(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x110), e.mem.alloc(0x80)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b060,
        particle_system::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = if case.word(0) == 0 {
            make_particle_system(e, &[])
        } else {
            make_particle_system(e, &[10, 20])
        };
        let cloning = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, 0x4444);
        vec![sys, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b0b0,
        particle_system::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let sys = make_particle_system(e, &[10, 20]);
        vec![sys, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b0f0,
        particle_system::find_modifier_by_name(Ptr<_>, Ptr<_>) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x100, 0x101, 0x999])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = make_particle_system(e, &[10, 20]);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, case.word(0));
        vec![sys, name_slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b120,
        particle_system::perform_system_reset(Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = make_particle_system(e, &[10, 20]);
        let (c1, c1_vt) = make_vtable_object(e, 0x38, 0);
        if case.word(0) != 0 {
            let rtti = e.mem.alloc(8);
            e.mem.set_u32(rtti + 4, 0x0120_27c8);
            set_slot_answer(e, c1_vt, 8, rtti);
        }
        let (c2, _) = make_vtable_object(e, 0x38, 0);
        e.mem.set_u32(c1 + 0x30, c2);
        e.mem.set_u32(sys + 0x0c, c1);
        vec![sys]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b1d0,
        particle_system::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = make_particle_system(e, &[10, 20]);
        let b = make_particle_system(e, &[10, 20]);
        match case.word(1) {
            1 => e.mem.set_u8(b + 0xc4, 0),
            2 => e.mem.set_u8(b + 0xd9, 0),
            3 => {
                let first_node = e.mem.u32(a + 0xc8);
                let first_mod = e.mem.u32(first_node + 8);
                let vt = e.mem.u32(first_mod);
                set_slot_answer(e, vt, 0x5c, 0);
            }
            4 => {
                let b_node = e.mem.u32(b + 0xc8);
                let b_mod = e.mem.u32(b_node + 8);
                e.mem.set_u32(b_mod + 8, 0x999);
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b3a0,
        particle_system::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = e.mem.alloc(0x110);
        let stream = make_stream(e, 0x0a03_0005, &[case.word(0)]);
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b400,
        particle_system::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = if case.word(0) == 0 {
            make_particle_system(e, &[])
        } else {
            make_particle_system(e, &[10, 20])
        };
        let stream = make_stream(e, 0x0a03_0005, &[]);
        vec![sys, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b520,
        particle_system::list_insert_before(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let list = e.mem.alloc(0x0c);
        let first = e.mem.alloc(0x0c);
        let second = e.mem.alloc(0x0c);
        e.mem.set_u32(first, second);
        e.mem.set_u32(second + 4, first);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, second);
        e.mem.set_u32(list + 8, 2);

        let (old_obj, _) = make_vtable_object(e, 0x10, 0);
        e.mem.set_u32(old_obj + 4, 1);
        e.mem.set_u32(
            CP9_SCRATCH + 0x0c,
            if case.word(1) != 0 { old_obj } else { 0 },
        );
        let (new_obj, _) = make_vtable_object(e, 0x10, 0);
        e.mem.set_u32(new_obj + 4, 1);
        let slot = e.mem.alloc(4);
        e.mem
            .set_u32(slot, if case.word(2) != 0 { new_obj } else { 0 });

        let before = if case.word(0) != 0 { second } else { first };
        vec![list, before, slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b5c0,
        particle_system::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x110)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b610,
        particle_system::add_modifier(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 5, 15, 25])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = if case.word(0) == 0 {
            make_particle_system(e, &[])
        } else {
            make_particle_system(e, &[10, 20])
        };
        let (modifier, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(modifier + 4, 2);
        e.mem.set_u32(modifier + 0x0c, case.word(0));
        vec![sys, modifier]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b6f0,
        particle_system::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let src = make_particle_system(e, &[10, 20]);
        let dst = make_particle_system(e, &[]);
        let data = e.mem.u32(src + 0xb8);
        let vt = e.mem.u32(data);
        let (cloned_data, _) = make_vtable_object(e, 0x80, 0);
        e.mem.set_u32(cloned_data + 4, 1);
        set_slot_answer(e, vt, 0x48, if case.word(0) != 0 { cloned_data } else { 0 });
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c1_b7f0, particle_system::factory() -> Ptr<_>))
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
        0x00c1_b810,
        particle_system::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x18, case.word(0));
        let (m1, _) = make_vtable_object(e, 0x20, 0);
        let (m2, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(m1 + 4, 2);
        e.mem.set_u32(m2 + 4, 2);
        e.mem.set_u32(m1 + 0x0c, 20);
        e.mem.set_u32(m2 + 0x0c, 10);
        e.mem.set_u32(CP9_SCRATCH + 0x20, m1);
        e.mem.set_u32(CP9_SCRATCH + 0x24, m2);
        let sys = make_particle_system(e, &[]);
        vec![sys, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b850,
        particle_system::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let sys = make_particle_system(e, &[10, 20]);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![sys, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_b9e0,
        particle_system::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let sys = make_particle_system(e, &[10]);
        vec![sys, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();
}

// ---- age_death (10 functions) ----

#[test]
fn age_death_methods_match_translation() {
    Diff::new(entry!(0x00c2_efe0, age_death::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_8b60,
        age_death::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x20), make_stream(e, 0x1402_0007, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_ef60, age_death::link_object(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 0x2222])])
        .setup(|e, case| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH + 0x20, case.word(0));
            vec![e.mem.alloc(0x20), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_eff0,
        age_death::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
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
        0x00c2_f150,
        age_death::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        e.mem.set_u8(obj + 0x18, case.word(0) as u8);
        vec![obj, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_f1a0,
        age_death::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        let clone = e.mem.alloc(0x20);
        let spawner = if case.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        e.mem.set_u32(obj + 0x1c, spawner);
        let proc_obj = e.mem.alloc(0x10);
        e.mem.set_u32(proc_obj, 0x3333);
        // Keyed clone lookup: `obj` maps to `clone`, `spawner` maps to `spawner_clone` if found.
        let spawner_clone = e.mem.alloc(0x20);
        e.mem.set_u32(CP9_SCRATCH + 0x60, obj);
        e.mem.set_u32(CP9_SCRATCH + 0x64, clone);
        e.mem.set_u32(CP9_SCRATCH + 0x68, spawner);
        e.mem.set_u32(CP9_SCRATCH + 0x6c, spawner_clone);
        e.mem.set_u32(CP9_SCRATCH + 0x70, case.word(1));
        e.register(0x00a5_3c30, |e, a| {
            let key = a[1];
            if key == e.mem.u32(CP9_SCRATCH + 0x60) {
                e.mem.set_u32(a[2], e.mem.u32(CP9_SCRATCH + 0x64));
                ret_u32(1)
            } else if key != 0 && key == e.mem.u32(CP9_SCRATCH + 0x68) {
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
        vec![obj, proc_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_f200, age_death::load_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let obj = e.mem.alloc(0x20);
            let stream = make_stream(e, 0x0a03_0005, &[0x1234_5678, 1, case.word(0)]);
            vec![obj, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_ef80,
        age_death::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.mem.set_u8(a + 0x18, 1);
        e.mem.set_u8(b + 0x18, 1);
        let (s1, _) = make_vtable_object(e, 0x20, 1);
        let (s2, s2_vt) = make_vtable_object(e, 0x20, 1);
        match case.word(1) {
            1 => e.mem.set_u8(b + 0x18, 0),
            2 => e.mem.set_u32(a + 0x1c, s1),
            3 => e.mem.set_u32(b + 0x1c, s2),
            4 => {
                e.mem.set_u32(a + 0x1c, s1);
                e.mem.set_u32(b + 0x1c, s2);
            }
            5 => {
                set_slot_answer(e, s2_vt, 0x5c, 0);
                e.mem.set_u32(a + 0x1c, s1);
                e.mem.set_u32(b + 0x1c, s2);
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_f260, age_death::save_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let obj = e.mem.alloc(0x20);
            e.mem.set_u8(obj + 0x18, case.word(0) as u8);
            e.mem.set_u32(obj + 0x1c, 0x4444);
            let stream = make_stream(e, 0x0a03_0005, &[]);
            vec![obj, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_f2c0,
        age_death::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 6])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let obj = e.mem.alloc(0x20);
        e.mem.set_u8(obj + 0x18, 1);
        if case.word(0) != 0 {
            let spawner = e.mem.alloc(0x20);
            e.mem.set_u32(spawner + 8, 0x010c_03a8);
            e.mem.set_u32(obj + 0x1c, spawner);
        }
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![obj, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
