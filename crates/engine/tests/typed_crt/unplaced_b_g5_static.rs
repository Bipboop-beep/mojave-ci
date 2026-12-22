//! Differential tests for the 25 static initializers in `engine_typed::crt::unplaced_b_g5_static`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::crt::unplaced_b_g5_static as s;
use engine_typed::{crt, dispatch, extra_data, forms, game_update, interface, magic};
use std::cell::Cell;
use std::rc::Rc;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn map_sentinel(e: &mut Engine, start: u32, len: u32) {
    let page = start & !0xfff;
    let end = (start + len + 0xfff) & !0xfff;
    let mut cur = page;
    while cur < end {
        if !e.mem.is_mapped(cur) {
            e.map(cur, 0x1000);
        }
        cur += 0x1000;
    }
    let fill = vec![0x6bu8; len as usize];
    e.mem.write(start, &fill);
}

fn setup_object_table(
    base: u32,
    size: u32,
    alloc_c: Rc<Cell<usize>>,
    ctor_c: Rc<Cell<usize>>,
) -> impl Fn(&mut Engine, &engine_core::typed::diff::Case) -> Vec<u32> + 'static {
    move |e, case| {
        map_sentinel(e, base, size);
        let oom = case.word(0) != 0;
        let ac = alloc_c.clone();
        let cc = ctor_c.clone();
        let next_ptr = Rc::new(Cell::new(0x0500_0000u32));
        e.register_double(0x0040_1000, move |_, a| {
            ac.set(ac.get() + 1);
            if oom {
                return ret(0);
            }
            let p = next_ptr.get();
            next_ptr.set(p + a[0].max(0x10));
            ret(p)
        });
        e.register_double(0x0040_c150, move |_, a| {
            cc.set(cc.get() + 1);
            ret(a[0] ^ (a[1] & 0xf) ^ (a[2] & 0xf0))
        });
        vec![]
    }
}

#[test]
fn unplaced_b_g5_static_object_tables() {
    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_9710, s::init_global_object_blocks()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x1000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 28 * 4 && cc.get() >= 28 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_a190, s::init_static_group_a()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x1000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 4 * 4 && cc.get() >= 4 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_a300, s::init_static_group_b()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x2000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 237 * 4 && cc.get() >= 237 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_dd10, s::init_static_group_c()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x3000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 9 * 4 && cc.get() >= 9 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_e000, s::init_static_group_d()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x3000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 8 * 4 && cc.get() >= 8 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_e2b0, s::init_static_group_e()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x3000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 34 * 4 && cc.get() >= 34 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_ef90, s::init_static_group_f()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x3000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 32 * 4 && cc.get() >= 32 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f7_fbc0, s::init_static_group_g()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x3000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 13 * 4 && cc.get() >= 13 * 2);

    let (ac, cc) = (Rc::new(Cell::new(0usize)), Rc::new(Cell::new(0usize)));
    Diff::new(entry!(0x00f8_0050, s::init_static_group_h()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(setup_object_table(
            0x011d_5000,
            0x3000,
            ac.clone(),
            cc.clone(),
        ))
        .run()
        .assert_same();
    assert!(ac.get() >= 19 * 4 && cc.get() >= 19 * 2);
}

#[test]
fn unplaced_b_g5_static_floats_and_simd() {
    // 00f8fa80: float * 255.0 across all 5 x87 control words + sNaN + Inf*0
    Diff::new(entry!(0x00f8_fa80, s::init_scaled_float_setting()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[
                0x3ebe_147b, // 0.37125
                0xbfaa_aaab, // -1.3333334
                0x4b80_0000, // 16777215.5
                0x0000_0000, // 0.0
                0x7f80_0000, // infinity
                0x7f80_0123, // sNaN
            ]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            map_sentinel(e, 0x0101_e000, 0x1000);
            map_sentinel(e, 0x011d_9000, 0x1000);
            let factor = if case.word(1) == 0 {
                0x406f_e000_0000_0000u64 // real .rdata 255.0
            } else {
                0.0f64.to_bits() // exercises Inf * 0 -> x87 indefinite
            };
            e.set_global::<u64>(0x0101_e568, factor);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, case.word(0));
            e.register_double(0x0040_3e20, move |_, _| ret(slot));
            vec![]
        })
        .translation_calls_plainly(&[0x00ec_a9b8])
        .run()
        .assert_same();

    // 00fb6bd0: -log(2.0 * pi) / 2.0 across all 5 x87 control words
    Diff::new(entry!(0x00fb_6bd0, s::init_half_neg_log_two_pi()))
        .family(&crt::CRT)
        .family(&engine_core::typed::leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_sentinel(e, 0x0101_1000, 0x1000);
            map_sentinel(e, 0x010a_2000, 0x1000);
            map_sentinel(e, 0x010f_2000, 0x1000);
            e.mem.set_u16(0x010f_2a98, 0x027f);
            map_sentinel(e, 0x011f_6000, 0x1000);
            map_sentinel(e, 0x0126_f000, 0x1000);
            e.set_global::<u32>(0x0126_fd90, 0);
            e.set_global::<u32>(0x0126_fd94, 0);
            let (two, pi) = match case.word(0) {
                0 => (0x4000_0000_0000_0000u64, 0x4009_21fb_5444_2d18u64), // real .rdata
                1 => (2.375f64.to_bits(), 3.719_123_456f64.to_bits()),
                _ => (1.125f64.to_bits(), 0.773_456_789f64.to_bits()),
            };
            e.set_global::<u64>(0x0101_1590, two);
            e.set_global::<u64>(0x010a_2f48, pi);
            vec![]
        })
        .translation_calls_plainly(&[0x00ec_a9b8])
        .run()
        .assert_same();

    // 00fba2e0: zero divided by 6 doubles across all 5 x87 control words
    Diff::new(entry!(0x00fb_a2e0, s::init_zero_quotients()))
        .family(&crt::CRT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_sentinel(e, 0x010b_8000, 0x1000);
            map_sentinel(e, 0x011a_d000, 0x2000);
            let real_rdata: [u64; 6] = [
                0x401d_3135_6000_0000,
                0x4018_6526_a000_0000,
                0x4013_9795_8000_0000,
                0x400d_8e11_e000_0000,
                0x4003_deae_e000_0000,
                0x3ff4_54ab_2000_0000,
            ];
            let alt: [u64; 6] = [
                0xc009_21fb_542f_e938u64, // -3.141592653
                (-0.0f64).to_bits(),
                (-1.732_050_807f64).to_bits(),
                0.371_25f64.to_bits(),
                (-7.625f64).to_bits(),
                (-0.123_456_789f64).to_bits(),
            ];
            let vals = if case.word(0) == 0 { &real_rdata } else { &alt };
            for (i, &bits) in vals.iter().enumerate() {
                e.set_global::<u64>(0x010b_8cb0 + 8 * i as u32, bits);
            }
            vec![]
        })
        .translation_calls_plainly(&[0x00ec_a9b8])
        .run()
        .assert_same();

    // 00fbde20: [0, 0, 0, 1] vector copy
    Diff::new(entry!(0x00fb_de20, s::init_unit_w_vector()))
        .control_words(ROUNDING_BY_THREAD)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_sentinel(e, 0x0101_1000, 0x2000);
            map_sentinel(e, 0x0126_8000, 0x1000);
            if case.word(0) == 0 {
                e.set_global::<u32>(0x0101_1d78, 0x0000_0000);
                e.set_global::<u32>(0x0101_2068, 0x3f80_0000);
            } else {
                e.set_global::<u32>(0x0101_1d78, 0x3eab_cdef);
                e.set_global::<u32>(0x0101_2068, 0xbf12_3456);
            }
            vec![]
        })
        .translation_calls_plainly(&[0x00ec_a9b8])
        .run()
        .assert_same();

    // 00fbe090: 16-entry SIMD lane-mask table
    Diff::new(entry!(0x00fb_e090, s::init_simd_mask_table()))
        .family(&crt::CRT)
        .setup(|e, _| {
            map_sentinel(e, 0x0126_8000, 0x1000);
            vec![]
        })
        .translation_calls_plainly(&[0x00ec_a9b8])
        .run()
        .assert_same();
}

#[test]
fn unplaced_b_g5_static_misc_initializers() {
    // 00f90480: 10 INI settings + atexit
    let calls = Rc::new(Cell::new(0usize));
    let c = calls.clone();
    Diff::new(entry!(0x00f9_0480, s::init_ini_word_settings()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .setup(move |e, _| {
            let c1 = c.clone();
            e.register_double(0x0045_cfe0, move |_, a| {
                c1.set(c1.get() + 1);
                ret(a[0])
            });
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
    assert!(calls.get() >= 30);

    // 00f90990: 5 lock-bracket values + 0x65
    let calls = Rc::new(Cell::new(0usize));
    let c = calls.clone();
    Diff::new(entry!(0x00f9_0990, s::init_lock_bracket_thresholds()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&extra_data::EXTRA_DATA)
        .setup(move |e, _| {
            map_sentinel(e, 0x011d_a000, 0x1000);
            let c1 = c.clone();
            e.register_double(0x0043_0bc0, move |_, a| {
                c1.set(c1.get() + 1);
                ret(15 + a[0] * 25)
            });
            vec![]
        })
        .run()
        .assert_same();
    assert!(calls.get() >= 10);

    // 00f92d50: 4 UI color shifts
    let calls = Rc::new(Cell::new(0usize));
    let c = calls.clone();
    Diff::new(entry!(0x00f9_2d50, s::init_ui_rgba_constants()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&interface::INTERFACE)
        .setup(move |e, _| {
            map_sentinel(e, 0x011d_a000, 0x1000);
            let c1 = c.clone();
            e.register_double(0x0071_8e90, move |_, a| {
                c1.set(c1.get() + 1);
                ret((a[0] << 24) | (a[1] << 16) | (a[2] << 8) | a[3])
            });
            vec![]
        })
        .run()
        .assert_same();
    assert!(calls.get() >= 8);

    // 00fb3240: no-op
    Diff::new(entry!(0x00fb_3240, s::init_noop_static()))
        .family(&crt::CRT)
        .run()
        .assert_same();

    // 00fb32b0 & 00fb33c0: menu maps + vtable + atexit
    Diff::new(entry!(0x00fb_32b0, s::init_menu_user_trait_map()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&dispatch::DISPATCH)
        .setup(|e, _| {
            map_sentinel(e, 0x011f_3000, 0x1000);
            e.register(0x00a0_d710, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                ret(a[0])
            });
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00fb_33c0, s::init_menu_reaction_map()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&dispatch::DISPATCH)
        .setup(|e, _| {
            map_sentinel(e, 0x011f_3000, 0x1000);
            e.register(0x00a0_d8e0, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                ret(a[0])
            });
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();

    // 00fb85e0 & 00fb8630
    Diff::new(entry!(0x00fb_85e0, s::init_guarded_refcount_slot()))
        .family_with_doubles(&crt::CRT)
        .setup(|e, _| {
            map_sentinel(e, 0x011f_8000, 0x1000);
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();

    let vec_ctors = Rc::new(Cell::new(0usize));
    let vc = vec_ctors.clone();
    Diff::new(entry!(0x00fb_8630, s::init_dual_vector_arrays()))
        .family_with_doubles(&crt::CRT)
        .setup(move |e, _| {
            map_sentinel(e, 0x011f_8000, 0x1000);
            let vc1 = vc.clone();
            e.register_double(0x00ec_782f, move |e, a| {
                vc1.set(vc1.get() + 1);
                for i in 0..a[2] {
                    e.mem.set_u32(a[0] + i * a[1], a[3] ^ i);
                }
                ret(0)
            });
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
    assert!(vec_ctors.get() >= 4);

    // 00fb8790: primary global string init
    Diff::new(entry!(0x00fb_8790, s::init_global_string_primary()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&forms::FORMS)
        .setup(|e, _| {
            map_sentinel(e, 0x011f_8000, 0x1000);
            e.register(0x0044_a730, |e, a| {
                e.mem.set_u32(a[0], a[1] | a[2] | 0x1234);
                ret(a[0])
            });
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();

    // 00fb87c0: secondary global string init
    Diff::new(entry!(0x00fb_87c0, s::init_global_string_secondary()))
        .family_with_doubles(&crt::CRT)
        .family_with_doubles(&forms::FORMS)
        .setup(|e, _| {
            map_sentinel(e, 0x011f_8000, 0x1000);
            e.register(0x0044_a730, |e, a| {
                e.mem.set_u32(a[0], a[1] | a[2] | 0x1234);
                ret(a[0])
            });
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();

    // 00fc72e0: zeroes 0x100 words at 0126f108 + atexit(00fde2e0)
    Diff::new(entry!(0x00fc_72e0, s::init_zero_table_256()))
        .family_with_doubles(&crt::CRT)
        .setup(|e, _| {
            map_sentinel(e, 0x0126_f000, 0x1000);
            super::runtime::atexit_world(e, 0);
            vec![]
        })
        .run()
        .assert_same();
}
