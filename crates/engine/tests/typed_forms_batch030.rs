use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf,
};
use engine_typed::forms::{shared_queries, FORMS};
#[path = "typed_forms/entry_point.rs"]
mod entry_point;

#[test]
fn source_multiplier_and_target_dispatch() {
    Diff::new(entry!(0x0058_05c0,shared_queries::apply_source(Ptr,u32,u32,u32,u32,u32)->bool))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::scripts::SCRIPTS)
        .local_at(0x005e_58f0, 2, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let case = c.word(0);
            e.map(0x011d_e000, 0x1000);
            let source = e.mem.alloc(0x180);
            if case != 0 {
                e.mem.set_u32(source + 0x178, source);
            }
            let actor = entry_point::actor(e, 0x1a, None, true, |e, a| {
                let out = e.mem.u32(a[3]);
                e.mem.set_u32(out, e.mem.u32(0x011d_ea40));
                Ret::default()
            });
            e.mem.set_u32(0x011d_ea3c, actor);
            e.mem.set_u32(
                0x011d_ea40,
                if case == 5 {
                    0x7f80_1234
                } else {
                    2.5f32.to_bits()
                },
            );
            let vt = e.mem.u32(actor);
            let target = e.mem.alloc(4);
            let methods = e.mem.alloc(16);
            e.mem.set_u32(target, methods);
            e.mem.set_u32(methods + 12, 0x0650_0300);
            e.mem.set_u32(vt + 0x198, 0x0650_0304);
            e.mem.set_u32(vt + 0x100, 0x0650_0308);
            e.register(0x0650_0300, |_, _| Ret::default());
            e.register_double(0x0650_0304, move |_, _| {
                if case == 2 { 0u32 } else { target }.into_ret()
            });
            e.register_double(0x0650_0308, move |e, _| {
                if case == 6 {
                    e.mem.set_u32(source + 0x178, 0);
                }
                (case != 3).into_ret()
            });
            vec![source, 11, if case == 1 { 0 } else { actor }, 33, 44, 55]
        })
        .run()
        .assert_same();
}

#[test]
fn form_argument_modes_and_index() {
    Diff::new(entry!(0x0059_4d60,shared_queries::accepts_form(Ptr,u32)->bool))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, u32::MAX]),
            Input::Of(&[0, 1, 2, u32::MAX]),
        ])
        .max_cases(52)
        .setup(|e, c| {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data + 4, c.word(0));
            vec![data, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_path_prefers_first_eligible_descendant() {
    Diff::new(entry!(0x0058_b510,shared_queries::camera_path(Ptr,u32,u32)->u32))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x0050_0940, 0x0068_0c30, 0x00ec_43fb])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let case = c.word(0);
            let root = e.mem.alloc(0x30);
            let child = e.mem.alloc(0x30);
            let last = e.mem.alloc(0x30);
            let array = e.mem.alloc(16);
            let data = e.mem.alloc(12);
            e.mem.set_u32(root + 8, if case == 0 { 32 } else { 0 });
            e.mem.set_u32(root + 0x18, u32::from(case != 1));
            e.mem.set_u8(root + 0x28, if case == 2 { 0 } else { 128 });
            e.mem.set_u32(child + 0x18, u32::from(case > 3));
            e.mem.set_u32(child + 0x24, u32::from(case == 4));
            e.mem.set_u8(child + 0x28, if case == 5 { 128 } else { 0 });
            e.mem.set_u32(last + 0x18, u32::from(case >= 5));
            e.mem.set_u32(last + 0x20, 1);
            if case != 7 {
                e.mem.set_u32(root + 0x2c, array);
            }
            e.mem.set_u32(array + 4, data);
            e.mem.set_u32(array + 12, 3);
            e.mem.set_u32(data + 4, child);
            e.mem.set_u32(data + 8, last);
            e.register(0x0068_0c30, |e, a| {
                assert_eq!(&a[1..], &[31, 47]);
                e.mem.u32(a[0]).into_ret()
            });
            e.register(0x00ec_43fb, |_, a| a[0].into_ret());
            vec![root, 31, 47]
        })
        .run()
        .assert_same();
}

#[test]
fn changed_forms_clear_reload_and_skip_unresolved_ids() {
    Diff::new(entry!(
        0x0059_0120,
        shared_queries::load_changed_forms(Ptr, u32)
    ))
    // Run the same base loader on both sides so its internal save-kind checks
    // stay distinct from this list's own changed-bit test.
    .goes_by_address(&[0x0048_4da0, 0x0058_ffd0, 0x0048_39c0, 0x0059_0010])
    .family(&leaf::LEAVES)
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .family(&engine_typed::scripts::SCRIPTS)
    .family(&engine_typed::sky::SKY)
    .goes_by_address(&[0x0086_4980, 0x0086_48a0, 0x0085_3130])
    .local_at(0x0042_8110, 1, 4)
    .local_at(0x0086_4980, 1, 4)
    .local_at(0x0085_3130, 2, 4)
    .local_at(0x005a_e3d0, 1, 4)
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 3])])
    .max_cases(12)
    .setup(|e, c| {
        let list = e.mem.alloc(0x24);
        let vt = e.mem.alloc(0x4c);
        e.mem.set_u32(list, vt);
        e.mem.set_u32(vt + 0x48, 0x0650_0400);
        e.register(0x0650_0400, |_, _| Ret::default());
        if c.word(0) != 0 {
            e.mem.set_u32(list + 0x18, 99);
            e.mem.set_u32(list + 0x20, 1);
        }
        let buffer = e.mem.alloc(0x20);
        e.mem.set_u32(buffer, c.word(2));
        if c.word(1) != 0 {
            e.mem.set_u32(buffer + 0x17, 0x8000_0000);
        }
        e.map(0x011c_5000, 0x1000);
        e.mem.set_u32(0x011c_54c0, list);
        e.register(0x0086_4980, |e, a| {
            assert_eq!(a[2], 4);
            e.mem.set_u32(a[1], e.mem.u32(a[0]));
            Ret::default()
        });
        e.register(0x0086_48a0, |e, a| {
            let id = e.mem.u32(a[0] + 4) + 1;
            e.mem.set_u32(a[0] + 4, id);
            id.into_ret()
        });
        e.register(0x0085_3130, |e, a| {
            e.mem.set_u32(a[2], a[1] + 100);
            (a[1] != 2).into_ret()
        });
        e.register(0x005a_e3d0, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            Ret::default()
        });
        vec![list, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn world_destruction_rechecks_manager_and_clears_owned_cells() {
    use engine_typed::forms::destroy;
    Diff::new(entry!(0x0058_2e30, destroy::destroy_world(Ptr)))
        .goes_by_address(&[
            0x0058_7f40,
            0x0058_7bb0,
            0x006f_ca70,
            0x0058_3040,
            0x0058_3180,
            0x0058_77e0,
            0x0058_8c80,
            0x0048_e2e0,
            0x0040_37d0,
            0x0058_9230,
            0x0045_cec0,
            0x0046_ffb0,
            0x0058_9130,
            0x0057_ce90,
            0x0059_1300,
            0x0048_3630,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
        ])
        .max_cases(32)
        .setup(|e, c| {
            let world = e.mem.alloc(0x100);
            e.map(0x011c_3000, 0x1000);
            e.mem
                .set_u32(0x011c_3f44, if c.word(2) == 0 { world } else { 0x1234 });
            for address in [
                0x0058_7f40,
                0x0058_7bb0,
                0x0058_3040,
                0x0058_3180,
                0x0058_77e0,
                0x0058_8c80,
                0x0048_e2e0,
                0x0040_37d0,
                0x0058_9230,
                0x0045_cec0,
                0x0046_ffb0,
                0x0058_9130,
                0x0057_ce90,
                0x0059_1300,
                0x0048_3630,
                0x0650_0220,
                0x0650_0224,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let mode = c.word(0);
            if mode != 0 {
                e.mem.set_u32(world + 0x3c, 0x1111);
            }
            e.register_double(0x006f_ca70, move |e, _| {
                if mode == 2 {
                    e.mem.set_u32(world + 0x3c, 0);
                }
                if mode == 3 {
                    e.mem.set_u32(world + 0x3c, 0x2222);
                }
                Ret::default()
            });
            for (bit, offset, slot, address) in
                [(1, 0x30, 0, 0x0650_0220), (2, 0x34, 0x10, 0x0650_0224)]
            {
                if c.word(1) & bit != 0 {
                    let cell = e.mem.alloc(4);
                    let vt = e.mem.alloc(0x14);
                    e.mem.set_u32(vt + slot, address);
                    e.mem.set_u32(cell, vt);
                    e.mem.set_u32(world + offset, cell);
                }
            }
            vec![world]
        })
        .run()
        .assert_same();
}

#[test]
fn impact_comparison_honors_no_decal_and_checks_each_reference() {
    use engine_typed::forms::actor_forms;
    Diff::new(entry!(0x0058_dda0,actor_forms::impact_differs(Ptr,u32)->bool))
        .goes_by_address(&[
            0x00ec_43fb,
            0x0048_5270,
            0x00ec_4835,
            0x0058_de80,
            0x0059_32e0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 0x30, 0x47, 0x48, 0x4c, 0x50, 0x54]),
            Input::Flag,
        ])
        .max_cases(18)
        .setup(|e, c| {
            let case = c.word(0);
            let a = e.mem.alloc(0x80);
            let b = e.mem.alloc(0x80);
            for object in [a, b] {
                e.mem.set_u32(object + 0x44, c.word(1));
            }
            if case >= 0x30 {
                e.mem.set_u8(b + case, 0x80);
            }
            e.register(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0048_5270, move |_, _| (case == 1).into_ret());
            e.register(0x0059_32e0, |e, a| {
                (e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
            });
            vec![a, if case == 0 { 0 } else { b }]
        })
        .run()
        .assert_same();
}

#[test]
fn impact_load_legacy_and_current_records() {
    use engine_typed::forms::actor_forms;
    const TAGS: [&[u8; 4]; 10] = [
        b"EDID", b"OBND", b"MODL", b"MODT", b"DATA", b"DODT", b"DNAM", b"SNAM", b"NAM1", b"XXXX",
    ];
    Diff::new(entry!(0x0058_dea0,actor_forms::load_impact(Ptr,Ptr)->bool))
        .family(&leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[
            0x0047_2660,
            0x0048_5110,
            0x0040_1680,
            0x0058_e3a0,
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0040_3570,
            0x0040_3d30,
            0x0048_61f0,
            0x0058_e250,
            0x0059_3450,
            0x0047_27f0,
            0x0058_9f50,
            0x0058_e430,
            0x0047_26f0,
        ])
        .inputs(&[Input::Of(&[0, 9, 10, 0xffff]), Input::Flag])
        .max_cases(8)
        .goes_by_address(&[0x0048_92d0])
        .setup(|e, c| {
            let impact = e.mem.alloc(0x80);
            let vt = e.mem.alloc(0x138);
            e.mem.set_u32(impact, vt);
            e.mem.set_u32(vt + 0x134, 0x0650_0500);
            e.mem.set_u32(vt + 0xe0, 0x0650_0504);
            let file = e.mem.alloc(16);
            e.mem.set_u32(file + 4, c.word(0));
            e.mem.set_u32(file + 8, c.word(1));
            for address in [
                0x0048_5110,
                0x0048_92d0,
                0x0059_3450,
                0x0650_0500,
                0x0650_0504,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            e.register(0x0047_2660, |e, a| {
                if e.mem.u32(a[0] + 4) == 0 {
                    0u32
                } else {
                    0x5eu32
                }
                .into_ret()
            });
            e.register(0x0040_1680, |e, a| e.mem.u32(a[0] + 8).into_ret());
            e.register(0x0040_3570, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0047_26b0, |e, a| {
                u32::from_le_bytes(*TAGS[e.mem.u32(a[0]) as usize]).into_ret()
            });
            e.register(0x0047_26f0, |e, a| {
                let i = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], i);
                (i < TAGS.len() as u32).into_ret()
            });
            e.register(0x0040_1660, |_, _| 17u32.into_ret());
            e.register(0x0047_2890, |e, a| {
                e.mem.set_u32(a[1], 0x0063_6261);
                true.into_ret()
            });
            e.register(0x0047_27f0, |e, a| {
                e.mem.set_u32(a[1], e.mem.u32(a[0]) + 101);
                true.into_ret()
            });
            e.register(0x0048_61f0, |e, a| {
                for i in (0..a[3]).step_by(4) {
                    e.mem.set_u32(a[2] + i, 0x7f80_1234 + i);
                }
                Ret::default()
            });
            for address in [0x0058_e3a0, 0x0058_e250] {
                e.register(address, |e, a| {
                    e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                    Ret::default()
                });
            }
            vec![impact, file]
        })
        .run()
        .assert_same();
}
