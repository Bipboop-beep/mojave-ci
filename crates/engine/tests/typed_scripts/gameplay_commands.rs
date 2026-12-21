use super::{c4_args, c4_object, c4_parse};
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Case, Diff, Input},
    leaf,
};
use engine_typed::scripts::{commands::ScriptArgs, gameplay_commands as commands};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const MISSING_CHILD: u32 = 17;
const CASES: &[u32] = &[
    0,
    1,
    2,
    3,
    4,
    5,
    6,
    7,
    8,
    9,
    10,
    11,
    12,
    13,
    14,
    15,
    16,
    MISSING_CHILD,
];
const PLAYER: u32 = 0x011d_ea3c;
const MAIN: u32 = 0x011d_ea0c;
const TES: u32 = 0x011d_ea10;
const STEP: u32 = 0x0107_80a4;
const THOUSAND: u32 = 0x0101_7b70;
const OPTIONS: &[u32] = &[0x011f_122d, 0x011d_f678, 0x0126_82f8];
const TLS_ECHO: u32 = 0x268;
const FORM_TYPE: u32 = 0x0040_1170;
const WEAPON: u32 = 0x28;
const WATER: u32 = 0x4e;
const AS_ACTOR: u32 = 0x00ec_43fb;
const SETTING: u32 = 0x0043_d4d0;
const HEALTH: u32 = 0x004b_cdb0;
const CONTAINER_CHANGES: u32 = 0x0041_8520;
const HEAD_TARGET: u32 = 0x0041_9ea0;
const DESTRUCTION: u32 = 0x0047_5400;
const AUDIO_THREADED: u32 = 0x005b_b4d0;
const ENABLE_RADIO: u32 = 0x0083_5810;
const GET_ACTOR_TARGET: u32 = 0x428;
const VIRTUAL: u32 = 0x0901_0000;
const IS_ACTOR: u32 = 0x100;
const TEST_ACTOR: u32 = VIRTUAL + IS_ACTOR;
const GET_ITEM: u32 = 0x148;
const GET_VALUE: u32 = 0xc;
const SLOTS: &[u32] = &[
    GET_VALUE,
    0x48,
    0xc8,
    IS_ACTOR,
    0x130,
    GET_ITEM,
    0x17c,
    0x19c,
    0x1d0,
    0x1e4,
    0x208,
    0x31c,
    0x3a4,
    0x3c8,
    GET_ACTOR_TARGET,
    0x538,
];
const BASE: u32 = 0x20;
const PROCESS: u32 = 0x68;
const VALUES: u32 = 0xa4;
const CONTEXT_BYTES: u32 = 0x140;
const CONTAINING_OBJECT: usize = 3;
const SCRIPT_OBJECT: usize = 4;
const NO_INPUT: u32 = 0;
const DEFAULTS: u32 = 1;
const NO_REFERENCE: u32 = 2;
const REJECTED: u32 = 3;
const NO_ITEM: u32 = 4;
const PLAYER_IS_THIS: u32 = 5;
const MISSING_PROCESS: u32 = 6;
const NO_CONTAINER: u32 = 7;

fn command_globals(e: &mut Engine, player: u32, singleton: u32) {
    const WORD: u32 = 4;
    for (address, value) in [
        (PLAYER, player),
        (MAIN, singleton),
        (TES, singleton),
        (STEP, 0.125f32.to_bits()),
    ] {
        e.map(address, WORD);
        e.mem.set_u32(address, value);
    }
    for &address in OPTIONS {
        e.map(address, 1);
        e.mem.set_u8(address, 0x55);
    }
    e.map(THOUSAND, 2 * WORD);
    e.mem.set_f64(THOUSAND, 1000.0);
}

fn command_frame(
    e: &mut Engine,
    case: &Case,
    calls: &[u32],
    count: usize,
    optional_process: bool,
) -> Vec<u32> {
    let seed = case.word(0);
    let slots: Vec<_> = SLOTS.iter().map(|&slot| (slot, VIRTUAL + slot)).collect();
    let this = c4_object(e, CONTEXT_BYTES, &slots);
    let other = c4_object(e, CONTEXT_BYTES, &slots);
    let target = c4_object(e, CONTEXT_BYTES, &slots);
    let vtable = e.mem.u32(target);
    let is_actor = !matches!(seed, DEFAULTS | NO_REFERENCE | REJECTED);
    let reference = if seed == NO_REFERENCE { 0 } else { this };
    let player = match seed {
        NO_REFERENCE => 0,
        PLAYER_IS_THIS => this,
        _ => target,
    };
    let process = if seed == MISSING_PROCESS && optional_process {
        0
    } else {
        other
    };
    for form in [this, other, target] {
        e.mem.set_u32(form + BASE, target);
        e.mem.set_u32(form + PROCESS, process);
        e.mem.set_u32(form + VALUES, vtable);
    }
    command_globals(e, player, target);
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_ECHO, u8::from(seed & 1 != 0));
    let mut args = c4_args(e, reference);
    args[CONTAINING_OBJECT] = if seed == NO_CONTAINER { 0 } else { other };
    args[SCRIPT_OBJECT] = target;
    let words = match seed {
        NO_INPUT | DEFAULTS | NO_REFERENCE => [0; 5],
        REJECTED | NO_ITEM => [other, 0, 0x3f80_0001, 5, 0],
        8 => [0, target, 0x8000_0000, 7, 1],
        9 => [target, 0, 0x7f80_0000, 2, other],
        10 => [other, target, 0x7fc0_0001, 0, 0],
        14 if count == 1 => [0x8000_0000, 0, 0, 0, 0],
        16 if calls.contains(&ENABLE_RADIO) => [1, target, 0, 0, 0],
        16 if count == 3 => [other, target, 0.005f32.to_bits(), 0, 0],
        MISSING_CHILD if count == 1 => [0; 5],
        _ => [other, target, 0x3fc0_0000, 0x12, 0x34],
    };

    c4_parse(e, seed != NO_INPUT, &words[..count]);
    let answer = if matches!(seed, REJECTED | NO_ITEM | DEFAULTS) {
        0
    } else {
        target
    };
    for &(slot, callback) in &slots {
        match callback {
            TEST_ACTOR => e.register_double(callback, move |_, _| is_actor.into_ret()),
            _ if slot == GET_VALUE => e.register_double(callback, |_, _| 1.75f32.into_ret()),
            _ if slot == GET_ACTOR_TARGET && seed == MISSING_CHILD => {
                e.register_double(callback, |_, _| 0u32.into_ret());
            }
            _ => e.register_double(callback, move |_, _| answer.into_ret()),
        }
    }
    let setting = e.mem.alloc(4);
    e.mem.set_u32(setting, seed & 3);
    for &addr in calls {
        match addr {
            AS_ACTOR => e.register_double(addr, move |_, a| {
                (if is_actor && !(seed == 12 && a[0] == target) {
                    a[0]
                } else {
                    0
                })
                .into_ret()
            }),
            SETTING => e.register_double(addr, move |_, _| setting.into_ret()),
            HEALTH => e.register_double(addr, |_, _| 1.25f64.into_ret()),
            CONTAINER_CHANGES | HEAD_TARGET | DESTRUCTION if seed == MISSING_CHILD => {
                e.register_double(addr, |_, _| 0u32.into_ret());
            }
            AUDIO_THREADED if seed == MISSING_CHILD => {
                e.register_double(addr, |_, _| true.into_ret())
            }
            FORM_TYPE => e.register_double(addr, move |_, a| {
                match seed {
                    10 | 11 => WEAPON,
                    12 | 13 => WATER,
                    15 if a[0] == other => WATER,
                    _ => 0,
                }
                .into_ret()
            }),
            _ => e.register_double(addr, move |_, _| {
                (if seed == 11 || seed == 15 { 1 } else { answer }).into_ret()
            }),
        }
    }
    args
}

#[test]
fn script_duplicate_all_items() {
    const CALLEES: &[u32] = &[0x0041_8520, 0x004c_d9c0, 0x005d_43c0];
    Diff::new(entry!(0x005b_5500, commands::script_duplicate_all_items(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_change_inventory_slot() {
    const CALLEES: &[u32] = &[0x0041_8520, 0x004c_e340, 0x005d_43c0, 0x0095_2c30];
    Diff::new(entry!(0x005b_55a0, commands::script_change_inventory_slot(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 5, false))
        .run()
        .assert_same();
}

#[test]
fn script_change_inventory_item() {
    const CALLEES: &[u32] = &[0x0041_8520, 0x004c_e380, 0x005d_43c0, 0x0095_2c30];
    Diff::new(entry!(0x005b_5690, commands::script_change_inventory_item(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 3, false))
        .run()
        .assert_same();
}

#[test]
fn script_remove_contained_reference() {
    const CALLEES: &[u32] = &[0x0070_2360, 0x0070_4af0, 0x0095_2c30];
    Diff::new(entry!(0x005b_5860, commands::script_remove_contained_reference(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_remove_counted_items() {
    const CALLEES: &[u32] = &[];
    Diff::new(entry!(0x005b_58d0, commands::script_remove_counted_items(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_script_option() {
    const CALLEES: &[u32] = &[];
    Diff::new(entry!(0x005b_5d40, commands::script_set_script_option(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_test_all_cells() {
    const CALLEES: &[u32] = &[0x0045_1530, 0x0045_56d0, 0x0070_3c00];
    Diff::new(entry!(0x005b_71b0, commands::script_test_all_cells(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_image_space_override() {
    const CALLEES: &[u32] = &[0x004e_3270, 0x0050_0940, 0x00b8_b500, 0x00b8_cb00];
    Diff::new(entry!(0x005b_7820, commands::script_set_image_space_override(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_toggle_motion_blur() {
    const CALLEES: &[u32] = &[0x00ba_90a0];
    Diff::new(entry!(0x005b_9fa0, commands::script_toggle_motion_blur(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_move_pipboy_knob() {
    const CALLEES: &[u32] = &[0x0070_5990, 0x007f_8610];
    Diff::new(entry!(0x005b_b800, commands::script_move_pipboy_knob(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_engine_option() {
    const CALLEES: &[u32] = &[];
    Diff::new(entry!(0x005b_c1a0, commands::script_set_engine_option(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_simulation_option() {
    const CALLEES: &[u32] = &[];
    Diff::new(entry!(0x005b_c200, commands::script_set_simulation_option(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_show_head_track_target() {
    const CALLEES: &[u32] = &[
        0x0041_9ea0,
        0x0055_d520,
        0x005d_43c0,
        0x0070_3c00,
        0x00ec_43fb,
    ];
    Diff::new(entry!(0x005b_c310, commands::script_show_head_track_target(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_loop_group() {
    const CALLEES: &[u32] = &[0x0049_4740];
    Diff::new(entry!(0x005c_11f0, commands::script_loop_group(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 3, false))
        .run()
        .assert_same();
}

#[test]
fn script_skip_animation_update() {
    const CALLEES: &[u32] = &[0x008e_eaa0];
    Diff::new(entry!(0x005c_1710, commands::script_skip_animation_update(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_remove_player_crime_list() {
    const CALLEES: &[u32] = &[0x0041_cf30, 0x0049_3bb0, 0x005c_1ae0, 0x005d_43c0];
    Diff::new(entry!(0x005c_1a50, commands::script_remove_player_crime_list(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_faction_rank() {
    const CALLEES: &[u32] = &[0x0041_81e0, 0x008b_8580, 0x00ec_43fb];
    Diff::new(entry!(0x005c_7e60, commands::script_set_faction_rank(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_change_faction_rank() {
    const CALLEES: &[u32] = &[0x0041_81e0, 0x008b_86e0, 0x00ec_43fb];
    Diff::new(entry!(0x005c_7f10, commands::script_change_faction_rank(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_get_faction_reaction() {
    const CALLEES: &[u32] = &[0x0040_8da0, 0x005f_d3b0, 0x0070_3c00];
    Diff::new(entry!(0x005c_7fd0, commands::script_get_faction_reaction(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_open_state() {
    const CALLEES: &[u32] = &[
        0x0042_2aa0,
        0x0047_b250,
        0x0057_3170,
        0x0057_8a30,
        0x005d_43c0,
    ];
    Diff::new(entry!(0x005c_ed30, commands::script_set_open_state(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_refresh_npc_base_values() {
    const CALLEES: &[u32] = &[0x0060_1c70, 0x0060_3be0, 0x00ec_43fb];
    Diff::new(entry!(0x005d_06a0, commands::script_refresh_npc_base_values(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_forward_actor_target_pair() {
    const CALLEES: &[u32] = &[0x008d_0600, 0x00ec_43fb];
    Diff::new(entry!(0x005d_0ba0, commands::script_forward_actor_target_pair(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, true))
        .run()
        .assert_same();
}

#[test]
fn script_set_barter_gold() {
    const CALLEES: &[u32] = &[0x0047_d3f0, 0x0047_e240, 0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005d_0d30, commands::script_set_barter_gold(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_equipped_item_health() {
    const CALLEES: &[u32] = &[0x00ec_43fb];
    Diff::new(entry!(0x005d_1290, commands::script_set_equipped_item_health(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_get_weapon_health() {
    const CALLEES: &[u32] = &[0x004b_cdb0, 0x0055_d520, 0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005d_1340, commands::script_get_weapon_health(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_copy_form_string() {
    const CALLEES: &[u32] = &[0x0040_8da0, 0x0048_9100];
    Diff::new(entry!(0x005d_1890, commands::script_copy_form_string(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_package_duration() {
    const CALLEES: &[u32] = &[0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005d_1ab0, commands::script_set_package_duration(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, true))
        .run()
        .assert_same();
}

#[test]
fn script_dispatch_reference_event() {
    const CALLEES: &[u32] = &[0x0043_d4d0, 0x0045_37b0, 0x005d_4c20, 0x0087_a8b0];
    Diff::new(entry!(0x005d_4b90, commands::script_dispatch_reference_event(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_global_time_multiplier() {
    const CALLEES: &[u32] = &[0x005d_5610, 0x0070_3c00, 0x00aa_4db0, 0x00ad_9060];
    Diff::new(entry!(0x005d_5560, commands::script_set_global_time_multiplier(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_clear_reference_ownership() {
    const CALLEES: &[u32] = &[0x0041_aed0, 0x005d_43c0];
    Diff::new(entry!(0x005d_6d10, commands::script_clear_reference_ownership(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_evaluate_pair_condition() {
    const CALLEES: &[u32] = &[0x005a_4090];
    Diff::new(entry!(0x005d_75a0, commands::script_evaluate_pair_condition(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_apply_magic_to_target() {
    const CALLEES: &[u32] = &[0x0082_55a0];
    Diff::new(entry!(0x005d_7b50, commands::script_apply_magic_to_target(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        // 005d7b57 reads the receiver's vtable before testing the target.
        .expect_stops(|case| case.word(0) == NO_REFERENCE)
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_npc_radio() {
    const CALLEES: &[u32] = &[0x0083_5810, 0x0083_5980];
    Diff::new(entry!(0x005d_8100, commands::script_set_npc_radio(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_reference_radio_state() {
    const CALLEES: &[u32] = &[0x0083_59e0];
    Diff::new(entry!(0x005d_8220, commands::script_set_reference_radio_state(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_audio_multithreading() {
    const CALLEES: &[u32] = &[0x0045_3a70, 0x005b_b4d0, 0x00ad_7230];
    Diff::new(entry!(0x005d_8320, commands::script_set_audio_multithreading(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_invoke_with_zero_float() {
    const CALLEES: &[u32] = &[0x004e_0330];
    Diff::new(entry!(0x005d_8730, commands::script_invoke_with_zero_float(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_apply_float_and_byte_flag() {
    const CALLEES: &[u32] = &[0x004d_ef00];
    Diff::new(entry!(0x005d_8830, commands::script_apply_float_and_byte_flag(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_change_form_amount() {
    const CALLEES: &[u32] = &[0x0044_4020];
    Diff::new(entry!(0x005d_a1e0, commands::script_change_form_amount(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_fire_weapon() {
    const CALLEES: &[u32] = &[
        0x0040_1170,
        0x0045_37b0,
        0x0052_3150,
        0x005b_5e40,
        0x0087_aa40,
        0x008c_7aa0,
    ];
    Diff::new(entry!(0x005d_a570, commands::script_fire_weapon(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_update_destructible_flag() {
    const CALLEES: &[u32] = &[0x0045_2370, 0x0047_5400, 0x0048_46e0, 0x0057_6100];
    Diff::new(entry!(0x005d_aae0, commands::script_update_destructible_flag(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        // The real flag test reads this+8. With its double, 007af43a reads this+0x20.
        .expect_stops(|case| case.word(0) == NO_REFERENCE)
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_reset_reference_state() {
    const CALLEES: &[u32] = &[];
    Diff::new(entry!(0x005d_ac60, commands::script_reset_reference_state(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_set_rumble() {
    const CALLEES: &[u32] = &[0x0087_7720, 0x00a2_55b0];
    Diff::new(entry!(0x005d_b110, commands::script_set_rumble(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00ec_62c0])
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 3, false))
        .run()
        .assert_same();
}

#[test]
fn script_precache_sound() {
    const CALLEES: &[u32] = &[0x0045_3a70, 0x0051_1840, 0x005d_b260, 0x00ad_8100];
    Diff::new(entry!(0x005d_b1b0, commands::script_precache_sound(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_toggle_actor_amount() {
    const CALLEES: &[u32] = &[];
    Diff::new(entry!(0x005d_b3f0, commands::script_toggle_actor_amount(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_remap_water_type() {
    const CALLEES: &[u32] = &[0x0040_1170, 0x0058_0680, 0x005b_5e40];
    Diff::new(entry!(0x005d_e840, commands::script_remap_water_type(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 2, false))
        .run()
        .assert_same();
}

#[test]
fn script_reset_xp() {
    const CALLEES: &[u32] = &[0x005b_5e40];
    Diff::new(entry!(0x005d_e9f0, commands::script_reset_xp(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_change_list_owner_flag() {
    const CALLEES: &[u32] = &[0x0045_7d70];
    Diff::new(entry!(0x005d_fba0, commands::script_change_list_owner_flag(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_is_loading_menu_enabled() {
    const CALLEES: &[u32] = &[0x0070_3c00, 0x0070_5ea0];
    Diff::new(entry!(0x005d_fc10, commands::script_is_loading_menu_enabled(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
        .run()
        .assert_same();
}

#[test]
fn script_enable_shared_action() {
    const CALLEES: &[u32] = &[0x005f_6110];
    Diff::new(entry!(0x005d_fe30, commands::script_enable_shared_action(ScriptArgs) -> bool))
        .goes_by_address(CALLEES)
        .inputs(&[Input::Of(CASES)])
        .setup(|e, c| command_frame(e, c, CALLEES, 1, false))
        .run()
        .assert_same();
}

#[test]
fn script_get_container_inventory_count() {
    const CALLEES: &[u32] = &[0x0057_5590, 0x0070_3c00];
    Diff::new(
        entry!(0x005e_0100, commands::script_get_container_inventory_count(ScriptArgs) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00ec_62c0])
    .goes_by_address(CALLEES)
    .inputs(&[Input::Of(CASES)])
    .setup(|e, c| command_frame(e, c, CALLEES, 0, false))
    .run()
    .assert_same();
}
