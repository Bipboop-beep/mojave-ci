//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 005b5da0
pub fn tesscriptfunctions_initialize_globals_flag_0011f9fc0(e: &mut Engine) -> bool {
    const FLAG_0011F9FC0: u32 = 0x011f_9fc0;
    e.mem.set_u8(FLAG_0011F9FC0, 1u8);
    true
}

// Typed from 005b9240
pub fn tes_initialize_globals(e: &mut Engine) -> bool {
    const FLAG: u32 = 0x0126_80fc;
    const GLOBAL_0011DEA10: u32 = 0x011d_ea10;
    e.mem.set_u8(FLAG, 1u8);
    let tes = e.mem.u32(GLOBAL_0011DEA10);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6a60,
        crate::game_update::tes_helpers::cell_or_grid_query(e, crate::word_as(tes))
    );
    e.mem.set_u8(FLAG, 0u8);
    true
}

// Typed from 005b9470
pub fn tesscriptfunctions_initialize_globals_projectile_debug_flag(e: &mut Engine) {
    const PROJECTILE_DEBUG_FLAG: u32 = 0x011f_20a4;
    let flag = e.mem.u8(PROJECTILE_DEBUG_FLAG);
    e.mem.set_u8(PROJECTILE_DEBUG_FLAG, u8::from(flag == 0));
}

// Typed from 005b97d0
pub fn tesscriptfunctions_update_offset(e: &mut Engine, visible: u8) {
    const FIELD_19: u32 = 0x19;
    let manager = engine_core::typed_call!(crate::scene::FAMILY, 0x0066_4840, crate::scene::trees::tree_manager(e, 1u8); words 1u32).addr();
    e.mem.set_u8(manager + FIELD_19, visible);
}

// Typed from 005b9870
pub fn tesscriptfunctions_set_offset(e: &mut Engine, this: Ptr) {
    const FIELD_131: u32 = 0x131;
    let value = e.mem.u8(this.addr() + FIELD_131);
    e.mem.set_u8(this.addr() + FIELD_131, u8::from(value == 0));
}

// Typed from 005b9b00
pub fn tesscriptfunctions_test_limit(e: &mut Engine) -> bool {
    const LIMIT: i32 = 2;
    (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c0a0,
        crate::cell_refs::fields::renderer_read_refraction(e)
    ) != 0)
        && (engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, 0u8); words 0u32)
            >= LIMIT)
}

// Typed from 005b9f80
pub fn tesscriptfunctions_initialize_offset(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_5: u32 = 5;
    const FIELD_58: u32 = 0x58;
    e.mem.set_u8(this.addr() + FIELD_5, 1);
    e.mem
        .set_f32(this.addr() + FIELD_58, engine_core::x87::x87_quiet(value));
}

// Typed from 005ba110
pub fn tesscriptfunctions_update_global_value_address(e: &mut Engine, value: u8) {
    const FOOT_IK_OBJECT: u32 = 0x0126_7c30;
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(FOOT_IK_OBJECT))
    );
    e.mem.set_u8(address, value);
}

// Typed from 005ba130
pub fn tesscriptfunctions_set_offset_2(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_21F: u32 = 0x21f;
    const FIELD_220: u32 = 0x220;
    let allowed = (e.mem.u8(this.addr() + FIELD_21F)) != 0;
    e.mem
        .set_u8(this.addr() + FIELD_220, u8::from(allowed && (value != 0)));
}

// Typed from 005ba2d0
pub fn tesscriptfunctions_query_global_value_address(e: &mut Engine) -> u8 {
    const GRAB_IK_OBJECT: u32 = 0x0126_7c3c;
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(GRAB_IK_OBJECT))
    );
    e.mem.u8(address)
}

// Typed from 005ba2f0
pub fn tesscriptfunctions_update_global_value_address_2(e: &mut Engine, value: u8) {
    const GRAB_IK_OBJECT: u32 = 0x0126_7c3c;
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(GRAB_IK_OBJECT))
    );
    e.mem.set_u8(address, value);
}

// Typed from 005ba310
pub fn tesscriptfunctions_set_offset_3(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_21C: u32 = 0x21c;
    const FIELD_21D: u32 = 0x21d;
    let allowed = (e.mem.u8(this.addr() + FIELD_21C)) != 0;
    e.mem
        .set_u8(this.addr() + FIELD_21D, u8::from(allowed && (value != 0)));
}

// Typed from 005ba4b0
pub fn tesscriptfunctions_query_global_value_address_2(e: &mut Engine) -> u8 {
    const LOOK_IK_OBJECT: u32 = 0x0126_7c48;
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(LOOK_IK_OBJECT))
    );
    e.mem.u8(address)
}

// Typed from 005ba4d0
pub fn tesscriptfunctions_update_global_value_address_3(e: &mut Engine, value: u8) {
    const LOOK_IK_OBJECT: u32 = 0x0126_7c48;
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(LOOK_IK_OBJECT))
    );
    e.mem.set_u8(address, value);
}

// Typed from 005ba4f0
pub fn tesscriptfunctions_set_offset_4(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B1: u32 = 0xb1;
    let allowed = (e.mem.u8(this.addr() + FIELD_B0)) != 0;
    e.mem
        .set_u8(this.addr() + FIELD_B1, u8::from(allowed && (value != 0)));
}

// Typed from 005ba6b0
pub fn tesscriptfunctions_initialize_globals_flag(e: &mut Engine) {
    const FLAG: u32 = 0x011f_9fc2;
    let flag = e.mem.u8(FLAG);
    e.mem.set_u8(FLAG, u8::from(flag == 0));
}

// Typed from 005ba8d0
pub fn tesscriptfunctions_read_global(e: &mut Engine) -> u32 {
    const DEBUG_TEXT_TABLE: u32 = 0x011d_b800;
    if e.mem.u32(DEBUG_TEXT_TABLE) == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_2a90,
            crate::dispatch::operations::initialize_globals(e)
        );
    }
    e.mem.u32(DEBUG_TEXT_TABLE)
}

// Typed from 005bbc30
pub fn tesscriptfunctions_initialize_globals_flag_2(e: &mut Engine) -> bool {
    const FLAG: u32 = 0x011a_d884;
    let flag = e.mem.u8(FLAG);
    e.mem.set_u8(FLAG, u8::from(flag == 0));
    true
}

// Typed from 005bbd60
pub fn tesscriptfunctions_clear_offset(e: &mut Engine, this: Ptr, set: u8) {
    const FIELD_18: u32 = 0x18;
    let flags = e.mem.u32(this.addr() + FIELD_18);
    let flags = if set != 0 { flags | 1 } else { flags & (!1) };
    e.mem.set_u32(this.addr() + FIELD_18, flags);
}

// Typed from 005bc130
pub fn tesscriptfunctions_initialize_globals_combat_ai_flag(e: &mut Engine) -> bool {
    const COMBAT_AI_FLAG: u32 = 0x011a_4880;
    let flag = e.mem.u8(COMBAT_AI_FLAG);
    e.mem.set_u8(COMBAT_AI_FLAG, u8::from(flag == 0));
    e.mem.u8(COMBAT_AI_FLAG) != 0
}

// Typed from 005bd3c0
pub fn script_toggle_pathing_info_function(e: &mut Engine) -> bool {
    const PATHING_INFO_ON: u32 = 0x011d_73cc;
    const TEXT_PATHING: u32 = 0x0103_a1bc;
    if e.mem.u8(PATHING_INFO_ON) == 0 {
        e.mem.set_u8(PATHING_INFO_ON, 1u8);
        if !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_2fc0,
            crate::interface::interface_cpp::interface_is_debug_text_visible(e)
        ) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_3000,
                crate::interface::interface_cpp::interface_toggle_debug_text_visible(e)
            );
        }
        let debug_object = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_a8d0,
            crate::scripts::methods::tesscriptfunctions_read_global(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_29c0,
            crate::dispatch::operations::test_offset(
                e,
                crate::word_as(debug_object),
                crate::word_as(TEXT_PATHING),
                0u32
            )
        );
    } else {
        e.mem.set_u8(PATHING_INFO_ON, 0u8);
    }
    true
}

// Typed from 005bd580
pub fn tesscriptfunctions_get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_38: u32 = 0x38;
    let value = e.mem.u32(this.addr() + FIELD_38);
    if value == 0 {
        0.0
    } else {
        e.mem.f32(value)
    }
}

// Typed from 005bf770
pub fn tesscriptfunctions_clear_render_flags(e: &mut Engine, on: u8) {
    const RENDER_FLAGS: u32 = 0x011f_91d8;
    const MASK: u32 = 0x10;
    const VALUE: u32 = 0x10;
    let flags = e.mem.u32(RENDER_FLAGS);
    let flags = if on != 0 {
        flags | MASK
    } else {
        flags & (!VALUE)
    };
    e.mem.set_u32(RENDER_FLAGS, flags);
}

// Typed from 005bf7b0
pub fn tesscriptfunctions_read_global_2(e: &mut Engine) -> bool {
    const LIMIT: i32 = 3;
    const RENDER_FLAGS: u32 = 0x011f_91d8;
    const MASK: u32 = 0x10;
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, 0u8); words 0u32)
        < LIMIT
    {
        return false;
    }
    (e.mem.u32(RENDER_FLAGS) & MASK) != 0
}

// Typed from 005bf820
pub fn tesscriptfunctions_get_step(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x128;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(STEP))
    )
}

// Typed from 005bf860
pub fn tesscriptfunctions_initialize_globals(e: &mut Engine) -> bool {
    const GLOBAL: u32 = 0x0118_c000;
    let value = e.mem.u8(GLOBAL);
    e.mem.set_u8(GLOBAL, u8::from(value == 0));
    true
}

// Typed from 005bf880
pub fn tesscriptfunctions_test_in_order(e: &mut Engine) -> bool {
    let value = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_f8b0,
        crate::scripts::fields::tesscriptfunctions_read_global_u8_1(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_f8c0, crate::scripts::fields::tesscriptfunctions_write_global_u8_1(e, crate::word_as(u8::from(value != 1))); words u8::from(value != 1));
    true
}

// Typed from 005bf9a0
pub fn tesscriptfunctions_initialize_step(e: &mut Engine, this: Ptr, x: f32, y: f32) {
    const STEP: u32 = 0x2c;
    const STEP_2: u32 = 0x30;
    e.mem.set_f32(
        this.addr().wrapping_add(STEP),
        engine_core::x87::x87_quiet(x),
    );
    e.mem.set_f32(
        this.addr().wrapping_add(STEP_2),
        engine_core::x87::x87_quiet(y),
    );
}

// Typed from 005c3bd0
pub fn tesscriptfunctions_query_quest_flags_address(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_1: u32 = 1;
    let flags = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(this))
    );
    e.mem.u8(flags + FIELD_1)
}

// Typed from 005c53f0
pub fn tesscriptfunctions_query_store_byte(e: &mut Engine, this: Ptr, byte_address: u32) -> u32 {
    const FIELD_50: u32 = 0x50;
    let has_hit = (e.mem.u32(this.addr() + FIELD_50)) != 0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(
            e,
            crate::word_as(byte_address),
            crate::word_as(has_hit)
        )
    );
    byte_address
}

// Typed from 005c5560
pub fn tesscriptfunctions_read_global_3(e: &mut Engine) -> bool {
    const SETTING_A: u32 = 0x011d_e29c;
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_A))
    );
    if e.mem.u8(value) != 0 {
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1d30,
            crate::save::manager::fn_00851d30(e, crate::word_as(manager))
        );
    }
    true
}

// Typed from 005c5590
pub fn tesscriptfunctions_read_global_4(e: &mut Engine) -> bool {
    const SETTING_B: u32 = 0x011d_e2b8;
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_B))
    );
    if e.mem.u8(value) != 0 {
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0040_1290,
            crate::ai::fields::detailedactorpathhandler_return_true(
                e,
                crate::word_as(manager),
                crate::word_as(u32::MAX)
            )
        ) {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0085_1d50,
                crate::save::manager::fn_00851d50(e, crate::word_as(manager))
            );
        }
    }
    true
}

// Typed from 005cdf20
pub fn tesscriptfunctions_set_offset_5(e: &mut Engine, this: Ptr, amount: i32) {
    const FIELD_6DC: u32 = 0x6dc;
    let address = this.addr() + FIELD_6DC;
    let sum = e.mem.i32(address).wrapping_add(amount);
    e.mem
        .set_u32(address, u32::from_ne_bytes(sum.to_ne_bytes()));
}

// Typed from 005ce9f0
pub fn tesscriptfunctions_read_global_5(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const FIELD_30: u32 = 0x30;
    const FIELD_1: u32 = 1;
    let player = e.mem.u32(PLAYER);
    if player != 0 {
        let level = u32::from(
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0087_f9f0,
                crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
            ))
            .u16(),
        );
        let base = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(player))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dfe0, crate::forms::actor_base_data::set_level(e, crate::word_as(base + FIELD_30), crate::word_as(level + FIELD_1)); words base + FIELD_30, level + FIELD_1);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_6270,
            crate::interface::interface_cpp_p2::interface_create_level_up_menu(e)
        );
    }
    true
}

// Typed from 005cee30
pub fn tesscriptfunctions_read_global_6(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 2;
    if e.mem.u32(PLAYER) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5870,
            crate::interface::interface_cpp::interface_create_race_sex_menu(
                e,
                crate::word_as(ARGUMENT)
            )
        );
    }
    true
}

// Typed from 005cee50
pub fn tesscriptfunctions_read_global_7(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 3;
    if e.mem.u32(PLAYER) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5870,
            crate::interface::interface_cpp::interface_create_race_sex_menu(
                e,
                crate::word_as(ARGUMENT)
            )
        );
    }
    true
}

// Typed from 005cf640
pub fn tesscriptfunctions_create(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(PLAYER) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_7b60,
            crate::interface::menu_navigation::trait_select_menu_create(e)
        );
    }
    true
}

// Typed from 005cf660
pub fn tesscriptfunctions_create_2(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(PLAYER) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_6990,
            crate::interface::traitmenu::trait_menu_create(e)
        );
    }
    true
}

// Typed from 005cfcb0
pub fn hud_main_menu_set_hud_main_menu(e: &mut Engine, value: u8) {
    const HUD_MAIN_MENU: u32 = 0x011d_96c0;
    const HUD_FORCE_OBJECTIVE_REMINDERS: u32 = 0x205;
    let menu = e.mem.u32(HUD_MAIN_MENU);
    if menu != 0 {
        e.mem.set_u8(menu + HUD_FORCE_OBJECTIVE_REMINDERS, value);
    }
}

// Typed from 005d14d0
pub fn tesscriptfunctions_clear_player_flags_66d(e: &mut Engine, this: Ptr, flag: u8) {
    const PLAYER_FLAGS_66D: u32 = 0x66d;
    let address = this.addr() + PLAYER_FLAGS_66D;
    let flags = e.mem.u8(address);
    e.mem
        .set_u8(address, if flag != 0 { flags | 1 } else { flags & (!1) });
}

// Typed from 005d1530
pub fn tesscriptfunctions_clear_player_flags_66d_2(e: &mut Engine, this: Ptr, flag: u8) {
    const PLAYER_FLAGS_66D: u32 = 0x66d;
    const MASK: u8 = 2;
    const VALUE: u8 = 2;
    let address = this.addr() + PLAYER_FLAGS_66D;
    let flags = e.mem.u8(address);
    e.mem.set_u8(
        address,
        if flag != 0 {
            flags | MASK
        } else {
            flags & (!VALUE)
        },
    );
}

// Typed from 005d5120
pub fn tesscriptfunctions_get_offset_2(e: &mut Engine, this: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 0x44;
    const STEP: u32 = 0x20;
    let count = e.mem.u32(this + FIELD_18);
    this.wrapping_add(count.wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

// Typed from 005d8710
pub fn tesscriptfunctions_get_offset_3(e: &mut Engine, this: u32) -> u32 {
    const FIELD_34: u32 = 0x34;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this + FIELD_34)
    )
}

// Typed from 005d8a90
pub fn tesscriptfunctions_invoke_extra_data_list(e: &mut Engine, _unused_this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x310;
    const EXTRA_TYPE_73: u32 = 0x73;
    if e.vcall(actor.addr(), SLOT, &args![]).bool() {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        );
        if process != 0 {
            e.vcall(process, SLOT_2, &args![0u32]);
        }
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0140, crate::cell_refs::extra_list::remove_extra_of_type(e, crate::word_as(list), crate::word_as(EXTRA_TYPE_73)); words list, EXTRA_TYPE_73);
}

// Typed from 005d9fb0
pub fn tesscriptfunctions_get_offset_4(_e: &mut Engine, this: Ptr, flag: u32) -> u32 {
    const FIELD_478: u32 = 0x478;
    const FIELD_3F8: u32 = 0x3f8;
    if flag == 0 {
        this.addr() + FIELD_478
    } else {
        this.addr() + FIELD_3F8
    }
}

// Typed from 005dac10
pub fn tesscriptfunctions_set_offset_6(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD_1E: u32 = 0x1e;
    let address = this.addr() + FIELD_1E;
    let byte = e.mem.u8(address);
    e.mem
        .set_u8(address, if flag != 0 { byte | 1 } else { byte & (!1) });
}

// Typed from 005dbe10
pub fn tesscriptfunctions_initialize_globals_counter(e: &mut Engine) -> u32 {
    const COUNTER: u32 = 0x011b_0808;
    const MASK: u32 = 0xffff;
    const VALUE: u32 = 0xa;
    let next = e.mem.u32(COUNTER).wrapping_add(1) & MASK;
    e.mem.set_u32(COUNTER, next);
    if next == 0 {
        e.mem.set_u32(COUNTER, VALUE);
    }
    e.mem.u32(COUNTER)
}

// Typed from 005dbe40
pub fn tesscriptfunctions_get_offset_5(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_10: u32 = 0x10;
    ((e.mem.u32(this.addr() + FIELD_10)) & mask) != 0
}

// Typed from 005de0a0
pub fn tesscriptfunctions_clear_offset_2(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    const FIELD_C8: u32 = 0xc8;
    let flags = e.mem.u32(this.addr() + FIELD_C8);
    let flags = if set != 0 {
        flags | mask
    } else {
        flags & (!mask)
    };
    e.mem.set_u32(this.addr() + FIELD_C8, flags);
}

// Typed from 005de380
pub fn tesscriptfunctions_set_object_pointer(e: &mut Engine, _unused_this: Ptr) {
    const OBJECT_POINTER: u32 = 0x011d_96c0;
    const FIELD_254: u32 = 0x254;
    let object = e.mem.u32(OBJECT_POINTER);
    if object != 0 {
        e.mem.set_u8(object + FIELD_254, 1);
    }
}

// Typed from 005defe0
pub fn tesscriptfunctions_clear(e: &mut Engine, this: Ptr, flag: u8) {
    const OBJECT_FLAGS: u32 = 0x70;
    const VALUE: u32 = 8;
    const MASK: u32 = 8;
    let flags = e.mem.u32(this.addr() + OBJECT_FLAGS);
    let flags = if flag == 0 {
        flags & (!VALUE)
    } else {
        flags | MASK
    };
    e.mem.set_u32(this.addr() + OBJECT_FLAGS, flags);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005f_5800,
        crate::dispatch::forward::call_slot_48(e, crate::word_as(this))
    );
}

// Typed from 005e05b0
pub fn tesscriptfunctions_query_block_base(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const SHIFT: u32 = 9;
    let base = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8b50,
        crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(this))
    );
    base.wrapping_add(index << SHIFT)
}

// Typed from 005e0600
pub fn tesscriptfunctions_invoke_release_block(e: &mut Engine, this: Ptr) {
    let word = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_0b60,
        crate::forms::run_005e::hand_block_to_router(e, crate::word_as(word))
    );
}

// Typed from 005e0aa0
pub fn tesscriptfunctions_query_block_pool(e: &mut Engine, block_count: u32, flag: u32) -> u32 {
    const SHIFT: u32 = 9;
    const STEP: u32 = 0x7f;
    const MASK: u32 = 0xffff_ff80;
    let pool = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let size = ((block_count << SHIFT).wrapping_add(STEP)) & MASK;
    let block = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, pool)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_0ad0,
        crate::forms::run_005e::store_value_plus_size(
            e,
            crate::word_as(block),
            crate::word_as(size),
            crate::word_as(flag)
        )
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_5da0, tesscriptfunctions_initialize_globals_flag_0011f9fc0() -> bool),
        entry!(0x005b_9240, tes_initialize_globals() -> bool),
        entry!(
            0x005b_9470,
            tesscriptfunctions_initialize_globals_projectile_debug_flag()
        ),
        entry!(0x005b_97d0, tesscriptfunctions_update_offset(u8)),
        entry!(0x005b_9870, tesscriptfunctions_set_offset(Ptr)),
        entry!(0x005b_9b00, tesscriptfunctions_test_limit() -> bool),
        entry!(0x005b_9f80, tesscriptfunctions_initialize_offset(Ptr, f32)),
        entry!(
            0x005b_a110,
            tesscriptfunctions_update_global_value_address(u8)
        ),
        entry!(0x005b_a130, tesscriptfunctions_set_offset_2(Ptr, u8)),
        entry!(0x005b_a2d0, tesscriptfunctions_query_global_value_address() -> u8),
        entry!(
            0x005b_a2f0,
            tesscriptfunctions_update_global_value_address_2(u8)
        ),
        entry!(0x005b_a310, tesscriptfunctions_set_offset_3(Ptr, u8)),
        entry!(0x005b_a4b0, tesscriptfunctions_query_global_value_address_2() -> u8),
        entry!(
            0x005b_a4d0,
            tesscriptfunctions_update_global_value_address_3(u8)
        ),
        entry!(0x005b_a4f0, tesscriptfunctions_set_offset_4(Ptr, u8)),
        entry!(0x005b_a6b0, tesscriptfunctions_initialize_globals_flag()),
        entry!(0x005b_a8d0, tesscriptfunctions_read_global() -> u32),
        entry!(0x005b_bc30, tesscriptfunctions_initialize_globals_flag_2() -> bool),
        entry!(0x005b_bd60, tesscriptfunctions_clear_offset(Ptr, u8)),
        entry!(0x005b_c130, tesscriptfunctions_initialize_globals_combat_ai_flag() -> bool),
        entry!(0x005b_d3c0, script_toggle_pathing_info_function() -> bool),
        entry!(0x005b_d580, tesscriptfunctions_get_offset(Ptr) -> f32),
        entry!(0x005b_f770, tesscriptfunctions_clear_render_flags(u8)),
        entry!(0x005b_f7b0, tesscriptfunctions_read_global_2() -> bool),
        entry!(0x005b_f820, tesscriptfunctions_get_step(Ptr) -> u32),
        entry!(0x005b_f860, tesscriptfunctions_initialize_globals() -> bool),
        entry!(0x005b_f880, tesscriptfunctions_test_in_order() -> bool),
        entry!(
            0x005b_f9a0,
            tesscriptfunctions_initialize_step(Ptr, f32, f32)
        ),
        entry!(0x005c_3bd0, tesscriptfunctions_query_quest_flags_address(Ptr) -> u8),
        entry!(0x005c_53f0, tesscriptfunctions_query_store_byte(Ptr, u32) -> u32),
        entry!(0x005c_5560, tesscriptfunctions_read_global_3() -> bool),
        entry!(0x005c_5590, tesscriptfunctions_read_global_4() -> bool),
        entry!(0x005c_df20, tesscriptfunctions_set_offset_5(Ptr, i32)),
        entry!(0x005c_e9f0, tesscriptfunctions_read_global_5() -> bool),
        entry!(0x005c_ee30, tesscriptfunctions_read_global_6() -> bool),
        entry!(0x005c_ee50, tesscriptfunctions_read_global_7() -> bool),
        entry!(0x005c_f640, tesscriptfunctions_create() -> bool),
        entry!(0x005c_f660, tesscriptfunctions_create_2() -> bool),
        entry!(0x005c_fcb0, hud_main_menu_set_hud_main_menu(u8)),
        entry!(
            0x005d_14d0,
            tesscriptfunctions_clear_player_flags_66d(Ptr, u8)
        ),
        entry!(
            0x005d_1530,
            tesscriptfunctions_clear_player_flags_66d_2(Ptr, u8)
        ),
        entry!(0x005d_5120, tesscriptfunctions_get_offset_2(u32) -> u32),
        entry!(0x005d_8710, tesscriptfunctions_get_offset_3(u32) -> u32),
        entry!(
            0x005d_8a90,
            tesscriptfunctions_invoke_extra_data_list(Ptr, Ptr)
        ),
        entry!(0x005d_9fb0, tesscriptfunctions_get_offset_4(Ptr, u32) -> u32),
        entry!(0x005d_ac10, tesscriptfunctions_set_offset_6(Ptr, u8)),
        entry!(0x005d_be10, tesscriptfunctions_initialize_globals_counter() -> u32),
        entry!(0x005d_be40, tesscriptfunctions_get_offset_5(Ptr, u32) -> bool),
        entry!(0x005d_e0a0, tesscriptfunctions_clear_offset_2(Ptr, u32, u8)),
        entry!(0x005d_e380, tesscriptfunctions_set_object_pointer(Ptr)),
        entry!(0x005d_efe0, tesscriptfunctions_clear(Ptr, u8)),
        entry!(0x005e_05b0, tesscriptfunctions_query_block_base(Ptr, u32) -> u32),
        entry!(0x005e_0600, tesscriptfunctions_invoke_release_block(Ptr)),
        entry!(0x005e_0aa0, tesscriptfunctions_query_block_pool(u32, u32) -> u32),
    ]
}
