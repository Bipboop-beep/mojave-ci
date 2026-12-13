use super::{c4_args, c4_object, c4_parse};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::{
    interface::INTERFACE,
    pathing,
    scripts::{commands::ScriptArgs, parameter_commands as commands, SCRIPTS},
};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const PLAYER: u32 = 0x011d_ea3c;
const WORDS: usize = 4;
const PARAMETER_CASES: &[[u32; WORDS]] = &[
    [0; WORDS],
    [0; WORDS],
    [0, 1, 0, 0],
    [1, 0, 1, 0],
    [1, 1, 1, 1],
    [0xfffe_0011, 2, 0x8001_0041, 0x3f80_0001],
    [u32::MAX, u32::MAX, u32::MAX, u32::MAX],
    [0xffff, 3, 0x7fff_ff01, 0x4040_0000],
    [0x1_0000, 0x101, 2, 3],
    [0x3f80_0001, 0x4000_0001, 0xbf80_0001, 0x3e80_0001],
    [0x8000_0000, 0x7fc0_0001, 0x3f00_0000, 1],
    [0x7f80_0001, 0xff80_0001, 0x7f80_0001, 0xff80_0001],
];

/// Each case picks one row of [`PARAMETER_CASES`].
const CASES: &[Input] = &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])];

/// The C runtime's `sqrt` (`00ec6054`) and `fabs` (`00ec6cde`), which `004019d0` and `00408860` call
/// with the float widened to a double (`fstp QWORD PTR [esp]` at 004019da and 0040886a): the same
/// answer on both sides, so the commands' own rounding and stores are what compare.
fn crt_math(e: &mut Engine) {
    const SQRT: u32 = 0x00ec_6054;
    const FABS: u32 = 0x00ec_6cde;
    fn double(a: &[u32]) -> f64 {
        f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << u32::BITS))
    }
    e.register(SQRT, |_, a| Ret {
        st0: double(a).sqrt(),
        ..Ret::default()
    });
    e.register(FABS, |_, a| Ret {
        st0: double(a).abs(),
        ..Ret::default()
    });
}

// Failure, optional defaults and successful writes share the same eight-word script frame.
fn frame(e: &mut Engine, case: &Case, count: usize, calls: &[u32]) -> Vec<u32> {
    const FAILED: usize = 0;
    const DEFAULTS: usize = 1;
    const REFERENCE: u32 = 0x1020_3040;
    const PLAYER_REFERENCE: u32 = 0x1122_3344;
    let which = case.word(0) as usize;
    let words = &PARAMETER_CASES[which];
    let has_reference = which != FAILED && which != 2;
    let reference = if has_reference { REFERENCE } else { 0 };
    let args = c4_args(e, reference);
    let player = if has_reference { PLAYER_REFERENCE } else { 0 };
    e.map(PLAYER, 4);
    e.mem.set_u32(PLAYER, player);
    let outs = if which == DEFAULTS {
        &[][..]
    } else {
        &words[..count]
    };
    c4_parse(e, which != FAILED, outs);
    let answer = match which {
        0 | 1 | 3 => 0u32,
        4 => 1,
        _ => 0x8754_32fe,
    };
    for &address in calls {
        e.register_double(address, move |_, _| answer.into_ret());
    }
    args
}

#[test]
fn script_force_weather() {
    const CALLS: &[u32] = &[0x0046_dd00, 0x0063_d0e0];
    Diff::new(entry!(0x005b_7660, commands::script_force_weather(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_apply_image_space_modifier() {
    const CALLS: &[u32] = &[0x0052_99a0];
    Diff::new(entry!(0x005b_76f0, commands::script_apply_image_space_modifier(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_remove_image_space_modifier() {
    const CALLS: &[u32] = &[0x0052_9c90];
    Diff::new(
        entry!(0x005b_7760, commands::script_remove_image_space_modifier(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| frame(e, case, 2, CALLS))
    .run()
    .assert_same();
}

#[test]
fn script_set_cell_extra_form() {
    const CALLS: &[u32] = &[0x0054_7750];
    Diff::new(entry!(0x005b_77c0, commands::script_set_cell_extra_form(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

const SKIN_HOLDER: u32 = 0x011d_ae5c;
const WORD: u32 = 4;

fn set_skin(e: &mut Engine, skin: u32) {
    e.map(SKIN_HOLDER, WORD);
    e.mem.set_u32(SKIN_HOLDER, skin);
}

#[test]
fn script_place_skin() {
    Diff::new(entry!(0x005b_b4f0, commands::script_place_skin(ScriptArgs) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(CASES)
        .setup(|e, case| {
            set_skin(e, 0);
            frame(e, case, WORDS, &[])
        })
        .run()
        .assert_same();
}

fn skin_with_bone(e: &mut Engine) -> u32 {
    const FIND_BONE_SLOT: u32 = 0x9c;
    const FIND_BONE: u32 = 0x0900_0100;
    const SETTING_VALUE: u32 = 0x0040_3e20;
    const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
    const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
    const UPDATE_DATA_INIT: u32 = 0x0043_d410;
    const UPDATE_OBJECT: u32 = 0x00a5_9c60;
    let skin = c4_object(e, WORD, &[(FIND_BONE_SLOT, FIND_BONE)]);
    set_skin(e, skin);
    let bone = e.mem.alloc(WORD);
    e.register_double(FIND_BONE, move |_, _| bone.into_ret());
    let setting = e.mem.alloc(WORD);
    e.mem.set_f32(setting, 2.0);
    e.register_double(SETTING_VALUE, move |_, _| setting.into_ret());
    e.register(FIXED_STRING_CONSTRUCT, |_, a| a[0].into_ret());
    for addr in [FIXED_STRING_DESTRUCT, UPDATE_DATA_INIT, UPDATE_OBJECT] {
        e.register(addr, |_, _| Ret::default());
    }
    bone
}

#[test]
fn place_skin_keeps_the_three_float_words_and_the_stepped_call() {
    const COMMAND: u32 = 0x005b_b4f0;
    const PLACE: u32 = 0x007e_4fe0;
    const SET_TRANSLATE: u32 = 0x004b_c1f0;
    const SET_SCALE: u32 = 0x0044_0490;
    // The command and ParseParameters.
    const BEFORE_PLACE: u64 = 2;
    // Four skin reads, four settings, two construct/find/destruct sequences,
    // translation, scale, update-data construction and update.
    const AFTER_PLACE: u64 = 4 + 4 + 2 * 3 + 4;
    for (mode, direct) in [
        ("off", false),
        ("off,scripts", false),
        ("scripts,interface,leaves", true),
    ] {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&SCRIPTS, &INTERFACE, &LEAVES], mode);
        let args = c4_args(&mut e, 0);
        c4_parse(
            &mut e,
            true,
            &[
                0.25f32.to_bits(),
                (-1.5f32).to_bits(),
                1.25f32.to_bits(),
                u32::MAX,
            ],
        );
        let bone = skin_with_bone(&mut e);
        let seen = e.mem.alloc(WORD);
        e.mem.set_u32(seen, 0);
        e.register_double(SET_TRANSLATE, move |e, a| {
            assert_eq!(
                a,
                &[
                    bone,
                    (-2.0f32).to_bits(),
                    3.5f32.to_bits(),
                    1.75f32.to_bits()
                ]
            );
            assert_eq!(e.mem.u32(seen), 0);
            e.mem.set_u32(seen, 1);
            Ret::default()
        });
        e.register_double(SET_SCALE, move |e, a| {
            assert_eq!(a, &[bone, 2.5f32.to_bits()]);
            assert_eq!(e.mem.u32(seen), 1);
            e.mem.set_u32(seen, 2);
            Ret::default()
        });
        assert_eq!(e.typed_direct(SCRIPTS.id, COMMAND), mode != "off");
        assert_eq!(e.typed_direct(INTERFACE.id, PLACE), direct);
        e.slice_left = BEFORE_PLACE;
        e.slice_hook = Some(|e, at| {
            assert_eq!(at, PLACE);
            e.slice_left = AFTER_PLACE;
        });
        assert!(e.call(COMMAND, &args).bool(), "{mode}");
        assert_eq!(e.slice_left, 0, "{mode}");
        assert_eq!(e.mem.u32(seen), 2, "{mode}");
    }
}

#[test]
fn script_parse_optional_word() {
    Diff::new(entry!(0x005b_c150, commands::script_parse_optional_word(ScriptArgs) -> bool))
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, &[]))
        .run()
        .assert_same();
}

#[test]
fn script_get_current_time() {
    const CALLS: &[u32] = &[0x0059_c8e0];
    Diff::new(entry!(0x005c_0db0, commands::script_get_current_time(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 0, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_get_seconds_passed() {
    const CALLS: &[u32] = &[0x0059_c430];
    Diff::new(entry!(0x005c_0dd0, commands::script_get_seconds_passed(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 0, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_update_audio_media() {
    const CALLS: &[u32] = &[0x0082_fb70, 0x0083_0010, 0x0083_04c0];
    Diff::new(entry!(0x005c_24b0, commands::script_update_audio_media(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_show() {
    const CALLS: &[u32] = &[0x0070_3c00];
    Diff::new(entry!(0x005c_3c90, commands::script_show(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_get_talked_to_pc_param() {
    const CALLS: &[u32] = &[0x0059_e0f0];
    Diff::new(entry!(0x005c_6f50, commands::script_get_talked_to_pc_param(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_get_stage_done() {
    const CALLS: &[u32] = &[0x0059_e490];
    Diff::new(entry!(0x005c_70d0, commands::script_get_stage_done(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_stage() {
    const CALLS: &[u32] = &[0x0060_d510];
    Diff::new(entry!(0x005c_7140, commands::script_set_stage(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_start_quest() {
    const CALLS: &[u32] = &[0x0060_c9c0];
    Diff::new(entry!(0x005c_71c0, commands::script_start_quest(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_stop_quest() {
    const CALLS: &[u32] = &[0x0060_c9c0];
    Diff::new(entry!(0x005c_7220, commands::script_stop_quest(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_complete_quest() {
    const CALLS: &[u32] = &[0x0060_ca30];
    Diff::new(entry!(0x005c_7280, commands::script_complete_quest(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_get_faction_rank_difference() {
    const CALLS: &[u32] = &[0x0059_e510];
    Diff::new(
        entry!(0x005c_72e0, commands::script_get_faction_rank_difference(ScriptArgs) -> bool),
    )
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| frame(e, case, 2, CALLS))
    .run()
    .assert_same();
}

#[test]
fn script_set_cell_flag_20() {
    const CALLS: &[u32] = &[0x0054_4340];
    Diff::new(entry!(0x005c_7660, commands::script_set_cell_flag_20(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_get_is_used_item_type() {
    const CALLS: &[u32] = &[0x0059_fa90];
    Diff::new(entry!(0x005c_7d00, commands::script_get_is_used_item_type(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_faction_reaction() {
    const CALLS: &[u32] = &[0x005f_d3d0];
    Diff::new(entry!(0x005c_80a0, commands::script_set_faction_reaction(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 3, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_modify_faction_reaction() {
    const CALLS: &[u32] = &[0x005f_d400];
    Diff::new(entry!(0x005c_82c0, commands::script_modify_faction_reaction(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 3, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_reference_flag_800000() {
    const CALLS: &[u32] = &[0x0048_4650];
    Diff::new(entry!(0x005c_e2f0, commands::script_set_reference_flag_800000(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_has_perk() {
    const CALLS: &[u32] = &[0x005a_4630];
    Diff::new(entry!(0x005d_4fa0, commands::script_has_perk(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_reward_karma() {
    const CALLS: &[u32] = &[0x0094_fd30];
    Diff::new(entry!(0x005d_51a0, commands::script_reward_karma(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_open_chargen_menu() {
    const CALLS: &[u32] = &[0x0070_62a0];
    Diff::new(entry!(0x005d_7290, commands::script_open_chargen_menu(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_open_chargen_menu_with_option() {
    const CALLS: &[u32] = &[0x0070_62a0];
    Diff::new(
        entry!(0x005d_72f0, commands::script_open_chargen_menu_with_option(ScriptArgs) -> bool),
    )
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| frame(e, case, 1, CALLS))
    .run()
    .assert_same();
}

#[test]
fn script_open_alternate_chargen_menu() {
    const CALLS: &[u32] = &[0x0070_62a0];
    Diff::new(
        entry!(0x005d_7350, commands::script_open_alternate_chargen_menu(ScriptArgs) -> bool),
    )
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| frame(e, case, 2, CALLS))
    .run()
    .assert_same();
}

#[test]
fn script_open_alternate_chargen_menu_with_option() {
    const CALLS: &[u32] = &[0x0070_62a0];
    Diff::new(
            entry!(0x005d_73d0, commands::script_open_alternate_chargen_menu_with_option(ScriptArgs) -> bool),
        )
.goes_by_address(CALLS)
.inputs(CASES)
.setup(|e, case| frame(e, case, 1, CALLS))
.run()
.assert_same();
}

#[test]
fn script_set_switch_flag() {
    const CALLS: &[u32] = &[0x005d_7930];
    Diff::new(entry!(0x005d_78c0, commands::script_set_switch_flag(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_start_radio_conversation() {
    const CALLS: &[u32] = &[0x0083_5be0];
    Diff::new(entry!(0x005d_82a0, commands::script_start_radio_conversation(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_clear_merchant_container() {
    const CALLS: &[u32] = &[0x0056_a9b0];
    Diff::new(entry!(0x005d_83b0, commands::script_clear_merchant_container(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 0, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_merchant_container() {
    const CALLS: &[u32] = &[0x0056_a9b0];
    Diff::new(entry!(0x005d_83d0, commands::script_set_merchant_container(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_add_screen_splatter() {
    const CALLS: &[u32] = &[0x004d_e8e0];
    Diff::new(entry!(0x005d_87a0, commands::script_add_screen_splatter(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 4, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_clear_faction_flag_10() {
    const CALLS: &[u32] = &[0x0047_eb90];
    Diff::new(entry!(0x005d_9500, commands::script_clear_faction_flag_10(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_force_active_quest() {
    const CALLS: &[u32] = &[0x0095_29d0];
    Diff::new(entry!(0x005d_9ac0, commands::script_force_active_quest(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_reset_quest() {
    const CALLS: &[u32] = &[0x0060_d720];
    Diff::new(entry!(0x005d_a180, commands::script_reset_quest(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_refresh_damaged_reference() {
    const CALLS: &[u32] = &[0x0047_7d10];
    Diff::new(entry!(0x005d_a260, commands::script_refresh_damaged_reference(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 0, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_young() {
    const CALLS: &[u32] = &[0x0096_9820];
    Diff::new(entry!(0x005d_a980, commands::script_set_player_young(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_toddler() {
    const CALLS: &[u32] = &[0x0096_97c0];
    Diff::new(entry!(0x005d_a9e0, commands::script_set_player_toddler(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_square_root() {
    Diff::new(entry!(0x005d_c350, commands::script_square_root(ScriptArgs) -> bool))
        .family(&pathing::PATHING)
        .translation_calls_plainly(&[0x0040_19d0])
        .goes_by_address(&[0x00ec_6054])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(CASES)
        .setup(|e, case| {
            crt_math(e);
            frame(e, case, 1, &[])
        })
        .run()
        .assert_same();
}

#[test]
fn script_absolute_value() {
    Diff::new(entry!(0x005d_c480, commands::script_absolute_value(ScriptArgs) -> bool))
        .family(&pathing::PATHING)
        .goes_by_address(&[0x00ec_6cde])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(CASES)
        .setup(|e, case| {
            crt_math(e);
            frame(e, case, 1, &[])
        })
        .run()
        .assert_same();
}

#[test]
fn script_reputation_title_index() {
    const CALLS: &[u32] = &[0x0061_6a90];
    Diff::new(entry!(0x005d_dc90, commands::script_reputation_title_index(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_first_short_setting() {
    const CALLS: &[u32] = &[0x005d_e240];
    Diff::new(entry!(0x005d_e1d0, commands::script_set_first_short_setting(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_second_short_setting() {
    const CALLS: &[u32] = &[0x005d_e2c0];
    Diff::new(entry!(0x005d_e250, commands::script_set_second_short_setting(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_task_thread_sleep() {
    const CALLS: &[u32] = &[0x005d_e410, 0x0070_3c00];
    Diff::new(entry!(0x005d_e3a0, commands::script_set_task_thread_sleep(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_task_thread_update_sleep() {
    const CALLS: &[u32] = &[0x005d_e490, 0x0070_3c00];
    Diff::new(
        entry!(0x005d_e420, commands::script_set_task_thread_update_sleep(ScriptArgs) -> bool),
    )
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| frame(e, case, 1, CALLS))
    .run()
    .assert_same();
}

#[test]
fn script_add_to_form_list() {
    const CALLS: &[u32] = &[0x0059_0010];
    Diff::new(entry!(0x005d_e600, commands::script_add_to_form_list(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 2, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_add_to_container() {
    const CALLS: &[u32] = &[0x0048_7a00];
    Diff::new(entry!(0x005d_e670, commands::script_add_to_container(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 3, CALLS))
        .run()
        .assert_same();
}

#[test]
fn script_set_flag_if_one() {
    const CALLS: &[u32] = &[0x005e_0080];
    Diff::new(entry!(0x005e_0020, commands::script_set_flag_if_one(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| frame(e, case, 1, CALLS))
        .run()
        .assert_same();
}
