//! Differential tests for `facegen::unplaced_a_009` (batch `unplaced-a-009`, 62 functions).

use std::cell::RefCell;
use std::rc::Rc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::animation::ANIMATION;
use engine_typed::archives::ARCHIVES;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::env::ENV;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::facegen::{unplaced_a_009, FACEGEN};
use engine_typed::forms::FORMS;
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::magic::MAGIC;
use engine_typed::nimain::NIMAIN;
use engine_typed::pathing::PATHING;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;
use engine_typed::setup::SETUP;
use engine_typed::shader::SHADER;
use engine_typed::sky::SKY;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    e.mem.write(p, &vec![0x6b; size as usize]);
    p
}

/// Maps `.rdata` and global pages shared across FaceGen tests.
fn map_facegen_globals(e: &mut Engine) {
    e.map(0x0101_1000, 0x2000); // 01011584, 01012070
    e.map(0x0101_6000, 0x2000); // 01016248, 01016b78, 010173f0 (STRING_NPOS)
    e.map(0x0101_9000, 0x2000); // 01019710, 01019f08
    e.map(0x0101_d000, 0x2000); // 0101d7fc, 0101e2bc, 0101e568, 0101e570
    e.map(0x0104_a000, 0x2000); // 0104aab0, 0104aac0, 0104aad0, 0104b3b4
    e.map(0x0106_5000, 0x1000); // 010656a4, 01065720, 010657e4, 010657f8, 01065804, 0106582c, 01065b00, 01065c8c
    e.map(0x011d_5000, 0x1000); // 011d5744, 011d59dc, 011d59e8, 011d5adc, 011d5b50
    e.map(0x011c_3000, 0x1000); // 011c3b3c (loaded file map)
    e.map(0x011d_e000, 0x1000); // 011dea10
    e.map(0x011f_4000, 0x1000); // 011f426c
    e.map(0x011f_9000, 0x1000); // 011f9510

    e.mem.set_cstr(0x0101_1584, b"");
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_u32(0x0101_6b78, 0xbfc9_0fdb); // -pi/2
    e.mem.set_u32(0x0101_73f0, 0xffff_ffff); // std::string::npos
    e.mem.set_cstr(0x0101_9710, b"Meshes\\%s");
    e.mem.set_cstr(0x0101_9f08, b"%s");
    e.mem.set_cstr(0x0101_d7fc, b"Textures\\");
    e.mem.set_u32(0x0101_e2bc, 0x3dcc_cccd); // 0.1
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f32(0x0101_e570, 4.0);
    e.mem.set_cstr(0x0104_aab0, b"FaceGenEyeRight");
    e.mem.set_cstr(0x0104_aac0, b"FaceGenEyeLeft");
    e.mem.set_cstr(0x0104_aad0, b"FaceGenHair");
    e.mem.set_cstr(0x0104_b3b4, b"FaceGenFace");
    e.mem.set_cstr(0x0106_56a4, b".egm");
    e.mem.set_cstr(0x0106_57e4, b"FaceGenAccessory");
    e.mem.set_cstr(0x0106_57f8, b"Textures\\%s");
    e.mem
        .set_cstr(0x0106_5804, b"Textures\\Eyes\\EyeDefault.dds");
    e.mem.set_cstr(0x0106_582c, b"_sk");
    e.mem.set_cstr(0x0106_5c8c, b"FMD");
    e.mem.set_f32(0x011f_426c, 0.125);
    e.mem.set_f32(0x011f_4270, -0.375);
    e.mem.set_f32(0x011f_4274, 0.625);
}

// ---------------------------------------------------------------------------
// Group 1: BSFaceGenAnimationData (8 functions)
// ---------------------------------------------------------------------------

#[test]
fn anim_data_construct_rtti_class_name_and_setters() {
    // 00649680
    Diff::new(entry!(
        0x0064_9680,
        unplaced_a_009::anim_data_construct(Ptr) -> Ptr
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&AI)
    .family_with_doubles(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x1234_5678, 0])])
    .setup(|e, case| {
        map_facegen_globals(e);
        e.set_global::<u32>(0x011d_5744, case.word(0));
        e.register(0x00a7_b440, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            a[0].into_ret()
        });
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x0040_1030, |_, _| Ret::default());
        e.register(0x0048_f200, |e, a| {
            e.mem.set_u32(a[0], 0);
            a[0].into_ret()
        });
        e.register(0x0096_a2d0, |e, a| {
            e.mem.set_u32(a[0], 0xaaaa_bbbb);
            a[0].into_ret()
        });
        let this = alloc_sentinel(e, 0x1c0);
        vec![this]
    })
    .run()
    .assert_same();

    // 006499c0
    Diff::new(entry!(0x0064_99c0, unplaced_a_009::anim_data_rtti(Ptr) -> u32))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0, 0x4000])])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();

    // 006499d0
    Diff::new(entry!(0x0064_99d0, unplaced_a_009::anim_data_class_name() -> u32))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0, 0x1122_3344])])
        .setup(|e, case| {
            map_facegen_globals(e);
            e.set_global::<u32>(0x011d_5744, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    // 00649a50
    Diff::new(entry!(
        0x0064_9a50,
        unplaced_a_009::set_array_float_element(Ptr, u32, u32)
    ))
    .family(&FACEGEN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 3, 7]),
        Input::Of(
            &const {
                [
                    1.375f32.to_bits(),
                    (-0.625f32).to_bits(),
                    0x7f80_0001, // sNaN
                ]
            },
        ),
    ])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x14);
        let arr = alloc_sentinel(e, 0x40);
        e.mem.set_u32(this + 0xc, arr);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();

    // 00649a20 (limit 15, +0x10), 00649a70 (limit 17, +0x94), 00649ae0 (limit 16, +0xc8), 00649b50 (limit 1, +0xfc)
    let animation_setup = |offset: u32| {
        move |e: &mut Engine, case: &Case| {
            let this = alloc_sentinel(e, 0x120);
            // A signed negative index passes the upper bound. Reserve the
            // preceding element so that writing index -1 stays in the fixture.
            let arr = alloc_sentinel(e, 0x84) + 4;
            e.mem.set_u32(this + offset + 0xc, arr);
            vec![this, case.word(0), case.word(1)]
        }
    };
    Diff::new(entry!(
        0x0064_9a20,
        unplaced_a_009::anim_data_set_expression(Ptr, i32, u32)
    ))
    .family(&FACEGEN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[u32::MAX, 0, 14, 15]),
        Input::Of(&const { [2.375f32.to_bits(), 0x7f80_0001] }),
    ])
    .setup(animation_setup(0x10))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9a70,
        unplaced_a_009::anim_data_set_modifier(Ptr, i32, u32)
    ))
    .family(&FACEGEN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[u32::MAX, 0, 16, 17]),
        Input::Of(&const { [2.375f32.to_bits(), 0x7f80_0001] }),
    ])
    .setup(animation_setup(0x94))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9ae0,
        unplaced_a_009::anim_data_set_phoneme(Ptr, i32, u32)
    ))
    .family(&FACEGEN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[u32::MAX, 0, 15, 16]),
        Input::Of(&const { [2.375f32.to_bits(), 0x7f80_0001] }),
    ])
    .setup(animation_setup(0xc8))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9b50,
        unplaced_a_009::anim_data_set_custom(Ptr, i32, u32)
    ))
    .family(&FACEGEN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[u32::MAX, 0, 1]),
        Input::Of(&const { [2.375f32.to_bits(), 0x7f80_0001] }),
    ])
    .setup(animation_setup(0xfc))
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Group 2: Model map lookup, holders, cleanup & trim (9 functions)
// ---------------------------------------------------------------------------

#[test]
fn model_map_lookup_holders_and_kill_by_name() {
    // 006502f0
    Diff::new(entry!(
        0x0065_02f0,
        unplaced_a_009::model_map_lookup(Ptr, u32, Ptr, Ptr) -> bool
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&AI)
    .family_with_doubles(&CELL_REFS)
    .goes_by_address(&[0x0082_f1f0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_facegen_globals(e);
        let found = case.word(0) != 0;
        let this = alloc_sentinel(e, 0x20);
        let entry = alloc_sentinel(e, 0x10);
        let model = alloc_sentinel(e, 0x10);
        e.mem.set_u32(model + 8, 0x7777_8888);
        e.mem.set_u32(entry + 8, model);
        let pointer = alloc_sentinel(e, 4);
        e.mem.set_u32(pointer, 0);
        let target = alloc_sentinel(e, 4);
        for addr in [0x0045_38e0, 0x0082_f1f0, 0x0045_cec0] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0063_3c90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register_double(0x006c_62d0, move |e, a| {
            if found {
                e.mem.set_u32(a[2], entry);
            }
            u32::from(found).into_ret()
        });
        e.register(0x006e_5cc0, |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], v);
            a[0].into_ret()
        });
        e.register(0x0044_b300, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        vec![this, 0x1234, pointer, target]
    })
    .run()
    .assert_same();

    // 006505d0 & 00650600
    let holder_setup = |offset: u32| {
        move |e: &mut Engine, case: &Case| {
            let this = alloc_sentinel(e, 0x14);
            let holder = if case.word(0) != 0 {
                let h = alloc_sentinel(e, 8);
                e.mem.set_u32(h, 0x55aa_1234);
                h
            } else {
                0
            };
            e.mem.set_u32(this + offset, holder);
            vec![this]
        }
    };
    Diff::new(entry!(0x0065_05d0, unplaced_a_009::holder_at_8_get(Ptr) -> u32))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(holder_setup(0x8))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_0600, unplaced_a_009::holder_at_c_get(Ptr) -> u32))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(holder_setup(0xc))
        .run()
        .assert_same();

    // 00650780 (null, empty, direct hit, fallback .egm hit, missing no-dot)
    Diff::new(entry!(
        0x0065_0780,
        unplaced_a_009::model_map_kill_texture_by_name(Ptr, Ptr) -> bool
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&CRT)
    .goes_by_address(&[0x0082_f1f0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        map_facegen_globals(e);
        let mode = case.word(0);
        let this = alloc_sentinel(e, 0x20);
        let entry = alloc_sentinel(e, 0x10);
        let model = alloc_sentinel(e, 0x10);
        e.mem.set_u32(entry + 8, model);
        e.mem.set_u32(model + 0xc, 0);
        for addr in [0x0045_38e0, 0x0082_f1f0, 0x0045_cec0] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0063_3c90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        let target_name: &'static [u8] = if mode == 2 { b"head.nif" } else { b"head.egm" };
        e.register_double(0x006c_62d0, move |e, a| {
            let hit = e.mem.cstr(a[1]) == target_name;
            if hit {
                e.mem.set_u32(a[2], entry);
            }
            u32::from(hit).into_ret()
        });
        e.register(0x0040_6d30, |e, a| {
            let t = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &t);
            0u32.into_ret()
        });
        e.register(0x0040_ab30, |e, a| {
            let t = e.mem.cstr(a[0]);
            match t.iter().rposition(|&c| u32::from(c) == a[1]) {
                Some(i) => (a[0] + i as u32).into_ret(),
                None => 0u32.into_ret(),
            }
        });
        e.register(0x0040_6d50, |e, a| {
            let mut t = e.mem.cstr(a[0]);
            t.extend(e.mem.cstr(a[2]));
            e.mem.set_cstr(a[0], &t);
            0u32.into_ret()
        });
        let name = match mode {
            0 => 0,
            1 => {
                let p = e.mem.alloc(4);
                e.mem.set_u8(p, 0);
                p
            }
            2 | 3 => {
                let p = e.mem.alloc(0x10);
                e.mem.set_cstr(p, b"head.nif");
                p
            }
            _ => {
                let p = e.mem.alloc(0x10);
                e.mem.set_cstr(p, b"head");
                p
            }
        };
        vec![this, name]
    })
    .run()
    .assert_same();
}

/// Allocates a real `BSFaceGenModel` with optional EGM (`+8 -> +8`) and EGT (`+0xc -> +8`) morph
/// data so native `egm_size`, `egt_size`, `unload_egm_data`, and `unload_egt_data` run directly.
fn make_facegen_model(e: &mut Engine, egm_morphs: u32, egt_records: u32, in_use: bool) -> u32 {
    let model = alloc_sentinel(e, 0x14);
    e.mem.set_u32(model + 4, 2); // refcount
    let mesh = alloc_sentinel(e, 0x28);
    e.mem.set_u32(mesh + 0x20, u32::from(in_use));
    if egm_morphs > 0 {
        let egm = e.mem.alloc(0x34);
        e.mem.write(egm, &[0u8; 0x34]);
        let buf = e.mem.alloc(egm_morphs * 0x1c);
        e.mem.write(buf, &vec![0u8; (egm_morphs * 0x1c) as usize]);
        // First vector at egm + 4: begin at +0xc, end at +0x10.
        e.mem.set_u32(egm + 4 + 0xc, buf);
        e.mem.set_u32(egm + 4 + 0x10, buf + egm_morphs * 0x1c);
        e.mem.set_u32(mesh + 8, egm);
    } else {
        e.mem.set_u32(mesh + 8, 0);
    }
    let tex = alloc_sentinel(e, 0x10);
    if egt_records > 0 {
        let egt = e.mem.alloc(0x34);
        e.mem.write(egt, &[0u8; 0x34]);
        let buf = e.mem.alloc(egt_records * 0x58);
        e.mem.write(buf, &vec![0u8; (egt_records * 0x58) as usize]);
        e.mem.set_u32(egt + 4 + 0xc, buf);
        e.mem.set_u32(egt + 4 + 0x10, buf + egt_records * 0x58);
        e.mem.set_u32(tex + 8, egt);
    } else {
        e.mem.set_u32(tex + 8, 0);
    }
    e.mem.set_u32(model + 8, mesh);
    e.mem.set_u32(model + 0xc, tex);
    model
}

/// Helper: registers a repeatable multi-entry map walk over `(key, model_ptr, stamp)` rows.
fn setup_map_walk(e: &mut Engine, rows: &[(u32, u32, u32)]) -> Vec<u32> {
    map_facegen_globals(e);
    let mut entries = Vec::new();
    let mut items = Vec::new();
    for &(key, model, stamp) in rows {
        let entry = alloc_sentinel(e, 0x14);
        e.mem.set_u32(entry + 8, model);
        e.mem.set_u32(entry + 0xc, stamp);
        entries.push(entry);
        items.push((key, entry));
    }
    let state = Rc::new(RefCell::new((items, 0usize)));
    let done = state.clone();
    e.register_double(0x0082_f1f0, move |_, _| {
        let walk = done.borrow();
        assert_eq!(walk.1, walk.0.len(), "GetNext calls before unlocking");
        Ret::default()
    });
    let first = state.clone();
    e.register_double(0x004b_9ba0, move |_, _| {
        let mut s = first.borrow_mut();
        s.1 = 0;
        u32::from(!s.0.is_empty()).into_ret()
    });
    e.register_double(0x0055_9120, move |e, a| {
        let mut s = state.borrow_mut();
        let (k, ent) = s.0[s.1];
        s.1 += 1;
        e.mem.set_u32(a[2], k);
        e.mem.set_u32(a[3], ent);
        e.mem.set_u32(a[1], u32::from(s.1 < s.0.len()));
        Ret::default()
    });
    for addr in [0x0045_38e0, 0x0045_cec0, 0x0040_1030, 0x00ec_5fce] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0044_a170, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0xc));
        a[1].into_ret()
    });
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    entries
}

#[test]
fn model_map_budget_total_cleanup_trim_and_evict() {
    // 00650910
    Diff::new(entry!(
        0x0065_0910,
        unplaced_a_009::model_map_budget_limit(Ptr, u32) -> u32
    ))
    .family(&FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x24);
        e.mem.set_u32(this + 0x18, 0x1111_0000);
        e.mem.set_u32(this + 0x1c, 0x2222_0000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    // 00650930 (kind 0, 1, 2 across 3 real models)
    Diff::new(entry!(
        0x0065_0930,
        unplaced_a_009::model_map_total_size(Ptr, u32) -> u32
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&PATHING)
    .goes_by_address(&[0x0082_f1f0])
    .ignore_calls(&[
        0x0065_7c00,
        0x0065_7c20,
        0x0065_7bc0,
        0x0065_cea0,
        0x0065_cec0,
        0x0065_cc50,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let m1 = make_facegen_model(e, 1, 1, false);
        let m2 = make_facegen_model(e, 2, 2, false);
        let m3 = make_facegen_model(e, 0, 1, false);
        setup_map_walk(e, &[(1, m1, 10), (2, m2, 20), (3, m3, 30)]);
        let this = alloc_sentinel(e, 0x24);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    // 00650a30 (wait=1 with refusal, wait=0 try_lock succeeds no refusal, wait=0 try_lock fails)
    Diff::new(entry!(
        0x0065_0a30,
        unplaced_a_009::model_map_cleanup(Ptr, u8)
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&AI)
    .goes_by_address(&[0x0082_f1f0, 0x0044_b130, 0x0040_1030, 0x0044_a170])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let mode = case.word(0);
        let m1 = make_facegen_model(e, 1, 1, false);
        let m2 = make_facegen_model(e, 1, 1, false);
        let m3 = make_facegen_model(e, 1, 1, mode == 0);
        e.mem.set_u32(m1 + 4, 1); // refcount 1 -> removed
        setup_map_walk(e, &[(7, m1, 1), (8, m2, 2), (9, m3, 3)]);
        e.register_double(0x0044_b130, move |_, _| u32::from(mode == 1).into_ret());
        e.register(0x0040_5430, |_, _| 1u32.into_ret());
        let this = alloc_sentinel(e, 0x24);
        e.mem.set_u8(this + 0x20, 1);
        vec![this, u32::from(mode == 0)]
    })
    .run()
    .assert_same();

    // 00650ba0 (with model having size 0 for kind 0 and >0 for kind 1, and without model)
    Diff::new(entry!(
        0x0065_0ba0,
        unplaced_a_009::model_map_trim(Ptr, u32)
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&AI)
    .family_with_doubles(&GAME_UPDATE)
    .goes_by_address(&[0x0082_f1f0, 0x0040_1030, 0x0044_a170])
    .ignore_calls(&[
        0x0065_7c00,
        0x0065_7c20,
        0x0065_7bc0,
        0x0065_cea0,
        0x0065_cec0,
        0x0065_cc50,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        // When the oldest mesh is still in use, the total cannot decrease.
        let m1 = make_facegen_model(e, 1, 0, case.word(0) == 2); // egm_size = 0x4c
        let m2 = make_facegen_model(e, 1, 0, false); // egm_size = 0x4c
        setup_map_walk(e, &[(1, m1, 10), (2, m2, 30)]);
        e.register(0x0045_7fe0, |_, _| 100u32.into_ret());
        e.register(0x0082_2510, |e, a| (e.mem.u32(a[0]) == a[1]).into_ret());
        e.register(0x006e_5cc0, |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], v);
            a[0].into_ret()
        });
        let this = alloc_sentinel(e, 0x24);
        e.mem.set_u32(this + 0x18, 0x60); // 0x4c + 0x4c = 0x98 > 0x60 -> evicts m1 -> 0x4c <= 0x60
        e.mem.set_u32(this + 0x1c, 0x1000);
        let model = if case.word(0) == 1 {
            let m = alloc_sentinel(e, 0x10);
            let inner = make_facegen_model(e, 0, 1, false);
            e.mem.set_u32(m + 8, inner);
            m
        } else {
            0
        };
        vec![this, model]
    })
    .run()
    .assert_same();

    // 00650cb0 (kind 0, kind 1, kind 2 over 4 entries including skipped model & zero-size entry)
    Diff::new(entry!(
        0x0065_0cb0,
        unplaced_a_009::model_map_evict_oldest(Ptr, u32, u32)
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&AI)
    .family_with_doubles(&GAME_UPDATE)
    .goes_by_address(&[0x0082_f1f0, 0x0040_1030, 0x0044_a170])
    .ignore_calls(&[
        0x0065_7c00,
        0x0065_7c20,
        0x0065_7bc0,
        0x0065_cea0,
        0x0065_cec0,
        0x0065_cc50,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let m1 = make_facegen_model(e, 1, 1, false);
        let m2 = make_facegen_model(e, 1, 1, false);
        let m3 = make_facegen_model(e, 0, 0, false); // zero-size entry
        let m4 = make_facegen_model(e, 1, 1, false);
        let entries = setup_map_walk(e, &[(1, m1, 50), (2, m2, 10), (3, m3, 5), (4, m4, 1)]);
        let skipped = entries[3];
        e.register(0x0045_7fe0, |_, _| 100u32.into_ret());
        e.register(0x0082_2510, |e, a| (e.mem.u32(a[0]) == a[1]).into_ret());
        e.register(0x006e_5cc0, |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], v);
            a[0].into_ret()
        });
        let this = alloc_sentinel(e, 0x24);
        vec![this, case.word(0), skipped]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Group 3: FaceGen LOD swap & shader holder helper (2 functions)
// ---------------------------------------------------------------------------

#[test]
fn replace_property_holder_and_swap_face_lod() {
    // 00654640
    Diff::new(entry!(
        0x0065_4640,
        unplaced_a_009::replace_property_holder(Ptr, u32)
    ))
    .family(&FACEGEN)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 0x7777])])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x40);
        e.register(0x0063_3c90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(0x0057_c5d0, |e, a| {
            let v = e.mem.u32(a[2]);
            e.mem.set_u32(a[1], v);
            a[1].into_ret()
        });
        e.register(0x0045_cec0, |_, _| Ret::default());
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    // 00653e50 (kind 0 full swap, kind 1 full swap, kind 2 missing nif, archive miss, clone fail)
    Diff::new(entry!(0x0065_3e50, unplaced_a_009::swap_face_lod(u32, u32)))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&EXTRA_DATA)
        .family_with_doubles(&MAGIC)
        .family_with_doubles(&ANIMATION)
        .family_with_doubles(&ARCHIVES)
        .family_with_doubles(&NIMAIN)
        .family_with_doubles(&CELL_REFS)
        .family_with_doubles(&PATHING)
        .family_with_doubles(&AI)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&SETUP)
        .family_with_doubles(&FORMS)
        .family_with_doubles(&SCENE)
        .family_with_doubles(&CRT)
        .family(&SKY)
        .goes_by_address(&[0x0082_f1f0, 0x0045_7b80])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_facegen_globals(e);
            e.map(0x0119_b000, 0x1000);
            let no_hat = e.mem.alloc(8);
            e.mem.set_cstr(no_hat, b"NoHat");
            let hat = e.mem.alloc(8);
            e.mem.set_cstr(hat, b"Hat");
            e.mem.set_u32(0x0119_b734, no_hat);
            e.mem.set_u32(0x0119_b738, hat);
            e.mem.set_cstr(0x0106_5778, b"%s.egm");
            e.mem.set_cstr(0x0106_5780, b"%s%s.egm");
            e.mem.set_cstr(0x0106_578c, b"%s.nif");
            e.mem.set_cstr(0x0106_5794, b"%s.tri");
            e.mem.set_cstr(0x0106_579c, b"%s%s.tri");
            e.mem.set_cstr(0x0106_57a8, b"%s.egt");
            e.mem.set_cstr(0x0106_57d8, b"%s_50.NIF");
            let mode = case.word(0);

            // Manager singleton with zeroed coordinates and null model map
            let mgr = e.mem.alloc(0x11b0);
            e.mem.write(mgr, &vec![0u8; 0x11b0]);
            e.set_global::<u32>(0x011d_59e8, mgr);

            // Real model with mesh_data (+8) -> name (+0), model_geom (+4), empty egm (+8)
            let name_buf = e.mem.alloc(0x20);
            match mode {
                0 => e.mem.set_cstr(name_buf, b"head_50.nif"),
                2 => e.mem.set_cstr(name_buf, b"head"),
                _ => e.mem.set_cstr(name_buf, b"head.nif"),
            }
            let model_geom = alloc_sentinel(e, 0xc0);
            let geom_data = e.mem.alloc(0x40);
            e.mem.write(geom_data, &[0u8; 0x40]);
            let mut gvt = vec![0u32; 0x40];
            gvt[0xe4 / 4] = 0x0154_00e4;
            e.put_vtable(0x0154_0000, &gvt);
            e.register(0x0154_00e4, |_, _| Ret::default());
            e.mem.set_u32(model_geom, 0x0154_0000);
            e.mem.set_u32(model_geom + 0xb8, geom_data);

            let egm = e.mem.alloc(0x34);
            e.mem.write(egm, &[0u8; 0x34]);
            let mesh_data = e.mem.alloc(0x24);
            e.mem.write(mesh_data, &[0u8; 0x24]);
            e.mem.set_u32(mesh_data, name_buf);
            e.mem.set_u32(mesh_data + 4, model_geom);
            e.mem.set_u32(mesh_data + 8, egm);
            let fg_model = e.mem.alloc(0x14);
            e.mem.write(fg_model, &[0u8; 0x14]);
            e.mem.set_u32(fg_model + 8, mesh_data);

            // Extra data holder for 006530e0 (slot 0x94 returns fg_model)
            let mut xvt = vec![0u32; 0x28];
            xvt[0x94 / 4] = 0x0153_0094;
            e.put_vtable(0x0153_0000, &xvt);
            e.register_double(0x0153_0094, move |_, _| fg_model.into_ret());
            let xobj = alloc_sentinel(e, 0x10);
            e.mem.set_u32(xobj, 0x0153_0000);
            e.register_double(0x0060_7310, move |_, _| xobj.into_ret());

            let prop_obj = alloc_sentinel(e, 0xe0);
            e.mem.set_u32(prop_obj + 0xd0, 0x7100);

            for addr in [
                0x0041_3f40,
                0x0043_b1b0,
                0x00ec_782f,
                0x00ec_5fce,
                0x0040_37d0,
                0x0045_cec0,
                0x00af_d270,
                0x0043_8170,
                0x0043_81b0,
                0x00a5_b950,
                0x0043_c490,
                0x0044_0460,
                0x006a_9540,
                0x0043_fa80,
                0x0044_0490,
                0x00b5_7e30,
                0x004a_d0c0,
                0x004a_d1d0,
                0x00a5_d2c0,
                0x0053_9f20,
                0x0043_9410,
                0x0040_30b0,
                0x0087_4460,
                0x004a_8090,
                0x0053_4550,
                0x0046_0140,
                0x00a5_a040,
                0x0065_46c0,
                0x0057_c5d0,
                0x0060_b340,
                0x004b_c480,
                0x0040_4eb0,
                0x0040_4ee0,
                0x0045_38e0,
                0x0082_f1f0,
                0x0045_7b80,
                0x00a6_73d0,
                0x00a5_bca0,
            ] {
                e.register(addr, |_, _| 0x7000u32.into_ret());
            }
            e.register_double(0x00a5_9d30, move |_, _| prop_obj.into_ret());
            e.register_double(0x0065_1b50, move |_, _| mgr.into_ret());
            e.register_double(0x0054_95f0, move |_, _| {
                if mode == 4 { 0u32 } else { geom_data }.into_ret()
            });
            e.register_double(0x00a5_d680, move |_, _| model_geom.into_ret());
            e.register_double(0x00a5_d510, move |e, a| {
                e.mem.set_u32(a[1], geom_data);
                a[1].into_ret()
            });
            e.register(0x0043_fad0, |_, _| 0u32.into_ret());
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            e.register(0x0096_11e0, |_, _| 0u32.into_ret());
            e.register(0x0040_48e0, |_, _| 0u32.into_ret());
            e.register(0x0045_6650, |_, _| 0u32.into_ret());
            e.register(0x0040_8b20, |_, _| 0u32.into_ret());
            e.register(0x009c_dae0, |_, _| 1.375f64.into_ret());
            e.register(0x009a_9350, |_, _| 0.375f64.into_ret());
            e.register(0x0040_37b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                a[0].into_ret()
            });
            e.register(0x0040_37f0, |e, a| {
                let s = e.mem.cstr(a[1]);
                let p = e.mem.alloc((s.len() + 1) as u32);
                e.mem.set_cstr(p, &s);
                e.mem.set_u32(a[0], p);
                a[0].into_ret()
            });
            e.register(0x0040_6f60, |e, a| {
                let p = e.mem.alloc(0x20);
                e.mem.set_cstr(p, b"Meshes\\head.nif");
                e.mem.set_u32(a[0], p);
                a[0].into_ret()
            });
            e.register(0x0040_6d30, |e, a| {
                let s = e.mem.cstr(a[2]);
                e.mem.set_cstr(a[0], &s);
                0u32.into_ret()
            });
            e.register(0x0040_ab30, |e, a| {
                let s = e.mem.cstr(a[0]);
                match s.iter().rposition(|&c| u32::from(c) == a[1]) {
                    Some(i) => (a[0] + i as u32).into_ret(),
                    None => 0u32.into_ret(),
                }
            });
            e.register(0x0043_b9d0, |e, a| {
                let s = e.mem.cstr(a[0]);
                match s.iter().position(|&c| u32::from(c) == a[1]) {
                    Some(i) => (a[0] + i as u32).into_ret(),
                    None => 0u32.into_ret(),
                }
            });
            e.register(0x0040_6d00, |e, a| {
                let s = e.mem.cstr(a[3]);
                let mut out = s;
                out.extend_from_slice(b".nif");
                e.mem.set_cstr(a[0], &out);
                (out.len() as u32).into_ret()
            });
            e.register(0x0063_3c90, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register_double(0x00af_6540, move |_, _| u32::from(mode != 3).into_ret());
            e.register(0x00a6_7360, |_, _| 1u32.into_ret());
            e.register(0x00a6_7410, |e, a| {
                e.mem.set_u32(a[1], 0x8000);
                Ret::default()
            });
            // Node vtable (+0xf8, +0x128)
            let mut vt = vec![0u32; 0x50];
            vt[0xf8 / 4] = 0x0155_00f8;
            vt[0x128 / 4] = 0x0155_0128;
            e.put_vtable(0x0155_0000, &vt);
            e.register(0x0155_00f8, |_, _| Ret::default());
            e.register(0x0155_0128, |_, _| Ret::default());
            let node = alloc_sentinel(e, 0x10);
            e.mem.set_u32(node, 0x0155_0000);
            // Child vtable (+0x1c)
            let mut cvt = vec![0u32; 8];
            cvt[7] = 0x0156_001c;
            e.put_vtable(0x0156_0000, &cvt);
            e.register(0x0156_001c, |_, _| 0x4400u32.into_ret());
            let c1 = alloc_sentinel(e, 0x10);
            e.mem.set_u32(c1, 0x0156_0000);
            let children = [0u32, c1];
            e.register(0x0043_b480, |_, _| 2u32.into_ret());
            e.register_double(0x0043_b4a0, move |_, a| children[a[1] as usize].into_ret());
            let kind = match mode {
                0 => 0,
                1 | 3 | 4 => 1,
                _ => 2,
            };
            vec![node, kind]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// Group 4: FaceGen head build, update & bound helpers (11 functions)
// ---------------------------------------------------------------------------

#[test]
fn facegen_small_helpers_and_bound_computation() {
    // 006546e0
    Diff::new(entry!(0x0065_46e0, unplaced_a_009::shader_held_d0(Ptr) -> u32))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0xdead_beef])])
        .setup(|e, case| {
            let this = alloc_sentinel(e, 0xe0);
            e.mem.set_u32(this + 0xd0, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();

    // 00654700
    Diff::new(entry!(
        0x0065_4700,
        unplaced_a_009::set_alpha_property_value(Ptr, f32)
    ))
    .family(&FACEGEN)
    .family_with_doubles(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x50);
        e.register(0x004b_c480, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        vec![this, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();

    // 00655270 (global present and global null)
    Diff::new(entry!(
        0x0065_5270,
        unplaced_a_009::default_face_material() -> u32
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_facegen_globals(e);
        if case.word(0) != 0 {
            let mgr = alloc_sentinel(e, 0x1200);
            e.mem.set_u32(mgr + 0x1198, 0x7777_0001);
            e.set_global::<u32>(0x011d_59e8, mgr);
        } else {
            e.set_global::<u32>(0x011d_59e8, 0);
        }
        e.register(0x0063_3c90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(0x0045_cec0, |_, _| Ret::default());
        vec![]
    })
    .run()
    .assert_same();

    // 00656d80
    Diff::new(entry!(
        0x0065_6d80,
        unplaced_a_009::texture_format_holder(Ptr) -> u32
    ))
    .family(&FACEGEN)
    .family(&SCENE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = alloc_sentinel(e, 0x30);
        let sub = if case.word(0) != 0 {
            alloc_sentinel(e, 0x20)
        } else {
            0
        };
        e.mem.set_u32(this + 0x24, sub);
        vec![this]
    })
    .run()
    .assert_same();

    // 00656db0
    Diff::new(entry!(
        0x0065_6db0,
        unplaced_a_009::default_face_texture() -> u32
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x5544_3322])])
    .setup(|e, case| {
        map_facegen_globals(e);
        e.set_global::<u32>(0x011f_9510, case.word(0));
        vec![]
    })
    .run()
    .assert_same();

    // 00656fd0
    Diff::new(entry!(
        0x0065_6fd0,
        unplaced_a_009::vertex_cursor_read(Ptr, Ptr)
    ))
    .family(&FACEGEN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let src = alloc_sentinel(e, 0x10);
        e.mem.set_f32(src, 1.375 + case.word(0) as f32);
        e.mem.set_f32(src + 4, -2.625);
        e.mem.set_f32(src + 8, 4.125);
        let cursor = alloc_sentinel(e, 0x10);
        e.mem.set_u32(cursor, src);
        let out = alloc_sentinel(e, 0x10);
        vec![cursor, out]
    })
    .run()
    .assert_same();

    // 00656dc0 (count=0 empty bound and count=4 fractional asymmetric 3D vertices)
    Diff::new(entry!(
        0x0065_6dc0,
        unplaced_a_009::compute_bound_from_vertices(u32, Ptr, i32)
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family(&PATHING)
    .family(&AI)
    .family(&SKY)
    .family(&CRT)
    .family_with_doubles(&CELL_REFS)
    .control_words(ROUNDING_BY_THREAD)
    .translation_calls_plainly(&[0x0040_19d0])
    // As in typed_crt::sqrt_root, finite nonnegative roots run in place.
    // Compare the sqrt call and radius, omitting only the two internal CRT steps.
    .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        map_facegen_globals(e);
        let bound = alloc_sentinel(e, 0x14);
        let verts = e.mem.alloc(4 * 12);
        let pts: [[f32; 3]; 4] = [
            [-1.375, 2.625, 0.125],
            [3.875, -4.125, 2.375],
            [0.3, 1.7, -3.625],
            [2.125, 0.875, 5.25],
        ];
        for (i, p) in pts.iter().enumerate() {
            for (j, &c) in p.iter().enumerate() {
                e.mem.set_f32(verts + (i * 12 + j * 4) as u32, c);
            }
        }
        let iter = alloc_sentinel(e, 12);
        e.mem.set_u32(iter, verts);
        e.mem.set_u32(iter + 4, 12); // stride
        e.mem.set_u32(iter + 8, 0);
        e.register(0x0053_4570, |e, a| {
            let base = e.mem.u32(a[0]);
            let stride = e.mem.u32(a[0] + 4);
            let src = base + a[1] * stride;
            for k in 0..3 {
                let w = e.mem.u32(src + 4 * k);
                e.mem.set_u32(a[2] + 4 * k, w);
            }
            Ret::default()
        });
        vec![bound, iter, case.word(0)]
    })
    .run()
    .assert_same();
}

/// Registers shared doubles for `00655320`, `006558b0`, `00654720`, `00655fa0`.
fn setup_head_build_doubles(e: &mut Engine, archive_hit: bool, skinned: bool) -> (u32, u32) {
    map_facegen_globals(e);
    for addr in [
        0x0040_4eb0,
        0x0040_4ee0,
        0x0040_37d0,
        0x0045_cec0,
        0x0043_f850,
        0x00af_d270,
        0x0045_0f90,
        0x0043_81b0,
        0x00a5_b950,
        0x0065_3470,
        0x0043_9410,
        0x00a5_b230,
        0x004a_dde0,
        0x0044_0460,
        0x0043_fa80,
        0x0044_1130,
        0x00b6_8d30,
        0x004b_3e60,
        0x0048_afe0,
        0x00b5_7e30,
        0x0040_37f0,
        0x0040_6d30,
        0x0040_6d00,
        0x0043_8390,
        0x0040_4820,
        0x0065_7010,
        0x00a5_a040,
        0x0043_d410,
        0x00a5_9c60,
        0x0065_2140,
        0x0065_2190,
        0x0065_b410,
        0x00b4_f5e0,
    ] {
        e.register(addr, |_, _| 0x7000u32.into_ret());
    }
    e.register(0x0040_37b0, |e, a| {
        e.mem.set_u32(a[0], 0);
        a[0].into_ret()
    });
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(0x006e_5cc0, |e, a| {
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], v);
        a[0].into_ret()
    });
    e.register(0x0040_6f60, |e, a| {
        e.mem.set_u32(a[0], 0x5100);
        a[0].into_ret()
    });
    for addr in [
        0x0065_3520,
        0x0065_36d0,
        0x0065_37d0,
        0x0065_3a10,
        0x0065_7820,
    ] {
        e.register(addr, |e, a| {
            e.mem.set_u32(a[0], 0x5200);
            0x5200u32.into_ret()
        });
    }
    e.register_double(0x00af_6540, move |_, _| u32::from(archive_hit).into_ret());
    e.register(0x0065_1b50, |_, _| 0x5300u32.into_ret());
    let geom = alloc_sentinel(e, 0x40);
    let mut gvt = vec![0u32; 8];
    gvt[7] = 0x0157_001c;
    e.put_vtable(0x0157_0000, &gvt);
    e.mem.set_u32(geom, 0x0157_0000);
    e.register(0x0157_001c, |_, _| 0x5310u32.into_ret());
    e.register_double(0x0065_a910, move |e, a| {
        e.mem.set_u32(a[2], geom);
        1u32.into_ret()
    });
    e.register(0x0043_8170, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(0x0040_8da0, |_, _| 0x5400u32.into_ret());
    e.register(0x0045_68c0, |e, a| {
        let tex = e.mem.alloc(0x30);
        // The format holder is embedded at +0x14 in the renderer data.
        let renderer = alloc_sentinel(e, 0x20);
        e.mem
            .set_u32(renderer + 0x18, if a[3] == 1 { 5 } else { 2 });
        e.mem.set_u32(tex + 0x24, renderer);
        e.mem.set_u32(a[2], tex);
        Ret::default()
    });
    // Shader property with vtable slots 0xc0, 0xf0, 0xfc, 0x100
    let mut svt = vec![0u32; 0x48];
    svt[0xc0 / 4] = 0x0158_00c0;
    svt[0xf0 / 4] = 0x0158_00f0;
    svt[0xfc / 4] = 0x0158_00fc;
    svt[0x100 / 4] = 0x0158_0100;
    e.put_vtable(0x0158_0000, &svt);
    for slot in [0x0158_00c0, 0x0158_00f0, 0x0158_00fc, 0x0158_0100] {
        e.register(slot, |_, _| Ret::default());
    }
    let shader_obj = alloc_sentinel(e, 0xa0);
    e.mem.set_u32(shader_obj, 0x0158_0000);
    let alpha_prop = alloc_sentinel(e, 0x40);
    e.register_double(0x00a5_9d30, move |_, a| {
        match a[1] {
            3 => shader_obj,
            2 => alpha_prop,
            _ => 0,
        }
        .into_ret()
    });
    e.register(0x0044_1110, |_, _| 8u32.into_ret());
    e.register_double(0x0043_fad0, move |_, _| u32::from(skinned).into_ret());
    e.register(0x0065_3270, |_, a| a[1].into_ret());

    // Head and skinned nodes with attach slot 0xdc and GetObjectByName slot 0x9c
    let mut nvt = vec![0u32; 0x40];
    nvt[0x9c / 4] = 0x0159_009c;
    nvt[0xdc / 4] = 0x0159_00dc;
    e.put_vtable(0x0159_0000, &nvt);
    e.register_double(0x0159_009c, move |_, _| geom.into_ret());
    e.register(0x0159_00dc, |_, _| Ret::default());
    let head_node = alloc_sentinel(e, 0x10);
    let skinned_node = alloc_sentinel(e, 0x10);
    e.mem.set_u32(head_node, 0x0159_0000);
    e.mem.set_u32(skinned_node, 0x0159_0000);
    let head_holder = alloc_sentinel(e, 4);
    let skinned_holder = alloc_sentinel(e, 4);
    e.mem.set_u32(head_holder, head_node);
    e.mem.set_u32(skinned_holder, skinned_node);
    (head_holder, skinned_holder)
}

#[test]
fn attach_hair_eyes_build_head_and_update_head() {
    // 00655320 (both halves found vs half 0 fallback, skinned+reset vs unskinned)
    Diff::new(entry!(
        0x0065_5320,
        unplaced_a_009::attach_hair_parts(u32, u32, u32, u8)
    ))
    .family_with_doubles(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&MAGIC)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&ARCHIVES)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let (head, skinned) = setup_head_build_doubles(e, case.word(0) != 0, case.word(1) != 0);
        let data = alloc_sentinel(e, 0xf0);
        let part = alloc_sentinel(e, 0x50);
        let mut pvt = vec![0u32; 8];
        pvt[0x14 / 4] = 0x015a_0014;
        e.put_vtable(0x015a_0000, &pvt);
        e.register(0x015a_0014, |_, _| 0x5500u32.into_ret());
        e.mem.set_u32(part + 0x24, 0x015a_0000);
        e.mem.set_u32(data + 0x80, part);
        e.mem.set_f32(data + 0x88, 0.375);
        vec![head, skinned, data, case.word(2)]
    })
    .run()
    .assert_same();

    // 006558b0 (both eyes with custom eye texture and with default eye texture)
    Diff::new(entry!(
        0x0065_58b0,
        unplaced_a_009::attach_eye_parts(u32, u32, u32, u8)
    ))
    .family_with_doubles(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&MAGIC)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let (head, skinned) = setup_head_build_doubles(e, true, case.word(0) != 0);
        let data = alloc_sentinel(e, 0xf0);
        let mut pvt = vec![0u32; 8];
        pvt[0x14 / 4] = 0x015a_0014;
        e.put_vtable(0x015a_0000, &pvt);
        e.register(0x015a_0014, |_, _| 0x5500u32.into_ret());
        let left = alloc_sentinel(e, 0x10);
        let right = alloc_sentinel(e, 0x10);
        e.mem.set_u32(left, 0x015a_0000);
        e.mem.set_u32(right, 0x015a_0000);
        e.mem.set_u32(data + 0xd8, left);
        e.mem.set_u32(data + 0xdc, right);
        let eye_tex = if case.word(1) != 0 {
            alloc_sentinel(e, 0x30)
        } else {
            0
        };
        e.mem.set_u32(data + 0x8c, eye_tex);
        vec![head, skinned, data, case.word(0)]
    })
    .run()
    .assert_same();

    // 00654720 (parts 0..=4 valid, low-LOD archive hit, eye link, hair, eyes, accessory list)
    Diff::new(entry!(
        0x0065_4720,
        unplaced_a_009::build_head_geometry(u32, u32, u32, u8) -> bool
    ))
    .family_with_doubles(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&MAGIC)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&ARCHIVES)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&GAME_UPDATE)
    .family_with_doubles(&SHADER)
    .family_with_doubles(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let reset = case.word(0);
        let (head, skinned) = setup_head_build_doubles(e, true, true);
        let data = alloc_sentinel(e, 0x100);
        let mut pvt = vec![0u32; 8];
        pvt[0x14 / 4] = 0x015a_0014;
        e.put_vtable(0x015a_0000, &pvt);
        e.register(0x015a_0014, |_, _| 0x5500u32.into_ret());

        let models_buf = alloc_sentinel(e, 8 * 4);
        let textures_buf = alloc_sentinel(e, 8 * 4);
        let names_buf = alloc_sentinel(e, 8 * 4);
        for i in 0..8u32 {
            if i < 5 {
                let mf = alloc_sentinel(e, 0x10);
                e.mem.set_u32(mf, 0x015a_0000);
                let tf = alloc_sentinel(e, 0x10);
                e.mem.set_u32(models_buf + 4 * i, mf);
                e.mem.set_u32(textures_buf + 4 * i, tf);
                e.mem.set_u32(names_buf + 4 * i, 0x0104_b3b4);
            } else {
                e.mem.set_u32(models_buf + 4 * i, 0);
                e.mem.set_u32(textures_buf + 4 * i, 0);
                e.mem.set_u32(names_buf + 4 * i, 0);
            }
        }
        // NiTArray layout: +4 data pointer, +0xa count (read by array_size / array_element)
        for (off, buf) in [
            (0x94u32, models_buf),
            (0xa4, textures_buf),
            (0xb4, names_buf),
        ] {
            e.mem.set_u32(data + off + 4, buf);
            e.mem.set_u16(data + off + 0xa, 8);
        }
        e.mem.set_u32(data + 0xe0, 0);
        e.mem.set_u8(data + 0xd5, 1);
        e.mem.set_u32(data + 0x80, 0); // hair skipped (tested separately)
        e.mem.set_u32(data + 0xd8, 0);
        e.mem.set_u32(data + 0xdc, 0);
        // Accessory list at +0xe4 with 1 item
        let acc = alloc_sentinel(e, 0x30);
        e.mem.set_u32(acc + 0x24, 0x015a_0000);
        e.mem.set_u32(data + 0xe4, acc);
        e.mem.set_u32(data + 0xe8, 0);

        e.register(0x0048_cee0, |_, _| 1u32.into_ret());
        e.register(0x004a_f350, |_, _| 1u32.into_ret());
        e.register(0x0060_41c0, |_, _| 0x5600u32.into_ret());
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00a7_5650, |_, a| a[0].into_ret());
        e.register(0x0060_5d20, |_, _| 1u32.into_ret());
        vec![head, skinned, data, reset]
    })
    .run()
    .assert_same();

    // 00655fa0 (node=0 early unlock, and full head update with detail, normal, tint, alpha, eye/hair/accessory children)
    Diff::new(entry!(
        0x0065_5fa0,
        unplaced_a_009::update_head_geometry(u32, u32)
    ))
    .family_with_doubles(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&SCENE)
    .family_with_doubles(&MAGIC)
    .family_with_doubles(&ANIMATION)
    .family_with_doubles(&CELL_REFS)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&PATHING)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&EXTRA_DATA)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&GAME_UPDATE)
    .family_with_doubles(&SHADER)
    .family_with_doubles(&AI)
    .family_with_doubles(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .translation_calls_plainly(&[0x00ed_4563])
    // Null node, detail hit, detail miss, second shader kind, low and high
    // rejected shader kinds, no image, and a valid node with null data.
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let mode = case.word(0);
        let (head_holder, _) = setup_head_build_doubles(e, true, false);
        let node = e.mem.u32(head_holder);
        let kind = match mode {
            3 => 12u32,
            4 => 7,
            5 => 13,
            _ => 8,
        };
        e.register_double(0x0044_1110, move |_, _| kind.into_ret());
        if mode == 6 {
            // Neither lookup yields an image. The shader must use the default.
            e.register(0x0045_68c0, |e, a| {
                e.mem.set_u32(a[2], 0);
                Ret::default()
            });
        }
        let data = alloc_sentinel(e, 0x100);
        let models_buf = alloc_sentinel(e, 8 * 4);
        let textures_buf = alloc_sentinel(e, 8 * 4);
        let names_buf = alloc_sentinel(e, 8 * 4);
        let tints_buf = alloc_sentinel(e, 8 * 4);
        let mut tvt = vec![0u32; 8];
        tvt[0x14 / 4] = 0x015b_0014;
        e.put_vtable(0x015b_0000, &tvt);
        e.register(0x015b_0014, |e, a| {
            e.mem.set_u32(a[1], 0x5555);
            Ret::default()
        });
        for i in 0..8u32 {
            let valid = i < 2 || (mode == 3 && i == 2);
            e.mem.set_u32(models_buf + 4 * i, u32::from(valid));
            let tf = if valid {
                let p = alloc_sentinel(e, 0x10);
                e.mem.set_u32(p, 0x015b_0000);
                p
            } else {
                0
            };
            e.mem.set_u32(textures_buf + 4 * i, tf);
            e.mem.set_u32(names_buf + 4 * i, 0x0104_b3b4);
            e.mem.set_u32(tints_buf + 4 * i, 0);
        }
        for (off, buf) in [
            (0x94u32, models_buf),
            (0xa4, textures_buf),
            (0xb4, names_buf),
            (0xc4, tints_buf),
        ] {
            e.mem.set_u32(data + off + 4, buf);
            e.mem.set_u16(data + off + 0xa, 8);
        }
        e.mem.set_u32(data + 0x84, 0x00c3_7b2d); // asymmetric RGB bytes
        e.mem.set_u32(data + 0x90, 1);
        e.mem.set_u8(data + 0xd4, u8::from(mode != 3));

        e.register(0x0065_2440, |_, _| 2.75f64.into_ret());
        e.register(0x0065_30e0, |_, _| 0x5300u32.into_ret());
        e.register(0x0061_51d0, |_, _| 0x5700u32.into_ret());
        e.register_double(0x0065_3880, move |e, a| {
            if mode == 1 {
                e.mem.set_u32(a[0], 0x5800);
                0x5800u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x0048_e5b0, |e, a| {
            e.mem.set_u32(a[0], 0x5900);
            a[0].into_ret()
        });
        e.register(0x0054_0570, |_, _| 0u32.into_ret());
        e.register(0x004a_f8a0, |_, _| 0x5a00u32.into_ret());
        e.register_double(0x009a_9350, move |_, _| {
            let alpha = if mode == 6 { 1.0f64 } else { 0.375 };
            alpha.into_ret()
        });
        e.register(0x0040_6d00, |e, a| {
            e.mem.set_cstr(a[0], b"head.dds");
            0u32.into_ret()
        });
        e.register(0x00b4_f5e0, |e, a| {
            e.mem.set_cstr(a[0], b"head_sk.dds");
            Ret::default()
        });
        // Two children on node: one eye, one hair/accessory (for color application)
        let c_eye = alloc_sentinel(e, 0x10);
        let c_hair = alloc_sentinel(e, 0x10);
        let kids = [if mode == 3 { 0 } else { c_eye }, c_hair];
        e.register(0x0045_3470, |_, _| 2u32.into_ret());
        e.register_double(0x0043_b4a0, move |_, a| kids[a[1] as usize].into_ret());
        e.register(0x0041_3f40, |_, a| a[0].into_ret());
        e.register_double(0x009a_3830, move |_, a| u32::from(a[0] == c_eye).into_ret());
        e.register(0x0043_b1b0, |_, _| 0x0104_aad0u32.into_ret());
        e.register(0x00ec_6130, |_, _| 11u32.into_ret());
        e.register(0x00ec_7ec0, |_, _| 0u32.into_ret());
        e.register(0x0041_4430, |e, a| {
            for k in 0..4 {
                e.mem.set_u32(a[0] + 4 * k, a[1 + k as usize]);
            }
            a[0].into_ret()
        });

        let passed_node = if mode == 0 { 0 } else { node };
        vec![passed_node, if mode == 7 { 0 } else { data }]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Group 5: Matrix operations & string-map subclass ctor (4 functions)
// ---------------------------------------------------------------------------

#[test]
fn matrix_add_assign_transpose_sum_squares_and_string_map_ctor() {
    // 006586c0 (matching 2x2 and mismatched 2x2 vs 1x2 triggering fr2Assert)
    Diff::new(entry!(
        0x0065_86c0,
        unplaced_a_009::matrix_add_assign(Ptr, Ptr) -> Ptr
    ))
    .family(&FACEGEN)
    .family_with_doubles(&FORMS)
    .family(&SCRIPTS)
    .family(&SCENE)
    .family_with_doubles(&CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let make_mat = |e: &mut Engine, rows: u32, cols: u32, vals: &[f32]| {
            let m = alloc_sentinel(e, 0x24);
            let buf = e.mem.alloc(4 * vals.len() as u32 + 4);
            for (i, &v) in vals.iter().enumerate() {
                e.mem.set_f32(buf + 4 * i as u32, v);
            }
            let proxy = e.mem.alloc(4);
            e.mem.set_u32(proxy, m);
            e.mem.set_u32(m, proxy);
            e.mem.set_u32(m + 0xc, buf);
            e.mem.set_u32(m + 0x10, buf + 4 * vals.len() as u32);
            e.mem.set_u32(m + 0x14, buf + 4 * vals.len() as u32);
            e.mem.set_u32(m + 0x18, rows);
            e.mem.set_u32(m + 0x1c, cols);
            m
        };
        let mismatch = case.word(0) != 0;
        let a = make_mat(e, 2, 2, &[1.375, -2.625, 0.3, 4.125]);
        let b = if mismatch {
            make_mat(e, 1, 2, &[0.875, 3.125])
        } else {
            make_mat(e, 2, 2, &[0.875, 3.125, -1.7, 0.625])
        };
        e.register(0x0044_a170, |e, a| {
            e.mem.set_u32(a[1], e.mem.u32(a[0]));
            e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0xc));
            a[1].into_ret()
        });
        e.register(0x00ec_7c56, |_, _| Ret::default());
        e.register(0x005b_5e40, |_, _| Ret::default());
        vec![a, b]
    })
    .run()
    .assert_same();

    // 006587a0 (transpose 2x3 matrix with fractional values and sNaN)
    Diff::new(entry!(
        0x0065_87a0,
        unplaced_a_009::matrix_transpose(Ptr, Ptr) -> Ptr
    ))
    .family(&FACEGEN)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&ENV)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let this = alloc_sentinel(e, 0x24);
        let data = e.mem.alloc(4 * 6);
        let vals: [u32; 6] = [
            1.375f32.to_bits(),
            (-2.625f32).to_bits(),
            0.3f32.to_bits(),
            7.125f32.to_bits(),
            (-0.125f32).to_bits(),
            0x7f80_0001, // sNaN
        ];
        for (i, &w) in vals.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, w);
        }
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x10, data + 4 * 6);
        e.mem.set_u32(this + 0x14, data + 4 * 6);
        e.mem.set_u32(this + 0x18, 2);
        e.mem.set_u32(this + 0x1c, 3);
        e.register(0x0060_b370, |e, a| {
            let d = e.mem.u32(a[0] + 0xc);
            let cols = e.mem.u32(a[0] + 0x1c);
            e.mem.set_u32(a[1], d + 4 * a[2] * cols);
            e.mem.set_u32(a[1] + 4, cols);
            a[1].into_ret()
        });
        e.register(0x0062_9ab0, |e, a| (e.mem.u32(a[0]) + 4 * a[1]).into_ret());
        e.register(0x0044_9fd0, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 0);
            e.mem.set_u32(a[0] + 0x10, 0);
            e.mem.set_u32(a[0] + 0x14, 0);
            a[0].into_ret()
        });
        e.register(0x0060_b3f0, |e, a| {
            let n = a[1];
            let buf = e.mem.alloc((4 * n).max(4));
            e.mem.set_u32(a[0] + 0xc, buf);
            e.mem.set_u32(a[0] + 0x10, buf + 4 * n);
            e.mem.set_u32(a[0] + 0x14, buf + 4 * n);
            Ret::default()
        });
        e.register(0x0040_1460, |e, a| {
            let bytes = (0..a[2]).map(|i| e.mem.u8(a[1] + i)).collect::<Vec<_>>();
            e.mem.write(a[0], &bytes);
            a[0].into_ret()
        });
        e.register(0x0044_a040, |_, _| Ret::default());
        e.register(0x00ec_7c56, |_, _| Ret::default());
        let result = alloc_sentinel(e, 0x24);
        vec![this, result]
    })
    .run()
    .assert_same();

    let visits = Rc::new(RefCell::new(Vec::new()));
    let runs = visits.clone();
    // 006588a0 (sum of squares over 2x3 matrix across all 5 rounding modes)
    Diff::new(entry!(
        0x0065_88a0,
        unplaced_a_009::matrix_sum_squares(Ptr) -> f64
    ))
    .family(&FACEGEN)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&ENV)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, case| {
        let this = alloc_sentinel(e, 0x24);
        let data = e.mem.alloc(4 * 6);
        let shift = if case.word(0) != 0 { 0.125f32 } else { 0.0 };
        let vals = [1.375f32, -2.625, 0.3, 3.7, -0.15, 7.125];
        for (i, &v) in vals.iter().enumerate() {
            e.mem.set_f32(data + 4 * i as u32, v + shift);
        }
        e.mem.set_u32(this + 0xc, data);
        e.mem.set_u32(this + 0x10, data + 24);
        e.mem.set_u32(this + 0x18, 2);
        e.mem.set_u32(this + 0x1c, 3);
        let calls = Rc::new(std::cell::Cell::new(0));
        runs.borrow_mut().push(calls.clone());
        e.register_double(0x0060_b370, move |e, a| {
            calls.set(calls.get() + 1);
            let d = e.mem.u32(a[0] + 0xc);
            let cols = e.mem.u32(a[0] + 0x1c);
            e.mem.set_u32(a[1], d + 4 * a[2] * cols);
            e.mem.set_u32(a[1] + 4, cols);
            a[1].into_ret()
        });
        e.register(0x0062_9ab0, |e, a| (e.mem.u32(a[0]) + 4 * a[1]).into_ret());
        vec![this]
    })
    .run()
    .assert_same();

    for calls in visits.borrow().iter() {
        assert_eq!(calls.get(), 6, "row lookups for the 2 by 3 matrix");
    }

    // 00658aa0
    Diff::new(entry!(
        0x0065_8aa0,
        unplaced_a_009::string_map_subclass_construct(Ptr, u32, u8) -> Ptr
    ))
    .family(&FACEGEN)
    .goes_by_address(&[0x00aa_1070])
    .inputs(&[Input::Of(&[7, 37]), Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        let this = alloc_sentinel(e, 0x14);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Group 6: BSFaceGenModelExtraData & EGM/file-size helpers (6 functions)
// ---------------------------------------------------------------------------

/// The file id and path both fit inline in a seven-word string. The binary
/// file constructor checks the id length and writes its version character.
fn model_file_doubles(e: &mut Engine) {
    fn inline(e: &mut Engine, at: u32, text: &[u8]) {
        assert!(text.len() < 16);
        e.mem.zero(at, 0x1c);
        e.mem.set_cstr(at + 4, text);
        e.mem.set_u32(at + 0x14, text.len() as u32);
        e.mem.set_u32(at + 0x18, 15);
    }
    for addr in [0x0040_4eb0, 0x0040_4ee0, 0x00ec_782f, 0x0040_1030] {
        e.register(addr, |_, _| Ret::default());
    }
    for addr in [0x0044_a730, 0x0044_a540] {
        e.register(addr, |e, a| {
            inline(e, a[0], b"");
            a[0].into_ret()
        });
    }
    e.register(0x0044_a4c0, |e, a| {
        let text = e.mem.cstr(a[1]);
        inline(e, a[0], &text);
        a[0].into_ret()
    });
    for addr in [0x0044_a500, 0x0044_a580] {
        e.register(addr, |e, a| {
            let text = e.mem.cstr(a[1] + 4);
            inline(e, a[0], &text);
            a[0].into_ret()
        });
    }
    e.register(0x00af_df20, |e, a| {
        let path = e.mem.cstr(a[0]);
        assert!(path == b"head.egm" || path == b"head.egt");
        0u32.into_ret()
    });
}

#[test]
fn model_extra_data_egm_and_file_size_helpers() {
    // 0065bee0
    Diff::new(entry!(
        0x0065_bee0,
        unplaced_a_009::model_extra_data_rtti(Ptr) -> u32
    ))
    .family(&FACEGEN)
    .inputs(&[Input::Of(&[0, 0x2000])])
    .setup(|_, case| vec![case.word(0)])
    .run()
    .assert_same();

    // 0065bef0 & 0065bf20
    Diff::new(entry!(
        0x0065_bf20,
        unplaced_a_009::model_extra_data_destruct(Ptr)
    ))
    .family(&FACEGEN)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&NIMAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0045_cec0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        e.register(0x00a7_b300, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        let this = alloc_sentinel(e, 0x14);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0065_bef0,
        unplaced_a_009::model_extra_data_deleting_destruct(Ptr, u32) -> Ptr
    ))
    .family(&FACEGEN)
    .family_with_doubles(&DISPATCH)
    .family_with_doubles(&NIMAIN)
    .family_with_doubles(&CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        for addr in [0x0045_cec0, 0x00a7_b300, 0x00aa_1460] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = alloc_sentinel(e, 0x14);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();

    // 0065bf80 (null data, already loaded, not ready, alloc fails, alloc succeeds)
    Diff::new(entry!(0x0065_bf80, unplaced_a_009::load_egm_data(Ptr) -> bool))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .family_with_doubles(&SCENE)
        .family_with_doubles(&MAGIC)
        .family_with_doubles(&CRT)
        .family_with_doubles(&ARCHIVES)
        .goes_by_address(&[
            0x0044_a4c0,
            0x0044_a500,
            0x0044_a540,
            0x0044_a580,
            0x0044_a730,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_facegen_globals(e);
            e.map(0x010a_2000, 0x1000);
            e.mem.set_cstr(0x010a_2d24, b"FREGM002");
            e.map(0x011f_6000, 0x1000);
            e.mem.set_u32(0x011f_6c88, 1);
            let mode = case.word(0);
            model_file_doubles(e);
            let this = alloc_sentinel(e, 0x10);
            let data = alloc_sentinel(e, 0x10);
            let fname = e.mem.alloc(0x10);
            e.mem.set_cstr(fname, b"head.egm");
            e.mem.set_u32(data, fname);
            e.mem.set_u32(data + 8, if mode == 1 { 0x6000 } else { 0 });
            e.mem.set_u32(this + 8, if mode == 0 { 0 } else { data });
            e.register_double(0x0040_48e0, move |_, _| u32::from(mode != 2).into_ret());
            e.register_double(0x0040_1000, move |e, a| {
                if mode == 3 {
                    0u32
                } else {
                    let p = e.mem.alloc(a[0].max(0x34));
                    e.mem.write(p, &vec![0u8; a[0].max(0x34) as usize]);
                    p
                }
                .into_ret()
            });
            vec![this]
        })
        .run()
        .assert_same();

    // 0065c090 (null data, null morphs, in-use, unused deleted)
    Diff::new(entry!(
        0x0065_c090,
        unplaced_a_009::unload_egm_data(Ptr) -> bool
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&FORMS)
    .family_with_doubles(&CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        for addr in [0x00ec_5fce, 0x0040_1030] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0044_a170, |e, a| {
            e.mem.set_u32(a[1], a[0]);
            e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0xc));
            a[1].into_ret()
        });
        let this = alloc_sentinel(e, 0x10);
        let data = alloc_sentinel(e, 0x28);
        let egm = if mode <= 1 {
            0
        } else {
            let p = e.mem.alloc(0x34);
            e.mem.write(p, &[0u8; 0x34]);
            p
        };
        e.mem.set_u32(data + 8, egm);
        e.mem.set_u32(data + 0x20, u32::from(mode == 2));
        e.mem.set_u32(this + 8, if mode == 0 { 0 } else { data });
        vec![this]
    })
    .run()
    .assert_same();

    // 0065c1f0 (open ok vs open error)
    Diff::new(entry!(
        0x0065_c1f0,
        unplaced_a_009::query_system_file_size(u32, Ptr) -> u32
    ))
    .family(&FACEGEN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&ARCHIVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let err = if case.word(0) != 0 { 0u32 } else { 3u32 };
        e.register_double(0x00b0_0900, move |e, a| {
            e.mem.set_u32(a[0], err);
            a[0].into_ret()
        });
        e.register(0x0065_c290, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            e.mem.set_u32(a[1] + 4, 0);
            0x55u32.into_ret()
        });
        e.register(0x00b0_0950, |_, _| Ret::default());
        let size = alloc_sentinel(e, 8);
        vec![0x9000, size]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Group 7 & 8: EGT data, SDM tag & FaceGen std::vector helpers (22 functions)
// ---------------------------------------------------------------------------

#[test]
fn egt_data_sdm_tag_and_std_vector_helpers() {
    // 0065c2c0 (null tex, already loaded, empty name, loads EGT, changed holders)
    Diff::new(entry!(0x0065_c2c0, unplaced_a_009::load_egt_data(Ptr) -> bool))
        .family_with_doubles(&FACEGEN)
        .family(&leaf::LEAVES)
        .family_with_doubles(&SCENE)
        .family_with_doubles(&MAGIC)
        .family_with_doubles(&CRT)
        .family_with_doubles(&ARCHIVES)
        .goes_by_address(&[
            0x0044_a4c0,
            0x0044_a500,
            0x0044_a540,
            0x0044_a580,
            0x0044_a730,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_facegen_globals(e);
            e.map(0x010a_2000, 0x1000);
            e.mem.set_cstr(0x010a_2d3c, b"FREGT003");
            e.map(0x011f_6000, 0x1000);
            e.mem.set_u32(0x011f_6c88, 1);
            let mode = case.word(0);
            model_file_doubles(e);
            e.register(0x0040_1000, |e, a| {
                let p = e.mem.alloc(a[0].max(0x34));
                e.mem.write(p, &vec![0u8; a[0].max(0x34) as usize]);
                p.into_ret()
            });
            let this = alloc_sentinel(e, 0x10);
            let tex = alloc_sentinel(e, 0xc);
            let fname = e.mem.alloc(0x10);
            e.mem.set_cstr(fname, b"head.egt");
            e.mem.set_u32(tex, fname);
            e.mem.set_u32(tex + 8, if mode == 1 { 0x6000 } else { 0 });
            e.mem.set_u32(this + 0xc, if mode == 0 { 0 } else { tex });
            if mode == 4 {
                // Both calls can replace the holder. The name belongs to the
                // second holder and the loaded data belongs to the third.
                let second = e.mem.alloc(0xc);
                let third = e.mem.alloc(0xc);
                let replacement = e.mem.alloc(0x10);
                e.mem.set_cstr(replacement, b"other.egt");
                e.mem.set_u32(second, replacement);
                e.register_double(0x0040_48e0, move |e, a| {
                    assert_eq!(a[0], tex);
                    e.mem.set_u32(this + 0xc, second);
                    1u32.into_ret()
                });
                // Run the real EGT loader. Swap holders during allocation
                // and verify which file name reaches the file lookup.
                let data = e.mem.alloc(0x34);
                e.mem.zero(data, 0x34);
                e.register_double(0x0040_1000, move |e, a| {
                    assert_eq!(a[0], 0x34);
                    assert_eq!(e.mem.u32(this + 0xc), second);
                    e.mem.set_u32(this + 0xc, third);
                    data.into_ret()
                });
                e.register_double(0x00af_df20, |e, a| {
                    assert_eq!(e.mem.cstr(a[0]), b"other.egt");
                    0u32.into_ret()
                });
                let outer = e.mem.alloc(4);
                e.register_double(0x0040_4eb0, move |e, a| {
                    if a[4] == 0x538 {
                        e.mem.set_u32(outer, a[0]);
                    }
                    Ret::default()
                });
                e.register_double(0x0040_4ee0, move |e, a| {
                    if a[0] == e.mem.u32(outer) {
                        assert_eq!(e.mem.u32(third + 8), data);
                    }
                    Ret::default()
                });
            } else {
                e.register_double(0x0040_48e0, move |_, _| u32::from(mode == 3).into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();

    // 0065c3a0
    Diff::new(entry!(0x0065_c3a0, unplaced_a_009::unload_egt_data(Ptr)))
        .family(&FACEGEN)
        .family_with_doubles(&FORMS)
        .family_with_doubles(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let mode = case.word(0);
            for addr in [0x00ec_5fce, 0x0040_1030] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0044_a170, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0xc));
                a[1].into_ret()
            });
            let this = alloc_sentinel(e, 0x10);
            let tex = alloc_sentinel(e, 0xc);
            let egt = if mode == 2 {
                let p = e.mem.alloc(0x34);
                e.mem.write(p, &[0u8; 0x34]);
                p
            } else {
                0
            };
            e.mem.set_u32(tex + 8, egt);
            e.mem.set_u32(this + 0xc, if mode == 0 { 0 } else { tex });
            vec![this]
        })
        .run()
        .assert_same();

    // 0065c400
    Diff::new(entry!(0x0065_c400, unplaced_a_009::kill_texture_data(Ptr)))
        .family(&FACEGEN)
        .family_with_doubles(&FORMS)
        .family_with_doubles(&MAGIC)
        .family_with_doubles(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let mode = case.word(0);
            for addr in [0x00ec_5fce, 0x0040_37d0, 0x0040_1030] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0044_a170, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                e.mem.set_u32(a[1] + 4, e.mem.u32(a[0] + 0xc));
                a[1].into_ret()
            });
            let this = alloc_sentinel(e, 0x10);
            let tex = alloc_sentinel(e, 0xc);
            let egt = if mode == 2 {
                let p = e.mem.alloc(0x34);
                e.mem.write(p, &[0u8; 0x34]);
                p
            } else {
                0
            };
            e.mem.set_u32(tex + 8, egt);
            e.mem.set_u32(this + 0xc, if mode == 0 { 0 } else { tex });
            vec![this]
        })
        .run()
        .assert_same();

    // 0065c570 & 0065c5f0
    Diff::new(entry!(
        0x0065_c570,
        unplaced_a_009::model_extra_data_init_sdm()
    ))
    .family(&FACEGEN)
    .family_with_doubles(&CRT)
    .family_with_doubles(&CELL_REFS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_facegen_globals(e);
        let ok = case.word(0) != 0;
        e.register_double(0x0040_1000, move |_, _| {
            if ok { 0x4000u32 } else { 0 }.into_ret()
        });
        e.register(0x0043_8170, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0065_c5f0,
        unplaced_a_009::model_extra_data_exit_sdm()
    ))
    .family(&FACEGEN)
    .family_with_doubles(&FORMS)
    .inputs(&[Input::Of(&[0, 0x4000])])
    .setup(|e, case| {
        map_facegen_globals(e);
        e.set_global::<u32>(0x011d_5b50, case.word(0));
        e.register(0x004b_9900, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn std_vector_constructors_and_iterators() {
    // 0065c630, 0065c750, 0065cca0, 0065cdd0 (4 vector constructors)
    let construct_setup = |e: &mut Engine, _: &Case| {
        e.register(0x0044_d670, |e, a| {
            assert_eq!(a[0], 1);
            e.mem.alloc(4).into_ret()
        });
        let this = alloc_sentinel(e, 0x18);
        vec![this]
    };
    Diff::new(entry!(0x0065_c630, unplaced_a_009::vector_a_construct(Ptr) -> Ptr))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0])])
        .family(&FORMS)
        .family(&PATHING)
        .family(&DISPATCH)
        .family_with_doubles(&engine_typed::lockfree::LOCKFREE)
        .setup(construct_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c750, unplaced_a_009::vector_b_construct(Ptr) -> Ptr))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0])])
        .family(&FORMS)
        .family(&PATHING)
        .family(&DISPATCH)
        .family_with_doubles(&engine_typed::lockfree::LOCKFREE)
        .setup(construct_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cca0, unplaced_a_009::vector_small_construct(Ptr) -> Ptr))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0])])
        .family(&FORMS)
        .family(&PATHING)
        .family(&DISPATCH)
        .family_with_doubles(&engine_typed::lockfree::LOCKFREE)
        .setup(construct_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cdd0, unplaced_a_009::vector_large_construct(Ptr) -> Ptr))
        .family(&FACEGEN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0])])
        .family(&FORMS)
        .family(&PATHING)
        .family(&DISPATCH)
        .family_with_doubles(&engine_typed::lockfree::LOCKFREE)
        .setup(construct_setup)
        .run()
        .assert_same();

    // 0065c6a0, 0065c7c0, 0065cd10, 0065ce40 (4 vector destructors)
    let destruct_setup = |e: &mut Engine, _: &Case| {
        e.register(0x0040_1030, |_, _| Ret::default());
        let this = e.mem.alloc(0x18);
        let proxy = e.mem.alloc(4);
        e.mem.zero(this, 0x18);
        e.mem.set_u32(this, proxy);
        e.mem.set_u32(proxy, this);
        vec![this]
    };
    Diff::new(entry!(0x0065_c6a0, unplaced_a_009::vector_a_destruct(Ptr)))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .family(&DISPATCH)
        .setup(destruct_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c7c0, unplaced_a_009::vector_b_destruct(Ptr)))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .family(&DISPATCH)
        .setup(destruct_setup)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_cd10,
        unplaced_a_009::vector_small_destruct(Ptr)
    ))
    .family(&FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(destruct_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_ce40,
        unplaced_a_009::vector_large_destruct(Ptr)
    ))
    .family(&FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(destruct_setup)
    .run()
    .assert_same();

    // 0065c700 (stride 12), 0065cc30 (stride 0x38), 0065cc50 (stride 1), 0065cea0 (stride 0x58)
    let size_setup = |span_pos: u32, span_neg: u32| {
        move |e: &mut Engine, case: &Case| {
            let this = alloc_sentinel(e, 0x18);
            let begin = 0x2000u32;
            let end = match case.word(0) {
                0 => begin,
                1 => begin + span_pos,
                _ => begin - span_neg,
            };
            e.mem.set_u32(this + 0xc, begin);
            e.mem.set_u32(this + 0x10, end);
            vec![this]
        }
    };
    Diff::new(entry!(0x0065_c700, unplaced_a_009::vector_12_size(Ptr) -> i32))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])]) // empty, positive, negative span
        .setup(size_setup(3 * 12 + 5, 0xd))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cc30, unplaced_a_009::vector_38_size(Ptr) -> i32))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])]) // empty, positive, negative span
        .setup(size_setup(3 * 0x38 + 7, 0x40))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cc50, unplaced_a_009::vector_byte_size(Ptr) -> u32))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])]) // empty, positive, negative span
        .setup(size_setup(0x37, 0x10))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cea0, unplaced_a_009::vector_58_size(Ptr) -> i32))
        .family(&FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])]) // empty, positive, negative span
        .setup(size_setup(2 * 0x58 + 9, 0x60))
        .run()
        .assert_same();

    // 0065c720 (stride 12), 0065cc70 (stride 1), 0065cec0 (stride 0x58): in-bounds and out-of-bounds
    let element_setup = |stride: u32| {
        move |e: &mut Engine, case: &Case| {
            e.register(0x00ec_7c56, |_, _| Ret::default());
            let this = alloc_sentinel(e, 0x18);
            e.mem.set_u32(this + 0xc, 0x3000);
            e.mem.set_u32(this + 0x10, 0x3000 + 3 * stride);
            vec![this, case.word(0)]
        }
    };
    Diff::new(entry!(0x0065_c720, unplaced_a_009::vector_12_at(Ptr, u32) -> u32))
        .family(&FACEGEN)
        .family_with_doubles(&CRT)
        .inputs(&[Input::Of(&[0, 2, 3, 5])])
        .setup(element_setup(0xc))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cc70, unplaced_a_009::vector_byte_at(Ptr, u32) -> u32))
        .family(&FACEGEN)
        .family_with_doubles(&CRT)
        .inputs(&[Input::Of(&[0, 2, 3, 5])])
        .setup(element_setup(0x1))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cec0, unplaced_a_009::vector_58_at(Ptr, u32) -> u32))
        .family(&FACEGEN)
        .family_with_doubles(&CRT)
        .inputs(&[Input::Of(&[0, 2, 3, 5])])
        .setup(element_setup(0x58))
        .run()
        .assert_same();

    // 0065cd70 & 0065cef0 (vector clears)
    let clear_setup = |stride: u32| {
        move |e: &mut Engine, case: &Case| {
            let this = e.mem.alloc(0x18);
            let proxy = e.mem.alloc(4);
            e.mem.zero(this, 0x18);
            e.mem.set_u32(this, proxy);
            e.mem.set_u32(proxy, this);
            let count = case.word(0);
            let first = e.mem.alloc(stride * 2);
            e.mem.zero(first, stride * 2);
            for i in 0..count {
                let item = first + i * stride;
                e.mem.set_f32(item, 1.375 + i as f32 * 0.625);
                let (start, planes) = if stride == 0x1c { (4, 1) } else { (0x10, 3) };
                for plane in 0..planes {
                    let v = item + start + plane * 0x18;
                    let owner = e.mem.alloc(4);
                    e.mem.set_u32(owner, v);
                    e.mem.set_u32(v, owner);
                }
            }
            e.mem.set_u32(this + 0xc, first);
            e.mem.set_u32(this + 0x10, first + count * stride);
            e.mem.set_u32(this + 0x14, first + 2 * stride);
            e.register(0x0040_1030, |_, _| Ret::default());
            e.register(0x00ec_5fce, |e, a| {
                for i in (0..a[2]).rev() {
                    e.call(a[3], &args![a[0] + i * a[1]]);
                }
                Ret::default()
            });
            vec![this]
        }
    };
    Diff::new(entry!(0x0065_cd70, unplaced_a_009::vector_small_clear(Ptr)))
        .family(&FACEGEN)
        .family_with_doubles(&FORMS)
        .family(&SCRIPTS)
        .family(&SCENE)
        .family(&DISPATCH)
        .family_with_doubles(&CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(clear_setup(0x1c))
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cef0, unplaced_a_009::vector_large_clear(Ptr)))
        .family(&FACEGEN)
        .family_with_doubles(&FORMS)
        .family(&SCRIPTS)
        .family(&SCENE)
        .family(&DISPATCH)
        .family_with_doubles(&CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(clear_setup(0x58))
        .run()
        .assert_same();
}
