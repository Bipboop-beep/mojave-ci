//! Differential tests for `unplaced-a-006`'s 48 form, topic, array and matrix helpers.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::forms::{unplaced_a_006, FORMS};
use engine_typed::havok::blend_controller::NiTLargeArray;
use engine_typed::interface::INTERFACE;
use engine_typed::magic::MAGIC;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;
use engine_typed::shader::layout::NiTArray;

#[path = "../unplaced_a_006/fixtures.rs"]
mod fixtures;
use fixtures::{alloc_sentinel, make_log, push_log};

#[path = "../unplaced_a_006/floats.rs"]
mod floats;
use floats::{FLOAT_BITS, ROUNDING_BY_THREAD};

const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
const EDITOR_ID_MAP_GLOBAL: u32 = 0x011c_54c8;
const NPC_REGISTRY_OBJECT: u32 = 0x011c_b764;
const TOPIC_COUNTS: u32 = 0x0119_a41c;
const TOPIC_ARRAYS: u32 = 0x0119_a43c;

const PLUS_FOUR: u32 = 0x0071_7e50;
const SET_FLOAT_134: u32 = 0x0050_7780;
const SET_WORD_14C: u32 = 0x005f_8bb0;
const NPC_CLEAN_UP: u32 = 0x0060_1750;
const TOPIC_QUEST_LIST: u32 = 0x005d_8a70;
const ENTRY_INFO: u32 = 0x0061_9f20;
const DATA_HANDLER_TOPICS: u32 = 0x0046_12e0;
const LIST_COUNT: u32 = 0x005a_e380;
const LARGE_ARRAY_SET_SIZE: u32 = 0x0086_4280;
const CLEAR_RESPONSES: u32 = 0x0061_cad0;
const LIST_PUT_BEFORE: u32 = 0x005a_e3d0;

const VT_BASE: u32 = 0x00fe_7000;

/// Registers the standard unconverted list/array helpers used by topic functions.
fn register_topic_list_helpers(e: &mut Engine) {
    e.register(PLUS_FOUR, |_, a| a[0].wrapping_add(4).into_ret());
    e.register(TOPIC_QUEST_LIST, |_, a| a[0].wrapping_add(0x30).into_ret());
    e.register(DATA_HANDLER_TOPICS, |_, a| {
        a[0].wrapping_add(0x10).into_ret()
    });
    e.register(ENTRY_INFO, |e, a| {
        let base = e.mem.u32(a[0] + 4 + 4);
        e.mem.u32(base + a[1] * 4).into_ret()
    });
}

fn build_list_nodes(e: &mut Engine, head: u32, items: &[u32]) {
    if items.is_empty() {
        e.mem.set_u32(head, 0);
        e.mem.set_u32(head + 4, 0);
        return;
    }
    let mut nodes = Vec::with_capacity(items.len());
    nodes.push(head);
    for _ in 1..items.len() {
        nodes.push(e.mem.alloc(8));
    }
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(nodes[i], item);
        let next = if i + 1 < nodes.len() {
            nodes[i + 1]
        } else {
            0
        };
        e.mem.set_u32(nodes[i] + 4, next);
    }
}

fn build_info_array(e: &mut Engine, infos: &[u32]) -> u32 {
    let arr = alloc_sentinel(e, 0x18);
    let buf = alloc_sentinel(e, (infos.len().max(1) as u32) * 4);
    for (i, &w) in infos.iter().enumerate() {
        e.mem.set_u32(buf + (i as u32) * 4, w);
    }
    e.mem.set_u32(arr + 4, buf);
    e.mem.set_u32(arr + 0xc, infos.len() as u32);
    arr
}

fn build_quest_entry(e: &mut Engine, quest: u32, infos: &[u32], extra_2c: u32) -> u32 {
    let entry = alloc_sentinel(e, 0x34);
    e.mem.set_u32(entry, quest);
    let buf = alloc_sentinel(e, (infos.len().max(1) as u32) * 4);
    for (i, &w) in infos.iter().enumerate() {
        e.mem.set_u32(buf + (i as u32) * 4, w);
    }
    e.mem.set_u32(entry + 8, buf);
    e.mem.set_u32(entry + 0x10, infos.len() as u32);
    e.mem.set_u32(entry + 0x2c, extra_2c);
    entry
}

fn setup_creature_vtable(e: &mut Engine, log: u32, v58: u32, v180: u32, v188: u32) -> u32 {
    let vt = alloc_sentinel(e, 0x200);
    let f58 = VT_BASE + 0x10;
    let f5c = VT_BASE + 0x14;
    let f180 = VT_BASE + 0x18;
    let f184 = VT_BASE + 0x1c;
    let f188 = VT_BASE + 0x20;
    let f18c = VT_BASE + 0x24;
    e.mem.set_u32(vt + 0x58, f58);
    e.mem.set_u32(vt + 0x5c, f5c);
    e.mem.set_u32(vt + 0x180, f180);
    e.mem.set_u32(vt + 0x184, f184);
    e.mem.set_u32(vt + 0x188, f188);
    e.mem.set_u32(vt + 0x18c, f18c);
    e.register_double(f58, move |e, a| {
        push_log(e, log, 0x58, a[0], v58);
        e.mem.u32(a[0] + 0x10).into_ret()
    });
    e.register_double(f5c, move |e, a| {
        push_log(e, log, 0x5c, a[0], a[1]);
        e.mem.set_u32(a[0] + 0x10, a[1]);
        Ret::default()
    });
    e.register_double(f180, move |e, a| {
        push_log(e, log, 0x180, a[0], v180);
        e.mem.u32(a[0] + 0x160).into_ret()
    });
    e.register_double(f184, move |e, a| {
        push_log(e, log, 0x184, a[0], a[1]);
        e.mem.set_u32(a[0] + 0x160, a[1]);
        Ret::default()
    });
    e.register_double(f188, move |e, a| {
        push_log(e, log, 0x188, a[0], v188);
        e.mem.u32(a[0] + 0x164).into_ret()
    });
    e.register_double(f18c, move |e, a| {
        push_log(e, log, 0x18c, a[0], a[1]);
        e.mem.set_u32(a[0] + 0x164, a[1]);
        Ret::default()
    });
    vt
}

#[test]
fn creature_copy_handles_cast_branches_sounds_and_floats() {
    Diff::new(entry!(0x005f_9820, unplaced_a_006::creature_copy(Ptr, u32)))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&CRT)
        .family(&MAGIC)
        .family(&CELL_REFS)
        .family(&AI)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(FLOAT_BITS)])
        .setup(|e, case| {
            let scenario = case.word(0);
            let fbits = case.word(1);
            let log = make_log(e);
            let vt = setup_creature_vtable(e, log, 0x1111, 0x2222, 0x3333);
            let this = alloc_sentinel(e, 0x180);
            let src = alloc_sentinel(e, 0x180);
            e.mem.set_u32(this, vt);
            e.mem.set_u32(this + 0x30, vt);
            e.mem.set_u32(src, vt);
            e.mem.set_u32(src + 0x30, vt);

            // Distinct values on source
            e.mem.set_u32(src + 0x34, 0x1234_5678);
            e.mem.set_u32(src + 0x40, 0xaaaa_1111); // v58 on src+0x30
            e.mem.set_u32(src + 0x12c, 0x0bad_f00d);
            e.mem.set_u8(src + 0x130, 0x5c);
            e.mem.set_u32(src + 0x134, fbits);
            e.mem.set_u32(src + 0x138, 0xbf99_999a); // -1.2f32
            e.mem.set_u32(src + 0x13c, 0x3f2a_aaab); // ~0.6667f32
            e.mem.set_u32(src + 0x14c, 0x4444_5555);
            e.mem.set_u32(src + 0x150, 0x6666_7777);
            e.mem.set_u32(src + 0x154, 0x8888_9999);
            e.mem.set_u32(src + 0x160, 0xbbbb_2222);
            e.mem.set_u32(src + 0x164, 0xcccc_3333);

            let old_sounds = alloc_sentinel(e, 0x10);
            let src_sounds = alloc_sentinel(e, 0x10);
            let new_sounds = alloc_sentinel(e, 0x10);
            e.mem
                .set_u32(this + 0x128, if scenario == 2 { old_sounds } else { 0 });

            e.register_double(0x00ec_43fb, move |e, a| {
                push_log(e, log, 0x43fb, a[0], a[3]);
                if scenario == 0 {
                    0u32.into_ret()
                } else {
                    a[0].into_ret()
                }
            });
            // Component copy doubles in FORMS
            const COMP_COPIES: &[u32] = &[
                0x0047_f190,
                0x0048_d630,
                0x0047_bdd0,
                0x0047_d220,
                0x0048_7240,
                0x0048_0000,
                0x0048_70f0,
                0x0048_9430,
                0x0048_9db0,
                0x0048_cce0,
                0x0048_1c80,
                0x0047_fb50,
                0x0047_86e0,
            ];
            for (i, &addr) in COMP_COPIES.iter().enumerate() {
                let tag = 0x100 + i as u32;
                e.register_double(addr, move |e, a| {
                    push_log(e, log, tag, a[0], a[1]);
                    Ret::default()
                });
            }
            e.register_double(0x005f_91d0, move |e, a| {
                push_log(e, log, 0x91d0, a[0], scenario);
                if a[0] == this {
                    if matches!(scenario, 1 | 2) {
                        old_sounds.into_ret()
                    } else {
                        0u32.into_ret()
                    }
                } else if matches!(scenario, 2 | 3) {
                    src_sounds.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(0x005f_7bf0, move |e, a| {
                push_log(e, log, 0x7bf0, a[0], a[1]);
                Ret::default()
            });
            e.register_double(0x005f_9210, move |e, a| {
                push_log(e, log, 0x9210, a[0], 0);
                new_sounds.into_ret()
            });
            e.register_double(0x005f_0640, move |e, a| {
                push_log(e, log, 0x0640, a[0], a[1]);
                Ret::default()
            });
            e.register_double(0x005f_9100, move |e, a| {
                push_log(e, log, 0x9100, a[0], 0);
                0x7777_8888u32.into_ret()
            });
            e.register_double(0x005f_9140, move |e, a| {
                push_log(e, log, 0x9140, a[0], a[1]);
                Ret::default()
            });
            e.register(PLUS_FOUR, |_, a| a[0].wrapping_add(4).into_ret());
            e.register_double(SET_FLOAT_134, move |e, a| {
                push_log(e, log, 0x7780, a[0], a[1]);
                e.mem.set_u32(a[0] + 0x134, a[1]);
                Ret::default()
            });
            e.register_double(SET_WORD_14C, move |e, a| {
                push_log(e, log, 0x8bb0, a[0], a[1]);
                e.mem.set_u32(a[0] + 0x14c, a[1]);
                Ret::default()
            });
            vec![this, src]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_byte_130_reads_field() {
    Diff::new(entry!(0x005f_9ad0, unplaced_a_006::creature_byte_130(Ptr) -> u8))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x00, 0x01, 0x5a, 0xff])])
        .setup(|e, case| {
            let this = alloc_sentinel(e, 0x140);
            e.mem.set_u8(this + 0x130, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_set_byte_130_writes_only_target_byte() {
    Diff::new(entry!(0x005f_9af0, unplaced_a_006::creature_set_byte_130(Ptr, u8)))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x00, 0x01, 0x7f, 0xff])])
        .setup(|e, case| {
            let this = alloc_sentinel(e, 0x140);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_set_float_138_quiets_snan_and_stores() {
    Diff::new(entry!(
        0x005f_9b10,
        unplaced_a_006::creature_set_float_138(Ptr, f32)
    ))
    .family(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(FLOAT_BITS)])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x140);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_word_14c_reads_field() {
    Diff::new(entry!(0x005f_9b30, unplaced_a_006::creature_word_14c(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x1234_5678, 0xffff_ffff])])
        .setup(|e, case| {
            let this = alloc_sentinel(e, 0x160);
            e.mem.set_u32(this + 0x14c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_member_12c_adds_offset() {
    Diff::new(entry!(0x005f_9b70, unplaced_a_006::creature_member_12c(Ptr) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x1000, 0x1234_5000, 0xffff_ff00])])
        .run()
        .assert_same();
}

#[test]
fn creature_compare_checks_every_field_and_float_branch() {
    Diff::new(entry!(
        0x005f_9b90,
        unplaced_a_006::creature_compare(Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&CRT)
    .family(&MAGIC)
    .family(&CELL_REFS)
    .family(&AI)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    ])])
    .setup(|e, case| {
        let s = case.word(0);
        let log = make_log(e);
        let vt = setup_creature_vtable(e, log, 1, 2, 3);
        let a = alloc_sentinel(e, 0x180);
        let b = alloc_sentinel(e, 0x180);
        for ptr in [a, b] {
            e.mem.set_u32(ptr, vt);
            e.mem.set_u32(ptr + 0x30, vt);
            e.mem.set_u32(ptr + 0x40, 0x1111_2222);
            e.mem.set_u32(ptr + 0x12c, 0x5566_7788);
            e.mem.set_u8(ptr + 0x130, 0x2a);
            e.mem.set_u32(ptr + 0x134, 0x3fb0_0000); // 1.375
            e.mem.set_u32(ptr + 0x138, 0xc028_0000); // -2.625
            e.mem.set_u32(ptr + 0x13c, 0x3ea0_0000); // 0.3125
            e.mem.set_u32(ptr + 0x14c, 0x9988_7766);
            e.mem.set_u32(ptr + 0x150, 0x4433_2211);
            e.mem.set_u32(ptr + 0x154, 0x1357_2468);
            e.mem.set_u32(ptr + 0x160, 0xaaaa_bbbb);
            e.mem.set_u32(ptr + 0x164, 0xcccc_dddd);
        }
        match s {
            2 => e.mem.set_u32(b + 0x12c, 0x5566_7789),
            3 => e.mem.set_u8(b + 0x130, 0x2b),
            4 => e.mem.set_u32(b + 0x134, 0x3fb0_0001),
            5 => {
                // NaN vs NaN must report different (unordered FUCOMPP)
                e.mem.set_u32(a + 0x134, 0x7fc0_0000);
                e.mem.set_u32(b + 0x134, 0x7fc0_0000);
            }
            6 => e.mem.set_u32(b + 0x13c, 0x3ea0_0001),
            7 => e.mem.set_u32(b + 0x138, 0xc028_0001),
            8 => e.mem.set_u32(b + 0x40, 0x1111_2223),
            9 => e.mem.set_u32(b + 0x164, 0xcccc_ddde),
            10 => e.mem.set_u32(b + 0x160, 0xaaaa_bbbc),
            11 => e.mem.set_u32(b + 0x154, 0x1357_2469),
            17 => e.mem.set_u32(b + 0x14c, 0x9988_7767),
            18 => e.mem.set_u32(b + 0x150, 0x4433_2212),
            19 => {
                // +0.0 vs -0.0 must compare equal
                e.mem.set_u32(a + 0x138, 0x0000_0000);
                e.mem.set_u32(b + 0x138, 0x8000_0000);
            }
            _ => {}
        }

        e.register_double(0x00ec_43fb, move |_, args| {
            if s == 0 {
                0u32.into_ret()
            } else {
                args[0].into_ret()
            }
        });
        e.register_double(0x0048_5270, move |_, _| {
            u32::from(s == 1).into_ret()
        });
        e.register_double(0x0046_1580, move |_, _| {
            u32::from(matches!(s, 12..=15 | 20)).into_ret()
        });
        e.register_double(0x005f_91d0, move |_, args| {
            let is_a = args[0] == a;
            match s {
                12 => if is_a { 0x5000 } else { 0 }.into_ret(),
                13 | 15 => if is_a { 0x5000 } else { 0x6000 }.into_ret(),
                14 => if is_a { 0 } else { 0x6000 }.into_ret(),
                _ => 0u32.into_ret(),
            }
        });
        e.register_double(0x005f_06f0, move |_, _| {
            u32::from(s == 13).into_ret()
        });
        e.register_double(0x005f_9100, move |_, args| {
            if s == 16 && args[0] == b {
                0x2222u32.into_ret()
            } else {
                0x1111u32.into_ret()
            }
        });
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn set_word_14_writes_field() {
    Diff::new(entry!(0x0060_0ab0, unplaced_a_006::set_word_14(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0xdead_beef, 0xffff_ffff])])
        .setup(|e, case| {
            let this = alloc_sentinel(e, 0x20);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_array_destruct_sets_vtable_and_frees_base() {
    Diff::new(entry!(
        0x0060_0b90,
        unplaced_a_006::idle_array_destruct(Ptr<NiTArray>)
    ))
    .family(&FORMS)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x14);
        let buf = if case.word(0) == 0 {
            0
        } else {
            alloc_sentinel(e, 0x10)
        };
        e.mem.set_u32(this + 4, buf);
        e.register_double(0x004e_de70, move |e, a| {
            push_log(e, log, 0xde70, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_array_compact_packs_shrinks_and_handles_empty() {
    Diff::new(entry!(
        0x0060_0bc0,
        unplaced_a_006::idle_array_compact(Ptr<NiTArray>)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x14);
        let old = alloc_sentinel(e, 0x20);
        let fresh = alloc_sentinel(e, 0x20);
        match case.word(0) {
            0 => {
                // used == size: early return
                e.mem.set_u32(this + 4, old);
                e.mem.set_u16(this + 8, 4);
                e.mem.set_u16(this + 0xa, 2);
                e.mem.set_u16(this + 0xc, 2);
            }
            1 => {
                // used == 0, size == 3: frees old, sets m_pBase = 0
                e.mem.set_u32(this + 4, old);
                e.mem.set_u16(this + 8, 4);
                e.mem.set_u16(this + 0xa, 3);
                e.mem.set_u16(this + 0xc, 0);
            }
            _ => {
                // interspersed nulls and non-nulls
                let items = [0x1001u32, 0, 0, 0x2002, 0x3003, 0];
                for (i, &w) in items.iter().enumerate() {
                    e.mem.set_u32(old + (i as u32) * 4, w);
                }
                e.mem.set_u32(this + 4, old);
                e.mem.set_u16(this + 8, 6);
                e.mem.set_u16(this + 0xa, 6);
                e.mem.set_u16(this + 0xc, 3);
            }
        }
        e.register_double(0x0096_afc0, move |e, a| {
            push_log(e, log, 0xafc0, a[0], 0);
            fresh.into_ret()
        });
        e.register_double(0x004e_de70, move |e, a| {
            push_log(e, log, 0xde70, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

fn setup_tesnpc_destruct_env(e: &mut Engine, flag4: bool) -> u32 {
    let log = make_log(e);
    let this = alloc_sentinel(e, 0x220);
    e.map(NPC_REGISTRY_OBJECT, 0x20);
    e.register_double(NPC_CLEAN_UP, move |e, a| {
        push_log(e, log, 0x1750, a[0], 0);
        Ret::default()
    });
    e.register_double(0x0046_1580, move |e, a| {
        push_log(e, log, 0x1580, a[0], a[1]);
        u32::from(flag4).into_ret()
    });
    e.register_double(0x0060_b9b0, move |e, a| {
        push_log(e, log, 0xb9b0, a[0], 0);
        Ret::default()
    });
    e.register_double(0x005f_77b0, move |e, a| {
        push_log(e, log, 0x77b0, a[0], 0);
        Ret::default()
    });
    e.register_double(0x0090_5330, move |e, a| {
        push_log(e, log, 0x5330, a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    e.register_double(0x0046_ffb0, move |e, a| {
        push_log(e, log, 0xffb0, a[0], 0);
        Ret::default()
    });
    e.register_double(0x0045_cec0, move |e, a| {
        push_log(e, log, 0xcec0, a[0], 0);
        Ret::default()
    });
    e.register_double(0x00ec_5fce, move |e, a| {
        push_log(e, log, 0x5fce, a[0], a[1]);
        push_log(e, log, 0x5fcf, a[2], a[3]);
        Ret::default()
    });
    e.register_double(0x0040_1030, move |e, a| {
        push_log(e, log, 0x1030, a[0], 0);
        Ret::default()
    });
    this
}

#[test]
fn tesnpc_deleting_destruct_respects_delete_bit() {
    Diff::new(entry!(
        0x0060_1370,
        unplaced_a_006::tesnpc_deleting_destruct(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&AI)
    .family_with_doubles(&CRT)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW_F)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = setup_tesnpc_destruct_env(e, case.word(0) & 2 != 0);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tesnpc_facegen_array_destruct_forwards_to_0060b9b0() {
    Diff::new(entry!(
        0x0060_13a0,
        unplaced_a_006::tesnpc_facegen_array_destruct(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x20);
        e.register_double(0x0060_b9b0, move |e, a| {
            push_log(e, log, 0xb9b0, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tesnpc_destruct_body_writes_vtables_and_tears_down_members() {
    Diff::new(entry!(
        0x0060_13c0,
        unplaced_a_006::tesnpc_destruct_body(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&AI)
    .family_with_doubles(&CRT)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW_F)
    .family_with_doubles(&SCENE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = setup_tesnpc_destruct_env(e, case.word(0) != 0);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn member_at_1dc_adds_offset() {
    Diff::new(entry!(0x0060_2170, unplaced_a_006::member_at_1dc(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x1000, 0x1234_5000, 0xffff_ff00])])
        .run()
        .assert_same();
}

#[test]
fn topic_info_word_20_reads_u16() {
    Diff::new(entry!(0x0061_9a70, unplaced_a_006::topic_info_word_20(Ptr) -> u16))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x7fff, 0xbeef])])
        .setup(|e, case| {
            let this = alloc_sentinel(e, 0x30);
            e.mem.set_u16(this + 0x20, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

fn make_topic_info(e: &mut Engine, vt: u32, flag_25: u8, said_22: u8, fg_word: u8) -> u32 {
    let info = alloc_sentinel(e, 0x50);
    e.mem.set_u32(info, vt);
    e.mem.set_u8(info + 0x22, said_22);
    e.mem.set_u8(info + 0x25, flag_25);
    e.mem.set_u8(info + 0x28, fg_word);
    info
}

#[test]
fn topic_reset_quest_infos_clears_matching_entries_only() {
    Diff::new(entry!(
        0x0061_9a90,
        unplaced_a_006::topic_reset_quest_infos(Ptr, u32)
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&MAGIC)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        register_topic_list_helpers(e);
        let vt = alloc_sentinel(e, 0x60);
        let f4c = VT_BASE + 0x4c;
        e.mem.set_u32(vt + 0x4c, f4c);
        e.register_double(f4c, move |e, a| {
            push_log(e, log, 0x4c, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0061_9b40, |e, a| u32::from(e.mem.u8(a[0] + 0x28)).into_ret());

        let topic = alloc_sentinel(e, 0x48);
        let quest = 0x9001u32;
        let i_qual = make_topic_info(e, vt, 0x04, 1, 1);
        let i_no_bit = make_topic_info(e, vt, 0x00, 1, 1);
        let i_no_fg = make_topic_info(e, vt, 0x04, 1, 0);
        let entry = match case.word(0) {
            0 => build_quest_entry(e, 0x9999, &[i_qual], 0),
            1 => build_quest_entry(e, quest, &[], 0),
            _ => build_quest_entry(e, quest, &[0, i_no_bit, i_no_fg, i_qual], 0),
        };
        build_list_nodes(e, topic + 0x30, &[entry]);
        vec![topic, quest]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_info_flag_bit_2_tests_bit() {
    Diff::new(entry!(
        0x0061_9b20,
        unplaced_a_006::topic_info_flag_bit_2(Ptr) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x00, 0x04, 0xfb, 0xff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u8(this + 0x25, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_all_topics_for_quest_walks_data_handler_list() {
    Diff::new(entry!(
        0x0061_9b60,
        unplaced_a_006::reset_all_topics_for_quest(u32)
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&MAGIC)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        register_topic_list_helpers(e);
        let vt = alloc_sentinel(e, 0x60);
        let f4c = VT_BASE + 0x4c;
        e.mem.set_u32(vt + 0x4c, f4c);
        e.register_double(f4c, move |e, a| {
            push_log(e, log, 0x4c, a[0], a[1]);
            Ret::default()
        });
        e.register(0x0061_9b40, |e, a| u32::from(e.mem.u8(a[0] + 0x28)).into_ret());

        let handler = alloc_sentinel(e, 0x30);
        e.map(DATA_HANDLER_GLOBAL, 4);
        e.set_global(DATA_HANDLER_GLOBAL, handler);
        let quest = if case.word(0) == 0 { 0 } else { 0x4444 };
        if case.word(0) == 1 {
            build_list_nodes(e, handler + 0x10, &[]);
        } else {
            let t1 = alloc_sentinel(e, 0x48);
            let t2 = alloc_sentinel(e, 0x48);
            let info1 = make_topic_info(e, vt, 0x04, 1, 1);
            let info2 = make_topic_info(e, vt, 0x04, 1, 1);
            let e1 = build_quest_entry(e, 0x4444, &[info1], 0);
            let e2 = build_quest_entry(e, 0x4444, &[info2], 0);
            build_list_nodes(e, t1 + 0x30, &[e1]);
            build_list_nodes(e, t2 + 0x30, &[e2]);
            build_list_nodes(e, handler + 0x10, &[t1, t2]);
        }
        vec![quest]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_has_quest_entry_handles_empty_flag_and_match() {
    Diff::new(entry!(
        0x0061_9bc0,
        unplaced_a_006::topic_has_quest_entry(Ptr, u32, u8) -> bool
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        register_topic_list_helpers(e);
        let topic = alloc_sentinel(e, 0x48);
        let quest = if case.word(0) == 0 { 0 } else { 0x7001 };
        match case.word(0) {
            1 => build_list_nodes(e, topic + 0x30, &[]),
            2 => {
                let other = build_quest_entry(e, 0x7002, &[0x1111], 0);
                build_list_nodes(e, topic + 0x30, &[other]);
            }
            3 => {
                // Matching quest with 0 infos -> depends on flag!
                let other = build_quest_entry(e, 0x7002, &[0x1111], 0);
                let empty = build_quest_entry(e, 0x7001, &[], 0);
                build_list_nodes(e, topic + 0x30, &[other, empty]);
            }
            _ => {
                let other = build_quest_entry(e, 0x7002, &[], 0);
                let full = build_quest_entry(e, 0x7001, &[0x1111, 0x2222], 0);
                build_list_nodes(e, topic + 0x30, &[other, full]);
            }
        }
        vec![topic, quest, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_find_entry_for_info_scans_entries_and_arrays() {
    Diff::new(entry!(
        0x0061_9c50,
        unplaced_a_006::topic_find_entry_for_info(Ptr, u32) -> u32
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        register_topic_list_helpers(e);
        let topic = alloc_sentinel(e, 0x48);
        let target = 0x3333u32;
        match case.word(0) {
            0 => build_list_nodes(e, topic + 0x30, &[]),
            1 => {
                let e1 = build_quest_entry(e, 0x100, &[0x1111], 0);
                let e2 = build_quest_entry(e, 0x200, &[0x2222, target], 0);
                build_list_nodes(e, topic + 0x30, &[e1, e2]);
            }
            2 => {
                let e1 = build_quest_entry(e, 0x100, &[0x1111, 0x2222], 0);
                build_list_nodes(e, topic + 0x30, &[e1]);
            }
            _ => {
                let e1 = build_quest_entry(e, 0x100, &[], 0);
                let e2 = build_quest_entry(e, 0x200, &[target], 0);
                build_list_nodes(e, topic + 0x30, &[e1, 0, e2]);
            }
        }
        vec![topic, target]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_find_quest_for_info_handles_null_redirect_and_scan() {
    Diff::new(entry!(
        0x0061_9d00,
        unplaced_a_006::topic_find_quest_for_info(Ptr, u32) -> u32
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        register_topic_list_helpers(e);
        let topic = alloc_sentinel(e, 0x48);
        let redirected = alloc_sentinel(e, 0x48);
        e.mem.set_u8(topic + 0x25, if case.word(0) == 1 { 1 } else { 0 });
        e.mem.set_u8(redirected + 0x25, 0);

        let e1 = build_quest_entry(e, 0xaa01, &[0x1111], 0);
        let e2 = build_quest_entry(e, 0xaa02, &[0x2222, 0x5555], 0);
        let er = build_quest_entry(e, 0xbb99, &[0x5555], 0);
        let empty = build_quest_entry(e, 0xaa03, &[], 0);
        if case.word(0) == 3 {
            build_list_nodes(e, topic + 0x30, &[empty, e1, e2, 0]);
        } else {
            build_list_nodes(e, topic + 0x30, &[e1, e2]);
        }
        build_list_nodes(e, redirected + 0x30, &[er]);

        e.register_double(0x0061_a2d0, move |_, a| {
            if a[0] == 1 && a[1] == 5 {
                redirected.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let info = match case.word(0) {
            0 => 0,
            3 => 0x9999,
            _ => 0x5555,
        };
        vec![topic, info]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_flag_bit_0_tests_bit() {
    Diff::new(entry!(
        0x0061_9df0,
        unplaced_a_006::topic_flag_bit_0(Ptr) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x00, 0x01, 0xfe, 0xff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u8(this + 0x25, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_quest_infos_matches_quest_and_null_guard() {
    Diff::new(entry!(
        0x0061_9f70,
        unplaced_a_006::topic_quest_infos(Ptr, u32) -> u32
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        register_topic_list_helpers(e);
        let topic = alloc_sentinel(e, 0x48);
        let e_other = build_quest_entry(e, 0x2222, &[0x1], 0);
        let e_null_busy = build_quest_entry(e, 0, &[0x2], 0x55);
        let e_null_free = build_quest_entry(e, 0, &[0x3], 0);
        let e_match = build_quest_entry(e, 0x3333, &[0x4], 0x77);
        match case.word(0) {
            0 => {
                build_list_nodes(e, topic + 0x30, &[]);
                vec![topic, 0x3333]
            }
            1 => {
                build_list_nodes(e, topic + 0x30, &[e_other, e_match]);
                vec![topic, 0x3333]
            }
            2 => {
                build_list_nodes(e, topic + 0x30, &[e_other]);
                vec![topic, 0x3333]
            }
            3 => {
                // quest == 0 skips entry with +0x2c != 0, returns entry with +0x2c == 0
                build_list_nodes(e, topic + 0x30, &[e_other, e_null_busy, e_null_free]);
                vec![topic, 0]
            }
            _ => {
                // quest == 0 with only busy entry returns 0
                build_list_nodes(e, topic + 0x30, &[e_null_busy]);
                vec![topic, 0]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn topic_index_infos_writes_low_indices_and_skips_nulls() {
    Diff::new(entry!(0x0061_9fe0, unplaced_a_006::topic_index_infos(Ptr)))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| match case.word(0) {
            0 => vec![0],
            1 => vec![build_info_array(e, &[])],
            _ => {
                let i0 = alloc_sentinel(e, 0x30);
                let i2 = alloc_sentinel(e, 0x30);
                let i3 = alloc_sentinel(e, 0x30);
                vec![build_info_array(e, &[i0, 0, i2, i3])]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn create_default_topics_populates_tables_and_honors_jg_seam() {
    Diff::new(entry!(0x0061_a040, unplaced_a_006::create_default_topics()))
        .family_with_doubles(&FORMS)
        .family_with_doubles(&CRT)
        .family_with_doubles(&SCENE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .expect_stops(|case| case.word(0) == 3)
        .setup(|e, case| {
            let scenario = case.word(0);
            let log = make_log(e);
            e.map(TOPIC_COUNTS, 8 * 4);
            e.map(TOPIC_ARRAYS, 8 * 4);
            e.map(DATA_HANDLER_GLOBAL, 4);
            e.map(EDITOR_ID_MAP_GLOBAL, 4);
            let handler = alloc_sentinel(e, 0x20);
            let edid_map = alloc_sentinel(e, 0x20);
            e.set_global(DATA_HANDLER_GLOBAL, handler);
            e.set_global(EDITOR_ID_MAP_GLOBAL, edid_map);

            let vt = alloc_sentinel(e, 0x140);
            let f128 = VT_BASE + 0x80;
            let f134 = VT_BASE + 0x84;
            e.mem.set_u32(vt + 0x128, f128);
            e.mem.set_u32(vt + 0x134, f134);
            // The kind-zero array may move at any callback. Give each
            // replacement a distinct editor ID and a fresh topic receiver.
            let relocate = move |e: &mut Engine, tag: u32| {
                if scenario != 4 {
                    return;
                }
                let replacement = alloc_sentinel(e, 0x18);
                let topic = alloc_sentinel(e, 0x48);
                e.mem.set_u32(topic, vt);
                e.mem.set_u32(replacement + 0xc, topic);
                e.mem.set_u32(replacement + 0x14, tag);
                e.set_global(TOPIC_ARRAYS, replacement);
            };
            e.register_double(f128, move |e, a| {
                push_log(e, log, 0x128, a[0], a[1]);
                relocate(e, 0x128);
                Ret::default()
            });
            e.register_double(f134, move |e, a| {
                push_log(e, log, 0x134, a[0], a[1]);
                relocate(e, 0x134);
                Ret::default()
            });

            // Kind 0: 2 entries (first already populated, second null)
            // Kind 3: 1 entry (null)
            // Other kinds: 0 entries
            for k in 0..8u32 {
                e.mem.set_u32(TOPIC_COUNTS + k * 4, 0);
                e.mem.set_u32(TOPIC_ARRAYS + k * 4, 0);
            }
            let tbl0 = alloc_sentinel(e, 2 * 0xc);
            e.mem.set_u32(tbl0, 0x9999_0001); // already filled -> skipped
            e.mem.set_u32(tbl0 + 4, 0x101);
            e.mem.set_u32(tbl0 + 8, 0x201);
            e.mem.set_u32(tbl0 + 0xc, 0); // null -> created
            e.mem.set_u32(tbl0 + 0x10, 0x102);
            e.mem.set_u32(tbl0 + 0x14, 0x202);
            e.mem.set_u32(TOPIC_COUNTS, 2);
            e.mem.set_u32(TOPIC_ARRAYS, tbl0);

            let tbl3 = alloc_sentinel(e, 0xc);
            e.mem.set_u32(tbl3, 0);
            e.mem.set_u32(tbl3 + 4, 0x303);
            e.mem.set_u32(tbl3 + 8, 0x403);
            e.mem.set_u32(TOPIC_COUNTS + 3 * 4, 1);
            e.mem.set_u32(TOPIC_ARRAYS + 3 * 4, tbl3);

            e.register_double(0x0040_4eb0, move |e, a| {
                push_log(e, log, 0x4eb0, a[1], a[4]);
                Ret::default()
            });
            e.register_double(0x0040_4ee0, move |e, _| {
                push_log(e, log, 0x4ee0, 0, 0);
                Ret::default()
            });
            e.register_double(0x0040_1000, move |e, a| {
                if scenario == 3 {
                    return 0u32.into_ret();
                }
                let blk = alloc_sentinel(e, a[0].max(0x48));
                e.mem.set_u32(blk, vt);
                blk.into_ret()
            });
            e.register_double(0x0061_8580, move |e, a| {
                push_log(e, log, 0x8580, a[0], a[1]);
                e.mem.set_u32(a[0], vt);
                a[0].into_ret()
            });
            e.register_double(0x0046_4f30, move |e, a| {
                relocate(e, 0x4f30);
                a[0].wrapping_add(0x1000).into_ret()
            });
            e.register_double(0x0048_9100, move |e, a| {
                push_log(e, log, 0x9100, a[0], a[1]);
                relocate(e, 0x9100);
                Ret::default()
            });
            e.register_double(0x0046_1780, move |e, a| {
                push_log(e, log, 0x1780, a[0], a[1]);
                relocate(e, 0x1780);
                Ret::default()
            });
            e.register_double(0x0047_0200, move |e, a| {
                push_log(e, log, 0x0200, a[1], a[2]);
                Ret::default()
            });

            if scenario == 1 {
                e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0061_a243), |_, _| {
                    Some(1)
                });
            } else if scenario == 2 {
                e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0061_a243), |_, _| None);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_default_topics_nulls_only_topic_slots_across_eight_kinds() {
    Diff::new(entry!(0x0061_a270, unplaced_a_006::clear_default_topics()))
        .family(&FORMS)
        .setup(|e, _| {
            e.map(TOPIC_COUNTS, 8 * 4);
            e.map(TOPIC_ARRAYS, 8 * 4);
            let counts = [0u32, 1, 2, 0, 3, 1, 0, 2];
            for (k, &count) in counts.iter().enumerate() {
                e.mem.set_u32(TOPIC_COUNTS + (k as u32) * 4, count);
                if count > 0 {
                    let tbl = alloc_sentinel(e, count * 0xc);
                    for i in 0..count {
                        e.mem.set_u32(tbl + i * 0xc, 0x8000_0000 + (k as u32) * 0x10 + i);
                        e.mem.set_u32(tbl + i * 0xc + 4, 0x1111_0000 + i);
                        e.mem.set_u32(tbl + i * 0xc + 8, 0x2222_0000 + i);
                    }
                    e.mem.set_u32(TOPIC_ARRAYS + (k as u32) * 4, tbl);
                } else {
                    e.mem.set_u32(TOPIC_ARRAYS + (k as u32) * 4, 0);
                }
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn time64_wrapper_forwards_to_crt_time64() {
    Diff::new(entry!(
        0x0061_b9d0,
        unplaced_a_006::time64_wrapper(Ptr) -> u64
    ))
    .family(&FORMS)
    .family_with_doubles(&CRT)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let out = if case.word(0) == 0 {
            0
        } else {
            alloc_sentinel(e, 8)
        };
        e.register(0x00ec_adda, |e, a| {
            let lo = 0x1234_5678u32;
            let hi = 0x0000_0001u32;
            if a[0] != 0 {
                e.mem.set_u32(a[0], lo);
                e.mem.set_u32(a[0] + 4, hi);
            }
            Ret {
                eax: lo,
                edx: hi,
                ..Ret::default()
            }
        });
        vec![out]
    })
    .run()
    .assert_same();
}

fn setup_topic_sort_env(e: &mut Engine, log: u32) -> u32 {
    register_topic_list_helpers(e);
    let vt = alloc_sentinel(e, 0xa0);
    let f88 = VT_BASE + 0x88;
    e.mem.set_u32(vt + 0x88, f88);
    e.register_double(f88, move |e, a| {
        push_log(e, log, 0x88, a[0], 0);
        Ret::default()
    });
    e.register(LIST_COUNT, |e, a| {
        let mut n = 0u32;
        let mut cur = a[0];
        while cur != 0 && e.mem.u32(cur) != 0 {
            n += 1;
            cur = e.mem.u32(cur + 4);
        }
        n.into_ret()
    });
    vt
}

#[test]
fn sort_topics_for_quest_filters_and_sorts_list() {
    Diff::new(entry!(
        0x0061_ba10,
        unplaced_a_006::sort_topics_for_quest(u32) -> bool
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .family(&INTERFACE)
    .family(&SCRIPTS)
    .family(&MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        let vt = setup_topic_sort_env(e, log);
        let handler = alloc_sentinel(e, 0x30);
        e.map(DATA_HANDLER_GLOBAL, 4);
        e.set_global(DATA_HANDLER_GLOBAL, handler);

        let q1 = alloc_sentinel(e, 0x40);
        let q2 = alloc_sentinel(e, 0x40);
        e.mem.set_u8(q1 + 0x3d, 5);
        e.mem.set_u8(q2 + 0x3d, 20);

        let t1 = alloc_sentinel(e, 0x48);
        let t2 = alloc_sentinel(e, 0x48);
        e.mem.set_u32(t1, vt);
        e.mem.set_u32(t2, vt);
        let e1a = build_quest_entry(e, q1, &[0x1], 0);
        let e1b = build_quest_entry(e, q2, &[0x2], 0);
        let e2a = build_quest_entry(e, q2, &[0x3], 0);
        build_list_nodes(e, t1 + 0x30, &[e1a, e1b]);
        build_list_nodes(e, t2 + 0x30, &[e2a]);

        match case.word(0) {
            0 => {
                build_list_nodes(e, handler + 0x10, &[]);
                vec![0]
            }
            1 => {
                build_list_nodes(e, handler + 0x10, &[t1, t2]);
                vec![0]
            }
            _ => {
                build_list_nodes(e, handler + 0x10, &[t1, t2]);
                vec![q1]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn topic_sort_quest_entries_sorts_descending_with_null_quest() {
    Diff::new(entry!(
        0x0061_ba90,
        unplaced_a_006::topic_sort_quest_entries(Ptr) -> bool
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .family(&INTERFACE)
    .family(&SCRIPTS)
    .family(&MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        let vt = setup_topic_sort_env(e, log);
        let topic = alloc_sentinel(e, 0x48);
        e.mem.set_u32(topic, vt);
        match case.word(0) {
            0 => build_list_nodes(e, topic + 0x30, &[]),
            1 => {
                let q = alloc_sentinel(e, 0x40);
                e.mem.set_u8(q + 0x3d, 7);
                let e1 = build_quest_entry(e, q, &[], 0);
                build_list_nodes(e, topic + 0x30, &[e1]);
            }
            _ => {
                let qa = alloc_sentinel(e, 0x40);
                let qb = alloc_sentinel(e, 0x40);
                let qc = alloc_sentinel(e, 0x40);
                e.mem.set_u8(qa + 0x3d, 10);
                e.mem.set_u8(qb + 0x3d, 50);
                e.mem.set_u8(qc + 0x3d, 25);
                let ea = build_quest_entry(e, qa, &[], 0);
                let enull = build_quest_entry(e, 0, &[], 0);
                let eb = build_quest_entry(e, qb, &[], 0);
                let ec = build_quest_entry(e, qc, &[], 0);
                build_list_nodes(e, topic + 0x30, &[ea, enull, eb, ec]);
            }
        }
        vec![topic]
    })
    .run()
    .assert_same();
}

#[test]
fn form_kind_is_46_member_tests_byte() {
    Diff::new(entry!(
        0x0061_bbd0,
        unplaced_a_006::form_kind_is_46_member(Ptr, u8) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x1000]), Input::Of(&[0x00, 0x45, 0x46, 0x47, 0xff])])
    .run()
    .assert_same();
}

#[test]
fn form_kind_is_46_tests_byte() {
    Diff::new(entry!(
        0x0061_bbf0,
        unplaced_a_006::form_kind_is_46(u8) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x00, 0x45, 0x46, 0x47, 0xff])])
    .run()
    .assert_same();
}

fn build_large_array(e: &mut Engine, items: &[u32], max_size: u32, grow_by: u32) -> u32 {
    let arr = alloc_sentinel(e, 0x18);
    let cap = max_size.max(items.len() as u32).max(1);
    let buf = alloc_sentinel(e, cap * 4);
    let mut esize = 0u32;
    for (i, &w) in items.iter().enumerate() {
        e.mem.set_u32(buf + (i as u32) * 4, w);
        if w != 0 {
            esize += 1;
        }
    }
    e.mem.set_u32(arr + 4, buf);
    e.mem.set_u32(arr + 8, max_size);
    e.mem.set_u32(arr + 0xc, items.len() as u32);
    e.mem.set_u32(arr + 0x10, esize);
    e.mem.set_u32(arr + 0x14, grow_by);
    arr
}

#[test]
fn large_array_insert_handles_grow_set_at_grow_and_shift() {
    Diff::new(entry!(
        0x0061_bc10,
        unplaced_a_006::large_array_insert(Ptr<NiTLargeArray>, u32, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&CRT)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let log = make_log(e);
        let arr = match case.word(0) {
            0 => build_large_array(e, &[0x10, 0x20], 4, 2),
            1 => build_large_array(e, &[0x10, 0x20, 0x30], 5, 2),
            2 => build_large_array(e, &[0x10, 0x20], 2, 3),
            _ => build_large_array(e, &[0, 0x10, 0, 0x20], 4, 2),
        };
        let index = match case.word(0) {
            0 => 5, // index > size -> SetAtGrow
            1 => 1, // mid insert, fits without grow
            2 => 0, // front insert, triggers LARGE_ARRAY_SET_SIZE
            _ => 1, // compacts holes first, then grows and inserts
        };
        e.register_double(0x0096_afc0, |e, a| {
            alloc_sentinel(e, a[0].max(1) * 4).into_ret()
        });
        e.register_double(0x004e_de70, move |e, a| {
            push_log(e, log, 0xde70, a[0], 0);
            Ret::default()
        });
        e.register_double(0x0086_4240, move |e, a| {
            push_log(e, log, 0x4240, a[1], e.mem.u32(a[2]));
            Ret::default()
        });
        e.register_double(LARGE_ARRAY_SET_SIZE, move |e, a| {
            let new_max = a[1];
            let old_base = e.mem.u32(a[0] + 4);
            let old_size = e.mem.u32(a[0] + 0xc);
            let fresh = alloc_sentinel(e, new_max.max(1) * 4);
            for i in 0..old_size.min(new_max) {
                let w = e.mem.u32(old_base + i * 4);
                e.mem.set_u32(fresh + i * 4, w);
            }
            e.mem.set_u32(a[0] + 4, fresh);
            e.mem.set_u32(a[0] + 8, new_max);
            push_log(e, log, 0x4280, a[0], new_max);
            Ret::default()
        });
        vec![arr, index, 0x9999]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_clear_text_runs_noop_and_assigns_empty_string() {
    Diff::new(entry!(0x0061_bcd0, unplaced_a_006::topic_clear_text(Ptr)))
        .family(&FORMS)
        .family_with_doubles(&DISPATCH)
        .setup(|e, _| {
            let log = make_log(e);
            let this = alloc_sentinel(e, 0x20);
            e.register_double(0x0048_3710, move |e, a| {
                push_log(e, log, 0x3710, a[0], 0);
                Ret::default()
            });
            e.register_double(0x0061_9010, move |e, a| {
                push_log(e, log, 0x9010, a[0], a[1]);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn large_array_destruct_restores_vtable_and_frees_base() {
    Diff::new(entry!(
        0x0061_bcf0,
        unplaced_a_006::large_array_destruct(Ptr<NiTLargeArray>)
    ))
    .family(&FORMS)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x18);
        let base = if case.word(0) == 0 {
            0
        } else {
            alloc_sentinel(e, 0x10)
        };
        e.mem.set_u32(this + 4, base);
        e.register_double(0x004e_de70, move |e, a| {
            push_log(e, log, 0xde70, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn large_array_set_at_covers_all_size_and_esize_transitions() {
    Diff::new(entry!(
        0x0061_bd20,
        unplaced_a_006::large_array_set_at(Ptr<NiTLargeArray>, u32, Ptr)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let arr = build_large_array(e, &[0, 0x1111, 0x2222], 6, 2);
        let elem = alloc_sentinel(e, 4);
        let (idx, val) = match case.word(0) {
            0 => (1, 0),      // in bounds: non-0 -> 0 (esize--)
            1 => (0, 0),      // in bounds: 0 -> 0 (unchanged)
            2 => (0, 0x3333), // in bounds: 0 -> non-0 (esize++)
            3 => (2, 0x4444), // in bounds: non-0 -> non-0 (unchanged)
            4 => (4, 0),      // out of bounds: 0 (size = 5, esize unchanged)
            _ => (4, 0x5555), // out of bounds: non-0 (size = 5, esize++)
        };
        e.mem.set_u32(elem, val);
        vec![arr, idx, elem]
    })
    .run()
    .assert_same();
}

#[test]
fn large_array_compact_packs_reallocates_and_handles_empty() {
    Diff::new(entry!(
        0x0061_bdc0,
        unplaced_a_006::large_array_compact(Ptr<NiTLargeArray>)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let log = make_log(e);
        let fresh = alloc_sentinel(e, 0x20);
        let arr = match case.word(0) {
            0 => build_large_array(e, &[0x11, 0x22], 4, 2),
            1 => build_large_array(e, &[0, 0, 0], 4, 2),
            _ => build_large_array(e, &[0xaa, 0, 0, 0xbb, 0xcc, 0], 6, 2),
        };
        e.register_double(0x0096_afc0, move |e, a| {
            push_log(e, log, 0xafc0, a[0], 0);
            fresh.into_ret()
        });
        e.register_double(0x004e_de70, move |e, a| {
            push_log(e, log, 0xde70, a[0], 0);
            Ret::default()
        });
        vec![arr]
    })
    .run()
    .assert_same();
}

#[test]
fn info_link_array_destruct_writes_vtable_and_clears() {
    Diff::new(entry!(
        0x0061_bf50,
        unplaced_a_006::info_link_array_destruct(Ptr)
    ))
    .family(&FORMS)
    .family_with_doubles(&DISPATCH)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x18);
        e.register_double(0x0084_54f0, move |e, a| {
            push_log(e, log, 0x54f0, a[0], a[1]);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn large_array_deleting_destruct_respects_delete_bit() {
    Diff::new(entry!(
        0x0061_c090,
        unplaced_a_006::large_array_deleting_destruct(Ptr, u32) -> Ptr
    ))
    .family(&FORMS)
    .family_with_doubles(&DRAW_F)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x18);
        let buffer = alloc_sentinel(e, 8);
        e.mem.set_u32(this + 4, buffer);
        e.register_double(0x004e_de70, move |e, a| {
            push_log(e, log, 0xde70, a[0], 0);
            Ret::default()
        });
        e.register_double(0x0040_1030, move |e, a| {
            push_log(e, log, 0x1030, a[0], 0);
            Ret::default()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn large_primitive_array_deleting_destruct_respects_delete_bit() {
    Diff::new(entry!(
        0x0061_c0c0,
        unplaced_a_006::large_primitive_array_deleting_destruct(Ptr, u32) -> Ptr
    ))
    .family(&FORMS)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&DRAW_F)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x18);
        e.register_double(0x0061_8940, move |e, a| {
            push_log(e, log, 0x8940, a[0], 0);
            Ret::default()
        });
        e.register_double(0x0040_1030, move |e, a| {
            push_log(e, log, 0x1030, a[0], 0);
            Ret::default()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_info_mark_said_respects_flag_bit_4() {
    Diff::new(entry!(0x0061_f220, unplaced_a_006::topic_info_mark_said(Ptr)))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x00, 0x0f, 0x10, 0xff])])
        .setup(|e, case| {
            let log = make_log(e);
            let vt = alloc_sentinel(e, 0x60);
            let f48 = VT_BASE + 0x48;
            e.mem.set_u32(vt + 0x48, f48);
            e.register_double(f48, move |e, a| {
                push_log(e, log, 0x48, a[0], a[1]);
                Ret::default()
            });
            let this = alloc_sentinel(e, 0x30);
            e.mem.set_u32(this, vt);
            e.mem.set_u8(this + 0x25, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn topic_info_flag_bit_4_tests_bit() {
    Diff::new(entry!(
        0x0061_f260,
        unplaced_a_006::topic_info_flag_bit_4(Ptr) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x00, 0x10, 0xef, 0xff])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u8(this + 0x25, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_info_clear_said_once_zeroes_byte_and_calls_vtable_4c() {
    Diff::new(entry!(
        0x0061_f280,
        unplaced_a_006::topic_info_clear_said_once(Ptr)
    ))
    .family(&FORMS)
    .setup(|e, _| {
        let log = make_log(e);
        let vt = alloc_sentinel(e, 0x60);
        let f4c = VT_BASE + 0x4c;
        e.mem.set_u32(vt + 0x4c, f4c);
        e.register_double(f4c, move |e, a| {
            push_log(e, log, 0x4c, a[0], a[1]);
            Ret::default()
        });
        let this = alloc_sentinel(e, 0x30);
        e.mem.set_u32(this, vt);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_info_difficulty_threshold_reads_all_five_settings_and_default() {
    Diff::new(entry!(
        0x0061_f2b0,
        unplaced_a_006::topic_info_difficulty_threshold(Ptr) -> u32
    ))
    .family(&FORMS)
    .family(&MULTIBOUND)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0xffff_ffff])])
    .setup(|e, case| {
        let globals = [
            (0x011c_c06cu32, 15u32),
            (0x011c_c03c, 35),
            (0x011c_c058, 55),
            (0x011c_c024, 75),
            (0x011c_bf54, 95),
        ];
        for (addr, val) in globals {
            e.map(addr, 8);
            e.mem.set_u32(addr + 4, val);
        }
        let this = alloc_sentinel(e, 0x50);
        e.mem.set_u32(this + 0x44, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn topic_info_set_word_20_writes_u16() {
    Diff::new(entry!(
        0x0061_f340,
        unplaced_a_006::topic_info_set_word_20(Ptr, u16)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 0x7fff, 0xbeef])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn list_insert_ordered_covers_empty_dup_before_tail_and_guards() {
    Diff::new(entry!(
        0x0061_f360,
        unplaced_a_006::list_insert_ordered(u32, Ptr)
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .family_with_doubles(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let log = make_log(e);
        e.register_double(LIST_PUT_BEFORE, move |e, a| {
            let value = e.mem.u32(a[1]);
            push_log(e, log, 0xe3d0, a[0], value);
            if e.mem.u32(a[0]) != 0 {
                let next = alloc_sentinel(e, 8);
                e.mem.set_u32(next, e.mem.u32(a[0]));
                e.mem.set_u32(next + 4, e.mem.u32(a[0] + 4));
                e.mem.set_u32(a[0] + 4, next);
            }
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        e.register_double(0x0090_5820, move |e, a| {
            let value = e.mem.u32(a[1]);
            push_log(e, log, 0x5820, a[0], value);
            let tail = alloc_sentinel(e, 8);
            e.mem.set_u32(tail, value);
            e.mem.set_u32(tail + 4, 0);
            e.mem.set_u32(a[0] + 4, tail);
            Ret::default()
        });
        let list = alloc_sentinel(e, 8);
        match case.word(0) {
            0 => vec![0, list],        // value == 0
            1 => vec![0x50, 0],        // list == 0
            2 => {
                // empty list -> LIST_PUT_BEFORE at head
                build_list_nodes(e, list, &[]);
                vec![0x50, list]
            }
            3 => {
                // duplicate -> no-op
                build_list_nodes(e, list, &[0x90, 0x50, 0x10]);
                vec![0x50, list]
            }
            4 => {
                // insert before smaller element -> LIST_PUT_BEFORE at mid node
                build_list_nodes(e, list, &[0x90, 0x40, 0x10]);
                vec![0x60, list]
            }
            5 => {
                // smallest -> append at tail via 00905820
                build_list_nodes(e, list, &[0x90, 0x40]);
                vec![0x05, list]
            }
            6 => {
                // Reach an empty node after a non-empty prefix.
                build_list_nodes(e, list, &[0x90, 0]);
                vec![0x05, list]
            }
            _ => {
                // high-bit unsigned value (> 0x8000_0000) beats 0x7fff_ffff
                build_list_nodes(e, list, &[0x7fff_ffff, 0x10]);
                vec![0x8000_0001, list]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn u32_less_compares_unsigned() {
    Diff::new(entry!(0x0061_f420, unplaced_a_006::u32_less(u32, u32) -> bool))
        .family(&FORMS)
        .inputs(&[
            Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, u32::MAX]),
            Input::Of(&[0, 1, 0x7fff_ffff, 0x8000_0000, u32::MAX]),
        ])
        .run()
        .assert_same();
}

#[test]
fn topic_info_clear_responses_forwards_this() {
    Diff::new(entry!(
        0x0061_f440,
        unplaced_a_006::topic_info_clear_responses(Ptr)
    ))
    .family(&FORMS)
    .setup(|e, _| {
        let log = make_log(e);
        let this = alloc_sentinel(e, 0x10);
        e.register_double(CLEAR_RESPONSES, move |e, a| {
            push_log(e, log, 0xcad0, a[0], 0);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn matrix3_set_entry_stores_quieted_float_at_row_col() {
    Diff::new(entry!(
        0x0064_2660,
        unplaced_a_006::matrix3_set_entry(Ptr, u32, u32, f32)
    ))
    .family(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(FLOAT_BITS),
    ])
    .setup(|e, case| {
        let m = alloc_sentinel(e, 0x24);
        vec![m, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}
