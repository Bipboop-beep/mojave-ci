//! Differential tests for `forms::unplaced_a_005::creature_notes_misc` (26 functions:
//! `00537d60`..`005f8c70`).

use super::{alloc_filled, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::unplaced_a_005::creature_notes_misc;
use engine_typed::forms::FORMS;
use engine_typed::{
    ai, ai_queries, animation, audio, bs_audio, cell_refs, crt, dispatch, draw_f, extra_data,
    game_update, havok, interface, magic, main_unit, save, scene, scripts,
};

fn write_cstr(e: &mut Engine, s: &str) -> u32 {
    let bytes = s.as_bytes();
    let p = alloc_filled(e, bytes.len() as u32 + 1);
    for (i, &b) in bytes.iter().enumerate() {
        e.mem.set_u8(p + i as u32, b);
    }
    e.mem.set_u8(p + bytes.len() as u32, 0);
    p
}

#[test]
fn record_20_alloc_and_init() {
    Diff::new(entry!(
        0x0053_7e30,
        creature_notes_misc::init_record_20(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .family(&save::SAVE)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&magic::MAGIC)
    .setup(|e, _| {
        let obj = alloc_filled(e, 0x20);
        e.register_double(0x0060_0ab0, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), a[1]);
            Ret::default()
        });
        vec![obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0053_7d60,
        creature_notes_misc::alloc_and_init_record_20(u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&FORMS)
    .family_with_doubles(&crt::CRT)
    .family(&save::SAVE)
    .family(&ai::AI)
    .family(&cell_refs::CELL_REFS)
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let succeeds = case.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if succeeds {
                alloc_filled(e, a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register_double(0x0060_0ab0, |e, a| {
            e.mem.set_u32(a[0].wrapping_add(0x10), a[1]);
            Ret::default()
        });
        vec![
            0x1111_0001,
            0x2222_0002,
            0x3333_0003,
            0x4444_0004,
            0x5555_0005,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn vcall_slot_a0_or_zero_paths() {
    Diff::new(entry!(
        0x0053_80d0,
        creature_notes_misc::vcall_slot_a0_or_zero(Ptr, u32) -> u8
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x10);
        let obj = match case.word(0) {
            0 => 0,
            mode => {
                let o = alloc_filled(e, 0x10);
                let vt = e.mem.alloc(0xc0);
                e.mem.set_u32(o, vt);
                e.mem.set_u32(vt + 0xa0, 0x0077_00a0);
                let ret_val = if mode == 1 { 0x5au32 } else { 0x100u32 };
                e.register_double(0x0077_00a0, move |_, _| ret_val.into_ret());
                o
            }
        };
        vec![this, obj]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_tmap_destructors_and_set_u16_0e() {
    for (addr, func) in [
        (
            0x0055_8f80,
            entry!(
                0x0055_8f80,
                creature_notes_misc::map_refr_node_destruct(Ptr)
            ),
        ),
        (
            0x0055_9080,
            entry!(
                0x0055_9080,
                creature_notes_misc::map_form_refr_destruct(Ptr)
            ),
        ),
        (
            0x0055_9230,
            entry!(
                0x0055_9230,
                creature_notes_misc::map_refr_multibound_destruct(Ptr)
            ),
        ),
    ] {
        let _ = addr;
        Diff::new(func)
            .family(&FORMS)
            .family_with_doubles(&dispatch::DISPATCH)
            .setup(|e, _| {
                let this = alloc_filled(e, 0x14);
                let buckets_initial = alloc_filled(e, 0x20);
                let buckets_updated = alloc_filled(e, 0x20);
                let log = alloc_filled(e, 8);
                e.mem.set_u32(this + 8, buckets_initial);
                e.register_double(0x0043_8af0, move |e, a| {
                    // Mutate [this+8] to verify the destructor reloads it before freeing.
                    e.mem.set_u32(log, e.mem.u32(a[0]));
                    e.mem.set_u32(a[0] + 8, buckets_updated);
                    Ret::default()
                });
                e.register_double(0x00aa_10f0, move |e, a| {
                    e.mem.set_u32(log + 4, a[0]);
                    Ret::default()
                });
                vec![this]
            })
            .run()
            .assert_same();
    }

    Diff::new(entry!(
        0x0055_9490,
        creature_notes_misc::set_u16_at_0e(Ptr, u16)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x0000, 0x1234, 0xabcd])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x14);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn map_set_at_u8_insert_update_and_collision() {
    Diff::new(entry!(
        0x0055_94e0,
        creature_notes_misc::map_set_at_u8(Ptr, u32, u8)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 0x14);
        let vt = e.mem.alloc(0x20);
        let buckets = alloc_filled(e, 0x10);
        for i in 0..4 {
            e.mem.set_u32(buckets + i * 4, 0);
        }
        e.mem.set_u32(this, vt);
        e.mem.set_u32(this + 4, 4);
        e.mem.set_u32(this + 8, buckets);
        e.mem.set_u32(this + 0xc, 5);

        e.mem.set_u32(vt + 4, 0x0077_1004);
        e.mem.set_u32(vt + 8, 0x0077_1008);
        e.mem.set_u32(vt + 0xc, 0x0077_100c);
        e.mem.set_u32(vt + 0x10, 0x0077_1010);
        e.mem.set_u32(vt + 0x14, 0x0077_1014);

        let cleared_log = alloc_filled(e, 4);
        e.register_double(0x0077_1004, |_, a| (a[1] & 3).into_ret());
        e.register_double(0x0077_1008, |_, a| u32::from(a[1] == a[2]).into_ret());
        e.register_double(0x0077_100c, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u8(a[1] + 8, a[3] as u8);
            Ret::default()
        });
        e.register_double(0x0077_1010, move |e, a| {
            e.mem.set_u32(cleared_log, a[1]);
            e.mem.set_u8(a[1] + 8, 0);
            Ret::default()
        });
        e.register_double(0x0077_1014, |e, _| alloc_filled(e, 0xc).into_ret());

        // Populate bucket 2 with a 2-node chain for collision modes 1 and 2.
        if mode >= 1 {
            let n2 = alloc_filled(e, 0xc);
            e.mem.set_u32(n2, 0);
            e.mem.set_u32(n2 + 4, 0x22);
            e.mem.set_u8(n2 + 8, 0x11);
            let n1 = alloc_filled(e, 0xc);
            e.mem.set_u32(n1, n2);
            e.mem.set_u32(n1 + 4, 0x12);
            e.mem.set_u8(n1 + 8, 0x33);
            e.mem.set_u32(buckets + 8, n1);
        }

        let key = match mode {
            0 => 0x06, // empty bucket 2
            1 => 0x22, // matches second node in collision chain
            _ => 0x32, // misses both nodes in collision chain -> prepends new node
        };
        vec![this, key, 0xab]
    })
    .run()
    .assert_same();
}

#[test]
fn bhk_shape_constructors_and_simple_readers() {
    for func in [
        entry!(
            0x0056_e6c0,
            creature_notes_misc::bhk_sphere_rep_shape_construct(Ptr) -> Ptr
        ),
        entry!(
            0x0056_e690,
            creature_notes_misc::bhk_convex_shape_construct(Ptr) -> Ptr
        ),
    ] {
        Diff::new(func)
            .family(&FORMS)
            .family_with_doubles(&havok::HAVOK)
            .setup(|e, _| {
                e.mem.map(0x0126_8000, 0x1000);
                e.mem.set_u32(0x0126_8250, 7);
                e.mem.set_u32(0x0126_8274, 13);
                let this = alloc_filled(e, 0x18);
                e.register_double(0x0056_e6f0, |e, a| {
                    e.mem.set_u32(a[0], 0x0103_0000);
                    e.mem.set_u32(a[0] + 4, 1);
                    a[0].into_ret()
                });
                vec![this]
            })
            .run()
            .assert_same();
    }

    Diff::new(entry!(0x0059_bb30, creature_notes_misc::word_at_24(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 0x1357_9bdf, 0xffff_fffe])])
        .setup(|e, case| {
            let this = alloc_filled(e, 0x30);
            e.mem.set_u32(this + 0x24, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x005a_e270, creature_notes_misc::reset_tls_words()))
        .family(&FORMS)
        .setup(|e, _| {
            let tls = e.tls();
            for off in 0x274..0x294 {
                e.mem.set_u8(tls + off, 0x6b);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn simple_list_prepend_all_paths() {
    let report = Diff::new(entry!(
        0x005a_e3d0,
        creature_notes_misc::simple_list_prepend(Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&crt::CRT)
    .family(&scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 8);
        let other = alloc_filled(e, 4);
        let existing_tail = alloc_filled(e, 8);
        match mode {
            0 => {
                // *other == 0 -> no-op
                e.mem.set_u32(this, 0x1111_0001);
                e.mem.set_u32(this + 4, existing_tail);
                e.mem.set_u32(other, 0);
            }
            1 => {
                // empty list -> direct copy
                e.mem.set_u32(this, 0);
                e.mem.set_u32(this + 4, 0);
                e.mem.set_u32(other, 0x2222_0002);
            }
            _ => {
                // non-empty list -> allocates node, mutates *other inside operator_new to verify reload
                e.mem.set_u32(this, 0x1111_0001);
                e.mem.set_u32(this + 4, existing_tail);
                e.mem.set_u32(other, 0x2222_0002);
                // Keep operator new and the node constructor live. Only the heap is replaced.
                if mode == 3 {
                    // The game writes through the returned link even on allocation failure.
                    e.map(0, 8);
                    e.mem.set_u32(4, 0x6b6b_6b6b);
                }
                e.register_double(0x00aa_3e40, move |e, a| {
                    assert_eq!(a, &[0x011f_6238, 8]);
                    e.mem.set_u32(other, 0x3333_0003);
                    if mode == 3 {
                        0u32
                    } else {
                        alloc_filled(e, a[1])
                    }
                    .into_ret()
                });
            }
        }
        vec![this, other]
    })
    .run();
    report.assert_same();
    // Two allocations reach operator new, only the successful one builds a node.
    #[cfg(debug_assertions)]
    assert!(report.direct_calls >= 3);
}

#[test]
fn cmd_start_package_or_activate_all_branches() {
    Diff::new(entry!(
        0x005c_8740,
        creature_notes_misc::cmd_start_package_or_activate(u32, u32, u32, u32, u32, u32, u32, u32)
            -> bool
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&scripts::SCRIPTS)
    .family_with_doubles(&ai_queries::AI_QUERIES)
    .family_with_doubles(&ai::AI)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.mem.map(0x011d_e000, 0x1000);
        let player = alloc_filled(e, 0x80);
        let npc = alloc_filled(e, 0x80);
        let target = alloc_filled(e, 0x80);
        let talking_actor = alloc_filled(e, 0x80);
        let loc_1 = alloc_filled(e, 0x10);
        let loc_2 = alloc_filled(e, 0x10);
        let pkg = alloc_filled(e, 0x20);
        let log = alloc_filled(e, 0x40);
        e.mem.set_u32(0x011d_ea3c, player);

        for obj in [player, npc, target, talking_actor] {
            e.mem.set_u32(obj + 8, 0); // flags (0x800 clear)
            e.mem.set_u32(obj + 0x68, 0x5555_0001); // word_at_68 nonzero
        }

        let vt_actor = e.mem.alloc(0x2a0);
        e.mem.set_u32(vt_actor + 0x100, 0x0077_2100);
        e.mem.set_u32(vt_actor + 0x214, 0x0077_2214);
        e.mem.set_u32(vt_actor + 0x280, 0x0077_2280);

        let vt_non_actor = e.mem.alloc(0x2a0);
        e.mem.set_u32(vt_non_actor + 0x100, 0x0077_2101);

        e.mem.set_u32(player, vt_actor);
        e.mem
            .set_u32(npc, if mode == 9 { vt_non_actor } else { vt_actor });
        e.mem.set_u32(talking_actor, vt_actor);
        e.mem.set_u32(
            target,
            if matches!(mode, 5 | 10 | 11) {
                vt_non_actor
            } else {
                vt_actor
            },
        );

        match mode {
            8 => e.mem.set_u32(target + 8, 0x800),
            11 => e.mem.set_u32(talking_actor + 8, 0x800),
            14 => e.mem.set_u32(npc + 0x68, 0),
            15 => e.mem.set_u32(target + 0x68, 0),
            _ => {}
        }
        e.register_double(0x0077_2100, move |e, a| {
            if mode == 17 && a[0] == npc {
                e.mem.set_u32(npc + 8, 0x800);
            }
            1u32.into_ret()
        });
        e.register_double(0x0077_2101, |_, _| 0u32.into_ret());
        e.register_double(0x0077_2214, move |_, _| {
            if mode == 2 { 9u32 } else { 3u32 }.into_ret()
        });
        e.register_double(0x0077_2280, move |e, a| {
            e.mem.set_u32(log, a[0]);
            e.mem.set_u32(log + 4, a[1]);
            e.mem.set_u32(log + 8, a[4]);
            e.mem.set_u32(log + 12, a[5]);
            e.mem.set_u32(log + 16, a[7]);
            Ret::default()
        });

        e.register_double(0x0067_f030, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0);
            a[0].into_ret()
        });
        e.register_double(0x0067_f3c0, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register_double(0x0067_f110, |e, a| {
            e.mem.set_u32(a[0] + 8, 0);
            Ret::default()
        });
        e.register_double(0x0057_8950, move |_, _| {
            if mode == 10 { 0 } else { talking_actor }.into_ret()
        });
        e.register_double(0x005a_a6d0, move |_, a| {
            u32::from((mode == 12 && a[0] == npc) || (mode == 13 && a[0] == target)).into_ret()
        });
        e.register_double(0x0057_3170, move |e, a| {
            e.mem.set_u32(log + 20, a[0]);
            e.mem.set_u32(log + 24, a[1]);
            e.mem.set_u32(log + 28, a[4]);
            Ret::default()
        });
        e.register_double(0x0093_44a0, move |_, _| {
            if mode == 16 { 0 } else { pkg }.into_ret()
        });
        e.register_double(0x0041_ca90, move |_, _| {
            if mode == 4 { 0x1cu32 } else { 0x10u32 }.into_ret()
        });
        e.register_double(0x005c_8a30, move |e, a| {
            e.mem.set_u32(log + 32, a[0]);
            e.mem.set_u32(log + 36, a[1]);
            Ret::default()
        });

        let this_obj = match mode {
            1 => {
                e.mem.set_u32(npc + 8, 0x800);
                npc
            }
            3 => player,
            6 => 0,
            _ => npc,
        };
        let parsed_target = if mode == 7 { 0 } else { target };
        e.register_double(0x005a_ccb0, move |e, a| {
            if mode == 0 {
                return 0u32.into_ret();
            }
            e.mem.set_u32(a[7], parsed_target);
            e.mem.set_u32(a[8], 0x42);
            e.mem.set_u32(a[9], if mode == 4 { loc_1 } else { 0 });
            e.mem.set_u32(a[10], if mode == 4 { loc_2 } else { 0 });
            e.mem.set_u32(a[11], if mode == 5 { 2 } else { 1 });
            e.mem.set_u32(a[12], if mode == 4 { 1 } else { 0 });
            1u32.into_ret()
        });

        vec![
            0x1001, 0x1002, this_obj, 0x1003, 0x1004, 0x1005, 0x1006, 0x1007,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn anim_note_at_and_play_notes() {
    Diff::new(entry!(
        0x005f_3710,
        creature_notes_misc::anim_note_at(Ptr, u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x40);
        let notes = alloc_filled(e, 0x30);
        e.mem.set_u32(this + 0x34, 3);
        e.mem.set_u32(this + 0x38, notes);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    // Scenarios covering sound notes, wrapping/non-wrapping windows, speed factor, and all typed
    // note dispatch branches under every x87 rounding/precision control word.
    Diff::new(entry!(
        0x005f_2b60,
        creature_notes_misc::anim_group_play_notes(Ptr, u32, f32, f32, u32)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&ai::AI)
    .family_with_doubles(&animation::ANIMATION)
    .family_with_doubles(&audio::AUDIO)
    .family_with_doubles(&bs_audio::BS_AUDIO)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family_with_doubles(&interface::INTERFACE)
    .family(&leaf::LEAVES)
    .family_with_doubles(&main_unit::MAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28,
    ])])
    .setup(|e, case| {
        let variant = case.word(0);
        let scenario = match variant {
            11..=14 => 3, // creature checks and audibility
            15..=17 => 7, // weapon checks
            18..=21 => 9, // armor checks
            22 | 23 => 6, // no sequence or no keys
            24..=28 => 0, // no speed object, outlying groups, NaN and empty notes
            _ => variant,
        };
        e.mem.map(0x0101_2000, 0x1000);
        e.mem.map(0x0101_e000, 0x1000);
        e.mem.map(0x0102_0000, 0x1000);
        e.mem.map(0x011d_e000, 0x1000);
        e.mem.set_f64(0x0101_2060, 0.0);
        e.mem.set_f64(0x0101_e568, 255.0);
        e.mem.set_f32(0x0102_05fc, 0.98);

        let this = alloc_filled(e, 0x40);
        let reference = alloc_filled(e, 0x660);
        let player = if matches!(scenario, 0 | 8) {
            reference
        } else {
            alloc_filled(e, 0x660)
        };
        e.mem.set_u32(0x011d_ea3c, player);
        e.mem
            .set_u8(player + 0x64b, if variant == 0 { 0 } else { 1 });

        let pos = alloc_filled(e, 0x0c);
        e.mem.set_f32(pos, 11.25);
        e.mem.set_f32(pos + 4, -7.75);
        e.mem.set_f32(pos + 8, 3.125);

        let speed_obj = alloc_filled(e, 0x120);
        e.mem.set_f32(speed_obj + 0x118, 1.37);

        let follow_target = alloc_filled(e, 0x10);
        let base_form = alloc_filled(e, 0x20);
        e.mem.set_u32(reference + 0x20, base_form);

        let vt_ref = e.mem.alloc(0x230);
        e.mem.set_u32(reference, vt_ref);
        e.mem.set_u32(vt_ref + 0x100, 0x0077_3100);
        e.mem.set_u32(vt_ref + 0x1d0, 0x0077_31d0);
        e.mem.set_u32(vt_ref + 0x1e4, 0x0077_31e4);
        e.mem.set_u32(vt_ref + 0x1f4, 0x0077_31f4);
        e.mem.set_u32(vt_ref + 0x21c, 0x0077_321c);

        e.register_double(0x0077_3100, move |_, _| {
            u32::from(!matches!(variant, 11 | 15 | 18)).into_ret()
        });
        e.register_double(0x0077_31d0, move |_, _| follow_target.into_ret());
        e.register_double(0x0077_31e4, move |_, _| {
            if variant == 24 { 0 } else { speed_obj }.into_ret()
        });
        e.register_double(0x0077_31f4, move |_, _| pos.into_ret());
        e.register_double(0x0077_321c, move |_, _| u32::from(variant != 12).into_ret());

        let sound_a = alloc_filled(e, 0x20);
        let sound_b = alloc_filled(e, 0x20);
        e.mem.set_u32(sound_a + 0xc, 0x1001_00aa);
        e.mem.set_u32(sound_b + 0xc, 0x1001_00bb);
        let fname = write_cstr(e, "sound\\fx\\note.wav");
        let audio_inst = alloc_filled(e, 0x10);
        let weapon = alloc_filled(e, 0x240);
        e.mem
            .set_u32(weapon + 0x228, if variant == 17 { 0 } else { sound_a });
        let armor_entry = alloc_filled(e, 0x10);
        let armor_form = alloc_filled(e, 0x20);
        e.mem.set_u32(armor_entry + 8, armor_form);

        let sequence = alloc_filled(e, 0x20);
        let text_key_src = alloc_filled(e, 0x20);
        let text_keys = alloc_filled(e, 0x20);
        let text_str = write_cstr(e, "0123456789abcdefg0.67");

        let log = alloc_filled(e, 0x100);
        let log_idx = alloc_filled(e, 4);
        e.mem.set_u32(log_idx, 0);
        let push_log = move |e: &mut Engine, tag: u32, v1: u32, v2: u32| {
            let i = e.mem.u32(log_idx);
            if i < 20 {
                e.mem.set_u32(log + i * 12, tag);
                e.mem.set_u32(log + i * 12 + 4, v1);
                e.mem.set_u32(log + i * 12 + 8, v2);
                e.mem.set_u32(log_idx, i + 1);
            }
        };

        let group_kind = match variant {
            25 => 0xb0u32,
            26 => 0xc8,
            _ if matches!(scenario, 0 | 1 | 3) => 0xb5,
            _ => 0x10,
        };
        e.register_double(0x005f_2420, move |_, _| group_kind.into_ret());
        e.register_double(0x0050_7b20, |e, a| e.mem.f32(a[0] + 0x118).into_ret());
        e.register_double(0x0052_4d10, |e, a| {
            u32::from(e.mem.u8(a[0] + 0x64b)).into_ret()
        });

        let looping_bit = if scenario == 0 { 0x40u32 } else { 0u32 };
        let extra_flag_val = if scenario == 1 { 0x200u32 } else { 0u32 };
        let in_range = !matches!(variant, 2 | 14 | 21);

        // Three 16-byte notes include one excluded boundary and two dispatches.
        let notes = alloc_filled(e, 0x30);
        e.mem
            .set_u32(this + 0x34, if variant == 28 { 0 } else { 3 });
        e.mem.set_u32(this + 0x38, notes);
        let note0 = notes;
        let note1 = notes + 0x10;
        let note2 = notes + 0x20;

        let (from, to) = match scenario {
            1 => (0.73f32, 0.29f32), // wrapping window
            _ => (0.17f32, 0.73f32), // non-wrapping window
        };

        // Note 0: outside window (== from, excluded)
        e.mem.set_f32(note0, from);
        e.mem.set_u8(note0 + 4, 1);
        e.mem.set_u32(note0 + 8, 0);
        e.mem.set_u32(note0 + 0xc, 0);

        // Note 1 & Note 2: inside window (and boundary == to for note 2).
        e.mem
            .set_f32(note1, if scenario == 1 { 0.85 } else { 0.41 });
        e.mem.set_f32(note2, to);
        e.mem.set_u32(note1 + 8, 0);
        e.mem.set_u32(note1 + 0xc, 0);
        e.mem.set_u32(note2 + 8, 0);
        e.mem.set_u32(note2 + 0xc, 0);

        match scenario {
            0 | 1 | 2 => {
                // Direct sound notes (with asymmetric volume byte 173 & fractional frequency 0.83)
                e.mem.set_u8(note1 + 4, 173);
                e.mem.set_u32(
                    note1 + 8,
                    if variant == 27 {
                        0x7f80_1234
                    } else {
                        0.83f32.to_bits()
                    },
                );
                e.mem.set_u32(note1 + 0xc, sound_a);
                e.mem.set_u8(note2 + 4, 91);
                e.mem.set_f32(note2 + 8, 1.19);
                e.mem.set_u32(note2 + 0xc, sound_b);
            }
            3 => {
                // Footstep (2) + Creature sound (25 -> kind 14)
                e.mem.set_u8(note1 + 4, 2);
                e.mem.set_u8(note2 + 4, 25);
            }
            4 => {
                // Creature sound (5 -> kind 5) + Effect note (9)
                e.mem.set_u8(note1 + 4, 5);
                e.mem.set_u8(note2 + 4, 9);
            }
            5 => {
                // Effect note (10) + Impact hit shader (13)
                e.mem.set_u8(note1 + 4, 10);
                e.mem.set_u8(note2 + 4, 13);
            }
            6 => {
                // Camera shake (11) with positive value + ignored type (7)
                e.mem.set_u8(note1 + 4, 11);
                e.mem.set_u32(note1 + 8, 0x0000_0101);
                e.mem.set_u8(note2 + 4, 7);
            }
            7 => {
                // Stop moving sounds (12) with text keys + Weapon sound (16)
                e.mem.set_u8(note1 + 4, 12);
                e.mem.set_u32(note1 + 8, 0x0000_0001);
                e.mem.set_u8(note2 + 4, 16);
            }
            8 | 9 => {
                // Armor note (19) on player (8) and NPC (9) + Stop moving sounds (12) with count=0
                e.mem.set_u8(note1 + 4, 19);
                e.mem.set_u8(note2 + 4, 12);
            }
            _ => {
                // Camera shake (11) with negative value (skipped) + weapon sound (16)
                e.mem.set_u8(note1 + 4, 11);
                e.mem.set_u32(note1 + 8, 0x0000_0001);
                e.mem.set_u8(note2 + 4, 16);
            }
        }

        e.register_double(0x004e_75d0, move |e, a| {
            // Mutate [note1+0xc] on first call in scenario 0 to exercise reload behavior.
            if scenario == 0 && a[0] == sound_a {
                e.mem.set_u32(note1 + 0xc, sound_b);
            }
            e.mem.set_u32(a[1] + 4, looping_bit);
            a[1].into_ret()
        });
        e.register_double(0x005e_39b0, move |_, _| extra_flag_val.into_ret());
        e.register_double(0x0082_eca0, move |_, _| u32::from(in_range).into_ret());
        e.register_double(0x0051_1840, move |_, _| fname.into_ret());
        e.register_double(0x0045_3a70, move |_, _| audio_inst.into_ret());
        e.register_double(0x00ad_7480, move |e, a| {
            push_log(e, 1, a[3], a[4]);
            e.mem.set_u32(a[1], 0x7001);
            a[1].into_ret()
        });
        e.register_double(0x00ad_73b0, move |e, a| {
            push_log(e, 2, a[2], a[3]);
            e.mem.set_u32(a[1], 0x7002);
            a[1].into_ret()
        });
        e.register_double(0x00ad_89e0, move |e, a| {
            push_log(e, 3, a[1], 0);
            Ret::default()
        });
        e.register_double(0x00ad_8a90, move |e, a| {
            push_log(e, 4, a[1], 0);
            Ret::default()
        });
        e.register_double(0x00ad_8b60, move |e, a| {
            push_log(e, 5, a[1], a[2]);
            Ret::default()
        });
        e.register_double(0x00ad_8f20, move |e, a| {
            push_log(e, 6, a[1], 0);
            Ret::default()
        });
        e.register_double(0x00ad_8830, move |e, a| {
            push_log(e, 7, a[1], 0);
            Ret::default()
        });
        e.register_double(0x0048_3710, |_, _| Ret::default());
        e.register_double(0x0083_7cc0, move |e, a| {
            push_log(e, 8, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x005f_92d0, move |_, _| {
            if variant == 13 { 0 } else { sound_a }.into_ret()
        });
        e.register_double(0x0083_a930, move |e, a| {
            push_log(e, 9, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0070_0300, move |_, _| text_key_src.into_ret());
        e.register_double(0x0049_5f30, move |e, a| {
            let cnt = if matches!(scenario, 8 | 9) || variant == 23 {
                0u32
            } else {
                2u32
            };
            e.mem.set_u32(a[1], cnt);
            text_keys.into_ret()
        });
        e.register_double(0x0071_7e50, |_, a| a[0].into_ret());
        e.register_double(0x0043_b1b0, move |_, _| text_str.into_ret());
        e.register_double(0x00ec_a573, move |_, _| {
            let v = match scenario {
                6 => 0.67f64,
                7 => 0.43f64,
                _ => -0.25f64,
            };
            v.into_ret()
        });
        e.register_double(0x008d_1960, move |e, a| {
            push_log(e, 10, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x00ad_8570, move |e, a| {
            push_log(e, 11, a[2], a[3]);
            Ret::default()
        });
        e.register_double(0x0096_2290, move |e, a| {
            push_log(e, 12, a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x008a_1710, move |_, _| {
            if variant == 16 { 0 } else { weapon }.into_ret()
        });
        e.register_double(0x008b_ffa0, |e, a| e.mem.u32(a[0] + 0x228).into_ret());
        e.register_double(0x0089_1b90, move |_, _| {
            if variant == 19 { 0 } else { armor_entry }.into_ret()
        });
        e.register_double(0x0051_2d40, move |_, _| {
            if variant == 20 { 0 } else { sound_b }.into_ret()
        });
        e.register_double(0x0041_a250, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        e.register_double(0x0041_8900, |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], v);
            a[0].into_ret()
        });
        e.register_double(0x0044_59e0, move |e, a| {
            push_log(e, 13, a[0], a[1]);
            a[0].into_ret()
        });

        vec![
            this,
            reference,
            from.to_bits(),
            to.to_bits(),
            if variant == 22 { 0 } else { sequence },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_value_thunks_and_float_ops() {
    Diff::new(entry!(
        0x005f_7460,
        creature_notes_misc::actor_base_calc_level_thunk(Ptr) -> u32
    ))
    .family_with_doubles(&FORMS)
    .setup(|e, _| {
        let base = alloc_filled(e, 0x100);
        e.register_double(0x0047_ded0, |_, a| (a[0] & 0xffff).into_ret());
        vec![base + 0xd0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005f_7480,
        creature_notes_misc::actor_value_get_f64(Ptr, u32) -> f64
    ))
    .family(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0u32,
        42,
        (-17i32) as u32,
        123_456_789,
        (-987_654_321i32) as u32,
        i32::MIN as u32,
    ])])
    .setup(|e, case| {
        let val = case.word(0);
        let this = alloc_filled(e, 0x10);
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 8, 0x0077_4008);
        e.register_double(0x0077_4008, move |_, _| val.into_ret());
        vec![this, 7]
    })
    .run()
    .assert_same();

    const SET_FROM_F32_INPUTS: &[u32] = &[
        (-37.85f32).to_bits(),
        (-0.6f32).to_bits(),
        0.6f32.to_bits(),
        19.75f32.to_bits(),
        12_345.678f32.to_bits(),
    ];
    Diff::new(entry!(
        0x005f_74b0,
        creature_notes_misc::actor_value_set_from_f32(Ptr, u32, u32) -> u32
    ))
    .family(&FORMS)
    .family(&crt::CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(SET_FROM_F32_INPUTS)])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x10);
        let vt = e.mem.alloc(0x1b0);
        let log = alloc_filled(e, 8);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 0x194, 0x0077_4194);
        e.register_double(0x0077_4194, move |e, a| {
            e.mem.set_u32(log, a[1]);
            e.mem.set_u32(log + 4, a[2]);
            a[2].wrapping_add(a[1]).into_ret()
        });
        vec![this, 12, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005f_74e0,
        creature_notes_misc::actor_value_mod_i32(Ptr, u32, u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 17, (-29i32) as u32])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x120);
        let vt_outer = e.mem.alloc(0x1b0);
        let vt_inner = e.mem.alloc(0x20);
        let log = alloc_filled(e, 8);
        e.mem.set_u32(this, vt_outer);
        e.mem.set_u32(this + 0x100, vt_inner);
        e.mem.set_u32(vt_inner + 8, 0x0077_5008);
        e.mem.set_u32(vt_outer + 0x194, 0x0077_5194);
        e.register_double(0x0077_5008, |_, _| 55u32.into_ret());
        e.register_double(0x0077_5194, move |e, a| {
            e.mem.set_u32(log, a[1]);
            e.mem.set_u32(log + 4, a[2]);
            a[2].into_ret()
        });
        vec![this, 9, case.word(0)]
    })
    .run()
    .assert_same();

    const MOD_F32_DELTAS: &[u32] = &[
        0.1f32.to_bits(),
        (-17.35f32).to_bits(),
        1e-6f32.to_bits(),
        3.139_874_7f32.to_bits(),
        0x7f80_0001,
    ];
    Diff::new(entry!(
        0x005f_7520,
        creature_notes_misc::actor_value_mod_f32(Ptr, u32, u32) -> u32
    ))
    .family(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(MOD_F32_DELTAS)])
    .setup(|e, case| {
        let cur_f64 = match case.word(0) {
            0 => 1.0 / 3.0,
            1 => -23.718_75,
            _ => 10_000.123_456_789,
        };
        let this = alloc_filled(e, 0x120);
        let vt_outer = e.mem.alloc(0x1b0);
        let vt_inner = e.mem.alloc(0x20);
        let log = alloc_filled(e, 8);
        e.mem.set_u32(this, vt_outer);
        e.mem.set_u32(this + 0x100, vt_inner);
        e.mem.set_u32(vt_inner + 0xc, 0x0077_600c);
        e.mem.set_u32(vt_outer + 0x190, 0x0077_6190);
        e.register_double(0x0077_600c, move |_, _| cur_f64.into_ret());
        e.register_double(0x0077_6190, move |e, a| {
            e.mem.set_u32(log, a[1]);
            e.mem.set_u32(log + 4, a[2]);
            a[2].into_ret()
        });
        vec![this, 14, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005f_7570,
        creature_notes_misc::actor_value_owner_to_actor_base(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x100, 0x2000_0100, 0x5555_0140])])
    .setup(|_, case| vec![case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn tes_creature_helpers() {
    Diff::new(entry!(
        0x005f_75b0,
        creature_notes_misc::tes_creature_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x20);
        let log = alloc_filled(e, 8);
        e.register_double(0x005f_7900, move |e, a| {
            e.mem.set_u32(log, a[0]);
            Ret::default()
        });
        e.register_double(0x0040_1030, move |e, a| {
            e.mem.set_u32(log + 4, a[0]);
            Ret::default()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005f_8bb0,
        creature_notes_misc::set_word_14c(Ptr, u32)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 0xdead_beef])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x160);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005f_8bf0,
        creature_notes_misc::tes_creature_clone_3d(Ptr, Ptr) -> u32
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        let this = alloc_filled(e, 0x80);
        let reference = if mode == 1 { 0 } else { alloc_filled(e, 0x40) };
        let base_form = alloc_filled(e, 0x20);
        let vt_base = e.mem.alloc(0x190);
        e.mem.set_u32(base_form, vt_base);
        e.mem.set_u32(vt_base + 0x178, 0x0077_7178);
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, 0);
        }
        e.register_double(0x0047_cdb0, move |_, _| u32::from(mode != 3).into_ret());
        e.register_double(0x0056_afc0, move |_, _| u32::from(mode == 2).into_ret());
        let log = alloc_filled(e, 8);
        e.register_double(0x0047_ce10, move |e, a| {
            e.mem.set_u32(log, a[0]);
            e.mem.set_u32(log + 4, a[1]);
            e.mem.set_u32(a[1] + 0x20, base_form);
            Ret::default()
        });
        e.register_double(0x0077_7178, |_, _| 0x9001_0001u32.into_ret());
        e.register_double(0x0050_ee50, |_, _| 0x9002_0002u32.into_ret());
        vec![this, reference]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x005f_8c70,
        creature_notes_misc::tes_creature_register_models(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let non_empty = case.word(0) != 0;
        e.mem.map(0x011c_3000, 0x1000);
        let sink = alloc_filled(e, 0x20);
        e.mem.set_u32(0x011c_3b3c, sink);

        let this = alloc_filled(e, 0x140);
        let vt_model = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xdc, vt_model);
        e.mem.set_u32(vt_model + 0x14, 0x0077_8014);
        let skel = write_cstr(e, "meshes\\creatures\\gecko\\skeleton.nif");
        e.register_double(0x0077_8014, move |_, _| skel.into_ret());

        if non_empty {
            let s1_str = write_cstr(e, "body.nif");
            let s2_str = write_cstr(e, "head.nif");
            let item1 = alloc_filled(e, 4);
            let item2 = alloc_filled(e, 4);
            e.mem.set_u32(item1, s1_str);
            e.mem.set_u32(item2, s2_str);
            let node2 = alloc_filled(e, 8);
            e.mem.set_u32(node2, item2);
            e.mem.set_u32(node2 + 4, 0);
            e.mem.set_u32(this + 0x118, item1);
            e.mem.set_u32(this + 0x11c, node2);
        } else {
            e.mem.set_u32(this + 0x118, 0);
            e.mem.set_u32(this + 0x11c, 0);
        }

        let captured = alloc_filled(e, 0x200);
        let cap_off = alloc_filled(e, 4);
        e.mem.set_u32(cap_off, 0);
        e.register_double(0x0045_a5e0, move |e, a| {
            let mut dst = e.mem.u32(cap_off);
            let mut src = a[1];
            loop {
                let b = e.mem.u8(src);
                e.mem.set_u8(captured + dst, b);
                dst += 1;
                src += 1;
                if b == 0 {
                    break;
                }
            }
            e.mem.set_u32(cap_off, dst);
            Ret::default()
        });
        let reg_log = alloc_filled(e, 8);
        e.register_double(0x0050_fbf0, move |e, a| {
            e.mem.set_u32(reg_log, a[0]);
            e.mem.set_u32(reg_log + 4, a[1]);
            Ret::default()
        });
        vec![this, 0x3333_4444]
    })
    .run()
    .assert_same();
}
