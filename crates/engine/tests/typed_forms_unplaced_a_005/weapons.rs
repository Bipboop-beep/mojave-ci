//! Differential tests for `forms::unplaced_a_005::weapons` (26 functions: `00507780`..`00522c30`).

use super::{alloc_filled, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::unplaced_a_005::weapons;
use engine_typed::forms::FORMS;
use engine_typed::{ai, crt, dispatch, magic, pathing};

#[test]
fn float_setters_quiet_snans_under_all_rounding_modes() {
    let vals = &[
        0x3eaa_aaab, // 1/3
        0xbfc0_0001, // -1.5 + 1 ulp
        0x4156_789a, // ~13.404444
        0x7f80_0001, // signaling NaN
        0xff80_0005, // negative signaling NaN
        0x8000_0000, // -0.0
    ];
    Diff::new(entry!(0x0050_7780, weapons::set_float_134(Ptr, f32)))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(vals)])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x150);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0050_77a0, weapons::set_float_148(Ptr, u32)))
        .family(&FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(vals)])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x160);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

fn weapon_word_store(e: &mut Engine, case: &Case) -> Vec<u32> {
    let this = alloc_filled(e, 0x260);
    vec![this, case.word(0)]
}

fn weapon_word_load<const OFFSET: u32>(e: &mut Engine, case: &Case) -> Vec<u32> {
    let this = alloc_filled(e, 0x250);
    e.mem.set_u32(this + OFFSET, case.word(0));
    vec![this]
}

#[test]
fn simple_weapon_getters_and_setters() {
    Diff::new(entry!(0x0051_f4d0, weapons::word_at_1cc(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x200);
            e.mem.set_u32(this + 0x1cc, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0051_f570, weapons::set_word_218(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x230);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0051_f5f0, weapons::byte_at_11d(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0x80, 0xfe, 0xff])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x130);
            e.mem.set_u8(this + 0x11d, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0051_f610, weapons::byte_at_101(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0x80, 0xfe, 0xff])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x130);
            e.mem.set_u8(this + 0x101, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0052_1480,
        weapons::set_mod_slot_word(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 0x101]), Input::Word])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x360);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_14d0,
        weapons::set_mod_mask_word(Ptr, u8, u32)
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0xf8, 0x105]),
        Input::Word,
    ])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x280);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0052_15a0, weapons::word_21c_or_240(Ptr, u8) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0xff])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x260);
            e.mem.set_u32(this + 0x21c, 0x1111_2222);
            e.mem.set_u32(this + 0x240, 0x3333_4444);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0052_15d0, weapons::set_word_21c(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_store)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_15f0, weapons::set_word_220(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_store)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_1610, weapons::set_word_240(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_store)
        .run()
        .assert_same();

    Diff::new(entry!(0x0052_2440, weapons::word_220_or_244(Ptr, u8) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x7f])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x260);
            e.mem.set_u32(this + 0x220, 0xaaaa_1111);
            e.mem.set_u32(this + 0x244, 0xbbbb_2222);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0052_2470, weapons::word_224_or_248(Ptr, u8) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x7f])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x260);
            e.mem.set_u32(this + 0x224, 0xcccc_3333);
            e.mem.set_u32(this + 0x248, 0xdddd_4444);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0052_24c0, weapons::word_at_22c(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_load::<0x22c>)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_24e0, weapons::word_at_230(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_load::<0x230>)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_2500, weapons::word_at_234(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_load::<0x234>)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_2520, weapons::word_at_238(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_load::<0x238>)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_2540, weapons::word_at_23c(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(weapon_word_load::<0x23c>)
        .run()
        .assert_same();

    Diff::new(entry!(0x0052_2560, weapons::word_364_or_two(Ptr, u8) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x80])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x380);
            e.mem.set_u32(this + 0x364, 0x7777_8888);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn weapon_impact_holders_and_reload_index() {
    Diff::new(entry!(
        0x0052_2ba0,
        weapons::weapon_impact_for_material(Ptr, u32) -> u32
    ))
    .family_with_doubles(&FORMS)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 3, 11])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x260);
        let impact_set = alloc_filled(e, 0x40);
        e.mem
            .set_u32(this + 0x24c, if case.word(0) != 0 { impact_set } else { 0 });
        e.register_double(0x0058_e9d0, |_, a| {
            (a[0].wrapping_add(a[1] * 17)).into_ret()
        });
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0052_2be0, weapons::holder_at_368(Ptr) -> u32))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x380);
            e.mem.set_u32(this + 0x368, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0052_2c00,
        weapons::holder_at_35c_if_flagged(Ptr) -> u32
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0x00, 0x20, 0xff]), Input::Word])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x380);
        e.mem.set_u32(this + 0x100, case.word(0));
        e.mem.set_u32(this + 0x35c, case.word(1));
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_2c30,
        weapons::weapon_reload_anim_index(Ptr) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x00, 0x20]), Input::Of(&[0, 1, 6, 7, 8, 200])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x140);
        e.mem.set_u32(this + 0x100, case.word(0));
        e.mem.set_u8(this + 0x11f, case.word(1) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn weapon_copy_runs_all_components_and_fields() {
    Diff::new(entry!(0x0052_2020, weapons::weapon_copy(Ptr, Ptr)))
        .family_with_doubles(&FORMS)
        .family(&leaf::LEAVES)
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .family(&ai::AI)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x400);
            let src = alloc_filled(e, 0x400);
            // Populate distinct source data.
            for off in (0..0x400u32).step_by(4) {
                e.mem.set_u32(src + off, 0x1000_0000 + off);
            }
            e.mem.set_u8(src + 4, 0x28);
            let comp_vt = e.mem.alloc(0x20);
            e.mem.set_u32(comp_vt + 8, 0x0077_0008);
            e.register_double(0x0077_0008, |e, a| {
                let v = e.mem.u32(a[1] + 4);
                e.mem.set_u32(a[0] + 4, v ^ 0x55);
                Ret::default()
            });
            for off in [
                0x1d0u32, 0x200, 0x1e8, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
            ] {
                e.mem.set_u32(this + off, comp_vt);
                e.mem.set_u32(src + off, comp_vt);
            }
            let cast_ok = case.word(0) != 0;
            e.register_double(0x00ec_43fb, move |_, a| {
                if cast_ok { a[0] } else { 0 }.into_ret()
            });
            e.register_double(0x0048_51b0, |_, _| Ret::default());
            e.register_double(0x0040_37f0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                1u32.into_ret()
            });
            e.register_double(0x004a_b500, |_, a| (0x4a00 + a[1]).into_ret());
            e.register_double(0x004b_d570, |_, a| (0x4b00 + a[1]).into_ret());
            e.register_double(0x0040_1460, |e, a| {
                for i in 0..a[2] {
                    let b = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, b);
                }
                a[0].into_ret()
            });
            e.register_double(0x004f_15a0, |e, a| {
                e.mem.set_u8(a[0] + 4, a[1] as u8);
                Ret::default()
            });
            vec![this, src]
        })
        .goes_by_address(&[0x004a_b500])
        .run()
        .assert_same();
}

#[test]
fn weapon_compare_hits_every_mismatch_and_equal_path() {
    // Vary one field at a time so each short-circuit comparison gets its own mismatch.
    const FIELDS: &[u32] = &[
        0x1d4, 0x204, 0x274, 0x294, 0x2b4, 0x2d4, 0x2f4, 0x314, 0x334, 0x1ec, 0x218, 0x24c, 0x250,
        0x21c, 0x220, 0x224, 0x228, 0x22c, 0x230, 0x234, 0x238, 0x23c, 0x240, 0x244, 0x248, 0x364,
    ];
    Diff::new(entry!(0x0052_2590, weapons::weapon_compare(Ptr, Ptr) -> bool))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&crt::CRT)
        .family(&ai::AI)
        .family_with_doubles(&pathing::PATHING)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            Input::Of(FIELDS),
        ])
        .setup(|e, case| {
            let mode = case.word(0);
            let a = alloc_filled(e, 0x400);
            let b = alloc_filled(e, 0x400);
            for off in (0..0x400u32).step_by(4) {
                e.mem.set_u32(a + off, 0x2000_0000 + off);
                e.mem.set_u32(b + off, 0x2000_0000 + off);
            }
            let comp_vt = e.mem.alloc(0x20);
            e.mem.set_u32(comp_vt + 0xc, 0x0077_000c);
            e.register_double(0x0077_000c, move |e, args| {
                u32::from(e.mem.u32(args[0] + 4) != e.mem.u32(args[1] + 4)).into_ret()
            });
            for off in [
                0x1d0u32, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330, 0x1e8,
            ] {
                e.mem.set_u32(a + off, comp_vt);
                e.mem.set_u32(b + off, comp_vt);
            }
            e.register_double(0x00ec_43fb, move |_, args| {
                if mode == 1 { 0 } else { args[0] }.into_ret()
            });
            e.register_double(0x0048_5270, move |_, _| u32::from(mode == 2).into_ret());
            let index = case.word(1) / 4;
            e.register_double(0x004a_b500, move |_, args| {
                let diff = if mode == 4 && args[0] == b && args[1] == index % 7 + 1 {
                    99
                } else {
                    0
                };
                (0x100 + args[1] + diff).into_ret()
            });
            e.register_double(0x004b_d570, move |_, args| {
                let diff = if mode == 5 && args[0] == b && args[1] == 1 << (index % 3) {
                    77
                } else {
                    0
                };
                (0x200 + args[1] + diff).into_ret()
            });
            e.register_double(0x0050_1c90, move |_, args| {
                u32::from(
                    (mode == 6 && args[0] == a + 0x368) || (mode == 10 && args[0] == a + 0x35c),
                )
                .into_ret()
            });
            e.register_double(0x006e_4fb0, |_, args| (args[0] + 0xf4).into_ret());
            e.register_double(0x00ec_4835, |e, args| {
                for i in 0..args[2] {
                    let x = e.mem.u8(args[0] + i);
                    let y = e.mem.u8(args[1] + i);
                    if x != y {
                        return if x < y { u32::MAX } else { 1 }.into_ret();
                    }
                }
                0u32.into_ret()
            });
            match mode {
                3 => e.mem.set_u32(b + case.word(1), 0xdead),
                7 => e.mem.set_u8(b + 0xf4 + 0x10, 0x99),
                8 => e.mem.set_u8(b + 0x1c0 + 4, 0x88),
                9 => e.mem.set_u8(b + 0x370 + 8, 0x77),
                _ => {}
            }
            vec![a, b]
        })
        .goes_by_address(&[0x004a_b500])
        .run()
        .assert_same();
}
