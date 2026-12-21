use super::{
    commands::{self, ScriptArgs},
    conditions,
};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const ACTOR_GET_COMBAT_CONTROLLER_SLOT: u32 = 0x428;
const ACTOR_GET_COMBAT_TARGET_SLOT: u32 = 0x42c;
const ACTOR_GET_VALUE_SLOT: u32 = 0x344;
const ACTOR_MOD_VALUE_SLOT: u32 = 0x460;
const ACTOR_RESET_TARGETS: u32 = 0x434;
const APPLY_ACTOR_FLAG: u32 = 0x324;
const CHANGE_PERK: u32 = 0x49c;
const EFFECTS: u32 = 0xc;
const IS_ACTOR_SLOT: u32 = 0x100;
const MAGIC_TARGET: u32 = 0x94;
const NOTE_NAME: u32 = 0x48;
const PLAYER_INTEGER: u32 = 0x488;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const SCRIPT_RUNNER: u32 = 0x011f_11a0;
const SEND_ACTIVATOR: u32 = 0x378;

fn store_form_id(e: &mut Engine, form: u32, result: Ptr) -> u32 {
    const ID_BYTES: u32 = 4;
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    e.with_stack(ID_BYTES, |e, cell| {
        e.mem.set_u32(cell.addr(), id);
        typed_call!(
            super::FAMILY,
            0x005a_cc70,
            super::tesscript::script_put_numeric_id_in_double(e, cell.addr(), result.addr())
        );
    });
    id
}

fn echo_id(e: &mut Engine, format: u32, id: u32) {
    if commands::echo_enabled(e) {
        commands::console_print(e, &args![format, id]);
    }
}

// Typed from 005bddb0
pub fn script_set_size(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([size]) = a.parse_into(e, [0.0f32.to_bits()]) else {
        return false;
    };
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        );
        if controller != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c7_08a0,
                crate::havok::character_controller::bhk_character_controller_set_size(
                    e,
                    crate::word_as(controller),
                    crate::word_as(f32::from_bits(size))
                )
            );
        }
    }
    true
}

// Typed from 005be5e0
pub fn script_apply_actor_flag_under_lock(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = commands::cast_to_actor(e, a.this_obj);
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    if actor != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, crate::word_as(SCRIPT_RUNNER), 0u32)
        );
        let has = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr()
            != 0;
        e.vcall(actor, APPLY_ACTOR_FLAG, &args![1u32, has, flag == 1]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fba0,
            crate::dispatch::refs::unlock(e, crate::word_as(SCRIPT_RUNNER))
        );
    }
    true
}

// Typed from 005c1b00
pub fn script_refresh_actor_targets(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        if actor != 0 {
            typed_call!(crate::ai::FAMILY, 0x0097_2840, crate::ai::process_lists::update_combat_targets(e, crate::word_as(PROCESS_LISTS), crate::word_as(actor), 0u8); words PROCESS_LISTS, actor, 0u32);
            e.vcall(actor, ACTOR_RESET_TARGETS, &args![0u32]);
        }
    }
    true
}

// Typed from 005c20e0
pub fn script_dispel(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([spell, _unused]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        if actor != 0 {
            typed_call!(
                crate::magic::FAMILY,
                0x0082_4400,
                crate::magic::magic_target::dispel(
                    e,
                    crate::word_as(actor + MAGIC_TARGET),
                    crate::word_as(spell),
                    0u32,
                    0u32
                )
            );
            if typed_call!(
                crate::magic::FAMILY,
                0x0040_5e80,
                crate::magic::effect_item_list::has_script(
                    e,
                    crate::word_as(spell + EFFECTS),
                    crate::word_as(a.script_obj)
                )
            ) {
                return false;
            }
        }
    }
    true
}

// Typed from 005c2190
pub fn script_dispel_all(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        if actor != 0 {
            typed_call!(crate::magic::FAMILY, 0x0082_49d0, crate::magic::magic_target::dispel_listed_types(e, crate::word_as(actor + MAGIC_TARGET), false); words actor + MAGIC_TARGET, 0u32);
        }
    }
    true
}

// Typed from 005c7790
pub fn script_set_player_chargen(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    let player = commands::player(e).addr();
    typed_call!(crate::ai::FAMILY, 0x0095_0010, crate::ai::records::set_player_character_b_chargen(e, crate::word_as(player), crate::word_as(u32::from(flag != 0))); words player, u32::from(flag != 0));
    true
}

// Typed from 005c7800
pub fn script_get_player_chargen(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_CHARGEN_VALUE: u32 = 0x0103_b2d4;
    conditions::set_result(e, a.result, 0.0);
    let player = commands::player(e).addr();
    if player != 0 {
        let chargen = typed_call!(
            crate::scripts::FAMILY,
            0x005c_7870,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_75c(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        );
        conditions::set_result(e, a.result, f64::from(chargen));
        if commands::echo_enabled(e) {
            let value = e.mem.f64(a.result.addr());
            let truncated = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .u32();
            commands::console_print(e, &args![MSG_GET_CHARGEN_VALUE, truncated]);
        }
    }
    true
}

// Typed from 005cda20
pub fn script_is_actor_detected(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_DETECTED: u32 = 0x0103_b6cc;
    const MSG_NOT_DETECTED: u32 = 0x0103_b6b8;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 {
        let detected = typed_call!(crate::ai::FAMILY, 0x0097_3460, crate::ai::process_lists::actor_wants_reference(e, crate::word_as(PROCESS_LISTS), crate::word_as(actor)); registers PROCESS_LISTS, actor).u8();
        conditions::set_result(e, a.result, f64::from(detected));
        if commands::echo_enabled(e) {
            let format = if e.mem.f64(a.result.addr()) == 0.0 {
                MSG_NOT_DETECTED
            } else {
                MSG_DETECTED
            };
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            commands::console_print(e, &args![format, name]);
        }
    }
    true
}

// Typed from 005cde00
pub fn script_get_player_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let player = commands::player(e).addr();
    let value = typed_call!(
        crate::scripts::FAMILY,
        0x005c_de20,
        crate::scripts::fields::tesscriptfunctions_read_i32_at_654(
            e,
            crate::word_as(Ptr::<()>::new(player))
        )
    );
    conditions::set_result(e, a.result, f64::from(value));
    true
}

// Typed from 005cde40
pub fn script_set_player_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e).addr();
    typed_call!(crate::scripts::FAMILY, 0x005c_1a00, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_654(e, crate::word_as(player), crate::word_as(value), 1u8); words player, value, 1u32);
    true
}

// Typed from 005cdec0
pub fn script_add_player_counter(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([amount]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e).addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_df20,
        crate::scripts::methods::tesscriptfunctions_set_offset_5(
            e,
            crate::word_as(Ptr::<()>::new(player)),
            crate::word_as(amount as i32)
        )
    );
    true
}

// Typed from 005cdfb0
pub fn script_set_pc_expelled(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([faction, flag]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if flag != 0 {
        typed_call!(crate::dispatch::FAMILY, 0x005c_e040, crate::dispatch::forward::tesscriptfunctions_forward_faction_set_flag_bits(e, crate::word_as(Ptr::<()>::new(faction)), crate::word_as(1u8)); words Ptr::<()>::new(faction), 1u8);
        let player = commands::player(e).addr();
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        if cell != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6a40,
                crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
            );
        }
    } else {
        typed_call!(crate::dispatch::FAMILY, 0x005c_e040, crate::dispatch::forward::tesscriptfunctions_forward_faction_set_flag_bits(e, crate::word_as(Ptr::<()>::new(faction)), crate::word_as(0u8)); words Ptr::<()>::new(faction), 0u8);
    }
    true
}

// Typed from 005ce360
pub fn script_get_action_ref(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_ACTION_REF: u32 = 0x0103_b740;
    conditions::set_result(e, a.result, 0.0);
    let mut id = 0;
    if !a.this_obj.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_2e30,
            crate::cell_refs::components::tes_object_refr_get_action_ref(
                e,
                crate::word_as(a.this_obj)
            )
        ) != 0
    {
        let action_ref = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_2e30,
            crate::cell_refs::components::tes_object_refr_get_action_ref(
                e,
                crate::word_as(a.this_obj)
            )
        );
        id = store_form_id(e, action_ref, a.result);
    }
    echo_id(e, MSG_GET_ACTION_REF, id);
    true
}

// Typed from 005ce3e0
pub fn script_get_self(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_SELF: u32 = 0x0103_b758;
    conditions::set_result(e, a.result, 0.0);
    let mut id = 0;
    if !a.this_obj.is_null() {
        let mut report = true;
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(a.this_obj))
        ) {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
            let form_type = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            );
            report = !engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1f30, crate::forms::actor_inventory::can_hold_type(e, crate::word_as(u32::from(form_type))); registers u32::from(form_type)).bool();
        }
        if report {
            id = store_form_id(e, a.this_obj.addr(), a.result);
        }
    }
    echo_id(e, MSG_GET_SELF, id);
    true
}

// Typed from 005ce480
pub fn script_get_combat_target(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_COMBAT_TARGET: u32 = 0x0103_b76c;
    conditions::set_result(e, a.result, 0.0);
    let actor = commands::cast_to_actor(e, a.this_obj);
    let mut id = 0;
    if actor != 0 {
        let target = e.vcall(actor, ACTOR_GET_COMBAT_TARGET_SLOT, &args![]).u32();
        if target != 0 {
            id = store_form_id(e, target, a.result);
        }
    }
    echo_id(e, MSG_GET_COMBAT_TARGET, id);
    true
}

// Typed from 005ce520
pub fn script_get_package_target(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_PACKAGE_TARGET: u32 = 0x0103_b788;
    conditions::set_result(e, a.result, 0.0);
    let actor = commands::cast_to_actor(e, a.this_obj);
    let mut id = 0;
    if actor != 0 {
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0088_1650,
            crate::ai::actor_core_packages::current_package_target(e, crate::word_as(actor))
        );
        if target != 0 {
            id = store_form_id(e, target, a.result);
        }
    }
    echo_id(e, MSG_GET_PACKAGE_TARGET, id);
    true
}

// Typed from 005ce5c0
pub fn script_get_container(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_CONTAINER: u32 = 0x0103_b7a4;
    conditions::set_result(e, a.result, 0.0);
    let mut id = 0;
    if !a.this_obj.is_null() && !a.containing_obj.is_null() {
        id = store_form_id(e, a.containing_obj.addr(), a.result);
    }
    echo_id(e, MSG_GET_CONTAINER, id);
    true
}

// Typed from 005ce630
pub fn script_get_parent_ref(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_PARENT_REF: u32 = 0x0103_b7bc;
    conditions::set_result(e, a.result, 0.0);
    let mut id = 0;
    if !a.this_obj.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(a.this_obj))
        ) != 0
    {
        let parent = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(a.this_obj))
        );
        id = store_form_id(e, parent, a.result);
    }
    echo_id(e, MSG_GET_PARENT_REF, id);
    true
}

// Typed from 005ce6b0
pub fn script_get_linked_ref(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_LINKED_REF: u32 = 0x0103_b7d4;
    conditions::set_result(e, a.result, 0.0);
    let mut id = 0;
    if !a.this_obj.is_null()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(a.this_obj)
            )
        ) != 0
    {
        let linked = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(a.this_obj)
            )
        );
        id = store_form_id(e, linked, a.result);
    }
    echo_id(e, MSG_GET_LINKED_REF, id);
    true
}

// Typed from 005ce730
pub fn script_get_force_run(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_FORCE_RUN: u32 = 0x0103_b7ec;
    conditions::set_result(e, a.result, 0.0);
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0
        && (typed_call!(
            crate::ai::FAMILY,
            0x008d_8220,
            crate::ai::fields::middle_high_process_is_current_weapon_grenade(
                e,
                crate::word_as(actor)
            )
        ) != 0)
    {
        conditions::set_result(e, a.result, 1.0);
    }
    commands::echo_condition(e, a, MSG_GET_FORCE_RUN);
    true
}

// Typed from 005ce7b0
pub fn script_set_force_run(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SET_FORCE_RUN: u32 = 0x0103_b804;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 {
        conditions::set_result(e, a.result, 1.0);
        let Some([flag]) = a.parse_into(e, [0]) else {
            return false;
        };
        typed_call!(crate::scripts::FAMILY, 0x005b_f800, crate::scripts::fields::tesscriptfunctions_write_u8_at_124(e, crate::word_as(actor), crate::word_as(u32::from(flag != 0))); words actor, u32::from(flag != 0));
        if commands::echo_enabled(e) {
            commands::console_print(e, &args![MSG_SET_FORCE_RUN, flag]);
        }
    }
    true
}

// Typed from 005ce870
pub fn script_get_force_sneak(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GET_FORCE_SNEAK: u32 = 0x0103_b81c;
    conditions::set_result(e, a.result, 0.0);
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0
        && (typed_call!(
            crate::ai::FAMILY,
            0x005c_e8f0,
            crate::ai::actor_steps::byte_125(e, crate::word_as(actor))
        ) != 0)
    {
        conditions::set_result(e, a.result, 1.0);
    }
    commands::echo_condition(e, a, MSG_GET_FORCE_SNEAK);
    true
}

// Typed from 005ce910
pub fn script_set_force_sneak(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SET_FORCE_SNEAK: u32 = 0x0103_b834;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 {
        conditions::set_result(e, a.result, 1.0);
        let Some([flag]) = a.parse_into(e, [0]) else {
            return false;
        };
        typed_call!(crate::scripts::FAMILY, 0x005c_e9d0, crate::scripts::fields::tesscriptfunctions_write_u8_at_125_2(e, crate::word_as(Ptr::<()>::new(actor)), crate::word_as(u8::from(flag != 0))); words Ptr::<()>::new(actor), u8::from(flag != 0));
        if commands::echo_enabled(e) {
            commands::console_print(e, &args![MSG_SET_FORCE_SNEAK, flag]);
        }
    }
    true
}

// Typed from 005cee70
pub fn script_queue_player_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if commands::player(e).addr() == 0 {
        return true;
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_a540,
        crate::scripts::script_functions_p7::fn_005da540(e, crate::word_as(a))
    )
}

// Typed from 005cfc50
pub fn script_set_player_hud(e: &mut Engine, a: ScriptArgs) -> bool {
    if commands::player(e).addr() != 0 {
        if let Some([value]) = a.parse_into(e, [0]) {
            typed_call!(crate::scripts::FAMILY, 0x005c_fcb0, crate::scripts::methods::hud_main_menu_set_hud_main_menu(e, crate::word_as(u8::from((value as i32) > 0))); words u8::from((value as i32) > 0));
        }
    }
    true
}

// Typed from 005cfef0
pub fn script_send_activator_to_actor(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([other]) = a.parse_into(e, [0]) else {
        return false;
    };
    let actor = a.this_obj.addr();
    if e.vcall(actor, IS_ACTOR_SLOT, &args![]).bool()
        && other != 0
        && e.vcall(other, IS_ACTOR_SLOT, &args![]).bool()
    {
        e.vcall(other, SEND_ACTIVATOR, &args![actor]);
    }
    true
}

// Typed from 005cffb0
pub fn script_set_ghost(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SET_GHOST: u32 = 0x0103_bb1c;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 {
        typed_call!(crate::ai::FAMILY, 0x008a_cf10, crate::ai::actor_life_state::set_ghost(e, crate::word_as(actor), crate::word_as(u32::from((value as i32) > 0))); words actor, u32::from((value as i32) > 0));
    }
    if commands::echo_enabled(e) {
        commands::console_print(e, &args![MSG_SET_GHOST, value]);
    }
    true
}

// Typed from 005d0920
pub fn script_set_actor_life_state(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        if actor != 0 {
            if flag != 0 {
                typed_call!(crate::ai::FAMILY, 0x008a_ce50, crate::ai::actor_life_state::set_life_state_5(e, crate::word_as(actor), true); words actor, 1u32);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0087_faa0,
                    crate::ai::actor_core_values::end_movement(e, crate::word_as(actor))
                );
            } else {
                typed_call!(crate::ai::FAMILY, 0x008a_ce50, crate::ai::actor_life_state::set_life_state_5(e, crate::word_as(actor), false); words actor, 0u32);
            }
        }
    }
    true
}

// Typed from 005d0c90
pub fn script_mod_barter_gold(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_ACTOR_BARTER_GOLD: u32 = 0x0103_bb74;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 && a.parse_into(e, [0]).is_none() {
        return false;
    }
    if commands::echo_enabled(e) {
        let gold = typed_call!(crate::ai::FAMILY, 0x0088_4320, crate::ai::actor_core_packages::barter_gold_base(e, crate::word_as(actor)); registers actor).u32();
        commands::console_print(e, &args![MSG_ACTOR_BARTER_GOLD, gold]);
    }
    true
}

// Typed from 005d10a0
pub fn script_reset_fall_damage_timer(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        ) != 0
    {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        );
        let _timer = typed_call!(
            crate::scripts::FAMILY,
            0x005d_10f0,
            crate::scripts::fields::tesscriptfunctions_read_f32_at_544(
                e,
                crate::word_as(Ptr::<()>::new(controller))
            )
        );
    }
    true
}

// Typed from 005d4f00
pub fn script_change_actor_perk(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([perk, flag]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    let flag = u32::from(flag != 0);
    let actor = a.this_obj.addr();
    if perk != 0 && e.vcall(actor, IS_ACTOR_SLOT, &args![]).bool() {
        e.vcall(actor, CHANGE_PERK, &args![perk, flag]);
    }
    true
}

// Typed from 005d5140
pub fn script_pass_player_integer(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e);
    e.vcall(player.addr(), PLAYER_INTEGER, &args![value]);
    true
}

// Typed from 005d5200
pub fn script_show_repair_services(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_4690,
            crate::interface::interface_cpp::fn_00704690(e, crate::word_as(a.this_obj))
        );
    }
    true
}

// Typed from 005d52a0
pub fn script_remove_note(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_REMOVED_NOTE: u32 = 0x0103_c608;
    let Some([note]) = a.parse_into(e, [0]) else {
        return false;
    };
    if note != 0 {
        let player = commands::player(e);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_6b80,
            crate::ai::playercharacter_p3::fn_00966b80(
                e,
                crate::word_as(player),
                crate::word_as(note)
            )
        );
    }
    if commands::echo_enabled(e) {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(note.wrapping_add(NOTE_NAME))
            )
        );
        commands::console_print(e, &args![MSG_REMOVED_NOTE, name]);
    }
    true
}

// Typed from 005d5390
pub fn script_add_actor_faction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = a.parse_into(e, [0, 0xffff_ffff]) else {
        return false;
    };
    if first != 0 && e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_8e20,
            crate::ai::actor_factions::add_faction_change(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    true
}

// Typed from 005d5420
pub fn script_remove_actor_faction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    if value != 0 && e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_8f20,
            crate::ai::actor_p6::add_faction_change(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(value)
            )
        );
    }
    true
}

// Typed from 005d54a0
pub fn script_adjust_actor_value_to_target(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = if e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        a.this_obj.addr()
    } else {
        0
    };
    let Some([form, wanted]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if form != 0 && actor != 0 {
        let current = e
            .vcall(actor, ACTOR_GET_VALUE_SLOT, &args![form, 0u32])
            .i32();
        let difference = (wanted as i32).wrapping_sub(current);
        e.vcall(actor, ACTOR_MOD_VALUE_SLOT, &args![form, difference as f32]);
    }
    true
}

// Typed from 005d5720
pub fn script_run_combat_planner(e: &mut Engine, a: ScriptArgs) -> bool {
    if e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        let controller = e
            .vcall(
                a.this_obj.addr(),
                ACTOR_GET_COMBAT_CONTROLLER_SLOT,
                &args![],
            )
            .u32();
        if controller != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_fb80,
                crate::ai::process_tasks::combatcontroller_invoke_planner_plan(
                    e,
                    crate::word_as(controller)
                )
            );
        }
    }
    true
}

// Typed from 005d9370
pub fn script_set_player_teammate(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        e.call(0x008b_ca90, &args![a.this_obj, u32::from(flag != 0)]);
    }
    true
}

// Typed from 005d9550
pub fn script_clear_crime_marks(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_cb40,
            crate::ai::actor_p6b::clear_crime_marks(e, crate::word_as(a.this_obj))
        );
    }
    true
}

// Typed from 005d95d0
pub fn script_set_player_tag_skill(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([skill, index]) = a.parse_into(e, [u32::MAX, 0]) else {
        return false;
    };
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(skill))
    ) && (index as i32) >= 0
        && (index as i32)
            < typed_call!(
                crate::scripts::FAMILY,
                0x005d_9660,
                crate::scripts::fields::tesscriptfunctions_return_constant(e)
            ) as i32
    {
        let player = commands::player(e).addr();
        let class = typed_call!(
            crate::ai::FAMILY,
            0x0088_4350,
            crate::ai::actor_core_packages::class(e, crate::word_as(player))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x005f_6e80,
            crate::forms::components::tes_class_set_tag_skill(
                e,
                crate::word_as(class),
                crate::word_as(index),
                crate::word_as(skill)
            )
        );
    }
    true
}

// Typed from 005d9670
pub fn script_is_player_tag_skill(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_IS_PLAYER_TAG_SKILL: u32 = 0x0103_6498;
    let Some([skill]) = a.parse_into(e, [u32::MAX]) else {
        return false;
    };
    conditions::set_result(e, a.result, 0.0);
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(skill))
    ) {
        let player = commands::player(e).addr();
        let class = typed_call!(
            crate::ai::FAMILY,
            0x0088_4350,
            crate::ai::actor_core_packages::class(e, crate::word_as(player))
        );
        if typed_call!(
            crate::scripts::FAMILY,
            0x005a_5f40,
            crate::scripts::conditions_p2b::fn_005a5f40(
                e,
                crate::word_as(class),
                crate::word_as(skill)
            )
        ) {
            conditions::set_result(e, a.result, 1.0);
        }
    }
    if commands::echo_enabled(e) {
        let shown = e.mem.f64(a.result.addr());
        commands::console_print(e, &args![MSG_IS_PLAYER_TAG_SKILL, shown]);
    }
    true
}

// Typed from 005dc010
pub fn script_set_critical_stage(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_1a40,
            crate::ai::actor_p3::fn_008a1a40(e, crate::word_as(a.this_obj), crate::word_as(value))
        );
    }
    true
}

// Typed from 005dc6a0
pub fn script_set_player_mode(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e).addr();
    typed_call!(crate::scripts::FAMILY, 0x005d_c710, crate::scripts::fields::tesscriptfunctions_write_u8_at_7c7(e, crate::word_as(Ptr::<()>::new(player)), crate::word_as(u8::from(value != 0))); words Ptr::<()>::new(player), u8::from(value != 0));
    true
}

// Typed from 005dda70
pub fn script_read_actor_state_byte(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.parse(e, &[]) {
        return false;
    }
    if e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        let byte = typed_call!(
            crate::scripts::FAMILY,
            0x005a_5bb0,
            crate::scripts::conditions_p2b::fn_005a5bb0(e, crate::word_as(a.this_obj))
        );
        conditions::set_result(e, a.result, f64::from(byte));
    }
    true
}

// Typed from 005de920
pub fn script_set_hardcore(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SET_HARDCORE_INVALID: u32 = 0x0103_d1e8;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let value = value as i32;
    let player = commands::player(e).addr();
    if player == 0 || !(0..=1).contains(&value) {
        e.call(0x005b_5e40, &args![MSG_SET_HARDCORE_INVALID]);
        return false;
    }
    typed_call!(crate::ai::FAMILY, 0x0096_9e90, crate::ai::playercharacter_p4::player_character_set_hardcore(e, crate::word_as(player), crate::word_as(value), 0u8); words player, value, 0u32);
    if value != 1 {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_e9b0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_e38(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        );
    }
    true
}

// Typed from 005dfc70
pub fn script_is_actor_ref_essential(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_ESSENTIAL_INVALID: u32 = 0x0103_d2d0;
    const MSG_ESSENTIAL_VALUE: u32 = 0x0103_d300;
    conditions::set_result(e, a.result, 0.0);
    if e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        let essential = typed_call!(
            crate::ai::FAMILY,
            0x008c_1b30,
            crate::ai::actor_p7::major_crimes_bit_31(e, crate::word_as(actor))
        );
        conditions::set_result(e, a.result, essential as i32 as f64);
        if commands::echo_enabled(e) {
            let value = e.mem.f64(a.result.addr());
            commands::console_print(e, &args![MSG_ESSENTIAL_VALUE, value]);
        }
    } else if commands::echo_enabled(e) {
        commands::console_print(e, &args![MSG_ESSENTIAL_INVALID]);
    }
    true
}

// Typed from 005dfd30
pub fn script_set_actor_ref_essential(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SET_ESSENTIAL_INVALID: u32 = 0x0103_d31c;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    if e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        let essential = u32::from((value as i32) > 0);
        typed_call!(crate::ai::FAMILY, 0x008c_1ac0, crate::ai::actor_p7::set_major_crimes_bit_31(e, crate::word_as(actor), crate::word_as(essential)); words actor, essential);
    } else if commands::echo_enabled(e) {
        commands::console_print(e, &args![MSG_SET_ESSENTIAL_INVALID]);
    }
    true
}

// Typed from 005dff70
pub fn script_always_show_actor_subtitles(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SUBTITLES_INVALID: u32 = 0x0103_d388;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    if e.vcall(a.this_obj.addr(), IS_ACTOR_SLOT, &args![]).bool() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        let flag = u32::from((value as i32) > 0);
        typed_call!(crate::ai::FAMILY, 0x008c_1b50, crate::ai::actor_p7::set_always_show_subtitles(e, crate::word_as(actor), crate::word_as(flag)); words actor, flag);
    } else if commands::echo_enabled(e) {
        commands::console_print(e, &args![MSG_SUBTITLES_INVALID]);
    }
    true
}

// Typed from 005e0090
pub fn script_show_sleep_wait_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if second == 1 {
        let alt = e.controls_alt();
        if alt != 0 {
            use engine_core::extend::controls_alt::{SLEEP, WAIT};
            let flag = if first != 0 { SLEEP } else { WAIT };
            if alt & flag != 0 {
                return true;
            }
        }
        let player = commands::player(e).addr();
        typed_call!(
            crate::ai::FAMILY,
            0x0096_9fa0,
            crate::ai::playercharacter_p4::fn_00969fa0(e, crate::word_as(player))
        );
    } else {
        typed_call!(crate::interface::FAMILY, 0x0070_54f0, crate::interface::interface_cpp::interface_create_sleep_menu(e, crate::word_as(u32::from(first == 1))); words u32::from(first == 1));
    }
    true
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_ddb0, script_set_size(ScriptArgs) -> bool),
        entry!(0x005b_e5e0, script_apply_actor_flag_under_lock(ScriptArgs) -> bool),
        entry!(0x005c_1b00, script_refresh_actor_targets(ScriptArgs) -> bool),
        entry!(0x005c_20e0, script_dispel(ScriptArgs) -> bool),
        entry!(0x005c_2190, script_dispel_all(ScriptArgs) -> bool),
        entry!(0x005c_7790, script_set_player_chargen(ScriptArgs) -> bool),
        entry!(0x005c_7800, script_get_player_chargen(ScriptArgs) -> bool),
        entry!(0x005c_da20, script_is_actor_detected(ScriptArgs) -> bool),
        entry!(0x005c_de00, script_get_player_value(ScriptArgs) -> bool),
        entry!(0x005c_de40, script_set_player_value(ScriptArgs) -> bool),
        entry!(0x005c_dec0, script_add_player_counter(ScriptArgs) -> bool),
        entry!(0x005c_dfb0, script_set_pc_expelled(ScriptArgs) -> bool),
        entry!(0x005c_e360, script_get_action_ref(ScriptArgs) -> bool),
        entry!(0x005c_e3e0, script_get_self(ScriptArgs) -> bool),
        entry!(0x005c_e480, script_get_combat_target(ScriptArgs) -> bool),
        entry!(0x005c_e520, script_get_package_target(ScriptArgs) -> bool),
        entry!(0x005c_e5c0, script_get_container(ScriptArgs) -> bool),
        entry!(0x005c_e630, script_get_parent_ref(ScriptArgs) -> bool),
        entry!(0x005c_e6b0, script_get_linked_ref(ScriptArgs) -> bool),
        entry!(0x005c_e730, script_get_force_run(ScriptArgs) -> bool),
        entry!(0x005c_e7b0, script_set_force_run(ScriptArgs) -> bool),
        entry!(0x005c_e870, script_get_force_sneak(ScriptArgs) -> bool),
        entry!(0x005c_e910, script_set_force_sneak(ScriptArgs) -> bool),
        entry!(0x005c_ee70, script_queue_player_menu(ScriptArgs) -> bool),
        entry!(0x005c_fc50, script_set_player_hud(ScriptArgs) -> bool),
        entry!(0x005c_fef0, script_send_activator_to_actor(ScriptArgs) -> bool),
        entry!(0x005c_ffb0, script_set_ghost(ScriptArgs) -> bool),
        entry!(0x005d_0920, script_set_actor_life_state(ScriptArgs) -> bool),
        entry!(0x005d_0c90, script_mod_barter_gold(ScriptArgs) -> bool),
        entry!(0x005d_10a0, script_reset_fall_damage_timer(ScriptArgs) -> bool),
        entry!(0x005d_4f00, script_change_actor_perk(ScriptArgs) -> bool),
        entry!(0x005d_5140, script_pass_player_integer(ScriptArgs) -> bool),
        entry!(0x005d_5200, script_show_repair_services(ScriptArgs) -> bool),
        entry!(0x005d_52a0, script_remove_note(ScriptArgs) -> bool),
        entry!(0x005d_5390, script_add_actor_faction(ScriptArgs) -> bool),
        entry!(0x005d_5420, script_remove_actor_faction(ScriptArgs) -> bool),
        entry!(0x005d_54a0, script_adjust_actor_value_to_target(ScriptArgs) -> bool),
        entry!(0x005d_5720, script_run_combat_planner(ScriptArgs) -> bool),
        entry!(0x005d_9370, script_set_player_teammate(ScriptArgs) -> bool),
        entry!(0x005d_9550, script_clear_crime_marks(ScriptArgs) -> bool),
        entry!(0x005d_95d0, script_set_player_tag_skill(ScriptArgs) -> bool),
        entry!(0x005d_9670, script_is_player_tag_skill(ScriptArgs) -> bool),
        entry!(0x005d_c010, script_set_critical_stage(ScriptArgs) -> bool),
        entry!(0x005d_c6a0, script_set_player_mode(ScriptArgs) -> bool),
        entry!(0x005d_da70, script_read_actor_state_byte(ScriptArgs) -> bool),
        entry!(0x005d_e920, script_set_hardcore(ScriptArgs) -> bool),
        entry!(0x005d_fc70, script_is_actor_ref_essential(ScriptArgs) -> bool),
        entry!(0x005d_fd30, script_set_actor_ref_essential(ScriptArgs) -> bool),
        entry!(0x005d_ff70, script_always_show_actor_subtitles(ScriptArgs) -> bool),
        entry!(0x005e_0090, script_show_sleep_wait_menu(ScriptArgs) -> bool),
    ]
}
