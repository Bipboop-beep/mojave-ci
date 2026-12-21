//! Differential tests for `forms::unplaced_a_005::recipes_ragdoll` (16 functions:
//! `005a80a0`..`005a8910` and `005eeb70`..`005ef010`).

use super::alloc_filled;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::unplaced_a_005::recipes_ragdoll;
use engine_typed::forms::FORMS;
use engine_typed::{
    ai, crt, dispatch, extra_data, havok, interface, io_tasks, multibound, pathing, save, scene,
    scripts, sky,
};

fn build_recipe(e: &mut Engine, inputs: &[(u32, u32)], outputs: &[(u32, u32)]) -> u32 {
    let r = alloc_filled(e, 0x90);
    // Clear embedded list heads at +0x3c and +0x44.
    e.mem.set_u32(r + 0x3c, 0);
    e.mem.set_u32(r + 0x40, 0);
    e.mem.set_u32(r + 0x44, 0);
    e.mem.set_u32(r + 0x48, 0);
    for (list_off, pairs) in [(0x3cu32, inputs), (0x44u32, outputs)] {
        let mut cursor = r + list_off;
        for (idx, &(qty, form_id)) in pairs.iter().enumerate() {
            let entry = alloc_filled(e, 8);
            let form = alloc_filled(e, 0x10);
            e.mem.set_u32(form + 0xc, form_id);
            e.mem.set_u32(entry, qty);
            e.mem.set_u32(entry + 4, form);
            e.mem.set_u32(cursor, entry);
            if idx + 1 < pairs.len() {
                let next = alloc_filled(e, 8);
                e.mem.set_u32(cursor + 4, next);
                cursor = next;
            } else {
                e.mem.set_u32(cursor + 4, 0);
            }
        }
    }
    r
}

#[test]
fn recipe_clear_and_load() {
    Diff::new(entry!(0x005a_80a0, recipes_ragdoll::recipe_clear(Ptr)))
        .family_with_doubles(&FORMS)
        .family(&pathing::PATHING)
        .family(&multibound::MULTIBOUND)
        .family(&scripts::SCRIPTS)
        .family_with_doubles(&scene::SCENE)
        .family(&dispatch::DISPATCH)
        .family(&io_tasks::IO_TASKS)
        .family(&ai::AI)
        .setup(|e, _| {
            let this = alloc_filled(e, 0x80);
            e.register_double(0x0068_0fe0, |_, _| Ret::default());
            e.register_double(0x0047_0470, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x005a_8110,
        recipes_ragdoll::recipe_load(Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family(&multibound::MULTIBOUND)
    .family(&pathing::PATHING)
    .family_with_doubles(&scripts::SCRIPTS)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family(&save::SAVE)
    .family(&scene::SCENE)
    .family(&ai::AI)
    .inputs(&[
        Input::Of(&[0x69, 0x6a]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        let form_type = case.word(0);
        let swap = case.word(1);
        let mode = case.word(2);
        let this = build_recipe(e, &[], &[]);
        let file = alloc_filled(e, 0x20);
        let vt = e.mem.alloc(0x140);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 0x18, 0x0077_7018);
        e.mem.set_u32(vt + 0xe0, 0x0077_70e0);
        e.mem.set_u32(vt + 0x134, 0x0077_7134);
        e.register_double(0x0077_7018, |_, _| Ret::default());
        e.register_double(0x0077_70e0, |_, _| Ret::default());
        e.register_double(0x0077_7134, |_, _| Ret::default());

        e.register_double(0x0047_2660, move |_, _| form_type.into_ret());
        e.register_double(0x0048_5110, |_, _| Ret::default());
        e.register_double(0x0048_4ab0, |_, _| Ret::default());
        e.register_double(0x0040_1000, move |e, a| {
            if mode == 2 {
                0u32
            } else {
                alloc_filled(e, a[0])
            }
            .into_ret()
        });
        e.register_double(0x0048_4e60, |_, _| 0x0590_0001u32.into_ret());
        e.register_double(0x0048_5d50, |e, a| {
            let cur = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], cur | 0x0100_0000);
            Ret::default()
        });
        e.register_double(0x0040_1660, |_, _| 10u32.into_ret());
        e.register_double(0x0047_2890, |e, a| {
            e.mem.set_u32(a[1], 0x5245_4350);
            1u32.into_ret()
        });
        e.register_double(0x0068_0960, |_, _| Ret::default());
        e.register_double(0x0048_61f0, |e, a| {
            for i in 0..a[3] {
                e.mem.set_u8(a[2] + i, (0x10 + i) as u8);
            }
            Ret::default()
        });
        e.register_double(0x0040_1680, move |_, _| swap.into_ret());
        e.register_double(0x0041_4220, |_, _| Ret::default());
        e.register_double(0x0048_7050, |_, _| Ret::default());

        let chunks: &'static [u32] = match mode {
            1 => &[],                         // no chunks
            2 => &[0x4c49_4352, 0x444f_4352], // allocation failure, no following quantities
            3 => &[
                0x5858_5858,
                0x4c49_4352,
                0x5951_4352,
                0x4c49_4352,
                0x5951_4352,
            ],
            _ => &[
                0x4449_4445u32, // EDID
                0x444e_424f,    // OBND
                0x4c4c_5546,    // FULL
                0x4154_4144,    // DATA
                0x4144_5443,    // CTDA
                0x4c49_4352,    // RCIL
                0x5951_4352,    // RCQY
                0x444f_4352,    // RCOD
                0x5951_4352,    // RCQY
            ],
        };
        let chunk_count = chunks.len();
        let step = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let step_c = step.clone();
        e.register_double(0x0047_26b0, move |_, _| {
            chunks.get(step_c.get()).copied().unwrap_or(0).into_ret()
        });
        let step_d = step.clone();
        e.register_double(0x0047_27f0, move |e, a| {
            let s = step_d.get();
            e.mem.set_u32(a[1], (s as u32) + 5);
            1u32.into_ret()
        });
        let step_n = step.clone();
        e.register_double(0x0047_26f0, move |_, _| {
            let next = step_n.get() + 1;
            step_n.set(next);
            u32::from(next < chunk_count).into_ret()
        });
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_save_copy_and_compare() {
    Diff::new(entry!(0x005a_8490, recipes_ragdoll::recipe_save(Ptr)))
        .family_with_doubles(&FORMS)
        .family(&leaf::LEAVES)
        .family(&multibound::MULTIBOUND)
        .family_with_doubles(&pathing::PATHING)
        .family_with_doubles(&scripts::SCRIPTS)
        .family_with_doubles(&extra_data::EXTRA_DATA)
        .family_with_doubles(&ai::AI)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            let swap = case.word(0);
            let has_cats = case.word(1) != 0;
            let this = if case.word(2) == 0 {
                build_recipe(e, &[], &[])
            } else {
                build_recipe(e, &[(2, 0x101), (3, 0x102)], &[(1, 0x201)])
            };
            let cat_form = alloc_filled(e, 0x10);
            e.mem.set_u32(cat_form + 0xc, 0x00aa_0001);
            let subcat_form = alloc_filled(e, 0x10);
            e.mem.set_u32(subcat_form + 0xc, 0x00aa_0002);
            e.register_double(0x0048_55a0, |_, _| Ret::default());
            e.register_double(0x0048_7010, |_, _| Ret::default());
            e.register_double(0x0068_0910, |_, _| Ret::default());
            e.register_double(0x006a_1b60, move |_, _| {
                if has_cats { cat_form } else { 0 }.into_ret()
            });
            e.register_double(0x0062_86d0, move |_, _| {
                if has_cats { subcat_form } else { 0 }.into_ret()
            });
            e.register_double(0x0043_0830, |_, a| (a[0] + 0x24).into_ret());
            e.register_double(0x0040_1500, move |_, _| swap.into_ret());
            e.register_double(0x0041_4220, |_, _| Ret::default());
            e.register_double(0x0048_5e20, |_, _| Ret::default());
            e.register_double(0x0048_5910, |_, _| Ret::default());
            e.register_double(0x0048_5680, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x005a_8660, recipes_ragdoll::recipe_copy(Ptr, Ptr)))
        .family_with_doubles(&FORMS)
        .family(&leaf::LEAVES)
        .family(&multibound::MULTIBOUND)
        .family(&pathing::PATHING)
        .family_with_doubles(&scripts::SCRIPTS)
        .family_with_doubles(&crt::CRT)
        .family(&sky::SKY)
        .family(&save::SAVE)
        .family(&scene::SCENE)
        .family(&ai::AI)
        .family(&dispatch::DISPATCH)
        .family(&io_tasks::IO_TASKS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let ok = case.word(0) != 0;
            let dst = build_recipe(e, &[(9, 0x999)], &[(8, 0x888)]);
            let src = build_recipe(e, &[(2, 0x111), (3, 0x222)], &[(1, 0x333)]);
            e.mem.set_u32(src + 0x24, 0x1234);
            e.mem.set_u32(src + 0x28, 0x5678);
            e.register_double(0x00ec_43fb, move |_, a| {
                if ok { a[0] } else { 0 }.into_ret()
            });
            e.register_double(0x0068_0a70, |_, _| Ret::default());
            e.register_double(0x0048_51b0, |_, _| Ret::default());
            e.register_double(0x0040_1000, |e, a| alloc_filled(e, a[0]).into_ret());
            vec![dst, src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x005a_8910,
        recipes_ragdoll::recipe_compare(Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family(&multibound::MULTIBOUND)
    .family_with_doubles(&pathing::PATHING)
    .family_with_doubles(&scripts::SCRIPTS)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&ai::AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| {
        let mode = case.word(0);
        let a = build_recipe(e, &[(2, 0x111), (3, 0x222)], &[(1, 0x333)]);
        let b = if mode == 6 {
            build_recipe(e, &[(2, 0x111), (3, 0x222)], &[(1, 0x333), (4, 0x444)])
        } else if mode == 7 {
            build_recipe(e, &[(2, 0x111), (9, 0x222)], &[(1, 0x333)])
        } else {
            build_recipe(e, &[(2, 0x111), (3, 0x222)], &[(1, 0x333)])
        };
        e.mem.set_u32(a + 0x24, 5);
        e.mem.set_u32(b + 0x24, if mode == 2 { 6 } else { 5 });
        e.mem.set_u32(a + 0x28, 10);
        e.mem.set_u32(b + 0x28, if mode == 3 { 11 } else { 10 });
        e.register_double(0x00ec_43fb, move |_, args| {
            if mode == 1 { 0 } else { args[0] }.into_ret()
        });
        e.register_double(0x006a_1b60, move |_, args| {
            (7 + u32::from(mode == 8 && args[0] == b)).into_ret()
        });
        e.register_double(0x0062_86d0, move |_, args| {
            (8 + u32::from(mode == 9 && args[0] == b)).into_ret()
        });
        e.register_double(0x0048_5270, move |_, _| u32::from(mode == 4).into_ret());
        e.register_double(0x0068_0b70, move |_, _| u32::from(mode == 5).into_ret());
        e.register_double(0x005a_e380, |e, args| {
            let mut node = args[0];
            let mut count = 0u32;
            while node != 0 && e.mem.u32(node) != 0 {
                count += 1;
                node = e.mem.u32(node + 4);
            }
            count.into_ret()
        });
        e.register_double(0x005a_7c00, |e, args| {
            u32::from(e.mem.u32(args[0]) != e.mem.u32(args[1])).into_ret()
        });
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn ragdoll_copy_compare_and_simple_arrays() {
    Diff::new(entry!(0x005e_eb70, recipes_ragdoll::ragdoll_copy(Ptr, u32)))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let ok = case.word(0) != 0;
            let dst = alloc_filled(e, 0x160);
            let src = alloc_filled(e, 0x160);
            e.mem.set_u32(src + 0x13c, 11);
            e.mem.set_u32(src + 0x140, 22);
            e.mem.set_u32(src + 0x144, 33);
            e.register_double(0x00ec_43fb, move |_, a| {
                if ok { a[0] } else { 0 }.into_ret()
            });
            e.register_double(0x0048_51b0, |_, _| Ret::default());
            for callee in [
                0x00c7_a790u32,
                0x005e_cb30,
                0x005e_cfd0,
                0x005e_d360,
                0x005e_d5f0,
            ] {
                e.register_double(callee, |_, _| Ret::default());
            }
            vec![dst, src]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x005e_ec60,
        recipes_ragdoll::ragdoll_compare(Ptr, u32) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&havok::HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| {
        let mode = case.word(0);
        let a = alloc_filled(e, 0x160);
        let b = alloc_filled(e, 0x160);
        e.mem.set_u32(a + 0x13c, 10);
        e.mem.set_u32(b + 0x13c, if mode == 3 { 11 } else { 10 });
        e.mem.set_u32(a + 0x140, 20);
        e.mem.set_u32(b + 0x140, if mode == 7 { 21 } else { 20 });
        e.register_double(0x00ec_43fb, move |_, args| {
            if mode == 1 { 0 } else { args[0] }.into_ret()
        });
        e.register_double(0x0048_5270, move |_, _| u32::from(mode == 2).into_ret());
        e.register_double(0x00c7_4fb0, move |_, _| u32::from(mode == 4).into_ret());
        e.register_double(0x005e_c920, move |_, _| u32::from(mode == 5).into_ret());
        e.register_double(0x005e_ce50, move |_, _| u32::from(mode == 8).into_ret());
        e.register_double(0x005e_d1e0, move |_, _| u32::from(mode == 9).into_ret());
        e.register_double(0x005e_d4f0, move |_, _| u32::from(mode == 6).into_ret());
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_eda0,
        recipes_ragdoll::simple_array_elem_2(Ptr, u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 7, 1023])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x10);
        e.mem.set_u32(this + 4, 0x05a0_0000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_edc0,
        recipes_ragdoll::simple_array_elem_38(Ptr, u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 5, 100])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x10);
        e.mem.set_u32(this + 4, 0x05a0_1000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_ede0,
        recipes_ragdoll::string_array_construct(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .family_with_doubles(&pathing::PATHING)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x10);
        e.register_double(0x006b_3eb0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_ee10,
        recipes_ragdoll::string_array_destruct(Ptr)
    ))
    .family(&FORMS)
    .family_with_doubles(&dispatch::DISPATCH)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x10);
        e.register_double(0x0084_54f0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_ee30,
        recipes_ragdoll::short_array_construct(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .family_with_doubles(&pathing::PATHING)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x10);
        e.register_double(0x0069_2290, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_ee60,
        recipes_ragdoll::short_array_destruct(Ptr)
    ))
    .family(&FORMS)
    .family_with_doubles(&dispatch::DISPATCH)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x10);
        e.register_double(0x0084_54f0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_efc0,
        recipes_ragdoll::leg_array_construct(Ptr) -> Ptr
    ))
    .family_with_doubles(&FORMS)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x10);
        e.register_double(0x005e_f910, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_eff0,
        recipes_ragdoll::leg_array_destruct(Ptr)
    ))
    .family(&FORMS)
    .family_with_doubles(&dispatch::DISPATCH)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x10);
        e.register_double(0x0084_54f0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005e_f010,
        recipes_ragdoll::leg_array_set_size(Ptr, u32, u8)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&interface::INTERFACE)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 6, 8, 12]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let new_size = case.word(0);
        let release = case.word(1);
        let has_cap = case.word(2) != 0;
        let this = alloc_filled(e, 0x10);
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 4, 0x0077_8004);
        e.register_double(0x0077_8004, |e, a| alloc_filled(e, a[1] * 0x38).into_ret());
        if has_cap {
            let buf = alloc_filled(e, 8 * 0x38);
            e.mem.set_u32(this + 4, buf);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u32(this + 0xc, 8);
        } else {
            e.mem.set_u32(this + 4, 0);
            e.mem.set_u32(this + 8, 0);
            e.mem.set_u32(this + 0xc, 0);
        }
        e.register_double(0x0084_54f0, |_, _| Ret::default());
        e.register_double(0x005e_f750, |_, _| Ret::default());
        e.register_double(0x005e_f860, |e, a| {
            let buf = alloc_filled(e, a[1] * 0x38);
            e.mem.set_u32(a[0] + 4, buf);
            Ret::default()
        });
        e.register_double(0x0072_ba80, |_, _| Ret::default());
        vec![this, new_size, release]
    })
    .run()
    .assert_same();
}
