//! Commands for actor state, object placement and quest progression.

use super::command_queries::ni_pointer_get;
use super::commands::{
    call_condition, console_print, echo_enabled, parse, parse_into, parse_params, player,
    ScriptArgs,
};
use super::conditions::set_result;
use engine_core::args;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
use engine_core::x87::{x87_add, x87_load32, x87_mul, x87_quiet_bits, x87_store32, x87_sub};
enum CombatOption {
    Toggle { global: u32, message: u32 },

    Colour,

    Size,
}
const ACTION_BIT_DEFAULT_OPEN: u32 = 8;
const ACTOR_BASE_DATA_GET_LEVEL: u32 = 0x0047_ded0;
const ACTOR_BASE_STRING_OFFSET: u32 = 0xd0;
const ACTOR_GET_COMBAT_CONTROLLER_SLOT: u32 = 0x428;
const ACTOR_GET_PERK_RANK_SLOT: u32 = 0x4a0;
const ACTOR_PROCESSING_FLAG: u32 = 0xbc;
const ACTOR_SET_PERK_RANK_SLOT: u32 = 0x498;
const ACTOR_SLOT_218: u32 = 0x218;
const ACTOR_SLOT_360: u32 = 0x360;
const ACTOR_SLOT_374: u32 = 0x374;
const ACTOR_SLOT_410: u32 = 0x410;
const ACTOR_SLOT_428: u32 = 0x428;
const ACTOR_SLOT_434: u32 = 0x434;
const ADD_CHANGE_SLOT: u32 = 0x48;
const ARRAY_AT_4: u32 = 0x0071_7e50;
const AWARDS_DISABLED: u32 = 0x011d_8ce4;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const BS_FILE_SIZE: u32 = 0x160;
const CATEGORY_ACTOR: u32 = 0x0103_95c8;
const CATEGORY_EFFECTS: u32 = 0x0103_9590;
const CATEGORY_LOD: u32 = 0x0103_9578;
const CATEGORY_MENUS: u32 = 0x0103_95ac;
const CATEGORY_MISCREF: u32 = 0x0103_9568;
const CATEGORY_SKY: u32 = 0x0103_9584;
const CATEGORY_SYSTEM: u32 = 0x0103_962c;
const CATEGORY_WATER: u32 = 0x0102_3014;
const CHANGE_FLAGS_ACTOR_BASE: u32 = 0x20;
const CHANGE_FLAGS_STRING: u32 = 4;
const CHANGE_FLAG_OPEN_STATE: u32 = 0x0040_0000;
const CHANGE_FLAG_SECURITRON_FACE_A: u32 = 0x1000_0000;
const CHANGE_FLAG_SECURITRON_FACE_B: u32 = 0xa406_1840;
const CHARACTER_PROGRESSION_FORCE_LEVEL: u32 = 0x008d_5300;
const COMBAT_DEBUG_READ_ORDER: [u32; 17] = [
    0x011f_1680,
    0x011f_1ba0,
    0x011f_1878,
    0x011f_1858,
    0x011f_1b24,
    0x011f_1674,
    0x011f_1814,
    0x011f_168c,
    0x011f_16e0,
    0x011f_16c0,
    0x011f_15a4,
    0x011f_15b0,
    0x011f_1824,
    0x011f_15d0,
    0x011f_197c,
    0x011f_1c4c,
    0x011f_15ec,
];
const COMBAT_DEBUG_WRITE_ORDER: [u32; 17] = [
    0x011f_1680,
    0x011f_1ba0,
    0x011f_1878,
    0x011f_1858,
    0x011f_1b24,
    0x011f_1674,
    0x011f_168c,
    0x011f_1814,
    0x011f_16e0,
    0x011f_16c0,
    0x011f_15a4,
    0x011f_15b0,
    0x011f_1824,
    0x011f_15d0,
    0x011f_197c,
    0x011f_1c4c,
    0x011f_15ec,
];
const COMBAT_GROUP_STRATEGY_BY_NAME: u32 = 0x0099_0250;
const COMBAT_OPTIONS: [(&[u32], CombatOption); 19] = [
    // "cover"
    (
        &[0x0103_cacc],
        CombatOption::Toggle {
            global: 0x011f_1680,
            message: 0x0103_ca9c,
        },
    ),
    // "covertext"
    (
        &[0x0103_ca90],
        CombatOption::Toggle {
            global: 0x011f_16c0,
            message: 0x0103_ca60,
        },
    ),
    // "cover2", "coversearch"
    (
        &[0x0103_ca58, 0x0103_ca4c],
        CombatOption::Toggle {
            global: 0x011f_1674,
            message: 0x0103_ca24,
        },
    ),
    // "cover2text", "coversearchtext"
    (
        &[0x0103_ca18, 0x0103_ca08],
        CombatOption::Toggle {
            global: 0x011f_16e0,
            message: 0x0103_c9dc,
        },
    ),
    // "cover3", "coversearch2"
    (
        &[0x0103_c9d4, 0x0103_c9c4],
        CombatOption::Toggle {
            global: 0x011f_168c,
            message: 0x0103_c990,
        },
    ),
    // "threats"
    (
        &[0x0103_c988],
        CombatOption::Toggle {
            global: 0x011f_1ba0,
            message: 0x0103_c964,
        },
    ),
    // "groups"
    (
        &[0x0103_c95c],
        CombatOption::Toggle {
            global: 0x011f_1878,
            message: 0x0103_c938,
        },
    ),
    // "groups2"
    (
        &[0x0103_c930],
        CombatOption::Toggle {
            global: 0x011f_1858,
            message: 0x0103_c90c,
        },
    ),
    // "targets"
    (
        &[0x0103_c904],
        CombatOption::Toggle {
            global: 0x011f_1b24,
            message: 0x0103_c8e0,
        },
    ),
    // "search"
    (
        &[0x0103_c8d8],
        CombatOption::Toggle {
            global: 0x011f_1814,
            message: 0x0103_c8b4,
        },
    ),
    // "guard"
    (
        &[0x0103_c8ac],
        CombatOption::Toggle {
            global: 0x011f_15b0,
            message: 0x0103_c884,
        },
    ),
    // "cluster", "clusters"
    (
        &[0x0103_c87c, 0x0103_c870],
        CombatOption::Toggle {
            global: 0x011f_1824,
            message: 0x0103_c844,
        },
    ),
    // "text"
    (
        &[0x0103_c83c],
        CombatOption::Toggle {
            global: 0x011f_15a4,
            message: 0x0103_c810,
        },
    ),
    // "color"
    (&[0x0103_c808], CombatOption::Colour),
    // "size"
    (&[0x0103_c7d0], CombatOption::Size),
    // "unreach", "unreachable"
    (
        &[0x0103_c798, 0x0103_c78c],
        CombatOption::Toggle {
            global: 0x011f_15d0,
            message: 0x0103_c758,
        },
    ),
    // "events"
    (
        &[0x0103_c750],
        CombatOption::Toggle {
            global: 0x011f_197c,
            message: 0x0103_c724,
        },
    ),
    // "plos"
    (
        &[0x0103_c71c],
        CombatOption::Toggle {
            global: 0x011f_1c4c,
            message: 0x0103_c6f0,
        },
    ),
    // "area"
    (
        &[0x0103_c6e8],
        CombatOption::Toggle {
            global: 0x011f_15ec,
            message: 0x0103_c6c8,
        },
    ),
];
const COMBAT_TEXT_COLOUR_GLOBAL: u32 = 0x011f_1c30;
const COMBAT_TEXT_SIZE_GLOBAL: u32 = 0x011f_1c70;
const COMBAT_TEXT_SIZE_MINIMUM: u32 = 0x0103_c7c8;
const COMBAT_TEXT_SIZE_STEP: u32 = 0x0101_ffa0;
const COORD_BLOCK_CONSTRUCT: u32 = 0x0044_9610;
const COORD_BLOCK_DESTRUCT: u32 = 0x0044_9680;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DECAL_DEBUG_FLAGS: u32 = 0x011c_57f4;
const DECAL_OWNER: u32 = 0x011d_ea0c;
const DECAL_WIREFRAME_BYTE: u32 = 0x011f_9442;
const DEFAULT_TEX_DUMP_PATH: u32 = 0x0103_b228;
const DIALOG_DATA_HANDLER: u32 = 0x011c_3f2c;
const DIALOG_TEXT_OFF: u32 = 0x0103_99b8;
const DIALOG_TEXT_ON: u32 = 0x0103_99bc;
const DOUBLE_RADIANS_PER_DEGREE: u32 = 0x0102_3128;
const EFFECT_MODEL_STRING_OFFSET: u32 = 0x18;
const EMPTY_STRING: u32 = 0x0101_1584;
const EQUIPPED_TEXT_GLOBAL: u32 = 0x011d_2a0c;
const EXTRA_TYPE_SECURITRON_FACE: u32 = 0x8f;

const FACE_FRAME_SIZE: u32 = 0x410;
const FACE_MOOD: u32 = 0x20c;
const FACE_PERSONALITY: u32 = 0x04;
const FACE_ZERO_WORD: u32 = 0x208;
const FIND_NODE_BY_NAME_SLOT: u32 = 0x9c;
const FLOAT_ARGUMENT: u32 = 0x0101_2054;
const FOLLOWER_LIMIT_SETTING: u32 = 0x011c_dad0;
const FORMAT_INTO_BUFFER: u32 = 0x0040_6d00;
const FORMAT_MODEL_DUMP: u32 = 0x0103_9690;
const FORMAT_RENDERED_TEXTURE: u32 = 0x0103_964c;
const FORMAT_SEX_CHANGED: u32 = 0x0103_b2b8;
const FORMAT_TEXTURE_LINE: u32 = 0x0103_952c;
const FORMAT_TEX_DUMP_EXTERIOR: u32 = 0x0103_b248;
const FORMAT_TEX_DUMP_INTERIOR: u32 = 0x0103_b258;
const FORMAT_TEX_DUMP_UNKNOWN: u32 = 0x0103_b238;
const FORM_NAME_SLOT: u32 = 0x130;
const FORM_SLOT_48: u32 = 0x48;
const FORM_STRING_OFFSET: u32 = 0x18;
const FORM_TYPE_0X16: u32 = 0x16;
const FORM_TYPE_CHECKED: u32 = 0x16;
const FORM_TYPE_NAMES: u32 = 0x0118_7004;
const FORM_TYPE_WITH_EQUIP_TEXT: u32 = 0x28;
const FORM_TYPE_WITH_HEALTH: u32 = 0x18;
const FOV_DEFAULT: u32 = 0x0102_f0f8;
const FOV_LIMIT: u32 = 0x0103_b1a4;
const GENERAL_RTTI_ACTOR: u32 = 0x0118_46d4;
const GENERAL_RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const GET_DEFAULT_OPEN_CONDITION: u32 = 0x005a_27e0;
const GET_INVENTORY_ITEM: u32 = 0x004d_0650;
const GET_KNOCKBACK_SPEED: u32 = 0x0064_6580;
const GET_NAME_GUARDED: u32 = 0x0047_4cb0;
const GET_SETTING_INTEGER: u32 = 0x0043_d4d0;
const GLOBAL_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const HIT_EFFECT_DESTRUCTOR_SLOT: u32 = 0;
const HIT_EFFECT_INITIALISE_SLOT: u32 = 0xc4;
const HUNDRED: u32 = 0x0101_7a40;
const IO_MANAGER: u32 = 0x0120_2d98;
const IS_ACTOR_SLOT: u32 = 0x100;
const IS_MOBILE_OBJECT_SLOT: u32 = 0xfc;
const ITEM_MESSAGE_FORMAT: u32 = 0x0103_bb6c;
const LIMB_RESTORE_AMOUNT: u32 = 0x0103_b2d0;
const LIST_FIRST_NODE: u32 = 0x0046_12e0;
const LIST_OWNER: u32 = 0x011c_3f2c;
const LOVE_TESTER_MENU_CREATE_OV2: u32 = 0x0079_15f0;
const MAGIC_MODEL_HIT_EFFECT_CONSTRUCT: u32 = 0x0081_c720;
const MAGIC_MODEL_HIT_EFFECT_SIZE: u32 = 0x3c;
const MAGIC_SHADER_HIT_EFFECT_CONSTRUCT: u32 = 0x0081_f580;
const MAGIC_SHADER_HIT_EFFECT_SIZE: u32 = 0x6c;
const MEGABYTE: u32 = 0x0101_ece0;
const MESSAGE_DURATION: u32 = 0x0101_62c0;
const MESSAGE_ICON: u32 = 0x0102_08e0;
const MOBILE_OBJECT_GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_OUTPUT_MODEL_MAP: u32 = 0x0044_3270;
const MODEL_PATH_SLOT: u32 = 0x14;
const MOVIE_MUTE_WORD: u32 = 6000;
const MOVIE_NAME_BUFFER_SIZE: u32 = 0x200;
const MOVIE_PLAYER: u32 = 0x0126_fac4;
const MSG_ADDED_PERK: u32 = 0x0103_c5a4;
const MSG_ADD_CARD_PARAMETER: u32 = 0x0103_ba88;
const MSG_ALL_COMBAT_DEBUGGING: u32 = 0x0103_cad4;
const MSG_BIPED_LIST_ENTRY: u32 = 0x0103_cbd4;
const MSG_BIPED_LIST_HEADER: u32 = 0x0103_cbe8;
const MSG_CARAVAN_PARAMETERS: u32 = 0x0103_ba2c;
const MSG_CELL_NODES: u32 = 0x0103_b128;
const MSG_COMBAT_TEXT_COLOUR: u32 = 0x0103_c7d8;
const MSG_COMBAT_TEXT_SIZE: u32 = 0x0103_c7a0;
const MSG_DEBUG_PAGE_NAME_REQUIRED: u32 = 0x0103_c5c8;
const MSG_DECAL_RENDERING_OFF: u32 = 0x0103_ce30;
const MSG_DECAL_RENDERING_ON: u32 = 0x0103_ce1c;
const MSG_DISABLE_IN_RESULTS_SCRIPT: u32 = 0x0103_af98;
const MSG_DISABLE_IN_SCRIPT: u32 = 0x0103_b040;
const MSG_ENABLE_IN_RESULTS_SCRIPT: u32 = 0x0103_ae48;
const MSG_ENABLE_IN_SCRIPT: u32 = 0x0103_aef0;
const MSG_EQUIP_ITEM_FAILED: u32 = 0x0103_bb2c;
const MSG_GET_DEFAULT_OPEN: u32 = 0x0103_b84c;
const MSG_GET_IS_FORM_TYPE: u32 = 0x0103_b0e4;
const MSG_HAS_ITEMS: u32 = 0x0103_cc6c;
const MSG_INVALID_NODE_INDEX: u32 = 0x0103_b10c;
const MSG_IS_PLAYER_IN_REGION: u32 = 0x0103_babc;
const MSG_IS_PLAYER_IN_REGION_PARAMETER: u32 = 0x0103_bad8;
const MSG_ITEM_PLAIN: u32 = 0x0103_cbfc;
const MSG_ITEM_WITH_EQUIP: u32 = 0x0103_cc30;
const MSG_ITEM_WITH_HEALTH: u32 = 0x0103_cc10;
const MSG_MODEL_MAP_BEGIN: u32 = 0x0103_b294;
const MSG_MODEL_MAP_END: u32 = 0x0103_b270;
const MSG_NAME_VALUE: u32 = 0x0103_c6a8;
const MSG_NOT_AN_ACTOR: u32 = 0x0103_cb68;
const MSG_NOT_CARAVAN_CARD: u32 = 0x0103_ba60;
const MSG_NOT_FOLLOW_OR_ESCORT: u32 = 0x0103_b70c;
const MSG_NOT_FOUND: u32 = 0x0103_c698;
const MSG_NOT_IN_COMBAT: u32 = 0x0103_5d3c;
const MSG_OBJECTIVE_MISSING: u32 = 0x0103_ceb4;
const MSG_ONE_MEMBER: u32 = 0x0103_cb40;
const MSG_PACKAGE_NOT_CURRENT: u32 = 0x0103_b6dc;
const MSG_PROCESSING_IS: u32 = 0x0103_9f58;
const MSG_PUSH_NON_ACTOR: u32 = 0x0103_cb80;
const MSG_QUEST_LINE: u32 = 0x0103_ac1c;
const MSG_QUEST_MISSING: u32 = 0x0103_ce84;
const MSG_SET_DEFAULT_OPEN: u32 = 0x0103_b864;
const MSG_SHADER_APPLIED_NAMED: u32 = 0x0103_bc8c;
const MSG_SHADER_APPLIED_REFERENCE: u32 = 0x0103_bc60;
const MSG_SHADER_FAILED_NAMED: u32 = 0x0103_bc34;
const MSG_SHADER_FAILED_REFERENCE: u32 = 0x0103_bc00;
const MSG_SHADER_REMOVED_NAMED: u32 = 0x0103_be00;
const MSG_SHADER_REMOVED_REFERENCE: u32 = 0x0103_bdd0;
const MSG_STRATEGY_CLEARED: u32 = 0x0103_cb28;
const MSG_STRATEGY_SET: u32 = 0x0103_cb0c;
const MSG_TEXTURE_PALETTE_BEGIN: u32 = 0x0103_b1fc;
const MSG_TEXTURE_PALETTE_END: u32 = 0x0103_b1a8;
const MSG_TOTAL_TEXTURES: u32 = 0x0103_b1d4;
const MSG_UNKNOWN_OPTION: u32 = 0x0103_c6b4;
const MSG_UNKNOWN_STRATEGY: u32 = 0x0103_caf4;
const MSG_VISUAL_APPLIED_NAMED: u32 = 0x0103_bd90;
const MSG_VISUAL_APPLIED_REFERENCE: u32 = 0x0103_bd64;
const MSG_VISUAL_FAILED_NAMED: u32 = 0x0103_bd38;
const MSG_VISUAL_FAILED_REFERENCE: u32 = 0x0103_bd04;
const N045_ANGLE_CONSTANT: u32 = 0x0103_d24c;
const N045_DATA_HANDLER: u32 = 0x011c_3f2c;
const N045_FORM_MODE_2: u32 = 0x011c_a280;
const N045_FORM_OTHER: u32 = 0x011c_a27c;
const N045_HEALTH_SCALE: u32 = 0x0101_7a40;
const N045_HEIGHT_DOWN: u32 = 0x0102_31d8;
const N045_HEIGHT_UP: u32 = 0x0102_f070;
const N045_INDEX_LIST_AT: u32 = 0x005e_05b0;
const N045_MATRIX_TIMES: u32 = 0x004b_4500;
const N045_PATHING_LOCATION: u32 = 0x006d_cd70;
const N045_PICK_DATA_CONSTRUCT: u32 = 0x004a_3c20;
const N045_PICK_RESULT_OBJECT: u32 = 0x005c_53f0;
const N045_PICK_SET_END: u32 = 0x004a_3eb0;
const N045_PICK_SET_START: u32 = 0x004a_3da0;
const N045_PLAYER: u32 = 0x011d_ea3c;
const N045_POINT_PLUS: u32 = 0x0043_9e90;
const N045_TES: u32 = 0x011d_ea10;
const NAME_SLOT: u32 = 0x130;
const NODE_ACTOR: u32 = 0x0103_b178;
const NODE_DYNAMIC: u32 = 0x0103_b160;
const NODE_LAND: u32 = 0x0103_b168;
const NODE_MARKER: u32 = 0x0103_b170;
const NODE_MULTI_BOUND: u32 = 0x0103_b154;
const NODE_STATIC: u32 = 0x0102_9520;
const NODE_WATER: u32 = 0x0103_31a8;
const NPC_INIT_DEFAULT_WORN: u32 = 0x0060_47c0;
const OBJECTIVE_BIT_0: u32 = 0x005a_5e70;
const OTHER_BASE_STRING_OFFSET: u32 = 0x30;
const PACKAGE_NAME_SLOT: u32 = 0x130;
const PARTICLE_EFFECT_FLAGS: u32 = 7;
const PARTICLE_EFFECT_SET_NAME: u32 = 0x0068_9920;
const PATH_ARMOR: u32 = 0x0103_9624;
const PATH_CHARACTERS: u32 = 0x0103_9608;
const PATH_CREATURES: u32 = 0x0103_9618;
const PATH_DECALS: u32 = 0x0103_95e0;
const PATH_EFFECTS: u32 = 0x0103_95a0;
const PATH_FONTS: u32 = 0x0103_95c0;
const PATH_GORE: u32 = 0x0103_9598;
const PATH_INTERFACE: u32 = 0x0103_95b4;
const PATH_LOD: u32 = 0x0103_957c;
const PATH_PIPBOY: u32 = 0x0103_95f8;
const PATH_PROJECTILES: u32 = 0x0103_95d0;
const PATH_SIZE: u32 = 0x104;
const PATH_SKY: u32 = 0x0103_9588;
const PATH_WATER: u32 = 0x0103_9570;
const PATH_WEAPONS: u32 = 0x0103_95ec;
const PICK_HEIGHT: u32 = 0x0102_40c0;
const PLACE_CONTAINER: u32 = 0x100;
const PLACE_FRAME_SIZE: u32 = 0x240;
const PLACE_MATRIX: u32 = 0x030;
const PLACE_OFFSET: u32 = 0x020;
const PLACE_PICK: u32 = 0x110;
const PLACE_PICK_FROM: u32 = 0x1e0;
const PLACE_PICK_HIT: u32 = 0x200;
const PLACE_PICK_MASK: u32 = 0x1d0;
const PLACE_PICK_NORMAL: u32 = 0x210;
const PLACE_PICK_NORMAL_SCALED: u32 = 0x220;
const PLACE_PICK_RESULT: u32 = 0x230;
const PLACE_PICK_TO: u32 = 0x1f0;
const PLACE_POSITION: u32 = 0x010;
const PLACE_RING: u32 = 0x060;
const PLACE_RING_DIRECTION: u32 = 0x0e0;
const PLACE_RING_SCALED: u32 = 0x0d0;
const PLACE_RING_SUM: u32 = 0x0f0;
const PLACE_ROTATION: u32 = 0x000;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_ATTRIBUTE_OBJECT: u32 = 0xa4;
const PLAYER_HAS_TEAMMATE: u32 = 0x0096_2720;
const PLAYER_SET_ACTOR_BASE_VALUE: u32 = 0x0093_a7c0;
const PLAYER_TEAMMATE_COUNT: u32 = 0x0096_2620;
const POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
const POINT3_SCALED: u32 = 0x0045_bb20;
const PROCESS_GET_LIST_SLOT: u32 = 0x148;
const PROCESS_GET_TARGET_SLOT: u32 = 0x128;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_REFRESH_SLOT: u32 = 0x580;
const PROCESS_SET_STAGE_SLOT: u32 = 0x284;
const PROCESS_SLOT_27C: u32 = 0x27c;
const PROCESS_SLOT_338: u32 = 0x338;
const PROCESS_SLOT_418: u32 = 0x418;
const PROCESS_SLOT_4C8: u32 = 0x4c8;
const PROCESS_SLOT_4D0: u32 = 0x4d0;
const PROCESS_SLOT_4D4: u32 = 0x4d4;
const PROCESS_SLOT_614: u32 = 0x614;
const PROCESS_SLOT_71C: u32 = 0x71c;
const PROPERTY_TYPE_ASKED: u32 = 3;

const QUEST_LOG_STUB: u32 = 0x005b_5e40;
const QUEST_NAME_SLOT: u32 = 0x138;
const QUEST_NI_POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const QUEST_NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;

const QUEST_PLAYER: u32 = 0x011d_ea3c;
const QUEST_PROCESS_LISTS: u32 = 0x011e_0e80;
const QUEST_RTTI_ACTOR: u32 = 0x0118_46d4;
const QUEST_RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const QUEST_RTTI_TES_NPC: u32 = 0x0118_3a1c;
const QUEST_RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;

const REFERENCE_GET_3D_SLOT: u32 = 0x1d0;
const REFERENCE_GET_EXTRA_DATA: u32 = 0x0052_7080;
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
const REFERENCE_GET_POSITION_SLOT: u32 = 0x1f4;
const REFERENCE_SET_ACTION_BITS: u32 = 0x0057_2d50;
const REFERENCE_SET_ANGLE_X: u32 = 0x0057_5770;
const REFERENCE_SET_ANGLE_Y: u32 = 0x0057_57a0;
const REFERENCE_SET_ANGLE_Z: u32 = 0x0057_57d0;
const REFERENCE_SLOT_1D0: u32 = 0x1d0;
const REFERENCE_TEST_ACTION_BITS: u32 = 0x0057_2d30;
const REFRESH_PATH_NODES: u32 = 0x004e_6370;
const REFR_GET_VECTOR_SLOT: u32 = 0x1f4;
const REFR_IS_ACTOR_SLOT: u32 = 0x100;
const REMOVE_CHANGE_SLOT: u32 = 0x4c;
const RING_ANGLE_STEP: u32 = 0x0103_b100;
const RING_RADIUS: u32 = 0x0101_6410;
const RTTI_ACTOR: u32 = 0x0118_46d4;
const RTTI_BGS_TALKING_ACTIVATOR: u32 = 0x0118_9e04;
const RTTI_FLEE_PACKAGE: u32 = 0x0118_c6f4;
const RTTI_NI_SHADE_PROPERTY: u32 = 0x011f_5ae0;
const RTTI_TES_ACTOR_BASE: u32 = 0x0118_46e8;
const RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const RTTI_TES_CARAVAN_CARD: u32 = 0x0118_c5c4;
const RTTI_TES_CREATURE: u32 = 0x0118_3a00;
const RTTI_TES_NPC: u32 = 0x0118_3a1c;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const RTTI_TES_PACKAGE: u32 = 0x0118_46a0;
const RTTI_TEXTURE_SET_PROPERTY: u32 = 0x011f_a05c;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const SAVE_LOAD_GET_CHANGE: u32 = 0x0084_a6d0;
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
const SCOPE_GUARD_CONTEXT: u32 = 0x32;
const SCRIPT_FUNCTIONS_FILE: u32 = 0x0103_bcb8;
const SCRIPT_FUNCTIONS_LINE: u32 = 0x409c;
const SET_OPEN_STATE: u32 = 0x0047_aec0;
const SEX_NAMES: u32 = 0x0119_9e8c;
const SHADE_PROPERTY_SET_TEXTURE_SLOT: u32 = 0xf0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SPECIAL_IDLE_HIT_EFFECT_NAME: u32 = 0x0103_bdb8;
const STRING_COMPARE_NO_CASE: u32 = 0x0040_4dc0;
const SWAP_FORMATTED_PATH: u32 = 0x41c;
const SWAP_FRAME_SIZE: u32 = 0x630;
const SWAP_HANDLE: u32 = 0x414;
const SWAP_LANGUAGE_PATH: u32 = 0x520;
const SWAP_NODE_NAME: u32 = 0x004;
const SWAP_NODE_STRING: u32 = 0x404;
const SWAP_TEXTURE: u32 = 0x418;
const SWAP_TEXTURE_NAME: u32 = 0x204;
const SWAP_TEXTURE_STRING: u32 = 0x40c;
const TABLE_AT_1203258: u32 = 0x0120_3258;
const TES: u32 = 0x011d_ea10;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURE_CLASS: u32 = 0x011f_444c;
const TEXTURE_PATH_FORMAT: u32 = 0x0103_bb0c;
const TEXTURE_SLOTS: u32 = 0x800;
const TEXT_CANNOT_EQUIP: u32 = 0x0103_cc5c;
const TEXT_CULLED: u32 = 0x0103_b140;
const TEXT_DARK: u32 = 0x0103_c800;
const TEXT_DISPLAYED: u32 = 0x0103_b148;
const TEXT_H: u32 = 0x0103_9560;
const TEXT_L: u32 = 0x0103_9564;
const TEXT_LIGHT: u32 = 0x0101_1f58;
const TEXT_MS: u32 = 0x0103_b108;
const TEXT_OFF: u32 = 0x0103_99b8;
const TEXT_ON: u32 = 0x0103_99bc;
const TEXT_RENDERED_TEXTURE_NONE: u32 = 0x0103_9634;
const TEXT_TEX_DUMP: u32 = 0x0103_b268;
const TEXT_UNNAMED_SOURCE_TEXTURE: u32 = 0x0103_9664;
const TEXT_WORN: u32 = 0x0103_cc54;
const TOO_MANY_FOLLOWERS_MESSAGE: u32 = 0x011d_3d54;
const UNEQUIPPED_TEXT_GLOBAL: u32 = 0x011d_424c;
const UTILITY_PROCESS_LISTS: u32 = 0x011e_0e80;
const UTILITY_RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const UTILITY_RTTI_TES_NPC: u32 = 0x0118_3a1c;
const UTILITY_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const WATER_FOV_X: u32 = 0x0120_315c;
const WATER_FOV_Y: u32 = 0x0120_3168;
const WORLD_ACTOR_SLOT_434: u32 = 0x434;
const WORLD_EMPTY_STRING: u32 = 0x0101_1584;
const WORLD_GET_REFERENCE_NAME: u32 = 0x0055_d520;
const WORLD_ITEM_CHANGE_GET_ITEM_HEALTH: u32 = 0x004b_cdb0;
const WORLD_PLAYER: u32 = 0x011d_ea3c;
const WORLD_TLS_ECHO: u32 = 0x268;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn actor_of(e: &mut Engine, object: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(RTTI_TES_OBJECT_REFR),
            crate::word_as(RTTI_ACTOR),
            0u32
        )
    )
}

fn append_to_entry(e: &mut Engine, entry: u32, list: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), list);
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        crate::forms::unplaced_a_005::prepend(e, head, cell);
    });
}

fn cast_to_npc(e: &mut Engine, utility_object: Ptr) -> Ptr {
    let bound = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, utility_object)
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(bound),
            0u32,
            crate::word_as(UTILITY_RTTI_TES_BOUND_OBJECT),
            crate::word_as(UTILITY_RTTI_TES_NPC),
            0u32
        )
    ))
    .ptr()
}

fn clear_pick_locals(e: &mut Engine, args: ScriptArgs, ebp: u32) {
    e.mem.set_f64(args.result.addr(), 0.0);
    e.mem.set_u32(ebp - 8, 0);
    e.mem.set_u32(ebp - 0xc, 1);
    e.mem.set_u32(ebp - 0x10, x87_store32(0.0));
    e.mem.set_u32(ebp - 0x14, x87_store32(0.0));
}

fn echo_reference_name(e: &mut Engine, reference: u32, named: u32, unnamed: u32) {
    if !echo_enabled(e) {
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
    ) != 0
    {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
        );
        console_print(e, &args![named, name]);
    } else {
        console_print(e, &args![unnamed]);
    }
}

fn echo_result(e: &mut Engine, format: u32, result: Ptr) {
    if echo_enabled(e) {
        let value = e.mem.f64(result.addr());
        console_print(e, &args![format, value]);
    }
}

fn form_name(e: &mut Engine, form: u32) -> u32 {
    if e.call(GET_NAME_GUARDED, &args![form]).u32() != 0 {
        e.vcall(form, NAME_SLOT, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2720,
            crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
        )
        .addr()
    }
}

fn global_flag(e: &mut Engine, global: u32) -> bool {
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(global))
    );
    e.mem.u8(address) != 0
}

fn global_flag_text(e: &mut Engine, global: u32) -> u32 {
    if global_flag(e, global) {
        TEXT_ON
    } else {
        TEXT_OFF
    }
}

fn jip_earns_achievement(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x005d_3b69, &[]).is_some()
}

fn log_enable_state_parent(e: &mut Engine, a: ScriptArgs, in_script: u32, in_results: u32) {
    let named_script = !a.script_obj.is_null()
        && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj)) != 0;
    let this_name = if e.call(GET_NAME_GUARDED, &args![a.this_obj]).u32() != 0 {
        e.vcall(a.this_obj.addr(), 0x130, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(a.this_obj))
        )
    };
    let script_name = e.vcall(a.script_obj.addr(), 0x130, &args![]).u32();
    let script_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
    let this_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj));
    let message = if named_script { in_script } else { in_results };
    e.call(
        QUEST_LOG_STUB,
        &args![message, this_id, this_name, script_id, script_name],
    );
}

fn menu_target_of(e: &mut Engine, reference: u32) -> u32 {
    let mut mobile = 0;
    let mut target = 0;
    if e.vcall(reference, IS_MOBILE_OBJECT_SLOT, &args![]).bool() {
        mobile = reference;
    } else {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let activator = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                0u32,
                crate::word_as(RTTI_TES_BOUND_OBJECT),
                crate::word_as(RTTI_BGS_TALKING_ACTIVATOR),
                0u32
            )
        );
        target = if activator != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(activator))
            )
        } else {
            0
        };
    }
    if mobile != 0 {
        if e.vcall(mobile, IS_ACTOR_SLOT, &args![]).bool() {
            target = mobile;
        } else if crate::forms::unplaced_a_005::read_byte_81(e, mobile) != 0 {
            let member = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_3fa0,
                crate::forms::run_005e::explosion_id(e, crate::word_as(mobile))
            );
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, member));
            target = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(base))
            );
        }
    }
    target
}

fn new_can_not_wear_list(e: &mut Engine, worn_flag: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    let list = if block != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0041_0360,
            crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
        )
    } else {
        0
    };
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_ab70, crate::extra_data::setters::set_can_not_wear(e, crate::word_as(list), crate::word_as(worn_flag)); words list, worn_flag);
    list
}

fn open_chargen_with_two_modes(e: &mut Engine, a: ScriptArgs, flag: u32) -> bool {
    let Some([first, _second, third]) = parse_params(e, a, [0, 0, 0]) else {
        return false;
    };
    if (first as i32) > 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_62a0, crate::interface::interface_cpp_p2::fn_007062a0(e, 0u32, crate::word_as(first), crate::word_as(flag), 1u8); words 0u32, first, flag, 1u32);
    } else if (third as i32) > 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_62a0, crate::interface::interface_cpp_p2::fn_007062a0(e, 1u32, crate::word_as(third), crate::word_as(flag), 1u8); words 1u32, third, flag, 1u32);
    }
    true
}

fn package_is_current(e: &mut Engine, actor: u32, package: u32) -> bool {
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_1510,
        crate::ai::actor_core_packages::package_set_as_current(e, crate::word_as(actor))
    ) == package
    {
        return true;
    }
    let extra_data = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_cb10,
        crate::extra_data::packages::package(e, crate::word_as(extra_data))
    ) == package
    {
        return true;
    }
    let actor_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
    );
    let package_name = e.vcall(package, PACKAGE_NAME_SLOT, &args![]).u32();
    e.call(
        QUEST_LOG_STUB,
        &args![MSG_PACKAGE_NOT_CURRENT, package_name, actor_name],
    );
    false
}

fn pick_from_player(e: &mut Engine, ebp: u32) -> u32 {
    let at = |offset: u32| ebp - offset;
    let angle = x87_quiet_bits(e.mem.u32(at(0x14)));
    let constant = x87_quiet_bits(e.global::<u32>(N045_ANGLE_CONSTANT));
    let turned = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(angle), crate::word_as(constant)); registers angle, constant).f64();
    e.mem.set_u32(at(0x14), x87_store32(turned));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(at(0xd0)))
    );
    let angle = x87_quiet_bits(e.mem.u32(at(0x14)));
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, at(0xdc), 0u32, angle, 0u32)
    );
    let general_player = e.global::<u32>(N045_PLAYER);
    let position = e.vcall(general_player, 0x1f4, &[]).u32();
    crate::dispatch::copy_words(e, position, at(0xe8), 3);
    let singleton = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let data = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(singleton))
    );
    e.mem.set_u32(at(0xec), data);
    let matrix = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(data))
    );
    for i in 0..9 {
        let word = e.mem.u32(matrix + 4 * i);
        e.mem.set_u32(at(0x110) + 4 * i, word);
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x134)));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x140)));
    for row in 0..3u32 {
        let arg0 = at(0x110);
        let arg1 = at(0x13c);
        let arg2 = at(0x138);
        let arg3 = at(0x140);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_f560, crate::scripts::command_queries::read_element_vector(e, crate::word_as(arg0), crate::word_as(row), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers arg0, row, arg1, arg2, arg3);
        let arg0 = at(0x134);
        let arg1 = at(0x140);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_f510, crate::scripts::command_queries::write_element_vector(e, crate::word_as(arg0), crate::word_as(row), crate::word_as(arg1)); registers arg0, row, arg1);
    }
    let general_player = e.global::<u32>(N045_PLAYER);
    let point = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_f5b0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_de0(
            e,
            crate::word_as(general_player)
        )
    )
    .addr();
    crate::dispatch::copy_words(e, point, at(0xe8), 3);
    let product = e
        .call(N045_MATRIX_TIMES, &args![at(0x134), at(0x158), at(0xdc)])
        .u32();
    let sum = e
        .call(N045_POINT_PLUS, &args![product, at(0x14c), at(0xe8)])
        .u32();
    crate::dispatch::copy_words(e, sum, at(0xdc), 3);
    let general_player = e.global::<u32>(N045_PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1ed0,
        crate::ai::movement::controller_word(
            e,
            crate::word_as(general_player),
            crate::word_as(at(0x15c))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, crate::word_as(at(0x160)), 0u32)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_39f0,
        crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(at(0x160)), 6u32)
    );
    let general_player = e.global::<u32>(N045_PLAYER);
    let source = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1ed0,
        crate::ai::movement::controller_word(
            e,
            crate::word_as(general_player),
            crate::word_as(at(0x164))
        )
    );
    let flags = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a20,
        crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_ce80,
        crate::scripts::conditions::fn_0059ce80(
            e,
            crate::word_as(at(0x160)),
            crate::word_as(flags)
        )
    );
    let flags = e.mem.u32(at(0x160));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(e, Ptr::new(at(0xd0)), flags)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(
            e,
            crate::word_as(at(0xd0)),
            crate::word_as(at(0xe8))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3eb0,
        crate::cell_refs::decal_picks::fn_004a3eb0(
            e,
            crate::word_as(at(0xd0)),
            crate::word_as(at(0xdc))
        )
    );
    let tes = e.global::<u32>(N045_TES);
    let picked = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8420,
        crate::cell_refs::tes_p2::tes_pick(e, crate::word_as(tes), crate::word_as(at(0xd0)))
    );
    e.mem.set_u32(at(0x168), picked);
    picked
}

fn process_clear_state(e: &mut Engine, actor: u32) {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, PROCESS_SLOT_614, &args![0x800u32]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, PROCESS_SLOT_71C, &args![0u32]);
}

fn reference_name(e: &mut Engine, world_object: u32) -> u32 {
    if e.call(GET_NAME_GUARDED, &args![world_object]).u32() != 0 {
        e.vcall(world_object, NAME_SLOT, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(world_object))
        )
    }
}

pub(crate) fn set_reference_angle(e: &mut Engine, reference: Ptr, axis: u8, angle: f32) {
    let setter = match axis {
        b'X' => REFERENCE_SET_ANGLE_X,
        b'Y' => REFERENCE_SET_ANGLE_Y,
        b'Z' => REFERENCE_SET_ANGLE_Z,
        _ => return,
    };
    e.call(setter, &args![reference, angle]);
}

fn shade_property_of(e: &mut Engine, root: u32) -> u32 {
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(root),
            crate::word_as(PROPERTY_TYPE_ASKED)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(RTTI_NI_SHADE_PROPERTY),
            crate::word_as(property)
        )
    )
}

fn show_biped_model_list(e: &mut Engine, form: u32) {
    let biped_list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5020,
        crate::forms::bgsbipedmodellist::bgs_biped_model_list_get_form_as_biped_model_list(
            e,
            crate::word_as(form)
        )
    )
    .addr();
    if biped_list == 0 {
        return;
    }
    let owner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, biped_list));
    if owner == 0 {
        return;
    }
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(owner))
    );
    let name = form_name(e, owner);
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
    console_print(e, &args![MSG_BIPED_LIST_HEADER, name, id]);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let member = e.mem.u32(slot);
        let name = form_name(e, member);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, member));
        console_print(e, &args![MSG_BIPED_LIST_ENTRY, name, id]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

fn show_item_message(e: &mut Engine, item: u32, text_global: u32) {
    e.with_stack(8, |e, text| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let suffix = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(text_global))
        );
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2720,
            crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
        )
        .addr();
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, ITEM_MESSAGE_FORMAT, name, suffix]); words text, ITEM_MESSAGE_FORMAT, name, suffix);
        let shown = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        let duration: f32 = e.global(MESSAGE_DURATION);
        e.call(
            SHOW_MESSAGE,
            &args![shown, 0u32, MESSAGE_ICON, 0u32, duration, 0u32],
        );
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_0030,
            crate::ai::operations::player_character_update_player_3d(e, crate::word_as(player))
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        e.vcall(process, PROCESS_REFRESH_SLOT, &args![1u32, 0u32, 0u32]);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_4af0,
            crate::interface::interface_cpp::fn_00704af0(e)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

fn swap_texture_body(e: &mut Engine, a: ScriptArgs, frame: u32) -> bool {
    let node_string = frame + SWAP_NODE_STRING;
    let texture_string = frame + SWAP_TEXTURE_STRING;
    e.mem.set_u32(frame, 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(node_string))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(texture_string))
    );
    let succeeded = swap_texture_with_strings(e, a, frame);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(texture_string))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(node_string))
    );
    succeeded
}

fn swap_texture_with_strings(e: &mut Engine, a: ScriptArgs, frame: u32) -> bool {
    let node_string = frame + SWAP_NODE_STRING;
    let texture_string = frame + SWAP_TEXTURE_STRING;
    let node_name = frame + SWAP_NODE_NAME;
    let texture_name = frame + SWAP_TEXTURE_NAME;
    if !parse(e, a, &[frame, node_name, texture_name]) {
        return false;
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(node_string),
            crate::word_as(node_name)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(texture_string),
            crate::word_as(texture_name)
        )
    );
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(node_string))
    ) == 0
        || engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(texture_string))
        ) == 0
    {
        return false;
    }
    let reference = e.mem.u32(frame);
    if reference == 0 {
        return true;
    }
    let root = e.vcall(reference, REFERENCE_GET_3D_SLOT, &args![]).u32();
    if root == 0 {
        return true;
    }
    let handle = frame + SWAP_HANDLE;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(handle),
            crate::word_as(node_name)
        )
    );
    let node = e.vcall(root, FIND_NODE_BY_NAME_SLOT, &args![handle]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(handle))
    );
    if node == 0 {
        return true;
    }
    let texture = frame + SWAP_TEXTURE;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(texture),
            engine_core::Ptr::new(0)
        )
    );
    let name = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, texture_string)
    );
    let formatted = frame + SWAP_FORMATTED_PATH;
    e.call(
        FORMAT_INTO_BUFFER,
        &args![formatted, PATH_SIZE, TEXTURE_PATH_FORMAT, name],
    );
    let language_path = frame + SWAP_LANGUAGE_PATH;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(formatted), crate::word_as(language_path), crate::word_as(PATH_SIZE)); registers formatted, language_path, PATH_SIZE);
    let tes = e.global::<u32>(TES_SINGLETON);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(language_path), crate::word_as(texture), 0u8, 0u8); words tes, language_path, texture, 0u32, 0u32);

    let mut in_range = false;
    let shade = shade_property_of(e, node);
    if shade != 0 {
        let shade = shade_property_of(e, node);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(shade))
        ))
        .i32()
            >= 8
        {
            let shade = shade_property_of(e, node);
            in_range = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(shade))
            ))
            .i32()
                <= 12;
        }
    }
    let shader = if in_range {
        shade_property_of(e, node)
    } else {
        0
    };
    if shader != 0 {
        let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
        e.vcall(
            shader,
            SHADE_PROPERTY_SET_TEXTURE_SLOT,
            &args![0u32, 0u32, image],
        );
    }
    let property_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8220,
        crate::cell_refs::fields::extradataobjects_return_constant(e)
    );
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(node),
            crate::word_as(property_type)
        )
    );
    let textured = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(RTTI_TEXTURE_SET_PROPERTY),
            crate::word_as(property)
        )
    );
    if textured != 0 {
        let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8230,
            crate::cell_refs::lifecycle::extradataobjects_update_ni_pointer_assign(
                e,
                crate::word_as(textured),
                crate::word_as(image)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(texture))
    );
    true
}

fn toggle_combat_flag(e: &mut Engine, global: u32, message: u32) {
    let flag = global_flag(e, global);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(global), crate::word_as(!flag as u32)); words global, !flag as u32);
    if echo_enabled(e) {
        let state = global_flag_text(e, global);
        console_print(e, &args![message, state]);
    }
}

fn toggle_decal_debug_bit(e: &mut Engine, bit: u32, enabled: u32, disabled: u32) {
    let flags = e.global::<u32>(DECAL_DEBUG_FLAGS);
    if flags & bit != 0 {
        e.set_global(DECAL_DEBUG_FLAGS, flags & !bit);
        console_print(e, &args![disabled]);
    } else {
        e.set_global(DECAL_DEBUG_FLAGS, flags | bit);
        console_print(e, &args![enabled]);
    }
}

fn update_node(e: &mut Engine, node: u32) {
    let data = e.mem.alloc(12);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), 0.0f32, 0u8, 0u8); words data, 0.0f32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data))
    );
    e.mem.free(data);
}

fn walk_hit_layers(e: &mut Engine, ebp: u32) {
    let at = |offset: u32| ebp - offset;
    let index_at = |i: u32| at(0xa0).wrapping_add(i.wrapping_mul(4));
    let node = e.mem.u32(at(0x114));
    e.mem.set_u32(at(0x11c), node);
    e.mem.set_u32(at(0x120), 0);
    e.mem.set_u32(at(0x124), 0xffff_ffff);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_05d0,
        crate::scripts::operations::tesscriptfunctions_construct_9(
            e,
            crate::word_as(at(0x12c)),
            8u32,
            0u32
        )
    );
    let mut i = 0i32;
    while i < 8 && e.mem.u32(index_at(i as u32)) != 0xffff_ffff {
        let node = e.mem.u32(at(0x11c));
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr()
            == 0xa
        {
            i += 1;
            if i >= 8 || e.mem.u32(index_at(i as u32)) == 0xffff_ffff {
                break;
            }
        }
        let index = e.mem.u32(index_at(i as u32));
        e.mem.set_u32(at(0x124), index);
        let node = e.mem.u32(at(0x11c));
        e.mem.set_u32(at(0x120), node);
        let holder = e.vcall(node, 0x10, &[]).u32();
        e.mem.set_u32(at(0x134), holder);
        let entry = e
            .call(N045_INDEX_LIST_AT, &args![at(0x12c), i as u32])
            .u32();
        let index = e.mem.u32(index_at(i as u32));
        let child = e.vcall(holder, 0x14, &args![index, entry]).u32();
        e.mem.set_u32(at(0x11c), child);
        i += 1;
    }
    let kept = e.mem.u32(at(0x120));
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a40,
        crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(kept))
    );
    e.mem.set_u32(at(0x138), object);
    if object != 0 {
        let index = e.mem.u32(at(0x124));
        let hit = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_4f50,
            crate::havok::inertia_vectors::bhkshape_get_slot(
                e,
                crate::word_as(object),
                crate::word_as(index),
                crate::word_as(0x40u32)
            )
        ))
        .u8();
        e.mem.set_u8(at(0x10e), hit);
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0600,
        crate::scripts::methods::tesscriptfunctions_invoke_release_block(
            e,
            crate::word_as(at(0x12c))
        )
    );
}

fn worn_text(e: &mut Engine, item: u32) -> u32 {
    if typed_call!(
        crate::forms::FAMILY,
        0x004b_ddd0,
        crate::forms::record_streams::item_change_get_worn(e, Ptr::new(item), 0)
    ) {
        TEXT_WORN
    } else {
        WORLD_EMPTY_STRING
    }
}

// Typed from 005b9260
pub fn script_toggle_char_controller_shape_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(a.this_obj),
            0u32,
            crate::word_as(GENERAL_RTTI_TES_OBJECT_REFR),
            crate::word_as(GENERAL_RTTI_ACTOR),
            0u32
        )
    );
    if actor == 0 {
        return true;
    }
    let controller = e
        .call(MOBILE_OBJECT_GET_CHAR_CONTROLLER, &args![actor])
        .u32();
    if controller == 0 {
        return true;
    }
    let mut shape = e
        .call(0x005b_92e0, &engine_core::args![Ptr::<()>::new(controller)])
        .u32();
    if shape == 0 {
        shape = 1;
    } else if shape == 1 {
        shape = 0;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_0830,
        crate::havok::character_controller::bhk_character_controller_set_shape_type(
            e,
            crate::word_as(controller),
            crate::word_as(shape)
        )
    );
    true
}

// Typed from 005c0b10
#[allow(clippy::cast_possible_truncation)] // The executable stores the product as f32.
pub fn script_set_angle_base(e: &mut Engine, reference: Ptr, axis: u8, degrees: f32) {
    if reference.is_null() {
        return;
    }
    let radians = (degrees as f64 * e.global::<f64>(DOUBLE_RADIANS_PER_DEGREE)) as f32;
    set_reference_angle(e, reference, axis, radians);
    let object = reference.addr();
    let node = e.vcall(object, 0x1d0, &args![]).u32();
    if node == 0 {
        return;
    }
    let orientation = e.mem.alloc(0x24);
    let result = e
        .call(REFERENCE_GET_ORIENTATION, &args![reference, orientation])
        .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            Ptr::new(node),
            Ptr::new(result)
        )
    );
    e.mem.free(orientation);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_bd00, crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, crate::word_as(node), crate::word_as(1u32)); registers node, 1u32);
    if e.vcall(object, 0x1e4, &args![]).u32() == 0 {
        update_node(e, node);
    }
}

// Typed from 005c3420
pub fn copy_position_words(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    for i in 0..3u32 {
        let word = e.mem.u32(this.addr() + 4 + 4 * i);
        e.mem.set_u32(out.addr() + 4 * i, word);
    }
    out
}

// Typed from 005c3bf0
pub fn script_show_quests_function(e: &mut Engine) -> bool {
    let handler = e.global::<u32>(DIALOG_DATA_HANDLER);
    let mut node = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_5600,
        crate::game_update::scripts::quest_list(e, crate::word_as(handler))
    );
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let quest = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if quest != 0 {
            let running = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_5620,
                crate::game_update::scripts::quest_running(e, crate::word_as(quest))
            );
            let text = if running {
                DIALOG_TEXT_ON
            } else {
                DIALOG_TEXT_OFF
            };
            let stage = engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_d700, crate::scripts::quest_state::tes_quest_current_stage(e, crate::word_as(quest)); registers quest).u32();
            let name = e.vcall(quest, 0x138, &args![]).u32();
            console_print(e, &args![MSG_QUEST_LINE, name, text, stage]);
        }
    }
    true
}

// Typed from 005c43a0
pub fn get_event_float(e: &mut Engine, a: ScriptArgs) -> bool {
    set_result(e, a.result, 0.0);
    if a.event_list != 0 {
        let block = e.mem.u32(a.event_list + 0x10);
        if block != 0 {
            let value = e.mem.f32(block + 4);
            set_result(e, a.result, value as f64);
        }
    }
    true
}

// Typed from 005c43d0
pub fn script_enable_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = parse_into(e, a, [1]) else {
        return false;
    };
    if flag == 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_c780, crate::cell_refs::refr_members::set_form_flag_8000000(e, crate::word_as(a.this_obj), 1u8); words a.this_obj, 1u32);
    }
    if !a.this_obj.is_null() {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(a.this_obj))
        ) != 0
        {
            log_enable_state_parent(e, a, MSG_ENABLE_IN_SCRIPT, MSG_ENABLE_IN_RESULTS_SCRIPT);
            return true;
        }
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_a5d0,
            crate::scripts::tesscript::script_remove_delayed_script_action_reference(
                e,
                crate::word_as(a.this_obj)
            )
        );
        if typed_call!(
            leaf::FAMILY,
            0x0044_0da0,
            leaf::form_flag_800(e, a.this_obj)
        ) {
            e.site(0x005c_453c, &[a.this_obj.addr()]);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_a580,
                crate::scripts::tesscript::script_add_pending_enabled_reference(
                    e,
                    crate::word_as(a.this_obj)
                )
            );
        }
        let process = e.vcall(a.this_obj.addr(), 0x1d0, &args![]).u32();
        let process_object = if process != 0 {
            e.vcall(process, 0x10, &args![]).u32()
        } else {
            0
        };
        if process_object != 0
            && engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_58c0,
                crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(process_object))
            ) == 9
        {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
            let mode = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_c6b0,
                crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(base))
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5b10,
                crate::interface::interface_cpp_p2::fn_00705b10(
                    e,
                    crate::word_as(process_object),
                    crate::word_as(mode)
                )
            );
        }
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0056_5090, crate::forms::fallout_shared::extra_flag_8(e, crate::word_as(a.this_obj)); registers a.this_obj).u8() == 1 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0056_50d0, crate::forms::fallout_shared::set_extra_flag_8(e, crate::word_as(a.this_obj), 0u8); words a.this_obj, 0u32);
        }
    }
    let flags = e.mem.u8(a.event_list + 4);
    e.mem.set_u8(a.event_list + 4, flags & 0xfe);
    true
}

// Typed from 005c45e0
pub fn script_disable_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([fade]) = parse_into(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null()
        && !typed_call!(
            leaf::FAMILY,
            0x0044_0da0,
            leaf::form_flag_800(e, a.this_obj)
        )
        && !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(a.this_obj))
        )
    {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(a.this_obj))
        ) != 0
        {
            log_enable_state_parent(e, a, MSG_DISABLE_IN_SCRIPT, MSG_DISABLE_IN_RESULTS_SCRIPT);
            return true;
        }
        if fade as i32 > 0 {
            let process = e.vcall(a.this_obj.addr(), 0x1d0, &args![]).u32();
            let process_object = if process != 0 {
                e.vcall(process, 0x10, &args![]).u32()
            } else {
                0
            };
            if process_object != 0 {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_5b10,
                    crate::interface::interface_cpp_p2::fn_00705b10(
                        e,
                        crate::word_as(process_object),
                        9u32
                    )
                );
            }
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_5090,
                crate::forms::fallout_shared::extra_flag_8(e, crate::word_as(a.this_obj))
            ) {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0056_50d0, crate::forms::fallout_shared::set_extra_flag_8(e, crate::word_as(a.this_obj), 1u8); words a.this_obj, 1u32);
            }
        }

        e.site(0x005c_47b6, &[a.this_obj.addr()]);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_a500, crate::scripts::tesscript::script_add_pending_disabled_reference(e, crate::word_as(a.this_obj), crate::word_as(fade != 0)); words a.this_obj, fade != 0);
    }
    let flags = e.mem.u8(a.event_list + 4);
    e.mem.set_u8(a.event_list + 4, flags | 1);
    true
}

// Typed from 005c47e0
pub fn disable_all_actors(e: &mut Engine, a: ScriptArgs) -> bool {
    let this_actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(a.this_obj),
            0u32,
            crate::word_as(QUEST_RTTI_TES_OBJECT_REFR),
            crate::word_as(QUEST_RTTI_ACTOR),
            0u32
        )
    );
    let mut index = 0u32;
    loop {
        let lists = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(QUEST_PROCESS_LISTS))
        );
        let count = engine_core::typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(lists), 3u32)
        );
        if index >= count {
            break;
        }
        let lists = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(QUEST_PROCESS_LISTS))
        );
        let actor = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(lists), crate::word_as(index))
        );
        if actor != 0
            && e.vcall(actor, 0x100, &args![]).bool()
            && actor != this_actor
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
        {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_a500, crate::scripts::tesscript::script_add_pending_disabled_reference(e, crate::word_as(actor), 1u8); words actor, 1u32);
            let flags = e.mem.u8(a.event_list + 4);
            e.mem.set_u8(a.event_list + 4, flags | 1);
        }
        index += 1;
    }
    true
}

// Typed from 005c4940
pub fn script_get_is_form_type_function(e: &mut Engine, a: ScriptArgs) -> bool {
    set_result(e, a.result, 0.0);
    let buffer = e.mem.alloc(0x204);
    if !parse(e, a, &[buffer]) {
        e.mem.free(buffer);
        return false;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32();
    let name = e.mem.u32(FORM_TYPE_NAMES + form_type * 12);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6da0,
        crate::crt::string::strcmp(e, crate::word_as(name), crate::word_as(buffer))
    ))
    .u32()
        == 0
    {
        set_result(e, a.result, 1.0);
    }
    if echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        console_print(e, &args![MSG_GET_IS_FORM_TYPE, value]);
    }
    e.mem.free(buffer);
    true
}

// Typed from 005c4a70
pub fn place_at_player(e: &mut Engine, a: ScriptArgs) -> bool {
    set_result(e, a.result, 0.0);
    let Some([form, count, distance, direction]) = parse_into(e, a, [0, 1, 0, 0]) else {
        return false;
    };
    let reference = typed_call!(crate::scripts::FAMILY, 0x005c_4b30, crate::scripts::quest_commands::place_at_reference(e,
        a.this_obj,
        Ptr::new(form),
        count as i32,
        distance as i32,
        direction as i32,
        1.0); inline);
    if !reference.is_null() {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), id);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_cc70,
                crate::scripts::tesscript::script_put_numeric_id_in_double(
                    e,
                    crate::word_as(cell),
                    crate::word_as(a.result)
                )
            );
        });
    }
    true
}

// Typed from 005c4b30
#[allow(clippy::cast_possible_truncation)] // Ring angles and pick heights are f32 stores.
pub fn place_at_reference(
    e: &mut Engine,
    this_obj: Ptr,
    form: Ptr,
    count: i32,
    distance: i32,
    direction: i32,
    health_scale: f32,
) -> Ptr {
    if this_obj.is_null() || form.is_null() {
        return Ptr::NULL;
    }
    let this_addr = this_obj.addr();
    let form_addr = form.addr();
    let placed = e.with_stack(PLACE_FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let rotation = frame + PLACE_ROTATION;
        let position = frame + PLACE_POSITION;
        let offset = frame + PLACE_OFFSET;
        let matrix = frame + PLACE_MATRIX;
        let ring = frame + PLACE_RING;
        let mut placed = 0u32;

        let source = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0830, crate::extra_data::objects::angles_of(e, crate::word_as(this_addr)));
        crate::dispatch::copy_words(e,source,rotation,3);
        let source = e.vcall(this_addr, 0x1f4, &args![]).u32();
        crate::dispatch::copy_words(e,source,position,3);

        if distance != 0 {
            let node = e.vcall(this_addr, 0x1d0, &args![]).u32();
            if node != 0 {
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, offset, 0f32, 0f32, 0f32)
                );
                let world_rotate = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(node)));
                for i in 0..9 {
                    let word = e.mem.u32(world_rotate + 4 * i);
                    e.mem.set_u32(matrix + 4 * i, word);
                }
                let world_translate = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c490, crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))).addr();
                crate::dispatch::copy_words(e,world_translate,position,3);
                let column = if (2..=3).contains(&direction) {
                    0u32
                } else {
                    1u32
                };
                for axis in 0..3u32 {
                    let value = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_55c0, crate::scene::unplaced_a_004::matrix3_element(e, crate::word_as(matrix), crate::word_as(axis), crate::word_as(column)));
                    e.mem.set_f32(offset + 4 * axis, value);
                }
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9180, crate::pathing::point::scale_by(e, crate::word_as(offset), distance as f32));
                if (1..=2).contains(&direction) {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(position), crate::word_as(offset)));
                } else {
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x0063_c8a0, crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(offset)));
                }
            }
        }


        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1050, crate::dispatch::math::construct_array(e, crate::word_as(ring), 12u32, crate::word_as(9u32), crate::word_as(POINT3_DEFAULT_CONSTRUCT)));
        let mut slot = 0u32;
        crate::dispatch::copy_words(e,position,ring + 12 * slot,3);
        slot += 1;
        let step = e.global::<f64>(RING_ANGLE_STEP);
        let start = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_5420, crate::scripts::lifecycle::tesscriptfunctions_query_random_object(e));
        let mut angle = (x87_step(start as f64) * step).single();
        for _ in 0..8 {
            let radius = e.global::<f32>(RING_RADIUS);
            let y = engine_core::typed_call!(crate::dispatch::FAMILY, 0x005c_53d0, crate::dispatch::forward::tesscriptfunctions_forward_ring_y(e, crate::word_as(angle)));
            let x = engine_core::typed_call!(crate::dispatch::FAMILY, 0x005b_9e80, crate::dispatch::forward::tesscriptfunctions_forward(e, crate::word_as(angle)));
            let direction_vector = frame + PLACE_RING_DIRECTION;
            let scaled = frame + PLACE_RING_SCALED;
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, direction_vector, x, y, 0f32)
            );
            let scaled = e
                .call(POINT3_SCALED, &args![direction_vector, scaled, radius])
                .u32();
            let sum = e
                .call(N045_POINT_PLUS, &args![position, frame + PLACE_RING_SUM, scaled])
                .u32();
            crate::dispatch::copy_words(e,sum,ring + 12 * slot,3);
            slot += 1;
            angle = (x87_step(angle as f64) + step).single();
        }

        let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form_addr)); registers form_addr).u32();
        if form_type == 0x2c || form_type == 0x2d {
            let level = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7e10, crate::cell_refs::refr_ownership::calc_level(e, crate::word_as(this_addr), 0u8); words this_addr, 0u32);
            let container = frame + PLACE_CONTAINER;
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1610, crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(container)));

            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7f70, crate::forms::leveled_list::add_to_container(e, crate::word_as(form_addr + 0x30), crate::word_as(level & 0xffff), crate::word_as((count as u32) & 0xffff), crate::word_as(container), crate::word_as(0u32)); words form_addr + 0x30, level & 0xffff, (count as u32) & 0xffff, container, 0u32);
            let mut node = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, crate::word_as(container)));
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(item_slot);
                if entry != 0 && e.mem.u32(entry + 4) != 0 {
                    while e.mem.i32(entry) > 0 {
                        let world_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(this_addr)))).u32();
                        let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this_addr)));
                        let item_form = e.mem.u32(entry + 4);
                        let data_handler = e.global::<u32>(DATA_HANDLER);
                        placed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_98a0, crate::forms::plugin_loading::place_reference_in_world(e, crate::word_as(data_handler), crate::word_as(item_form), crate::word_as(position), crate::word_as(rotation), crate::word_as(cell), crate::word_as(world_space), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)))).u32();
                        if placed != 0 && e.vcall(placed, 0x100, &args![]).bool() {
                            e.vcall(placed, 0x41c, &args![0f32]);
                            engine_core::typed_call!(crate::ai::FAMILY, 0x008b_cd20, crate::ai::actor_p6b::fade_in(e, crate::word_as(placed)));
                        }
                        let remaining = e.mem.i32(entry) - 1;
                        e.mem.set_i32(entry, remaining);
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1680, crate::forms::operations::tescontainer_destruct(e, crate::word_as(container)));
            return placed;
        }

        if !e.vcall(form_addr, 0xe4, &args![]).bool() {
            return placed;
        }
        let health_form = engine_core::typed_call!(crate::forms::FAMILY,0x0048_72e0,crate::forms::record_loaders::health_component(e,crate::word_as(form_addr)));
        let tes = e.global::<u32>(TES);
        let own_position = e.vcall(this_addr, 0x1f4, &args![]).u32();
        let far = !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1110, crate::cell_refs::components::tes_test_get_interior_cell(e, crate::word_as(tes), crate::word_as(own_position)));
        let mut ring_index = 0u32;
        for _ in 0..count {
            let usable = ring_index != 0
                && !far
                && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1110, crate::cell_refs::components::tes_test_get_interior_cell(e, crate::word_as(tes), crate::word_as(ring + 12 * ring_index)));
            if usable {
                let pick = frame + PLACE_PICK;
                let mask = frame + PLACE_PICK_MASK;
                let from = frame + PLACE_PICK_FROM;
                let to = frame + PLACE_PICK_TO;
                let hit_byte = frame + PLACE_PICK_HIT;
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3c20, crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick)));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x008c_71b0, crate::dispatch::refs::store_word(e, crate::word_as(mask), 0u32));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_39f0, crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(mask), 0x26u32));
                engine_core::typed_call!(crate::scripts::FAMILY, 0x0059_ce80, crate::scripts::conditions::fn_0059ce80(e, crate::word_as(mask), 3u32));
                let mask_value = e.mem.u32(mask);
                typed_call!(crate::cell_refs::FAMILY, 0x004a_3f70, crate::cell_refs::reference_lifecycle::initialize_frame_bytes(e, Ptr::new(pick), mask_value));
                let source = e.vcall(this_addr, 0x1f4, &args![]).u32();
                crate::dispatch::copy_words(e,source,from,3);
                let height = e.global::<f64>(PICK_HEIGHT);
                let from_z = (x87_step(e.mem.f32(from + 8) as f64) + height).single();
                e.mem.set_f32(from + 8, from_z);
                crate::dispatch::copy_words(e,ring + 12 * ring_index,to,3);
                let to_z = (x87_step(e.mem.f32(to + 8) as f64) + height).single();
                e.mem.set_f32(to + 8, to_z);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3da0, crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(pick), crate::word_as(from)));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3eb0, crate::cell_refs::decal_picks::fn_004a3eb0(e, crate::word_as(pick), crate::word_as(to)));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8420, crate::cell_refs::tes_p2::tes_pick(e, crate::word_as(tes), crate::word_as(pick)));
                let flag = e
                    .call(
                        0x005c_53f0,
                        &engine_core::args![Ptr::<()>::new(pick + 0x30), hit_byte],
                    )
                    .u32();
                if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_09f0, crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(flag))) {
                    let normal = frame + PLACE_PICK_NORMAL;
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(to), crate::word_as(normal), crate::word_as(from)));
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(normal)));
                    let bound_size = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_ebf0, crate::forms::object::bound_size(e, crate::word_as(form_addr)));
                    let scaled = e
                        .call(
                            POINT3_SCALED,
                            &args![normal, frame + PLACE_PICK_NORMAL_SCALED, bound_size],
                        )
                        .u32();
                    let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(to), crate::word_as(frame + PLACE_PICK_RESULT), crate::word_as(scaled))).addr();
                    crate::dispatch::copy_words(e,result,position,3);
                } else {
                    crate::dispatch::copy_words(e,to,position,3);
                }
                let source = e.vcall(this_addr, 0x1f4, &args![]).u32();
                let z = e.mem.f32(source + 8);
                e.mem.set_f32(position + 8, z);
            } else {
                let source = e.vcall(this_addr, 0x1f4, &args![]).u32();
                crate::dispatch::copy_words(e,source,position,3);
            }
            let world_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(this_addr)))).u32();
            let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this_addr)));
            let data_handler = e.global::<u32>(DATA_HANDLER);
            placed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_98a0, crate::forms::plugin_loading::place_reference_in_world(e, crate::word_as(data_handler), crate::word_as(form_addr), crate::word_as(position), crate::word_as(rotation), crate::word_as(cell), crate::word_as(world_space), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)))).u32();
            if placed == 0 {
                return 0;
            }
            if e.vcall(placed, 0x100, &args![]).bool() {
                e.vcall(placed, 0x41c, &args![0f32]);
                engine_core::typed_call!(crate::ai::FAMILY, 0x008b_cd20, crate::ai::actor_p6b::fade_in(e, crate::word_as(placed)));
            }
            if health_form != 0 {
                let health = e.vcall(health_form, 0x10, &args![]).u32();
                let value = health as f32 * health_scale;
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8bd0, crate::cell_refs::reference_streams::set_reference_health(e, crate::word_as(placed), crate::word_as(value)));
            }
            ring_index += 1;
            if ring_index == 9 {
                ring_index = 0;
            }
        }
        placed
    });
    Ptr::new(placed)
}

// Typed from 005c5440
pub fn script_save_game(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(0x204);
    let flag = e.mem.alloc(4);
    let ok = parse(e, a, &[name, flag]);
    let flag_value = e.mem.u32(flag);
    e.mem.free(flag);
    if ok {
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        engine_core::typed_call!(crate::save::FAMILY, 0x0085_03b0, crate::save::manager_ops::bgssaveloadmanager_save_game(e, crate::word_as(manager), crate::word_as(name), 0xffff_ffffu32, crate::word_as(flag_value != 0)); words manager, name, 0xffff_ffffu32, flag_value != 0);
    }
    e.mem.free(name);
    ok
}

// Typed from 005c54d0
pub fn save_game_extra(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(0x204);
    let flag = e.mem.alloc(4);
    let ok = parse(e, a, &[name, flag]);
    let flag_value = e.mem.u32(flag);
    e.mem.free(flag);
    if ok {
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        engine_core::typed_call!(crate::save::FAMILY, 0x0085_0760, crate::save::manager_ops::fn_00850760(e, crate::word_as(manager), crate::word_as(name), 0xffff_ffffu32, crate::word_as(flag_value != 0), 1u8); words manager, name, 0xffff_ffffu32, flag_value != 0, 1u32);
    }
    e.mem.free(name);
    ok
}

// Typed from 005c55d0
pub fn script_copy_save_games(e: &mut Engine, a: ScriptArgs) -> bool {
    let argument = e.mem.alloc(0x204);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_46f0,
        crate::dispatch::forward::effectitem_forward_2(
            e,
            crate::word_as(argument),
            crate::word_as(EMPTY_STRING)
        )
    );
    let ok = parse(e, a, &[argument]);
    if ok {
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        if manager != 0 {
            let different = e
                .call(STRING_COMPARE_NO_CASE, &args![argument, TEXT_MS])
                .u32();
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0085_2080,
                crate::save::manager_ops::bgssaveloadmanager_copy_save_games(
                    e,
                    crate::word_as(manager),
                    crate::word_as(different == 0)
                )
            );
        }
    }
    e.mem.free(argument);
    ok
}

// Typed from 005c5680
pub fn script_toggle_cell_node(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([index]) = parse_into(e, a, [0xffff_ffff]) else {
        return false;
    };
    if index as i32 != -1 {
        let name = match index {
            0 => NODE_ACTOR,
            1 => NODE_MARKER,
            2 => NODE_LAND,
            3 => NODE_STATIC,
            4 => NODE_DYNAMIC,
            5 => NODE_MULTI_BOUND,
            6 => NODE_WATER,
            _ => 0,
        };
        if name == 0 {
            console_print(e, &args![MSG_INVALID_NODE_INDEX]);
        } else {
            let displayed = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_68f0, crate::cell_refs::cell_state::cell_static_flag(e, crate::word_as(index)); registers index).u8();
            let tes = e.global::<u32>(TES);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_6d00, crate::game_update::tes_helpers::show_kind(e, crate::word_as(tes), crate::word_as(index), crate::word_as(displayed), 0u8); words tes, index, displayed, 0u32);
            if index == 6
                && engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0070_ec90,
                    crate::multibound::getters::word_at_64(e, crate::word_as(tes))
                ) != 0
            {
                let handler = engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0070_ec90,
                    crate::multibound::getters::word_at_64(e, crate::word_as(tes))
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_6370,
                    crate::cell_refs::water::fn_004e6370(
                        e,
                        crate::word_as(handler),
                        crate::word_as(displayed),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
            let state = if displayed == 0 {
                TEXT_CULLED
            } else {
                TEXT_DISPLAYED
            };
            console_print(e, &args![MSG_CELL_NODES, name, state]);
        }
    }
    true
}

// Typed from 005c5840
#[allow(clippy::cast_possible_truncation)] // Converted FOV values are stored as f32.
pub fn script_set_camera_fov(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([world_bits, first_person_bits]) = parse_into(e, a, [0f32.to_bits(), 0f32.to_bits()])
    else {
        return false;
    };
    let limit = e.global::<f32>(FOV_LIMIT);
    let zero = e.global::<f64>(ZERO_DOUBLE);
    let default_fov = e.global::<f32>(FOV_DEFAULT);
    let mut fov = [
        f32::from_bits(world_bits),
        f32::from_bits(first_person_bits),
    ];
    for value in fov.iter_mut() {
        *value = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(*value), crate::word_as(limit))
        );
        if *value as f64 == zero {
            *value = default_fov;
        }
    }
    let converted = fov.map(|value| {
        let value = value as f64;
        (if value > zero { value } else { 1.0 / -value }) as f32
    });
    let [world, first_person] = converted;
    let scene_graph = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    engine_core::typed_call!(crate::culling::FAMILY, 0x00c5_2020, crate::culling::scene_graph::set_camera_fov(e, crate::word_as(scene_graph), crate::word_as(world), false, engine_core::Ptr::new(0), false); words scene_graph, world, 0u32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_4000,
        crate::shader::tasks::fov_ratio(e, crate::word_as(world))
    );
    let player = e.global::<u32>(QUEST_PLAYER);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_59c0,
        crate::scripts::fields::tesscriptfunctions_write_f32_at_670(
            e,
            crate::word_as(Ptr::<()>::new(player)),
            crate::word_as(world)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_59e0,
        crate::scripts::fields::tesscriptfunctions_write_f32_at_674(
            e,
            crate::word_as(Ptr::<()>::new(player)),
            crate::word_as(first_person)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d780,
        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
            e,
            crate::word_as(WATER_FOV_X),
            crate::word_as(world)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d780,
        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
            e,
            crate::word_as(WATER_FOV_Y),
            crate::word_as(first_person)
        )
    );
    true
}

// Typed from 005c5a70
pub fn script_dump_texture_palette(e: &mut Engine, a: ScriptArgs) -> bool {
    let name = e.mem.alloc(0x200);
    e.mem.set_u8(name, 0);
    if a.param_info != 0 && !parse(e, a, &[name]) {
        e.mem.free(name);
        return false;
    }
    if e.mem.i8(name) == 0 {
        let tes = e.global::<u32>(TES);
        let interior = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        );
        if interior != 0 {
            let interior_name = e.vcall(interior, 0x130, &args![]).u32();
            e.call(
                FORMAT_INTO_BUFFER,
                &args![
                    name,
                    0x200u32,
                    FORMAT_TEX_DUMP_INTERIOR,
                    TEXT_TEX_DUMP,
                    interior_name
                ],
            );
        } else {
            let world_space = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(tes))
            );
            if world_space != 0 {
                let grid_y = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tes));
                let grid_x = crate::forms::unplaced_a_005::read_word_24(e, tes);
                let world_name = e.vcall(world_space, 0x130, &args![]).u32();
                e.call(
                    FORMAT_INTO_BUFFER,
                    &args![
                        name,
                        0x200u32,
                        FORMAT_TEX_DUMP_EXTERIOR,
                        TEXT_TEX_DUMP,
                        world_name,
                        grid_x,
                        grid_y
                    ],
                );
            } else {
                e.call(
                    FORMAT_INTO_BUFFER,
                    &args![name, 0x200u32, FORMAT_TEX_DUMP_UNKNOWN, TEXT_TEX_DUMP],
                );
            }
        }
    }
    if e.mem.i8(name) == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_46f0,
            crate::dispatch::forward::effectitem_forward_2(
                e,
                crate::word_as(name),
                crate::word_as(DEFAULT_TEX_DUMP_PATH)
            )
        );
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
    e.call(QUEST_LOG_STUB, &args![MSG_TEXTURE_PALETTE_BEGIN]);

    let description = e.mem.alloc(0x104);
    let line = e.mem.alloc(0x200);
    let file = e.mem.alloc(BS_FILE_SIZE);
    let table = e.mem.alloc(4 * TEXTURE_SLOTS);
    engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(file), crate::word_as(name), 1u32, 0x4000u32, 0u8); words file, name, 1u32, 0x4000u32, 0u32);
    e.call(BS_FILE_OPEN, &args![file, 0u32, 0u32]);
    e.call(
        UTILITY_VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            table,
            4u32,
            TEXTURE_SLOTS,
            QUEST_NI_POINTER_CONSTRUCT,
            QUEST_NI_POINTER_DESTRUCT
        ],
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(4 * TEXTURE_SLOTS)
        )
    );

    let mut total_size = 0u32;
    let mut texture_count = 0i32;
    let mut texture = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6510,
        crate::game_update::tes_helpers::dump_word(e)
    );
    while texture != 0 {
        texture_count += 1;
        if crate::forms::unplaced_a_005::read_word_24(e, texture) != 0 {
            let size = e.call(QUEST_LOG_STUB, &args![texture]).u32();
            total_size = total_size.wrapping_add(size);
            let mut insert_at = -1i32;
            let mut i = 0i32;
            while i < TEXTURE_SLOTS as i32 && insert_at == -1 {
                let slot = table + 4 * i as u32;
                if ni_pointer_get(e, slot) == 0 {
                    insert_at = i;
                } else {
                    let occupant = ni_pointer_get(e, slot);
                    if e.call(QUEST_LOG_STUB, &args![occupant]).u32() < size {
                        insert_at = i;
                    }
                }
                i += 1;
            }
            if insert_at != -1 {
                let mut j = TEXTURE_SLOTS as i32 - 1;
                while j > insert_at {
                    let to = table + 4 * j as u32;
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x006e_5cc0,
                        crate::ai::movement::ni_pointer_assign(
                            e,
                            crate::word_as(to),
                            crate::word_as(to - 4)
                        )
                    );
                    j -= 1;
                }
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(table + 4 * insert_at as u32),
                        crate::word_as(texture)
                    )
                );
            }
        }
        texture = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(texture))
        );
    }
    let megabytes = total_size as f64 / e.global::<f64>(MEGABYTE);
    e.call(
        QUEST_LOG_STUB,
        &args![MSG_TOTAL_TEXTURES, texture_count, megabytes],
    );

    for i in 0..TEXTURE_SLOTS {
        let slot = table + 4 * i;
        if ni_pointer_get(e, slot) == 0 {
            continue;
        }
        let mut rendered = false;
        let candidate = ni_pointer_get(e, slot);
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(TEXTURE_CLASS),
                crate::word_as(candidate)
            )
        ) {
            let texture = ni_pointer_get(e, slot);
            let source = e.vcall(texture, 0x9c, &args![]).u32();
            let mut text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(source))
            );
            if text == 0 || e.mem.i8(text) == 0 {
                let texture = ni_pointer_get(e, slot);
                let source = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(texture))
                );
                text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(source))
                );
            }
            if text == 0 || e.mem.i8(text) == 0 {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(description),
                        0x104u32,
                        crate::word_as(TEXT_UNNAMED_SOURCE_TEXTURE)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(description),
                        0x104u32,
                        crate::word_as(text)
                    )
                );
            }
        } else {
            rendered = true;
            let texture = ni_pointer_get(e, slot);
            let source = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(texture))
            );
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(source))
            );
            if text != 0 && e.mem.i8(text) != 0 {
                e.call(
                    FORMAT_INTO_BUFFER,
                    &args![description, 0x104u32, FORMAT_RENDERED_TEXTURE, text],
                );
            } else {
                e.call(
                    FORMAT_INTO_BUFFER,
                    &args![description, 0x104u32, TEXT_RENDERED_TEXTURE_NONE],
                );
            }
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_fb00,
            crate::dispatch::forward::bipedanim_forward_strlwr_s(
                e,
                crate::word_as(description),
                0x104u32
            )
        );
        let mut category = CATEGORY_SYSTEM;
        if !rendered {
            let contains = |e: &mut Engine, needle: u32| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_12f0,
                    crate::forms::component_members::find_substring(
                        e,
                        crate::word_as(description),
                        crate::word_as(needle)
                    )
                ) != 0
            };
            category = if [
                PATH_ARMOR,
                PATH_CREATURES,
                PATH_CHARACTERS,
                PATH_PIPBOY,
                PATH_WEAPONS,
                PATH_DECALS,
                PATH_PROJECTILES,
            ]
            .into_iter()
            .any(|needle| contains(e, needle))
            {
                CATEGORY_ACTOR
            } else if contains(e, PATH_FONTS) || contains(e, PATH_INTERFACE) {
                CATEGORY_MENUS
            } else if contains(e, PATH_EFFECTS) || contains(e, PATH_GORE) {
                CATEGORY_EFFECTS
            } else if contains(e, PATH_SKY) {
                CATEGORY_SKY
            } else if contains(e, PATH_LOD) {
                CATEGORY_LOD
            } else if contains(e, PATH_WATER) {
                CATEGORY_WATER
            } else {
                CATEGORY_MISCREF
            };
        }
        let texture = ni_pointer_get(e, slot);
        let size = e.call(QUEST_LOG_STUB, &args![texture]).u32();
        let texture = ni_pointer_get(e, slot);
        let d3d_texture = crate::forms::unplaced_a_005::read_word_24(e, texture);
        let surface = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x007d_6bb0,
            crate::scene::frame::member_at_14(e, crate::word_as(d3d_texture))
        )
        .addr();
        let format_id = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_bd20,
            crate::shader::d3d_system_desc::d3d_format_from_pixel_format(e, Ptr::new(surface))
        );
        let format_name = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_a9a0,
            crate::shader::dx9_renderer_ops::get_d3d_format_string(e, crate::word_as(format_id))
        );
        let texture = ni_pointer_get(e, slot);
        let owner = e.vcall(texture, 8, &args![]).u32();
        let owner_name = ni_pointer_get(e, owner);
        let texture = ni_pointer_get(e, slot);
        let flag_text = if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c430,
            crate::cell_refs::methods::modelloader_query_texture_get_surface(
                e,
                crate::word_as(texture)
            )
        ) == 3
        {
            TEXT_L
        } else {
            TEXT_H
        };
        let for_height = ni_pointer_get(e, slot);
        let for_width = ni_pointer_get(e, slot);
        let texture = ni_pointer_get(e, slot);
        let references =
            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, texture)).wrapping_sub(1);
        let height = e.vcall(for_height, 0x98, &args![]).u32();
        let width = e.vcall(for_width, 0x94, &args![]).u32();
        e.call(
            FORMAT_INTO_BUFFER,
            &args![
                line,
                0x200u32,
                FORMAT_TEXTURE_LINE,
                i + 1,
                category,
                description,
                width,
                height,
                size >> 10,
                format_name,
                references,
                flag_text,
                owner_name
            ],
        );
        e.call(QUEST_LOG_STUB, &args![line]);
        let length = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(line))
        );
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00af_f950,
            crate::archives::files::write_f(
                e,
                crate::word_as(file),
                crate::word_as(line),
                crate::word_as(length + 1)
            )
        );
    }

    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_fd10,
        crate::archives::files::close(e, crate::word_as(file))
    );
    e.call(QUEST_LOG_STUB, &args![MSG_TEXTURE_PALETTE_END]);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(table),
            4u32,
            crate::word_as(TEXTURE_SLOTS),
            crate::word_as(QUEST_NI_POINTER_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f240,
        crate::archives::files::destruct(e, crate::word_as(file))
    );
    for block in [name, description, line, file, table] {
        e.mem.free(block);
    }
    true
}

// Typed from 005c6430
pub fn script_dump_model_map(e: &mut Engine, a: ScriptArgs) -> bool {
    let argument = e.mem.alloc(0x200);
    e.mem.set_u8(argument, 0);
    if a.param_info != 0 && !parse(e, a, &[argument]) {
        e.mem.free(argument);
        return false;
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
    e.call(QUEST_LOG_STUB, &args![MSG_MODEL_MAP_BEGIN]);
    let path = e.mem.alloc(0x104);
    e.call(
        FORMAT_INTO_BUFFER,
        &args![path, 0x104u32, FORMAT_MODEL_DUMP, argument],
    );
    let file = e.mem.alloc(BS_FILE_SIZE);
    engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(file), crate::word_as(path), 1u32, 0x4000u32, 0u8); words file, path, 1u32, 0x4000u32, 0u32);
    e.call(BS_FILE_OPEN, &args![file, 0u32, 0u32]);
    let model_loader = e.global::<u32>(MODEL_LOADER);
    if model_loader != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_3270,
            crate::cell_refs::model_loader_tasks::model_loader_output_model_map_contents(
                e,
                crate::word_as(model_loader),
                crate::word_as(file),
                crate::word_as(0u32)
            )
        );
    }
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    ) != 0
    {
        let cache = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_2110,
            crate::facegen::manager::get_model_cache(e)
        );
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0064_fe80,
            crate::facegen::manager::output_model_map_contents(
                e,
                crate::word_as(cache),
                crate::word_as(file)
            )
        );
    }
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_fd10,
        crate::archives::files::close(e, crate::word_as(file))
    );
    e.call(QUEST_LOG_STUB, &args![MSG_MODEL_MAP_END]);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f240,
        crate::archives::files::destruct(e, crate::word_as(file))
    );
    for block in [argument, path, file] {
        e.mem.free(block);
    }
    true
}

// Typed from 005c65a0
pub fn change_actor_sex(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([wanted, copy_look]) = parse_into(e, a, [0xffff_ffff, 0]) else {
        return false;
    };
    let mut actor = e.global::<u32>(QUEST_PLAYER);
    if !a.this_obj.is_null() && e.vcall(a.this_obj.addr(), 0x218, &args![]).bool() {
        actor = a.this_obj.addr();
    }
    if actor == 0 {
        return true;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_f4c0,
        crate::ai::actor_core_values::base_sex(e, crate::word_as(actor))
    ))
    .u32()
        == wanted
    {
        return true;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let process = e.vcall(actor, 0x1d0, &args![]).u32();
    if process != 0 {
        e.vcall(process, 0xc, &args![]);
    }
    let mut female = 0u32;
    if wanted as i32 == -1 {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f4c0,
            crate::ai::actor_core_values::base_sex(e, crate::word_as(actor))
        ))
        .u32()
            == 0
        {
            female = 1;
        }
    } else if wanted == 1 {
        female = 1;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(base + 0x30), 1u32, crate::word_as(female == 1), 1u8); words base + 0x30, 1u32, female == 1, 1u32);
    if e.vcall(actor, 0x360, &args![]).bool() && copy_look != 0 {
        e.with_stack(0x10, |e, found| {
            let found = found.addr();
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005e_0560,
                crate::scripts::operations::tesscriptfunctions_construct_8(
                    e,
                    crate::word_as(found)
                )
            );
            let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0cc0,
                crate::forms::actor_base::get_sex(e, crate::word_as(base))
            ))
            .u32();
            let race = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_c110,
                crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(base))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_3280,
                crate::forms::component_queries::bs_simple_array_update_get_form_type(
                    e,
                    crate::word_as(race),
                    crate::word_as(sex),
                    crate::word_as(found)
                )
            );
            let first_slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, found, 0u32)
            );
            let first = e.mem.u32(first_slot);
            typed_call!(
                crate::forms::FAMILY,
                0x0060_3790,
                crate::forms::record_values::tesnpc_update_npc_get_head_parts(
                    e,
                    Ptr::new(base),
                    Ptr::new(first)
                )
            );
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005e_0590,
                crate::scripts::operations::bs_simple_array_destruct_3(e, crate::word_as(found))
            );
        });
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_3fa0,
        crate::ai::character::reset_3d(e, crate::word_as(actor))
    );
    if echo_enabled(e) {
        e.with_stack(8, |e, text| {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
            );
            let sex_name = e.global::<u32>(SEX_NAMES + 4 * female);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_d520, crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor)));
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_SEX_CHANGED, name, id, sex_name]); words text, FORMAT_SEX_CHANGED, name, id, sex_name);
            let message = ni_pointer_get(e, text.addr());
            console_print(e, &args![message]);
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
        });
    }
    true
}

// Typed from 005c6ad0
pub fn set_player_option(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([number]) = parse_into(e, a, [0]) else {
        return false;
    };
    let player: Ptr = Ptr::new(e.global::<u32>(QUEST_PLAYER));
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_6b40, crate::scripts::fields::tesscriptfunctions_write_u8_at_240(e, crate::word_as(player), crate::word_as((number as i32 > 0) as u8)); words player, (number as i32 > 0) as u8);
    true
}

// Typed from 005c6b60
#[allow(clippy::cast_possible_truncation)] // The health difference is stored as f32.
pub fn restore_actor_health(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() || !e.vcall(a.this_obj.addr(), 0x100, &args![]).bool() {
        return true;
    }
    if e.hook_users(engine_core::extend::Hook::NoHealthReset) != 0
        && e.site(0x005c_6b8b, &[a.this_obj.addr(), a.event_list])
            .is_some()
    {
        return true;
    }
    let actor = a.this_obj;
    let owner = actor.addr() + 0xa4;
    let first = e.vcall(owner, 0xc, &args![0x10u32]).f32();
    let second = e.vcall(owner, 0x20, &args![0x10u32]).f32();

    let difference = (second as f64 - first as f64) as f32;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_b740,
        crate::ai::actor_p2_sight::restore_actor_value(
            e,
            crate::word_as(actor),
            0x10u32,
            crate::word_as(difference)
        )
    );
    for actor_value in [0x1du32, 0x1e, 0x1b, 0x1c, 0x19, 0x1a, 0x1f] {
        let amount = e.global::<f32>(LIMB_RESTORE_AMOUNT);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0088_b740,
            crate::ai::actor_p2_sight::restore_actor_value(
                e,
                crate::word_as(actor),
                crate::word_as(actor_value),
                crate::word_as(amount)
            )
        );
    }
    true
}

// Typed from 005c6c80
pub fn copy_npc_data(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || !e.vcall(a.this_obj.addr(), 0x100, &args![]).bool() || argument == 0
    {
        return true;
    }
    let this_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
    let this_npc = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(this_base),
            0u32,
            crate::word_as(QUEST_RTTI_TES_BOUND_OBJECT),
            crate::word_as(QUEST_RTTI_TES_NPC),
            0u32
        )
    );
    let argument_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, argument));
    let argument_npc = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(argument_base),
            0u32,
            crate::word_as(QUEST_RTTI_TES_BOUND_OBJECT),
            crate::word_as(QUEST_RTTI_TES_NPC),
            0u32
        )
    );
    if this_npc != 0 && argument_npc != 0 {
        let field = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(argument_npc))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_1c70,
            crate::forms::methods::add_change_set_p_cl(
                e,
                crate::word_as(this_npc),
                crate::word_as(field)
            )
        );
        let level = e
            .call(ACTOR_BASE_DATA_GET_LEVEL, &args![argument_npc + 0x30])
            .u16();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dfe0, crate::forms::actor_base_data::set_level(e, crate::word_as(this_npc + 0x30), crate::word_as(level as u32)); words this_npc + 0x30, level as u32);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3be0, crate::forms::actor_inventory::tesnpc_init_values(e, crate::word_as(this_npc), crate::word_as(0u32)); registers this_npc, 0u32);
    }
    true
}

// Typed from 005c8340
pub fn update_extra_data(e: &mut Engine, a: ScriptArgs) -> bool {
    let reference = a.this_obj;
    if reference.is_null() || !e.vcall(reference.addr(), 0x100, &args![]).bool() {
        return true;
    }
    e.vcall(reference.addr(), 0x48, &args![0x8000_0000u32]);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let mut extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e800,
        crate::extra_data::more_setters::faction_changes(e, crate::word_as(list))
    );
    if extra == 0 {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e760,
            crate::extra_data::more_setters::add_faction_changes(e, crate::word_as(list))
        );
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e800,
            crate::extra_data::more_setters::faction_changes(e, crate::word_as(list))
        );
    }
    let base_form = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(reference))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_70f0, crate::cell_refs::scene_effects::merge_faction_changes(e, crate::word_as(extra), crate::word_as(base_form)); registers extra, base_form);
    true
}

// Typed from 005cdad0
pub fn set_package_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([package]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if actor != 0 && package != 0 {
        if !package_is_current(e, actor, package) {
            return true;
        }
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ) == 2
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0067_4f30, crate::forms::package::set_pack_flag_10000(e, crate::word_as(package), 1u8); words package, 1u32);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, PROCESS_SET_STAGE_SLOT, &args![2u32]);
        } else if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ) == 7
            || engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ) == 1
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0067_4f30, crate::forms::package::set_pack_flag_10000(e, crate::word_as(package), 1u8); words package, 1u32);
        } else {
            let package_name = e.vcall(package, PACKAGE_NAME_SLOT, &args![]).u32();
            e.call(
                QUEST_LOG_STUB,
                &args![MSG_NOT_FOLLOW_OR_ESCORT, package_name],
            );
        }
    }
    true
}

// Typed from 005cdc10
pub fn clear_package_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([package]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if actor != 0 && package != 0 {
        if !package_is_current(e, actor, package) {
            return true;
        }
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ) == 2
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0067_4f30, crate::forms::package::set_pack_flag_10000(e, crate::word_as(package), 0u8); words package, 0u32);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, PROCESS_SET_STAGE_SLOT, &args![3u32]);
        } else if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ) == 7
            || engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ) == 1
        {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let target = e.vcall(process, PROCESS_GET_TARGET_SLOT, &args![]).u32();
            let target = actor_of(e, target);
            let player = e.global::<u32>(PLAYER);
            if target == player
                && !engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_2720,
                    crate::ai::player_character_p3::fn_00962720(
                        e,
                        crate::word_as(player),
                        crate::word_as(actor)
                    )
                )
            {
                let teammates = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_2620,
                    crate::ai::player_character_p3::fn_00962620(e, crate::word_as(player))
                ))
                .i32();
                let limit_address = e
                    .call(GET_SETTING_INTEGER, &args![FOLLOWER_LIMIT_SETTING])
                    .u32();
                if teammates > e.mem.i32(limit_address) {
                    let text = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(TOO_MANY_FOLLOWERS_MESSAGE)
                        )
                    );
                    let duration: f32 = e.global(MESSAGE_DURATION);
                    e.call(SHOW_MESSAGE, &args![text, 0u32, 0u32, 0u32, duration, 0u32]);
                    return true;
                }
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0067_4f30, crate::forms::package::set_pack_flag_10000(e, crate::word_as(package), 0u8); words package, 0u32);
        } else {
            let package_name = e.vcall(package, PACKAGE_NAME_SLOT, &args![]).u32();
            e.call(
                QUEST_LOG_STUB,
                &args![MSG_NOT_FOLLOW_OR_ESCORT, package_name],
            );
        }
    }
    true
}

// Typed from 005ceb90
pub fn script_get_default_open_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if !call_condition(e, GET_DEFAULT_OPEN_CONDITION, a, 0) {
        return false;
    }
    echo_result(e, MSG_GET_DEFAULT_OPEN, a.result);
    true
}

// Typed from 005cebf0
pub fn script_set_default_open_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([open]) = parse_params(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let reference = a.this_obj.addr();
        let before = e
            .call(
                REFERENCE_TEST_ACTION_BITS,
                &args![reference, ACTION_BIT_DEFAULT_OPEN],
            )
            .u8();
        if open != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2d50,
                crate::cell_refs::object_refr_p4::fn_00572d50(
                    e,
                    crate::word_as(reference),
                    crate::word_as(ACTION_BIT_DEFAULT_OPEN)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0057_2db0,
                crate::game_update::script_blocks::clear_action(
                    e,
                    crate::word_as(reference),
                    crate::word_as(ACTION_BIT_DEFAULT_OPEN)
                )
            );
        }
        let after = e
            .call(
                REFERENCE_TEST_ACTION_BITS,
                &args![reference, ACTION_BIT_DEFAULT_OPEN],
            )
            .u8();
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2aa0,
            crate::extra_data::followers::remove_saved_animation(e, crate::word_as(list))
        );
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2920,
            crate::extra_data::followers::remove_last_finished_sequence(e, crate::word_as(list))
        );
        if before != after {
            let flags = e.with_stack(4, |e, cell| {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x008c_71b0,
                    crate::dispatch::refs::store_word(
                        e,
                        crate::word_as(cell),
                        crate::word_as(CHANGE_FLAG_OPEN_STATE)
                    )
                );
                e.mem.u32(cell.addr())
            });
            let save_load = e.global::<u32>(SAVE_LOAD_GAME);
            let known = e
                .call(SAVE_LOAD_GET_CHANGE, &args![save_load, reference, flags])
                .bool();
            let slot = if known {
                REMOVE_CHANGE_SLOT
            } else {
                ADD_CHANGE_SLOT
            };
            e.vcall(reference, slot, &args![CHANGE_FLAG_OPEN_STATE]);
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_aec0,
            crate::forms::bgsopencloseform::bgs_open_close_form_set_open_state(
                e,
                crate::word_as(reference),
                crate::word_as(after as u32),
                crate::word_as(1u32)
            )
        );
    }
    if echo_enabled(e) {
        console_print(e, &args![MSG_SET_DEFAULT_OPEN, open]);
    }
    true
}

// Typed from 005ceeb0
pub fn open_barter_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    let amount = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        parse(e, a, &[cell.addr()]);
        e.mem.u32(cell.addr())
    });
    let reference = a.this_obj.addr();
    if reference != 0 && reference != e.global::<u32>(PLAYER) {
        let target = menu_target_of(e, reference);
        if target != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_4f80,
                crate::interface::interface_cpp::fn_00704f80(
                    e,
                    crate::word_as(target),
                    crate::word_as(amount)
                )
            );
        }
    }
    true
}

// Typed from 005cefe0
pub fn script_show_special_book_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if e.global::<u32>(PLAYER) != 0 {
        match parse_params(e, a, [0]) {
            None => {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007c_5fb0,
                    crate::interface::operations::special_book_menu_create(e)
                );
            }
            Some([book]) => {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007c_5fc0,
                    crate::interface::lanes::special_book_menu_create_ov2(e, crate::word_as(book))
                );
            }
        }
    }
    true
}

// Typed from 005cf250
pub fn script_show_caravan_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if e.global::<u32>(PLAYER) == 0 {
        return true;
    }
    let Some([first, second, third]) = parse_params(e, a, [0, 0, 0]) else {
        e.call(QUEST_LOG_STUB, &args![MSG_CARAVAN_PARAMETERS]);
        return true;
    };
    let reference = a.this_obj.addr();
    if reference != 0 && reference != e.global::<u32>(PLAYER) && first != 0 {
        let target = menu_target_of(e, reference);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0074_1060,
            crate::interface::caravan_menu::caravan_menu_create(
                e,
                crate::word_as(target),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third),
                0u32
            )
        );
    }
    true
}

// Typed from 005cf3d0
pub fn script_add_card_to_player(e: &mut Engine, a: ScriptArgs) -> bool {
    if !parse(e, a, &[]) {
        e.call(QUEST_LOG_STUB, &args![MSG_ADD_CARD_PARAMETER]);
    }
    if !a.this_obj.is_null() {
        let reference = a.this_obj.addr();
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let card = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base),
                    0u32,
                    crate::word_as(RTTI_TES_BOUND_OBJECT),
                    crate::word_as(RTTI_TES_CARAVAN_CARD),
                    0u32
                )
            );
            if card != 0 {
                let player = e.global::<u32>(PLAYER);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_9bc0,
                    crate::ai::playercharacter_p4::fn_00969bc0(
                        e,
                        crate::word_as(player),
                        crate::word_as(card)
                    )
                );
            } else {
                let name = e.vcall(reference, FORM_NAME_SLOT, &args![]).u32();
                e.call(QUEST_LOG_STUB, &args![MSG_NOT_CARAVAN_CARD, name]);
            }
        }
    }
    true
}

// Typed from 005cf490
pub fn script_is_player_in_region(e: &mut Engine, a: ScriptArgs) -> bool {
    let region = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        let ok = parse(e, a, &[cell.addr()]);
        ok.then(|| e.mem.u32(cell.addr()))
    });
    let Some(region) = region else {
        e.call(QUEST_LOG_STUB, &args![MSG_IS_PLAYER_IN_REGION_PARAMETER]);
        echo_result(e, MSG_IS_PLAYER_IN_REGION, a.result);
        return true;
    };
    e.mem.set_f64(a.result.addr(), 0.0);
    if region != 0 {
        let player = e.global::<u32>(PLAYER);
        let mut node = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_2770,
            crate::forms::region::player_region_list(e, crate::word_as(player))
        );
        while node != 0 {
            let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node + 4));
            if e.mem.u32(cell) == 0 {
                break;
            }
            let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node + 4));
            let item = e.mem.u32(cell);
            let item_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            let region_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, region));
            if item_id == region_id {
                e.mem.set_f64(a.result.addr(), 1.0);
                echo_result(e, MSG_IS_PLAYER_IN_REGION, a.result);
                return true;
            }
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node + 4));
            node = if next != 0 { next - 4 } else { 0 };
        }
    }
    echo_result(e, MSG_IS_PLAYER_IN_REGION, a.result);
    true
}

// Typed from 005cf5e0
pub fn script_show_love_tester_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if e.global::<u32>(PLAYER) != 0 {
        match parse_params(e, a, [0]) {
            None => {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0079_15e0,
                    crate::interface::operations::lovetestermenu_create(e)
                );
            }
            Some([word]) => {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0079_15f0,
                    crate::interface::lovetestermenu::love_tester_menu_create(
                        e,
                        crate::word_as(word)
                    )
                );
            }
        }
    }
    true
}

// Typed from 005cf680
pub fn set_securitron_face(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(FACE_FRAME_SIZE, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0);
        e.mem.set_u32(base + FACE_ZERO_WORD, 0);
        if !parse(e, a, &[base, base + FACE_PERSONALITY, base + FACE_MOOD]) {
            return false;
        }
        let reference = e.mem.u32(base);
        if reference == 0 {
            return true;
        }
        let root = e.vcall(reference, REFERENCE_GET_3D_SLOT, &args![]).u32();
        if root == 0 {
            return true;
        }
        let mut extra = e
            .call(
                REFERENCE_GET_EXTRA_DATA,
                &args![reference, EXTRA_TYPE_SECURITRON_FACE],
            )
            .u32();
        if extra == 0 {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x1cu32)
            )
            .addr();
            extra = if block != 0 {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ccc0,
                    crate::extra_data::classes::securitron_face_extra_new(e, crate::word_as(block))
                )
            } else {
                0
            };
            let list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_ff60,
                crate::cell_refs::extra_list::add_extra(
                    e,
                    crate::word_as(list),
                    crate::word_as(extra)
                )
            );
        }
        if extra != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_8260,
                crate::dispatch::forward::extra_securitron_face_set_personality(
                    e,
                    crate::word_as(extra),
                    crate::word_as(base + FACE_PERSONALITY)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_8280,
                crate::dispatch::forward::extra_securitron_face_set_mood(
                    e,
                    crate::word_as(extra),
                    crate::word_as(base + FACE_MOOD)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7f90,
                crate::cell_refs::reference_updates::extra_securitron_face_apply_face(
                    e,
                    crate::word_as(extra),
                    crate::word_as(root)
                )
            );
            e.vcall(
                reference,
                ADD_CHANGE_SLOT,
                &args![CHANGE_FLAG_SECURITRON_FACE_A],
            );
            e.vcall(
                reference,
                ADD_CHANGE_SLOT,
                &args![CHANGE_FLAG_SECURITRON_FACE_B],
            );
        }
        true
    })
}

// Typed from 005cf860
pub fn script_swap_texture_on_ref(e: &mut Engine, a: ScriptArgs) -> bool {
    let frame = e.mem.alloc(SWAP_FRAME_SIZE);
    let result = swap_texture_body(e, a, frame);
    e.mem.free(frame);
    result
}

// Typed from 005cfdf0
pub fn transfer_actor_process_values(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([other]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = a.this_obj.addr();
    if e.vcall(actor, IS_ACTOR_SLOT, &args![]).bool()
        && other != 0
        && e.vcall(other, IS_ACTOR_SLOT, &args![]).bool()
    {
        let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let second = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let third = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let v4d0 = e.vcall(first, PROCESS_SLOT_4D0, &args![]).u32();
        let v4d4 = e.vcall(second, PROCESS_SLOT_4D4, &args![]).u32();
        let v4c8 = e.vcall(third, PROCESS_SLOT_4C8, &args![]).u32();
        e.vcall(other, ACTOR_SLOT_374, &args![actor, v4c8, v4d4, v4d0]);
    }
    true
}

// Typed from 005d0060
pub fn script_equip_item_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([item, count, silent]) = parse_params(e, a, [0, 0, 0]) else {
        return false;
    };
    let reference = a.this_obj.addr();
    if reference == 0 {
        return true;
    }
    let actor = actor_of(e, reference);
    let worn_flag = (count as i32 > 0) as u32;
    if item == 0 {
        let name = e.vcall(a.script_obj.addr(), FORM_NAME_SLOT, &args![]).u32();
        e.call(QUEST_LOG_STUB, &args![MSG_EQUIP_ITEM_FAILED, name]);
        return true;
    }
    if actor == 0 {
        return true;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let changes = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(list))
    );
    let mut not_worn = true;
    if changes != 0 {
        let entry = e
            .call(GET_INVENTORY_ITEM, &args![changes, item, 0u32])
            .u32();
        if entry != 0 {
            let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            while node != 0 {
                let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(cell) == 0 {
                    break;
                }
                let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let extra_list = e.mem.u32(cell);
                if extra_list != 0
                    && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra_list), false); words extra_list, 0u32)
                {
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_ab70, crate::extra_data::setters::set_can_not_wear(e, crate::word_as(extra_list), crate::word_as(worn_flag)); words extra_list, worn_flag);
                    not_worn = false;
                    break;
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(entry),
                    1u32
                )
            );
        }
    }
    if not_worn {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0088_c650, crate::ai::actor_p2_equip::queue_equip_object(e, crate::word_as(actor), crate::word_as(item), crate::word_as(1u32), engine_core::Ptr::new(0), 1u8, crate::word_as(worn_flag), 1u8); words actor, item, 1u32, 0u32, 1u32, worn_flag, 1u32);
        if actor == e.global::<u32>(PLAYER) && silent == 0 {
            show_item_message(e, item, EQUIPPED_TEXT_GLOBAL);
        }
    }
    true
}

// Typed from 005d0300
pub fn unequip_worn_item(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([item, count, silent]) = parse_params(e, a, [0, 0, 0]) else {
        return false;
    };
    let reference = a.this_obj.addr();
    if reference == 0 {
        return true;
    }
    let actor = actor_of(e, reference);
    let worn_flag = (count as i32 > 0) as u32;
    if item != 0 {
        if actor == 0 {
            return true;
        }
        let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(reference)
            )
        ))
        .u32();
        if changes == 0 {
            return true;
        }
        let worn = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_fda0,
            crate::forms::inventory_stacks::inventory_changes_wearing_object(
                e,
                crate::word_as(changes),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        ; words changes, item, 0u32))
        .u32();
        if worn == 0 {
            return true;
        }
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_ab70, crate::extra_data::setters::set_can_not_wear(e, crate::word_as(worn), false); words worn, 0u32);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0088_c790, crate::ai::actor_p2_equip::queue_un_equip_object(e, crate::word_as(actor), crate::word_as(item), crate::word_as(1u32), engine_core::Ptr::new(0), 1u8, crate::word_as(worn_flag), 1u8); words actor, item, 1u32, 0u32, 1u32, worn_flag, 1u32);
        if actor == e.global::<u32>(PLAYER) && silent == 0 {
            show_item_message(e, item, UNEQUIPPED_TEXT_GLOBAL);
        }
        return true;
    }
    let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(reference)
        )
    ))
    .u32();
    if changes == 0 {
        return true;
    }
    let entry = e
        .call(GET_INVENTORY_ITEM, &args![changes, item, 0u32])
        .u32();
    if entry == 0 {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) != 0 {
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        let first = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, head));
        if e.mem.u32(first) != 0 {
            let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, head));
            let existing = e.mem.u32(cell);
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_ab70, crate::extra_data::setters::set_can_not_wear(e, crate::word_as(existing), crate::word_as(worn_flag)); words existing, worn_flag);
        } else {
            let list = new_can_not_wear_list(e, worn_flag);
            append_to_entry(e, entry, list);
        }
    } else {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let head = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(entry, head);
        let list = new_can_not_wear_list(e, worn_flag);
        append_to_entry(e, entry, list);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_59e0,
        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
            e,
            crate::word_as(entry),
            1u32
        )
    );
    true
}

// Typed from 005d0760
pub fn set_life_state(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = parse_params(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let actor = actor_of(e, a.this_obj.addr());
    if actor == 0 {
        return true;
    }
    if flag != 0 {
        e.vcall(actor, ACTOR_SLOT_434, &args![0u32]);
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(actor)
            )
        ) && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        {
            process_clear_state(e, actor);
        }
        engine_core::typed_call!(crate::ai::FAMILY, 0x008a_ce10, crate::ai::actor_life_state::set_life_state_3(e, crate::word_as(actor), true); words actor, 1u32);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_faa0,
            crate::ai::actor_core_values::end_movement(e, crate::word_as(actor))
        );
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let value: f32 = e.global(FLOAT_ARGUMENT);
            e.vcall(process, PROCESS_SLOT_338, &args![value]);
        }
    } else {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(actor)
            )
        ) && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        {
            process_clear_state(e, actor);
        }
        engine_core::typed_call!(crate::ai::FAMILY, 0x008a_ce10, crate::ai::actor_life_state::set_life_state_3(e, crate::word_as(actor), false); words actor, 0u32);
    }
    true
}

// Typed from 005d09e0
pub fn set_flee_location(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([cell, reference]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    if a.this_obj.addr() == e.global::<u32>(PLAYER) {
        return true;
    }
    if a.this_obj.is_null() {
        return true;
    }
    let actor = actor_of(e, a.this_obj.addr());
    if actor == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return true;
    }
    let package_target = e.vcall(actor, ACTOR_SLOT_428, &args![]).u32();
    if package_target != 0 {
        let value = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_30b0,
            crate::magic::alchemy_item::addiction_item(e, crate::word_as(package_target))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_0600,
            crate::ai::process_lists::print_lists(
                e,
                crate::word_as(package_target),
                crate::word_as(value),
                0u32
            )
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let package = e.vcall(process, PROCESS_SLOT_27C, &args![]).u32();
        let flee = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(package),
                0u32,
                crate::word_as(RTTI_TES_PACKAGE),
                crate::word_as(RTTI_FLEE_PACKAGE),
                0u32
            )
        );
        if flee != 0 {
            let location = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(flee))
            );
            if reference != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f3c0,
                    crate::forms::lifecycle::package_location_set_loc_reference(
                        e,
                        crate::word_as(location),
                        crate::word_as(reference)
                    )
                );
                engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_0b80, crate::scripts::fields::tesscriptfunctions_write_u8_at_80(e, crate::word_as(flee), 0u8); words flee, 0u32);
            } else if cell != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f410,
                    crate::forms::lifecycle::package_location_set_loc_cell(
                        e,
                        crate::word_as(location),
                        crate::word_as(cell)
                    )
                );
                engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_0b80, crate::scripts::fields::tesscriptfunctions_write_u8_at_80(e, crate::word_as(flee), 0u8); words flee, 0u32);
            }
        }
    } else {
        let first: f32 = e.global(FLOAT_ARGUMENT);
        let second: f32 = e.global(FLOAT_ARGUMENT);
        e.vcall(
            actor,
            ACTOR_SLOT_410,
            &args![0u32, 0u32, 0u32, 1u32, cell, reference, second, first],
        );
    }
    true
}

// Typed from 005d0e30
#[allow(clippy::cast_possible_truncation)] // Actor base setters receive the low 16 bits.
pub fn set_actor_levels(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = actor_of(e, a.this_obj.addr());
    if actor == 0 {
        return true;
    }
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    let Some([level, set_flag, level_b, level_c]) = parse_params(e, a, [0, 0, u32::MAX, u32::MAX])
    else {
        return false;
    };
    if e.vcall(actor, ACTOR_SLOT_360, &args![]).bool() {
        let player = e.global::<u32>(PLAYER);
        let progression = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_4e10,
            crate::forms::fields::tesdatahandler_member_address_at_878(e, crate::word_as(player))
        )
        .addr();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_5300,
            crate::ai::falloutcharacterprogression::character_progression_force_level(
                e,
                crate::word_as(progression),
                crate::word_as(level)
            )
        );
        return true;
    }
    let base_data = base + 0x30;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dfe0, crate::forms::actor_base_data::set_level(e, crate::word_as(base_data), crate::word_as(level as u16)); words base_data, level as u16);
    if set_flag != 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x005d_1070, crate::dispatch::forward::tesscriptfunctions_forward_actor_base_data_set_flag_bit(e, crate::word_as(Ptr::<()>::new(base_data)), crate::word_as(1u8)); words Ptr::<()>::new(base_data), 1u8);
    }
    if level_b != u32::MAX {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_de40, crate::forms::actor_base_data::set_calc_level_min(e, crate::word_as(base_data), crate::word_as(level_b as u16)); words base_data, level_b as u16);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x005d_1070, crate::dispatch::forward::tesscriptfunctions_forward_actor_base_data_set_flag_bit(e, crate::word_as(Ptr::<()>::new(base_data)), crate::word_as(1u8)); words Ptr::<()>::new(base_data), 1u8);
    }
    if level_c != u32::MAX {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_de70, crate::forms::actor_base_data::set_calc_level_max(e, crate::word_as(base_data), crate::word_as(level_c as u16)); words base_data, level_c as u16);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x005d_1070, crate::dispatch::forward::tesscriptfunctions_forward_actor_base_data_set_flag_bit(e, crate::word_as(Ptr::<()>::new(base_data)), crate::word_as(1u8)); words Ptr::<()>::new(base_data), 1u8);
    }
    let has_container = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d310,
        crate::cell_refs::script::has_container(e, crate::word_as(actor))
    );
    let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    ))
    .u32();
    if has_container != 0 && changes != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_fe50,
            crate::forms::inventory_stacks::inventory_changes_remove_all_objects_worn(
                e,
                crate::word_as(changes),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_17a0,
            crate::forms::inventory_stacks::collect_leveled_extras(e, crate::word_as(changes))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_1440,
            crate::forms::inventory_stacks::collect_leveled_objects(e, crate::word_as(changes))
        );
        let npc = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                0u32,
                crate::word_as(RTTI_TES_ACTOR_BASE),
                crate::word_as(RTTI_TES_NPC),
                0u32
            )
        );
        let creature = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                0u32,
                crate::word_as(RTTI_TES_ACTOR_BASE),
                crate::word_as(RTTI_TES_CREATURE),
                0u32
            )
        );
        if npc != 0 {
            e.call(
                NPC_INIT_DEFAULT_WORN,
                &args![npc, actor, 1u32, 1u32, 0u32, 1u32],
            );
        } else if creature != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_9e00,
                crate::forms::creature::init_default_worn(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor),
                    crate::word_as(1u32),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if e.vcall(actor, ACTOR_SLOT_218, &args![]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let npc = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                0u32,
                crate::word_as(RTTI_TES_BOUND_OBJECT),
                crate::word_as(RTTI_TES_NPC),
                0u32
            )
        );
        if npc != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3be0, crate::forms::actor_inventory::tesnpc_init_values(e, crate::word_as(npc), crate::word_as(0u32)); registers npc, 0u32);
        }
    }
    true
}

// Typed from 005d11b0
pub fn script_mod_pc_attribute_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([attribute, amount]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    if typed_call!(crate::scripts::FAMILY, 0x005d_1260, crate::scripts::quest_commands::change_attribute(e, attribute as i32); inline)
    {
        let player = e.global::<u32>(PLAYER);
        let current = e
            .vcall(player + PLAYER_ATTRIBUTE_OBJECT, 0, &args![attribute])
            .i32();
        let value = current.wrapping_add(amount as i32);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_a7c0,
            crate::ai::player_character::player_character_set_actor_base_value(
                e,
                crate::word_as(player),
                crate::word_as(attribute),
                crate::word_as(value)
            )
        );
    }
    true
}

// Typed from 005d1260
pub fn change_attribute(_e: &mut Engine, attribute: i32) -> bool {
    (5..0xc).contains(&attribute)
}

// Typed from 005d13e0
pub fn set_player_flags(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second, third]) = parse_params(e, a, [0, 1, 0]) else {
        return false;
    };
    let player: Ptr = Ptr::new(e.global::<u32>(PLAYER));
    if first == 0 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_14d0, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d(e, crate::word_as(player), crate::word_as(0u8)); words player, 0u8);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_1590, crate::scripts::fields::tesscriptfunctions_write_u8_at_66e(e, crate::word_as(player), crate::word_as((second != 0) as u8)); words player, (second != 0) as u8);
        if third == 1 {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_1530, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d_2(e, crate::word_as(player), crate::word_as(1u8)); words player, 1u8);
        }
    } else {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_14d0, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d(e, crate::word_as(player), crate::word_as(1u8)); words player, 1u8);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_1590, crate::scripts::fields::tesscriptfunctions_write_u8_at_66e(e, crate::word_as(player), crate::word_as(1u8)); words player, 1u8);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_1530, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d_2(e, crate::word_as(player), crate::word_as((third == 1) as u8)); words player, (third == 1) as u8);
    }
    true
}

// Typed from 005d15d0
#[allow(clippy::cast_possible_truncation)] // The four local indices fit in u32.
pub fn play_movie(e: &mut Engine, a: ScriptArgs) -> bool {
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let audio_flag = (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
    ) != 0);
    e.with_stack(MOVIE_NAME_BUFFER_SIZE + 16, |e, buffer| {
        let locals = buffer.addr() + MOVIE_NAME_BUFFER_SIZE;

        for (i, value) in [0u32, 1, 1, 1].iter().enumerate() {
            e.mem.set_u32(locals + 4 * i as u32, *value);
        }
        let outs = [buffer.addr(), locals, locals + 4, locals + 8, locals + 12];
        if !parse(e, a, &outs) {
            return false;
        }
        let first = e.mem.u32(locals);
        let second = e.mem.u32(locals + 4);
        let third = e.mem.u32(locals + 8);
        let fourth = e.mem.u32(locals + 12);
        if second != 0 {
            let audio = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3a70, crate::game_update::readers::audio(e));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x005d_1720, crate::dispatch::forward::tesscriptfunctions_forward_audio_mute_type(e, crate::word_as(Ptr::<()>::new(audio)), 0u32, crate::word_as(MOVIE_MUTE_WORD)));
        } else if !audio_flag {
            let audio = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3a70, crate::game_update::readers::audio(e));
            engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_7230, crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 1u8); words audio, 1u32);
        }
        let io_manager = e.global::<u32>(IO_MANAGER);
        engine_core::typed_call!(crate::io_tasks::FAMILY, 0x00c3_e310, crate::io_tasks::fn_00c3e310(e,crate::word_as(io_manager)));
        let player = e.global::<u32>(MOVIE_PLAYER);
        engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ec_2320,
            crate::draw::movie::play(
                e, Ptr::new(player), buffer.addr(), u8::from(first != 0), 0, 0, 0,
                u8::from(fourth != 0), 0, u8::from(second != 0), u8::from(third != 0)
            )
        );
        let io_manager = e.global::<u32>(IO_MANAGER);
        engine_core::typed_call!(crate::io_tasks::FAMILY, 0x00c3_e340, crate::io_tasks::fn_00c3e340(e,crate::word_as(io_manager)));
        if second != 0 {
            let audio = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3a70, crate::game_update::readers::audio(e));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x005d_1740, crate::dispatch::forward::tesscriptfunctions_forward_2(e, crate::word_as(Ptr::<()>::new(audio)), 0u32));
        } else if !audio_flag {
            let audio = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3a70, crate::game_update::readers::audio(e));
            engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_7230, crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 0u8); words audio, 0u32);
        }
        true
    })
}

// Typed from 005d1760
pub fn check_cell_ownership(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([first, mut second]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    if second == 0 {
        let player = e.global::<u32>(PLAYER);
        second = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_2ed0,
        crate::scripts::conditions_p2::script_get_cell_ownership_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(a.result)
        )
    );
    true
}

// Typed from 005d17f0
pub fn check_cell_argument(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, mut second]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    if second == 0 {
        let player = e.global::<u32>(PLAYER);
        second = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
    }
    if first != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6bf0,
            crate::cell_refs::methods::tesobjectcell_invoke_cell_extra_data_list(
                e,
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    true
}

// Typed from 005d1920
pub fn set_base_name(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this_obj = a.this_obj.addr();
    let Some([form]) = parse_params(e, a, [0]) else {
        return false;
    };
    if form == 0 {
        return true;
    }
    if e.vcall(this_obj, IS_ACTOR_SLOT, &args![]).bool() {
        let text = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(form + FORM_STRING_OFFSET)
            )
        );
        let base = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this_obj))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_9100,
            crate::forms::lifecycle::tessoundfile_set_sound_file(
                e,
                crate::word_as(base + ACTOR_BASE_STRING_OFFSET),
                crate::word_as(text)
            )
        );
        let base = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this_obj))
        );
        e.vcall(base, ADD_CHANGE_SLOT, &args![CHANGE_FLAGS_ACTOR_BASE]);
    } else {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this_obj));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == FORM_TYPE_0X16 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this_obj));
            let text = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(form + FORM_STRING_OFFSET)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_9100, crate::forms::lifecycle::tessoundfile_set_sound_file(e, crate::word_as(base + OTHER_BASE_STRING_OFFSET), crate::word_as(text)));
            e.vcall(base, ADD_CHANGE_SLOT, &args![CHANGE_FLAGS_STRING]);
        }
    }
    true
}

// Typed from 005d1b80
pub fn script_play_magic_shader(e: &mut Engine, a: ScriptArgs) -> bool {
    let default_float = e.global::<u32>(FLOAT_ARGUMENT);
    let Some([shader, float_bits]) = parse_params(e, a, [0, default_float]) else {
        return false;
    };
    let mut reference = a.this_obj.addr();
    if reference == 0 {
        reference = e.global::<u32>(PLAYER);
    }
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    let tes = e.global::<u32>(TES_SINGLETON);
    if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 0u8); words tes, cell, 0u32)
    {
        return true;
    }
    if e.vcall(reference, REFERENCE_GET_3D_SLOT, &args![]).u32() == 0 {
        return true;
    }
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(SCOPE_GUARD_CONTEXT), 1u8, crate::word_as(SCRIPT_FUNCTIONS_FILE), crate::word_as(SCRIPT_FUNCTIONS_LINE)); words guard, SCOPE_GUARD_CONTEXT, 1u32, SCRIPT_FUNCTIONS_FILE, SCRIPT_FUNCTIONS_LINE);
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(MAGIC_SHADER_HIT_EFFECT_SIZE)));
        let effect = if block != 0 {
            engine_core::typed_call!(crate::magic::FAMILY, 0x0081_f580, crate::magic::shader_hit_effect::fn_0081f580(e, crate::word_as(block), crate::word_as(reference), crate::word_as(shader), crate::word_as(f32::from_bits(float_bits)))).addr()
        } else {
            0
        };
        if e.vcall(effect, HIT_EFFECT_INITIALISE_SLOT, &args![]).bool() {
            let lists = PROCESS_LISTS;
            engine_core::typed_call!(crate::ai::FAMILY, 0x0097_3fd0, crate::ai::process_lists::add_temp_effect(e, crate::word_as(lists), crate::word_as(effect)));
            echo_reference_name(
                e,
                reference,
                MSG_SHADER_APPLIED_NAMED,
                MSG_SHADER_APPLIED_REFERENCE,
            );
        } else {
            if effect != 0 {
                e.vcall(effect, HIT_EFFECT_DESTRUCTOR_SLOT, &args![1u32]);
            }
            echo_reference_name(
                e,
                reference,
                MSG_SHADER_FAILED_NAMED,
                MSG_SHADER_FAILED_REFERENCE,
            );
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
    true
}

// Typed from 005d1dc0
pub fn script_play_magic_effect(e: &mut Engine, a: ScriptArgs) -> bool {
    let default_float = e.global::<u32>(FLOAT_ARGUMENT);
    let Some([setting, float_bits]) = parse_params(e, a, [0, default_float]) else {
        return false;
    };
    let mut reference = a.this_obj.addr();
    if reference == 0 {
        reference = e.global::<u32>(PLAYER);
    }
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    let tes = e.global::<u32>(TES_SINGLETON);
    if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 0u8); words tes, cell, 0u32)
    {
        return true;
    }
    if e.vcall(reference, REFERENCE_GET_3D_SLOT, &args![]).u32() == 0 {
        let rotation = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(reference))
        );
        let rotation_z = e.mem.f32(rotation + 8);
        let position = e
            .vcall(reference, REFERENCE_GET_POSITION_SLOT, &args![])
            .u32();
        let position_words = [
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        ];
        let first = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005b_9e80,
            crate::dispatch::forward::tesscriptfunctions_forward(e, crate::word_as(-rotation_z))
        );
        let second = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005c_53d0,
            crate::dispatch::forward::tesscriptfunctions_forward_ring_y(
                e,
                crate::word_as(-rotation_z)
            )
        );
        let direction_words = e.with_stack(12, |e, vector| {
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, vector, -second, first, 0.0f32)
            );
            [
                e.mem.u32(vector.addr()),
                e.mem.u32(vector.addr() + 4),
                e.mem.u32(vector.addr() + 8),
            ]
        });
        let model = e
            .vcall(
                setting + EFFECT_MODEL_STRING_OFFSET,
                MODEL_PATH_SLOT,
                &args![],
            )
            .u32();
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        let effect = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_90b0,
            crate::magic::effect_updates::create_particle(
                e,
                crate::word_as(cell),
                crate::word_as(1.0f32),
                crate::word_as(model),
                crate::word_as(direction_words[0]),
                crate::word_as(direction_words[1]),
                crate::word_as(direction_words[2]),
                crate::word_as(position_words[0]),
                crate::word_as(position_words[1]),
                crate::word_as(position_words[2]),
                crate::word_as(1.0f32),
                crate::word_as(PARTICLE_EFFECT_FLAGS),
                crate::word_as(0u32)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_9920,
            crate::magic::temp_effects::bs_temp_effect_particle_play_sequence(
                e,
                crate::word_as(effect),
                crate::word_as(SPECIAL_IDLE_HIT_EFFECT_NAME)
            )
        );
        echo_reference_name(
            e,
            reference,
            MSG_VISUAL_APPLIED_NAMED,
            MSG_VISUAL_APPLIED_REFERENCE,
        );
        return true;
    }
    let mut effect = 0;
    if setting != 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(
                e,
                crate::word_as(setting + EFFECT_MODEL_STRING_OFFSET)
            )
        ) != 0
    {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(MAGIC_MODEL_HIT_EFFECT_SIZE))
        );
        if block != 0 {
            let model = e
                .vcall(
                    setting + EFFECT_MODEL_STRING_OFFSET,
                    MODEL_PATH_SLOT,
                    &args![],
                )
                .u32();
            effect = e
                .call(
                    MAGIC_MODEL_HIT_EFFECT_CONSTRUCT,
                    &args![block, reference, model, f32::from_bits(float_bits)],
                )
                .u32();
        }
    }
    if effect != 0 && e.vcall(effect, HIT_EFFECT_INITIALISE_SLOT, &args![]).bool() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_3fd0,
            crate::ai::process_lists::add_temp_effect(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(effect)
            )
        );
        echo_reference_name(
            e,
            reference,
            MSG_VISUAL_APPLIED_NAMED,
            MSG_VISUAL_APPLIED_REFERENCE,
        );
    } else {
        if effect != 0 {
            e.vcall(effect, HIT_EFFECT_DESTRUCTOR_SLOT, &args![1u32]);
        }
        echo_reference_name(
            e,
            reference,
            MSG_VISUAL_FAILED_NAMED,
            MSG_VISUAL_FAILED_REFERENCE,
        );
    }
    true
}

// Typed from 005d2130
pub fn script_stop_magic_shader(e: &mut Engine, a: ScriptArgs) -> bool {
    let default_float = e.global::<u32>(FLOAT_ARGUMENT);
    let Some([shader, _float_bits]) = parse_params(e, a, [0, default_float]) else {
        return false;
    };
    let mut reference = a.this_obj.addr();
    if reference == 0 {
        reference = e.global::<u32>(PLAYER);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_4a50,
        crate::ai::process_lists::processlists_finish_magic_shader_hit_effect(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(reference),
            crate::word_as(shader)
        )
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
    ) != 0
    {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
        );
        console_print(e, &args![MSG_SHADER_REMOVED_NAMED, name]);
    } else {
        console_print(e, &args![MSG_SHADER_REMOVED_REFERENCE]);
    }
    true
}

// Typed from 005d3b20
pub fn script_add_achievement(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([achievement]) = parse_params(e, a, [0]) else {
        return false;
    };
    if e.global::<u8>(AWARDS_DISABLED) == 0 || jip_earns_achievement(e) {
        let awards = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00af_22d0,
            crate::dispatch::platform::awards(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00af_2420,
            crate::dispatch::platform::unlock(e, awards, crate::word_as(achievement))
        );
    }
    true
}

// Typed from 005d4cc0
pub fn update_base_form(e: &mut Engine, a: ScriptArgs) -> bool {
    let value = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        parse(e, a, &[slot.addr()]);
        e.mem.u32(slot.addr())
    });
    if !a.this_obj.is_null() {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        ) as u32
            == FORM_TYPE_CHECKED
        {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004ff0e0,
                crate::forms::forms_016::fn_004ff0e0(
                    e,
                    crate::word_as(form),
                    crate::word_as(value)
                )
            );
        }
    }
    true
}

// Typed from 005d4d90
pub fn script_add_perk_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([perk, flag]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    let flag = (flag != 0) as u32;
    let actor = a.this_obj.addr();
    if perk != 0 && e.vcall(actor, REFR_IS_ACTOR_SLOT, &args![]).bool() {
        let rank = e
            .vcall(actor, ACTOR_GET_PERK_RANK_SLOT, &args![perk, flag])
            .u8() as u32;
        let highest = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_4ee0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_3a(e, crate::word_as(perk))
        ) as u32;
        if highest > rank {
            e.vcall(
                actor,
                ACTOR_SET_PERK_RANK_SLOT,
                &args![perk, rank + 1, flag],
            );
            if echo_enabled(e) {
                let reference_name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                );

                let perk_name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(perk + 0x18)
                    )
                );
                console_print(
                    e,
                    &args![MSG_ADDED_PERK, perk_name, reference_name, rank + 1],
                );
            }
            e.mem.set_f64(a.result.addr(), f64::from(rank + 1));
        } else {
            e.mem.set_f64(a.result.addr(), f64::from(rank));
        }
    }
    true
}

// Typed from 005d5020
pub fn script_send_sherlock_debug_page(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x800, |e, buffer| {
        let buffer = buffer.addr();
        e.mem.set_u32(buffer, 0);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(buffer + 4), 0u32, 0x7fcu32)
        );
        if parse(e, a, &[buffer]) {
            let visible = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_2fc0,
                crate::interface::interface_cpp::interface_is_debug_text_visible(e)
            );
            let has_name = e.mem.u32(buffer) != 0;
            if !visible && !has_name {
                console_print(e, &args![MSG_DEBUG_PAGE_NAME_REQUIRED]);
            } else {
                let visible = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_2fc0,
                    crate::interface::interface_cpp::interface_is_debug_text_visible(e)
                );
                let page_name = if visible && !has_name {
                    let table = engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005b_a8d0,
                        crate::scripts::methods::tesscriptfunctions_read_global(e)
                    );
                    engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_5120,
                        crate::scripts::methods::tesscriptfunctions_get_offset_2(
                            e,
                            crate::word_as(table)
                        )
                    )
                } else {
                    buffer
                };
                let reference = if a.this_obj.is_null() {
                    e.global::<u32>(WORLD_PLAYER)
                } else {
                    a.this_obj.addr()
                };
                let table = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_a8d0,
                    crate::scripts::methods::tesscriptfunctions_read_global(e)
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0080_2a00,
                    crate::dispatch::lifecycle::object_get(
                        e,
                        crate::word_as(table),
                        crate::word_as(page_name),
                        crate::word_as(reference)
                    )
                );
            }
        }
    });
    true
}

// Typed from 005d5230
pub fn script_add_note_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([note]) = parse_params(e, a, [0]) else {
        return false;
    };
    if note != 0 {
        let tls = e.tls();
        let echo = e.mem.u8(tls + WORLD_TLS_ECHO) as u32;
        let player = player(e);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_6a70, crate::ai::playercharacter_p3::player_character_add_note(e, crate::word_as(player), crate::word_as(note), crate::word_as(echo)); words player, note, echo);
    }
    true
}

// Typed from 005d5780
pub fn script_set_combat_action_cost_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x208, |e, block| {
        let buffer = block.addr();
        let value_cell = buffer + 0x204;
        e.mem.set_f32(value_cell, 0.0);
        if !parse(e, a, &[buffer, value_cell]) {
            return false;
        }
        let value = e.mem.f32(value_cell);
        let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_abd0,
            crate::ai::combat_behavior::combataction_test_compare_text(
                e,
                crate::word_as(buffer),
                crate::word_as(value)
            )
        ))
        .bool();
        if echo_enabled(e) {
            if found {
                console_print(e, &args![MSG_NAME_VALUE, buffer, f64::from(value)]);
            } else {
                console_print(e, &args![MSG_NOT_FOUND, buffer]);
            }
        }
        true
    })
}

// Typed from 005d5850
#[allow(clippy::cast_possible_truncation)] // Combat text size is stored as f32.
pub fn script_toggle_combat_debug_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x204, |e, block| {
        let buffer = block.addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_46f0, crate::dispatch::forward::effectitem_forward_2(e, crate::word_as(buffer), crate::word_as(WORLD_EMPTY_STRING)));
        if !parse(e, a, &[buffer]) {
            return false;
        }
        if engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(buffer))) == 0 {
            let mut any_on = false;
            for global in COMBAT_DEBUG_READ_ORDER {
                if global_flag(e, global) {
                    any_on = true;
                    break;
                }
            }
            for global in COMBAT_DEBUG_WRITE_ORDER {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(global), crate::word_as(!any_on as u32)); words global, !any_on as u32);
            }
            if echo_enabled(e) {
                let state = if any_on { TEXT_OFF } else { TEXT_ON };
                console_print(e, &args![MSG_ALL_COMBAT_DEBUGGING, state]);
            }
            return true;
        }
        for (names, option) in &COMBAT_OPTIONS {
            let mut matched = false;
            for name in *names {
                if e.call(STRING_COMPARE_NO_CASE, &args![buffer, *name]).u32() == 0 {
                    matched = true;
                    break;
                }
            }
            if !matched {
                continue;
            }
            match option {
                CombatOption::Toggle { global, message } => {
                    toggle_combat_flag(e, *global, *message);
                }
                CombatOption::Colour => {
                    let flag = global_flag(e, COMBAT_TEXT_COLOUR_GLOBAL);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(COMBAT_TEXT_COLOUR_GLOBAL), crate::word_as(!flag as u32)); words COMBAT_TEXT_COLOUR_GLOBAL, !flag as u32);
                    if echo_enabled(e) {
                        let text = if global_flag(e, COMBAT_TEXT_COLOUR_GLOBAL) {
                            TEXT_DARK
                        } else {
                            TEXT_LIGHT
                        };
                        console_print(e, &args![MSG_COMBAT_TEXT_COLOUR, text]);
                    }
                }
                CombatOption::Size => {
                    let value_address = e
                        .call(GLOBAL_FLOAT_ADDRESS, &args![COMBAT_TEXT_SIZE_GLOBAL])
                        .u32();
                    let step = e.global::<f64>(COMBAT_TEXT_SIZE_STEP);
                    let smaller = (f64::from(e.mem.f32(value_address)) - step) as f32;
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_d780, crate::cell_refs::lifecycle::teswater_query_setting_store_float(e, crate::word_as(COMBAT_TEXT_SIZE_GLOBAL), crate::word_as(smaller)));
                    let value_address = e
                        .call(GLOBAL_FLOAT_ADDRESS, &args![COMBAT_TEXT_SIZE_GLOBAL])
                        .u32();
                    let minimum = e.global::<f64>(COMBAT_TEXT_SIZE_MINIMUM);
                    if f64::from(e.mem.f32(value_address)) <= minimum {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_d780, crate::cell_refs::lifecycle::teswater_query_setting_store_float(e, crate::word_as(COMBAT_TEXT_SIZE_GLOBAL), 1.0f32));
                    }
                    if echo_enabled(e) {
                        let value_address = e
                            .call(GLOBAL_FLOAT_ADDRESS, &args![COMBAT_TEXT_SIZE_GLOBAL])
                            .u32();
                        let value = e.mem.f32(value_address);
                        console_print(e, &args![MSG_COMBAT_TEXT_SIZE, f64::from(value)]);
                    }
                }
            }
            return true;
        }
        if echo_enabled(e) {
            console_print(e, &args![MSG_UNKNOWN_OPTION, buffer]);
        }
        true
    })
}

// Typed from 005d67f0
pub fn script_force_combat_group_strategy_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x204, |e, block| {
        let buffer = block.addr();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_46f0,
            crate::dispatch::forward::effectitem_forward_2(
                e,
                crate::word_as(buffer),
                crate::word_as(WORLD_EMPTY_STRING)
            )
        );
        if !parse(e, a, &[buffer]) {
            return false;
        }
        let this_obj = a.this_obj.addr();
        if !e.vcall(this_obj, REFR_IS_ACTOR_SLOT, &args![]).bool() {
            let name = reference_name(e, this_obj);
            console_print(e, &args![MSG_NOT_AN_ACTOR, name]);
            return true;
        }
        let controller = e
            .vcall(this_obj, ACTOR_GET_COMBAT_CONTROLLER_SLOT, &args![])
            .u32();
        if controller == 0 {
            let name = reference_name(e, this_obj);
            console_print(e, &args![MSG_NOT_IN_COMBAT, name]);
            return true;
        }
        let group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_b070,
            crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_0890,
            crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(group))
        ) < 2
        {
            console_print(e, &args![MSG_ONE_MEMBER]);
            return true;
        }
        if engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(buffer))
        ) == 0
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_62e0,
                crate::ai::combat_groups::combatgroup_update_game_time_now(
                    e,
                    crate::word_as(group),
                    crate::word_as(0u32)
                )
            );
            if echo_enabled(e) {
                console_print(e, &args![MSG_STRATEGY_CLEARED]);
            }
            return true;
        }
        let strategy = engine_core::typed_call!(crate::ai::FAMILY, 0x0099_0250, crate::ai::combat_group_strategy::combat_group_strategy_get_combat_group_strategy_by_name(e, crate::word_as(buffer))).addr();
        if strategy != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_62e0,
                crate::ai::combat_groups::combatgroup_update_game_time_now(
                    e,
                    crate::word_as(group),
                    crate::word_as(strategy)
                )
            );
            if echo_enabled(e) {
                let name = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0098_fdd0,
                    crate::ai::actor_state::get_stride(e, crate::word_as(strategy))
                ))
                .u32();
                console_print(e, &args![MSG_STRATEGY_SET, name]);
            }
        } else if echo_enabled(e) {
            console_print(e, &args![MSG_UNKNOWN_STRATEGY, buffer]);
        }
        true
    })
}

// Typed from 005d6a60
pub fn set_processing_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    if !e
        .vcall(a.this_obj.addr(), REFR_IS_ACTOR_SLOT, &args![])
        .bool()
    {
        return true;
    }
    let Some([value]) = parse_params(e, a, [0]) else {
        return false;
    };
    let actor = actor_of(e, a.this_obj.addr());
    if actor != 0 {
        e.mem
            .set_u8(actor + ACTOR_PROCESSING_FLAG, (value != 0) as u8);
        if echo_enabled(e) {
            let state = if e.mem.u8(actor + ACTOR_PROCESSING_FLAG) != 0 {
                TEXT_ON
            } else {
                TEXT_OFF
            };
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            console_print(e, &args![MSG_PROCESSING_IS, name, state]);
        }
    }
    true
}

// Typed from 005d6b60
pub fn script_push_actor_away_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([actor, strength]) = parse_params(e, a, [0, 0]) else {
        return false;
    };
    if !e.vcall(actor, REFR_IS_ACTOR_SLOT, &args![]).bool() {
        if !a.script_obj.is_null() {
            let script_name = e.vcall(a.script_obj.addr(), NAME_SLOT, &args![]).u32();
            e.call(QUEST_LOG_STUB, &args![MSG_PUSH_NON_ACTOR, script_name]);
        }
        return true;
    }
    let inside_actor = if actor == 0 { 0 } else { actor + 0xa4 };
    let speed = e
        .call(GET_KNOCKBACK_SPEED, &args![inside_actor, strength])
        .f32();
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if process != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        let player_pointer = e.global::<u32>(WORLD_PLAYER);
        if a.this_obj.addr() == player_pointer {
            let player_process = typed_call!(
                leaf::FAMILY,
                0x008d_8520,
                leaf::word_at_68(e, player_pointer)
            );
            let list = e
                .vcall(player_process, PROCESS_GET_LIST_SLOT, &args![])
                .u32();
            let count = if list != 0 {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
            } else {
                0
            };

            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_5950,
                crate::forms::challenge::count_event(
                    e,
                    crate::word_as(3u32),
                    crate::word_as(1u32),
                    crate::word_as(form),
                    crate::word_as(count),
                    crate::word_as(0xffffu32),
                    crate::word_as(2u32),
                    crate::word_as(0u32)
                )
            );
        }

        let vector = e
            .vcall(a.this_obj.addr(), REFR_GET_VECTOR_SLOT, &args![])
            .u32();
        let (x, y, z) = (
            e.mem.u32(vector),
            e.mem.u32(vector + 4),
            e.mem.u32(vector + 8),
        );
        e.vcall(process, PROCESS_SLOT_418, &args![actor, x, y, z, speed]);
    }
    true
}

// Typed from 005d6d40
pub fn script_show_inventory_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this_obj = a.this_obj.addr();
    let actor = if e.vcall(this_obj, REFR_IS_ACTOR_SLOT, &args![]).bool() {
        this_obj
    } else {
        0
    };
    let count = engine_core::typed_call!(crate::forms::FAMILY, 0x0057_5590, crate::forms::unplaced_a_005::inventory::ref_visible_stack_count_minus_one(e, crate::word_as(this_obj), crate::word_as(0u32), crate::word_as(1u32)); words this_obj, 0u32, 1u32);
    if count <= 0 {
        return true;
    }
    let name = reference_name(e, this_obj);
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_obj));
    console_print(e, &args![MSG_HAS_ITEMS, name, id, count]);
    for index in 0..count as u32 {
        let item = engine_core::typed_call!(crate::forms::FAMILY, 0x0057_54a0, crate::forms::unplaced_a_005::inventory::ref_get_inventory_stack(e, crate::word_as(this_obj), crate::word_as(index), crate::word_as(0u32)); words this_obj, index, 0u32);
        if item != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) != 0 {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
            if form_type == FORM_TYPE_WITH_EQUIP_TEXT {
                let cannot_equip = if actor != 0
                    && !engine_core::typed_call!(crate::ai::FAMILY, 0x008b_c9d0, crate::ai::actor_p6b::can_be_commanded(e, crate::word_as(actor), crate::word_as(form), 1u8); words actor, form, 1u32)
                {
                    TEXT_CANNOT_EQUIP
                } else {
                    WORLD_EMPTY_STRING
                };
                let worn = worn_text(e, item);
                let name = form_name(e, form);
                let percent = e
                    .call(WORLD_ITEM_CHANGE_GET_ITEM_HEALTH, &args![item, 1u32])
                    .f32();
                let health = e
                    .call(WORLD_ITEM_CHANGE_GET_ITEM_HEALTH, &args![item, 0u32])
                    .f32();
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                console_print(
                    e,
                    &args![
                        MSG_ITEM_WITH_EQUIP,
                        number,
                        name,
                        id,
                        f64::from(health),
                        f64::from(percent),
                        worn,
                        cannot_equip
                    ],
                );
            } else if form_type == FORM_TYPE_WITH_HEALTH {
                let worn = worn_text(e, item);
                let name = form_name(e, form);
                let percent = e
                    .call(WORLD_ITEM_CHANGE_GET_ITEM_HEALTH, &args![item, 1u32])
                    .f32();
                let health = e
                    .call(WORLD_ITEM_CHANGE_GET_ITEM_HEALTH, &args![item, 0u32])
                    .f32();
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                console_print(
                    e,
                    &args![
                        MSG_ITEM_WITH_HEALTH,
                        number,
                        name,
                        id,
                        f64::from(health),
                        f64::from(percent),
                        worn
                    ],
                );
            } else {
                let worn = worn_text(e, item);
                let name = form_name(e, form);
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                console_print(e, &args![MSG_ITEM_PLAIN, number, name, id, worn]);
            }
            show_biped_model_list(e, form);
        }
        if item != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
    }
    true
}

// Typed from 005d7150
pub fn show_character_creation(e: &mut Engine, a: ScriptArgs) -> bool {
    open_chargen_with_two_modes(e, a, 0)
}

// Typed from 005d71f0
pub fn show_character_creation_alternate(e: &mut Engine, a: ScriptArgs) -> bool {
    open_chargen_with_two_modes(e, a, 1)
}

// Typed from 005d74d0
pub fn report_argument_error(e: &mut Engine, _args: ScriptArgs) -> bool {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    true
}

// Typed from 005d7610
pub fn script_toggle_decal_debug(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([option]) = parse_params(e, a, [u32::MAX]) else {
        return false;
    };
    match option {
        0 => toggle_decal_debug_bit(e, 0x1, 0x0103_cdc4, 0x0103_cdf0),
        1 => toggle_decal_debug_bit(e, 0x2, 0x0103_cd80, 0x0103_cda0),
        2 => toggle_decal_debug_bit(e, 0x4, 0x0103_cd28, 0x0103_cd54),
        3 => toggle_decal_debug_bit(e, 0x8, 0x0103_ccf0, 0x0103_cd0c),
        4 => toggle_decal_debug_bit(e, 0x10, 0x0103_ccbc, 0x0103_ccd4),
        5 => {
            let flags = e.global::<u32>(DECAL_DEBUG_FLAGS);
            if flags & 0x20 != 0 {
                e.set_global(DECAL_DEBUG_FLAGS, flags & !0x20);
                e.set_global(DECAL_WIREFRAME_BYTE, 0u8);
                console_print(e, &args![0x0103_cca0u32]);
            } else {
                e.set_global(DECAL_DEBUG_FLAGS, flags | 0x20);
                e.set_global(DECAL_WIREFRAME_BYTE, 1u8);
                console_print(e, &args![0x0103_cc84u32]);
            }
        }
        _ => {}
    }
    true
}

// Typed from 005d7850
pub fn script_toggle_decal_rendering(e: &mut Engine, _args: ScriptArgs) -> bool {
    let owner = e.global::<u32>(DECAL_OWNER);
    let world_object = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2190,
        crate::forms::methods::get_offset_5(e, crate::word_as(owner))
    )
    .addr();
    let on = (engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_f840,
        crate::main_unit::unit::fn_0086f840(e, crate::word_as(world_object))
    ) != 0);
    let (message, value) = if on {
        (MSG_DECAL_RENDERING_OFF, 0u32)
    } else {
        (MSG_DECAL_RENDERING_ON, 1u32)
    };
    console_print(e, &args![message]);
    let owner = e.global::<u32>(DECAL_OWNER);
    let world_object = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2190,
        crate::forms::methods::get_offset_5(e, crate::word_as(owner))
    )
    .addr();
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_b4c0, crate::scripts::fields::tesscriptfunctions_write_u8_at_16c(e, crate::word_as(world_object), crate::word_as(value)); words world_object, value);
    true
}

// Typed from 005d7a30
pub fn set_actor_options(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([v0, v1, v2, v3, v4, v5, v6, v7, v8]) =
        parse_params(e, a, [0, 0, 0, 0, 1, 1, 0, 0, 0])
    else {
        return false;
    };
    let this_obj = a.this_obj.addr();
    if e.vcall(this_obj, REFR_IS_ACTOR_SLOT, &args![]).bool() {
        e.vcall(this_obj, WORLD_ACTOR_SLOT_434, &args![0u32]);
        engine_core::typed_call!(crate::ai::FAMILY, 0x008b_bf40, crate::ai::actor_p6::start_use_weapon_package(e, crate::word_as(this_obj), crate::word_as(v0), crate::word_as(v1), crate::word_as(v2), crate::word_as(v3), crate::word_as(v8), crate::word_as((v4 != 0) as u32), crate::word_as((v5 != 0) as u32), crate::word_as((v6 != 0) as u32), crate::word_as((v7 != 0) as u32)); words this_obj, v0, v1, v2, v3, v8, (v4 != 0) as u32, (v5 != 0) as u32, (v6 != 0) as u32, (v7 != 0) as u32);
    }
    true
}

// Typed from 005d7c20
pub fn set_quest_objective(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest, index, flag]) = parse_params(e, a, [0, 0, 0]) else {
        return false;
    };
    if quest == 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        let name = e.vcall(quest, QUEST_NAME_SLOT, &args![]).u32();
        e.call(QUEST_LOG_STUB, &args![MSG_QUEST_MISSING, name, id]);
        return true;
    }
    let objective = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0060_c8e0,
        crate::scripts::quest::fn_0060c8e0(e, crate::word_as(quest), crate::word_as(index))
    );
    if objective == 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        let name = e.vcall(quest, QUEST_NAME_SLOT, &args![]).u32();
        e.call(
            QUEST_LOG_STUB,
            &args![MSG_OBJECTIVE_MISSING, index, name, id],
        );
        return true;
    }
    if !engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_e400,
        crate::scripts::conditions::fn_0059e400(e, crate::word_as(quest))
    ) {
        if flag == 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_c5d0,
                crate::forms::operations::player_character_update_quest_test(
                    e,
                    crate::word_as(objective),
                    0u32
                )
            );
        } else if !engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_5dc0,
            crate::scripts::conditions_p2b::fn_005a5dc0(e, crate::word_as(objective))
        ) {
            let odd = e.call(OBJECTIVE_BIT_0, &args![objective]).bool();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_c5d0,
                crate::forms::operations::player_character_update_quest_test(
                    e,
                    crate::word_as(objective),
                    crate::word_as(odd as u32 + 2)
                )
            );
        }
    }
    true
}

// Typed from 005d8550
pub fn rotating_entry(_e: &mut Engine, index: u32) -> u32 {
    TABLE_AT_1203258 + (index % 10) * 0x10
}

// Typed from 005d8930
pub fn reset_dialogue_flags(e: &mut Engine) -> bool {
    e.with_stack(8, |e, functor| {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_8af0,
            crate::scripts::operations::tesscriptfunctions_construct(e, crate::word_as(functor))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_bbc0,
            crate::ai::process_lists::visit_level(
                e,
                crate::word_as(UTILITY_PROCESS_LISTS),
                crate::word_as(functor)
            )
        );
    });
    let player_object = player(e).addr();
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0095_3ce0,
        crate::game_update::player_steps::reset_greet(e, crate::word_as(player_object))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0061_a2d0,
        crate::forms::record_values::tes_topic_get_topic(e, 6, 0xc)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0061_a2d0,
        crate::forms::record_values::tes_topic_get_topic(e, 1, 0)
    );
    let owner = e.global::<u32>(LIST_OWNER);
    let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0046_12e0,
        engine_core::typed::shared::address_plus_108(e, crate::word_as(owner))
    ))
    .u32();
    while node != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let topic = e.mem.u32(data);
        if topic != 0 {
            let mut inner = {
                let parameters = args![topic];
                e.inline_helper().call(0x005d_8a70, &parameters).u32()
            };
            while inner != 0 {
                let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, inner));
                let item = e.mem.u32(data);
                if item != 0 {
                    let array = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(item))
                    );
                    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
                    for index in 0..count {
                        let slot = typed_call!(
                            leaf::FAMILY,
                            0x0087_7a30,
                            leaf::array_element(e, array, index)
                        );
                        let element = e.mem.u32(slot);
                        if element != 0 {
                            engine_core::typed_call!(crate::forms::FAMILY, 0x0061_f280, crate::forms::unplaced_a_006::topic_info_clear_said_once(e, crate::word_as(element)); registers element);
                        }
                    }
                }
                inner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, inner));
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_4290,
        crate::interface::framed::dialog_menu_debug_reset_said_once_flags(e)
    );
    true
}

// Typed from 005d9bc0
#[allow(clippy::cast_possible_truncation)] // The blend fraction is stored as f32.
pub fn blend_face(e: &mut Engine, actor: Ptr, source: Ptr, percent: i32) {
    if actor.is_null() || source.is_null() {
        return;
    }
    let fraction = (percent as f64 / e.global::<f64>(HUNDRED)) as f32;
    let source_npc = cast_to_npc(e, source);
    let actor_npc = cast_to_npc(e, actor);
    let blocks_a = e.mem.alloc(0x80);
    let blocks_b = e.mem.alloc(0x80);
    let list = e.mem.alloc(0x14);
    for blocks in [blocks_a, blocks_b] {
        e.call(
            UTILITY_VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                blocks,
                0x20u32,
                4u32,
                COORD_BLOCK_CONSTRUCT,
                COORD_BLOCK_DESTRUCT
            ],
        );
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0560,
        crate::scripts::operations::tesscriptfunctions_construct_8(e, crate::word_as(list))
    );
    let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(source_npc))
    ))
    .u32();
    let race = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(source_npc))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_3280,
        crate::forms::component_queries::bs_simple_array_update_get_form_type(
            e,
            crate::word_as(race),
            crate::word_as(sex),
            crate::word_as(list)
        )
    );
    let mut chosen = 0;
    let first = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, 0u32)
    );
    if e.mem.u32(first) != 0 {
        let first = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, 0u32)
        );
        chosen = e.mem.u32(first);
    }
    let old = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_9f90,
        crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(actor_npc))
    );
    if old != 0 {
        e.inline_helper()
            .call(0x005d_9ff0, &engine_core::args![Ptr::<()>::new(old), 3u32]);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9f70,
            crate::scripts::fields::tesscriptfunctions_write_u32_at_1b4(
                e,
                crate::word_as(actor_npc),
                0u32
            )
        );
    }
    let actor_coords = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(actor_npc)
        )
    )
    .addr();
    let source_coords = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(source_npc)
        )
    )
    .addr();
    let chosen_coords = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(chosen)
        )
    )
    .addr();
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2e00, crate::facegen::coords::difference(e, crate::word_as(chosen_coords), crate::word_as(source_coords), crate::word_as(blocks_b), 0u8); words chosen_coords, source_coords, blocks_b, 0u32);
    let scale = f32::from_bits(x87_store32(typed_call!(
        crate::facegen::FAMILY,
        0x0065_2440,
        crate::facegen::coords::control_value(e, actor_coords, 0, 0)
    )));
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_21f0,
        crate::facegen::coords::init_coordinates(e, crate::word_as(blocks_a))
    );
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_3000, crate::facegen::coords::scale_coordinates(e, crate::word_as(fraction), crate::word_as(blocks_b), 1u8); words fraction, blocks_b, 1u32);
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2af0, crate::facegen::coords::sum_coordinates(e, crate::word_as(actor_coords), crate::word_as(blocks_b), crate::word_as(blocks_a), 1u8, 0.0f32); words actor_coords, blocks_b, blocks_a, 1u32, 0.0f32);
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2470,
        crate::facegen::coords::set_control(
            e,
            crate::word_as(blocks_a),
            0u32,
            0u32,
            crate::word_as(scale)
        )
    );
    let raw = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x84u32)
    )
    .addr();
    let copy = if raw == 0 {
        0
    } else {
        e.mem.set_u32(raw, 4);
        e.call(
            UTILITY_VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                raw + 4,
                0x20u32,
                4u32,
                COORD_BLOCK_CONSTRUCT,
                COORD_BLOCK_DESTRUCT
            ],
        );
        raw + 4
    };
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_21f0,
        crate::facegen::coords::init_coordinates(e, crate::word_as(copy))
    );
    let race_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(actor_npc))
    );
    let destination = e
        .call(
            0x005d_9fb0,
            &engine_core::args![Ptr::<()>::new(race_data), 0u32],
        )
        .u32();
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2e00, crate::facegen::coords::difference(e, crate::word_as(destination), crate::word_as(blocks_a), crate::word_as(copy), 0u8); words destination, blocks_a, copy, 0u32);
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_29a0, crate::facegen::coords::copy_coordinates(e, crate::word_as(actor_coords), crate::word_as(copy), 0u8, 1u8); words actor_coords, copy, 0u32, 1u32);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_9f70,
        crate::scripts::fields::tesscriptfunctions_write_u32_at_1b4(
            e,
            crate::word_as(actor_npc),
            crate::word_as(copy)
        )
    );
    e.vcall(actor_npc.addr(), FORM_SLOT_48, &args![0x800u32]);
    if e.vcall(actor.addr(), REFERENCE_SLOT_1D0, &args![]).u32() != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_3fa0,
            crate::ai::character::reset_3d(e, crate::word_as(actor))
        );
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0590,
        crate::scripts::operations::bs_simple_array_destruct_3(e, crate::word_as(list))
    );
    for blocks in [blocks_b, blocks_a] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(blocks),
                0x20u32,
                crate::word_as(4u32),
                crate::word_as(COORD_BLOCK_DESTRUCT)
            )
        );
    }
    e.mem.free(list);
    e.mem.free(blocks_b);
    e.mem.free(blocks_a);
}

// Typed from 005db870
pub fn place_pick_marker(e: &mut Engine, args: ScriptArgs) -> bool {
    e.with_stack(0x1a0, |e, frame| {
        let ebp = frame.addr() + 0x1a0;
        let at = |offset: u32| ebp - offset;
        e.mem.set_u32(at(0x18), 0);
        if !args.parse(e, &[at(0x18)]) {
            return false;
        }
        let this = args.this_obj.addr();
        if this == 0 || !e.vcall(this, 0x100, &[]).bool() {
            return true;
        }
        let kind = e.vcall(this, 0x1d0, &[]).u32();
        e.mem.set_u32(at(0x1c), kind);
        let position = e.vcall(this, 0x1f4, &[]).u32();
        crate::dispatch::copy_words(e,position,at(0x28),3);
        let location = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0830, crate::extra_data::objects::angles_of(e, crate::word_as(this)));
        let height = x87_quiet_bits(e.mem.u32(location + 8));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x34), 0u32, 0u32, height)
        );
        e.mem.set_u8(at(0x35), 0);
        e.mem.set_u32(at(0x3c), 0x0802_2802);
        let layers = e.mem.u32(at(0x3c));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_2870, crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(e, 0x27u32, crate::word_as(layers), 0u32));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3c20, crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(at(0xf0))));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x008c_71b0, crate::dispatch::refs::store_word(e, crate::word_as(at(0xf4)), 0u32));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_39f0, crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(at(0xf4)), 0x27u32));
        let id = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_be10, crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e));
        engine_core::typed_call!(crate::scripts::FAMILY, 0x0059_ce80, crate::scripts::conditions::fn_0059ce80(e, crate::word_as(at(0xf4)), crate::word_as(id)));
        let flags = e.mem.u32(at(0xf4));
        typed_call!(crate::cell_refs::FAMILY, 0x004a_3f70, crate::cell_refs::reference_lifecycle::initialize_frame_bytes(e, Ptr::new(at(0xf0)), flags));
        crate::dispatch::copy_words(e,at(0x28),at(0x100),3);
        let up = x87_add(
            x87_load32(e.mem.u32(at(0xf8))),
            e.global::<f64>(N045_HEIGHT_UP),
        );
        e.mem.set_u32(at(0xf8), x87_store32(up));
        crate::dispatch::copy_words(e,at(0x28),at(0x10c),3);
        let down = x87_sub(
            x87_load32(e.mem.u32(at(0x104))),
            e.global::<f64>(N045_HEIGHT_DOWN),
        );
        e.mem.set_u32(at(0x104), x87_store32(down));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3da0, crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(at(0xf0)), crate::word_as(at(0x100))));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3eb0, crate::cell_refs::decal_picks::fn_004a3eb0(e, crate::word_as(at(0xf0)), crate::word_as(at(0x10c))));
        let tes = e.global::<u32>(N045_TES);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8420, crate::cell_refs::tes_p2::tes_pick(e, crate::word_as(tes), crate::word_as(at(0xf0))));
        let result = e
            .call(N045_PICK_RESULT_OBJECT, &args![at(0xc0), at(0x10d)])
            .u32();
        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_09f0, crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))) {
            e.mem.set_u8(at(0x10e), 0);
            let holder = e.mem.u32(at(0x70));
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            e.mem.set_u32(at(0x114), first);
            let object = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3a40, crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(first)));
            e.mem.set_u32(at(0x118), object);
            let hit = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_be40, crate::scripts::methods::tesscriptfunctions_get_offset_5(e, crate::word_as(object), 0x40u32); registers object, 0x40u32).u8();
            e.mem.set_u8(at(0x10e), hit);
            if e.mem.u8(at(0x10e)) == 0 {
                walk_hit_layers(e, ebp);
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x144)));
            if e.mem.u8(at(0x10e)) != 0 {
                e.call(N045_PATHING_LOCATION, &args![at(0x16c), this]);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_9100, crate::pathing::pathfind_solvers_b::get_navmesh_normal_for_location(e, crate::word_as(at(0x16c)), crate::word_as(at(0x144))));
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(at(0x16c))));
            } else {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(at(0x144)), crate::word_as(at(0xc0))));
            }
            let (x, y, z) = (
                e.mem.u32(at(0x144)),
                e.mem.u32(at(0x140)),
                e.mem.u32(at(0x13c)),
            );
            engine_core::typed_call!(crate::geometry::FAMILY, 0x00c4_b8a0, crate::geometry::utilities::rotation_transposed(e, crate::word_as(at(0x190)), crate::word_as(x), crate::word_as(y), crate::word_as(z)));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(at(0x190)), crate::word_as(at(0x34)), crate::word_as(at(0x30)), crate::word_as(at(0x2c))); registers at(0x190), at(0x34), at(0x30), at(0x2c));
            e.mem.set_u8(at(0x35), 1);
            let arg0 = at(0xf0);
            let arg1 = at(0x28);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_be60, crate::scripts::command_queries::store_interpolation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1);
        }



        let jip_form = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            let mode = e.mem.u32(at(0x18));
            e.site(0x005d_bcfd, &[mode])
        } else {
            None
        };
        let form = if let Some(form) = jip_form {
            form
        } else if e.mem.u32(at(0x18)) == 2 {
            e.global::<u32>(N045_FORM_MODE_2)
        } else {
            e.global::<u32>(N045_FORM_OTHER)
        };
        e.mem.set_u32(at(0x194), form);
        e.mem.set_u32(at(0x198), form);
        let world_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(this)))).u32();
        let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this)));
        let handler = e.global::<u32>(N045_DATA_HANDLER);
        let form = e.mem.u32(at(0x198));
        let placed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_98a0, crate::forms::plugin_loading::place_reference_in_world(e, crate::word_as(handler), crate::word_as(form), crate::word_as(at(0x28)), crate::word_as(at(0x34)), crate::word_as(cell), crate::word_as(world_space), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)))).u32();
        e.mem.set_u32(at(0x19c), placed);
        let unrotated = u32::from(e.mem.u8(at(0x35)) == 0);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4c60, crate::cell_refs::refr_lifecycle::set_form_flag_100(e, crate::word_as(placed), crate::word_as(unrotated)); words placed, unrotated);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_c780, crate::cell_refs::refr_members::set_form_flag_8000000(e, crate::word_as(placed), 1u8); words placed, 1u32);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(placed), 1u8); words placed, 1u32);
        let list = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_43c0, crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(placed)));
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_e340, crate::extra_data::links::set_ash_pile_ref(e, crate::word_as(list), crate::word_as(this)));
        let list = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_43c0, crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this)));
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_e340, crate::extra_data::links::set_ash_pile_ref(e, crate::word_as(list), crate::word_as(placed)));
        e.vcall(placed, 0x48, &args![0x8000_0000u32]);
        e.vcall(this, 0x48, &args![0x8000_0000u32]);
        true
    })
}

// Typed from 005df040
pub fn place_picked_form(e: &mut Engine, args: ScriptArgs) -> bool {
    e.with_stack(0x1b0, |e, frame| {
        let ebp = frame.addr() + 0x1b0;
        let at = |offset: u32| ebp - offset;
        clear_pick_locals(e, args, ebp);
        if !args.parse(e, &[at(8), at(0xc), at(0x10), at(0x14)]) {
            return false;
        }
        pick_from_player(e, ebp);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x174)));
        let arg0 = at(0xd0);
        let arg1 = at(0x174);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_be60, crate::scripts::command_queries::store_interpolation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1);
        let general_player = e.global::<u32>(N045_PLAYER);
        let position = e.vcall(general_player, 0x1f4, &[]).u32();
        crate::dispatch::copy_words(e, position, at(0x180), 3);
        let form = e.mem.u32(at(8));
        if !e.vcall(form, 0xe4, &[]).bool() {
            return true;
        }
        let form = e.mem.u32(at(8));
        e.mem.set_u32(at(0x184), form);
        let health = engine_core::typed_call!(crate::forms::FAMILY,0x0048_72e0,crate::forms::record_loaders::health_component(e,crate::word_as(form)));
        e.mem.set_u32(at(0x188), health);
        let tes = e.global::<u32>(N045_TES);
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1110,
            crate::cell_refs::components::tes_test_get_interior_cell(
                e,
                crate::word_as(tes),
                crate::word_as(at(0x174))
            )
        ) {
            return true;
        }
        crate::dispatch::copy_words(e, at(0x174), at(0x180), 3);
        e.mem.set_f64(args.result.addr(), 1.0);
        let general_player = e.global::<u32>(N045_PLAYER);
        let world_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(general_player)))).u32();
        let general_player = e.global::<u32>(N045_PLAYER);
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(general_player))
        );
        let general_player = e.global::<u32>(N045_PLAYER);
        let point = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(general_player))
        );
        let handler = e.global::<u32>(N045_DATA_HANDLER);
        let form = e.mem.u32(at(0x184));
        let placed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_98a0, crate::forms::plugin_loading::place_reference_in_world(e, crate::word_as(handler), crate::word_as(form), crate::word_as(at(0x180)), crate::word_as(point), crate::word_as(cell), crate::word_as(world_space), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)))).u32();
        e.mem.set_u32(at(0x18c), placed);
        if placed == 0 {
            return false;
        }
        if e.vcall(placed, 0x100, &[]).bool() {
            e.mem.set_u32(at(0x190), placed);
            e.vcall(placed, 0x41c, &args![x87_store32(0.0)]);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008b_cd20,
                crate::ai::actor_p6b::fade_in(e, crate::word_as(placed))
            );
        }
        let health = e.mem.u32(at(0x188));
        if health != 0 {
            let value = e.vcall(health, 0x10, &[]).u32();
            e.mem.set_u32(at(0x198), value);
            e.mem.set_u32(at(0x194), 0);
            let whole = f64::from(value);
            e.mem.set_u32(at(0x19c), x87_store32(whole));
            let scaled = x87_mul(
                x87_load32(e.mem.u32(at(0x19c))),
                e.global::<f64>(N045_HEALTH_SCALE),
            );
            e.mem.set_u32(at(0x19c), x87_store32(scaled));
            let scaled = x87_quiet_bits(e.mem.u32(at(0x19c)));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8bd0, crate::cell_refs::reference_streams::set_reference_health(e, crate::word_as(placed), crate::word_as(scaled)));
        }
        true
    })
}

// Typed from 005df5d0
pub fn picked_reference(e: &mut Engine, args: ScriptArgs) -> bool {
    e.with_stack(0x180, |e, frame| {
        let ebp = frame.addr() + 0x180;
        let at = |offset: u32| ebp - offset;
        clear_pick_locals(e, args, ebp);
        if !args.parse(e, &[at(0x10), at(0x14)]) {
            return false;
        }
        let picked = pick_from_player(e, ebp);
        let reference = if picked != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0056_f930,
                crate::scene::helpers::reference_for_3d(e, crate::word_as(picked))
            )
        } else {
            0
        };
        e.mem.set_u32(at(0x16c), reference);
        e.mem.set_u32(at(0x170), reference);
        if reference != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            e.mem.set_u32(at(0x174), id);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_cc70,
                crate::scripts::tesscript::script_put_numeric_id_in_double(
                    e,
                    crate::word_as(at(0x174)),
                    args.result.addr()
                )
            );
        }
        true
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_9260, script_toggle_char_controller_shape_function(ScriptArgs) -> bool),
        entry!(0x005c_0b10, script_set_angle_base(Ptr, u8, f32)),
        entry!(0x005c_3420, copy_position_words(Ptr, Ptr) -> Ptr),
        entry!(0x005c_3bf0, script_show_quests_function() -> bool),
        entry!(0x005c_43a0, get_event_float(ScriptArgs) -> bool),
        entry!(0x005c_43d0, script_enable_function(ScriptArgs) -> bool),
        entry!(0x005c_45e0, script_disable_function(ScriptArgs) -> bool),
        entry!(0x005c_47e0, disable_all_actors(ScriptArgs) -> bool),
        entry!(0x005c_4940, script_get_is_form_type_function(ScriptArgs) -> bool),
        entry!(0x005c_4a70, place_at_player(ScriptArgs) -> bool),
        entry!(0x005c_4b30, place_at_reference(Ptr, Ptr, i32, i32, i32, f32) -> Ptr),
        entry!(0x005c_5440, script_save_game(ScriptArgs) -> bool),
        entry!(0x005c_54d0, save_game_extra(ScriptArgs) -> bool),
        entry!(0x005c_55d0, script_copy_save_games(ScriptArgs) -> bool),
        entry!(0x005c_5680, script_toggle_cell_node(ScriptArgs) -> bool),
        entry!(0x005c_5840, script_set_camera_fov(ScriptArgs) -> bool),
        entry!(0x005c_5a70, script_dump_texture_palette(ScriptArgs) -> bool),
        entry!(0x005c_6430, script_dump_model_map(ScriptArgs) -> bool),
        entry!(0x005c_65a0, change_actor_sex(ScriptArgs) -> bool),
        entry!(0x005c_6ad0, set_player_option(ScriptArgs) -> bool),
        entry!(0x005c_6b60, restore_actor_health(ScriptArgs) -> bool),
        entry!(0x005c_6c80, copy_npc_data(ScriptArgs) -> bool),
        entry!(0x005c_8340, update_extra_data(ScriptArgs) -> bool),
        entry!(0x005c_dad0, set_package_flag(ScriptArgs) -> bool),
        entry!(0x005c_dc10, clear_package_flag(ScriptArgs) -> bool),
        entry!(0x005c_eb90, script_get_default_open_function(ScriptArgs) -> bool),
        entry!(0x005c_ebf0, script_set_default_open_function(ScriptArgs) -> bool),
        entry!(0x005c_eeb0, open_barter_menu(ScriptArgs) -> bool),
        entry!(0x005c_efe0, script_show_special_book_menu(ScriptArgs) -> bool),
        entry!(0x005c_f250, script_show_caravan_menu(ScriptArgs) -> bool),
        entry!(0x005c_f3d0, script_add_card_to_player(ScriptArgs) -> bool),
        entry!(0x005c_f490, script_is_player_in_region(ScriptArgs) -> bool),
        entry!(0x005c_f5e0, script_show_love_tester_menu(ScriptArgs) -> bool),
        entry!(0x005c_f680, set_securitron_face(ScriptArgs) -> bool),
        entry!(0x005c_f860, script_swap_texture_on_ref(ScriptArgs) -> bool),
        entry!(0x005c_fdf0, transfer_actor_process_values(ScriptArgs) -> bool),
        entry!(0x005d_0060, script_equip_item_function(ScriptArgs) -> bool),
        entry!(0x005d_0300, unequip_worn_item(ScriptArgs) -> bool),
        entry!(0x005d_0760, set_life_state(ScriptArgs) -> bool),
        entry!(0x005d_09e0, set_flee_location(ScriptArgs) -> bool),
        entry!(0x005d_0e30, set_actor_levels(ScriptArgs) -> bool),
        entry!(0x005d_11b0, script_mod_pc_attribute_function(ScriptArgs) -> bool),
        entry!(0x005d_1260, change_attribute(i32) -> bool),
        entry!(0x005d_13e0, set_player_flags(ScriptArgs) -> bool),
        entry!(0x005d_15d0, play_movie(ScriptArgs) -> bool),
        entry!(0x005d_1760, check_cell_ownership(ScriptArgs) -> bool),
        entry!(0x005d_17f0, check_cell_argument(ScriptArgs) -> bool),
        entry!(0x005d_1920, set_base_name(ScriptArgs) -> bool),
        entry!(0x005d_1b80, script_play_magic_shader(ScriptArgs) -> bool),
        entry!(0x005d_1dc0, script_play_magic_effect(ScriptArgs) -> bool),
        entry!(0x005d_2130, script_stop_magic_shader(ScriptArgs) -> bool),
        entry!(0x005d_3b20, script_add_achievement(ScriptArgs) -> bool),
        entry!(0x005d_4cc0, update_base_form(ScriptArgs) -> bool),
        entry!(0x005d_4d90, script_add_perk_function(ScriptArgs) -> bool),
        entry!(0x005d_5020, script_send_sherlock_debug_page(ScriptArgs) -> bool),
        entry!(0x005d_5230, script_add_note_function(ScriptArgs) -> bool),
        entry!(0x005d_5780, script_set_combat_action_cost_function(ScriptArgs) -> bool),
        entry!(0x005d_5850, script_toggle_combat_debug_function(ScriptArgs) -> bool),
        entry!(0x005d_67f0, script_force_combat_group_strategy_function(ScriptArgs) -> bool),
        entry!(0x005d_6a60, set_processing_flag(ScriptArgs) -> bool),
        entry!(0x005d_6b60, script_push_actor_away_function(ScriptArgs) -> bool),
        entry!(0x005d_6d40, script_show_inventory_function(ScriptArgs) -> bool),
        entry!(0x005d_7150, show_character_creation(ScriptArgs) -> bool),
        entry!(0x005d_71f0, show_character_creation_alternate(ScriptArgs) -> bool),
        entry!(0x005d_74d0, report_argument_error(ScriptArgs) -> bool),
        entry!(0x005d_7610, script_toggle_decal_debug(ScriptArgs) -> bool),
        entry!(0x005d_7850, script_toggle_decal_rendering(ScriptArgs) -> bool),
        entry!(0x005d_7a30, set_actor_options(ScriptArgs) -> bool),
        entry!(0x005d_7c20, set_quest_objective(ScriptArgs) -> bool),
        entry!(0x005d_8550, rotating_entry(u32) -> u32),
        entry!(0x005d_8930, reset_dialogue_flags() -> bool),
        entry!(0x005d_9bc0, blend_face(Ptr, Ptr, i32)),
        entry!(0x005d_b870, place_pick_marker(ScriptArgs) -> bool),
        entry!(0x005d_f040, place_picked_form(ScriptArgs) -> bool),
        entry!(0x005d_f5d0, picked_reference(ScriptArgs) -> bool),
    ]
}
