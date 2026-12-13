use super::{c4_args, c4_object, c4_parse};
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Case, Diff, Input},
    leaf,
};
use engine_typed::scripts::{commands::ScriptArgs, reference_commands as commands};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const PLAYER: u32 = 0x011d_ea3c;
const TLS_ECHO: u32 = 0x268;
const FORM_ID: u32 = 0xc;
const BASE_FORM: u32 = 0x20;
const OBJECT_BYTES: u32 = 0x140;
const AS_ACTOR: u32 = 0x00ec_43fb;
const FORM_RESULT: u32 = 0x005a_cc70;
const CONTROLLER_TIME: u32 = 0x005d_10f0;
const HOLDS_FORM: u32 = 0x0048_1f30;
const PERSISTS: u32 = 0x0056_53d0;
const TAG_COUNT: u32 = 0x005d_9660;
const HAS_TAG: u32 = 0x005a_5f40;
const DETECTED: u32 = 0x0097_3460;
const VIRTUAL_TEST: u32 = 0x0901_0000;
const VIRTUAL_ACTION: u32 = 0x0901_0004;
const IS_ACTOR: u32 = 0x100;
const ACTION_SLOTS: &[u32] = &[
    0x324, 0x344, 0x378, 0x428, 0x42c, 0x434, 0x460, 0x488, 0x49c,
];
const CONTAINER_WORD: usize = 3;
const CASES: &[Input] = &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])];
const FAILED: u32 = 0;
const DEFAULTS: u32 = 1;
const MISSING: u32 = 2;
const REJECTED: u32 = 3;

#[derive(Clone, Copy)]
enum Receiver {
    Optional,
    Reference,
    Player,
    ActorPair,
}

fn object(e: &mut Engine, id: u32) -> u32 {
    let mut slots = vec![(IS_ACTOR, VIRTUAL_TEST)];
    slots.extend(ACTION_SLOTS.iter().map(|&slot| (slot, VIRTUAL_ACTION)));
    let form = c4_object(e, OBJECT_BYTES, &slots);
    e.mem.set_u32(form + FORM_ID, id);
    form
}

fn script_frame(
    e: &mut Engine,
    case: &Case,
    calls: &[u32],
    count: usize,
    receiver: Receiver,
) -> Vec<u32> {
    let seed = case.word(0);
    let this = object(e, 0x1234_5678);
    let other = object(e, 0x2345_6789);
    let target = object(e, 0x3456_789a);
    e.mem.set_u32(this + BASE_FORM, other);
    let supplied = seed != MISSING;
    let is_actor = !matches!(seed, REJECTED | DEFAULTS);
    let reference = if matches!(receiver, Receiver::Reference | Receiver::ActorPair) || supplied {
        this
    } else {
        0
    };
    let player = if matches!(receiver, Receiver::Player) || supplied {
        target
    } else {
        0
    };
    e.map(PLAYER, 4);
    e.mem.set_u32(PLAYER, player);
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_ECHO, u8::from(seed % 2 == 1));
    let mut args = c4_args(e, reference);
    args[CONTAINER_WORD] = if seed == DEFAULTS { 0 } else { other };
    let mut params = match seed {
        FAILED | DEFAULTS | MISSING => [0, 0],
        REJECTED | 4 => [other, 0],
        5 => [1, 1],
        6 => [0xffff_fff0, u32::MAX],
        7 => [other, 1],
        8 => [0x20, 2],
        9 => [0x3f80_0001, 0x0100_0001],
        10 => [0, 1],
        _ => [other, 3],
    };
    if matches!(receiver, Receiver::ActorPair) && params[0] != 0 {
        params[0] = other;
    }
    let outputs = if seed == DEFAULTS {
        &[][..]
    } else {
        &params[..count]
    };
    c4_parse(e, seed != FAILED, outputs);
    e.register_double(VIRTUAL_TEST, move |_, a| {
        (is_actor && (a[0] == this || seed != 4)).into_ret()
    });
    let answer = if matches!(seed, DEFAULTS | MISSING | 4 | 10) {
        0
    } else {
        target
    };
    e.register_double(VIRTUAL_ACTION, move |_, _| answer.into_ret());
    for &address in calls {
        match address {
            AS_ACTOR => e.register_double(address, move |_, a| {
                (if is_actor { a[0] } else { 0 }).into_ret()
            }),
            FORM_RESULT => e.register_double(address, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], id);
                Ret::default()
            }),
            CONTROLLER_TIME => e.register_double(address, |_, _| 1.25f32.into_ret()),
            PERSISTS => e.register_double(address, move |_, _| (seed == 5).into_ret()),
            HOLDS_FORM => e.register_double(address, move |_, _| (seed == 7).into_ret()),
            TAG_COUNT => e.register_double(address, |_, _| 3u32.into_ret()),
            HAS_TAG | DETECTED => e.register_double(address, move |_, _| (seed == 5).into_ret()),
            _ => e.register_double(address, move |_, _| answer.into_ret()),
        }
    }
    args
}

#[test]
fn script_set_size() {
    const CALLS: &[u32] = &[0x0093_06d0, 0x00c7_08a0, 0x00ec_43fb];
    Diff::new(entry!(0x005b_ddb0, commands::script_set_size(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_apply_actor_flag_under_lock() {
    const CALLS: &[u32] = &[0x0040_fba0, 0x0040_fbf0, 0x0043_fcd0, 0x00ec_43fb];
    Diff::new(
        entry!(0x005b_e5e0, commands::script_apply_actor_flag_under_lock(ScriptArgs) -> bool),
    )
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Reference))
    .run()
    .assert_same();
}

#[test]
fn script_refresh_actor_targets() {
    const CALLS: &[u32] = &[0x0097_2840, 0x00ec_43fb];
    Diff::new(entry!(0x005c_1b00, commands::script_refresh_actor_targets(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_dispel() {
    const CALLS: &[u32] = &[0x0040_5e80, 0x0082_4400, 0x00ec_43fb];
    Diff::new(entry!(0x005c_20e0, commands::script_dispel(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 2, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_dispel_all() {
    const CALLS: &[u32] = &[0x0082_49d0, 0x00ec_43fb];
    Diff::new(entry!(0x005c_2190, commands::script_dispel_all(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_chargen() {
    const CALLS: &[u32] = &[0x0095_0010];
    Diff::new(entry!(0x005c_7790, commands::script_set_player_chargen(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_player_chargen() {
    const CALLS: &[u32] = &[0x005c_7870, 0x0070_3c00, 0x00ec_62c0];
    Diff::new(entry!(0x005c_7800, commands::script_get_player_chargen(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_is_actor_detected() {
    const CALLS: &[u32] = &[0x0055_d520, 0x0070_3c00, DETECTED, 0x00ec_43fb];
    Diff::new(entry!(0x005c_da20, commands::script_is_actor_detected(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_player_value() {
    const CALLS: &[u32] = &[0x005c_de20];
    Diff::new(entry!(0x005c_de00, commands::script_get_player_value(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_value() {
    const CALLS: &[u32] = &[0x005c_1a00];
    Diff::new(entry!(0x005c_de40, commands::script_set_player_value(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_add_player_counter() {
    const CALLS: &[u32] = &[0x005c_df20];
    Diff::new(entry!(0x005c_dec0, commands::script_add_player_counter(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_pc_expelled() {
    const CALLS: &[u32] = &[0x0054_6a40, 0x005c_e040, 0x008d_6f30];
    Diff::new(entry!(0x005c_dfb0, commands::script_set_pc_expelled(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 2, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_action_ref() {
    const CALLS: &[u32] = &[0x0057_2e30, 0x005a_cc70, 0x0070_3c00];
    Diff::new(entry!(0x005c_e360, commands::script_get_action_ref(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_self() {
    const CALLS: &[u32] = &[
        0x0040_1170,
        0x0048_1f30,
        0x0056_53d0,
        0x005a_cc70,
        0x0070_3c00,
    ];
    Diff::new(entry!(0x005c_e3e0, commands::script_get_self(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_combat_target() {
    const CALLS: &[u32] = &[0x005a_cc70, 0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005c_e480, commands::script_get_combat_target(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_get_package_target() {
    const CALLS: &[u32] = &[0x005a_cc70, 0x0070_3c00, 0x0088_1650, 0x00ec_43fb];
    Diff::new(entry!(0x005c_e520, commands::script_get_package_target(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_container() {
    const CALLS: &[u32] = &[0x005a_cc70, 0x0070_3c00];
    Diff::new(entry!(0x005c_e5c0, commands::script_get_container(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_parent_ref() {
    const CALLS: &[u32] = &[0x0056_a9f0, 0x005a_cc70, 0x0070_3c00];
    Diff::new(entry!(0x005c_e630, commands::script_get_parent_ref(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_linked_ref() {
    const CALLS: &[u32] = &[0x0056_9b80, 0x005a_cc70, 0x0070_3c00];
    Diff::new(entry!(0x005c_e6b0, commands::script_get_linked_ref(ScriptArgs) -> bool))
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_force_run() {
    const CALLS: &[u32] = &[0x0070_3c00, 0x008d_8220, 0x00ec_43fb];
    Diff::new(entry!(0x005c_e730, commands::script_get_force_run(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_force_run() {
    const CALLS: &[u32] = &[0x005b_f800, 0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005c_e7b0, commands::script_set_force_run(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_get_force_sneak() {
    const CALLS: &[u32] = &[0x005c_e8f0, 0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005c_e870, commands::script_get_force_sneak(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_force_sneak() {
    const CALLS: &[u32] = &[0x005c_e9d0, 0x0070_3c00, 0x00ec_43fb];
    Diff::new(entry!(0x005c_e910, commands::script_set_force_sneak(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_queue_player_menu() {
    const CALLS: &[u32] = &[0x005d_a540];
    Diff::new(entry!(0x005c_ee70, commands::script_queue_player_menu(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_hud() {
    const CALLS: &[u32] = &[0x005c_fcb0];
    Diff::new(entry!(0x005c_fc50, commands::script_set_player_hud(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_send_activator_to_actor() {
    const CALLS: &[u32] = &[];
    Diff::new(entry!(0x005c_fef0, commands::script_send_activator_to_actor(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::ActorPair))
        .run()
        .assert_same();
}

#[test]
fn script_set_ghost() {
    const CALLS: &[u32] = &[0x0070_3c00, 0x008a_cf10, 0x00ec_43fb];
    Diff::new(entry!(0x005c_ffb0, commands::script_set_ghost(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_actor_life_state() {
    const CALLS: &[u32] = &[0x0087_faa0, 0x008a_ce50, 0x00ec_43fb];
    Diff::new(entry!(0x005d_0920, commands::script_set_actor_life_state(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_mod_barter_gold() {
    const CALLS: &[u32] = &[0x0070_3c00, 0x0088_4320, 0x00ec_43fb];
    Diff::new(entry!(0x005d_0c90, commands::script_mod_barter_gold(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_reset_fall_damage_timer() {
    const CALLS: &[u32] = &[0x005d_10f0, 0x0093_06d0, 0x00ec_43fb];
    Diff::new(entry!(0x005d_10a0, commands::script_reset_fall_damage_timer(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_change_actor_perk() {
    const CALLS: &[u32] = &[];
    Diff::new(entry!(0x005d_4f00, commands::script_change_actor_perk(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 2, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_pass_player_integer() {
    const CALLS: &[u32] = &[];
    Diff::new(entry!(0x005d_5140, commands::script_pass_player_integer(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Player))
        .run()
        .assert_same();
}

#[test]
fn script_show_repair_services() {
    const CALLS: &[u32] = &[0x0070_4690];
    Diff::new(entry!(0x005d_5200, commands::script_show_repair_services(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_remove_note() {
    const CALLS: &[u32] = &[0x0040_8da0, 0x0070_3c00, 0x0096_6b80];
    Diff::new(entry!(0x005d_52a0, commands::script_remove_note(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_add_actor_faction() {
    const CALLS: &[u32] = &[0x008b_8e20];
    Diff::new(entry!(0x005d_5390, commands::script_add_actor_faction(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 2, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_remove_actor_faction() {
    const CALLS: &[u32] = &[0x008b_8f20];
    Diff::new(entry!(0x005d_5420, commands::script_remove_actor_faction(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_adjust_actor_value_to_target() {
    const CALLS: &[u32] = &[];
    Diff::new(
        entry!(0x005d_54a0, commands::script_adjust_actor_value_to_target(ScriptArgs) -> bool),
    )
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| script_frame(e, case, CALLS, 2, Receiver::Reference))
    .run()
    .assert_same();
}

#[test]
fn script_run_combat_planner() {
    const CALLS: &[u32] = &[0x0097_fb80];
    Diff::new(entry!(0x005d_5720, commands::script_run_combat_planner(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_teammate() {
    const CALLS: &[u32] = &[0x008b_ca90];
    Diff::new(entry!(0x005d_9370, commands::script_set_player_teammate(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_clear_crime_marks() {
    const CALLS: &[u32] = &[0x008b_cb40];
    Diff::new(entry!(0x005d_9550, commands::script_clear_crime_marks(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_tag_skill() {
    const CALLS: &[u32] = &[0x0047_f060, 0x005d_9660, 0x005f_6e80, 0x0088_4350];
    Diff::new(entry!(0x005d_95d0, commands::script_set_player_tag_skill(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 2, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_is_player_tag_skill() {
    const CALLS: &[u32] = &[0x0047_f060, HAS_TAG, 0x0070_3c00, 0x0088_4350];
    Diff::new(entry!(0x005d_9670, commands::script_is_player_tag_skill(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_critical_stage() {
    const CALLS: &[u32] = &[0x008a_1a40];
    Diff::new(entry!(0x005d_c010, commands::script_set_critical_stage(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_set_player_mode() {
    const CALLS: &[u32] = &[0x005d_c710];
    Diff::new(entry!(0x005d_c6a0, commands::script_set_player_mode(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_read_actor_state_byte() {
    const CALLS: &[u32] = &[0x005a_5bb0];
    Diff::new(entry!(0x005d_da70, commands::script_read_actor_state_byte(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_set_hardcore() {
    const CALLS: &[u32] = &[0x005b_5e40, 0x005d_e9b0, 0x0096_9e90];
    Diff::new(entry!(0x005d_e920, commands::script_set_hardcore(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Optional))
        .run()
        .assert_same();
}

#[test]
fn script_is_actor_ref_essential() {
    const CALLS: &[u32] = &[0x0070_3c00, 0x008c_1b30, 0x00ec_43fb];
    Diff::new(entry!(0x005d_fc70, commands::script_is_actor_ref_essential(ScriptArgs) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 0, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_set_actor_ref_essential() {
    const CALLS: &[u32] = &[0x0070_3c00, 0x008c_1ac0, 0x00ec_43fb];
    Diff::new(entry!(0x005d_fd30, commands::script_set_actor_ref_essential(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Reference))
        .run()
        .assert_same();
}

#[test]
fn script_always_show_actor_subtitles() {
    const CALLS: &[u32] = &[0x0070_3c00, 0x008c_1b50, 0x00ec_43fb];
    Diff::new(
        entry!(0x005d_ff70, commands::script_always_show_actor_subtitles(ScriptArgs) -> bool),
    )
    .goes_by_address(CALLS)
    .inputs(CASES)
    .setup(|e, case| script_frame(e, case, CALLS, 1, Receiver::Reference))
    .run()
    .assert_same();
}

#[test]
fn script_show_sleep_wait_menu() {
    use engine_core::extend::controls_alt::SLEEP;
    const CALLS: &[u32] = &[0x0070_54f0, 0x0096_9fa0];
    Diff::new(entry!(0x005e_0090, commands::script_show_sleep_wait_menu(ScriptArgs) -> bool))
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(|e, case| {
            e.set_controls_alt(if matches!(case.word(0), 7 | 10) {
                SLEEP
            } else {
                0
            });
            script_frame(e, case, CALLS, 2, Receiver::Optional)
        })
        .run()
        .assert_same();
}
