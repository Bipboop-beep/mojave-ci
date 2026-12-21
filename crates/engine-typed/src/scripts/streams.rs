//! Script commands and their callbacks.

use super::commands::{console_print, echo_enabled, on_off};
use super::run::list_item;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn spell_kind(e: &mut Engine, node: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x18;
    let entry = list_item(e, node);
    e.vcall(entry + FIELD_18, SLOT, &args![]).u32()
}

fn render_test_cell(e: &mut Engine, flag: u32) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const MSG_RENDER_TEST_CELL_FAILED: u32 = 0x0103_9894;
    const MSG_RENDER_TEST_CELL_COMPLETE: u32 = 0x0103_98b4;
    let player = e.mem.u32(PLAYER);
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    );
    if cell == 0 {
        console_print(e, &args![MSG_RENDER_TEST_CELL_FAILED]);
    } else {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00557dd0, crate::cell_refs::cell_state::tes_object_cell_render_test_cell(e, crate::word_as(cell), crate::word_as(0u32), crate::word_as(flag)); registers cell, 0u32, flag);
        console_print(e, &args![MSG_RENDER_TEST_CELL_COMPLETE]);
    }
    true
}

fn set_sky_mode(e: &mut Engine, mode: u32) {
    const TES: u32 = 0x011d_ea10;
    let tes = e.mem.u32(TES);
    let sky = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, tes)
    );
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_a3f0,
        crate::sky::state::set_mode(e, sky, mode)
    );
}

fn toggle_ai_flag(e: &mut Engine, flag: u32, message: u32) -> bool {
    let enabled = e.mem.u8(flag) == 0;
    e.mem.set_u8(flag, u8::from(enabled));
    if echo_enabled(e) {
        let state = on_off(enabled);
        console_print(e, &args![message, state]);
    }
    true
}

fn update_node(e: &mut Engine, node: u32) {
    const BLOCK_BYTES: u32 = 0xc;
    let data = e.mem.alloc(BLOCK_BYTES);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), 0.0f32, 0u8, 0u8); words data, 0.0f32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data))
    );
    e.mem.free(data);
}

fn echo_message(e: &mut Engine, message: u32) {
    if echo_enabled(e) {
        console_print(e, &args![message]);
    }
}

// Typed from 005b5b90
pub fn script_toggle_combat_stats_function(e: &mut Engine) -> bool {
    const MSG_COMBAT_STATS_REMOVED: u32 = 0x0103_9404;
    console_print(e, &args![MSG_COMBAT_STATS_REMOVED]);
    true
}

// Typed from 005b5bb0
pub fn script_player_spell_book(e: &mut Engine) -> bool {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const LIMIT: u32 = 2;
    const LIMIT_2: u32 = 3;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x3e0;
    const FIELD_1: u32 = 1;
    const MSG_SPELLS_ADDED: u32 = 0x0103_9440;
    let handler = e.mem.u32(DATA_HANDLER);
    let mut node = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_eaa0,
        crate::ai::actor_core::address_40(e, crate::word_as(handler))
    );
    let mut added = 0u32;
    while node != 0 {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(node))
        ))
        .u32()
            == 0
        {
            break;
        }
        if list_item(e, node) != 0 {
            let take = ((spell_kind(e, node) == 0) || (spell_kind(e, node) == LIMIT))
                || (spell_kind(e, node) == LIMIT_2);
            if take {
                let spell = list_item(e, node);
                let player = e.mem.u32(PLAYER);
                if e.vcall(player, SLOT, &args![spell]).bool() {
                    added += FIELD_1;
                }
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    console_print(e, &args![MSG_SPELLS_ADDED, added]);
    true
}

// Typed from 005b5cc0
pub fn script_show_who_detects_player(e: &mut Engine) -> bool {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const MSG_DETECTION_LIST_PRINTED: u32 = 0x0103_9464;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(PROCESS_LISTS),
            1u32,
            crate::word_as(-1)
        )
    );
    console_print(e, &args![MSG_DETECTION_LIST_PRINTED]);
    true
}

// Typed from 005b5cf0
pub fn script_print_ai_lists(e: &mut Engine) -> bool {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const MSG_AI_LISTS_PRINTED: u32 = 0x0103_947c;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(PROCESS_LISTS),
            0u32,
            crate::word_as(-1)
        )
    );
    console_print(e, &args![MSG_AI_LISTS_PRINTED]);
    true
}

// Typed from 005b5db0
pub fn script_freeze_renderer_accumulation(e: &mut Engine) -> bool {
    const MSG_FREEZE_RENDERER_DEPRECATED: u32 = 0x0103_9490;
    console_print(e, &args![MSG_FREEZE_RENDERER_DEPRECATED]);
    true
}

// Typed from 005b5dd0
pub fn script_toggle_occlusion(e: &mut Engine) -> bool {
    const OCCLUSION_QUERY: u32 = 0x011f_9181;
    const TEXT_ON: u32 = 0x0101_22c8;
    const TEXT_OFF: u32 = 0x0103_94c8;
    const MSG_OCCLUSION_QUERY: u32 = 0x0103_94b0;
    let enabled = e.mem.u8(OCCLUSION_QUERY) == 0;
    e.mem.set_u8(OCCLUSION_QUERY, u8::from(enabled));
    let state = if enabled { TEXT_ON } else { TEXT_OFF };
    console_print(e, &args![MSG_OCCLUSION_QUERY, state]);
    true
}

// Typed from 005b5e20
pub fn script_output_mem_contexts(e: &mut Engine) -> bool {
    const MSG_MEM_CONTEXTS_UNSUPPORTED: u32 = 0x0103_94d0;
    console_print(e, &args![MSG_MEM_CONTEXTS_UNSUPPORTED]);
    true
}

// Typed from 005b6f10
pub fn script_toggle_verbose_function(e: &mut Engine) -> bool {
    const TEXT_SHOWN: u32 = 0x0103_97c8;
    const TEXT_HIDDEN: u32 = 0x0103_97c0;
    const MSG_VERBOSE: u32 = 0x0103_97d0;
    let verbose = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_6f60, crate::scripts::fields::tesscriptfunctions_write_verbose_messages(e, crate::word_as(u8::from(verbose == 0))); words u8::from(verbose == 0));
    let state = if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0
    {
        TEXT_SHOWN
    } else {
        TEXT_HIDDEN
    };
    console_print(e, &args![MSG_VERBOSE, state]);
    true
}

// Typed from 005b6f80
pub fn script_toggle_god_mode_function(e: &mut Engine) -> bool {
    const MSG_DEMIGOD_DISABLED: u32 = 0x0103_9808;
    const TEXT_ENABLED: u32 = 0x0103_97fc;
    const TEXT_DISABLED: u32 = 0x0103_97f0;
    const MSG_GOD_MODE: u32 = 0x0103_97e4;
    let god = (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_26b0,
        crate::ai::methods::player_character_is_god_mode(e)
    ) != 0);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_26a0, crate::ai::fields::player_character_set_god_mode(e, crate::word_as(!god)); words !god);
    if (!(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_26b0,
        crate::ai::methods::player_character_is_god_mode(e)
    ) != 0))
        && (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_26f0,
            crate::ai::methods::player_character_is_demigod_mode(e)
        ) != 0)
    {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0095_26e0, crate::ai::fields::player_character_set_demigod_mode(e, crate::word_as(false)); words false);
        console_print(e, &args![MSG_DEMIGOD_DISABLED]);
    }
    let state = if (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_26b0,
        crate::ai::methods::player_character_is_god_mode(e)
    ) != 0)
    {
        TEXT_ENABLED
    } else {
        TEXT_DISABLED
    };
    console_print(e, &args![MSG_GOD_MODE, state]);
    true
}

// Typed from 005b7000
pub fn script_toggle_demigod_mode_function(e: &mut Engine) -> bool {
    const TEXT_ENABLED: u32 = 0x0103_97fc;
    const TEXT_DISABLED: u32 = 0x0103_97f0;
    const MSG_DEMIGOD_MODE: u32 = 0x0103_9820;
    let demigod = (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_26f0,
        crate::ai::methods::player_character_is_demigod_mode(e)
    ) != 0);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_26e0, crate::ai::fields::player_character_set_demigod_mode(e, crate::word_as(!demigod)); words !demigod);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_26a0, crate::ai::fields::player_character_set_god_mode(e, crate::word_as(!demigod)); words !demigod);
    let state = if (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_26f0,
        crate::ai::methods::player_character_is_demigod_mode(e)
    ) != 0)
    {
        TEXT_ENABLED
    } else {
        TEXT_DISABLED
    };
    console_print(e, &args![MSG_DEMIGOD_MODE, state]);
    true
}

// Typed from 005b7070
pub fn script_toggle_scripts_function(e: &mut Engine) -> bool {
    const TEXT_ENABLED: u32 = 0x0103_97fc;
    const TEXT_DISABLED: u32 = 0x0103_97f0;
    const MSG_SCRIPT_PROCESSING: u32 = 0x0103_9830;
    let processing = (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_c740,
        crate::scripts::tesscript::script_get_process_scripts(e)
    ) != 0);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_c730, crate::scripts::tesscript::script_set_process_scripts(e, crate::word_as(!processing)); words !processing);
    let state = if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_c740,
        crate::scripts::tesscript::script_get_process_scripts(e)
    ) != 0)
    {
        TEXT_ENABLED
    } else {
        TEXT_DISABLED
    };
    console_print(e, &args![MSG_SCRIPT_PROCESSING, state]);
    true
}

// Typed from 005b70c0
pub fn script_toggle_grass_function(e: &mut Engine) -> bool {
    const GRASS_DISPLAY_FLAG: u32 = 0x0118_c000;
    const START_VECTOR: u32 = 0x011f_426c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const TEXT_DISABLED_CAPITAL: u32 = 0x0103_985c;
    const TEXT_ENABLED_CAPITAL: u32 = 0x0103_9868;
    const MSG_GRASS_DISPLAY: u32 = 0x0103_9848;
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_f4c0,
        crate::cell_refs::local_map::grass_node(e)
    );
    if object == 0 {
        return true;
    }
    let shown = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(object))
    );
    let flag = !shown;
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(flag)); words object, flag);
    e.mem.set_u8(GRASS_DISPLAY_FLAG, u8::from(!flag));
    if flag {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_2a20,
            crate::shader::grass::clear_caches(e)
        );
    } else {
        let holder = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let animation = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(holder))
        );
        if animation != 0 {
            let start = [
                e.mem.u32(START_VECTOR),
                e.mem.u32(START_VECTOR + FIELD_4),
                e.mem.u32(START_VECTOR + FIELD_8),
            ];
            let vector = engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(animation))
            );
            let words = [
                e.mem.u32(vector),
                e.mem.u32(vector + FIELD_4),
                e.mem.u32(vector + FIELD_8),
            ];
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0057_d0a0,
                crate::forms::grass_points::fn_0057d0a0(
                    e,
                    crate::word_as(words[0]),
                    crate::word_as(words[1]),
                    crate::word_as(words[2]),
                    crate::word_as(start[0]),
                    crate::word_as(start[1]),
                    crate::word_as(start[2]),
                    crate::word_as(0.0f32)
                )
            );
        }
    }
    let state = if flag {
        TEXT_DISABLED_CAPITAL
    } else {
        TEXT_ENABLED_CAPITAL
    };
    console_print(e, &args![MSG_GRASS_DISPLAY, state]);
    true
}

// Typed from 005b7250
pub fn render_test_cell_from_navmesh(e: &mut Engine) -> bool {
    render_test_cell(e, 1)
}

// Typed from 005b72a0
pub fn render_test_cell_from_player(e: &mut Engine) -> bool {
    render_test_cell(e, 0)
}

// Typed from 005b7420
pub fn script_toggle_emotions_function(e: &mut Engine) -> bool {
    const TEXT_ENABLED_CAPITAL: u32 = 0x0103_9868;
    const TEXT_DISABLED_CAPITAL: u32 = 0x0103_985c;
    const MSG_NPC_EMOTIONS: u32 = 0x0103_9934;
    let flag = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_7470,
        crate::scripts::fields::tesscriptfunctions_read_emotions_flag(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_7480, crate::scripts::fields::tesscriptfunctions_write_emotions_flag(e, crate::word_as(u8::from(flag == 0))); words u8::from(flag == 0));
    let state = if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_7470,
        crate::scripts::fields::tesscriptfunctions_read_emotions_flag(e)
    ) != 0
    {
        TEXT_ENABLED_CAPITAL
    } else {
        TEXT_DISABLED_CAPITAL
    };
    console_print(e, &args![MSG_NPC_EMOTIONS, state]);
    true
}

// Typed from 005b8fc0
pub fn set_base_map_texture(e: &mut Engine, this: Ptr, texture: u32) {
    const MAPS: u32 = 0x1c;
    const WORD_BYTES: u32 = 4;
    const MAP_BYTES: u32 = 0x10;
    let list = this.addr() + MAPS;
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, list, 0)
    );
    let existing = e.mem.u32(slot);
    let cell = e.mem.alloc(WORD_BYTES);
    e.mem.set_u32(cell, existing);
    if existing == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(MAP_BYTES))
        )
        .addr();
        let map = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_9dd0, crate::nimain::texturing_property::map_construct_default(e, crate::word_as(block)); registers block).u32()
        };
        e.mem.set_u32(cell, map);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(e, crate::word_as(list), 0u32, crate::word_as(cell))
        );
    }
    let map = e.mem.u32(cell);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_c540,
        crate::scene::frame::assign_at_8(e, crate::word_as(map), crate::word_as(texture))
    );
    e.mem.free(cell);
}

// Typed from 005b9100
pub fn script_toggle_conversation_stats_function(e: &mut Engine) -> bool {
    const TEXT_SHOWN: u32 = 0x0103_97c8;
    const TEXT_HIDDEN: u32 = 0x0103_97c0;
    const MSG_CONVERSATION_STATS: u32 = 0x0103_996c;
    let flag = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9160,
        crate::scripts::fields::tesscriptfunctions_read_conversation_stats_flag(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_9150, crate::scripts::fields::tesscriptfunctions_write_conversation_stats_flag(e, crate::word_as(u8::from(flag == 0))); words u8::from(flag == 0));
    let state = if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9160,
        crate::scripts::fields::tesscriptfunctions_read_conversation_stats_flag(e)
    ) != 0
    {
        TEXT_SHOWN
    } else {
        TEXT_HIDDEN
    };
    console_print(e, &args![MSG_CONVERSATION_STATS, state]);
    true
}

// Typed from 005b9170
pub fn script_toggle_full_help(e: &mut Engine) -> bool {
    const TEXT_SHOWN: u32 = 0x0103_97c8;
    const TEXT_HIDDEN: u32 = 0x0103_97c0;
    const MSG_TOGGLE_FULL_HELP: u32 = 0x0103_9984;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3100,
        crate::interface::interface_cpp::interface_toggle_full_help(e)
    );
    let state = if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3150,
        crate::interface::interface_cpp::interface_get_full_help(e)
    ) != 0)
    {
        TEXT_SHOWN
    } else {
        TEXT_HIDDEN
    };
    console_print(e, &args![MSG_TOGGLE_FULL_HELP, state]);
    true
}

// Typed from 005b91b0
pub fn script_toggle_magic_stats_function(e: &mut Engine) -> bool {
    const TEXT_SHOWN: u32 = 0x0103_97c8;
    const TEXT_HIDDEN: u32 = 0x0103_97c0;
    const MSG_MAGIC_STATS: u32 = 0x0103_9998;
    let flag = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9210,
        crate::scripts::fields::tesscriptfunctions_read_magic_stats_flag(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_9200, crate::scripts::fields::tesscriptfunctions_write_magic_stats_flag(e, crate::word_as(u8::from(flag == 0))); words u8::from(flag == 0));
    let state = if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9210,
        crate::scripts::fields::tesscriptfunctions_read_magic_stats_flag(e)
    ) != 0
    {
        TEXT_SHOWN
    } else {
        TEXT_HIDDEN
    };
    console_print(e, &args![MSG_MAGIC_STATS, state]);
    true
}

// Typed from 005b9370
pub fn script_toggle_borders_function(e: &mut Engine) -> bool {
    const BORDERS_FLAG: u32 = 0x011c_ae44;
    const TES: u32 = 0x011d_ea10;
    const MSG_BORDERS: u32 = 0x0103_99a8;
    let flag = e.mem.u8(BORDERS_FLAG) ^ 1;
    e.mem.set_u8(BORDERS_FLAG, flag);
    let tes = e.mem.u32(TES);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    ) == 0
    {
        let flag = e.mem.u8(BORDERS_FLAG);
        let tes = e.mem.u32(TES);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_6cb0, crate::game_update::tes_helpers::set_byte_60(e, crate::word_as(tes), crate::word_as(u32::from(flag))); words tes, u32::from(flag));
    }
    if echo_enabled(e) {
        let state = on_off(e.mem.u8(BORDERS_FLAG) != 0);
        console_print(e, &args![MSG_BORDERS, state]);
    }
    true
}

// Typed from 005b9400
pub fn script_toggle_projectile_debug_function(e: &mut Engine) -> bool {
    const MSG_PROJECTILE_DEBUG_1: u32 = 0x0103_9a88;
    const MSG_PROJECTILE_DEBUG_2: u32 = 0x0103_9a68;
    const MSG_PROJECTILE_DEBUG_3: u32 = 0x0103_9a44;
    const MSG_PROJECTILE_DEBUG_4: u32 = 0x0103_99f8;
    const MSG_PROJECTILE_DEBUG_5: u32 = 0x0103_99c0;
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9470,
        crate::scripts::methods::tesscriptfunctions_initialize_globals_projectile_debug_flag(e)
    );
    if echo_enabled(e) {
        for message in [
            MSG_PROJECTILE_DEBUG_1,
            MSG_PROJECTILE_DEBUG_2,
            MSG_PROJECTILE_DEBUG_3,
            MSG_PROJECTILE_DEBUG_4,
            MSG_PROJECTILE_DEBUG_5,
        ] {
            console_print(e, &args![message]);
        }
    }
    true
}

// Typed from 005b9490
pub fn script_toggle_menus_function(e: &mut Engine) -> bool {
    const MENUS_FLAG: u32 = 0x0118_c6f0;
    const MSG_MENUS: u32 = 0x0103_9ab8;
    let flag = e.mem.u8(MENUS_FLAG) ^ 1;
    e.mem.set_u8(MENUS_FLAG, flag);
    let flag = e.mem.u8(MENUS_FLAG);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3810, crate::interface::interface_cpp::fn_00703810(e, crate::word_as(u32::from(flag))); words u32::from(flag));
    if echo_enabled(e) {
        let state = on_off(e.mem.u8(MENUS_FLAG) != 0);
        console_print(e, &args![MSG_MENUS, state]);
    }
    true
}

// Typed from 005b9540
pub fn script_toggle_sky_function(e: &mut Engine) -> bool {
    const SKY_FLAG: u32 = 0x011c_ae45;
    const TES: u32 = 0x011d_ea10;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 2;
    const MSG_SKY: u32 = 0x0103_9ac4;
    let flag = e.mem.u8(SKY_FLAG) ^ 1;
    e.mem.set_u8(SKY_FLAG, flag);
    if e.mem.u32(TES) != 0 {
        if e.mem.u8(SKY_FLAG) != 0 {
            set_sky_mode(e, 0);
        } else {
            let tes = e.mem.u32(TES);
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(tes))
            ) == 0
            {
                set_sky_mode(e, ARGUMENT);
            } else {
                let tes = e.mem.u32(TES);
                let cell = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005f_36f0,
                    crate::ai::movement::word_at_34(e, crate::word_as(tes))
                );
                if engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_4b10,
                    crate::game_update::tes_cells::shows_sky(e, crate::word_as(cell))
                ) {
                    set_sky_mode(e, ARGUMENT_2);
                } else {
                    set_sky_mode(e, 1);
                }
            }
        }
    }
    if echo_enabled(e) {
        let state = on_off(e.mem.u8(SKY_FLAG) == 0);
        console_print(e, &args![MSG_SKY, state]);
    }
    true
}

// Typed from 005b9720
pub fn script_toggle_leaves_function(e: &mut Engine) -> bool {
    const MSG_LEAVES: u32 = 0x0103_9afc;
    let visible = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x005b_9790,
        crate::scene::trees::leaves_visible(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_97d0, crate::scripts::methods::tesscriptfunctions_update_offset(e, crate::word_as(u8::from(!visible))); words u8::from(!visible));
    if echo_enabled(e) {
        let visible = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x005b_9790,
            crate::scene::trees::leaves_visible(e)
        );
        console_print(e, &args![MSG_LEAVES, on_off(visible)]);
    }
    true
}

// Typed from 005b97f0
pub fn script_toggle_wireframe_function(e: &mut Engine) -> bool {
    const WIREFRAME_FLAG: u32 = 0x011c_ae46;
    const MSG_WIREFRAME: u32 = 0x0103_9b0c;
    let flag = e.mem.u8(WIREFRAME_FLAG) ^ 1;
    e.mem.set_u8(WIREFRAME_FLAG, flag);
    let _unused = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let target = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_9870,
        crate::scripts::methods::tesscriptfunctions_set_offset(
            e,
            crate::word_as(Ptr::<()>::new(target))
        )
    );
    if echo_enabled(e) {
        let state = on_off(e.mem.u8(WIREFRAME_FLAG) != 0);
        console_print(e, &args![MSG_WIREFRAME, state]);
    }
    true
}

// Typed from 005b9ea0
pub fn script_set_target_dof(e: &mut Engine) -> bool {
    const MSG_NO_LONGER_SUPPORTED: u32 = 0x0103_9bb0;
    if echo_enabled(e) {
        console_print(e, &args![MSG_NO_LONGER_SUPPORTED]);
    }
    true
}

// Typed from 005ba560
pub fn script_toggle_ragdoll_anim(e: &mut Engine) -> bool {
    const MSG_RAGDOLL_ANIMATION: u32 = 0x0103_9c38;
    let flag = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_24d0,
        crate::cell_refs::methods::tesobjectcell_query_byte_holder_get(e)
    );
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_6c90, crate::game_update::tes_helpers::set_ragdoll_byte(e, crate::word_as(u32::from(flag) ^ 1)); words u32::from(flag) ^ 1);
    if echo_enabled(e) {
        let flag = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_24d0,
            crate::cell_refs::methods::tesobjectcell_query_byte_holder_get(e)
        );
        console_print(e, &args![MSG_RAGDOLL_ANIMATION, on_off(flag != 0)]);
    }
    true
}

// Typed from 005ba6d0
pub fn script_toggle_lite_brite_function(e: &mut Engine) -> bool {
    const MSG_LITE_BRITE: u32 = 0x0103_9c50;
    let flag = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_a740,
        crate::scripts::fields::tesscriptfunctions_read_lite_brite_flag(e)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_a750, crate::scripts::fields::tesscriptfunctions_write_lite_brite_flag(e, crate::word_as(u8::from(flag == 0))); words u8::from(flag == 0));
    if echo_enabled(e) {
        let flag = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_a740,
            crate::scripts::fields::tesscriptfunctions_read_lite_brite_flag(e)
        );
        console_print(e, &args![MSG_LITE_BRITE, on_off(flag != 0)]);
    }
    true
}

// Typed from 005ba760
pub fn script_toggle_debug_text_function(e: &mut Engine) -> bool {
    const MSG_DEBUG_TEXT: u32 = 0x0103_9c64;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3000,
        crate::interface::interface_cpp::interface_toggle_debug_text_visible(e)
    );
    if echo_enabled(e) {
        let visible = engine_core::typed_call!(crate::interface::FAMILY, 0x0070_2fc0, crate::interface::interface_cpp::interface_is_debug_text_visible(e); registers ).u8();
        console_print(
            e,
            &args![MSG_DEBUG_TEXT, {
                let flag = visible != 0;
                on_off(flag)
            }],
        );
    }
    true
}

// Typed from 005bbda0
pub fn script_toggle_ai_detection(e: &mut Engine) -> bool {
    const AI_DETECTION_FLAG: u32 = 0x011f_1221;
    const MSG_AI_DETECTION_IS: u32 = 0x0103_9f44;
    let flag = e.mem.u8(AI_DETECTION_FLAG);
    e.mem.set_u8(AI_DETECTION_FLAG, u8::from(flag == 0));
    if echo_enabled(e) {
        let flag = e.mem.u8(AI_DETECTION_FLAG);
        console_print(e, &args![MSG_AI_DETECTION_IS, on_off(flag != 0)]);
    }
    true
}

// Typed from 005bc0d0
pub fn script_toggle_combat_ai(e: &mut Engine) -> bool {
    const MSG_ALL_COMBAT_AI_PROCESSING_IS: u32 = 0x0103_9f8c;
    let flag = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_c130,
        crate::scripts::methods::tesscriptfunctions_initialize_globals_combat_ai_flag(e)
    );
    if echo_enabled(e) {
        console_print(e, &args![MSG_ALL_COMBAT_AI_PROCESSING_IS, on_off(flag)]);
    }
    true
}

// Typed from 005bc3b0
pub fn script_toggle_high_process(e: &mut Engine) -> bool {
    const HIGH_PROCESS_FLAG: u32 = 0x011f_1228;
    const MSG_HIGH_AI_PROCESSING_IS: u32 = 0x0103_9fe4;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    let flag = e.mem.u8(HIGH_PROCESS_FLAG);
    e.mem.set_u8(HIGH_PROCESS_FLAG, u8::from(flag == 0));
    if echo_enabled(e) {
        let flag = e.mem.u8(HIGH_PROCESS_FLAG);
        console_print(e, &args![MSG_HIGH_AI_PROCESSING_IS, on_off(flag != 0)]);
    }
    if e.mem.u8(HIGH_PROCESS_FLAG) == 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_1ba0,
            crate::ai::process_lists::turn_off_movement_in_high(e, crate::word_as(PROCESS_LISTS))
        );
    }
    true
}

// Typed from 005bc430
pub fn script_toggle_low_process(e: &mut Engine) -> bool {
    const AI_LOW_PROCESS: u32 = 0x011f_1229;
    const MSG_AI_LOW: u32 = 0x0103_a00c;
    toggle_ai_flag(e, AI_LOW_PROCESS, MSG_AI_LOW)
}

// Typed from 005bc4a0
pub fn script_toggle_middle_low_process(e: &mut Engine) -> bool {
    const AI_MIDDLE_LOW_PROCESS: u32 = 0x011f_122b;
    const MSG_AI_MIDDLE_LOW: u32 = 0x0103_a034;
    toggle_ai_flag(e, AI_MIDDLE_LOW_PROCESS, MSG_AI_MIDDLE_LOW)
}

// Typed from 005bc510
pub fn script_toggle_middle_high_process(e: &mut Engine) -> bool {
    const AI_MIDDLE_HIGH_PROCESS: u32 = 0x011f_122a;
    const MSG_AI_MIDDLE_HIGH: u32 = 0x0103_a064;
    toggle_ai_flag(e, AI_MIDDLE_HIGH_PROCESS, MSG_AI_MIDDLE_HIGH)
}

// Typed from 005bc580
pub fn script_toggle_ai_schedules(e: &mut Engine) -> bool {
    const AI_SCHEDULES: u32 = 0x011f_122c;
    const MSG_AI_SCHEDULES: u32 = 0x0103_a094;
    toggle_ai_flag(e, AI_SCHEDULES, MSG_AI_SCHEDULES)
}

// Typed from 005c0740
pub fn script_set_pos_base(e: &mut Engine, reference: Ptr, axis: u8, value: f32) {
    const POSITION_SLOT: u32 = 0x1f4;
    const COORDINATES: u32 = 3;
    const POSITION_BYTES: u32 = COORDINATES * 4;
    const X_AXIS: u8 = b'X';
    const Y_AXIS: u8 = b'Y';
    const Y_OFFSET: u32 = 4;
    const Z_AXIS: u8 = b'Z';
    const Z_OFFSET: u32 = 8;
    const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const RTTI_MOBILE_OBJECT: u32 = 0x0118_4920;
    const NODE_SLOT: u32 = 0x1d0;
    if reference.is_null() {
        return;
    }
    let object = reference.addr();
    let position = e.vcall(object, POSITION_SLOT, &args![]).u32();
    let vector = e.mem.alloc(POSITION_BYTES);
    crate::dispatch::copy_words(e, position, vector, COORDINATES);
    match axis {
        X_AXIS => e.mem.set_f32(vector, value),
        Y_AXIS => e.mem.set_f32(vector + Y_OFFSET, value),
        Z_AXIS => e.mem.set_f32(vector + Z_OFFSET, value),
        _ => {}
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(reference),
            crate::word_as(vector)
        )
    );
    let mobile = e
        .call(
            0x00ec_43fb,
            &args![
                reference,
                0u32,
                RTTI_TES_OBJECT_REFR,
                RTTI_MOBILE_OBJECT,
                0u32
            ],
        )
        .u32();
    if mobile != 0 {
        let controller = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(mobile))
        );
        if (controller != 0)
            && (!e
                .call(0x005c_0860, &args![Ptr::<()>::new(controller)])
                .bool())
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_20e0,
                crate::cell_refs::object_refr::bhk_character_controller_set_position(
                    e,
                    crate::word_as(controller),
                    crate::word_as(vector)
                )
            );
        }
    }
    let node = e.vcall(object, NODE_SLOT, &args![]).u32();
    if node != 0 {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(vector))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_bd00,
            crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                e,
                crate::word_as(node),
                1
            )
        );
        update_node(e, node);
    }
    e.mem.free(vector);
}

// Typed from 005c40d0
pub fn script_show_1st_person_function(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const MSG_NORMAL_FIRST_PERSON: u32 = 0x0103_ae30;
    const MSG_NORMAL_THIRD_PERSON: u32 = 0x0103_ae18;
    const MSG_FIRST_AND_THIRD_PERSON: u32 = 0x0103_adf4;
    const MSG_FIRST_IN_THIRD_CAMERA: u32 = 0x0103_adc4;
    let player = e.mem.u32(PLAYER);
    if (engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(player))
    ) != 0)
    {
        let source = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(source))
        ) {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(Ptr::<()>::new(player)), crate::word_as(0u8)); words Ptr::<()>::new(player), 0u8);
            echo_message(e, MSG_NORMAL_FIRST_PERSON);
        } else {
            let source = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(source))
            ) {
                let source = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
                engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(source), 1u8); words source, 1u32);
                echo_message(e, MSG_NORMAL_THIRD_PERSON);
            } else {
                let source = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
                engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(source), 0u8); words source, 0u32);
                echo_message(e, MSG_FIRST_AND_THIRD_PERSON);
            }
        }
    } else {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(Ptr::<()>::new(player)), crate::word_as(1u8)); words Ptr::<()>::new(player), 1u8);
        echo_message(e, MSG_FIRST_IN_THIRD_CAMERA);
    }
    true
}

// Typed from 005c57f0
pub fn script_toggle_trees(e: &mut Engine) -> bool {
    const TEXT_NOT_CULLED: u32 = 0x0103_b198;
    const TEXT_CULLED: u32 = 0x0103_b140;
    const MSG_ALL_TREES: u32 = 0x0103_b180;
    let culled = (engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0054_ee20,
        crate::scene::trees::trees_on(e)
    ) != 0);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ee60, crate::cell_refs::local_map::set_trees_on(e, crate::word_as(!culled)); words !culled);
    let text = if (engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0054_ee20,
        crate::scene::trees::trees_on(e)
    ) != 0)
    {
        TEXT_NOT_CULLED
    } else {
        TEXT_CULLED
    };
    console_print(e, &args![MSG_ALL_TREES, text]);
    true
}

// Typed from 005c5a00
pub fn print_console_callback(e: &mut Engine, text: u32) {
    let text = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
    console_print(e, &args![text]);
}

// Typed from 005d8660
pub fn script_toggle_vats_light(e: &mut Engine) -> bool {
    const OBJECT_AT_11F2250: u32 = 0x011f_2250;
    const MSG_VATS_LIGHTING_ON: u32 = 0x0103_cf3c;
    const MSG_VATS_LIGHTING_OFF: u32 = 0x0103_cf28;
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_8710,
        crate::scripts::methods::tesscriptfunctions_get_offset_3(
            e,
            crate::word_as(OBJECT_AT_11F2250)
        )
    ) == 0
    {
        return true;
    }
    let first = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_8710,
        crate::scripts::methods::tesscriptfunctions_get_offset_3(
            e,
            crate::word_as(OBJECT_AT_11F2250)
        )
    );
    let derived = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_6540,
        crate::cell_refs::methods::teswater_get_offset(e, crate::word_as(first))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(derived))
    ) {
        console_print(e, &args![MSG_VATS_LIGHTING_ON]);
        let value = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_8710,
            crate::scripts::methods::tesscriptfunctions_get_offset_3(
                e,
                crate::word_as(OBJECT_AT_11F2250)
            )
        );
        let derived = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_6540,
            crate::cell_refs::methods::teswater_get_offset(e, crate::word_as(value))
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(derived), 0u8); words derived, 0u32);
        let value = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_8710,
            crate::scripts::methods::tesscriptfunctions_get_offset_3(
                e,
                crate::word_as(OBJECT_AT_11F2250)
            )
        );
        let entry = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_d270,
            crate::scene_node::lists::queue_update(e, crate::word_as(entry), crate::word_as(value))
        );
    } else {
        console_print(e, &args![MSG_VATS_LIGHTING_OFF]);
        let value = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_8710,
            crate::scripts::methods::tesscriptfunctions_get_offset_3(
                e,
                crate::word_as(OBJECT_AT_11F2250)
            )
        );
        let derived = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_6540,
            crate::cell_refs::methods::teswater_get_offset(e, crate::word_as(value))
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(derived), 1u8); words derived, 1u32);
    }
    true
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_5b90, script_toggle_combat_stats_function() -> bool),
        entry!(0x005b_5bb0, script_player_spell_book() -> bool),
        entry!(0x005b_5cc0, script_show_who_detects_player() -> bool),
        entry!(0x005b_5cf0, script_print_ai_lists() -> bool),
        entry!(0x005b_5db0, script_freeze_renderer_accumulation() -> bool),
        entry!(0x005b_5dd0, script_toggle_occlusion() -> bool),
        entry!(0x005b_5e20, script_output_mem_contexts() -> bool),
        entry!(0x005b_6f10, script_toggle_verbose_function() -> bool),
        entry!(0x005b_6f80, script_toggle_god_mode_function() -> bool),
        entry!(0x005b_7000, script_toggle_demigod_mode_function() -> bool),
        entry!(0x005b_7070, script_toggle_scripts_function() -> bool),
        entry!(0x005b_70c0, script_toggle_grass_function() -> bool),
        entry!(0x005b_7250, render_test_cell_from_navmesh() -> bool),
        entry!(0x005b_72a0, render_test_cell_from_player() -> bool),
        entry!(0x005b_7420, script_toggle_emotions_function() -> bool),
        entry!(0x005b_8fc0, set_base_map_texture(Ptr, u32)),
        entry!(0x005b_9100, script_toggle_conversation_stats_function() -> bool),
        entry!(0x005b_9170, script_toggle_full_help() -> bool),
        entry!(0x005b_91b0, script_toggle_magic_stats_function() -> bool),
        entry!(0x005b_9370, script_toggle_borders_function() -> bool),
        entry!(0x005b_9400, script_toggle_projectile_debug_function() -> bool),
        entry!(0x005b_9490, script_toggle_menus_function() -> bool),
        entry!(0x005b_9540, script_toggle_sky_function() -> bool),
        entry!(0x005b_9720, script_toggle_leaves_function() -> bool),
        entry!(0x005b_97f0, script_toggle_wireframe_function() -> bool),
        entry!(0x005b_9ea0, script_set_target_dof() -> bool),
        entry!(0x005b_a560, script_toggle_ragdoll_anim() -> bool),
        entry!(0x005b_a6d0, script_toggle_lite_brite_function() -> bool),
        entry!(0x005b_a760, script_toggle_debug_text_function() -> bool),
        entry!(0x005b_bda0, script_toggle_ai_detection() -> bool),
        entry!(0x005b_c0d0, script_toggle_combat_ai() -> bool),
        entry!(0x005b_c3b0, script_toggle_high_process() -> bool),
        entry!(0x005b_c430, script_toggle_low_process() -> bool),
        entry!(0x005b_c4a0, script_toggle_middle_low_process() -> bool),
        entry!(0x005b_c510, script_toggle_middle_high_process() -> bool),
        entry!(0x005b_c580, script_toggle_ai_schedules() -> bool),
        entry!(0x005c_0740, script_set_pos_base(Ptr, u8, f32)),
        entry!(0x005c_40d0, script_show_1st_person_function() -> bool),
        entry!(0x005c_57f0, script_toggle_trees() -> bool),
        entry!(0x005c_5a00, print_console_callback(u32)),
        entry!(0x005d_8660, script_toggle_vats_light() -> bool),
    ]
}
