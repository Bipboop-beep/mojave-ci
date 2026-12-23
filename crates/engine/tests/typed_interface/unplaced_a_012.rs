//! Differential tests for interface functions converted in batch `unplaced-a-012`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::types::NiTPointerList;
use engine_typed::interface::{unplaced_a_012, INTERFACE};
use engine_typed::{
    ai, archives, cell_refs, crt, dispatch, draw_f, extra_data, forms, game_update, magic, pathing,
    scene,
};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

const ANIMATING_TEXT_DEFAULTS: u32 = 0x0119_f278;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const STATS_SET_PAGE: u32 = 0x007d_ff40;
const INTERFACE_706A40: u32 = 0x0070_6a40;
const INTERFACE_7069F0: u32 = 0x0070_69f0;
const STATE_WORD_GLOBAL: u32 = 0x011d_8950;
const FLAG_BYTE_GLOBAL: u32 = 0x011d_ea2f;
const OBJECT_PTR_GLOBAL: u32 = 0x011d_ace0;
const REAL_HEIGHT_FN: u32 = 0x0070_6e20;
const SCREEN_WIDTH_FN: u32 = 0x0071_5d40;
const SCREEN_HEIGHT_FN: u32 = 0x0071_5da0;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ONE: u32 = 0x0101_2070;

const SETTING_FLOAT: u32 = 0x0040_3e20;
const MOUSE_MULT_SETTING: u32 = 0x011f_35f4;
const MOUSE_BASE_SETTING: u32 = 0x011f_3600;
const MOUSE_ACCEL_TOP_SETTING: u32 = 0x011f_360c;
const MOUSE_ACCEL_BASE_SETTING: u32 = 0x011f_3618;

const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const MAIN_OBJECT_GLOBAL: u32 = 0x011d_ea0c;
const TES_GLOBAL: u32 = 0x011d_ea10;
const FADE_STATE_GLOBAL: u32 = 0x011d_8a90;
const MAIN_CONTROLS: u32 = 0x0087_7720;
const CLEAR_KEYSTROKES: u32 = 0x00a2_37b0;
const MENU_LIST_HOLDER: u32 = 0x0058_6150;
const LIST_STEP: u32 = 0x0057_cbe0;
const TILE_SKIP: u32 = 0x0071_2380;
const MENU_FADE_VALUE: u32 = 0x0071_6660;
const FADE_ABS: u32 = 0x0040_8840;
const MENU_FADE_KIND: u32 = 0x0059_bb30;
const ENTER_STACK_TOP: u32 = 0x0071_4f00;
const ENTER_STACK: u32 = 0x0071_4f70;
const RECOMPUTE_PACKING: u32 = 0x0070_37c0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_SET_INT: u32 = 0x0070_0320;
const TILE_NODE: u32 = 0x0056_c7f0;
const RECURSIVE_FADE: u32 = 0x0071_2450;
const IMAGE_SPACE_MGR: u32 = 0x004e_3270;
const TES_RUNNING_TESTS: u32 = 0x0045_1530;
const PLATFORM_SWAP: u32 = 0x004b_71d0;
const SET_APP_CULLED: u32 = 0x0045_0f90;
const UPDATE_TILE: u32 = 0x00a0_4640;
const DOOMED_VTABLE: u32 = 0x0360_0000;
const DOOMED_DTOR_FN: u32 = 0x0360_1000;

const ENTRY_FOR_INDEX: u32 = 0x004e_bbc0;
const MEMBER_OBJECT_GETTER: u32 = 0x0071_7e50;

const BS_FILE_CTOR: u32 = 0x00b0_0260;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const BS_FILE_SEEK: u32 = 0x00b0_0590;
const BS_FILE_WRITE: u32 = 0x00af_f950;
const BS_FILE_CLOSE: u32 = 0x00af_fd10;
const BS_FILE_DTOR: u32 = 0x00af_f240;
const SEEK_ORIGIN_GLOBAL: u32 = 0x010a_2488;
const CRLF_BYTES: u32 = 0x0101_f520;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const STRING_CTOR: u32 = 0x0040_37b0;
const STRING_DTOR: u32 = 0x0040_37d0;
const STRING_COPY_FROM: u32 = 0x0040_47f0;
const STRING_SET: u32 = 0x0050_1c10;
const STRING_CLEAR_OR_SET: u32 = 0x0043_8390;
const NOTHING_1: u32 = 0x0048_3710;
const SIMPLE_LIST_CTOR: u32 = 0x0096_a2d0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn map_page(e: &mut Engine, addr: u32) {
    let page = addr & !0xfff;
    if !e.mem.is_mapped(page) {
        e.map(page, 0x1000);
    }
}

#[test]
fn animating_text_reset_copies_defaults_and_clears_fields() {
    Diff::new(entry!(
        0x006f_fe10,
        unplaced_a_012::animating_text_reset(Ptr)
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        map_page(e, ANIMATING_TEXT_DEFAULTS);
        e.mem.set_u32(ANIMATING_TEXT_DEFAULTS, 0x19);
        e.mem.set_u32(ANIMATING_TEXT_DEFAULTS + 4, 0x2ee);
        e.mem.set_u32(ANIMATING_TEXT_DEFAULTS + 8, 0x1f4);
        let this = e.mem.alloc(0x30);
        e.mem.write(this, &[0x6b; 0x30]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn animating_text_set_pair_writes_offsets_8_and_c() {
    Diff::new(entry!(
        0x006f_fe80,
        unplaced_a_012::animating_text_set_pair(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x14);
        e.mem.write(this, &[0x6b; 0x14]);
        if case.word(0) == 0 {
            vec![this, 0x1122_3344, 0x5566_7788]
        } else {
            vec![this, 0, 0xffff_ffff]
        }
    })
    .run()
    .assert_same();
}

fn setup_menu_page_stubs(e: &mut Engine, open_class: u32, tile_has_menu: bool) {
    e.register_double(TILE_GET_MENU_BY_CLASS, move |_, a| {
        if a[0] == open_class {
            ret(a[0] + 0x2000)
        } else {
            ret(0)
        }
    });
    e.register_double(TILE_GET_MENU, move |_, a| {
        if tile_has_menu {
            ret(a[0] + 0x1000)
        } else {
            ret(0)
        }
    });
    for addr in [STATS_SET_PAGE, INTERFACE_706A40, INTERFACE_7069F0] {
        e.register(addr, nothing);
    }
}

#[test]
fn set_stats_page_byte_handles_closed_null_menu_and_open() {
    Diff::new(entry!(
        0x0070_b790,
        unplaced_a_012::set_stats_page_byte(Ptr, u8)
    ))
    .family_with_doubles(&INTERFACE)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        match mode {
            0 => setup_menu_page_stubs(e, 0, false),
            1 => setup_menu_page_stubs(e, 0x3eb, false),
            _ => setup_menu_page_stubs(e, 0x3eb, true),
        }
        let this = e.mem.alloc(0x20);
        e.mem.write(this, &[0x6b; 0x20]);
        let byte = if mode == 3 { 0xfe } else { 0x03 };
        vec![this, byte]
    })
    .run()
    .assert_same();
}

#[test]
fn stats_menu_set_page_byte_sign_extends_value() {
    Diff::new(entry!(
        0x0070_b7f0,
        unplaced_a_012::stats_menu_set_page_byte(Ptr, u8)
    ))
    .family_with_doubles(&INTERFACE)
    .inputs(&[Input::Of(&[0, 2, 0x7f, 0x80, 0xff])])
    .setup(|e, case| {
        e.register(STATS_SET_PAGE, nothing);
        let menu = e.mem.alloc(0x10);
        vec![menu, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_inventory_page_byte_handles_closed_and_open() {
    Diff::new(entry!(
        0x0070_b810,
        unplaced_a_012::set_inventory_page_byte(Ptr, u8)
    ))
    .family_with_doubles(&INTERFACE)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        match mode {
            0 => setup_menu_page_stubs(e, 0, false),
            1 => setup_menu_page_stubs(e, 0x3ea, false),
            _ => setup_menu_page_stubs(e, 0x3ea, true),
        }
        let this = e.mem.alloc(0x20);
        e.mem.write(this, &[0x6b; 0x20]);
        let byte = if mode == 3 { 0x81 } else { 0x04 };
        vec![this, byte]
    })
    .run()
    .assert_same();
}

#[test]
fn set_map_page_byte_handles_closed_and_open() {
    Diff::new(entry!(
        0x0070_b870,
        unplaced_a_012::set_map_page_byte(Ptr, u8)
    ))
    .family_with_doubles(&INTERFACE)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        match mode {
            0 => setup_menu_page_stubs(e, 0, false),
            1 => setup_menu_page_stubs(e, 0x3ff, false),
            _ => setup_menu_page_stubs(e, 0x3ff, true),
        }
        let this = e.mem.alloc(0x20);
        e.mem.write(this, &[0x6b; 0x20]);
        let byte = if mode == 3 { 0xf0 } else { 0x02 };
        vec![this, byte]
    })
    .run()
    .assert_same();
}

#[test]
fn menu_page_noop_has_no_side_effects() {
    Diff::new(entry!(
        0x0070_b8d0,
        unplaced_a_012::menu_page_noop(Ptr, u32)
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1, 0x3eb])])
    .setup(|e, case| vec![e.mem.alloc(8), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn is_interface_state_nonzero_checks_global_word() {
    Diff::new(entry!(
        0x0070_ec00,
        unplaced_a_012::is_interface_state_nonzero() -> u32
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1, 0x100, 0x8000_0000])])
    .setup(|e, case| {
        map_page(e, STATE_WORD_GLOBAL);
        e.mem.set_u32(STATE_WORD_GLOBAL, case.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn truncated_float_at_44_calls_ftol2_across_rounding_modes() {
    const INPUTS: &[u32] = &[
        (-7.75f32).to_bits(),
        13.375f32.to_bits(),
        (-0.9999f32).to_bits(),
        12345.678f32.to_bits(),
        0x7f80_0001, // sNaN
        0x8000_0000, // -0.0
    ];
    Diff::new(entry!(
        0x0070_ec70,
        unplaced_a_012::truncated_float_at_44(Ptr) -> i32
    ))
    .family(&INTERFACE)
    .family(&crt::CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(INPUTS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_page(e, crt::SSE2_AVAILABLE);
        e.mem.set_u32(crt::SSE2_AVAILABLE, case.word(1));
        let this = e.mem.alloc(0x4c);
        e.mem.write(this, &[0x6b; 0x4c]);
        e.mem.set_u32(this + 0x44, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cursor_scale_ratio_divides_asymmetric_floats_across_rounding_modes() {
    const PAIRS: &[(f32, f32)] = &[
        (1280.375, 720.125),
        (1366.25, 768.3),
        (-1920.75, 1080.7),
        (7.125, 3.0),
        (1.0, 0.0),
        (-0.0, 3.7),
    ];
    Diff::new(entry!(
        0x0070_ecb0,
        unplaced_a_012::cursor_scale_ratio() -> f32
    ))
    .family_with_doubles(&INTERFACE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(move |e, case| {
        let (num, den) = PAIRS[case.word(0) as usize];
        e.register_double(REAL_HEIGHT_FN, move |_, _| Ret {
            st0: f64::from(num),
            ..Ret::default()
        });
        e.register_double(SCREEN_HEIGHT_FN, move |_, _| Ret {
            st0: f64::from(den),
            ..Ret::default()
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn has_flag_bit2_at_14c_tests_only_bit_2() {
    Diff::new(entry!(
        0x0070_ecf0,
        unplaced_a_012::has_flag_bit2_at_14c(Ptr) -> bool
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 4, !4u32, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x154);
        e.mem.write(this, &[0x6b; 0x154]);
        e.mem.set_u32(this + 0x14c, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn get_and_set_interface_flag_byte_match_translation() {
    Diff::new(entry!(
        0x0070_ed10,
        unplaced_a_012::get_interface_flag_byte() -> u8
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1, 0x42, 0xff])])
    .setup(|e, case| {
        map_page(e, FLAG_BYTE_GLOBAL);
        e.mem.set_u8(FLAG_BYTE_GLOBAL, case.word(0) as u8);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0070_ed20,
        unplaced_a_012::set_interface_flag_byte(u8)
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1, 0x1234_5678, 0xff])])
    .setup(|e, case| {
        map_page(e, FLAG_BYTE_GLOBAL);
        e.mem.write(FLAG_BYTE_GLOBAL - 1, &[0x6b; 4]);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn has_active_object_flag_checks_pointer_and_byte() {
    Diff::new(entry!(
        0x0070_ed80,
        unplaced_a_012::has_active_object_flag() -> bool
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_page(e, OBJECT_PTR_GLOBAL);
        match case.word(0) {
            0 => e.mem.set_u32(OBJECT_PTR_GLOBAL, 0),
            1 => {
                let obj = e.mem.alloc(0x2b0);
                e.mem.write(obj, &[0x6b; 0x2b0]);
                e.mem.set_u8(obj + 0x2a0, 0);
                e.mem.set_u32(OBJECT_PTR_GLOBAL, obj);
            }
            _ => {
                let obj = e.mem.alloc(0x2b0);
                e.mem.write(obj, &[0x6b; 0x2b0]);
                e.mem.set_u8(obj + 0x2a0, 3);
                e.mem.set_u32(OBJECT_PTR_GLOBAL, obj);
            }
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn constant_menu_id_3f5_returns_constant() {
    Diff::new(entry!(
        0x0070_ede0,
        unplaced_a_012::constant_menu_id_3f5() -> u32
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0])])
    .setup(|_, _| vec![])
    .run()
    .assert_same();
}

#[test]
fn byte_at_1b50_and_bit3_at_4_read_exact_fields() {
    Diff::new(entry!(
        0x0071_1d60,
        unplaced_a_012::byte_at_1b50(Ptr) -> u8
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 3, 0xfe])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x1b60);
        e.mem.write(this, &[0x6b; 0x1b60]);
        e.mem.set_u8(this + 0x1b50, case.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1e00,
        unplaced_a_012::has_flag_bit3_at_4(Ptr) -> u32
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 8, !8u32, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        e.mem.write(this, &[0x6b; 0x10]);
        e.mem.set_u32(this + 4, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn foreground_mouse_settings_read_and_quiet_floats() {
    const VALUES: &[u32] = &[
        1.375f32.to_bits(),
        (-0.3125f32).to_bits(),
        0x7f80_0005, // sNaN
        0x8000_0000, // -0.0
    ];
    let setup_setting = |setting_addr: u32| {
        move |e: &mut Engine, case: &engine_core::typed::diff::Case| {
            map_page(e, setting_addr);
            e.mem.set_u32(setting_addr + 4, case.word(0));
            e.register(SETTING_FLOAT, |_, a| ret(a[0] + 4));
            vec![0x1234]
        }
    };

    Diff::new(entry!(
        0x0071_1d80,
        unplaced_a_012::foreground_mouse_mult(Ptr) -> f32
    ))
    .family(&INTERFACE)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VALUES)])
    .setup(setup_setting(MOUSE_MULT_SETTING))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1da0,
        unplaced_a_012::foreground_mouse_base(Ptr) -> f32
    ))
    .family(&INTERFACE)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VALUES)])
    .setup(setup_setting(MOUSE_BASE_SETTING))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1dc0,
        unplaced_a_012::foreground_mouse_accel_top(Ptr) -> f32
    ))
    .family(&INTERFACE)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VALUES)])
    .setup(setup_setting(MOUSE_ACCEL_TOP_SETTING))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1de0,
        unplaced_a_012::foreground_mouse_accel_base(Ptr) -> f32
    ))
    .family(&INTERFACE)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VALUES)])
    .setup(setup_setting(MOUSE_ACCEL_BASE_SETTING))
    .run()
    .assert_same();
}

#[test]
fn screen_half_extents_match_across_rounding_modes() {
    const SAMPLES: &[f32] = &[
        1280.375,
        -720.125,
        1366.7,
        0.333_333_34,
        -0.0,
        f32::from_bits(0x7fc0_1234),
    ];
    let make_setup = |callee: u32| {
        move |e: &mut Engine, case: &engine_core::typed::diff::Case| {
            map_page(e, DOUBLE_TWO);
            e.mem.set_u64(DOUBLE_TWO, 2.0f64.to_bits());
            // Both getters answer a single.
            let v = f64::from(SAMPLES[case.word(0) as usize]);
            e.register_double(callee, move |_, _| Ret {
                st0: v,
                ..Ret::default()
            });
            vec![]
        }
    };

    Diff::new(entry!(
        0x0071_1e20,
        unplaced_a_012::neg_half_screen_width() -> f32
    ))
    .family_with_doubles(&INTERFACE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(make_setup(SCREEN_WIDTH_FN))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1e40,
        unplaced_a_012::half_screen_width() -> f32
    ))
    .family_with_doubles(&INTERFACE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(make_setup(SCREEN_WIDTH_FN))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1e60,
        unplaced_a_012::neg_half_screen_height() -> f32
    ))
    .family_with_doubles(&INTERFACE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(make_setup(SCREEN_HEIGHT_FN))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_1e80,
        unplaced_a_012::half_screen_height() -> f32
    ))
    .family_with_doubles(&INTERFACE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(make_setup(SCREEN_HEIGHT_FN))
    .run()
    .assert_same();
}

#[test]
fn interface_manager_update_fades_covers_all_kinds_water_and_settle_paths() {
    let fade_calls = Arc::new(AtomicUsize::new(0));
    let fade_calls_setup = fade_calls.clone();

    Diff::new(entry!(
        0x0071_1ea0,
        unplaced_a_012::interface_manager_update_fades(Ptr)
    ))
    .family_with_doubles(&forms::FORMS)
    .family_with_doubles(&INTERFACE)
    .family(&leaf::LEAVES)
    .family_with_doubles(&scene::SCENE)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&pathing::PATHING)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .setup(move |e, case| {
        let scenario = case.word(0);
        for addr in [
            SCOPE_ENTER,
            SCOPE_LEAVE,
            RECOMPUTE_PACKING,
            CLEAR_KEYSTROKES,
            SET_APP_CULLED,
            UPDATE_TILE,
            DOOMED_DTOR_FN,
        ] {
            e.register(addr, nothing);
        }
        let saved = e.mem.alloc(4);
        e.mem.set_u32(saved, 0);
        e.register_double(TILE_SET_INT, move |e, _| {
            if scenario == 12 {
                e.mem.set_u16(saved, engine_core::x87::control_word());
                engine_core::x87::set_control_word(0x047f);
            }
            Ret::default()
        });
        let fc = fade_calls_setup.clone();
        e.register_double(RECURSIVE_FADE, move |e, a| {
            if scenario == 12 {
                engine_core::x87::set_control_word(e.mem.u16(saved));
                assert_eq!(a[2], 1.0f32.to_bits() - 1);
            }
            fc.fetch_add(1, Ordering::Relaxed);
            Ret::default()
        });
        map_page(e, DOUBLE_ONE);
        e.mem.set_u64(DOUBLE_ONE, 1.0f64.to_bits());
        for addr in [MAIN_OBJECT_GLOBAL, TES_GLOBAL, FADE_STATE_GLOBAL] {
            map_page(e, addr);
        }
        let main_obj = e.mem.alloc(0x10);
        let tes_obj = e.mem.alloc(0x10);
        let img_mgr = e.mem.alloc(0x40);
        let entry15 = e.mem.alloc(0x64);
        e.mem.write(entry15, &[0x6b; 0x64]);
        e.mem.set_u8(entry15 + 0x60, 1);
        e.mem.set_u32(img_mgr + 4 * 15, entry15);
        e.mem.set_u32(MAIN_OBJECT_GLOBAL, main_obj);
        e.mem.set_u32(TES_GLOBAL, tes_obj);
        e.mem.set_u32(FADE_STATE_GLOBAL, 0);

        e.register(MAIN_CONTROLS, |_, _| ret(0x0361_0000));
        e.register_double(IMAGE_SPACE_MGR, move |_, _| {
            assert_ne!(scenario, 12);
            ret(img_mgr)
        });
        e.register(ENTRY_FOR_INDEX, |e, a| ret(e.mem.u32(a[0] + 4 * a[1])));
        e.register(TILE_NODE, |_, a| ret(a[0] + 0x10));
        e.register(MENU_FADE_VALUE, |e, a| Ret {
            st0: f64::from(e.mem.f32(a[0] + 8)),
            ..Ret::default()
        });
        e.register(MENU_FADE_KIND, |e, a| ret(e.mem.u32(a[0] + 0xc)));
        e.register(FADE_ABS, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0]).abs()),
            ..Ret::default()
        });
        e.put_vtable(DOOMED_VTABLE, &[DOOMED_DTOR_FN]);

        // Menu, water and cursor state combinations:
        // 0: kind 2 unfinished (fractional 0.3125), water true (top=0, first=0), state 4 unsettled
        // 1: kind 2 finished, trait 0x1772 false, water true (first=0x3e9, second=0), state 4 settled + platform_swap false
        // 2: kind 2 finished, trait 0x1772 true -> deletes tile and breaks loop before 2nd item
        // 3: kind 8 finished, water true (top=0x3ee, first=0x3ee), state 4 settled + platform_swap true + 0x7d=1
        // 4: kind 8 unfinished (fractional 0.13333334), water true (top=0x3f0, first=0x3e9, second=0x3f0), state 4 settled via TES_RUNNING_TESTS=true, platform_swap true + 0x7d=0
        // 5: kind 8 finished, water false, plus skipped items (null tile, skipped by 00712380, unknown kind 4)
        // 6: kind 2 unfinished (0.731), water false, state != 4
        // 7: kind 2 finished, trait 0x1772 false, water false, state 4 settled
        let (top, first_s, second_s) = match scenario {
            0 => (0u32, 0u32, 0u32),
            1 => (0x3ee, 0x3e9, 0),
            2 => (0, 0, 0),
            3 => (0x3ee, 0x3ee, 0),
            4 => (0x3f0, 0x3e9, 0x3f0),
            5 => (0x3e9, 0x3e9, 0),
            6 => (0x3ee, 0x3ef, 0x3f0),
            8 => (0, 0x3ee, 0x3ef),
            9 => (0x3ef, 0, 0),
            10 => (0x3ee, 0x3ef, 0x3ee),
            // Nonempty first entry, empty second, and no water menu.
            12 => (0x3ee, 0x3ef, 0),
            _ => (0x3ee, 0x3ef, 0x3f0),
        };
        e.register_double(ENTER_STACK_TOP, move |_, _| ret(top));
        e.register_double(ENTER_STACK, move |_, a| {
            ret(if a[1] == 0 { first_s } else { second_s })
        });
        e.register_double(TILE_IS_TRUE, move |e, a| {
            if scenario == 9 {
                let menu = e.mem.u32(a[0] + 0x10);
                e.mem.set_u32(menu + 4, 0);
            }
            ret(u32::from(matches!(scenario, 2 | 9)))
        });
        let tes_tests = scenario == 4;
        e.register_double(TES_RUNNING_TESTS, move |_, _| ret(u32::from(tes_tests)));
        let swap = scenario == 3 || scenario == 4;
        e.register_double(PLATFORM_SWAP, move |_, _| ret(u32::from(swap)));

        // Helper to build a (tile, menu) pair where menu+4 = tile, menu+8 = fade_val, menu+0xc = kind.
        // tile+0x34 = skip flag.
        let mut items = Vec::new();
        if scenario == 5 {
            items.push(0);
            let orphan = e.mem.alloc(0x20);
            e.mem.set_u32(orphan + 0x10, 0);
            items.push(orphan);
        }
        let mut add_item = |e: &mut Engine, fade: f32, kind: u32, skip: u8, has_tile: bool| {
            let menu = e.mem.alloc(0x20);
            let tile = e.mem.alloc(0x40);
            e.mem.write(menu, &[0x6b; 0x20]);
            e.mem.write(tile, &[0x6b; 0x40]);
            e.mem.set_u32(tile, DOOMED_VTABLE);
            e.mem.set_u8(tile + 0x34, skip);
            e.mem.set_u32(tile + 0x10, menu);
            e.mem.set_u32(menu + 4, if has_tile { tile } else { 0 });
            e.mem.set_f32(menu + 8, fade);
            e.mem.set_u32(menu + 0xc, kind);
            items.push(tile);
        };

        match scenario {
            0 => {
                add_item(e, 0.3125, 2, 0, true);
                add_item(e, 1.0e-8, 2, 0, true);
            }
            1 => add_item(e, 1.0, 2, 0, true),
            2 => {
                add_item(e, 1.0, 2, 0, true);
                add_item(e, 0.45, 8, 0, true);
            }
            3 => add_item(e, 1.0, 8, 0, true),
            4 => add_item(e, 0.133_333_34, 8, 0, true),
            5 => {
                // Include skipped items + unknown kind + active item.
                add_item(e, 0.5, 2, 0, false); // menu with null menu_tile
                add_item(e, 0.5, 2, 1, true); // skipped by 00712380
                add_item(e, 0.5, 4, 0, true); // unknown kind
                add_item(e, 1.0, 8, 0, true);
            }
            6 => add_item(e, 0.731, 2, 0, true),
            8 => add_item(e, -0.4375, 8, 0, true),
            10 => add_item(e, 0.6875, 8, 0, true),
            12 => add_item(e, 1.0e-8, 2, 0, true),
            11 => {} // Empty list still settles the cursor.
            _ => add_item(e, 1.0, 2, 0, true),
        }

        e.register(TILE_GET_MENU, |e, a| ret(e.mem.u32(a[0] + 0x10)));
        e.register(TILE_SKIP, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x34))));

        // Build linked list nodes: [next, prev, tile] (NiTListItem: +0 next, +8 item).
        let mut head = 0u32;
        for tile in items.iter().rev() {
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node, head);
            e.mem.set_u32(node + 4, 0);
            e.mem.set_u32(node + 8, *tile);
            head = node;
        }
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(holder + 4, head);
        e.register_double(MENU_LIST_HOLDER, move |_, _| ret(holder));
        e.register(LIST_STEP, |e, a| {
            let cur = e.mem.u32(a[1]);
            let next = e.mem.u32(cur);
            e.mem.set_u32(a[1], next);
            ret(cur + 8)
        });

        let manager = e.mem.alloc(0x160);
        e.mem.write(manager, &[0x6b; 0x160]);
        let cursor = e.mem.alloc(0x20);
        e.mem.set_u32(manager + 0x28, cursor);
        e.mem
            .set_u32(manager + 0xc, if scenario == 6 { 2 } else { 4 });
        e.mem.set_u8(manager + 0x7d, u8::from(scenario == 3));
        e.mem.set_u32(manager + 0x14c, 0x55);
        vec![manager]
    })
    .run()
    .assert_same();
    // Loop ran across all scenarios and control words.
    assert!(fade_calls.load(Ordering::Relaxed) >= 8 * 5);
}

#[test]
fn entry15_setters_and_direct_store_match_with_snan_quieting() {
    let setup_holder = |e: &mut Engine, flag: u8| -> (u32, u32) {
        e.register(ENTRY_FOR_INDEX, |e, a| ret(e.mem.u32(a[0] + 4 * a[1])));
        let holder = e.mem.alloc(0x44);
        let entry = e.mem.alloc(0x68);
        e.mem.write(entry, &[0x6b; 0x68]);
        e.mem.set_u8(entry + 0x60, flag);
        e.mem.set_u32(holder + 4 * 15, entry);
        (holder, entry)
    };

    Diff::new(entry!(
        0x0071_23a0,
        unplaced_a_012::entry15_set_flag(Ptr, u8)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1, 0x5a])])
    .setup(move |e, case| {
        let (holder, _) = setup_holder(e, 0);
        vec![holder, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_23d0,
        unplaced_a_012::entry_store_flag(Ptr, u8)
    ))
    .family(&INTERFACE)
    .inputs(&[Input::Of(&[0, 1, 0xa5])])
    .setup(|e, case| {
        let entry = e.mem.alloc(0x68);
        e.mem.write(entry, &[0x6b; 0x68]);
        vec![entry, case.word(0)]
    })
    .run()
    .assert_same();

    const FLOAT_BITS: &[u32] = &[
        2.375f32.to_bits(),
        (-0.3125f32).to_bits(),
        0x7f80_0001, // sNaN
        0x7fc0_0007, // qNaN
    ];

    Diff::new(entry!(
        0x0071_23f0,
        unplaced_a_012::entry15_set_float(Ptr, f32)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(FLOAT_BITS)])
    .setup(move |e, case| {
        let (holder, _) = setup_holder(e, case.word(0) as u8);
        vec![holder, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_2420,
        unplaced_a_012::entry_store_float(Ptr, f32)
    ))
    .family(&INTERFACE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(FLOAT_BITS)])
    .setup(|e, case| {
        let entry = e.mem.alloc(0x68);
        e.mem.write(entry, &[0x6b; 0x68]);
        e.mem.set_u8(entry + 0x60, case.word(0) as u8);
        vec![entry, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn menu_packer_dump_forward_preserves_full_ret() {
    Diff::new(entry!(
        0x0071_7e30,
        unplaced_a_012::menu_packer_dump_forward(Ptr) -> Ret
    ))
    .family_with_doubles(&INTERFACE)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .family(&scene::SCENE)
    .family(&cell_refs::CELL_REFS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x180);
        let packer = super::packing::packer_fixture(e, c.word(0) as u16);
        e.register_double(MEMBER_OBJECT_GETTER, move |_, a| {
            assert_eq!(a[0], this + 0x178);
            ret(packer)
        });
        e.register_double(0x0070_3c00, |_, a| Ret {
            eax: a[0] ^ 0x55aa,
            edx: 0x1234_5678,
            st0: 3.125,
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn log_set_file_name_copies_or_clears() {
    Diff::new(entry!(
        0x0071_dd50,
        unplaced_a_012::log_set_file_name(Ptr, Ptr)
    ))
    .family(&INTERFACE)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x920);
        e.mem.write(this, &[0x6b; 0x920]);
        let name = if case.word(0) == 1 {
            let s = e.mem.alloc(16);
            e.mem.write(s, b"console.log\0");
            s
        } else {
            0
        };
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn log_append_line_covers_skip_open_fail_and_write() {
    Diff::new(entry!(
        0x0071_dd90,
        unplaced_a_012::log_append_line(Ptr, Ptr)
    ))
    .family(&INTERFACE)
    .family(&crt::CRT)
    .family_with_doubles(&archives::ARCHIVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let mode = case.word(0);
        for addr in [
            BS_FILE_CTOR,
            BS_FILE_SEEK,
            BS_FILE_WRITE,
            BS_FILE_CLOSE,
            BS_FILE_DTOR,
        ] {
            e.register(addr, nothing);
        }
        let open_ok = mode == 4;
        e.register_double(BS_FILE_OPEN, move |_, _| {
            ret(if open_ok { 0xffff_ff01 } else { 0xffff_ff00 })
        });
        map_page(e, SEEK_ORIGIN_GLOBAL);
        e.mem.set_u32(SEEK_ORIGIN_GLOBAL, 2);
        map_page(e, CRLF_BYTES);
        e.mem.write(CRLF_BYTES, b"\r\n");

        let this = e.mem.alloc(0x920);
        e.mem.write(this, &[0x6b; 0x920]);
        if mode == 0 {
            e.mem.set_u8(this + 0x810, 0);
        } else {
            e.mem.write(this + 0x810, b"out.log\0");
        }
        let text = match mode {
            1 => 0, // null text
            2 => {
                let empty = e.mem.alloc(4);
                e.mem.set_u8(empty, 0);
                empty
            }
            _ => {
                let msg = e.mem.alloc(16);
                e.mem.write(msg, b"hello world\0");
                msg
            }
        };
        vec![this, text]
    })
    .run()
    .assert_same();
}

fn setup_string_list_engine(e: &mut Engine, alloc_ok: bool) {
    e.register_double(OPERATOR_NEW, move |e, a| {
        if alloc_ok {
            let p = e.mem.alloc(a[0]);
            e.mem.write(p, &vec![0x6b; a[0] as usize]);
            ret(p)
        } else {
            ret(0)
        }
    });
    e.register(OPERATOR_DELETE, |e, a| {
        e.mem.write(a[0], &[0xdd; 0x10]);
        Ret::default()
    });
    e.register(STRING_CTOR, |e, a| {
        e.mem.set_u64(a[0], 0);
        ret(a[0])
    });
    e.register(STRING_DTOR, |e, a| {
        e.mem.set_u64(a[0], 0);
        Ret::default()
    });
    e.register(STRING_SET, |e, a| {
        let length = if e.mem.u8(a[1]) == b'f' { 5 } else { 4 };
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u16(a[0] + 4, length);
        e.mem.set_u16(a[0] + 6, length + 1);
        ret(a[0])
    });
    e.register(STRING_CLEAR_OR_SET, |e, a| {
        e.mem.set_u64(a[0], 0);
        Ret::default()
    });
    e.register(NOTHING_1, nothing);
    e.register(STRING_COPY_FROM, |e, a| {
        let data = e.mem.u64(a[1]);
        e.mem.set_u64(a[0], data);
        ret(a[0])
    });
}

fn make_string_list(e: &mut Engine, n: usize) -> u32 {
    let list = e.mem.alloc(0x10);
    e.mem.write(list, &[0x6b; 0x10]);
    let nodes: Vec<u32> = (0..n)
        .map(|i| {
            let p = e.mem.alloc(0x10);
            e.mem.write(p, &[0x6b; 0x10]);
            e.mem.set_u32(p + 8, 0x1000 + i as u32);
            p
        })
        .collect();
    for (i, node) in nodes.iter().enumerate() {
        let next = nodes.get(i + 1).copied().unwrap_or(0);
        let prev = if i == 0 { 0 } else { nodes[i - 1] };
        e.mem.set_u32(*node, next);
        e.mem.set_u32(*node + 4, prev);
    }
    e.mem.set_u32(list, nodes.first().copied().unwrap_or(0));
    e.mem.set_u32(list + 4, nodes.last().copied().unwrap_or(0));
    e.mem.set_u32(list + 8, n as u32);
    list
}

#[test]
fn string_list_dtor_and_clear_free_multi_node_lists() {
    let free_calls = Arc::new(AtomicUsize::new(0));
    let free_calls_setup = free_calls.clone();

    Diff::new(entry!(
        0x0071_dec0,
        unplaced_a_012::string_list_dtor(Ptr<NiTPointerList>)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&dispatch::DISPATCH)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        setup_string_list_engine(e, true);
        let list = make_string_list(e, case.word(0) as usize);
        vec![list]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e070,
        unplaced_a_012::string_list_clear(Ptr<NiTPointerList>)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(move |e, case| {
        setup_string_list_engine(e, true);
        let fc = free_calls_setup.clone();
        e.register_double(OPERATOR_DELETE, move |e, a| {
            e.mem.write(a[0], &[0xdd; 0x10]);
            fc.fetch_add(1, Ordering::Relaxed);
            Ret::default()
        });
        let list = make_string_list(e, case.word(0) as usize);
        vec![list]
    })
    .run()
    .assert_same();
    assert!(free_calls.load(Ordering::Relaxed) >= 6);
}

#[test]
fn string_list_push_front_and_back_allocate_and_insert() {
    Diff::new(entry!(
        0x0071_df20,
        unplaced_a_012::string_list_push_front(Ptr<NiTPointerList>, Ptr)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&forms::FORMS)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_string_list_engine(e, true);
        let list = make_string_list(e, case.word(0) as usize);
        let text = e.mem.alloc(8);
        e.mem.write(text, b"front\0");
        vec![list, text]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_df60,
        unplaced_a_012::string_list_push_back(Ptr<NiTPointerList>, Ptr)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&forms::FORMS)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_string_list_engine(e, true);
        let list = make_string_list(e, case.word(0) as usize);
        let text = e.mem.alloc(8);
        e.mem.write(text, b"back\0");
        vec![list, text]
    })
    .run()
    .assert_same();
}

#[test]
fn string_list_pop_head_covers_single_and_multi_node() {
    Diff::new(entry!(
        0x0071_dfa0,
        unplaced_a_012::string_list_pop_head(Ptr<NiTPointerList>, Ptr) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[1, 3])])
    .setup(|e, case| {
        setup_string_list_engine(e, true);
        let list = make_string_list(e, case.word(0) as usize);
        e.register_double(OPERATOR_DELETE, move |e, a| {
            // Invalidate the text and change the count before the caller decrements it.
            e.mem.write(a[0], &[0xdd; 0x10]);
            e.mem.set_u32(list + 8, 17);
            Ret::default()
        });
        let out = e.mem.alloc(8);
        e.mem.write(out, &[0x6b; 8]);
        vec![list, out]
    })
    .run()
    .assert_same();
}

#[test]
fn string_list_node_allocator_and_lifecycle_helpers_match() {
    Diff::new(entry!(
        0x0071_e0d0,
        unplaced_a_012::string_list_new_node(Ptr<NiTPointerList>) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_string_list_engine(e, case.word(0) == 1);
        let list = make_string_list(e, 0);
        vec![list]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e0f0,
        unplaced_a_012::string_list_free_node(Ptr<NiTPointerList>, Ptr)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_string_list_engine(e, true);
        let list = make_string_list(e, 1);
        let node = e.mem.alloc(0x10);
        vec![list, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e120,
        unplaced_a_012::string_list_alloc_node(Ptr) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_string_list_engine(e, case.word(0) == 1);
        vec![0x0362_0000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e1a0,
        unplaced_a_012::string_list_delete_node(Ptr, Ptr)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_string_list_engine(e, true);
        let node = if case.word(0) == 1 {
            e.mem.alloc(0x10)
        } else {
            0
        };
        vec![0x0362_0000, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e1e0,
        unplaced_a_012::string_list_node_ctor(Ptr) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_string_list_engine(e, true);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e200,
        unplaced_a_012::string_list_node_scalar_delete(Ptr, u32) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_string_list_engine(e, true);
        vec![e.mem.alloc(0x10), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e230,
        unplaced_a_012::string_list_node_init_text(Ptr) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_string_list_engine(e, true);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e250,
        unplaced_a_012::string_list_node_dtor(Ptr)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_string_list_engine(e, true);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0071_e270,
        unplaced_a_012::string_list_node_drop_text(Ptr)
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_string_list_engine(e, true);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn font_text_data_ctor_initializes_members_and_metrics() {
    Diff::new(entry!(
        0x0075_9330,
        unplaced_a_012::font_text_data_ctor(Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&INTERFACE)
    .family_with_doubles(&magic::MAGIC)
    .family_with_doubles(&ai::AI)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_page(e, 0x0101_1584);
        e.mem.set_u8(0x0101_1584, 0);
        for addr in [STRING_CTOR, SIMPLE_LIST_CTOR, STRING_CLEAR_OR_SET] {
            e.register(addr, nothing);
        }
        let this = e.mem.alloc(0x2c);
        e.mem.write(this, &[0x6b; 0x2c]);
        if case.word(0) == 0 {
            vec![this, 320, 240, 1, 9, 0x17c]
        } else {
            vec![this, 0, 0, 0, 0, 0x0a]
        }
    })
    .run()
    .assert_same();
}
