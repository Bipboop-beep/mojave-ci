use actor_inventory::{ContainerObject, InventoryChanges, ItemChange, TESContainer, TESNPC};
use engine_core::abi::{Arg, RetVal};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::forms::actor_inventory;
use std::{cell::RefCell, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABS_INT: u32 = 0x00ec_7d40;
const ACTOR_ADD: u32 = 0x0061_0000;
const ACTOR_ADD_ITEM_SLOT: u32 = 0x190;
const ACTOR_CAN_USE_WEAPON: u32 = 0x008b_c9d0;
const ACTOR_FATIGUE_PERCENTAGE: u32 = 0x0089_3530;
const ACTOR_GET_ANIMATION: u32 = 0x008b_70d0;
const ACTOR_INIT_LIGHTING: u32 = 0x008b_0bd0;
const ACTOR_LIGHTING_ARGUMENT: u32 = 0x0043_fcd0;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_RELOAD_TARGETS: u32 = 0x008b_0b00;
const ACTOR_VALUE_FLOAT: u32 = 0x0066_ef50;
const ACTOR_VALUE_INT: u32 = 0x0066_ef20;
const ACTOR_WEIGHT_CHANGED: u32 = 0x008b_a2f0;
const ACT_ACTIVATOR: u32 = 0x0c81_0000;
const ACT_ACTIVATOR_PROCESS: u32 = 0x0c83_0000;
const ACT_TARGET: u32 = 0x0c80_0000;
const ACT_TARGET_PROCESS: u32 = 0x0c82_0000;
const ADDRESS_OF_4: u32 = 0x0071_7e50;
const ADD_CREATED_BASE_OBJECT: u32 = 0x0086_1780;
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
const AFTER_TRANSFER_REFRESH: u32 = 0x0070_4af0;
const AMMO_LIST_OF_SLOT: u32 = 0x0047_4a40;
const ANIMATION_STORE_FLOAT: u32 = 0x004c_0c90;
const APPLY_FACE_PARAMS: u32 = 0x0065_5fa0;
const ARMOR_BIPED_MODEL: u32 = 0x70;
const ARMOR_DAMAGE_THRESHOLD: u32 = 0x17c;
const ARMOR_RATING: u32 = 0x178;
const ARMOR_RATING_FLOAT: u32 = 0x004b_e060;
const ARRAY_APPEND_WORD: u32 = 0x0096_a610;
const ATTACH_TO_HEAD: u32 = 0x004b_3e60;
const ATTRIBUTES_GET: u32 = 0x0048_0160;
const ATTRIBUTES_GET_SEVENTH: u32 = 0x005f_1230;
const BASE_HEALTH: u32 = 0x0200_1010;
const BIG_VTABLE: u32 = 0x0210_0000;
const BIPED_FILLS_SLOT: u32 = 0x0048_0af0;
const BIPED_FLAG_FOUR: u32 = 0x0048_0d30;
const BIPED_IS_POWER_ARMOR: u32 = 0x0048_0d10;
const BIPED_PLAYABLE: u32 = 0x0048_0d90;
const BS_STRING_CONSTRUCT: u32 = 0x0040_37b0;
const BS_STRING_DESTRUCT: u32 = 0x0040_37d0;
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
const BS_STRING_TEXT: u32 = 0x0055_9450;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const CALC_ITEM_PRICE: u32 = 0x0064_7c00;
const CALC_WEAPON_DAMAGE: u32 = 0x0064_4ce0;
const CAST_BIPED: u32 = CAST_TABLE + 0x20;
const CAST_BOUND: u32 = CAST_TABLE + 0x2c;
const CAST_FULL_NAME: u32 = CAST_TABLE + 0x28;
const CAST_NPC: u32 = CAST_TABLE + 0x24;
const CAST_TABLE: u32 = 0x0200_3000;
const CAST_TO_SHADER_PROPERTY: u32 = 0x0065_3270;
const COMBAT_WEAPON_TYPE: u32 = 0x0052_2c80;
const COMPARE_LIST_FOR_CONTAINER: u32 = 0x0041_26c0;
const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
const COMPONENT_ATTRIBUTES: u32 = 0xb8;
const COMPONENT_RACE: u32 = 0x10c;
const CONTAINER_COUNT: u32 = 0x0048_2a90;
const CONTAINER_EXTRA_DATA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const CONTAINER_FILLS_BIPED_SLOT: u32 = 0x0048_0af0;
const CONTAINER_FORM_TYPE: u32 = 0x0040_1170;
const CONTAINER_GET_DESIRABILITY: u32 = 0x005f_0d60;
const CONTAINER_GET_FORM_AS_HEALTH_FORM: u32 = 0x0048_72e0;
const CONTAINER_HAS_FORM: u32 = 0x0048_1eb0;
const CONTAINER_LIST_ADD: u32 = 0x005a_e3d0;
const CONTAINER_LIST_REMOVE: u32 = 0x0090_5330;
const CONTAINER_MESSAGE_TIME: u32 = 0x0101_62c0;
const CONTAINER_OBJECT_COPY: u32 = 0x0048_2b00;
const CONTAINER_OBJECT_DESTRUCT: u32 = 0x0048_7620;
const CONTAINER_OBJECT_LIST: u32 = 0x0071_7e50;
const CONTAINER_OPERATOR_DELETE: u32 = 0x0040_1030;
const CONTAINER_OPERATOR_NEW: u32 = 0x0040_1000;
const CONTAINER_PLAYER: u32 = 0x011d_ea3c;
const CONTAINER_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CONTAINER_SCRIPT_RUN: u32 = 0x005a_c1e0;
const CONTAINER_SHOW_MESSAGE: u32 = 0x0070_52f0;
const CONTAINER_TYPE_ACTOR: u32 = 0x0118_46d4;
const CONTAINER_TYPE_TES_FULL_NAME: u32 = 0x0118_3158;
const CONTAINER_TYPE_TES_SCRIPTABLE_FORM: u32 = 0x0118_3254;
const CONTAINER_WORD_AT_4: u32 = 0x0072_6070;
const CREATE_FORM_OF_TYPE: u32 = 0x0046_5110;
const CRT_STRNICMP: u32 = 0x00ec_7ec0;
const CURRENT_LOAD_FORM: u32 = 0x004f_d3c0;
const CURRENT_SAVE_FORM: u32 = 0x004f_d3e0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_FIRST_LIST: u32 = 0x004e_a950;
const DATA_HANDLER_SECOND_LIST: u32 = 0x0061_30e0;
const DESTRUCTOR: u32 = 0x0200_1000;
const DROPPED_REFERENCE_TEST: u32 = 0x0056_7770;
const ENCHANTABLE_FORM_VALUE: u32 = 0x004a_8ae0;
const ENTRY_POINT_OUTPUT: u32 = 0x011c_7000;
const ERROR_LOG: u32 = 0x0040_fbe0;
const EXTERNAL_CALLEES: [u32; 235] = [
    0x0040_1000,
    0x0040_1080,
    0x0040_1170,
    0x0040_13e0,
    0x0040_1460,
    0x0040_1660,
    0x0040_1680,
    0x0040_3570,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4040,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_6d00,
    0x0040_6d70,
    0x0040_6d90,
    0x0040_7a90,
    0x0040_8b20,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_e690,
    0x0040_e780,
    0x0041_3f40,
    0x0041_69d0,
    0x0043_b1b0,
    0x0043_b4a0,
    0x0043_d410,
    0x0043_d4d0,
    0x0044_1110,
    0x0044_59e0,
    0x0044_ddc0,
    0x0045_3470,
    0x0045_64f0,
    0x0045_68c0,
    0x0045_bc00,
    0x0045_cec0,
    0x0046_1560,
    0x0046_1580,
    0x0046_2230,
    0x0046_23f0,
    0x0046_7bb0,
    0x0047_0470,
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_27f0,
    0x0047_2840,
    0x0047_2890,
    0x0047_81e0,
    0x0047_86e0,
    0x0047_8be0,
    0x0047_bdd0,
    0x0047_beb0,
    0x0047_c850,
    0x0047_ca20,
    0x0047_cb90,
    0x0047_cca0,
    0x0047_ccc0,
    0x0047_cd40,
    0x0047_cd90,
    0x0047_cdb0,
    0x0047_cdd0,
    0x0047_ce10,
    0x0047_d1a0,
    0x0047_d220,
    0x0047_d370,
    0x0047_d390,
    0x0047_d3b0,
    0x0047_d3d0,
    0x0047_d800,
    0x0047_d8b0,
    0x0047_dd30,
    0x0047_dd50,
    0x0047_de40,
    0x0047_de70,
    0x0047_dea0,
    0x0047_ded0,
    0x0047_dfe0,
    0x0047_e010,
    0x0047_e1c0,
    0x0047_e270,
    0x0047_ee00,
    0x0047_eed0,
    0x0047_ef00,
    0x0047_ef50,
    0x0047_efb0,
    0x0047_f060,
    0x0047_f0b0,
    0x0047_f190,
    0x0047_f1e0,
    0x0047_f2d0,
    0x0047_f4c0,
    0x0047_f500,
    0x0047_faa0,
    0x0047_fb50,
    0x0048_0000,
    0x0048_0160,
    0x0048_0180,
    0x0048_0af0,
    0x0048_0db0,
    0x0048_17f0,
    0x0048_1bb0,
    0x0048_1c80,
    0x0048_3170,
    0x0048_39c0,
    0x0048_4ab0,
    0x0048_4e60,
    0x0048_4ee0,
    0x0048_5110,
    0x0048_5270,
    0x0048_5d50,
    0x0048_61f0,
    0x0048_6620,
    0x0048_7050,
    0x0048_70f0,
    0x0048_7240,
    0x0048_92d0,
    0x0048_9430,
    0x0048_b800,
    0x0048_b870,
    0x0048_b920,
    0x0048_cce0,
    0x0048_cd90,
    0x0048_d290,
    0x0048_d400,
    0x0048_d630,
    0x004a_aca0,
    0x004a_ad00,
    0x004a_ae30,
    0x004a_c110,
    0x004b_3e60,
    0x004b_f220,
    0x004b_fe50,
    0x004c_0cd0,
    0x004c_7400,
    0x004c_8220,
    0x004e_a950,
    0x004f_15a0,
    0x0050_2430,
    0x0050_3210,
    0x0050_3240,
    0x0050_3650,
    0x0050_5000,
    0x0050_eaa0,
    0x0050_ee50,
    0x0050_f9a0,
    0x0050_f9c0,
    0x0050_fbf0,
    0x0055_9450,
    0x0056_5210,
    0x0056_afc0,
    0x0057_1b50,
    0x0057_5400,
    0x0057_5690,
    0x0058_db10,
    0x0059_bb30,
    0x005a_5f40,
    0x005a_e380,
    0x005a_e3d0,
    0x005b_5e40,
    0x005d_1070,
    0x005d_9fb0,
    0x005d_d590,
    0x005d_d6f0,
    0x005f_0cc0,
    0x005f_1230,
    0x005f_65d0,
    0x005f_75e0,
    0x005f_7b50,
    0x0060_13c0,
    0x0060_1800,
    0x0060_1c10,
    0x0060_1c70,
    0x0060_2130,
    0x0060_2150,
    0x0060_2170,
    0x0060_b340,
    0x0060_b370,
    0x0060_b3b0,
    0x0060_b9e0,
    0x0060_ba10,
    0x0061_30e0,
    0x0061_3870,
    0x0061_3970,
    0x0061_3b20,
    0x0062_86d0,
    0x0062_9ab0,
    0x0063_3c90,
    0x0063_4890,
    0x0064_3bf0,
    0x0064_3c20,
    0x0064_8c10,
    0x0065_21e0,
    0x0065_21f0,
    0x0065_2900,
    0x0065_29a0,
    0x0065_2af0,
    0x0065_3270,
    0x0065_5fa0,
    0x0066_b0d0,
    0x0066_ec10,
    0x0068_15c0,
    0x006e_5cc0,
    0x006e_cd40,
    0x0070_37c0,
    0x0071_7e50,
    0x0072_6070,
    0x0072_9970,
    0x0076_b610,
    0x007a_f430,
    0x007c_b2e0,
    0x0082_56d0,
    0x0084_e3a0,
    0x0088_c830,
    0x0089_1170,
    0x008a_1710,
    0x008c_26e0,
    0x008d_8520,
    0x008f_21d0,
    0x0090_5820,
    0x0094_42e0,
    0x0094_4300,
    0x0096_11e0,
    0x0096_a2d0,
    0x0096_a610,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_a040,
    0x00ec_408c,
    0x00ec_43fb,
    0x00ec_4835,
    0x00ec_5ec0,
    0x00ec_62c0,
    0x00ec_782f,
    0x00ec_7ec0,
];
const EXTRA_AFTER_LOAD_GAME: u32 = 0x0042_6020;
const EXTRA_AFTER_LOAD_GAME_BUFFER: u32 = 0x0042_ceb0;
const EXTRA_COMPARE_LIST: u32 = 0x0041_27e0;
const EXTRA_CONSTRUCT: u32 = 0x0040_e690;
const EXTRA_COPY: u32 = 0x0040_e980;
const EXTRA_COPY_FOR_REFERENCE: u32 = 0x0041_2490;
const EXTRA_COPY_FROM: u32 = 0x0041_9700;
const EXTRA_COPY_LIST: u32 = 0x0041_1ec0;
const EXTRA_COPY_LIST_FOR_CONTAINER: u32 = 0x0041_21e0;
const EXTRA_DATA_LIST_0041D280: u32 = 0x0041_d280;
const EXTRA_DATA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const EXTRA_DATA_LIST_DUPLICATE: u32 = 0x0041_2380;
const EXTRA_DATA_LIST_GET_SCRIPT: u32 = 0x0041_8800;
const EXTRA_DATA_LIST_GET_SCRIPT_LOCALS: u32 = 0x0041_8830;
const EXTRA_DATA_LIST_SET_COUNT: u32 = 0x0041_9ad0;
const EXTRA_DATA_LIST_SET_LOCALS: u32 = 0x0041_9f80;
const EXTRA_DATA_LIST_SET_SCRIPT: u32 = 0x0041_9ed0;
const EXTRA_DIFFERS: u32 = 0x0040_e920;
const EXTRA_FINISH_COPY: u32 = 0x0041_afd0;
const EXTRA_FN_0041B010: u32 = 0x0041_b010;
const EXTRA_FN_0041C900: u32 = 0x0041_c900;
const EXTRA_FN_0041D000: u32 = 0x0041_d000;
const EXTRA_GET_AMMO: u32 = 0x0042_eb40;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const EXTRA_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_GET_FLOAT_EXTRA: u32 = 0x0041_87a0;
const EXTRA_GET_HEALTH: u32 = 0x0041_86f0;
const EXTRA_GET_HOT_KEY: u32 = 0x0042_de90;
const EXTRA_GET_LEVELED_ITEM: u32 = 0x0041_8720;
const EXTRA_GET_ORIGINAL_REFERENCE: u32 = 0x0041_8630;
const EXTRA_GET_OWNERSHIP: u32 = 0x0041_8660;
const EXTRA_GET_POISON: u32 = 0x0041_87d0;
const EXTRA_GET_REFERENCE_POINTER: u32 = 0x0041_c8d0;
const EXTRA_GET_SAVE_SIZE: u32 = 0x0042_2c40;
const EXTRA_GET_SCALE_FLOAT: u32 = 0x0041_8860;
const EXTRA_GET_SCRIPT: u32 = 0x0041_8800;
const EXTRA_GET_SCRIPT_LOCALS: u32 = 0x0041_8830;
const EXTRA_GET_STARTING_WORLD_OR_CELL: u32 = 0x0041_b320;
const EXTRA_GET_WEAPON_MOD_FLAGS: u32 = 0x0042_e560;
const EXTRA_GET_WEAPON_MOD_SLOT_ACTIVE: u32 = 0x0041_8c00;
const EXTRA_GET_WORN: u32 = 0x0041_8ab0;
const EXTRA_HAS_LEVELED_ITEM: u32 = 0x0041_8750;
const EXTRA_HAS_WEAPON_MODS: u32 = 0x0041_8ba0;
const EXTRA_IS_DEFAULT_FOR_CONTAINER: u32 = 0x0041_d120;
const EXTRA_ITEMS_IN_LIST: u32 = 0x0040_fe20;
const EXTRA_LEVELED_POSITION: u32 = 0x0041_d360;
const EXTRA_LOAD_GAME: u32 = 0x0042_4960;
const EXTRA_LOAD_GAME_BUFFER: u32 = 0x0042_8150;
const EXTRA_REMOVE_ALL: u32 = 0x0040_fae0;
const EXTRA_REMOVE_COUNT: u32 = 0x0041_af10;
const EXTRA_REMOVE_EXTRA: u32 = 0x0041_0020;
const EXTRA_REMOVE_HEALTH: u32 = 0x0041_aef0;
const EXTRA_REMOVE_HOT_KEY: u32 = 0x0042_dec0;
const EXTRA_REMOVE_IS_MODDING: u32 = 0x0042_e6f0;
const EXTRA_REMOVE_ORIGINAL_REFERENCE: u32 = 0x0041_8600;
const EXTRA_REMOVE_OWNERSHIP: u32 = 0x0041_aed0;
const EXTRA_REMOVE_POISON: u32 = 0x0041_af30;
const EXTRA_SAVE_GAME: u32 = 0x0042_35e0;
const EXTRA_SAVE_GAME_BUFFER: u32 = 0x0042_6a30;
const EXTRA_SET_AMMO: u32 = 0x0042_eb60;
const EXTRA_SET_CAN_NOT_WEAR: u32 = 0x0041_ab70;
const EXTRA_SET_CONTAINER_CHANGES: u32 = 0x0041_9650;
const EXTRA_SET_COUNT: u32 = 0x0041_9ad0;
const EXTRA_SET_HEALTH: u32 = 0x0041_9970;
const EXTRA_SET_HEALTH_NEW: u32 = 0x0041_9c60;
const EXTRA_SET_HOT_KEY: u32 = 0x0042_dde0;
const EXTRA_SET_IS_MODDING: u32 = 0x0042_e5a0;
const EXTRA_SET_OWNER: u32 = 0x0041_9700;
const EXTRA_SET_OWNER_EXTRA: u32 = 0x0041_8550;
const EXTRA_SET_RANK: u32 = 0x0041_9d10;
const EXTRA_SET_REFERENCE: u32 = 0x0041_c7f0;
const EXTRA_SET_SCALE: u32 = 0x0041_9fb0;
const EXTRA_SET_STARTING_WORLD_OR_CELL: u32 = 0x0041_b2a0;
const EXTRA_SET_WORN: u32 = 0x0041_aa20;
const EXTRA_TEST_D030: u32 = 0x0041_d030;
const FACE_PARAMS_SIZE: u32 = 0xf0;
const FAKE_AUTO_CALC: u32 = 0x0ba2_0001;
const FAKE_COMPONENT_VTABLE: u32 = 0x0ba1_0000;
const FAKE_GET_BLOOD: u32 = 0x0ba2_0005;
const FAKE_GET_COMBAT_STYLE: u32 = 0x0ba2_0002;
const FAKE_GET_NAME: u32 = 0x0ba2_0004;
const FAKE_NOOP: u32 = 0x0ba2_0007;
const FAKE_SET_BLOOD: u32 = 0x0ba2_0006;
const FAKE_SET_COMBAT_STYLE: u32 = 0x0ba2_0003;
const FAKE_VTABLE: u32 = 0x0ba0_0000;
const FAST_ITERATOR_DESTRUCT: u32 = 0x004c_a1a0;
const FILE_NAME: u32 = 0x0089_1170;
const FIND_NODE_BY_NAME: u32 = 0x004a_ae30;
const FLAG_BYTE_ADDRESS: u32 = 0x0040_8d60;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FORMAT_STRING: u32 = 0x0040_6f60;
const FORM_BY_ID: u32 = 0x0048_39c0;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_LIST_HEAD: u32 = 0x0050_0940;
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
const FORM_NAME_SLOT: u32 = 0x130;
const FORM_SCRIPT_OF: u32 = 0x0048_26d0;
const FORM_SET_TEMPORARY: u32 = 0x0048_4490;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_WEIGHT_FIELD: u32 = 0x004e_4620;
const FTOL: u32 = 0x00ec_62c0;
const FULL_NAME_OF_FORM: u32 = 0x0048_2720;
const FULL_NAME_TEXT: u32 = 0x0040_8da0;
const F_ENCHANT_VALUE: u32 = 0x1c;
const F_HEALTH: u32 = 0x18;
const F_HEALTH_FORM: u32 = 0x14;
const F_RATING: u32 = 0x20;
const F_TYPE: u32 = 0x04;
const F_VALUE: u32 = 0x10;
const F_WEIGHT: u32 = 0x60;
const GAME_DATA_MANAGER_GLOBAL: u32 = 0x011c_3f2c;
const GET_BOOL_SETTING_VALUE: u32 = 0x0040_8d60;
const GET_DESIRABILITY: u32 = 0x005f_0d60;
const GET_DISMEMBERMENT_EXTRA: u32 = 0x0042_e8c0;
const GET_FIRST_WORD: u32 = 0x0055_9450;
const GET_FLOAT_SETTING_VALUE: u32 = 0x0040_3e20;
const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
const GET_FORM_AS_HEALTH_FORM: u32 = 0x0048_72e0;
const GET_FORM_HEALTH: u32 = 0x0048_73d0;
const GET_FORM_ID: u32 = 0x0084_e3a0;
const GET_FORM_TYPE: u32 = 0x0040_1170;
const GET_FORM_VALUE: u32 = 0x0048_e8a0;
const GET_INT_SETTING_VALUE: u32 = 0x0043_d4d0;
const GET_LEVEL: u32 = 0x0047_ded0;
const GET_PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const GET_SEX: u32 = 0x005f_0cc0;
const GET_TEMPLATE_FORM: u32 = 0x0059_bb30;
const GET_WEIGHT: u32 = 0x006b_9130;
const GET_WORD_AT_20: u32 = 0x007a_f430;
const GET_WORD_AT_4: u32 = 0x0072_6070;
const HALF: u32 = 0x0101_6248;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const HEAVY_WEAPON_WEIGHT: u32 = 0x0102_0758;
const HOT_KEY_TABLE_ENTRY: u32 = 0x006a_7ad0;
const HOT_KEY_TABLE_SET: u32 = 0x0047_a110;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const HUNDRED_FLOAT: u32 = 0x0101_6410;
const INVENTORY_CHANGES_ADD: u32 = 0x004c_29a0;
const IS_GOLD: u32 = 0x0048_1f10;
const IS_MENU_VISIBLE: u32 = 0x0070_2680;
const ITEM_CHANGE_CONSTRUCT_EMPTY: u32 = 0x0076_b630;
const ITEM_CHANGE_DELETE: u32 = 0x0044_59e0;
const ITEM_SET_FORM: u32 = 0x0040_3550;
const ITEM_SET_NUMBER: u32 = 0x006e_cd40;
const ITERATOR_ELEMENT: u32 = 0x0062_9ab0;
const KEY_STATE_TEST_041D: u32 = 0x0070_5020;
const KEY_STATE_TEST_0435: u32 = 0x0070_5000;
const LAST_MERGED_EXTRA_LIST: u32 = 0x011c_6448;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_COUNT_NONNULL: u32 = 0x005a_e380;
const LIST_DESTROY: u32 = 0x0047_02f0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NODE_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_NODE_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NODE_SELF: u32 = 0x0068_15c0;
const LIST_POP_HEAD: u32 = 0x0063_f7b0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_REMOVE_FIRST: u32 = 0x0063_f7b0;
const LOAD_BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const LOAD_BUFFER_LOAD_FORM_ID: u32 = 0x0086_48a0;
const LOAD_BUFFER_LOAD_SIZED: u32 = 0x0086_4a60;
const LOAD_BYTES: u32 = 0x0085_79e0;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
const LOAD_VERSION: u32 = 0x008d_f040;
const LOG_FLAG: u32 = 0x0210_2100;
const LOOKUP_CELL: u32 = 0x0210_2200;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const MATRIX_ITERATOR_AT: u32 = 0x0060_b370;
const MEMCPY: u32 = 0x0040_1460;
const MEMSET: u32 = 0x0040_3d30;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const NAME_STRING: u32 = STRINGS + 0x600;
const NEAR_FULL_HEALTH: u32 = 0x0102_0858;
const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const NODE_CHILD_COUNT: u32 = 0x0045_3470;
const NODE_FIRST_CHILD: u32 = 0x0045_bc00;
const NODE_IS_EMPTY: u32 = 0x0082_56d0;
const NPC_FACE_COORD_POINTER: u32 = 0x0060_1800;
const NPC_FTOL: u32 = 0x00ec_62c0;
const NPC_GET_CLASS: u32 = 0x0050_2430;
const NPC_GET_DATA: u32 = 0x0063_4890;
const NPC_GET_EYE_COLOR: u32 = 0x0060_2150;
const NPC_GET_HAIR_COLOR: u32 = 0x0041_69d0;
const NPC_GET_HAIR_LENGTH: u32 = 0x0060_2130;
const NPC_GET_HEAD_PARTS: u32 = 0x0060_2170;
const NPC_GET_RACE: u32 = 0x004a_c110;
const NPC_MEMSET: u32 = 0x0040_3d30;
const NPC_ONE_DOUBLE: u32 = 0x0101_2070;
const NPC_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const NPC_ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OWNER_NOTIFY: u32 = 0x0200_1048;
const O_EXCLUDED: u32 = 0x54;
const O_IS_ACTOR: u32 = 0x58;
const PACKAGE_FORM_MATCHES: u32 = 0x0067_9e00;
const PACKAGE_OBJECT_TYPE_FROM_FORM: u32 = 0x0067_9ba0;
const PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const PLACE_OBJECT: u32 = 0x0046_98a0;
const PLAYER: u32 = 0x0210_8000;
const PLAYER_BASE_FORM_ID: u32 = 7;
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const PLAYER_REF: u32 = 0x0500_0000;
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const PLAYER_STORE_FORM: u32 = 0x004c_0cd0;
const PLAYER_VTABLE: u32 = 0x0500_1000;
const PREDICATE_008C7AA0: u32 = 0x008c_7aa0;
const PRICE_STEP: u32 = 0x0101_e2bc;
const PRINT_ERROR: u32 = 0x005b_5e40;
const PROCESS_OF_ACTOR: u32 = 0x008d_8520;
const QUERY_0042CE10: u32 = 0x0042_ce10;
const QUERY_00452E90: u32 = 0x0045_2e90;
const QUERY_004F1540: u32 = 0x004f_1540;
const RACE_EYE_LIST: u32 = 0x0050_3650;
const RACE_HAIR_ENTRY: u32 = 0x0061_3970;
const RACE_HEAD_PART_ENTRY: u32 = 0x0061_3b20;
const RATE_WEAPON: u32 = 0x0064_6060;
const REFERENCE_ADD_ITEM: u32 = 0x0057_4fa0;
const REFERENCE_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_FORM_NOTIFY: u32 = 0x0082_48e0;
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
const REFERENCE_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_SCALE: u32 = 0x0059_8040;
const REFERENCE_SET_SCALE: u32 = 0x0056_7490;
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const REFR_CONSTRUCT: u32 = 0x0055_a2f0;
const REFR_EXTRA_LIST: u32 = 0x005d_43c0;
const REFR_HAS_CONTAINER: u32 = 0x0055_d310;
const REFR_SET_HEALTH: u32 = 0x0056_8bd0;
const REFR_UPDATE_WEAPON: u32 = 0x0057_1760;
const ROUND_ARMOR_RESULT: u32 = 0x0047_6b20;
const ROUND_FLOAT: u32 = 0x0040_6d90;
const ROUND_SCORE: u32 = 0x0064_4540;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAME_ADDRESS: u32 = 0x0068_15c0;
const SAVE_BUFFER_END_SIZED: u32 = 0x0086_5ff0;
const SAVE_BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_BUFFER_SAVE_FORM_ID: u32 = 0x0086_5df0;
const SAVE_BUFFER_START_SIZED: u32 = 0x0086_5f20;
const SAVE_BYTES: u32 = 0x0085_79b0;
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;
const SAVE_LOAD_LOG: u32 = 0x005b_5e40;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const SAVE_OBJECT: u32 = 0x0210_2000;
const SAVE_POSITION: u32 = 0x0082_5c00;
const SCOPE_GUARD_CLOSE: u32 = 0x0040_4ee0;
const SCOPE_GUARD_OPEN: u32 = 0x0040_4eb0;
const SCRIPT_MAKE_LOCALS: u32 = 0x005a_bf60;
const SECOND_CALLEES: [u32; 165] = [
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3df0,
    0x0040_6f60,
    0x0041_c930,
    0x0041_ca90,
    0x0041_cb10,
    0x0041_cb70,
    0x0041_d8a0,
    0x0042_80f0,
    0x0042_8110,
    0x0042_ce30,
    0x0042_ce90,
    0x0042_e8c0,
    0x0043_7bd0,
    0x0043_7bf0,
    0x0043_8170,
    0x0043_81b0,
    0x0043_9410,
    0x0043_b230,
    0x0043_b480,
    0x0043_f220,
    0x0043_fa80,
    0x0043_fad0,
    0x0043_faf0,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_1420,
    0x0044_1b00,
    0x0045_0f90,
    0x0045_3a70,
    0x0047_0c70,
    0x0047_23a0,
    0x0047_5020,
    0x0048_0bd0,
    0x0048_11e0,
    0x0048_2720,
    0x0048_2910,
    0x0048_29c0,
    0x0048_4ce0,
    0x0048_4d00,
    0x0048_4d20,
    0x0048_4d40,
    0x0049_3bb0,
    0x0049_6940,
    0x0049_97b0,
    0x004a_b230,
    0x004a_b250,
    0x004a_b400,
    0x004a_bfa0,
    0x004a_c1e0,
    0x004a_d050,
    0x004a_d270,
    0x004a_dda0,
    0x004a_ddc0,
    0x004c_8c10,
    0x004e_af60,
    0x004f_3200,
    0x004f_32e0,
    0x004f_8960,
    0x0050_0940,
    0x0050_d100,
    0x0052_aa80,
    0x0053_7bd0,
    0x0054_95f0,
    0x0055_85e0,
    0x0055_d520,
    0x0056_6950,
    0x0056_8ad0,
    0x0056_fac0,
    0x0057_b7c0,
    0x005b_8fc0,
    0x005c_90d0,
    0x005d_43c0,
    0x005d_9f90,
    0x005d_9ff0,
    0x005d_d560,
    0x005f_0fb0,
    0x005f_12d0,
    0x005f_1590,
    0x005f_16f0,
    0x005f_18c0,
    0x005f_1b30,
    0x005f_1f30,
    0x005f_1fd0,
    0x005f_20a0,
    0x0060_ba40,
    0x0060_bae0,
    0x0061_3c50,
    0x0061_41f0,
    0x0061_9df0,
    0x0061_a2d0,
    0x0061_b320,
    0x0064_9f00,
    0x0064_9f70,
    0x0064_9fe0,
    0x0064_a070,
    0x0064_c5a0,
    0x0065_1b30,
    0x0065_7820,
    0x0066_ec80,
    0x0067_0f90,
    0x0067_27b0,
    0x0067_2800,
    0x0067_8610,
    0x0069_3d50,
    0x006a_7ad0,
    0x0070_2640,
    0x0070_52f0,
    0x0070_9470,
    0x0071_9b20,
    0x0075_4d90,
    0x0080_41a0,
    0x0081_5b00,
    0x0082_5c00,
    0x0083_c7b0,
    0x0083_c7e0,
    0x0086_48a0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5f20,
    0x0086_5ff0,
    0x0086_7d60,
    0x0086_7da0,
    0x0087_7a30,
    0x0087_f3d0,
    0x0089_4d60,
    0x008a_61b0,
    0x008a_6650,
    0x008a_7a90,
    0x008a_8e50,
    0x008a_ce90,
    0x008b_06d0,
    0x008b_3bb0,
    0x008b_3c30,
    0x008b_70d0,
    0x008b_b520,
    0x008c_00e0,
    0x008d_8ac0,
    0x0093_36c0,
    0x0093_44a0,
    0x0095_0b00,
    0x0095_0b30,
    0x0095_0bb0,
    0x0096_ae90,
    0x0097_fa10,
    0x0099_62f0,
    0x009a_4320,
    0x009c_8950,
    0x009d_ace0,
    0x00a5_b230,
    0x00a5_bdd0,
    0x00a5_d2c0,
    0x00a5_d510,
    0x00a6_9dd0,
    0x00a6_aa40,
    0x00a6_e870,
    0x00a6_e8e0,
    0x00aa_13e0,
    0x00ad_8780,
    0x00b5_7e30,
    0x00c7_48d0,
    0x00ec_623a,
];
const SEEN_FORMS_CONSTRUCT: u32 = 0x004d_4de0;
const SEEN_FORMS_DESTRUCT: u32 = 0x004d_4eb0;
const SEEN_FORMS_INSERT: u32 = 0x0084_d310;
const SEEN_FORMS_LOOKUP: u32 = 0x0057_c850;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SETTING_STRING: u32 = 0x0040_3df0;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const SET_WORD_AT_4: u32 = 0x006e_cd40;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SINGLETON_011DDF38: u32 = 0x011d_df38;
const SINGLETON_011DEA0C: u32 = 0x011d_ea0c;
const SINGLE_AMMO_OF_SLOT: u32 = 0x0047_4a00;
const SKIN_PARENT_NODE_NAME: u32 = 0x0101_f5f8;
const SKIN_PROPERTY_PREFIX: u32 = 0x0104_a7bc;
const STORE_NOTIFY_004534F0: u32 = 0x0045_34f0;
const STRCMP: u32 = 0x0040_8b20;
const STREAM: u32 = 0x0211_0000;
const STRINGS: u32 = 0x0210_3000;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_OBJECT_TO_CHARS: u32 = 0x0040_3df0;
const TASK_QUEUE_ATTACH_WEAPON: u32 = 0x0087_b360;
const TASK_QUEUE_GETTER: u32 = 0x0045_37b0;
const TEMPORARY_DELETE: u32 = 0x0060_0000;
const TEST_ACTOR_FLAGS: u32 = 0x0046_1580;
const TES_FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const TES_FORM_FORCE_CHANGE: u32 = 0x0048_4b90;
const TES_FORM_GET_FILE: u32 = 0x0048_4e60;
const TES_FORM_SET_TEMPORARY: u32 = 0x0048_4490;
const TES_OBJECT_REFR_CONSTRUCT: u32 = 0x0055_a2f0;
const TES_SINGLETON: u32 = 0x011d_ea10;
const THREAD_VALUE_0047B200: u32 = 0x0047_b200;
const TO_ACTOR_VALUE: u32 = 0x0066_ec10;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_TES_AMMO: u32 = 0x0118_40c4;
const TYPE_TES_BIPED_MODEL_FORM: u32 = 0x0118_3978;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_FULL_NAME: u32 = 0x0118_3158;
const TYPE_TES_HEALTH_FORM: u32 = 0x0118_6c3c;
const TYPE_TES_LEV_ITEM: u32 = 0x0118_6f7c;
const TYPE_TES_NPC: u32 = 0x0118_3a1c;
const TYPE_TES_OBJECT_ARMO: u32 = 0x0118_3a34;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
const TYPE_TES_SCRIPTABLE_FORM: u32 = 0x0118_3254;
const UNSIGNED_MINIMUM: u32 = 0x0042_f5a0;
const USES_TEMPLATE_FLAG: u32 = 0x0047_cd40;
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const VCALL_BASE: u32 = 0x0210_1000;
const VSLOT_GET_FORM_NAME: u32 = 0x130;
const VTABLE: u32 = 0x0200_0000;
const WEAPON_PLAYABLE: u32 = 0x0047_bcf0;
const WEAPON_TYPE_GETTER: u32 = 0x0044_6390;
const WEAPON_VALUE_ID: u32 = 0x008d_85e0;
const WEIGHT_FORM_GET_WEIGHT: u32 = 0x0048_ebc0;
const WORD_AT_0: u32 = 0x0055_9450;
const WORD_AT_4: u32 = 0x0072_6070;
const WORD_AT_8: u32 = 0x0044_ddc0;
const WORD_AT_C: u32 = 0x0084_e3a0;
const X_CAN_NOT_WEAR: u32 = 0x68;
const X_COUNT: u32 = 0x24;
const X_D030: u32 = 0x64;
const X_DEFAULT: u32 = 0x28;
const X_FLOAT: u32 = 0x60;
const X_HAS_LEVELED: u32 = 0x30;
const X_HAS_MODS: u32 = 0x50;
const X_HEALTH: u32 = 0x40;
const X_HOT_KEY: u32 = 0x38;
const X_ITEMS_IN_LIST: u32 = 0x20;
const X_LEVELED_ITEM: u32 = 0x34;
const X_LEVELED_POSITION: u32 = 0x7c;
const X_LOCALS: u32 = 0x4c;
const X_MOD_FLAGS: u32 = 0x54;
const X_ORIGINAL: u32 = 0x3c;
const X_OWNERSHIP: u32 = 0x5c;
const X_OWNER_SET: u32 = 0x78;
const X_POISON: u32 = 0x44;
const X_REFERENCE: u32 = 0x6c;
const X_SAVE_SIZE: u32 = 0x70;
const X_SCRIPT: u32 = 0x48;
const X_SLOT_ACTIVE: u32 = 0x58;
const X_WORN: u32 = 0x2c;
const X_WORN_FLAG: u32 = 0x74;
const INVENTORY_CALLS: &[u32] = &[
    0x0064_3bf0,
    APPLY_FACE_PARAMS,
    0x0043_9410,
    0x0043_fa80,
    0x0048_1c80,
    0x0048_1eb0,
    0x0048_2a90,
    0x0048_b920,
    0x004a_b230,
    0x005f_65d0,
    0x0061_a2d0,
    0x0086_2110,
    0x0086_4980,
    0x0048_4d00,
    0x0048_4d40,
    0x0086_5e50,
    0x0086_5df0,
    0x0087_7a30,
    0x0040_1000,
    0x0040_1170,
    0x0040_13e0,
    0x0040_1460,
    0x0040_3550,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3d30,
    0x0040_3df0,
    0x0040_3e20,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_6d70,
    0x0040_6d90,
    0x0040_8b20,
    0x0040_8da0,
    0x0040_e690,
    0x0040_e980,
    0x0040_fae0,
    0x0040_fe20,
    0x0040_ff60,
    0x0041_0020,
    0x0041_0220,
    0x0041_0360,
    0x0041_1ec0,
    0x0041_21e0,
    0x0041_2380,
    0x0041_2490,
    0x0041_26c0,
    0x0041_27e0,
    0x0041_3f40,
    0x0041_69d0,
    0x0041_8550,
    0x0041_8600,
    0x0041_8660,
    0x0041_86f0,
    0x0041_8720,
    0x0041_8750,
    0x0041_8770,
    0x0041_8800,
    0x0041_8830,
    0x0041_8860,
    0x0041_8ab0,
    0x0041_8ba0,
    0x0041_9700,
    0x0041_9ad0,
    0x0041_9ed0,
    0x0041_9f80,
    0x0041_9fb0,
    0x0041_aa20,
    0x0041_ab70,
    0x0041_aed0,
    0x0041_aef0,
    0x0041_af10,
    0x0041_afd0,
    0x0041_b010,
    0x0041_b2a0,
    0x0041_b320,
    0x0041_c7f0,
    0x0041_c8d0,
    0x0041_c900,
    0x0041_c930,
    0x0041_ca90,
    0x0041_cb10,
    0x0041_cb70,
    0x0041_d000,
    0x0041_d120,
    0x0041_d280,
    0x0041_d8a0,
    0x0042_16f0,
    0x0042_4960,
    0x0042_80f0,
    0x0042_ce10,
    0x0042_ce90,
    0x0042_dde0,
    0x0042_de90,
    0x0042_dec0,
    0x0042_e8c0,
    0x0042_eb40,
    0x0042_eb60,
    0x0042_f5a0,
    0x0043_7bd0,
    0x0043_7bf0,
    0x0043_8170,
    0x0043_81b0,
    0x0043_b1b0,
    0x0043_b230,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_d410,
    0x0043_d4d0,
    0x0043_fad0,
    0x0043_faf0,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_0da0,
    0x0044_1110,
    0x0044_1420,
    0x0044_59e0,
    0x0044_6390,
    0x0044_ddc0,
    0x0045_0f90,
    0x0045_2e90,
    0x0045_3470,
    0x0045_34f0,
    0x0045_37b0,
    0x0045_3a70,
    0x0045_68c0,
    0x0045_bc00,
    0x0045_cec0,
    0x0046_1560,
    0x0046_1580,
    0x0047_02f0,
    0x0047_0470,
    0x0047_5020,
    0x0047_bcf0,
    0x0047_bdd0,
    0x0047_c850,
    0x0047_ca20,
    0x0047_cca0,
    0x0047_ccc0,
    0x0047_cd40,
    0x0047_cd90,
    0x0047_cdd0,
    0x0047_d1a0,
    0x0047_d370,
    0x0047_d390,
    0x0047_d3b0,
    0x0047_d3d0,
    0x0047_d7c0,
    0x0047_d8b0,
    0x0047_dd30,
    0x0047_dd50,
    0x0047_de40,
    0x0047_de70,
    0x0047_dea0,
    0x0047_ded0,
    0x0047_dfe0,
    0x0047_e010,
    0x0047_e040,
    0x0047_e1c0,
    0x0047_e270,
    0x0047_efb0,
    0x0047_f060,
    0x0047_f1e0,
    0x0047_f2d0,
    0x0047_f4c0,
    0x0047_fb50,
    0x0048_0000,
    0x0048_0160,
    0x0048_0180,
    0x0048_0d10,
    0x0048_0d30,
    0x0048_0d90,
    0x0048_1110,
    0x0048_1760,
    0x0048_18b0,
    0x0048_1bb0,
    0x0048_1f10,
    0x0048_26d0,
    0x0048_2720,
    0x0048_2910,
    0x0048_29c0,
    0x0048_2b00,
    0x0048_3710,
    0x0048_39c0,
    0x0048_4490,
    0x0048_4ab0,
    0x0048_4b90,
    0x0048_4ce0,
    0x0048_4d20,
    0x0048_4e60,
    0x0048_5d50,
    0x0048_70f0,
    0x0048_7240,
    0x0048_73d0,
    0x0048_cce0,
    0x0049_3bb0,
    0x0049_6940,
    0x0049_97b0,
    0x004a_ae30,
    0x004a_c110,
    0x004a_d050,
    0x004a_d270,
    0x004a_dda0,
    0x004a_ddc0,
    0x004b_ca60,
    0x004b_e060,
    0x004b_e180,
    0x004b_e930,
    0x004b_f0e0,
    0x004b_fba0,
    0x004b_ffb0,
    0x004c_0bd0,
    0x004c_0bf0,
    0x004c_0cd0,
    0x004c_29a0,
    0x004c_3380,
    0x004c_37d0,
    0x004c_69f0,
    0x004c_8f30,
    0x004c_94d0,
    0x004c_bbc0,
    0x004e_4620,
    0x004e_a950,
    0x004e_af60,
    0x004f_1540,
    0x004f_3200,
    0x004f_8960,
    0x004f_d3c0,
    0x0050_0940,
    0x0050_2430,
    0x0050_3650,
    0x0050_5000,
    0x0050_d100,
    0x0050_eaa0,
    0x0050_f9a0,
    0x0050_f9c0,
    0x0052_aa80,
    0x0053_7bd0,
    0x0054_6a40,
    0x0054_6ca0,
    0x0054_95f0,
    0x0055_85e0,
    0x0055_9450,
    0x0055_a2f0,
    0x0056_5210,
    0x0056_53d0,
    0x0056_6950,
    0x0056_7770,
    0x0056_7790,
    0x0056_7ad0,
    0x0056_fac0,
    0x0057_1760,
    0x0057_1b50,
    0x0058_db10,
    0x0059_8040,
    0x005a_5f40,
    0x005a_bf60,
    0x005a_c1e0,
    0x005a_c750,
    0x005b_5e40,
    0x005b_8fc0,
    0x005c_90d0,
    0x005d_1070,
    0x005d_43c0,
    0x005d_9f90,
    0x005d_9ff0,
    0x005d_d560,
    0x005d_d590,
    0x005d_d6f0,
    0x005e_58f0,
    0x005f_0cc0,
    0x005f_0d60,
    0x005f_1230,
    0x005f_1f30,
    0x005f_1fd0,
    0x005f_20a0,
    0x0060_1c70,
    0x0060_2130,
    0x0060_2150,
    0x0060_3ad0,
    0x0060_3b50,
    0x0060_3be0,
    0x0060_41d0,
    0x0060_4780,
    0x0060_47a0,
    0x0060_53f0,
    0x0060_5d20,
    0x0060_5d50,
    0x0060_61b0,
    0x0060_62e0,
    0x0060_6820,
    0x0060_72c0,
    0x0060_7310,
    0x0060_7350,
    0x0060_8d80,
    0x0060_b370,
    0x0060_ba10,
    0x0060_ba40,
    0x0060_bae0,
    0x0061_30e0,
    0x0062_86d0,
    0x0062_9ab0,
    0x0063_3c90,
    0x0063_f7b0,
    0x0064_3c20,
    0x0064_c5a0,
    0x0065_1b30,
    0x0065_21f0,
    0x0065_3270,
    0x0065_7820,
    0x0066_b0d0,
    0x0066_ec10,
    0x0066_ef20,
    0x0066_ef50,
    0x0067_0f90,
    0x0067_27b0,
    0x0067_2800,
    0x0067_8610,
    0x0068_15c0,
    0x0069_3d50,
    0x006a_7ad0,
    0x006e_cd40,
    0x0070_2640,
    0x0070_2680,
    0x0070_37c0,
    0x0070_5000,
    0x0070_5020,
    0x0070_52f0,
    0x0070_9470,
    0x0071_9b20,
    0x0072_6070,
    0x0075_4d90,
    0x0076_b630,
    0x007a_f430,
    0x007c_b2e0,
    0x0080_41a0,
    0x0081_5b00,
    0x0082_56d0,
    0x0082_5c00,
    0x0083_c7b0,
    0x0083_c7e0,
    0x0084_e3a0,
    0x0085_79b0,
    0x0085_79e0,
    0x0086_48a0,
    0x0086_4a60,
    0x0086_5f20,
    0x0086_5ff0,
    0x0086_7d60,
    0x0086_7da0,
    0x0087_b360,
    0x0087_b3b0,
    0x0087_f3d0,
    0x0088_c830,
    0x0088_d7d0,
    0x0089_3530,
    0x0089_4d60,
    0x008a_1710,
    0x008a_61b0,
    0x008a_6650,
    0x008a_7a90,
    0x008a_8e50,
    0x008a_ce90,
    0x008a_dcf0,
    0x008b_06d0,
    0x008b_0b00,
    0x008b_0bd0,
    0x008b_3bb0,
    0x008b_3c30,
    0x008b_70d0,
    0x008b_b520,
    0x008b_c9d0,
    0x008c_00e0,
    0x008c_7aa0,
    0x008d_6f30,
    0x008d_8520,
    0x008d_85e0,
    0x008d_f040,
    0x008f_21d0,
    0x0093_36c0,
    0x0093_44a0,
    0x0094_42e0,
    0x0094_4300,
    0x0095_0b00,
    0x0095_0b30,
    0x0095_0bb0,
    0x0096_11e0,
    0x0096_6a70,
    0x0096_a2d0,
    0x0096_a610,
    0x0097_fa10,
    0x0099_62f0,
    0x009a_4320,
    0x009d_ace0,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_a040,
    0x00aa_13e0,
    0x00ad_8780,
    0x00ec_43fb,
    0x00ec_623a,
    0x00ec_62c0,
    0x00ec_7ec0,
];

macro_rules! read_word {
    ($e:expr, $addr:expr, $off:expr) => {
        $e.register_double($addr, |e, a| returns(e.mem.u32(a[0] + $off)))
    };
}
type Written = Rc<RefCell<Vec<(char, Vec<u8>)>>>;
struct HeadWorld {
    npc: Ptr<TESNPC>,
    actor: u32,
}
struct FaceNodes {
    root: u32,
    biped: u32,
    skinned: u32,
    head: u32,
    parts: [u32; 2],
}
struct HeadLoad {
    this: Ptr<TESNPC>,
    actor: u32,
    biped: u32,
}
struct SaveLoadWorld {
    npc: Ptr<TESNPC>,
    buffer: u32,
    bytes: Rc<RefCell<std::collections::VecDeque<Vec<u8>>>>,
    ids: Rc<RefCell<std::collections::VecDeque<u32>>>,
}
struct EyeWorld {
    npc: Ptr<TESNPC>,
    left: u32,
}
struct ActivateWorld {
    this: Ptr<TESNPC>,
    target: u32,
    activator: u32,
}
fn world(e: &mut Engine) {
    npc_engine(e);
    for addr in SECOND_CALLEES {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn npc_engine(e: &mut Engine) {
    for addr in EXTERNAL_CALLEES {
        if addr != 0x0040_1000 {
            e.register_double(addr, |_, _| Ret::default());
        }
    }

    e.register_double(GET_WORD_AT_4, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(GET_WORD_AT_20, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(GET_FORM_TYPE, |e, a| ret(e.mem.u8(a[0] + 4) as u32));
    e.register_double(TEST_ACTOR_FLAGS, |e, a| {
        ret((e.mem.u32(a[0] + 4) & a[1] != 0) as u32)
    });
    e.register_double(GET_SEX, |e, a| {
        if e.mem.u8(a[0] + 4) == 0x2a {
            ret((e.mem.u32(a[0] + 0x34) & 1 != 0) as u32)
        } else {
            ret(u32::MAX)
        }
    });
    e.register_double(NPC_GET_RACE, |e, a| ret(e.mem.u32(a[0] + 0x110)));
    e.register_double(GET_FORM_ID, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register_double(NPC_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 0x130)));
    e.register_double(NPC_GET_DATA, |_, a| ret(a[0] + 0x114));
    e.register_double(NPC_GET_HEAD_PARTS, |_, a| ret(a[0] + 0x1dc));
    e.register_double(NPC_GET_HAIR_LENGTH, |e, a| {
        ret_float(e.mem.f32(a[0] + 0x1bc))
    });
    e.register_double(NPC_GET_EYE_COLOR, |e, a| ret(e.mem.u32(a[0] + 0x1c0)));
    e.register_double(NPC_GET_HAIR_COLOR, |e, a| ret(e.mem.u32(a[0] + 0x1d8)));
    e.register_double(NPC_FACE_COORD_POINTER, |e, a| {
        let alternate = e.mem.u32(a[0] + 0x1b4);
        ret(if alternate != 0 {
            alternate
        } else {
            a[0] + 0x134
        })
    });
    e.register_double(GET_FIRST_WORD, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(LIST_NODE_SELF, |_, a| ret(a[0]));
    e.register_double(LIST_NODE_IS_EMPTY, |e, a| {
        ret((e.mem.u32(a[0] + 4) == 0 && e.mem.u32(a[0]) == 0) as u32)
    });
    e.register_double(0x0094_4300, |e, a| ret_float(e.mem.f32(a[0] + 0x1f4)));
    e.register_double(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register_double(NPC_MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        ret(a[0])
    });
    e.register_double(STRCMP, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        ret(match first.cmp(&second) {
            std::cmp::Ordering::Less => u32::MAX,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })
    });
    e.register_double(NPC_RT_DYNAMIC_CAST, |_, a| ret(a[0]));
    e.register_double(NPC_FTOL, |_, a| {
        let value = f64::take(a, &mut 0);
        ret(value as i32 as u32)
    });
    e.register_double(GET_TEMPLATE_FORM, |e, a| ret(e.mem.u32(a[0] + 0x24)));
    e.register_double(PROCESS_OF_ACTOR, |e, a| ret(e.mem.u32(a[0] + 0x68)));
    e.register_double(0x0044_ddc0, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register_double(FILE_NAME, |_, a| ret(a[0] + 0x20));
    e.register_double(SET_WORD_AT_4, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(GET_LEVEL, |e, a| ret(e.mem.u16(a[0] + 8) as u32));
    e.register_double(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(NI_POINTER_ASSIGN_POINTER, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(a[0])
    });
    e.register_double(NI_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(GET_INT_SETTING_VALUE, |_, a| ret(a[0] + 4));
    e.register_double(GET_FLOAT_SETTING_VALUE, |_, a| ret(a[0] + 4));
    e.register_double(GET_BOOL_SETTING_VALUE, |_, a| ret(a[0] + 4));

    e.map(0x0101_0000, 0x11000);
    e.map(0x0104_a000, 0x1000);
    e.map(0x0119_9000, 0x2000);
    e.map(0x011c_0000, 0x30000);
    e.set_global(NPC_ZERO_DOUBLE, 0.0f64);
    e.set_global(NPC_ONE_DOUBLE, 1.0f64);
}

fn ret_float(value: f32) -> Ret {
    value.into_ret()
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .map(|l| {
            l.iter()
                .filter(|c| c.0 == addr)
                .map(|c| c.1.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn old_load_world(e: &mut Engine) -> SaveLoadWorld {
    let w = save_load_world(e, 0, 0);
    let queue = w.bytes.clone();
    e.register_double(0x0048_4d00, move |e, a| {
        let next = queue.borrow_mut().pop_front().expect("a queued load");
        assert!(next.len() as u32 <= a[2]);
        e.mem.write(a[1], &next);
        Ret::default()
    });
    let queue = w.ids.clone();
    e.register_double(0x0048_4d40, move |e, a| {
        let id = queue.borrow_mut().pop_front().expect("a queued id");
        e.mem.set_u32(a[1], id);
        Ret::default()
    });
    w
}

fn save_load_world(e: &mut Engine, flags: u32, version: u32) -> SaveLoadWorld {
    world(e);
    let npc = new_npc(e);
    e.set(npc, TESNPC::iFormID, 0x0777_0001);
    let buffer = object_with(e, 0x0c30_0000, &[(0, version)]);
    set_change_flags(e, 0, flags);
    matrix_storage(e, 1, 2);
    let bytes: Rc<RefCell<std::collections::VecDeque<Vec<u8>>>> =
        Rc::new(RefCell::new(Default::default()));
    let queue = bytes.clone();
    e.register_double(0x0086_4980, move |e, a| {
        let next = queue.borrow_mut().pop_front().expect("a queued load");
        assert!(next.len() as u32 <= a[2], "{} > {}", next.len(), a[2]);
        e.mem.write(a[1], &next);
        Ret::default()
    });
    let ids: Rc<RefCell<std::collections::VecDeque<u32>>> =
        Rc::new(RefCell::new(Default::default()));
    let queue = ids.clone();
    e.register_double(0x0086_48a0, move |_, _| {
        ret(queue.borrow_mut().pop_front().expect("a queued form id"))
    });
    e.register_double(LOOKUP_FORM, |_, a| ret(a[0]));
    SaveLoadWorld {
        npc,
        buffer,
        bytes,
        ids,
    }
}

fn matrix_storage(e: &mut Engine, width: u32, height: u32) {
    npc_returns(e, 0x0096_11e0, width);
    npc_returns(e, 0x0044_1110, height);
    e.register_double(MATRIX_ITERATOR_AT, |_, a| ret(a[0] + a[2] * 8));
    e.register_double(ITERATOR_ELEMENT, |_, a| ret(a[0] + a[1] * 4));
}

fn npc_returns(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| ret(value));
}

fn object_with(e: &mut Engine, table: u32, slots: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(0x400);
    let size = slots.iter().map(|s| s.0).max().unwrap_or(0) + 4;
    e.map(table, size);
    for &(offset, value) in slots {
        let target = table + 0x1000 + offset;
        e.mem.set_u32(table + offset, target);
        npc_returns(e, target, value);
    }
    e.mem.set_u32(object, table);
    object
}

fn set_change_flags(e: &mut Engine, loaded: u32, saved: u32) {
    npc_returns(e, 0x0042_ce30, 1);
    npc_returns(e, 0x0042_8110, 2);
    e.register_double(0x0042_80f0, move |_, a| {
        let flags = if a[0] == 1 { loaded } else { saved };
        ret((flags & a[1] != 0) as u32)
    });
}

fn new_npc(e: &mut Engine) -> Ptr<TESNPC> {
    let npc: Ptr<TESNPC> = e.new_object();
    e.set(npc, TESNPC::cFormType, 0x2a);
    npc
}

fn extra(e: &mut Engine) -> u32 {
    let x = e.mem.alloc(0x80);
    e.mem.set_u32(x, VTABLE);
    e.mem.set_f32(x + X_HEALTH, -1.0);
    e.mem.set_f32(x + X_FLOAT, -1.0);
    x
}

fn tx2(e: &mut Engine) {
    tx(e);
    e.register_double(CONTAINER_OBJECT_LIST, |e, a| {
        returns(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 8) })
    });
    e.register_double(CONTAINER_COUNT, |e, a| {
        let mut sum = 0u32;
        let mut node = if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 8) };
        while node != 0 && e.mem.u32(node) != 0 {
            let record = e.mem.u32(node);
            if e.mem.u32(record + 4) == a[1] {
                sum = sum.wrapping_add(e.mem.u32(record));
            }
            node = e.mem.u32(node + 4);
        }
        returns(sum)
    });
    e.register_double(CONTAINER_HAS_FORM, |e, a| {
        let mut node = if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 8) };
        while node != 0 && e.mem.u32(node) != 0 {
            let record = e.mem.u32(node);
            if e.mem.u32(record + 4) == a[1] {
                return returns(1);
            }
            node = e.mem.u32(node + 4);
        }
        returns(0)
    });
    e.register_double(IS_GOLD, |e, a| {
        returns((e.mem.u8(a[0] + F_TYPE) == 0x1e) as u32)
    });
    e.register_double(ITEM_CHANGE_CONSTRUCT_EMPTY, |_, a| returns(a[0]));
    e.register_double(IS_MENU_VISIBLE, |_, _| returns(0));
    e.register_double(EXTRA_SET_OWNER, |e, a| {
        e.mem.set_u32(a[0] + X_OWNERSHIP, a[1]);
        Ret::default()
    });
    e.register_double(EXTRA_GET_BY_TYPE, |_, _| returns(0));
    e.register_double(REFERENCE_GET_OWNER, |_, _| returns(0x4242));
    e.register_double(vcall_address(0x190), |_, _| Ret::default());
    e.register_double(EXTRA_COPY_FOR_REFERENCE, |e, a| {
        for offset in [4, X_COUNT, X_ITEMS_IN_LIST, X_HOT_KEY] {
            let word = e.mem.u32(a[1] + offset);
            e.mem.set_u32(a[0] + offset, word);
        }
        Ret::default()
    });
    for address in [EXTRA_FN_0041D000, EXTRA_FN_0041B010, SET_ACTION_FLAG] {
        stub(e, address);
    }
}

fn stub(e: &mut Engine, address: u32) {
    e.register_double(address, |_, _| Ret::default());
}

fn tx(e: &mut Engine) {
    equip_engine(e);
    e.map(0x0102_0000, 0x2000);
    e.set_global(NEAR_FULL_HEALTH, 0.99f64);
    e.register_double(ITEM_SET_NUMBER, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(REFERENCE_BASE_FORM, |e, a| returns(e.mem.u32(a[0] + 0x20)));
    e.register_double(UNSIGNED_MINIMUM, |_, a| returns(a[0].min(a[1])));
    e.register_double(REFERENCE_PERSISTS, |e, a| returns(e.mem.u32(a[0] + 0x24)));
    e.register_double(REFERENCE_SCALE, |_, _| returns_float(1.5));
    e.register_double(EXTRA_GET_AMMO, |e, a| returns(e.mem.u32(a[0] + 0x78)));
    e.register_double(LIST_COUNT_NONNULL, |e, a| {
        let mut node = a[0];
        let mut count = 0;
        while node != 0 {
            if e.mem.u32(node) != 0 {
                count += 1;
            }
            node = e.mem.u32(node + 4);
        }
        returns(count)
    });
    for address in [
        EXTRA_SET_SCALE,
        EXTRA_SET_REFERENCE,
        EXTRA_SET_AMMO,
        REFR_SET_HEALTH,
        EXTRA_COPY_LIST_FOR_CONTAINER,
        EXTRA_REMOVE_OWNERSHIP,
    ] {
        stub(e, address);
    }
    e.register_double(KEY_STATE_TEST_041D, |_, _| returns(0));
    e.register_double(KEY_STATE_TEST_0435, |_, _| returns(0));
    e.register_double(vcall_address(FORM_NAME_SLOT), |_, a| returns(a[0] + 1));
}

fn returns(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn vcall_address(slot: u32) -> u32 {
    VCALL_BASE + slot
}

fn equip_engine(e: &mut Engine) {
    more(e);
    e.register_double(vcall_address(0x100), |_, _| returns(0));
    e.register_double(vcall_address(0x468), |_, _| Ret::default());
    e.register_double(vcall_address(0x6e4), |_, _| Ret::default());
    e.register_double(vcall_address(0x48), |_, _| Ret::default());
    e.register_double(REFR_HAS_CONTAINER, |_, a| returns(a[0] + 0x10));
    e.register_double(CONTAINER_COUNT, |e, _| returns(e.mem.u32(LOOKUP_CELL + 8)));
    e.register_double(REFR_CONSTRUCT, |_, a| returns(a[0]));
    e.register_double(GET_FORM_AS_BIPED_MODEL, |_, _| returns(0));
    e.register_double(BIPED_IS_POWER_ARMOR, |e, a| {
        returns((e.mem.u8(a[0] + 8) & 0x20 != 0) as u32)
    });
    e.register_double(BIPED_FLAG_FOUR, |e, a| {
        returns((e.mem.u8(a[0] + 8) & 4 != 0) as u32)
    });
    e.register_double(ACTOR_PROCESS, |e, a| returns(e.mem.u32(a[0] + 0x68)));
    e.register_double(ACTOR_GET_ANIMATION, |e, a| returns(e.mem.u32(a[0] + 0x6c)));
    e.register_double(ACTOR_LIGHTING_ARGUMENT, |_, _| returns(0x9999));
    e.register_double(FORM_WEIGHT_FIELD, |_, _| returns_float(2.5));
    e.register_double(PREDICATE_008C7AA0, |e, _| {
        returns(e.mem.u8(LOG_FLAG + 4) as u32)
    });
    e.register_double(THREAD_VALUE_0047B200, |e, _| {
        returns(e.mem.u32(LOG_FLAG + 8))
    });
    e.register_double(TASK_QUEUE_GETTER, |_, _| returns(0x7777));
    e.register_double(vcall_address(0x1d0), |_, _| returns(0x55));
    e.mem.set_u32(PLAYER, BIG_VTABLE);
}

fn more(e: &mut Engine) {
    logged(e);
    e.map(0x011c_0000, 0x2_0000);
    e.map(0x0210_0000, 0x4_0000);
    let slots: Vec<u32> = (0..0x200).map(|i| VCALL_BASE + 4 * i).collect();
    e.put_vtable(BIG_VTABLE, &slots);
    e.set_global(SAVE_LOAD_GAME_GLOBAL, SAVE_OBJECT);
    e.set_global(PLAYER_GLOBAL, PLAYER);
    for address in [
        SCOPE_GUARD_OPEN,
        SCOPE_GUARD_CLOSE,
        ERROR_LOG,
        SAVE_LOAD_LOG,
        ITEM_CHANGE_DELETE,
        OPERATOR_DELETE,
        FAST_ITERATOR_DESTRUCT,
        EXTRA_AFTER_LOAD_GAME,
        EXTRA_AFTER_LOAD_GAME_BUFFER,
        EXTRA_SAVE_GAME_BUFFER,
        EXTRA_LOAD_GAME_BUFFER,
        SAVE_BUFFER_SAVE_FORM_ID,
        SAVE_BUFFER_SAVE_DATA,
        SAVE_BUFFER_END_SIZED,
        FORM_SET_TEMPORARY,
        REFERENCE_FORM_NOTIFY,
        ACTOR_RELOAD_TARGETS,
        ACTOR_INIT_LIGHTING,
        ANIMATION_STORE_FLOAT,
        PLAYER_STORE_FORM,
        REFR_UPDATE_WEAPON,
        TASK_QUEUE_ATTACH_WEAPON,
        STORE_NOTIFY_004534F0,
        HANDLE_ENTRY_POINT,
    ] {
        stub(e, address);
    }

    e.register_double(OPERATOR_NEW, |e, a| returns(e.mem.alloc(a[0].max(0x80))));
    e.register_double(LIST_CONTAINS, |e, a| {
        let mut node = a[0];
        let wanted = e.mem.u32(a[1]);
        while node != 0 && e.mem.u32(node) != wanted {
            node = e.mem.u32(node + 4);
        }
        returns((node != 0) as u32)
    });
    e.register_double(LIST_IS_EMPTY, |e, a| {
        returns((e.mem.u32(a[0] + 4) == 0 && e.mem.u32(a[0]) == 0) as u32)
    });
    e.register_double(EXTRA_COMPARE_LIST, |_, a| returns((a[0] != a[1]) as u32));
    e.register_double(EXTRA_COPY_LIST, |e, a| {
        e.mem.set_u32(a[0] + 0x14, a[1]);
        let count = e.mem.u32(a[1] + X_COUNT);
        e.mem.set_u32(a[0] + X_COUNT, count);
        Ret::default()
    });
    e.register_double(EXTRA_SET_COUNT, |e, a| {
        e.mem.set_u32(a[0] + X_COUNT, a[1] & 0xffff);
        Ret::default()
    });
    e.register_double(EXTRA_SET_WORN, |e, a| {
        e.mem.set_u32(a[0] + X_WORN, a[1]);
        e.mem.set_u32(a[0] + X_WORN_FLAG, a[2]);
        Ret::default()
    });
    e.register_double(EXTRA_SET_CAN_NOT_WEAR, |e, a| {
        e.mem.set_u32(a[0] + X_CAN_NOT_WEAR, a[1]);
        Ret::default()
    });
    read_word!(e, EXTRA_GET_CAN_NOT_WEAR, X_CAN_NOT_WEAR);
    e.register_double(EXTRA_REMOVE_HOT_KEY, |e, a| {
        e.mem.set_u32(a[0] + X_HOT_KEY, 0xff);
        Ret::default()
    });
    e.register_double(EXTRA_SET_HOT_KEY, |e, a| {
        e.mem.set_u32(a[0] + X_HOT_KEY, a[1]);
        Ret::default()
    });
    read_word!(e, EXTRA_GET_REFERENCE_POINTER, X_REFERENCE);
    read_word!(e, EXTRA_GET_SAVE_SIZE, X_SAVE_SIZE);
    e.register_double(FORM_ID, |e, a| returns(e.mem.u32(a[0] + 0xc)));
    e.register_double(LOOKUP_FORM_BY_ID, |e, _| returns(e.mem.u32(LOOKUP_CELL)));
    e.register_double(REFR_EXTRA_LIST, |_, a| returns(a[0] + 0x40));
    e.register_double(EXTRA_GET_CONTAINER_CHANGES, |e, a| {
        returns(e.mem.u32(a[0] + 0x1c))
    });
    e.register_double(EXTRA_SET_CONTAINER_CHANGES, |e, a| {
        e.mem.set_u32(a[0] + 0x1c, a[1]);
        Ret::default()
    });

    e.register_double(USE_SAVE_GAME_BLOCKS, |e, a| returns(e.mem.u32(a[0] + 0x20)));
    e.register_double(SAVE_POSITION, |e, a| returns(e.mem.u32(a[0] + 0x14)));
    e.register_double(CURRENT_SAVE_FORM, |e, a| returns(e.mem.u32(a[0] + 0x88)));
    e.register_double(CURRENT_LOAD_FORM, |e, a| returns(e.mem.u32(a[0] + 0x84)));
    e.register_double(LOAD_VERSION, |e, a| returns(e.mem.u8(a[0] + 0x80) as u32));
    e.register_double(FLAG_BYTE_ADDRESS, |_, _| returns(LOG_FLAG));
    for address in [SAVE_BYTES, SAVE_NUMERIC_ID] {
        e.register_double(address, |e, a| {
            let position = e.mem.u32(a[0] + 0x14);
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(position, &bytes);
            e.mem.set_u32(a[0] + 0x14, position + a[2]);
            Ret::default()
        });
    }
    for address in [LOAD_BYTES, LOAD_NUMERIC_ID] {
        e.register_double(address, |e, a| {
            let position = e.mem.u32(a[0] + 0x14);
            let bytes = e.mem.bytes(position, a[2]);
            e.mem.write(a[1], &bytes);
            e.mem.set_u32(a[0] + 0x14, position + a[2]);
            Ret::default()
        });
    }
    e.register_double(EXTRA_SAVE_GAME, |e, a| {
        let position = e.mem.u32(SAVE_OBJECT + 0x14);
        e.mem.write(position, &[0xee, 0xee, 0xee]);
        e.mem.set_u32(SAVE_OBJECT + 0x14, position + 3);
        assert_eq!((a[1], a[2]), (0, 0));
        Ret::default()
    });
    e.register_double(EXTRA_LOAD_GAME, |e, a| {
        let position = e.mem.u32(SAVE_OBJECT + 0x14);
        e.mem.set_u32(a[0] + 0x14, position);
        e.mem.set_u32(SAVE_OBJECT + 0x14, position + 3);
        Ret::default()
    });

    e.register_double(SAVE_BUFFER_START_SIZED, |_, _| returns(0x77));
    e.register_double(LOAD_BUFFER_LOAD_FORM_ID, |_, _| returns(0x1234));
    e.register_double(LOAD_BUFFER_LOAD_SIZED, |e, _| {
        returns(e.mem.u32(SAVE_OBJECT + 0x30))
    });
    e.register_double(LOAD_BUFFER_LOAD_DATA, |e, a| {
        e.mem.set_u32(a[1], 7);
        Ret::default()
    });

    e.register_double(HOT_KEY_TABLE_ENTRY, |_, a| returns(a[0] + 0x100 + 4 * a[1]));
    e.register_double(HOT_KEY_TABLE_SET, |e, a| {
        let value = e.mem.u32(a[2]);
        e.mem.set_u32(a[0] + 0x100 + 4 * a[1], value);
        Ret::default()
    });
    e.register_double(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });

    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        returns(match (a[2], a[3]) {
            (_, TYPE_TES_OBJECT_WEAP) => e.mem.u32(CAST_TABLE),
            (_, TYPE_TES_ENCHANTABLE_FORM) => e.mem.u32(CAST_TABLE + 4),
            (_, TYPE_TES_HEALTH_FORM) => e.mem.u32(CAST_TABLE + 8),
            (_, TYPE_TES_BIPED_MODEL_FORM) => e.mem.u32(CAST_BIPED),
            (_, TYPE_TES_NPC) => e.mem.u32(CAST_NPC),
            (_, TYPE_TES_FULL_NAME) => e.mem.u32(CAST_FULL_NAME),
            (TYPE_TES_FORM, TYPE_TES_BOUND_OBJECT) => e.mem.u32(CAST_BOUND),
            other => panic!("unexpected cast {other:08x?}"),
        })
    });
}

fn logged(e: &mut Engine) {
    engine(e);
}

fn engine(e: &mut Engine) {
    started(e);
    e.map(0x0101_0000, 0x10000);
    e.set_global(MINUS_ONE_FLOAT, -1.0f32);
    e.set_global(MINUS_ONE_DOUBLE, -1.0f64);
    e.set_global(HUNDRED_FLOAT, 100.0f32);
    e.set_global(HUNDRED_DOUBLE, 100.0f64);
    e.set_global(HALF_DOUBLE, 0.5f64);
    e.set_global(PRICE_STEP, 0.1f32);
    e.map(0x0200_0000, 0x4000);
    let mut slots = vec![0u32; 20];
    slots[0] = DESTRUCTOR;
    slots[4] = BASE_HEALTH;
    slots[18] = OWNER_NOTIFY;
    e.put_vtable(VTABLE, &slots);
    stub(e, DESTRUCTOR);
    stub(e, OWNER_NOTIFY);
    e.register_double(BASE_HEALTH, |e, a| returns(e.mem.u32(a[0] + F_HEALTH)));

    e.register_double(0x0068_15c0, |_, a| returns(a[0]));
    e.register_double(WORD_AT_4, |e, a| returns(e.mem.u32(a[0] + 4)));
    e.register_double(WORD_AT_8, |e, a| returns(e.mem.u32(a[0] + 8)));
    e.register_double(WORD_AT_0, |e, a| returns(e.mem.u32(a[0])));
    e.register_double(FORM_TYPE, |e, a| returns(e.mem.u8(a[0] + F_TYPE) as u32));
    e.register_double(OPERATOR_NEW, |e, a| returns(e.mem.alloc(a[0])));
    e.register_double(LIST_NODE_CONSTRUCT, |_, a| returns(a[0]));
    e.register_double(EXTRA_DATA_LIST_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], VTABLE);
        returns(a[0])
    });
    e.register_double(EXTRA_DATA_LIST_DUPLICATE, |e, a| {
        e.mem.set_u32(a[0], VTABLE);
        e.mem.set_u32(a[0] + 0x14, a[1]);
        Ret::default()
    });
    e.register_double(LIST_ADD, |e, a| {
        let item = e.mem.u32(a[1]);
        if e.mem.u32(a[0]) == 0 {
            e.mem.set_u32(a[0], item);
        } else {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            let next = e.mem.u32(a[0] + 4);
            e.mem.set_u32(node + 4, next);
            e.mem.set_u32(a[0] + 4, node);
        }
        Ret::default()
    });
    e.register_double(LIST_ADD_TAIL, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut last = a[0];
        while e.mem.u32(last + 4) != 0 {
            last = e.mem.u32(last + 4);
        }
        if e.mem.u32(last) == 0 {
            e.mem.set_u32(last, item);
        } else {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(last + 4, node);
        }
        Ret::default()
    });
    e.register_double(LIST_REMOVE, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut previous = a[0];
        let mut node = a[0];
        while node != 0 && e.mem.u32(node) != item {
            previous = node;
            node = e.mem.u32(node + 4);
        }
        if node == a[0] {
            let next = e.mem.u32(node + 4);
            if next != 0 {
                let next_item = e.mem.u32(next);
                let next_next = e.mem.u32(next + 4);
                e.mem.set_u32(node, next_item);
                e.mem.set_u32(node + 4, next_next);
            } else {
                e.mem.set_u32(node, 0);
            }
        } else if node != 0 {
            let next = e.mem.u32(node + 4);
            e.mem.set_u32(previous + 4, next);
        }
        Ret::default()
    });
    e.register_double(FTOL, |_, a| Ret {
        eax: (word_arg(a, 0).trunc() as i32) as u32,
        ..Ret::default()
    });
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        returns(match a[3] {
            TYPE_TES_OBJECT_WEAP => e.mem.u32(CAST_TABLE),
            TYPE_TES_ENCHANTABLE_FORM => e.mem.u32(CAST_TABLE + 4),
            TYPE_TES_HEALTH_FORM => e.mem.u32(CAST_TABLE + 8),
            other => panic!("unexpected cast target {other:08x}"),
        })
    });

    read_word!(e, EXTRA_IS_DEFAULT_FOR_CONTAINER, X_DEFAULT);
    read_word!(e, EXTRA_GET_WORN, X_WORN);
    read_word!(e, EXTRA_GET_COUNT, X_COUNT);
    read_word!(e, EXTRA_HAS_LEVELED_ITEM, X_HAS_LEVELED);
    read_word!(e, EXTRA_GET_LEVELED_ITEM, X_LEVELED_ITEM);
    read_word!(e, EXTRA_GET_ORIGINAL_REFERENCE, X_ORIGINAL);
    read_word!(e, EXTRA_ITEMS_IN_LIST, X_ITEMS_IN_LIST);
    read_word!(e, EXTRA_GET_HOT_KEY, X_HOT_KEY);
    read_word!(e, EXTRA_GET_POISON, X_POISON);
    read_word!(e, EXTRA_GET_SCRIPT, X_SCRIPT);
    read_word!(e, EXTRA_GET_SCRIPT_LOCALS, X_LOCALS);
    read_word!(e, EXTRA_HAS_WEAPON_MODS, X_HAS_MODS);
    read_word!(e, EXTRA_GET_WEAPON_MOD_FLAGS, X_MOD_FLAGS);
    read_word!(e, EXTRA_GET_OWNERSHIP, X_OWNERSHIP);
    read_word!(e, EXTRA_TEST_D030, X_D030);
    e.register_double(EXTRA_GET_WEAPON_MOD_SLOT_ACTIVE, |e, a| {
        returns((e.mem.u32(a[0] + X_SLOT_ACTIVE) & a[1] != 0) as u32)
    });
    e.register_double(EXTRA_GET_HEALTH, |e, a| {
        returns_float(e.mem.f32(a[0] + X_HEALTH))
    });
    e.register_double(EXTRA_GET_FLOAT_EXTRA, |e, a| {
        returns_float(e.mem.f32(a[0] + X_FLOAT))
    });
    e.register_double(EXTRA_SET_HEALTH, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        Ret::default()
    });
    e.register_double(EXTRA_SET_HEALTH_NEW, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        Ret::default()
    });
    e.register_double(EXTRA_SET_IS_MODDING, |e, a| {
        e.mem.set_u32(a[0] + 0x0c, a[1]);
        Ret::default()
    });
    for address in [
        EXTRA_REMOVE_ALL,
        EXTRA_REMOVE_COUNT,
        EXTRA_REMOVE_ORIGINAL_REFERENCE,
        EXTRA_REMOVE_EXTRA,
        EXTRA_REMOVE_HEALTH,
        EXTRA_REMOVE_IS_MODDING,
        EXTRA_REMOVE_POISON,
        EXTRA_SET_RANK,
        EXTRA_COPY_FROM,
        LIST_CLEAR,
        LIST_DESTROY,
    ] {
        stub(e, address);
    }

    read_word!(e, GET_FORM_AS_HEALTH_FORM, F_HEALTH_FORM);
    read_word!(e, GET_FORM_HEALTH, F_HEALTH);
    read_word!(e, GET_FORM_VALUE, F_VALUE);
    e.register_double(ENCHANTABLE_FORM_VALUE, |e, a| {
        returns(e.mem.u16(a[0] + F_ENCHANT_VALUE) as u32)
    });
    e.register_double(FLOAT_MIN, |_, a| {
        returns_float(f32::from_bits(a[0]).min(f32::from_bits(a[1])))
    });
    e.register_double(CALC_ITEM_PRICE, |_, a| {
        returns_float(f32::from_bits(a[0]) * f32::from_bits(a[1]) / 100.0)
    });
    e.register_double(CALC_WEAPON_DAMAGE, |_, a| {
        returns_float(f32::from_bits(a[2]) * f32::from_bits(a[3]))
    });
    e.register_double(CALC_ARMOR_RATING, |_, a| {
        returns_float(a[0] as f32 * f32::from_bits(a[1]))
    });
    e.register_double(ARMOR_RATING_FLOAT, |e, a| {
        returns_float(e.mem.f32(a[0] + F_RATING))
    });
    e.register_double(ROUND_ARMOR_RESULT, |_, a| {
        returns_float(f32::from_bits(a[0]) * 2.0)
    });
}

fn word_arg(a: &[u32], i: usize) -> f64 {
    f64::from_bits(a[i] as u64 | (a[i + 1] as u64) << 32)
}

fn returns_float(value: f32) -> Ret {
    Ret {
        st0: value as f64,
        ..Ret::default()
    }
}

fn usable_shapes(e: &mut Engine) -> u32 {
    let usable = object_with(e, 0x0c64_0000, &[(0xfc, 0)]);
    npc_returns(e, 0x0043_b230, usable);
    npc_returns(e, 0x0044_1110, 10);
    usable
}

fn entry(e: &mut Engine, form: u32, extras: &[u32], number: i32) -> u32 {
    let head = list(e, extras);
    let c = change(e, head, form);
    e.set(c, ItemChange::iNumber, number);
    c.addr()
}

fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    head
}

fn change(e: &mut Engine, list_head: u32, form: u32) -> Ptr<ItemChange> {
    let c = e.new_object::<ItemChange>();
    e.set(c, ItemChange::pExtraObjectList, Ptr::new(list_head));
    e.set(c, ItemChange::pContainerObj, Ptr::new(form));
    e.set(c, ItemChange::iNumber, 1);
    c
}

fn weapon_form(e: &mut Engine, rating: f32, kind: u32) -> u32 {
    let weapon = form(e, 0x28, 0, 100);
    e.mem.set_f32(weapon + 0x30, rating);
    set(e, weapon, 0x34, kind);
    set(e, weapon, 0x98, BIG_VTABLE);
    set(e, weapon, 0x9c, BIG_VTABLE);
    weapon
}

fn form(e: &mut Engine, form_type: u8, value: u32, health: u32) -> u32 {
    let f = e.mem.alloc(0x400);
    e.mem.set_u32(f, VTABLE);
    e.mem.set_u8(f + F_TYPE, form_type);
    set(e, f, F_VALUE, value);
    set(e, f, F_HEALTH_FORM, f);
    set(e, f, F_HEALTH, health);
    f
}

fn set(e: &mut Engine, base: u32, offset: u32, value: u32) {
    e.mem.set_u32(base + offset, value);
}

fn world_reference(e: &mut Engine, base: u32, id: u32) -> u32 {
    let reference = object(e);
    set(e, reference, 0x20, base);
    set(e, reference, 0xc, id);
    e.mem.set_f32(reference + 0x40 + X_HEALTH, -1.0);
    e.mem.set_f32(reference + 0x40 + X_FLOAT, -1.0);
    reference
}

fn object(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0x400);
    e.mem.set_u32(o, BIG_VTABLE);
    o
}

fn big_form(e: &mut Engine, form_type: u8, value: u32) -> u32 {
    let f = object(e);
    e.mem.set_u8(f + F_TYPE, form_type);
    set(e, f, F_VALUE, value);
    f
}

fn hot_extra(e: &mut Engine, key: i8) -> u32 {
    let x = extra(e);
    set(e, x, X_HOT_KEY, key as u8 as u32);

    set(e, x, 4, 1);
    set(e, x, X_COUNT, 1);
    x
}

fn container_ret(v: u32) -> Ret {
    Ret {
        eax: v,
        ..Ret::default()
    }
}

fn worn_plain_extra(e: &mut Engine) -> u32 {
    let x = extra(e);
    set(e, x, X_WORN, 1);
    set(e, x, X_ITEMS_IN_LIST, 1);
    set(e, x, X_HOT_KEY, 0xff);
    x
}

fn activate_world(e: &mut Engine) -> ActivateWorld {
    world(e);
    let this = new_npc(e);
    e.mem.set_u32(0x0101_62c0, 2.0f32.to_bits());
    let position = block(e, 0x10, &[(0, 0x11), (4, 0x22), (8, 0x33)]);
    let mut target_slots = zero_slots(&[
        0x2e8, 0x22c, 0x230, 0x234, 0x304, 0x428, 0x214, 0x218, 0x17c, 0x418, 0x48, 0x2c8,
    ]);
    target_slots.push((0x1f4, position));
    let mut activator_slots = zero_slots(&[0x28c, 0x218, 0x280, 0x214, 0x304]);
    activator_slots.push((0x1f4, position));
    let process_slots = zero_slots(&[
        0x52c, 0x610, 0x27c, 0x5a0, 0x600, 0x4d4, 0x614, 0x294, 0x288, 0x33c, 0x110, 0x604, 0x3fc,
        0x4ec,
    ]);
    let target_process = object_with(e, ACT_TARGET_PROCESS, &process_slots);
    let activator_process = object_with(e, ACT_ACTIVATOR_PROCESS, &process_slots);
    let target = object_with(e, ACT_TARGET, &target_slots);
    let activator = object_with(e, ACT_ACTIVATOR, &activator_slots);
    e.mem.set_u32(target + 0x68, target_process);
    e.mem.set_u32(activator + 0x68, activator_process);
    ActivateWorld {
        this,
        target,
        activator,
    }
}

fn zero_slots(offsets: &[u32]) -> Vec<(u32, u32)> {
    offsets.iter().map(|o| (*o, 0)).collect()
}

fn block(e: &mut Engine, size: u32, words: &[(u32, u32)]) -> u32 {
    let block = e.mem.alloc(size);
    for &(offset, value) in words {
        e.mem.set_u32(block + offset, value);
    }
    block
}

fn use_armor_rating(e: &mut Engine) {
    let (_, real) = engine::units::fallout_shared::inventorychanges::funcs()
        .into_iter()
        .find(|(a, _)| *a == ARMOR_RATING_FLOAT)
        .unwrap();
    e.register(ARMOR_RATING_FLOAT, real);
}

fn cast_by(e: &mut Engine, answer: fn(u32, u32) -> u32) {
    e.register_double(CONTAINER_RT_DYNAMIC_CAST, move |_, a| {
        container_ret(answer(a[0], a[3]))
    });
}

fn template_world(e: &mut Engine, mask: u32) -> (Ptr<TESNPC>, Ptr<TESNPC>) {
    npc_engine(e);
    let npc = new_npc(e);
    let template = new_npc(e);
    give_vtables(e, npc, false, 0);
    give_vtables(e, template, false, 1);

    e.mem.set_u32(npc.addr() + 0x54, template.addr());
    e.register_double(USES_TEMPLATE_FLAG, move |_, a| ret((mask >> a[1]) & 1));
    e.register_double(0x0071_7e50, |_, a| ret(a[0] + 4));
    e.register_double(0x0044_1110, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    e.register_double(0x0047_d370, |_, _| ret(25));
    e.register_double(0x0047_d390, |_, _| ret(10));
    e.register_double(0x0047_d3b0, |_, _| ret(30));
    e.register_double(0x008f_21d0, |_, _| ret(100));
    e.register_double(0x0046_1560, |_, _| ret(0));
    e.register_double(0x0047_d1a0, |e, a| {
        e.mem.set_u16(a[1], 3);
        ret(0x7777)
    });
    e.set(template, TESNPC::iFormID, PLAYER_BASE_FORM_ID);
    e.set(template, TESNPC::fWeight, 80.0);
    e.set(template, TESNPC::fHeight, 1.7);
    e.set(template, TESNPC::pCl, Ptr::new(0xc1a5));
    e.set(template, TESNPC::pCombatStyle, Ptr::new(0x88));
    e.set(template, TESNPC::pFormRace, Ptr::new(0x6ace));
    e.set(template, TESNPC::iActorBaseFlags, 1);
    e.mem
        .set_u32(template.addr() + COMPONENT_ACTOR_BASE_DATA + 0x1c, 0x5eed);
    for i in 0..0xe {
        e.mem.set_u8(template.addr() + 0x114 + i, 10 + i as u8);
        e.mem.set_u8(template.addr() + 0x122 + i, 40 + i as u8);
    }
    (npc, template)
}

fn give_vtables(e: &mut Engine, npc: Ptr<TESNPC>, auto_calc: bool, index: u32) {
    put_object_vtable(
        e,
        npc.addr(),
        FAKE_VTABLE + index * 0x1000,
        &[
            (0x48, FAKE_NOOP),
            (0x144, FAKE_AUTO_CALC),
            (0x148, FAKE_NOOP),
            (0x188, FAKE_GET_COMBAT_STYLE),
            (0x18c, FAKE_SET_COMBAT_STYLE),
            (0x130, FAKE_GET_NAME),
            (0xe0, FAKE_NOOP),
            (0x134, FAKE_NOOP),
        ],
    );
    put_object_vtable(
        e,
        npc.addr() + COMPONENT_ACTOR_BASE_DATA,
        FAKE_COMPONENT_VTABLE + index * 0x1000,
        &[
            (0x10, FAKE_NOOP),
            (0x2c, FAKE_NOOP),
            (0x30, FAKE_NOOP),
            (0x58, FAKE_GET_BLOOD),
            (0x5c, FAKE_SET_BLOOD),
            (0x60, FAKE_NOOP),
            (0x64, FAKE_NOOP),
            (0x68, FAKE_NOOP),
        ],
    );
    e.register_double(FAKE_NOOP, |_, _| ret(0));
    e.register_double(FAKE_AUTO_CALC, move |_, _| ret(auto_calc as u32));
    e.register_double(FAKE_GET_COMBAT_STYLE, |e, a| ret(e.mem.u32(a[0] + 0x1d4)));
    e.register_double(FAKE_SET_COMBAT_STYLE, |e, a| {
        e.mem.set_u32(a[0] + 0x1d4, a[1]);
        ret(0)
    });
    e.register_double(FAKE_GET_NAME, |_, _| ret(0x0777_0000));
    e.register_double(FAKE_GET_BLOOD, |e, a| ret(e.mem.u32(a[0] - 0x30 + 0x1e4)));
    e.register_double(FAKE_SET_BLOOD, |e, a| {
        e.mem.set_u32(a[0] - 0x30 + 0x1e4, a[1]);
        ret(0)
    });
}

fn put_object_vtable(e: &mut Engine, object: u32, table: u32, slots: &[(u32, u32)]) {
    let size = slots.iter().map(|s| s.0).max().unwrap_or(0) + 4;
    e.map(table, size);
    for (offset, target) in slots {
        e.mem.set_u32(table + offset, *target);
    }
    e.mem.set_u32(object, table);
}

fn save_recorder(e: &mut Engine) -> Written {
    let written: Written = Rc::new(RefCell::new(vec![]));
    let sink = written.clone();
    e.register_double(0x0086_5e50, move |e, a| {
        sink.borrow_mut().push(('B', e.mem.bytes(a[1], a[2])));
        Ret::default()
    });
    let sink = written.clone();
    e.register_double(0x0086_5df0, move |_, a| {
        sink.borrow_mut().push(('F', a[1].to_le_bytes().to_vec()));
        Ret::default()
    });
    npc_returns(e, 0x0086_5f20, 0x7007);
    let sink = written.clone();
    e.register_double(0x0086_5ff0, move |_, a| {
        let mut bytes = a[1].to_le_bytes().to_vec();
        bytes.extend(a[2].to_le_bytes());
        sink.borrow_mut().push(('S', bytes));
        Ret::default()
    });
    written
}

fn queue_old_face(w: &SaveLoadWorld, ids: [u32; 3], length: f32, color: u32, bit: u8) {
    let mut bytes = w.bytes.borrow_mut();
    for _ in 0..8 {
        bytes.push_back(vec![0, 0, 0, 0]);
    }
    bytes.push_back(length.to_bits().to_le_bytes().to_vec());
    bytes.push_back(color.to_le_bytes().to_vec());
    bytes.push_back(vec![bit]);
    w.ids.borrow_mut().extend(ids);
}

fn give_container(e: &mut Engine, owner: u32, objects: &[(i32, u32)]) {
    let records: Vec<u32> = objects
        .iter()
        .map(|(count, form)| {
            let record = e.mem.alloc(8);
            e.mem.set_u32(record, *count as u32);
            e.mem.set_u32(record + 4, *form);
            record
        })
        .collect();
    let head = list(e, &records);
    e.mem.set_u32(owner + 0x10 + 8, head);
}

fn npc_calls(e: &mut Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, args)| args.clone())
        .collect()
}

fn inventory(e: &mut Engine, changes: &[u32], owner: u32) -> Ptr<InventoryChanges> {
    let this = e.new_object::<InventoryChanges>();
    let head = list(e, changes);
    e.set(this, InventoryChanges::pListofChanges, Ptr::new(head));
    e.set(this, InventoryChanges::pRef, Ptr::new(owner));
    this
}

fn fake_head_node(e: &mut Engine, table: u32, property: u32) -> u32 {
    object_with(
        e,
        table,
        &[
            (0x100, property),
            (0x114, 0),
            (0x11c, 0),
            (0xb4, 0),
            (0x128, 0),
        ],
    )
}

fn slot(table: u32, offset: u32) -> u32 {
    table + 0x1000 + offset
}

fn fx(e: &mut Engine) {
    tx8(e);
    e.map(0x0102_0000, 0x2000);
    e.map(0x011c_0000, 0x4_0000);
    e.set_global(HEAVY_WEAPON_WEIGHT, 10.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.register_double(ITEM_SET_NUMBER, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(ITEM_SET_FORM, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register_double(SETTING_FLOAT_ADDRESS, |_, a| returns(a[0] + 0x10));
    e.register_double(WEIGHT_FORM_GET_WEIGHT, |e, a| {
        returns_float(e.mem.f32(a[0] + F_WEIGHT))
    });
    e.register_double(GET_WEIGHT, |e, a| returns_float(e.mem.f32(a[0])));
    e.register_double(EXTRA_SET_OWNER_EXTRA, |e, a| {
        e.mem.set_u32(a[0] + X_OWNER_SET, a[1]);
        Ret::default()
    });
    e.register_double(HANDLE_ENTRY_POINT, |e, a| {
        let value = e.mem.f32(ENTRY_POINT_OUTPUT + 4 * a[0]);
        e.mem.set_f32(a[2], value);
        Ret::default()
    });
    stub(e, ACTOR_WEIGHT_CHANGED);
    e.register_double(ABS_INT, |_, a| returns((a[0] as i32).unsigned_abs()));
    e.register_double(EXTRA_LEVELED_POSITION, |e, a| {
        returns(e.mem.u32(a[0] + X_LEVELED_POSITION))
    });
    e.register_double(vcall_address(0), |_, _| Ret::default());
    e.register_double(vcall_address(0x10), |_, _| Ret::default());
    e.register_double(vcall_address(0x48), |_, _| Ret::default());
    e.register_double(vcall_address(0x94), |e, a| {
        returns(e.mem.u32(a[0] + O_EXCLUDED))
    });
    e.register_double(vcall_address(0x100), |e, a| {
        returns(e.mem.u32(a[0] + O_IS_ACTOR))
    });
}

fn tx8(e: &mut Engine) {
    tx7(e);
    e.register_double(STRING_OBJECT_TO_CHARS, |_, a| returns(a[0] + 0x10));
    e.register_double(FULL_NAME_OF_FORM, |_, a| returns(a[0] + 1));
    e.register_double(PICK_UP_SOUND_NAME, |_, _| returns(0x5050));
    for address in [
        STRING_CONSTRUCT,
        STRING_DESTRUCT,
        FORMAT_STRING,
        SHOW_MESSAGE,
        AFTER_TRANSFER_REFRESH,
    ] {
        stub(e, address);
    }
}

fn tx7(e: &mut Engine) {
    tx6(e);
    e.map(0x0310_0000, 0x1000);
    e.set_global(GAME_DATA_MANAGER_GLOBAL, 0x7000u32);
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        let kind = e.mem.u8(a[0] + F_TYPE);
        let wanted = match a[3] {
            TYPE_TES_AMMO => 0x29,
            TYPE_TES_OBJECT_ARMO => 0x18,
            TYPE_TES_LEV_ITEM => 0x7e,
            TYPE_INGREDIENT_ITEM => 0x2f,
            TYPE_ALCHEMY_ITEM => 0x30,
            TYPE_TES_HEALTH_FORM => 0x18,
            TYPE_TES_SCRIPTABLE_FORM => return returns(e.mem.u32(a[0] + 0x50)),
            other => panic!("unexpected cast target {other:08x}"),
        };
        returns(if a[0] != 0 && kind == wanted { a[0] } else { 0 })
    });
    e.register_double(CREATE_FORM_OF_TYPE, |e, a| {
        let created = e.mem.alloc(0x400);
        e.mem.set_u32(created, BIG_VTABLE);
        e.mem.set_u8(created + F_TYPE, a[0] as u8);
        e.mem.set_u32(created + 0x50, created + 0x3f0);
        returns(created)
    });
    e.register_double(PACKAGE_FORM_MATCHES, |e, a| {
        returns((e.mem.u8(a[0] + F_TYPE) as u32 + 100 == a[1]) as u32)
    });
    e.register_double(PACKAGE_OBJECT_TYPE_FROM_FORM, |e, a| {
        returns(e.mem.u8(a[0] + F_TYPE) as u32 + 100)
    });
    e.register_double(vcall_address(0xfc), |_, _| returns(0));
    e.register_double(vcall_address(0x108), |_, _| Ret::default());
    e.register_double(vcall_address(0x1d0), |_, _| Ret::default());
    e.register_double(vcall_address(0x100), |_, _| returns(0));
    for address in [
        ADD_FORM_TO_DATA_HANDLER,
        ADD_CREATED_BASE_OBJECT,
        SEEN_FORMS_CONSTRUCT,
        SEEN_FORMS_DESTRUCT,
    ] {
        stub(e, address);
    }
    e.register_double(SEEN_FORMS_CONSTRUCT, |e, _| {
        e.mem.set_u32(0x0310_0000, 0);
        Ret::default()
    });
    e.register_double(SEEN_FORMS_INSERT, |e, a| {
        let count = e.mem.u32(0x0310_0000);
        e.mem.set_u32(0x0310_0004 + 4 * count, a[1]);
        e.mem.set_u32(0x0310_0000, count + 1);
        Ret::default()
    });
    e.register_double(SEEN_FORMS_LOOKUP, |e, a| {
        let count = e.mem.u32(0x0310_0000);
        let seen = (0..count).any(|i| e.mem.u32(0x0310_0004 + 4 * i) == a[1]);
        returns(seen as u32)
    });
}

fn tx6(e: &mut Engine) {
    tx5(e);
    e.register_double(FORM_SCRIPT_OF, |e, a| returns(e.mem.u32(a[0] + 0x44)));
    e.register_double(LIST_POP_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        Ret::default()
    });
}

fn tx5(e: &mut Engine) {
    tx4(e);
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        let kind = e.mem.u8(a[0] + F_TYPE);
        let wanted = match a[3] {
            TYPE_TES_AMMO => 0x29,
            TYPE_TES_OBJECT_ARMO => 0x18,
            TYPE_TES_LEV_ITEM => 0x7e,
            TYPE_INGREDIENT_ITEM => 0x2f,
            TYPE_ALCHEMY_ITEM => 0x30,
            TYPE_TES_HEALTH_FORM => 0x18,
            other => panic!("unexpected cast target {other:08x}"),
        };
        returns(if a[0] != 0 && kind == wanted { a[0] } else { 0 })
    });
    e.register_double(vcall_address(4), |e, a| returns(e.mem.u32(a[0] + 4)));
    e.register_double(vcall_address(0x94), |_, _| returns(0));
    e.register_double(EXTRA_LEVELED_POSITION, |e, a| {
        returns(e.mem.u32(a[0] + 0x7c))
    });
}

fn tx4(e: &mut Engine) {
    tx3(e);
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        let kind = e.mem.u8(a[0] + F_TYPE);
        let wanted = match a[3] {
            TYPE_TES_AMMO => 0x29,
            TYPE_TES_OBJECT_ARMO => 0x18,
            TYPE_TES_LEV_ITEM => 0x7e,
            other => panic!("unexpected cast target {other:08x}"),
        };
        returns(if a[0] != 0 && kind == wanted { a[0] } else { 0 })
    });
    e.register_double(ITEM_SET_FORM, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register_double(CONTAINER_OBJECT_COPY, |e, a| returns(e.mem.u32(a[0] + 8)));
    e.register_double(WEAPON_PLAYABLE, |e, a| {
        returns((e.mem.u8(a[0] + 0x100) & 0x80 == 0) as u32)
    });
    e.register_double(BIPED_PLAYABLE, |e, a| returns(e.mem.u32(a[0] + 4)));
}

fn tx3(e: &mut Engine) {
    tx2(e);
    e.set_global(NEGATIVE_FLOAT_MAX, -3.4e38f32);
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        returns(
            if a[3] == TYPE_TES_AMMO && e.mem.u8(a[0] + F_TYPE) == 0x29 {
                a[0]
            } else {
                0
            },
        )
    });
    e.register_double(GET_DESIRABILITY, |e, a| {
        returns_float(e.mem.f32(a[1] + 0x30))
    });
    e.register_double(AMMO_LIST_OF_SLOT, |e, a| returns(e.mem.u32(a[0])));
    e.register_double(SINGLE_AMMO_OF_SLOT, |e, a| returns(e.mem.u32(a[0] + 4)));
    e.register_double(FORM_LIST_HEAD, |_, a| returns(a[0] + 0x18));
    e.register_double(COMBAT_WEAPON_TYPE, |e, a| returns(e.mem.u32(a[0] + 0x34)));
    e.register_double(ACTOR_CAN_USE_WEAPON, |_, _| returns(1));
    e.register_double(RATE_WEAPON, |e, a| returns_float(e.mem.f32(a[1] + 0x30)));
    e.register_double(ROUND_SCORE, |_, a| {
        returns_float(f32::from_bits(a[0]) * 10.0)
    });
    e.register_double(WEAPON_VALUE_ID, |_, _| returns(0));
    e.register_double(WEAPON_TYPE_GETTER, |e, a| returns(e.mem.u32(a[0] + 0x34)));
    e.register_double(GET_FORM_AS_BIPED_MODEL, |e, a| {
        returns(e.mem.u32(a[0] + 0x38))
    });
    e.register_double(BIPED_FILLS_SLOT, |e, a| {
        returns((e.mem.u32(a[0]) == a[1]) as u32)
    });
    for address in [
        ACTOR_VALUE_FLOAT,
        ACTOR_VALUE_INT,
        ACTOR_FATIGUE_PERCENTAGE,
        vcall_address(0x10),
        vcall_address(0xc),
    ] {
        stub(e, address);
    }
}

fn give_engine(e: &mut Engine, actor: bool) {
    container_engine(e);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.set_global(CONTAINER_MESSAGE_TIME, 2.0f32);
    e.set_global(CONTAINER_PLAYER, PLAYER_REF);
    if actor {
        cast_by(e, |o, t| match t {
            CONTAINER_TYPE_ACTOR => o,
            CONTAINER_TYPE_TES_SCRIPTABLE_FORM if o == 9 => 0x0900_0000,
            CONTAINER_TYPE_TES_FULL_NAME => o + 0x100,
            _ => 0,
        });
    } else {
        cast_by(e, |o, t| match t {
            CONTAINER_TYPE_TES_SCRIPTABLE_FORM if o == 9 => 0x0900_0000,
            _ => 0,
        });
    }
    e.register_double(CONTAINER_WORD_AT_4, |e, a| {
        if a[0] == 0x0900_0000 {
            container_ret(0x0a00_0000)
        } else {
            container_ret(e.mem.u32(a[0] + 4))
        }
    });
    e.register_double(EXTRA_DATA_LIST_SET_COUNT, |_, _| Ret::default());
    e.register_double(CONTAINER_GET_FORM_AS_HEALTH_FORM, |_, a| {
        container_ret(a[0] + 0x1000)
    });
    e.register_double(REFERENCE_ADD_ITEM, |_, _| Ret::default());
    e.register_double(EXTRA_DATA_LIST_GET_SCRIPT, |_, _| container_ret(0));
    e.register_double(EXTRA_DATA_LIST_SET_SCRIPT, |_, _| Ret::default());
    e.register_double(SCRIPT_MAKE_LOCALS, |_, _| container_ret(0x0b00_0000));
    e.register_double(EXTRA_DATA_LIST_SET_LOCALS, |_, _| Ret::default());
    e.register_double(TES_OBJECT_REFR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x0c00_0000);
        container_ret(a[0])
    });
    e.put_vtable(0x0c00_0000, &[0, 0, 0, 0, TEMPORARY_DELETE]);
    e.register_double(TEMPORARY_DELETE, |_, _| Ret::default());
    e.register_double(TES_FORM_SET_TEMPORARY, |_, _| Ret::default());
    e.register_double(EXTRA_DATA_LIST_GET_SCRIPT_LOCALS, |_, _| {
        container_ret(0x0d00_0000)
    });
    e.register_double(CONTAINER_SCRIPT_RUN, |_, _| Ret::default());
    e.register_double(BS_STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(BS_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(BS_STRING_FORMAT, |_, _| Ret::default());
    e.register_double(BS_STRING_TEXT, |_, _| container_ret(0x0e00_0000));
    e.register_double(SETTING_STRING, |_, a| container_ret(a[0] + 4));
    e.register_double(FULL_NAME_TEXT, |_, a| container_ret(a[0] + 1));
    e.register_double(CONTAINER_FORM_TYPE, |_, a| {
        container_ret(if a[0] == 5 { 0x28 } else { 0x20 })
    });
    e.register_double(GET_PICK_UP_SOUND_NAME, |_, _| container_ret(0x0f00_0000));
    e.register_double(CONTAINER_SHOW_MESSAGE, |_, _| Ret::default());

    e.put_vtable(PLAYER_VTABLE, &[0; 0x65]);
    e.mem
        .set_u32(PLAYER_VTABLE + ACTOR_ADD_ITEM_SLOT, ACTOR_ADD);
    e.register_double(ACTOR_ADD, |_, _| Ret::default());
    e.map(PLAYER_REF, 0x10);
    e.mem.set_u32(PLAYER_REF, PLAYER_VTABLE);
}

fn container_engine(e: &mut Engine) {
    started(e);
    e.register_double(ADDRESS_OF_4, |_, a| container_ret(a[0] + 4));
    e.register_double(SAME_ADDRESS, |_, a| container_ret(a[0]));
    e.register_double(CONTAINER_WORD_AT_4, |e, a| {
        container_ret(e.mem.u32(a[0] + 4))
    });
    e.register_double(NODE_IS_EMPTY, |e, a| {
        container_ret((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32)
    });
    e.register_double(CONTAINER_OPERATOR_NEW, |e, a| {
        container_ret(e.mem.alloc(a[0]))
    });
    e.register_double(CONTAINER_OPERATOR_DELETE, |_, _| Ret::default());
    e.register_double(EXTRA_CONSTRUCT, |_, a| container_ret(a[0]));
    e.register_double(CONTAINER_EXTRA_DATA_LIST_CONSTRUCT, |_, a| {
        container_ret(a[0])
    });
    e.register_double(CONTAINER_OBJECT_DESTRUCT, |_, _| Ret::default());
    e.register_double(EXTRA_COPY, |_, _| Ret::default());

    e.register_double(CONTAINER_LIST_ADD, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0 {
            e.mem.set_u32(node, item);
            return Ret::default();
        }
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let fresh = e.mem.alloc(8);
        e.mem.set_u32(fresh, item);
        e.mem.set_u32(node + 4, fresh);
        Ret::default()
    });

    e.register_double(LIST_REMOVE_FIRST, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        }
        Ret::default()
    });
}

fn worn_actor(e: &mut Engine, entries: &[(u32, u32)]) -> (u32, u32, u32) {
    let actor = e.mem.alloc(0x100);
    let biped = e.mem.alloc(0x400);
    let changes = 0x5000u32;
    npc_returns(e, 0x004b_f220, changes);
    let map: Vec<(u32, u32)> = entries.to_vec();
    e.register_double(0x004c_8c10, move |_, a| {
        ret(map.iter().find(|m| m.0 == a[1]).map_or(0, |m| m.1))
    });
    (actor, biped, changes)
}

fn eye_world(e: &mut Engine) -> EyeWorld {
    world(e);
    let npc = new_npc(e);
    let left = object_with(e, 0x0c60_0000, &[(0xfc, 0), (0x1c, 0)]);
    let right = object_with(e, 0x0c61_0000, &[(0xfc, 0), (0x1c, 0)]);
    let other = object_with(e, 0x0c62_0000, &[(0x1c, 0)]);

    for (object, table) in [
        (left, 0x0c60_0000u32),
        (right, 0x0c61_0000),
        (other, 0x0c62_0000),
    ] {
        npc_returns(e, slot(table, 0x1c), object);
    }
    let head = object_with(e, 0x0c63_0000, &[(0x9c, 0)]);
    e.mem.set_u32(npc.addr() + 0x1c4, head);
    let names = [
        text(e, "FaceGenEyeLeft"),
        text(e, "FaceGenEyeRight"),
        text(e, "Other"),
    ];
    let children = [left, right, other];
    npc_returns(e, 0x0043_b480, 3);
    e.register_double(0x0043_b4a0, move |_, a| ret(children[a[1] as usize]));
    e.register_double(0x0041_3f40, move |_, a| ret(a[0]));
    e.register_double(0x0043_b1b0, move |_, a| {
        ret(names[children.iter().position(|c| *c == a[0]).unwrap()])
    });
    let texture = e.mem.alloc(0x20);
    e.register_double(0x0045_68c0, move |e, a| {
        e.mem.set_u32(a[2], texture);
        Ret::default()
    });
    e.set_global(TES_SINGLETON, 0x4545u32);
    e.mem.set_cstr(0x0104_aac0, b"FaceGenEyeLeft");
    e.mem.set_cstr(0x0104_aab0, b"FaceGenEyeRight");
    npc_returns(e, 0x0050_d100, 0x6a00);
    EyeWorld { npc, left }
}

fn text(e: &mut Engine, s: &str) -> u32 {
    let block = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(block, s.as_bytes());
    block
}

fn head_world(e: &mut Engine) -> HeadWorld {
    npc_engine(e);
    let npc = new_npc(e);
    give_vtables(e, npc, false, 0);
    let base = npc.addr();
    e.set(npc, TESNPC::iActorBaseFlags, 1);
    e.set(npc, TESNPC::pHair, Ptr::new(0xa1));
    e.set(npc, TESNPC::fHairLength, 0.5);
    e.set(npc, TESNPC::iHairColor, 7);
    e.set(npc, TESNPC::spHeadBiped, Ptr::new(0x9001));
    let race = e.mem.alloc(0x400);
    e.mem.set_u32(race + 0xa8, 0xe1);
    e.set(npc, TESNPC::pFormRace, Ptr::new(race));
    e.mem.set_u8(0x011d_5a30 + 4, 1);
    e.mem.set_u8(0x011c_b99c + 4, 1);
    e.mem.set_u8(0x011d_5adc + 4, 1);
    for i in 0..8 {
        e.mem.set_u32(0x0119_9fc4 + 4 * i, 0x3000 + i);
    }
    let player = e.mem.alloc(0x100);
    e.set_global(PLAYER_SINGLETON, player);

    let node = |e: &mut Engine, n: u32| {
        let object = e.mem.alloc(0x40);
        put_object_vtable(
            e,
            object,
            0x0be0_0000 + n * 0x100,
            &[(0xc, 0x0be1_0000), (0x1c, 0x0be1_0000)],
        );
        object
    };
    e.register_double(0x0be1_0000, |_, a| ret(a[0]));
    let body = node(e, 1);
    let parent = node(e, 2);
    let child_a = node(e, 3);
    let child_b = node(e, 4);
    let name_a = text(e, "Other");
    let name_b = text(e, "SkinTone");
    e.mem.set_u32(child_a + 0x14, name_a);
    e.mem.set_u32(child_b + 0x14, name_b);
    let head = e.mem.alloc(0x40);
    put_object_vtable(
        e,
        head,
        0x0be9_0000,
        &[(0x120, 0x0be1_0001), (0x124, 0x0be1_0002)],
    );
    e.register_double(0x0be1_0001, |_, _| ret(0));
    e.register_double(0x0be1_0002, |_, _| ret(0));
    let actor = e.mem.alloc(0x100);
    put_object_vtable(
        e,
        actor,
        0x0bea_0000,
        &[(0x1d0, 0x0be1_0003), (0x1b4, 0x0be1_0004)],
    );
    e.register_double(0x0be1_0003, |_, _| ret(0x8000));
    e.register_double(0x0be1_0004, move |_, _| ret(head));
    e.register_double(FIND_NODE_BY_NAME, move |_, a| {
        ret(match a[1] {
            0x3000 => body,
            SKIN_PARENT_NODE_NAME => parent,
            _ => 0,
        })
    });
    e.register_double(NODE_CHILD_AT, move |_, a| {
        ret([child_a, child_b][a[1] as usize])
    });
    e.register_double(NODE_CHILD_COUNT, |_, _| ret(2));
    e.register_double(GET_PROPERTY, |_, a| ret(a[0]));
    e.register_double(CAST_TO_SHADER_PROPERTY, |_, a| ret(a[1]));
    e.register_double(0x0041_3f40, |_, a| ret(a[0]));
    e.register_double(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    e.register_double(CRT_STRNICMP, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let lower = |s: &[u8]| {
            s.iter()
                .take(n)
                .map(|c| c.to_ascii_lowercase())
                .collect::<Vec<_>>()
        };
        ret((lower(&first) != lower(&second)) as u32)
    });
    e.set_global(HALF, 0.5f32);
    e.mem.set_cstr(SKIN_PROPERTY_PREFIX, b"Skin");
    e.register_double(RACE_EYE_LIST, |_, a| ret(a[0] + 0xa8));
    e.register_double(ATTACH_TO_HEAD, move |_, a| ret((a[0] == child_b) as u32));
    e.register_double(RACE_HAIR_ENTRY, |_, a| ret(0x1000 + a[2]));
    e.register_double(RACE_HEAD_PART_ENTRY, |_, a| ret(0x2000 + a[2]));
    let applied = Rc::new(RefCell::new(vec![]));
    let sink = applied.clone();
    e.register_double(APPLY_FACE_PARAMS, move |e, a| {
        sink.borrow_mut()
            .push((a[0], e.mem.bytes(a[1], FACE_PARAMS_SIZE)));
        ret(0)
    });
    let words = Rc::new(RefCell::new(vec![]));
    let sink = words.clone();
    e.register_double(ARRAY_APPEND_WORD, move |e, a| {
        sink.borrow_mut().push((a[0], e.mem.u32(a[1])));
        ret(0)
    });
    let _ = base;
    HeadWorld { npc, actor }
}

fn put_item_stream(e: &mut Engine, tag: u32, length: u16, lists: u32) {
    e.mem.set_u32(STREAM, tag);
    e.mem.set_u16(STREAM + 4, length);
    e.mem.set_u32(STREAM + 6, 0xabc);
    e.mem.set_u32(STREAM + 10, 9);
    e.mem.set_u32(STREAM + 14, lists);
    start_stream(e);
}

fn start_stream(e: &mut Engine) {
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
}

fn stack_setup(e: &mut Engine) -> (Ptr<InventoryChanges>, u32, u32) {
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let held = form(e, 0x1f, 0, 0);
    let loose = form(e, 0x20, 0, 0);
    give_container(e, owner, &[(2, held)]);
    let change = entry(e, loose, &[], 3);
    put_entry(e, this, change);
    (this, held, loose)
}

fn put_entry(e: &mut Engine, this: Ptr<InventoryChanges>, entry: u32) {
    let head = e.get(this, InventoryChanges::pListofChanges).addr();
    list_call_with_item(e, LIST_ADD_TAIL, head, entry);
}

fn formula_npc(e: &mut Engine) -> Ptr<TESNPC> {
    let this = new_npc(e);
    give_vtables(e, this, false, 0);
    e.mem
        .set_u16(this.addr() + COMPONENT_ACTOR_BASE_DATA + 8, 4);
    e.register_double(ATTRIBUTES_GET_SEVENTH, |_, _| ret(6));

    for (setting, value) in [
        (0x011c_d27cu32, 2.0f32),
        (0x011c_d544, 3.0),
        (0x011c_d908, 4.0),
        (0x011c_d974, 7.5),
        (0x011c_e018, 2.0),
        (0x011c_db54, 1.5),
    ] {
        e.mem.set_f32(setting + 4, value);
    }
    this
}

fn items(e: &Engine, head: u32) -> Vec<u32> {
    let mut out = vec![];
    let mut node = head;
    while node != 0 && e.mem.u32(node) != 0 {
        out.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    out
}

fn inventory_list(e: &Engine, this: Ptr<InventoryChanges>) -> Vec<u32> {
    items(e, e.get(this, InventoryChanges::pListofChanges).addr())
}

fn armor_form(e: &mut Engine, rating: u16, slot: u32) -> u32 {
    let armor = form(e, 0x18, 0, 100);
    e.mem.set_u16(armor + ARMOR_RATING, rating);
    e.mem.set_f32(armor + ARMOR_DAMAGE_THRESHOLD, 0.0);
    set(e, armor, ARMOR_BIPED_MODEL, slot);
    let biped = e.mem.alloc(8);
    e.mem.set_u32(biped, slot);
    e.mem.set_u32(biped + 4, 1);
    set(e, armor, 0x38, biped);
    armor
}

fn head_load_world(e: &mut Engine) -> HeadLoad {
    world(e);
    let this = new_npc(e);
    e.set(this, TESNPC::iFormID, 0x0777_0001);
    let root = object_with(e, 0x0c10_0000, &[(0xdc, 0), (0x128, 0), (0x100, 0)]);
    let node = object_with(e, 0x0c11_0000, &[(0xc, root)]);
    let attach = object_with(e, 0x0c12_0000, &[(0xdc, 0)]);
    let actor = object_with(e, 0x0c13_0000, &[(0x1ac, 0), (0x1b0, 0), (0x1e4, 0)]);
    let biped = block(e, 0x40, &[(0, 0x1)]);
    npc_returns(e, 0x0065_1b30, 1);
    npc_returns(e, 0x0043_faf0, 1);
    npc_returns(e, 0x0043_fcd0, node);
    npc_returns(e, 0x004a_b230, attach);
    HeadLoad { this, actor, biped }
}

fn started(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn name_slot(e: &mut Engine) {
    e.register_double(vcall_address(0x130), |_, _| returns(NAME_STRING));
}

fn this_container(e: &mut Engine, this: Ptr<InventoryChanges>) -> u32 {
    e.call(0x004b_ffb0, &args![this]).u32()
}

fn equip_setup(e: &mut Engine, form_type: u8) -> (Ptr<InventoryChanges>, u32, u32, u32) {
    let this = inventory(e, &[], 0);
    let item_form = form(e, form_type, 0, 0);
    let actor = object(e);
    let process = object(e);
    let animation = e.mem.alloc(0x200);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u32(actor + 0x6c, animation);
    (this, item_form, actor, process)
}

fn casts(e: &mut Engine, weapon: u32, enchantable: u32, health_form: u32) {
    set(e, CAST_TABLE, 0, weapon);
    set(e, CAST_TABLE, 4, enchantable);
    set(e, CAST_TABLE, 8, health_form);
}

fn container(e: &mut Engine, container_items: &[u32]) -> u32 {
    let c = e.mem.alloc(0x0c);
    let mut node = c + 4;
    for (i, item) in container_items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < container_items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    c
}

fn values_world(e: &mut Engine) -> (Ptr<TESNPC>, u32) {
    npc_engine(e);
    let this = new_npc(e);
    let base = this.addr();
    give_vtables(e, this, true, 0);
    let race = e.mem.alloc(0x100);
    e.set(this, TESNPC::pFormRace, Ptr::new(race));
    let class = e.mem.alloc(0x100);
    e.mem.set_u32(class + 0xc, 0x1234);
    e.set(this, TESNPC::pCl, Ptr::new(class));
    e.mem.set_u16(base + COMPONENT_ACTOR_BASE_DATA + 8, 5);
    for (i, v) in [5u8, 12, 10, 0, 3, 3, 9].iter().enumerate() {
        e.mem.set_u8(class + 0x38 + 4 + i as u32, *v);
    }
    for j in 0..14 {
        e.mem.set_u8(base + 0xb7 + j, 3);
    }
    e.mem.set_u8(base + COMPONENT_ATTRIBUTES + 10, 3);
    e.register_double(TO_ACTOR_VALUE, |_, a| {
        ret(match a[0] {
            0 => a[1],
            2 => 0x20 + a[1],
            _ => 0,
        })
    });
    e.register_double(ATTRIBUTES_GET, |e, a| ret(e.mem.u8(a[0] + a[1] - 1) as u32));
    e.register_double(ROUND_FLOAT, |_, a| {
        ret(engine_core::x87::fistp(f64::from(f32::from_bits(a[0]))) as u32)
    });
    e.register_double(0x0064_8c10, |_, _| ret(10));
    e.register_double(0x0040_4040, |_, a| ret_float(f32::from_bits(a[0]).floor()));
    e.register_double(0x0047_f060, |_, a| ret((0x20..0x2e).contains(&a[0]) as u32));
    e.register_double(0x0064_3bf0, |e, a| {
        e.mem.set_u32(a[1], a[0] - 0x20);
        e.mem.set_f32(a[2], 20.0);
        ret(0)
    });
    e.register_double(0x0064_3c20, |_, a| {
        ret_float(f32::from_bits(a[0]) + f32::from_bits(a[1]) + f32::from_bits(a[2]))
    });
    e.register_double(0x005a_5f40, |_, a| {
        ret((a[1] == 0x20 || a[1] == 0x21) as u32)
    });
    e.register_double(0x0062_86d0, |_, _| ret(0x321));
    e.mem.set_u32(0x011c_d6c0 + 4, 2);
    e.mem.set_f32(0x011c_cf5c + 4, 0.5);
    e.set_global(0x0102_0758, 10.0f64);
    e.set_global(0x0101_7b78, 10.0f32);
    e.set_global(0x0101_7a40, 100.0f64);
    e.set_global(0x0101_6410, 100.0f32);
    (this, class)
}

fn changes_engine(e: &mut Engine, first: bool, second: bool, third: bool) {
    container_engine(e);
    e.map(0x011d_d000, 0x2000);
    e.set_global(SINGLETON_011DEA0C, 0x0710_0000u32);
    e.set_global(SINGLETON_011DDF38, 0x0720_0000u32);
    e.register_double(EXTRA_DATA_LIST_0041D280, |_, _| Ret::default());
    e.register_double(EXTRA_DATA_LIST_SET_COUNT, |_, _| Ret::default());
    e.register_double(CONTAINER_GET_FORM_AS_HEALTH_FORM, |_, a| {
        container_ret(a[0] + 0x1000)
    });
    e.register_double(INVENTORY_CHANGES_ADD, |_, _| Ret::default());
    e.register_double(QUERY_004F1540, move |_, _| container_ret(first as u32));
    e.register_double(QUERY_0042CE10, move |_, _| container_ret(second as u32));
    e.register_double(QUERY_00452E90, move |_, _| container_ret(third as u32));
    e.register_double(TES_FORM_FORCE_CHANGE, |_, _| Ret::default());
}

fn current_record(e: &mut Engine, at: u32, form_id: u32, flags: u32, version: u8) {
    e.mem.set_u32(at, form_id);
    e.mem.set_u32(at + 5, flags);
    e.mem.set_u8(at + 9, version);
}

fn owned_stack(e: &mut Engine, listed_owner: u32) -> Ptr<InventoryChanges> {
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let loose = form(e, 0x20, 0, 0);
    give_container(e, owner, &[(2, loose)]);
    let list = extra(e);
    set(
        e,
        list,
        X_OWNERSHIP,
        if listed_owner == 0 {
            owner
        } else {
            listed_owner
        },
    );
    set(e, list, X_ITEMS_IN_LIST, 1);
    set(e, list, X_HOT_KEY, 0xffff_ffff);
    let change = entry(e, loose, &[list], 3);
    put_entry(e, this, change);
    this
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, args)| args.clone())
        .collect()
}

fn desirability_engine(e: &mut Engine) {
    container_engine(e);
    e.map(0x0101_5000, 0x1000);
    e.set_global(LOWEST_FLOAT, -f32::MAX);

    cast_by(e, |o, _| if o >= 0x10 { o } else { 0 });
    e.register_double(CONTAINER_GET_DESIRABILITY, |_, a| {
        ret_f(if a[1] == 0x40 { f64::NAN } else { a[1] as f64 })
    });
    e.register_double(CONTAINER_FILLS_BIPED_SLOT, |_, a| {
        container_ret((a[0] != 0x30 + 0x70) as u32)
    });
}

fn ret_f(v: f64) -> Ret {
    Ret {
        st0: v,
        ..Ret::default()
    }
}

fn face_nodes(e: &mut Engine, worn: &[(u32, u32)]) -> FaceNodes {
    let nodes = FaceNodes {
        root: e.mem.alloc(0x20),
        biped: e.mem.alloc(0x20),
        skinned: e.mem.alloc(0x20),
        head: e.mem.alloc(0x20),
        parts: [e.mem.alloc(0x20), e.mem.alloc(0x20)],
    };
    e.mem.set_u32(0x0119_9fc4 + 4, 0x4001);
    let (biped, skinned, head, parts) = (nodes.biped, nodes.skinned, nodes.head, nodes.parts);
    e.register_double(FIND_NODE_BY_NAME, move |_, a| {
        ret(match a[1] {
            0x0102_0408 => biped,
            0x0102_03f0 => skinned,
            0x4001 => head,
            0x5000 => parts[0],
            0x5001 => parts[1],
            _ => 0,
        })
    });
    e.register_double(0x0065_7820, |_, a| ret(0x5000 + a[1]));
    npc_returns(e, 0x004b_f220, 0x6000);
    let worn: Vec<(u32, u32)> = worn.to_vec();
    e.register_double(0x004c_8c10, move |_, a| {
        ret(worn.iter().find(|w| w.0 == a[1]).map_or(0, |w| w.1))
    });
    nodes
}

fn container_object(e: &mut Engine, count: i32, form: u32, extra: u32) -> u32 {
    let p = e.mem.alloc(0x0c);
    e.mem.set_i32(p, count);
    e.mem.set_u32(p + 4, form);
    e.mem.set_u32(p + 8, extra);
    p
}

fn list_call_with_item(e: &mut Engine, method: u32, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(method, &args![list, slot]);
    });
}

fn prepare_most_desirable_weapon_is_the_highest_value(e: &mut Engine, stage: u32) -> Vec<u32> {
    desirability_engine(e);
    let a = container_object(e, 1, 0x20, 0);
    let b = container_object(e, 1, 0x40, 0);
    let d = container_object(e, 1, 0x30, 0);
    let g = container_object(e, 1, 5, 0);
    let c = container(e, &[a, b, d, g]);
    if stage == 0 {
        return args![c, 0x77u32].to_vec();
    }

    e.call(0x0048_2910, &args![c, 0x77u32]);

    let c = container(e, &[g]);
    args![c, 0x77u32].to_vec()
}

fn prepare_race_height_and_weight_depend_on_the_sex(e: &mut Engine, stage: u32) -> Vec<u32> {
    npc_engine(e);
    let this = new_npc(e);
    let race = e.mem.alloc(0x100);
    e.mem.set_f32(race + 0x60, 1.8);
    e.mem.set_f32(race + 0x64, 1.6);
    e.mem.set_f32(race + 0x68, 70.0);
    e.mem.set_f32(race + 0x6c, 60.0);

    e.call(0x0060_41d0, &args![this]);
    e.set(this, TESNPC::pFormRace, Ptr::new(race));
    e.call(0x0060_41d0, &args![this]);
    e.set(this, TESNPC::iActorBaseFlags, 1);
    e.call(0x0060_41d0, &args![this]);
    if stage == 0 {
        return args![race, 0u32].to_vec();
    }

    e.call(0x0060_4210, &args![race, 0u32]);
    if stage == 1 {
        return args![race, 2u32].to_vec();
    }

    e.call(0x0060_4210, &args![race, 2u32]);
    if stage == 2 {
        return args![race, u32::MAX].to_vec();
    }

    e.call(0x0060_4210, &args![race, u32::MAX]);
    if stage == 3 {
        return args![race, 0u32].to_vec();
    }

    e.call(0x0060_42d0, &args![race, 0u32]);
    if stage == 4 {
        return args![race, 1u32].to_vec();
    }

    e.call(0x0060_42d0, &args![race, 1u32]);
    if stage == 5 {
        return args![race, 2u32].to_vec();
    }

    e.call(0x0060_42d0, &args![race, 2u32]);
    args![race, u32::MAX].to_vec()
}

fn prepare_most_desirable_armor_fills_the_slot(e: &mut Engine, stage: u32) -> Vec<u32> {
    desirability_engine(e);
    let a = container_object(e, 1, 0x20, 0);
    let d = container_object(e, 1, 0x30, 0);
    let c = container(e, &[a, d]);
    if stage == 0 {
        return args![c, 0x77u32, 2i32].to_vec();
    }

    e.call(0x0048_29c0, &args![c, 0x77u32, 2i32]);

    args![c, 0x77u32, -1i32].to_vec()
}

fn prepare_head_load_does_nothing_without_the_manager_a_biped_or_the_player_first_person(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = head_load_world(e);
    npc_returns(e, 0x0065_1b30, 0);
    started(e);
    if stage == 0 {
        return args![w.this, w.actor, w.biped].to_vec();
    }

    e.call(0x0060_6820, &args![w.this, w.actor, w.biped]);

    let w = head_load_world(e);
    let empty = e.mem.alloc(0x20);
    started(e);
    if stage == 1 {
        return args![w.this, w.actor, empty].to_vec();
    }

    e.call(0x0060_6820, &args![w.this, w.actor, empty]);

    let w = head_load_world(e);
    npc_returns(e, 0x0043_faf0, 0);
    started(e);
    if stage == 2 {
        return args![w.this, w.actor, w.biped].to_vec();
    }

    e.call(0x0060_6820, &args![w.this, w.actor, w.biped]);

    let w = head_load_world(e);
    e.set_global(PLAYER_SINGLETON, w.actor);
    npc_returns(e, 0x0095_0b30, 1);
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_head_load_logs_a_missing_biped_head_node_and_leaves_an_attached_head_alone(
    e: &mut Engine,
) -> Vec<u32> {
    let w = head_load_world(e);
    npc_returns(e, 0x004a_b230, 0);
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_head_load_only_updates_when_the_actor_already_has_the_heads(e: &mut Engine) -> Vec<u32> {
    let w = head_load_world(e);

    let busy = object_with(e, 0x0c14_0000, &[(0x1ac, 1), (0x1b0, 0), (0x1e4, 0)]);
    started(e);
    args![w.this, busy, w.biped].to_vec()
}

fn prepare_head_load_asks_the_race_for_heads_and_attaches_them(e: &mut Engine) -> Vec<u32> {
    let w = head_load_world(e);
    let race = e.mem.alloc(0x600);
    e.mem.set_u16(race + 0x4f8, 0x2a);
    e.mem.set_u32(w.this.addr() + COMPONENT_RACE + 4, race);
    let property = object_with(e, 0x0c15_0000, &[(0xd8, 0), (0xd0, 0), (0xb4, 0)]);
    let head_a = fake_head_node(e, 0x0c16_0000, property);
    let head_b = fake_head_node(e, 0x0c17_0000, 0);
    let (a, b) = (head_a, head_b);
    e.register_double(0x0061_3c50, move |e, args| {
        e.mem.set_u32(args[1], a);
        e.mem.set_u32(args[2], b);
        Ret::default()
    });
    npc_returns(e, 0x0049_6940, 0);
    npc_returns(e, 0x0064_c5a0, 0);
    e.register_double(0x0056_8ad0, |_, _| ret_float(0.0));
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_head_load_logs_a_race_that_makes_no_head(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = head_load_world(e);
    let race = e.mem.alloc(0x600);
    e.mem.set_u32(w.this.addr() + COMPONENT_RACE + 4, race);
    started(e);
    if stage == 0 {
        return args![w.this, w.actor, w.biped].to_vec();
    }

    e.call(0x0060_6820, &args![w.this, w.actor, w.biped]);

    let w = head_load_world(e);
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_head_load_reuses_unshared_heads_and_clones_shared_ones(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = head_load_world(e);
    let property = object_with(e, 0x0c15_0000, &[(0xd8, 0), (0xd0, 0), (0xb4, 0)]);
    let biped_head = fake_head_node(e, 0x0c16_0000, property);
    let skinned_head = fake_head_node(e, 0x0c17_0000, 0);
    let clone = fake_head_node(e, 0x0c18_0000, 0);
    e.mem.set_u32(skinned_head + 4, 2);
    e.mem.set_u32(w.this.addr() + 0x1c4, biped_head);
    e.mem.set_u32(w.this.addr() + 0x1c8, skinned_head);
    e.register_double(0x00a5_d2c0, move |_, a| {
        ret(if a[0] == biped_head { clone } else { a[0] })
    });
    npc_returns(e, 0x0049_6940, 0);
    e.register_double(0x0056_8ad0, |_, _| ret_float(1.0));
    started(e);
    if stage == 0 {
        return args![w.this, w.actor, w.biped].to_vec();
    }

    e.call(0x0060_6820, &args![w.this, w.actor, w.biped]);
    let _ = npc_calls(e, 0x004a_d050);

    let _ = npc_calls(e, slot(0x0c12_0000, 0xdc));

    let w = head_load_world(e);
    let biped_head = fake_head_node(e, 0x0c16_0000, 0);
    let skinned_head = fake_head_node(e, 0x0c17_0000, 0);
    e.mem.set_u32(skinned_head + 4, 1);
    e.mem.set_u32(w.this.addr() + 0x1c4, biped_head);
    e.mem.set_u32(w.this.addr() + 0x1c8, skinned_head);
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_head_load_copies_child_data_and_rebuilds_the_skin_remap(e: &mut Engine) -> Vec<u32> {
    let w = head_load_world(e);

    let cast = object_with(e, 0x0c20_0000, &[(0xe4, 0)]);
    let child = object_with(e, 0x0c21_0000, &[(0x1c, cast)]);
    let skinned_head = fake_head_node(e, 0x0c17_0000, 0);
    e.mem.set_u32(skinned_head + 4, 1);
    e.mem.set_u32(w.this.addr() + 0x1c8, skinned_head);
    e.register_double(0x0043_b480, move |_, a| ret((a[0] == skinned_head) as u32));
    e.register_double(0x0043_b4a0, move |_, a| {
        ret(if a[0] == skinned_head && a[1] == 0 {
            child
        } else {
            0
        })
    });

    e.register_double(0x0052_aa80, move |_, a| ret((a[1] == skinned_head) as u32));

    let copy_value = e.mem.alloc(0x20);
    npc_returns(e, 0x0054_95f0, 0x4444);
    e.register_double(0x00a5_d510, move |e, a| {
        e.mem.set_u32(a[1], copy_value);
        Ret::default()
    });

    let skin = e.mem.alloc(0x20);
    npc_returns(e, 0x0043_fad0, skin);
    npc_returns(e, 0x0043_b230, 0x5555);

    let table_target = e.mem.alloc(0x20);
    let inner = block(e, 0x40, &[(0x10, table_target)]);
    let table = block(e, 0x20, &[(8, inner)]);
    let remapper = object_with(e, 0x0c22_0000, &[(0x94, table)]);
    npc_returns(e, 0x00a5_bdd0, remapper);
    let values = block(e, 0x20, &[(0, 0x11), (4, 0x22)]);
    npc_returns(e, 0x0082_5c00, values);
    npc_returns(e, 0x0080_41a0, 2);
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_head_load_logs_a_skin_it_cannot_remap(e: &mut Engine) -> Vec<u32> {
    let w = head_load_world(e);
    let cast = object_with(e, 0x0c20_0000, &[(0xe4, 0)]);
    let child = object_with(e, 0x0c21_0000, &[(0x1c, cast)]);
    let skinned_head = fake_head_node(e, 0x0c17_0000, 0);
    e.mem.set_u32(skinned_head + 4, 1);
    e.mem.set_u32(w.this.addr() + 0x1c8, skinned_head);
    e.register_double(0x0043_b480, move |_, a| ret((a[0] == skinned_head) as u32));
    e.register_double(0x0043_b4a0, move |_, _| ret(child));
    npc_returns(e, 0x0043_fad0, 0x4000);
    npc_returns(e, 0x0043_b230, 0x5555);

    npc_returns(e, 0x0c24_1000, 0x6666);
    put_object_vtable(
        e,
        w.this.addr(),
        0x0c24_0000,
        &[(VSLOT_GET_FORM_NAME, 0x0c24_1000)],
    );
    started(e);
    args![w.this, w.actor, w.biped].to_vec()
}

fn prepare_clear_and_free_delete_every_item(e: &mut Engine) -> Vec<u32> {
    container_engine(e);
    let a = container_object(e, 1, 5, 0);
    let b = container_object(e, 2, 6, 0);
    let c = container(e, &[a, b]);
    e.call(0x0048_16e0, &args![c]);

    container_engine(e);
    let c = container(e, &[]);
    args![c].to_vec()
}

fn prepare_remove_unlinks_and_deletes_the_item(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_engine(e);
    e.register_double(CONTAINER_LIST_REMOVE, |_e, _a| Ret::default());
    let c = container(e, &[]);
    if stage == 0 {
        return args![c, 0u32].to_vec();
    }

    e.call(0x0048_1790, &args![c, 0u32]);
    args![c, 0x0300_0000u32].to_vec()
}

fn prepare_add_from_record_takes_object_then_count(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_engine(e);
    let c = container(e, &[]);
    if stage == 0 {
        return args![c, 0u32].to_vec();
    }

    e.call(0x0048_17f0, &args![c, 0u32]);
    let record = e.mem.alloc(8);
    e.mem.set_u32(record, 0x77);
    e.mem.set_i32(record + 4, 4);
    args![c, record].to_vec()
}

fn prepare_build_object_array_adds_each_new_part_that_answers_yes(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    let yes = object_with(e, 0x0c00_0000, &[(0xe4, 1)]);
    let no = object_with(e, 0x0c01_0000, &[(0xe4, 0)]);
    let duplicate = object_with(e, 0x0c02_0000, &[(0xe4, 1)]);
    let cells = block(e, 0x50, &[(0, yes), (4, no), (8, duplicate)]);
    e.register_double(0x0043_f220, move |_, a| ret(cells + a[1] * 4));
    e.register_double(0x0099_62f0, move |e, a| {
        ret((e.mem.u32(a[1]) == duplicate) as u32)
    });
    let added = Rc::new(RefCell::new(vec![]));
    let seen = added.clone();
    e.register_double(0x007c_b2e0, move |e, a| {
        seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    let array = e.mem.alloc(0x10);
    args![this, 0u32, 0xdeadu32, array].to_vec()
}

fn prepare_old_face_data_size_counts_four_bytes_per_matrix_element_plus_21(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let npc = new_npc(e);
    npc_returns(e, 0x0096_11e0, 2);
    npc_returns(e, 0x0044_1110, 3);
    if stage == 0 {
        return args![npc, 0u32].to_vec();
    }

    e.call(0x0060_9c70, &args![npc, 0u32]);

    npc_returns(e, 0x0096_11e0, 0x4000);
    npc_returns(e, 0x0044_1110, 2);
    args![npc, 0u32].to_vec()
}

fn prepare_first_person_model_refresh_calls_the_process_and_repositions_the_player_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    e.map(0x011a_9000, 0x1000);
    let matrix: Vec<u8> = (0..0x24u8).collect();
    e.mem.write(0x011a_9448, &matrix);
    let process = object_with(e, 0x0c50_0000, &[(0x464, 0)]);
    let actor = e.mem.alloc(0x100);
    e.mem.set_u32(actor + 0x68, process);
    let flag_seen = Rc::new(RefCell::new(vec![]));
    let seen = flag_seen.clone();
    e.register_double(slot(0x0c50_0000, 0x464), move |e, _| {
        seen.borrow_mut().push(e.mem.u8(0x011c_5cb4));
        Ret::default()
    });
    started(e);
    if stage == 0 {
        return args![this, actor].to_vec();
    }

    e.call(0x0060_a890, &args![this, actor]);

    e.set_global(PLAYER_SINGLETON, actor);
    npc_returns(e, 0x0095_0bb0, 0x6600);
    npc_returns(e, 0x0045_bc00, 0x6700);
    npc_returns(e, 0x0056_fac0, 0x6800);
    if stage == 1 {
        return args![this, actor].to_vec();
    }

    e.call(0x0060_a890, &args![this, actor]);

    let _ = npc_calls(e, 0x0056_fac0);

    npc_returns(e, 0x0095_0bb0, 0);
    args![this, actor].to_vec()
}

fn prepare_replace_ref_model_rebuilds_once_for_an_actor_and_twice_for_the_player(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    let biped = e.mem.alloc(0x400);
    let node = object_with(e, 0x0c00_0000, &[(0xbc, 0)]);
    let actor = object_with(e, 0x0c01_0000, &[(0x1e8, biped)]);
    npc_returns(e, 0x0043_fcd0, node);
    started(e);
    if stage == 0 {
        return args![this, actor].to_vec();
    }

    e.call(0x0060_5d70, &args![this, actor]);

    let _ = npc_calls(e, 0x00a5_9c60);

    world(e);
    let this = new_npc(e);
    let biped = e.mem.alloc(0x400);
    let node = object_with(e, 0x0c00_0000, &[(0xbc, 0)]);
    let first_biped = e.mem.alloc(0x400);
    let first_node = object_with(e, 0x0c02_0000, &[(0xbc, 0)]);
    let player = object_with(e, 0x0c01_0000, &[(0x1e8, biped)]);
    e.set_global(PLAYER_SINGLETON, player);
    npc_returns(e, 0x0043_fcd0, node);
    npc_returns(e, 0x004e_af60, 1);
    npc_returns(e, 0x0095_0b00, first_biped);
    npc_returns(e, 0x0095_0bb0, first_node);
    started(e);
    args![this, player].to_vec()
}

fn prepare_init_item_list_drops_unresolved_items(e: &mut Engine) -> Vec<u32> {
    container_engine(e);
    e.register_double(TES_FORM_GET_FILE, |_, _| container_ret(0));
    e.register_double(TES_FORM_ADD_COMPILE_INDEX, |_, _| Ret::default());
    e.register_double(FORM_BY_ID, |_, a| container_ret(a[0]));

    cast_by(e, |o, _| if o >= 0x10 { o } else { 0 });
    e.register_double(PRINT_ERROR, |_, _| Ret::default());
    e.register_double(WORD_AT_C, |_, _| container_ret(0));
    e.register_double(FORM_NAME_LENGTH, |_, _| container_ret(0));
    e.register_double(CONTAINER_LIST_REMOVE, |e, a| {
        let _ = e.mem.u32(a[1]);
        let next = e.mem.u32(a[0] + 4);

        let after = e.mem.u32(next + 4);
        e.mem.set_u32(a[0] + 4, after);
        Ret::default()
    });
    let a = container_object(e, 1, 1, 0);
    let b = container_object(e, 1, 0x20, 0);
    let d = container_object(e, 1, 2, 0);
    let f = container_object(e, 1, 0x30, 0);
    let c = container(e, &[a, b, d, f]);
    let owner = e.mem.alloc(0x20);
    args![c, owner].to_vec()
}

fn prepare_health_formula_uses_level_attribute_and_optionally_the_stored_health(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    npc_engine(e);
    let this = formula_npc(e);
    e.set(this, TESNPC::iHealth, 50);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0060_3fc0, &args![this, 1u32]);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0060_3fc0, &args![this, 0u32]);

    e.mem
        .set_u16(this.addr() + COMPONENT_ACTOR_BASE_DATA + 8, 0);
    if stage == 2 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0060_3fc0, &args![this, 1u32]);

    e.set(this, TESNPC::iHealth, 0);
    if stage == 3 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0060_3fc0, &args![this, 1u32]);
    e.set(this, TESNPC::iHealth, 50);
    e.mem.set_f32(0x011c_d908 + 4, -1000.0);
    e.mem
        .set_u16(this.addr() + COMPONENT_ACTOR_BASE_DATA + 8, 9);
    args![this, 1u32].to_vec()
}

fn prepare_fatigue_formula_uses_the_fatigue_or_its_default(e: &mut Engine, stage: u32) -> Vec<u32> {
    npc_engine(e);
    let this = formula_npc(e);

    e.mem.set_u32(FAKE_COMPONENT_VTABLE + 0x60, 0x0ba2_0010);
    e.register_double(0x0ba2_0010, |_, _| ret(30));
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0060_40d0, &args![this, 1u32]);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0060_40d0, &args![this, 0u32]);

    e.register_double(0x0ba2_0010, |_, _| ret(0));
    args![this, 1u32].to_vec()
}

fn prepare_init_worn_visits_the_slots_in_the_exes_order_and_equips_what_is_worn(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    let item = e.mem.alloc(0x20);
    e.mem.set_u8(item + 4, 0x28);
    let entry = block(e, 0x20, &[(8, item)]);
    let (actor, biped, _changes) = worn_actor(e, &[(3, entry)]);
    started(e);
    if stage == 0 {
        return args![this, actor, biped].to_vec();
    }

    e.call(0x0060_6050, &args![this, actor, biped]);
    let _slots: Vec<u32> = npc_calls(e, 0x004c_8c10).iter().map(|c| c[1]).collect();
    let mut expected = vec![0, 1, 2, 4];
    expected.extend(6..=0x13);
    expected.extend([3, 5]);

    world(e);
    let this = new_npc(e);
    let (actor, _, _) = worn_actor(e, &[]);
    started(e);
    args![this, actor, 0u32].to_vec()
}

fn prepare_worn_items_are_put_on_the_biped_and_the_models_refreshed(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    e.set(this, TESNPC::iActorBaseFlags, 1);
    e.mem.set_u32(this.addr() + COMPONENT_RACE + 4, 0x7ace);
    let biped = e.mem.alloc(0x400);
    let node = object_with(e, 0x0c02_0000, &[(0xbc, 0)]);
    let process = object_with(e, 0x0c03_0000, &[(0x468, 0), (0x470, 0)]);
    let actor = object_with(e, 0x0c04_0000, &[(0x1d0, node)]);
    e.mem.set_u32(actor + 0x68, process);
    let items = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
    for item in items {
        e.mem.set_u8(item + 4, 0x28);
    }
    let cells = block(e, 8, &[(0, items[0]), (4, items[1])]);
    npc_returns(e, 0x0044_ddc0, 2);
    e.register_double(0x006a_7ad0, move |_, a| ret(cells + a[1] * 4));
    let worn = e.mem.alloc(0x20);
    started(e);
    args![this, actor, biped, worn].to_vec()
}

fn prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    npc_engine(e);
    let this = new_npc(e);
    let component = this.addr() + COMPONENT_ACTOR_BASE_DATA;

    e.register_double(0x0058_db10, |_, a| ret(0xd000 + a[0]));
    let player = e.mem.alloc(0x800);
    e.set_global(PLAYER_SINGLETON, player);

    e.mem.set_u32(component + 0x20, 0xaaaa);
    if stage == 0 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);

    e.mem.set_u32(component + 0x20, 0);
    if stage == 1 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);
    let race = e.mem.alloc(0x600);
    e.mem.set_u32(race + 0x4fc, 0xb0);
    e.mem.set_u32(race + 0x500, 0xb1);
    e.set(this, TESNPC::pFormRace, Ptr::new(race));
    if stage == 2 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);
    e.set(this, TESNPC::iActorBaseFlags, 1);
    if stage == 3 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);

    e.mem.set_u32(player + 0x20, this.addr());
    e.mem.set_u32(component + 0x20, 0);
    e.set(this, TESNPC::iActorBaseFlags, 0);
    if stage == 4 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);
    e.mem.set_u32(component + 0x20, 0);
    e.mem.set_u8(player + 0x7c5, 1);
    if stage == 5 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);
    e.mem.set_u32(component + 0x20, 0);
    e.set(this, TESNPC::iActorBaseFlags, 1);
    if stage == 6 {
        return args![component].to_vec();
    }

    e.call(0x0060_46a0, &args![component]);
    e.mem.set_u8(player + 0x7c5, 0);
    e.mem.set_u32(component + 0x20, 0);
    args![component].to_vec()
}

fn prepare_add_object_merges_equal_items_or_adds_a_new_one(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_engine(e);
    e.register_double(EXTRA_DIFFERS, |_, a| container_ret((a[0] != a[1]) as u32));
    let a = container_object(e, 2, 5, 0);
    let b = container_object(e, 1, 6, 0x30);
    let c = container(e, &[a, b]);
    if stage == 0 {
        return args![c, 0u32, 1i32, 0u32].to_vec();
    }

    e.call(0x0048_18e0, &args![c, 0u32, 1i32, 0u32]);
    if stage == 1 {
        return args![c, 5u32, 0i32, 0u32].to_vec();
    }

    e.call(0x0048_18e0, &args![c, 5u32, 0i32, 0u32]);
    if stage == 2 {
        return args![c, 5u32, 3i32, 0u32].to_vec();
    }

    e.call(0x0048_18e0, &args![c, 5u32, 3i32, 0u32]);
    if stage == 3 {
        return args![c, 6u32, 2i32, 0x30u32].to_vec();
    }

    e.call(0x0048_18e0, &args![c, 6u32, 2i32, 0x30u32]);
    args![c, 5u32, 4i32, 0x40u32].to_vec()
}

fn prepare_activate_quits_vats_and_opens_the_menu_for_the_player_facing_a_vats_target(
    e: &mut Engine,
) -> Vec<u32> {
    let w = activate_world(e);
    e.set_global(PLAYER_SINGLETON, w.activator);

    let (a, raw) = (w.activator, 0x7001u32);
    e.register_double(NPC_RT_DYNAMIC_CAST, move |_, args| {
        ret(if args[0] == raw { a } else { args[0] })
    });
    npc_returns(e, 0x0049_3bb0, 1);
    npc_returns(e, 0x0056_6950, 1);
    started(e);
    let this = w.this;
    let target = w.target;
    args![this, target, raw, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_init_worn_object_adds_models_by_form_type_and_walks_model_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    e.set(this, TESNPC::iActorBaseFlags, 1);
    let biped = e.mem.alloc(0x400);

    let weapon = e.mem.alloc(0x20);
    e.mem.set_u8(weapon + 4, 0x28);
    started(e);
    if stage == 0 {
        return args![this, 0u32, biped, weapon].to_vec();
    }

    let item = e.mem.alloc(0x20);
    npc_returns(e, 0x0048_0db0, 0x6d6d);
    if stage == 1 {
        return args![this, 0u32, biped, item].to_vec();
    }

    e.call(0x0060_61b0, &args![this, 0u32, biped, item]);

    npc_returns(e, 0x0048_0db0, 0);
    npc_returns(e, 0x0048_2720, 0x4040);
    if stage == 2 {
        return args![this, 0u32, biped, item].to_vec();
    }

    e.call(0x0060_61b0, &args![this, 0u32, biped, item]);

    let first_form = e.mem.alloc(0x20);
    let second_form = e.mem.alloc(0x20);
    let node_two = block(e, 0x10, &[(0, second_form), (4, 0)]);
    let node_one = block(e, 0x10, &[(0, first_form), (4, node_two)]);
    let list = block(e, 0x10, &[(4, 0x1111)]);
    npc_returns(e, 0x0047_5020, list);
    npc_returns(e, 0x0050_0940, node_one);
    e.register_double(0x0048_0db0, |_, a| {
        ret(if a[0] == 0 { 0 } else { a[0] + 0x1000 })
    });
    e.register_double(LIST_NODE_IS_EMPTY, move |_, a| {
        ret((a[0] == node_two) as u32)
    });
    args![this, 0u32, biped, item].to_vec()
}

fn prepare_default_model_list_collects_the_biped_models_and_the_extra_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let npc = new_npc(e);
    e.set(npc, TESNPC::iActorBaseFlags, 1);
    let items: Vec<u32> = (0..6).map(|_| e.mem.alloc(0x100)).collect();
    let held = items.clone();

    e.register_double(0x0048_29c0, move |_, a| {
        ret(match a[2] {
            0 => held[0],
            2 => held[2],
            5 => held[5],
            _ => 0,
        })
    });
    e.register_double(0x0048_11e0, |_, a| ret(0x9000 + a[1] + (a[0] & 0xfff)));
    let covering = items[2] + 0x70;
    e.register_double(0x0048_0af0, move |_, a| {
        ret((a[0] == covering && a[1] == 5) as u32)
    });
    e.register_double(0x0096_a2d0, |_, a| ret(a[0]));
    let appended = Rc::new(RefCell::new(vec![]));
    let seen = appended.clone();
    e.register_double(0x005a_e3d0, move |e, a| {
        seen.borrow_mut().push(e.mem.u32(a[1]));
        Ret::default()
    });
    if stage == 0 {
        return args![npc, 1u32, 0u32].to_vec();
    }

    let _ = e.call(0x0060_af90, &args![npc, 1u32, 0u32]).u32();

    let _ = |item: u32| 0x9000 + 1 + ((item + 0x70) & 0xfff);

    appended.borrow_mut().clear();
    let source = e.mem.alloc(0x100);
    npc_returns(e, 0x0048_2910, source);

    object_with(e, 0x0c71_0000, &[(0x14, 0x9998)]);
    e.mem.set_u32(source + 0x3c, 0x0c71_0000);
    if stage == 1 {
        return args![npc, 0u32, 1u32].to_vec();
    }

    e.call(0x0060_af90, &args![npc, 0u32, 1u32]);

    appended.borrow_mut().clear();
    npc_returns(e, 0x0048_2910, 0);
    args![npc, 0u32, 1u32].to_vec()
}

fn prepare_add_to_inventory_changes_and_mark_the_change(e: &mut Engine, stage: u32) -> Vec<u32> {
    changes_engine(e, true, false, false);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_4000, 0x1000);
    e.mem.set_f32(0x0101_41cc, 0.001);
    let extra = e.mem.alloc(12);
    e.mem.set_f32(extra + 8, 1.0);
    let a = container_object(e, 0x1_0003, 5, extra);
    let c = container(e, &[a]);
    let changes = e.mem.alloc(0x10);
    e.mem.set_u32(changes + 4, 0x0730_0000);
    if stage == 0 {
        return args![c, 0x99u32, 0u32].to_vec();
    }

    e.call(0x0048_2770, &args![c, 0x99u32, 0u32]);
    if stage == 1 {
        return args![c, 0x99u32, changes].to_vec();
    }

    e.call(0x0048_2770, &args![c, 0x99u32, changes]);
    let add = &calls_to(e, INVENTORY_CHANGES_ADD)[0];
    let _ = add[2];

    for (first, second, third, _marks) in [
        (false, false, false, 0),
        (true, true, false, 0),
        (true, true, true, 1),
    ] {
        changes_engine(e, first, second, third);
        let a = container_object(e, 1, 5, 0);
        let c = container(e, &[a]);
        let changes = e.mem.alloc(0x10);
        e.mem.set_u32(changes + 4, 0x0730_0000);
        e.call(0x0048_2770, &args![c, 0u32, changes]);
    }

    changes_engine(e, true, false, false);
    let c = container(e, &[]);
    let changes = e.mem.alloc(0x10);
    args![c, 0u32, changes].to_vec()
}

fn prepare_revert_undoes_what_the_buffer_no_longer_carries(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    let npc = new_npc(e);
    let race = e.mem.alloc(0x600);
    e.mem.set_u32(npc.addr() + COMPONENT_RACE + 4, race);
    let original = e.mem.alloc(0x600);
    e.set(npc, TESNPC::pOriginalRace, Ptr::new(original));
    e.mem.set_f32(race + 0x60, 1.0);
    e.set(npc, TESNPC::fHeight, 1.0);
    set_change_flags(e, 0x200_0000 | 0x800 | 0x100_0000, 0);
    let alternate = e.mem.alloc(0x80);
    e.set(npc, TESNPC::pAlternateFaceOffsetCoord, Ptr::new(alternate));
    e.set(npc, TESNPC::iActorBaseFlags, 1);
    let buffer = e.mem.alloc(0x40);
    started(e);
    if stage == 0 {
        return args![npc, buffer].to_vec();
    }

    e.call(0x0060_99f0, &args![npc, buffer]);

    set_change_flags(
        e,
        0x200_0000 | 0x800 | 0x100_0000,
        0x200_0000 | 0x800 | 0x100_0000,
    );
    e.set(npc, TESNPC::pOriginalRace, Ptr::new(original));
    args![npc, buffer].to_vec()
}

fn prepare_old_face_data_is_written_element_by_element_then_ids_and_the_sex_byte(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let npc = new_npc(e);
    e.set(npc, TESNPC::iActorBaseFlags, 1);
    e.mem.set_u32(npc.addr() + COMPONENT_RACE + 4, 0xa001);
    e.set(npc, TESNPC::pHair, Ptr::new(0xa002));
    e.set(npc, TESNPC::fHairLength, 0.5);
    e.set(npc, TESNPC::iHairColor, 0x0102_0304);
    npc_returns(e, 0x0096_11e0, 1);
    npc_returns(e, 0x0044_1110, 1);
    let cells = block(e, 0x20, &[(0, 0x4040_0000)]);
    npc_returns(e, MATRIX_ITERATOR_AT, 0x1111);
    npc_returns(e, ITERATOR_ELEMENT, cells);

    e.register_double(GET_FORM_ID, |_, a| ret(a[0] + 1));
    let written = Rc::new(RefCell::new(vec![]));
    for (address, tag) in [(0x0048_4ce0u32, 'D'), (0x0048_4d20u32, 'I')] {
        let sink = written.clone();
        e.register_double(address, move |e, a| {
            sink.borrow_mut().push((tag, e.mem.bytes(a[1], a[2])));
            Ret::default()
        });
    }
    if stage == 0 {
        return args![npc, 0u32].to_vec();
    }

    e.call(0x0060_9d60, &args![npc, 0u32]);
    let words = |v: u32| v.to_le_bytes().to_vec();
    let mut expected = vec![('D', words(0x4040_0000)); 4];
    expected.extend([
        ('I', words(0xa002)),
        ('I', words(0xa003)),
        ('I', words(0)),
        ('D', words(0.5f32.to_bits())),
        ('D', words(0x0102_0304)),
        ('D', vec![1]),
    ]);

    world(e);
    let npc = new_npc(e);
    npc_returns(e, 0x0096_11e0, 0);
    let written = Rc::new(RefCell::new(vec![]));
    let sink = written.clone();
    e.register_double(0x0048_4d20, move |e, a| {
        sink.borrow_mut().push(e.mem.u32(a[1]));
        Ret::default()
    });
    let sex = Rc::new(RefCell::new(vec![]));
    let sink = sex.clone();
    e.register_double(0x0048_4ce0, move |e, a| {
        if a[2] == 1 {
            sink.borrow_mut().push(e.mem.u8(a[1]));
        }
        Ret::default()
    });
    args![npc, 0u32].to_vec()
}

fn prepare_face_nodes_are_hidden_for_a_worn_body_and_otherwise_follow_the_head_slots(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    let nodes = face_nodes(e, &[(0, 0x7100)]);
    started(e);
    if stage == 0 {
        return args![this, 0u32, nodes.root].to_vec();
    }

    e.call(0x0060_62e0, &args![this, 0u32, nodes.root]);

    world(e);
    let this = new_npc(e);
    let nodes = face_nodes(e, &[]);
    started(e);
    if stage == 1 {
        return args![this, 0u32, nodes.root].to_vec();
    }

    e.call(0x0060_62e0, &args![this, 0u32, nodes.root]);

    world(e);
    let this = new_npc(e);
    let nodes = face_nodes(e, &[(1, 0x7101), (10, 0x710a)]);
    started(e);
    args![this, 0u32, nodes.root].to_vec()
}

fn prepare_face_nodes_need_a_root_and_both_face_gen_children(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world(e);
    let this = new_npc(e);
    let nodes = face_nodes(e, &[]);
    npc_returns(e, 0x0043_fcd0, 0);
    started(e);
    if stage == 0 {
        return args![this, 0x1234u32, 0u32].to_vec();
    }

    e.call(0x0060_62e0, &args![this, 0x1234u32, 0u32]);

    npc_returns(e, 0x0043_fcd0, nodes.root);
    if stage == 1 {
        return args![this, 0x1234u32, 0u32].to_vec();
    }

    e.call(0x0060_62e0, &args![this, 0x1234u32, 0u32]);

    e.register_double(FIND_NODE_BY_NAME, |_, a| ret((a[1] == 0x0102_0408) as u32));
    args![this, 0u32, nodes.root].to_vec()
}

fn prepare_load_reads_npc_data_class_and_the_race_with_its_follow_on_changes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = save_load_world(e, 0x200 | 0x400, 0);
    let data: Vec<u8> = (1..=0x1c).collect();
    w.bytes.borrow_mut().push_back(data.clone());
    w.ids.borrow_mut().push_back(0x2001);
    npc_returns(e, 0x0042_ce90, 1);
    started(e);
    if stage == 0 {
        return args![w.npc, w.buffer].to_vec();
    }

    e.call(0x0060_9220, &args![w.npc, w.buffer]);

    let w = save_load_world(e, 0x200_0000, 0);
    let old_race = e.mem.alloc(0x600);
    let new_race = e.mem.alloc(0x600);
    e.mem.set_f32(old_race + 0x60, 1.0);
    e.mem.set_f32(new_race + 0x60, 2.0);
    e.mem.set_u32(w.npc.addr() + COMPONENT_RACE + 4, old_race);
    e.set(w.npc, TESNPC::fHeight, 1.0);
    w.ids.borrow_mut().extend([new_race, 0x3003]);
    started(e);
    if stage == 1 {
        return args![w.npc, w.buffer].to_vec();
    }

    e.call(0x0060_9220, &args![w.npc, w.buffer]);

    let w = save_load_world(e, 0x200_0000, 0);
    let race = e.mem.alloc(0x600);
    e.mem.set_f32(race + 0x60, 1.0);
    e.mem.set_u32(w.npc.addr() + COMPONENT_RACE + 4, race);
    e.set(w.npc, TESNPC::fHeight, 1.5);
    w.ids.borrow_mut().extend([race, 0]);
    started(e);
    args![w.npc, w.buffer].to_vec()
}

fn prepare_load_applies_the_face_and_reports_what_changed(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = save_load_world(e, 0x800, 0xd);
    let mut queue = w.bytes.borrow_mut();
    queue.push_back(vec![1]);
    for k in 0..8u32 {
        queue.push_back(
            (if k == 3 { 5.0f32 } else { 0.0 })
                .to_bits()
                .to_le_bytes()
                .to_vec(),
        );
    }
    queue.push_back(0.5f32.to_bits().to_le_bytes().to_vec());
    queue.push_back(0x0102_0304u32.to_le_bytes().to_vec());
    drop(queue);
    w.ids.borrow_mut().extend([0x4001, 0x4002]);
    e.set(w.npc, TESNPC::pHair, Ptr::new(0x4001));
    e.set(w.npc, TESNPC::pEyeColor, Ptr::new(0x4002));
    e.set(w.npc, TESNPC::fHairLength, 0.5);
    e.set(w.npc, TESNPC::iHairColor, 0x0102_0304);
    started(e);
    if stage == 0 {
        return args![w.npc, w.buffer].to_vec();
    }

    e.call(0x0060_9220, &args![w.npc, w.buffer]);
    let _ = e.get(w.npc, TESNPC::pAlternateFaceOffsetCoord);

    let w = save_load_world(e, 0x800, 0xd);
    let mut queue = w.bytes.borrow_mut();
    queue.push_back(vec![0]);
    for _ in 0..8 {
        queue.push_back(vec![0, 0, 0, 0]);
    }
    queue.push_back(0.5f32.to_bits().to_le_bytes().to_vec());
    queue.push_back(0x0102_0304u32.to_le_bytes().to_vec());
    drop(queue);
    w.ids.borrow_mut().extend([0x4001, 0x4002]);
    e.set(w.npc, TESNPC::pHair, Ptr::new(0x4001));
    e.set(w.npc, TESNPC::pEyeColor, Ptr::new(0x4002));
    e.set(w.npc, TESNPC::fHairLength, 0.5);
    e.set(w.npc, TESNPC::iHairColor, 0x0102_0304);
    started(e);
    if stage == 1 {
        return args![w.npc, w.buffer].to_vec();
    }

    e.call(0x0060_9220, &args![w.npc, w.buffer]);

    let w = save_load_world(e, 0x800, 0xd);
    let mut queue = w.bytes.borrow_mut();
    queue.push_back(vec![0]);
    for _ in 0..8 {
        queue.push_back(vec![0, 0, 0, 0]);
    }
    queue.push_back(0.5f32.to_bits().to_le_bytes().to_vec());
    queue.push_back(0x0102_0305u32.to_le_bytes().to_vec());
    drop(queue);
    w.ids.borrow_mut().extend([0x4001, 0x4002]);
    e.set(w.npc, TESNPC::pHair, Ptr::new(0x4001));
    e.set(w.npc, TESNPC::pEyeColor, Ptr::new(0x4002));
    e.set(w.npc, TESNPC::fHairLength, 0.5);
    e.set(w.npc, TESNPC::iHairColor, 0x0102_0304);
    started(e);
    args![w.npc, w.buffer].to_vec()
}

fn prepare_load_applies_the_sex_bit_and_the_load_flag(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = save_load_world(e, 0x100_0000, 0);
    w.bytes.borrow_mut().push_back(vec![1]);
    started(e);
    if stage == 0 {
        return args![w.npc, w.buffer].to_vec();
    }

    e.call(0x0060_9220, &args![w.npc, w.buffer]);

    let w = save_load_world(e, 0x100_0000, 0);
    w.bytes.borrow_mut().push_back(vec![0]);
    started(e);
    args![w.npc, w.buffer].to_vec()
}

fn prepare_init_item_does_nothing_for_a_form_that_is_already_initialized(
    e: &mut Engine,
) -> Vec<u32> {
    npc_engine(e);
    let this = new_npc(e);
    e.register_double(0x0040_13e0, |_, _| ret(1));
    started(e);
    args![this].to_vec()
}

fn prepare_init_item_initializes_components_and_resolves_class_and_combat_style(
    e: &mut Engine,
) -> Vec<u32> {
    npc_engine(e);
    let this = new_npc(e);
    let _ = this.addr();
    give_vtables(e, this, true, 0);
    e.set(this, TESNPC::iActorBaseFlags, 4);
    e.set(this, TESNPC::pCl, Ptr::new(0x1234));
    e.set(this, TESNPC::pCombatStyle, Ptr::new(0x4321));

    e.register_double(0x0048_4e60, |_, _| ret(0x5555));
    e.register_double(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        ret(0)
    });
    e.register_double(0x0048_39c0, |_, a| {
        ret(if a[0] == 0x0100_1234 { 0x7000 } else { 0 })
    });
    e.register_double(0x0050_5000, |_, _| ret(0x9999));
    e.set(this, TESNPC::iFormID, 0x0100_0abc);

    let race = e.mem.alloc(0x100);
    e.mem.set_f32(race + 0x60, 1.75);
    e.set(this, TESNPC::pFormRace, Ptr::new(race));
    started(e);
    args![this].to_vec()
}

fn prepare_init_item_keeps_a_valid_combat_style_and_a_set_height(e: &mut Engine) -> Vec<u32> {
    npc_engine(e);
    let this = new_npc(e);
    give_vtables(e, this, false, 0);
    e.set(this, TESNPC::pCombatStyle, Ptr::new(0x4321));
    e.set(this, TESNPC::fHeight, 2.0);
    e.set(this, TESNPC::iHealth, 40);
    e.register_double(0x0048_39c0, |_, _| ret(0x6000));
    started(e);
    args![this].to_vec()
}

fn prepare_save_writes_the_entries_in_a_length_prefixed_block_and_load_reads_them_back(
    e: &mut Engine,
) -> Vec<u32> {
    fx(e);
    e.set_global(PLAYER_GLOBAL, PLAYER);
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
    e.mem.set_u32(SAVE_OBJECT + 0x20, 1);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    e.mem.set_u32(form_a + 0xc, 0x1234);
    let change = entry(e, form_a, &[], 2);
    put_entry(e, this, change);
    e.call(0x004d3ab0, &args![this]);

    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
    e.mem.set_u32(LOOKUP_CELL, form_a);
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        returns(if a[3] == TYPE_TES_BOUND_OBJECT {
            a[0]
        } else {
            0
        })
    });
    let other_owner = object(e);
    let loaded = inventory(e, &[], other_owner);
    args![loaded].to_vec()
}

fn prepare_save_logs_the_bytes_and_a_wrong_load_tag_and_length(e: &mut Engine) -> Vec<u32> {
    fx(e);
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
    e.mem.set_u8(LOG_FLAG, 1);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    e.call(0x004d3ab0, &args![this]);

    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
    e.mem.set_u32(SAVE_OBJECT + 0x20, 1);
    e.mem.set_u8(SAVE_OBJECT + 0x80, 9);
    e.mem.set_u32(STREAM, 0x1111_1111);
    e.mem.set_u16(STREAM + 4, 100);
    e.mem.set_u16(STREAM + 6, 0);
    e.register_double(RT_DYNAMIC_CAST, |_, a| returns(a[0]));
    let loaded = inventory(e, &[], owner);
    args![loaded].to_vec()
}

fn prepare_load_deletes_entries_whose_form_is_missing(e: &mut Engine) -> Vec<u32> {
    fx(e);
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);

    e.mem.set_u16(STREAM, 1);
    e.mem.set_u32(STREAM + 2, 0x77);
    e.mem.set_u32(STREAM + 6, 5);
    e.mem.set_u32(STREAM + 10, 0);
    e.mem.set_u32(LOOKUP_CELL, 0);
    e.register_double(RT_DYNAMIC_CAST, |_, a| returns(a[0]));
    let owner = object(e);
    let this = inventory(e, &[], owner);
    args![this].to_vec()
}

fn prepare_save_writes_the_blocks_the_change_flags_ask_for(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    let npc = new_npc(e);
    e.set(npc, TESNPC::iActorBaseFlags, 1);
    let data: Vec<u8> = (1..=0x1c).collect();
    e.mem.write(npc.addr() + 0x114, &data);
    e.set(npc, TESNPC::pCl, Ptr::new(0xc1a5));
    e.mem.set_u32(npc.addr() + COMPONENT_RACE + 4, 0xa001);
    e.set(npc, TESNPC::pOriginalRace, Ptr::new(0xa002));
    e.set(npc, TESNPC::pHair, Ptr::new(0xa003));
    e.set(npc, TESNPC::pEyeColor, Ptr::new(0xa004));
    e.set(npc, TESNPC::fHairLength, 0.25);
    e.set(npc, TESNPC::iHairColor, 0x0a0b_0c0d);

    let third = block(e, 0x10, &[(0, 0xb003), (4, 0)]);
    let second = block(e, 0x10, &[(0, 0), (4, third)]);
    e.mem.set_u32(npc.addr() + 0x1dc, 0xb001);
    e.mem.set_u32(npc.addr() + 0x1e0, second);
    matrix_storage(e, 1, 2);
    for k in 0..4u32 {
        let matrix = npc.addr() + 0x134 + (k / 2) * 0x40 + (k % 2) * 0x20;
        e.mem.set_f32(matrix, 10.0 + 2.0 * k as f32);
        e.mem.set_f32(matrix + 4, 11.0 + 2.0 * k as f32);
    }
    set_change_flags(e, 0, 0x200 | 0x400 | 0x200_0000 | 0x800 | 0x100_0000);
    let written = save_recorder(e);
    let buffer = e.mem.alloc(0x40);
    started(e);
    if stage == 0 {
        return args![npc, buffer].to_vec();
    }

    e.call(0x0060_8f00, &args![npc, buffer]);

    let word = |v: u32| v.to_le_bytes().to_vec();
    let mut expected = vec![
        ('B', data),
        ('F', word(0xc1a5)),
        ('F', word(0xa001)),
        ('F', word(0xa002)),
        ('B', vec![0]),
    ];
    for k in 0..8u32 {
        expected.push(('B', word((10.0 + k as f32).to_bits())));
    }
    expected.extend([
        ('F', word(0xa003)),
        ('F', word(0xa004)),
        ('B', word(0.25f32.to_bits())),
        ('B', word(0x0a0b_0c0d)),
        ('F', word(0xb001)),
        ('F', word(0xb003)),
        ('S', [2u32.to_le_bytes(), 0x7007u32.to_le_bytes()].concat()),
        ('B', vec![1]),
    ]);

    let alternate = e.mem.alloc(0x80);
    e.set(npc, TESNPC::pAlternateFaceOffsetCoord, Ptr::new(alternate));
    written.borrow_mut().clear();
    started(e);
    if stage == 1 {
        return args![npc, buffer].to_vec();
    }

    e.call(0x0060_8f00, &args![npc, buffer]);

    set_change_flags(e, 0, 0);
    written.borrow_mut().clear();
    args![npc, buffer].to_vec()
}

fn prepare_best_ammunition_is_the_most_desirable_of_container_and_changes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx3(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let reference = object(e);
    if stage == 0 {
        return args![this, reference, 0u32].to_vec();
    }

    e.call(0x004c6f60, &args![this, reference, 0u32]);
    let low = form(e, 0x29, 0, 0);
    let high = form(e, 0x29, 0, 0);
    e.mem.set_f32(low + 0x30, 1.0);
    e.mem.set_f32(high + 0x30, 2.0);
    give_container(e, owner, &[(10, low), (5, high)]);
    if stage == 1 {
        return args![this, reference, 0u32].to_vec();
    }

    let _ = e.call(0x004c6f60, &args![this, reference, 0u32]).u32();

    let kept = form(e, 0x29, 0, 0);
    e.mem.set_f32(kept + 0x30, 3.0);
    let list_extra = extra(e);
    let change = entry(e, kept, &[list_extra], 4);
    put_entry(e, this, change);
    args![this, reference, 0u32].to_vec()
}

fn prepare_give_items_to_a_reference_and_the_player(e: &mut Engine, stage: u32) -> Vec<u32> {
    give_engine(e, false);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_4000, 0x1000);
    e.mem.set_f32(0x0101_41cc, 0.001);
    let extra = e.mem.alloc(12);
    e.mem.set_f32(extra + 8, 1.0);
    let a = container_object(e, 3, 5, extra);
    let b = container_object(e, 2, 6, 0);
    let c = container(e, &[a, b]);
    let target = e.mem.alloc(0x68);
    if stage == 0 {
        return args![c, target, 0u8].to_vec();
    }

    e.call(0x0048_21a0, &args![c, target, 0u8]);
    let adds = calls_to(e, REFERENCE_ADD_ITEM);

    let _ = adds[0][2];

    give_engine(e, true);
    let s = container_object(e, 2, 9, 0);
    let last = container_object(e, 4, 5, 0);
    let c = container(e, &[s, last]);
    if stage == 1 {
        return args![c, PLAYER_REF, 0u8].to_vec();
    }

    e.call(0x0048_21a0, &args![c, PLAYER_REF, 0u8]);
    let _ = calls_to(e, ACTOR_ADD);

    let _ = calls_to(e, CONTAINER_SCRIPT_RUN);

    give_engine(e, true);
    let one = container_object(e, 1, 6, 0);
    let c = container(e, &[one]);
    if stage == 2 {
        return args![c, PLAYER_REF, 1u8].to_vec();
    }

    e.call(0x0048_21a0, &args![c, PLAYER_REF, 1u8]);
    args![c, PLAYER_REF, 0u8].to_vec()
}

fn prepare_load_reads_the_form_the_number_and_the_lists(e: &mut Engine, stage: u32) -> Vec<u32> {
    more(e);
    let loaded = form(e, 0x28, 0, 0);
    e.mem.set_u32(LOOKUP_CELL, loaded);
    set(e, CAST_TABLE, 0x2c, 0x5555);
    set(e, SAVE_OBJECT, 0x20, 1);
    put_item_stream(e, 0x424c_4f4b, 20, 2);
    let this = e.new_object::<ItemChange>();
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004be930, &args![this]);

    let _ = items(e, e.get(this, ItemChange::pExtraObjectList).addr());

    set(e, SAVE_OBJECT, 0x20, 0);
    e.mem.set_u32(STREAM, 0xabc);
    e.mem.set_u32(STREAM + 4, 9);
    e.mem.set_u32(STREAM + 8, 0);
    start_stream(e);
    let empty = e.new_object::<ItemChange>();
    e.set(empty, ItemChange::pExtraObjectList, Ptr::new(0x1234));
    args![empty].to_vec()
}

fn prepare_load_logs_a_wrong_tag_and_a_wrong_length(e: &mut Engine, stage: u32) -> Vec<u32> {
    more(e);
    name_slot(e);
    let loaded = object(e);
    e.mem.set_u32(LOOKUP_CELL, loaded);
    set(e, SAVE_OBJECT, 0x20, 1);
    e.mem.set_u8(SAVE_OBJECT + 0x80, 0x2a);

    put_item_stream(e, 0x1234_5678, 20, 2);
    let this = e.new_object::<ItemChange>();
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004be930, &args![this]);

    put_item_stream(e, 0x424c_4f4b, 18, 2);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004be930, &args![this]);
    put_item_stream(e, 0x424c_4f4b, 22, 2);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x004be930, &args![this]);

    current_record(e, 0x0210_2300, 0x14, 0x20, 7);
    set(e, SAVE_OBJECT, 0x84, 0x0210_2300);

    put_item_stream(e, 0x1234_5678, 18, 2);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x004be930, &args![this]);

    put_item_stream(e, 0x424c_4f4b, 22, 2);
    args![this].to_vec()
}

fn prepare_best_armor_of_a_slot_scores_the_container_and_the_changes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx4(e);
    use_armor_rating(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);

    let low = armor_form(e, 200, 3);
    let other_slot = armor_form(e, 300, 4);
    give_container(e, owner, &[(1, low), (1, other_slot)]);
    if stage == 0 {
        return args![this, 0u32, 3i32, 0u32].to_vec();
    }

    let _best = e.call(0x004c8220, &args![this, 0u32, 3i32, 0u32]).u32();
    if stage == 1 {
        return args![this, 0u32, 4i32, 0u32].to_vec();
    }

    let _ = e.call(0x004c8220, &args![this, 0u32, 4i32, 0u32]).u32();
    if stage == 2 {
        return args![this, 0u32, -1i32, 0u32].to_vec();
    }

    e.call(0x004c8220, &args![this, 0u32, -1i32, 0u32]);
    if stage == 3 {
        return args![this, 0u32, 9i32, 0u32].to_vec();
    }

    e.call(0x004c8220, &args![this, 0u32, 9i32, 0u32]);

    let carried = armor_form(e, 400, 3);
    let condition = extra(e);
    e.mem.set_f32(condition + X_HEALTH, 60.0);
    e.register_double(EXTRA_GET_BY_TYPE, |_, _| returns(1));
    let change = entry(e, carried, &[condition], 1);
    put_entry(e, this, change);
    args![this, 0u32, 3i32, 0u32].to_vec()
}

fn prepare_best_armor_returns_a_worn_one_that_can_not_be_taken_off(e: &mut Engine) -> Vec<u32> {
    tx4(e);
    let this = inventory(e, &[], 0);
    let worn_armor = armor_form(e, 100, 3);
    let list = worn_plain_extra(e);
    set(e, list, X_COUNT, 1);
    set(e, list, X_CAN_NOT_WEAR, 1);
    let change = entry(e, worn_armor, &[list], 1);
    put_entry(e, this, change);
    args![this, 0u32, 3i32, 1u32].to_vec()
}

fn prepare_head_rebuild_attaches_the_skin_and_builds_the_face_parameters(
    e: &mut Engine,
) -> Vec<u32> {
    let w = head_world(e);
    started(e);
    let _ = w.npc.addr();
    args![w.npc, w.actor].to_vec()
}

fn prepare_head_rebuild_stops_early_without_setting_actor_race_or_nodes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = head_world(e);
    e.mem.set_u8(0x011d_5a30 + 4, 0);
    started(e);
    if stage == 0 {
        return args![w.npc, w.actor].to_vec();
    }

    e.call(0x0060_56f0, &args![w.npc, w.actor]);

    let w = head_world(e);
    started(e);
    if stage == 1 {
        return args![w.npc, 0u32].to_vec();
    }

    e.call(0x0060_56f0, &args![w.npc, 0u32]);

    let w = head_world(e);
    e.register_double(FIND_NODE_BY_NAME, |_, _| ret(0));
    if stage == 2 {
        return args![w.npc, w.actor].to_vec();
    }

    e.call(0x0060_56f0, &args![w.npc, w.actor]);

    let w = head_world(e);
    e.set(w.npc, TESNPC::pFormRace, Ptr::NULL);
    if stage == 3 {
        return args![w.npc, w.actor].to_vec();
    }

    e.call(0x0060_56f0, &args![w.npc, w.actor]);

    let w = head_world(e);
    e.register_double(0x0be1_0001, |_, _| ret(1));
    e.set(w.npc, TESNPC::pEyeColor, Ptr::new(0xe2));
    started(e);
    args![w.npc, w.actor].to_vec()
}

fn prepare_head_rebuild_searches_the_first_childs_children_when_there_is_one(
    e: &mut Engine,
) -> Vec<u32> {
    let w = head_world(e);

    e.register_double(NODE_FIRST_CHILD, |_, a| ret(a[0]));
    started(e);
    args![w.npc, w.actor].to_vec()
}

fn prepare_merging_changes_adds_numbers_and_counts_of_equal_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let item_form = form(e, 0x1f, 0, 0);

    let first = entry(e, item_form, &[], 2);
    if stage == 0 {
        return args![this, first, 0u32].to_vec();
    }

    e.call(0x004c3380, &args![this, first, 0u32]);

    e.register_double(COMPARE_LIST_FOR_CONTAINER, |_, _| returns(0));
    let held = extra(e);
    set(e, held, 4, 1);
    set(e, held, X_COUNT, 3);
    let held_list = list(e, &[held]);
    e.mem.set_u32(first, held_list);
    let incoming = extra(e);
    set(e, incoming, 4, 1);
    set(e, incoming, X_COUNT, 2);
    let second = entry(e, item_form, &[incoming], 2);
    if stage == 1 {
        return args![this, second, 1u32].to_vec();
    }

    e.call(0x004c3380, &args![this, second, 1u32]);

    let other_form = form(e, 0x1f, 0, 0);
    let lone = entry(e, other_form, &[], 2);
    put_entry(e, this, lone);
    let cancel = entry(e, other_form, &[], -2);
    args![this, cancel, 0u32].to_vec()
}

fn prepare_init_values_computes_attributes_and_skills_from_the_class(e: &mut Engine) -> Vec<u32> {
    let (this, _) = values_world(e);
    let _ = this.addr();
    started(e);
    args![this, 0u32].to_vec()
}

fn prepare_init_values_hands_a_tag_skills_overflow_to_the_following_ones(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = values_world(e);
    e.mem.set_f32(0x011c_cf5c + 4, 100.0);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0060_3be0, &args![this, 0u32]);

    let (this, _) = values_world(e);
    args![this, 1u32].to_vec()
}

fn prepare_init_values_sets_the_ai_value_from_the_class_when_the_component_asks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = values_world(e);
    let _ = this.addr();
    e.mem.set_u32(FAKE_COMPONENT_VTABLE + 0x30, 0x0ba2_0020);
    e.register_double(0x0ba2_0020, |_, _| ret(1));
    started(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0060_3be0, &args![this, 0u32]);

    let (this, _) = values_world(e);
    e.set(this, TESNPC::pCl, Ptr::NULL);
    started(e);
    args![this, 0u32].to_vec()
}

fn prepare_init_values_ignores_the_class_for_the_player_base_with_that_class(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = values_world(e);
    e.set(this, TESNPC::iFormID, PLAYER_BASE_FORM_ID);

    e.mem.set_u32(0x011d_0e7c + 4, 0x1234);
    started(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0060_3be0, &args![this, 0u32]);

    let (this, _) = values_world(e);
    e.set(this, TESNPC::iFormID, PLAYER_BASE_FORM_ID);
    e.mem.set_u32(0x011d_0e7c + 4, 0x9999);
    args![this, 0u32].to_vec()
}

fn prepare_init_values_does_nothing_without_race_class_or_auto_calc(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = values_world(e);
    e.set(this, TESNPC::pFormRace, Ptr::NULL);
    started(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0060_3be0, &args![this, 0u32]);

    let (this, _) = values_world(e);
    give_vtables(e, this, false, 2);
    started(e);
    args![this, 0u32].to_vec()
}

fn prepare_add_object_makes_an_entry_with_a_counted_list(e: &mut Engine) -> Vec<u32> {
    equip_engine(e);
    let (this, item_form, _, _) = equip_setup(e, 0x28);
    e.register_double(vcall_address(0x100), |_, _| returns(0));
    let out = entry(e, item_form, &[], 0);
    args![this, item_form, 3i32, 0u32, 0u32, out].to_vec()
}

fn prepare_add_object_reuses_a_single_item_list(e: &mut Engine) -> Vec<u32> {
    equip_engine(e);
    let (this, item_form, _, _) = equip_setup(e, 0x28);
    let single = extra(e);
    set(e, single, X_COUNT, 1);
    set(e, single, 4, 1);
    let change = entry(e, item_form, &[single], 1);
    put_entry(e, this, change);
    let out = entry(e, item_form, &[], 0);
    args![this, item_form, 5i32, 0u32, 0u32, out].to_vec()
}

fn prepare_equip_makes_an_entry_and_a_worn_list_for_a_new_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    equip_engine(e);
    let (this, armor, actor, _) = equip_setup(e, 0x18);
    if stage == 0 {
        return args![this, armor, 3i32, actor, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, armor, 3i32, actor, 0u32, 1u32, 0u32],
    );
    let changes = inventory_list(e, this);

    let made = Ptr::<ItemChange>::new(changes[0]);

    let _ = items(e, e.get(made, ItemChange::pExtraObjectList).addr());

    let (other, armor_two, actor_two, _) = equip_setup(e, 0x18);
    args![other, armor_two, 1i32, actor_two, 0u32, 0u32, 1u32].to_vec()
}

fn prepare_equip_splits_one_item_off_a_stack(e: &mut Engine, stage: u32) -> Vec<u32> {
    equip_engine(e);
    let (this, armor, actor, _) = equip_setup(e, 0x18);

    let stack = hot_extra(e, 3);
    set(e, stack, X_DEFAULT, 1);
    set(e, stack, X_COUNT, 2);
    let entry_a = entry(e, armor, &[stack], 2);
    let head = e.get(this, InventoryChanges::pListofChanges).addr();
    list_call_with_item(e, LIST_ADD, head, entry_a);
    if stage == 0 {
        return args![this, armor, 1i32, actor, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, armor, 1i32, actor, 0u32, 1u32, 0u32],
    );
    let lists = items(e, e.mem.u32(entry_a));

    let (_rest, _worn) = (lists[0], lists[1]);

    e.register_double(vcall_address(0x14c), |_, _| returns(0));
    e.register_double(vcall_address(0x168), |_, _| returns(1));
    e.register_double(vcall_address(0x474), |_, _| returns(0));
    let (this, ammo, actor, _) = equip_setup(e, 0x29);
    let stack = hot_extra(e, -1);
    set(e, stack, X_COUNT, 5);
    set(e, stack, X_DEFAULT, 1);
    let entry_b = entry(e, ammo, &[stack], 5);
    let head = e.get(this, InventoryChanges::pListofChanges).addr();
    list_call_with_item(e, LIST_ADD, head, entry_b);
    args![this, ammo, 5i32, actor, 0u32, 1u32, 0u32].to_vec()
}

fn prepare_equip_wears_the_given_list_and_does_nothing_for_a_worn_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    equip_engine(e);
    let (this, armor, actor, _) = equip_setup(e, 0x18);
    let given = hot_extra(e, -1);
    let entry_a = entry(e, armor, &[given], 1);
    let head = e.get(this, InventoryChanges::pListofChanges).addr();
    list_call_with_item(e, LIST_ADD, head, entry_a);
    if stage == 0 {
        return args![this, armor, 1i32, actor, given, 7u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, armor, 1i32, actor, given, 7u32, 0u32],
    );

    if stage == 1 {
        return args![this, armor, 1i32, actor, given, 7u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, armor, 1i32, actor, given, 7u32, 0u32],
    );

    let (this, armor, actor, _) = equip_setup(e, 0x18);
    let fixed = hot_extra(e, -1);
    set(e, fixed, X_CAN_NOT_WEAR, 1);
    let entry_b = entry(e, armor, &[fixed], 1);
    let head = e.get(this, InventoryChanges::pListofChanges).addr();
    list_call_with_item(e, LIST_ADD, head, entry_b);
    args![this, armor, 1i32, actor, fixed, 0u32, 0u32].to_vec()
}

fn prepare_equip_tells_the_owner_and_counts_the_container(e: &mut Engine) -> Vec<u32> {
    equip_engine(e);
    let (_, armor, actor, _) = equip_setup(e, 0x18);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    e.mem.set_u32(LOOKUP_CELL + 8, 4);
    args![this, armor, 1i32, actor, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_equip_announces_armor_to_the_process(e: &mut Engine, stage: u32) -> Vec<u32> {
    equip_engine(e);
    e.register_double(vcall_address(0x6e4), |_, _| Ret::default());
    e.register_double(vcall_address(0x468), |_, _| Ret::default());
    let (this, armor, actor, _process) = equip_setup(e, 0x18);

    e.mem.set_u8(armor + ARMOR_BIPED_MODEL + 8, 0x20);
    if stage == 0 {
        return args![this, armor, 1i32, actor, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, armor, 1i32, actor, 0u32, 0u32, 0u32],
    );

    e.mem.set_u8(armor + ARMOR_BIPED_MODEL + 8, 0);

    let (other, armor_two, actor_two, _process_two) = equip_setup(e, 0x18);
    if stage == 1 {
        return args![other, armor_two, 1i32, actor_two, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![other, armor_two, 1i32, actor_two, 0u32, 0u32, 0u32],
    );

    for bits in [0x80u8, 0x04] {
        let (third, armor_three, actor_three, _) = equip_setup(e, 0x18);
        e.mem.set_u8(armor_three + ARMOR_BIPED_MODEL + 8, bits);
        e.call(
            0x004bffe0,
            &args![third, armor_three, 1i32, actor_three, 0u32, 0u32, 0u32],
        );
    }

    let (fourth, helmet, actor_four, _process_four) = equip_setup(e, 0x1a);
    if stage == 2 {
        return args![fourth, helmet, 1i32, actor_four, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![fourth, helmet, 1i32, actor_four, 0u32, 0u32, 0u32],
    );

    let (fifth, armor_five, actor_five, _) = equip_setup(e, 0x18);
    e.mem.set_u32(actor_five + 0x68, 0);
    args![fifth, armor_five, 1i32, actor_five, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_equip_a_weapon_keeps_a_new_item_in_the_process(e: &mut Engine, stage: u32) -> Vec<u32> {
    equip_engine(e);
    e.register_double(vcall_address(0x148), |_, _| returns(0));
    e.register_double(vcall_address(0x160), |_, _| returns(1));
    e.register_double(vcall_address(0x474), |_, _| returns(0));
    let (this, weapon, actor, _process) = equip_setup(e, 0x28);
    if stage == 0 {
        return args![this, weapon, 2i32, actor, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, weapon, 2i32, actor, 0u32, 1u32, 0u32],
    );
    let accepted = calls(e, vcall_address(0x160));

    let kept = Ptr::<ItemChange>::new(accepted[0][1]);

    let _ = items(e, e.get(kept, ItemChange::pExtraObjectList).addr());

    let _ = &calls(e, HANDLE_ENTRY_POINT)[0];

    e.mem.set_u8(LOG_FLAG + 4, 1);
    e.mem.set_u32(LOG_FLAG + 8, 0x1);
    let (other, weapon_two, actor_two, _) = equip_setup(e, 0x28);
    if stage == 1 {
        return args![other, weapon_two, 1i32, actor_two, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![other, weapon_two, 1i32, actor_two, 0u32, 1u32, 0u32],
    );

    e.mem.set_u32(LOG_FLAG + 8, actor_two);

    let (third, weapon_three, _, _) = equip_setup(e, 0x28);
    args![third, weapon_three, 1i32, actor_two, 0u32, 1u32, 0u32].to_vec()
}

fn prepare_equip_a_weapon_reuses_the_kept_item_or_drops_a_refused_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    equip_engine(e);
    e.register_double(vcall_address(0x474), |_, _| returns(0));

    let kept = e.mem.alloc(0x20);
    let kept_list = list(e, &[0x1234]);
    e.mem.set_u32(kept, kept_list);
    e.mem.set_u32(kept + 8, 0x4321);
    e.mem.set_u32(LOOKUP_CELL + 0x20, kept);
    e.register_double(vcall_address(0x148), |e, _| {
        returns(e.mem.u32(LOOKUP_CELL + 0x20))
    });
    let (this, weapon, actor, _) = equip_setup(e, 0x28);
    if stage == 0 {
        return args![this, weapon, 1i32, actor, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, weapon, 1i32, actor, 0u32, 1u32, 0u32],
    );

    e.register_double(vcall_address(0x148), |_, _| returns(0));
    e.register_double(vcall_address(0x160), |_, _| returns(0));
    let (other, weapon_two, actor_two, _) = equip_setup(e, 0x28);
    args![other, weapon_two, 1i32, actor_two, 0u32, 1u32, 0u32].to_vec()
}

fn prepare_equip_a_weapon_on_the_player_or_an_actor_that_asks_not_to_attach(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    equip_engine(e);
    e.register_double(vcall_address(0x148), |_, _| returns(0));
    e.register_double(vcall_address(0x160), |_, _| returns(1));

    let process = object(e);
    e.mem.set_u32(PLAYER + 0x68, process);
    let animation = e.mem.alloc(0x200);
    e.mem.set_u32(PLAYER + 0x6c, animation);
    let this = inventory(e, &[], 0);
    let weapon = form(e, 0x28, 0, 0);
    if stage == 0 {
        return args![this, weapon, 1i32, PLAYER, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, weapon, 1i32, PLAYER, 0u32, 1u32, 0u32],
    );

    e.register_double(vcall_address(0x474), |_, _| returns(1));
    let (other, weapon_two, actor_two, _) = equip_setup(e, 0x28);
    args![other, weapon_two, 1i32, actor_two, 0u32, 1u32, 0u32].to_vec()
}

fn prepare_equip_ammunition_keeps_an_item_in_the_process(e: &mut Engine, stage: u32) -> Vec<u32> {
    equip_engine(e);
    e.register_double(vcall_address(0x14c), |_, _| returns(0));
    e.register_double(vcall_address(0x168), |_, _| returns(1));
    e.register_double(vcall_address(0x474), |_, _| returns(0));
    let (this, ammo, actor, _process) = equip_setup(e, 0x29);
    if stage == 0 {
        return args![this, ammo, 9i32, actor, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![this, ammo, 9i32, actor, 0u32, 1u32, 0u32],
    );
    let accepted = calls(e, vcall_address(0x168));

    let _kept = Ptr::<ItemChange>::new(accepted[0][1]);

    e.register_double(vcall_address(0x168), |_, _| returns(0));
    let (other, ammo_two, actor_two, _) = equip_setup(e, 0x29);
    if stage == 1 {
        return args![other, ammo_two, 1i32, actor_two, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(
        0x004bffe0,
        &args![other, ammo_two, 1i32, actor_two, 0u32, 1u32, 0u32],
    );

    let kept = e.mem.alloc(0x20);
    let kept_list = list(e, &[0x1234]);
    e.mem.set_u32(kept, kept_list);
    e.mem.set_u32(LOOKUP_CELL + 0x20, kept);
    e.register_double(vcall_address(0x14c), |e, _| {
        returns(e.mem.u32(LOOKUP_CELL + 0x20))
    });
    let (third, ammo_three, actor_three, _) = equip_setup(e, 0x29);
    args![third, ammo_three, 1i32, actor_three, 0u32, 1u32, 0u32].to_vec()
}

fn prepare_stack_count_adds_container_objects_and_changes_that_show(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx4(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x004c8fd0, &args![this, 0u32]);
    let cloth = form(e, 0x1f, 0, 0);
    let drink = form(e, 0x20, 0, 0);
    let gun = form(e, 0x28, 0, 0);
    e.mem.set_u8(gun + 0x100, 0x80);
    let levelled = form(e, 0x7e, 0, 0);
    give_container(e, owner, &[(2, cloth), (1, drink), (1, gun), (1, levelled)]);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x004c8fd0, &args![this, 0u32]);
    if stage == 2 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x004c8fd0, &args![this, 1u32]);

    let ammo = form(e, 0x29, 0, 0);
    e.mem.set_u8(ammo + 0xac, 2);
    let loose = form(e, 0x1f, 0, 0);
    let change = entry(e, loose, &[], 3);
    put_entry(e, this, change);
    let hidden = entry(e, ammo, &[], 3);
    put_entry(e, this, hidden);
    args![this, 0u32].to_vec()
}

fn prepare_swap_eyes_does_nothing_without_a_biped_head_node(e: &mut Engine) -> Vec<u32> {
    world(e);
    let npc = new_npc(e);
    started(e);
    args![npc, 0u32].to_vec()
}

fn prepare_swap_eyes_retextures_usable_eye_shapes(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = eye_world(e);
    let eyes = e.mem.alloc(0x40);
    npc_returns(e, 0x0040_8da0, 0x7a7a);

    let _ = usable_shapes(e);
    let shapes = Rc::new(RefCell::new(vec![]));
    let seen = shapes.clone();
    e.register_double(0x0050_d100, move |_, a| {
        seen.borrow_mut().push(a[0]);
        ret(0x6a00 + a[0] % 0x100)
    });
    started(e);
    if stage == 0 {
        return args![w.npc, eyes].to_vec();
    }

    e.call(0x0060_a950, &args![w.npc, eyes]);

    let _ = npc_calls(e, 0x0040_6f60);

    let _ = npc_calls(e, 0x0045_68c0);

    let w = eye_world(e);
    usable_shapes(e);
    started(e);
    args![w.npc, 0u32].to_vec()
}

fn prepare_swap_eyes_attaches_a_new_texturing_property_to_unusable_shapes(
    e: &mut Engine,
) -> Vec<u32> {
    let w = eye_world(e);

    npc_returns(e, 0x0043_b230, 0x6b00);
    npc_returns(e, 0x0044_1110, 3);
    let memory = e.mem.alloc(0x30);
    npc_returns(e, 0x00aa_13e0, memory);
    npc_returns(e, 0x00a6_aa40, memory);

    let left = w.left;
    e.register_double(0x00a5_9d30, move |_, a| ret((a[0] == left) as u32));

    let slot_cell = e.mem.alloc(8);
    npc_returns(e, 0x0087_7a30, slot_cell);
    let object = e.mem.alloc(0x20);
    npc_returns(e, 0x00a6_9dd0, object);
    started(e);
    args![w.npc, 0u32].to_vec()
}

fn prepare_old_face_load_stops_when_nothing_differs_and_logs_missing_forms(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = old_load_world(e);
    let race = e.mem.alloc(0x600);
    e.mem.set_u32(w.npc.addr() + COMPONENT_RACE + 4, race);
    e.set(w.npc, TESNPC::pHair, Ptr::new(0x4001));
    e.set(w.npc, TESNPC::pEyeColor, Ptr::new(0x4002));
    e.set(w.npc, TESNPC::fHairLength, 0.5);
    e.set(w.npc, TESNPC::iHairColor, 0x0102_0304);
    queue_old_face(&w, [race, 0x4001, 0x4002], 0.5, 0x0102_0304, 0);
    let actor = e.mem.alloc(0x100);
    started(e);
    if stage == 0 {
        return args![w.npc, actor].to_vec();
    }

    e.call(0x0060_9f60, &args![w.npc, actor]);

    let w = old_load_world(e);
    e.register_double(LOOKUP_FORM, |_, _| ret(0));
    npc_returns(e, 0x0040_8da0, 0x7777);
    queue_old_face(&w, [0x3001, 0x3002, 0x3003], 0.5, 0, 0);
    let actor = object_with(e, 0x0c44_0000, &[(0x1ac, 0), (0x1b0, 0)]);
    started(e);
    args![w.npc, actor].to_vec()
}

fn prepare_old_face_load_rebuilds_the_actors_head_when_something_changed(
    e: &mut Engine,
) -> Vec<u32> {
    let w = old_load_world(e);
    let race = e.mem.alloc(0x600);
    e.mem.set_u32(w.npc.addr() + COMPONENT_RACE + 4, race);

    queue_old_face(&w, [race, 0, 0], 0.0, 0x00ff_00ff, 1);
    let first_head = e.mem.alloc(0x20);
    let second_head = e.mem.alloc(0x20);
    let parent = object_with(e, 0x0c40_0000, &[(0xe8, 0)]);
    let root = object_with(e, 0x0c41_0000, &[]);
    let node = object_with(e, 0x0c42_0000, &[(0xc, root)]);
    let actor = object_with(e, 0x0c43_0000, &[(0x1ac, first_head), (0x1b0, second_head)]);
    npc_returns(e, 0x0043_fcd0, node);
    npc_returns(e, 0x008b_70d0, 0x6100);
    npc_returns(e, 0x0049_6940, 0x6200);
    npc_returns(e, 0x0053_7bd0, 0x6300);
    e.register_double(0x0096_11e0, move |_, a| {
        ret(if a[0] == first_head || a[0] == second_head {
            parent
        } else {
            1
        })
    });
    npc_returns(e, 0x005d_9f90, 0x6400);
    started(e);
    args![w.npc, actor].to_vec()
}

fn prepare_taking_off_a_worn_armor_deletes_the_emptied_entry(e: &mut Engine) -> Vec<u32> {
    equip_engine(e);
    e.register_double(GET_DISMEMBERMENT_EXTRA, |_, _| returns(0));
    e.register_double(COMPARE_LIST_FOR_CONTAINER, |_, _| returns(0));
    let (this, armor, actor, _process) = equip_setup(e, 0x18);
    let worn = worn_plain_extra(e);
    let change = entry(e, armor, &[worn], 1);
    put_entry(e, this, change);
    e.mem.set_u32(LOOKUP_CELL + 8, 1);
    e.mem.set_u32(LAST_MERGED_EXTRA_LIST, 0x1234);
    let removed = e.mem.alloc(4);
    args![this, removed, armor, 1i32, actor, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_taking_off_power_armor_tells_the_process_at_the_end(e: &mut Engine) -> Vec<u32> {
    equip_engine(e);
    e.register_double(GET_DISMEMBERMENT_EXTRA, |_, _| returns(0));
    let (this, armor, actor, _process) = equip_setup(e, 0x18);
    e.mem.set_u8(armor + ARMOR_BIPED_MODEL + 8, 0x20);

    let worn = worn_plain_extra(e);
    let kept = extra(e);
    set(e, kept, 4, 1);
    let change = entry(e, armor, &[worn, kept], 2);
    put_entry(e, this, change);
    let removed = e.mem.alloc(4);
    e.register_double(COMPARE_LIST_FOR_CONTAINER, |_, _| returns(1));
    args![this, removed, armor, 1i32, actor, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_taking_off_without_an_entry_or_a_worn_list_changes_nothing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    equip_engine(e);
    let (this, armor, actor, _) = equip_setup(e, 0x18);
    let removed = e.mem.alloc(4);
    e.mem.set_u8(removed, 9);
    if stage == 0 {
        return args![this, removed, armor, 1i32, actor, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec();
    }

    let _ = e
        .call(
            0x004c0cf0,
            &args![this, removed, armor, 1i32, actor, 0u32, 0u32, 0u32, 0u32, 0u32],
        )
        .bool();

    let plain = extra(e);
    set(e, plain, 4, 1);
    let change = entry(e, armor, &[plain], 1);
    put_entry(e, this, change);
    args![this, removed, armor, 1i32, actor, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_template_copy_does_nothing_without_a_template(e: &mut Engine) -> Vec<u32> {
    let (npc, _) = template_world(e, 0x3ff);
    e.mem.set_u32(npc.addr() + 0x54, 0);
    started(e);
    let component = npc.addr() + COMPONENT_ACTOR_BASE_DATA;
    args![component, Ptr::<()>::NULL].to_vec()
}

fn prepare_template_copy_takes_each_flagged_part_from_the_template(e: &mut Engine) -> Vec<u32> {
    let (npc, template) = template_world(e, 0x3ff);
    let c = npc.addr() + COMPONENT_ACTOR_BASE_DATA;
    let _ = template.addr();

    e.set(npc, TESNPC::iActorBaseFlags, 0x0000_0001);
    e.set(template, TESNPC::iActorBaseFlags, 0x0000_0003);
    started(e);
    args![c, Ptr::<()>::NULL].to_vec()
}

fn prepare_template_copy_copies_only_the_flagged_parts(e: &mut Engine) -> Vec<u32> {
    let (npc, _template) = template_world(e, 1 << 2);
    let c = npc.addr() + COMPONENT_ACTOR_BASE_DATA;
    started(e);
    args![c, Ptr::<()>::NULL].to_vec()
}

fn prepare_template_copy_prefers_an_explicit_npc_over_the_stored_template(
    e: &mut Engine,
) -> Vec<u32> {
    let (npc, _) = template_world(e, 1 << 2);
    let other = new_npc(e);
    give_vtables(e, other, false, 2);
    let c = npc.addr() + COMPONENT_ACTOR_BASE_DATA;
    started(e);
    args![c, other].to_vec()
}

fn prepare_template_copy_builds_a_default_source_for_a_leveled_template(
    e: &mut Engine,
) -> Vec<u32> {
    let (npc, _) = template_world(e, 1 << 0);

    e.register_double(0x0047_cdd0, |_, _| ret(1));
    let handler = e.mem.alloc(0x100);
    e.register_double(DATA_HANDLER_FIRST_LIST, |_, a| ret(a[0] + 0x60));
    e.register_double(DATA_HANDLER_SECOND_LIST, |_, a| ret(a[0] + 0x80));

    e.mem.set_u32(0x0104_a2f4 + 0x188, FAKE_GET_COMBAT_STYLE);
    e.mem.set_u32(0x0104_a284 + 0x68, FAKE_NOOP);
    e.mem.set_u32(0x0104_a284 + 0x64, FAKE_NOOP);
    e.set_global(DATA_HANDLER, handler);
    e.mem.set_u32(handler + 0x60, 0x6ace_0001);
    e.mem.set_u32(handler + 0x80, 0xc1a5_0002);
    let c = npc.addr() + COMPONENT_ACTOR_BASE_DATA;
    started(e);
    args![c, Ptr::<()>::NULL].to_vec()
}

fn prepare_best_weapon_is_the_one_with_the_highest_rating(e: &mut Engine, stage: u32) -> Vec<u32> {
    tx3(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let actor = object(e);
    set(e, actor, 0x100, BIG_VTABLE);
    let out = e.mem.alloc(4);
    if stage == 0 {
        return args![this, actor, out, 6i32, 0u32].to_vec();
    }

    e.call(0x004c7400, &args![this, actor, out, 6i32, 0u32]);

    let weak = weapon_form(e, 5.0, 3);
    let strong = weapon_form(e, 7.0, 3);
    let other_kind = weapon_form(e, 99.0, 4);
    give_container(e, owner, &[(1, weak), (1, strong), (1, other_kind)]);
    if stage == 1 {
        return args![this, actor, out, 3i32, 0u32].to_vec();
    }

    let _best = e
        .call(0x004c7400, &args![this, actor, out, 3i32, 0u32])
        .u32();

    if stage == 2 {
        return args![this, actor, out, 6i32, 0u32].to_vec();
    }

    let _ = e
        .call(0x004c7400, &args![this, actor, out, 6i32, 0u32])
        .u32();

    let carried = weapon_form(e, 200.0, 3);
    let condition = extra(e);
    e.mem.set_f32(condition + X_HEALTH, 50.0);
    e.register_double(EXTRA_GET_BY_TYPE, |_, _| returns(1));
    let change = entry(e, carried, &[condition], 1);
    put_entry(e, this, change);
    if stage == 3 {
        return args![this, actor, out, 3i32, 0u32].to_vec();
    }

    let stocked = weapon_form(e, 300.0, 3);
    give_container(e, owner, &[(1, weak), (1, stocked)]);
    let worn_down = extra(e);
    e.mem.set_f32(worn_down + X_HEALTH, 25.0);
    let stocked_change = entry(e, stocked, &[worn_down], 0);
    put_entry(e, this, stocked_change);
    args![this, actor, out, 3i32, 0u32].to_vec()
}

fn prepare_adding_an_object_without_an_entry_makes_one_and_drops_a_plain_list(
    e: &mut Engine,
) -> Vec<u32> {
    tx(e);
    let this = inventory(e, &[], 0);
    let item_form = form(e, 0x1f, 0, 0);
    args![this, item_form, 0u32, 4i32].to_vec()
}

fn prepare_adding_an_object_merges_an_equal_list_into_the_entry(e: &mut Engine) -> Vec<u32> {
    tx(e);
    let this = inventory(e, &[], 0);
    let item_form = form(e, 0x1f, 0, 0);
    let held = extra(e);
    set(e, held, 4, 1);
    set(e, held, X_COUNT, 2);
    let change = entry(e, item_form, &[held], 2);
    put_entry(e, this, change);
    let added = extra(e);
    set(e, added, 4, 1);
    set(e, added, X_COUNT, 1);

    e.register_double(COMPARE_LIST_FOR_CONTAINER, |_, _| returns(0));
    args![this, item_form, added, 3i32].to_vec()
}

fn prepare_load_fix_trims_the_extra_lists_to_the_number_in_the_container(
    e: &mut Engine,
) -> Vec<u32> {
    tx6(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let item = big_form(e, 0x1f, 0);
    give_container(e, owner, &[(1, item)]);
    let mut lists = vec![];
    for _ in 0..3 {
        let x = extra(e);
        set(e, x, X_COUNT, 1);
        set(e, x, X_ITEMS_IN_LIST, 1);
        lists.push(x);
    }
    let change = entry(e, item, &lists, 1);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_load_fix_reconciles_worn_leveled_ammunition(e: &mut Engine, number: i32) -> Vec<u32> {
    tx6(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let ammunition = big_form(e, 0x29, 0);
    give_container(e, owner, &[(1, ammunition)]);
    let list = extra(e);
    set(e, list, X_COUNT, 3);
    set(e, list, X_ITEMS_IN_LIST, 1);
    set(e, list, X_WORN, 1);
    set(e, list, X_HAS_LEVELED, 1);
    let change = entry(e, ammunition, &[list], number);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_load_fix_drops_the_health_extra_that_equals_the_base_health(e: &mut Engine) -> Vec<u32> {
    tx6(e);
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        let kind = e.mem.u8(a[0] + F_TYPE);
        returns(match a[3] {
            TYPE_TES_HEALTH_FORM if a[0] != 0 && kind == 0x18 => a[0],
            _ => 0,
        })
    });
    e.register_double(vcall_address(0x10), |e, a| {
        returns(e.mem.u32(a[0] + F_HEALTH))
    });
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let armor = big_form(e, 0x18, 0);
    set(e, armor, F_HEALTH, 100);
    give_container(e, owner, &[(1, armor)]);

    let pristine = extra(e);
    e.mem.set_f32(pristine + X_HEALTH, 100.0);
    set(e, pristine, X_COUNT, 1);
    set(e, pristine, X_ITEMS_IN_LIST, 1);
    let damaged = extra(e);
    e.mem.set_f32(damaged + X_HEALTH, 40.0);
    set(e, damaged, 4, 1);
    set(e, damaged, X_COUNT, 1);
    set(e, damaged, X_ITEMS_IN_LIST, 1);
    let change = entry(e, armor, &[pristine, damaged], 1);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_a_default_health_list_is_unlinked_from_its_own_node(e: &mut Engine) -> Vec<u32> {
    tx6(e);
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        let kind = e.mem.u8(a[0] + F_TYPE);
        returns(match a[3] {
            TYPE_TES_HEALTH_FORM if a[0] != 0 && kind == 0x18 => a[0],
            _ => 0,
        })
    });
    e.register_double(vcall_address(0x10), |e, a| {
        returns(e.mem.u32(a[0] + F_HEALTH))
    });
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let armor = big_form(e, 0x18, 0);
    set(e, armor, F_HEALTH, 100);
    give_container(e, owner, &[(1, armor)]);
    let damaged = extra(e);
    e.mem.set_f32(damaged + X_HEALTH, 40.0);
    set(e, damaged, 4, 1);
    set(e, damaged, X_COUNT, 1);
    set(e, damaged, X_ITEMS_IN_LIST, 1);
    let pristine = extra(e);
    e.mem.set_f32(pristine + X_HEALTH, 100.0);
    set(e, pristine, X_COUNT, 1);
    set(e, pristine, X_ITEMS_IN_LIST, 1);
    let change = entry(e, armor, &[damaged, pristine], 1);
    put_entry(e, this, change);
    let head = e.mem.u32(change);
    let _ = e.mem.u32(head + 4);
    args![this].to_vec()
}

fn prepare_a_fast_stack_owned_by_the_inventory_owner_does_not_copy_its_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx4(e);
    let this = owned_stack(e, 0);
    let iterator = e.call(0x004ca200, &args![this]).u32();
    if stage == 0 {
        return args![this, iterator].to_vec();
    }

    e.call(0x004ca330, &args![this, iterator]);
    let _ = calls(e, LIST_COUNT_NONNULL).len();
    tx4(e);
    let this = owned_stack(e, 0x5555);
    let iterator = e.call(0x004ca200, &args![this]).u32();
    args![this, iterator].to_vec()
}

fn prepare_fast_iteration_returns_the_same_stacks_one_call_at_a_time(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx4(e);
    let (this, _held, _loose) = stack_setup(e);
    let iterator = e.call(0x004ca200, &args![this]).u32();
    let _ = this_container(e, this);

    if stage == 0 {
        return args![this, iterator].to_vec();
    }

    let _ = e.call(0x004ca330, &args![this, iterator]).u32();

    if stage == 1 {
        return args![this, iterator].to_vec();
    }

    let _ = e.call(0x004ca330, &args![this, iterator]).u32();

    args![this, iterator].to_vec()
}

fn prepare_stack_by_index_walks_the_container_then_the_changes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx4(e);
    let (this, _held, _loose) = stack_setup(e);
    if stage == 0 {
        return args![this, 0i32].to_vec();
    }

    let _ = e.call(0x004c94f0, &args![this, 0i32]).u32();

    if stage == 1 {
        return args![this, 1i32].to_vec();
    }

    let _ = e.call(0x004c94f0, &args![this, 1i32]).u32();

    args![this, 2i32].to_vec()
}

fn prepare_a_stack_owned_by_the_inventory_owner_does_not_copy_its_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tx4(e);
    let this = owned_stack(e, 0);
    if stage == 0 {
        return args![this, 0i32].to_vec();
    }

    e.call(0x004c94f0, &args![this, 0i32]);
    let _ = calls(e, LIST_COUNT_NONNULL).len();
    tx4(e);
    let this = owned_stack(e, 0x5555);
    args![this, 0i32].to_vec()
}

fn prepare_adding_a_reference_gives_armor_its_full_health_and_a_new_entry(
    e: &mut Engine,
) -> Vec<u32> {
    tx(e);
    let owner = object(e);
    set(e, owner, 0xc, 0x14);
    let this = inventory(e, &[], owner);
    let base = form(e, 0x18, 0, 100);
    casts(e, 0, 0, base);
    let reference = world_reference(e, base, 0x15);
    args![this, reference, 2i32, 0u32, 0u32].to_vec()
}

fn prepare_adding_a_persistent_reference_keeps_its_list_in_the_entry(e: &mut Engine) -> Vec<u32> {
    tx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let base = form(e, 0x18, 0, 100);
    let change = entry(e, base, &[], 1);
    put_entry(e, this, change);
    let reference = world_reference(e, base, 0x15);

    e.mem.set_f32(reference + 0x40 + X_HEALTH, 50.0);
    set(e, reference, 0x44, 1);
    set(e, reference, 0x24, 1);
    args![this, reference, 2i32, 0u32, 1u32].to_vec()
}

fn prepare_container_objects_are_copied_into_the_target_changes(e: &mut Engine) -> Vec<u32> {
    fx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let target_owner = object(e);
    let target = inventory(e, &[], target_owner);
    let (form_a, leveled) = (big_form(e, 0x20, 1), big_form(e, 0x7e, 1));
    give_container(e, owner, &[(3, form_a), (2, leveled)]);
    args![this, target, 0xaa00u32, 0u32].to_vec()
}

fn prepare_changes_entries_are_copied_into_the_target_changes(e: &mut Engine) -> Vec<u32> {
    fx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let target_owner = object(e);
    let target = inventory(e, &[], target_owner);
    give_container(e, owner, &[]);

    let form_d = big_form(e, 0x20, 1);
    let bare = entry(e, form_d, &[], 2);
    put_entry(e, this, bare);

    let form_e = big_form(e, 0x21, 1);
    let held = extra(e);
    set(e, held, X_COUNT, 4);
    let with_list = entry(e, form_e, &[held], 4);
    put_entry(e, this, with_list);

    let form_f = big_form(e, 0x22, 1);
    let negative = entry(e, form_f, &[], -1);
    put_entry(e, this, negative);
    args![this, target, 0xbb00u32, 0u32].to_vec()
}

fn prepare_copying_a_container_object_with_an_entry_adds_the_numbers_and_honours_the_filters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    fx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let target_owner = object(e);
    let target = inventory(e, &[], target_owner);
    let (form_a, form_b, form_c) = (
        big_form(e, 0x20, 1),
        big_form(e, 0x21, 1),
        big_form(e, 0x22, 1),
    );

    e.mem.set_u32(form_c + O_EXCLUDED, 1);
    give_container(e, owner, &[(2, form_a), (2, form_b), (1, form_c)]);

    let (entry_a, entry_b, entry_c) = (
        entry(e, form_a, &[], 3),
        entry(e, form_b, &[], -2),
        entry(e, form_c, &[], 1),
    );
    for change in [entry_a, entry_b, entry_c] {
        put_entry(e, this, change);
    }
    if stage == 0 {
        return args![this, target, 0xaa00u32, 1u32].to_vec();
    }

    e.call(0x004d26d0, &args![this, target, 0xaa00u32, 1u32]);
    let copied = inventory_list(e, target);

    let _ = items(e, e.mem.u32(copied[0]));

    let other_owner = object(e);
    let again = inventory(e, &[], other_owner);
    args![this, again, 0xaa00u32, 0u32].to_vec()
}

fn prepare_copying_an_entry_with_a_script_keeps_its_lists(e: &mut Engine) -> Vec<u32> {
    fx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let target_owner = object(e);
    let target = inventory(e, &[], target_owner);
    let form_a = big_form(e, 0x20, 1);
    give_container(e, owner, &[(2, form_a)]);
    let scripted = extra(e);
    set(e, scripted, X_SCRIPT, 0x777);
    let change = entry(e, form_a, &[scripted], 0);
    put_entry(e, this, change);
    args![this, target, 0xcc00u32, 0u32].to_vec()
}

fn prepare_copying_a_container_object_skips_what_its_lists_already_hold(
    e: &mut Engine,
) -> Vec<u32> {
    fx(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let target_owner = object(e);
    let target = inventory(e, &[], target_owner);
    let form_a = big_form(e, 0x20, 1);
    give_container(e, owner, &[(2, form_a)]);
    let held = extra(e);
    set(e, held, X_COUNT, 2);
    let change = entry(e, form_a, &[held], 0);
    put_entry(e, this, change);
    args![this, target, 0xdd00u32, 0u32].to_vec()
}

fn prepare_removal_with_the_drop_flag_places_the_items_in_the_world(e: &mut Engine) -> Vec<u32> {
    tx2(e);
    e.set_global(GAME_DATA_MANAGER_GLOBAL, 0x7000u32);
    let placed = object(e);
    e.mem.set_u32(0x0210_2300, placed);
    e.register_double(REFERENCE_WORLD_SPACE, |_, _| returns(0x333));
    e.register_double(REFERENCE_PARENT_CELL, |_, _| returns(0));
    e.register_double(DROPPED_REFERENCE_TEST, |_, _| returns(0));
    e.register_double(PLACE_OBJECT, |e, _| returns(e.mem.u32(0x0210_2300)));
    let owner = object(e);
    let base = form(e, 0x1f, 0, 0);
    set(e, owner, 0x20, base);
    let this = inventory(e, &[], owner);
    let item = form(e, 0x1f, 5, 0);
    let change = entry(e, item, &[], 5);
    put_entry(e, this, change);
    let position = e.mem.alloc(12);
    let rotation = e.mem.alloc(12);
    args![this, owner, item, 0u32, 3i32, 0u32, 1u32, 0u32, position, rotation, 1u32, 0u32, 0u32]
        .to_vec()
}

fn prepare_dropping_a_referenced_list_of_the_entry_returns_what_was_placed(
    e: &mut Engine,
) -> Vec<u32> {
    tx2(e);
    for address in [
        EXTRA_FN_0041C900,
        EXTRA_GET_SCALE_FLOAT,
        REFERENCE_SET_SCALE,
        EXTRA_COPY_FOR_REFERENCE,
        EXTRA_FINISH_COPY,
        EXTRA_GET_STARTING_WORLD_OR_CELL,
        EXTRA_SET_STARTING_WORLD_OR_CELL,
    ] {
        stub(e, address);
    }
    e.register_double(vcall_address(0xc4), |_, _| Ret::default());
    e.register_double(EXTRA_GET_REFERENCE_POINTER, |e, a| {
        returns(e.mem.u32(a[0] + X_REFERENCE))
    });
    e.set_global(GAME_DATA_MANAGER_GLOBAL, 0x7000u32);
    let placed = object(e);
    e.mem.set_u32(0x0210_2300, placed);
    e.register_double(REFERENCE_WORLD_SPACE, |_, _| returns(0x333));
    e.register_double(REFERENCE_PARENT_CELL, |_, _| returns(0));
    e.register_double(DROPPED_REFERENCE_TEST, |_, _| returns(0));
    e.register_double(PLACE_OBJECT, |e, _| returns(e.mem.u32(0x0210_2300)));
    let owner = object(e);
    let base = form(e, 0x1f, 0, 0);
    set(e, owner, 0x20, base);
    let this = inventory(e, &[], owner);
    let item = form(e, 0x1f, 0, 0);
    let referenced = object(e);
    let list = extra(e);
    set(e, list, X_REFERENCE, referenced);
    set(e, list, 4, 1);
    set(e, list, X_COUNT, 1);
    set(e, list, X_ITEMS_IN_LIST, 1);
    let change = entry(e, item, &[list], 1);
    put_entry(e, this, change);
    let position = e.mem.alloc(12);
    let rotation = e.mem.alloc(12);
    args![this, owner, item, 0u32, 1i32, 0u32, 1u32, 0u32, position, rotation, 1u32, 0u32, 0u32]
        .to_vec()
}

#[test]
fn inventory_best_container_weapon() {
    Diff::new(entry!(
        0x0048_2910,
        actor_inventory::best_container_weapon(Ptr<TESContainer>, Ptr) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_most_desirable_weapon_is_the_highest_value(e, 0),
        1 => prepare_most_desirable_weapon_is_the_highest_value(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_race_height() {
    Diff::new(entry!(0x0060_4210, actor_inventory::race_height(Ptr, i32) -> f32))
        .goes_by_address(INVENTORY_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_race_height_and_weight_depend_on_the_sex(e, 0),
            1 => prepare_race_height_and_weight_depend_on_the_sex(e, 1),
            2 => prepare_race_height_and_weight_depend_on_the_sex(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn inventory_race_weight() {
    Diff::new(entry!(0x0060_42d0, actor_inventory::race_weight(Ptr, i32) -> f32))
        .goes_by_address(INVENTORY_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_race_height_and_weight_depend_on_the_sex(e, 3),
            1 => prepare_race_height_and_weight_depend_on_the_sex(e, 4),
            2 => prepare_race_height_and_weight_depend_on_the_sex(e, 5),
            3 => prepare_race_height_and_weight_depend_on_the_sex(e, 6),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn inventory_can_hold_type() {
    Diff::new(entry!(0x0048_1f30, actor_inventory::can_hold_type(u8) -> bool))
        .goes_by_address(INVENTORY_CALLS)
        .inputs(&[Input::Of(&[
            0u32, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32, 9u32, 10u32, 11u32, 12u32, 13u32,
            14u32, 15u32, 16u32, 17u32, 18u32, 19u32, 20u32, 21u32, 22u32, 23u32, 24u32, 25u32,
            26u32, 27u32, 28u32, 29u32, 30u32, 31u32, 32u32, 33u32, 34u32, 35u32, 36u32, 37u32,
            38u32, 39u32, 40u32, 41u32, 42u32, 43u32, 44u32, 45u32, 46u32, 47u32, 48u32, 49u32,
            50u32, 51u32, 52u32, 53u32, 54u32, 55u32, 56u32, 57u32, 58u32, 59u32, 60u32, 61u32,
            62u32, 63u32, 64u32, 65u32, 66u32, 67u32, 68u32, 69u32, 70u32, 71u32, 72u32, 73u32,
            74u32, 75u32, 76u32, 77u32, 78u32, 79u32, 80u32, 81u32, 82u32, 83u32, 84u32, 85u32,
            86u32, 87u32, 88u32, 89u32, 90u32, 91u32, 92u32, 93u32, 94u32, 95u32, 96u32, 97u32,
            98u32, 99u32, 100u32, 101u32, 102u32, 103u32, 104u32, 105u32, 106u32, 107u32, 108u32,
            109u32, 110u32, 111u32, 112u32, 113u32, 114u32, 115u32, 116u32, 117u32, 118u32, 119u32,
            120u32, 121u32, 122u32, 123u32, 124u32, 125u32, 126u32, 127u32, 128u32, 129u32, 130u32,
            131u32, 132u32, 133u32, 134u32, 135u32, 136u32, 137u32, 138u32, 139u32, 140u32, 141u32,
            142u32, 143u32, 144u32, 145u32, 146u32, 147u32, 148u32, 149u32, 150u32, 151u32, 152u32,
            153u32, 154u32, 155u32, 156u32, 157u32, 158u32, 159u32, 160u32, 161u32, 162u32, 163u32,
            164u32, 165u32, 166u32, 167u32, 168u32, 169u32, 170u32, 171u32, 172u32, 173u32, 174u32,
            175u32, 176u32, 177u32, 178u32, 179u32, 180u32, 181u32, 182u32, 183u32, 184u32, 185u32,
            186u32, 187u32, 188u32, 189u32, 190u32, 191u32, 192u32, 193u32, 194u32, 195u32, 196u32,
            197u32, 198u32, 199u32, 200u32, 201u32, 202u32, 203u32, 204u32, 205u32, 206u32, 207u32,
            208u32, 209u32, 210u32, 211u32, 212u32, 213u32, 214u32, 215u32, 216u32, 217u32, 218u32,
            219u32, 220u32, 221u32, 222u32, 223u32, 224u32, 225u32, 226u32, 227u32, 228u32, 229u32,
            230u32, 231u32, 232u32, 233u32, 234u32, 235u32, 236u32, 237u32, 238u32, 239u32, 240u32,
            241u32, 242u32, 243u32, 244u32, 245u32, 246u32, 247u32, 248u32, 249u32, 250u32, 251u32,
            252u32, 253u32, 254u32, 255u32,
        ])])
        .max_calls(4096)
        .setup(|_, c: &Case| args![c.word(0) as u8].to_vec())
        .run()
        .assert_same();
}

#[test]
fn inventory_best_container_armor() {
    Diff::new(entry!(
        0x0048_29c0,
        actor_inventory::best_container_armor(Ptr<TESContainer>, Ptr, i32) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_most_desirable_armor_fills_the_slot(e, 0),
        1 => prepare_most_desirable_armor_fills_the_slot(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0af0])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_linear_face_gen_head_load() {
    Diff::new(entry!(
        0x0060_6820,
        actor_inventory::tesnpc_linear_face_gen_head_load(Ptr<TESNPC>, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0061_3c50, 0x0056_8ad0])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_head_load_does_nothing_without_the_manager_a_biped_or_the_player_first_person(
            e, 0,
        ),
        1 => prepare_head_load_does_nothing_without_the_manager_a_biped_or_the_player_first_person(
            e, 1,
        ),
        2 => prepare_head_load_does_nothing_without_the_manager_a_biped_or_the_player_first_person(
            e, 2,
        ),
        3 => prepare_head_load_does_nothing_without_the_manager_a_biped_or_the_player_first_person(
            e, 3,
        ),
        4 => prepare_head_load_logs_a_missing_biped_head_node_and_leaves_an_attached_head_alone(e),
        5 => prepare_head_load_only_updates_when_the_actor_already_has_the_heads(e),
        6 => prepare_head_load_asks_the_race_for_heads_and_attaches_them(e),
        7 => prepare_head_load_logs_a_race_that_makes_no_head(e, 0),
        8 => prepare_head_load_logs_a_race_that_makes_no_head(e, 1),
        9 => prepare_head_load_reuses_unshared_heads_and_clones_shared_ones(e, 0),
        10 => prepare_head_load_reuses_unshared_heads_and_clones_shared_ones(e, 1),
        11 => prepare_head_load_copies_child_data_and_rebuilds_the_skin_remap(e),
        12 => prepare_head_load_logs_a_skin_it_cannot_remap(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_d2c0, 0x00a5_d510, 0x00a6_e870])
    .run()
    .assert_same();
}

#[test]
fn inventory_tes_container_free_object_list() {
    Diff::new(entry!(
        0x0048_1700,
        actor_inventory::tes_container_free_object_list(Ptr<TESContainer>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_clear_and_free_delete_every_item(e))
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_remove_item() {
    Diff::new(entry!(
        0x0048_1790,
        actor_inventory::remove_item(Ptr<TESContainer>, Ptr<ContainerObject>)
    ))
    .goes_by_address(&[0x0090_5330])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_unlinks_and_deletes_the_item(e, 0),
        1 => prepare_remove_unlinks_and_deletes_the_item(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_add_record_item() {
    Diff::new(entry!(
        0x0048_17f0,
        actor_inventory::add_record_item(Ptr<TESContainer>, Ptr) -> Ptr<ContainerObject>
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_from_record_takes_object_then_count(e, 0),
        1 => prepare_add_from_record_takes_object_then_count(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_build_object_array() {
    Diff::new(entry!(
        0x0060_5fc0,
        actor_inventory::tesnpc_build_object_array(Ptr<TESNPC>, u32, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0043_f220])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_build_object_array_adds_each_new_part_that_answers_yes(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_legacy_face_data_size() {
    Diff::new(entry!(
        0x0060_9c70,
        actor_inventory::legacy_face_data_size(Ptr<TESNPC>, u32) -> u16
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_old_face_data_size_counts_four_bytes_per_matrix_element_plus_21(e, 0),
        1 => prepare_old_face_data_size_counts_four_bytes_per_matrix_element_plus_21(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_refresh_first_person_model() {
    Diff::new(entry!(
        0x0060_a890,
        actor_inventory::refresh_first_person_model(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_first_person_model_refresh_calls_the_process_and_repositions_the_player_node(
            e, 0,
        ),
        1 => prepare_first_person_model_refresh_calls_the_process_and_repositions_the_player_node(
            e, 1,
        ),
        2 => prepare_first_person_model_refresh_calls_the_process_and_repositions_the_player_node(
            e, 2,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_replace_ref_model() {
    Diff::new(entry!(
        0x0060_5d70,
        actor_inventory::tesnpc_replace_ref_model(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_replace_ref_model_rebuilds_once_for_an_actor_and_twice_for_the_player(e, 0),
        1 => prepare_replace_ref_model_rebuilds_once_for_an_actor_and_twice_for_the_player(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x004a_c1e0])
    .run()
    .assert_same();
}

#[test]
fn inventory_tes_container_init_item() {
    Diff::new(entry!(
        0x0048_1bb0,
        actor_inventory::tes_container_init_item(Ptr<TESContainer>, Ptr)
    ))
    .goes_by_address(&[0x0090_5330])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_item_list_drops_unresolved_items(e))
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_calculate_health() {
    Diff::new(entry!(
        0x0060_3fc0,
        actor_inventory::calculate_health(Ptr<TESNPC>, bool) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_health_formula_uses_level_attribute_and_optionally_the_stored_health(e, 0),
        1 => prepare_health_formula_uses_level_attribute_and_optionally_the_stored_health(e, 1),
        2 => prepare_health_formula_uses_level_attribute_and_optionally_the_stored_health(e, 2),
        3 => prepare_health_formula_uses_level_attribute_and_optionally_the_stored_health(e, 3),
        4 => prepare_health_formula_uses_level_attribute_and_optionally_the_stored_health(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_calculate_fatigue() {
    Diff::new(entry!(
        0x0060_40d0,
        actor_inventory::calculate_fatigue(Ptr<TESNPC>, bool) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fatigue_formula_uses_the_fatigue_or_its_default(e, 0),
        1 => prepare_fatigue_formula_uses_the_fatigue_or_its_default(e, 1),
        2 => prepare_fatigue_formula_uses_the_fatigue_or_its_default(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_init_worn() {
    Diff::new(entry!(
        0x0060_6050,
        actor_inventory::tesnpc_init_worn(Ptr<TESNPC>, Ptr, Ptr)
    ))
    .goes_by_address(&[0x004b_f220, 0x004c_8c10])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_worn_visits_the_slots_in_the_exes_order_and_equips_what_is_worn(e, 0),
        1 => prepare_init_worn_visits_the_slots_in_the_exes_order_and_equips_what_is_worn(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_apply_worn_items() {
    Diff::new(entry!(
        0x0060_5e70,
        actor_inventory::apply_worn_items(Ptr<TESNPC>, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_worn_items_are_put_on_the_biped_and_the_models_refreshed(e))
    .goes_by_address(&[0x004a_b250, 0x004a_c1e0])
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_get_voice_type() {
    Diff::new(entry!(0x0060_46a0, actor_inventory::tesnpc_get_voice_type(Ptr) -> Ptr))
        .goes_by_address(INVENTORY_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 0,
                )
            }
            1 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 1,
                )
            }
            2 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 2,
                )
            }
            3 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 3,
                )
            }
            4 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 4,
                )
            }
            5 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 5,
                )
            }
            6 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 6,
                )
            }
            7 => {
                prepare_voice_type_defaults_for_the_player_and_otherwise_comes_from_stored_or_race(
                    e, 7,
                )
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn inventory_merge_container_item() {
    Diff::new(entry!(
        0x0048_18e0,
        actor_inventory::merge_container_item(
            Ptr<TESContainer>,
            u32,
            i32,
            u32,
        ) -> Ptr<ContainerObject>
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0040_e920])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_object_merges_equal_items_or_adds_a_new_one(e, 0),
        1 => prepare_add_object_merges_equal_items_or_adds_a_new_one(e, 1),
        2 => prepare_add_object_merges_equal_items_or_adds_a_new_one(e, 2),
        3 => prepare_add_object_merges_equal_items_or_adds_a_new_one(e, 3),
        4 => prepare_add_object_merges_equal_items_or_adds_a_new_one(e, 4),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_activate() {
    Diff::new(entry!(
        0x0060_7990,
        actor_inventory::tesnpc_activate(Ptr<TESNPC>, Ptr, Ptr, u32, Ptr, u32) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_activate_quits_vats_and_opens_the_menu_for_the_player_facing_a_vats_target(e)
    })
    .goes_by_address(&[0x009c_8950])
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_init_worn_object() {
    Diff::new(entry!(
        0x0060_61b0,
        actor_inventory::tesnpc_init_worn_object(Ptr<TESNPC>, Ptr, Ptr, Ptr) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_worn_object_adds_models_by_form_type_and_walks_model_lists(e, 0),
        1 => prepare_init_worn_object_adds_models_by_form_type_and_walks_model_lists(e, 1),
        2 => prepare_init_worn_object_adds_models_by_form_type_and_walks_model_lists(e, 2),
        3 => prepare_init_worn_object_adds_models_by_form_type_and_walks_model_lists(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0db0, 0x0048_0bd0])
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_build_default_model_list() {
    Diff::new(entry!(
        0x0060_af90,
        actor_inventory::tesnpc_build_default_model_list(Ptr<TESNPC>, u8, u8) -> Ptr
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0048_11e0])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_default_model_list_collects_the_biped_models_and_the_extra_one(e, 0),
        1 => prepare_default_model_list_collects_the_biped_models_and_the_extra_one(e, 1),
        2 => prepare_default_model_list_collects_the_biped_models_and_the_extra_one(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0af0])
    .run()
    .assert_same();
}

#[test]
fn inventory_add_to_changes() {
    Diff::new(entry!(
        0x0048_2770,
        actor_inventory::add_to_changes(Ptr<TESContainer>, u32, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .goes_by_address(&[0x0040_ea20])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_to_inventory_changes_and_mark_the_change(e, 0),
        1 => prepare_add_to_inventory_changes_and_mark_the_change(e, 1),
        2 => prepare_add_to_inventory_changes_and_mark_the_change(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_72e0])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_revert_npc() {
    Diff::new(entry!(
        0x0060_99f0,
        actor_inventory::revert_npc(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_revert_undoes_what_the_buffer_no_longer_carries(e, 0),
        1 => prepare_revert_undoes_what_the_buffer_no_longer_carries(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_save_legacy_face_data() {
    Diff::new(entry!(
        0x0060_9d60,
        actor_inventory::save_legacy_face_data(Ptr<TESNPC>, u32)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_old_face_data_is_written_element_by_element_then_ids_and_the_sex_byte(e, 0),
        1 => prepare_old_face_data_is_written_element_by_element_then_ids_and_the_sex_byte(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_update_face_visibility() {
    Diff::new(entry!(
        0x0060_62e0,
        actor_inventory::update_face_visibility(Ptr<TESNPC>, Ptr, Ptr)
    ))
    .goes_by_address(&[0x004b_f220, 0x004c_8c10])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_face_nodes_are_hidden_for_a_worn_body_and_otherwise_follow_the_head_slots(e, 0)
        }
        1 => {
            prepare_face_nodes_are_hidden_for_a_worn_body_and_otherwise_follow_the_head_slots(e, 1)
        }
        2 => {
            prepare_face_nodes_are_hidden_for_a_worn_body_and_otherwise_follow_the_head_slots(e, 2)
        }
        3 => prepare_face_nodes_need_a_root_and_both_face_gen_children(e, 0),
        4 => prepare_face_nodes_need_a_root_and_both_face_gen_children(e, 1),
        5 => prepare_face_nodes_need_a_root_and_both_face_gen_children(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_load_npc() {
    Diff::new(entry!(
        0x0060_9220,
        actor_inventory::load_npc(Ptr<TESNPC>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_reads_npc_data_class_and_the_race_with_its_follow_on_changes(e, 0),
        1 => prepare_load_reads_npc_data_class_and_the_race_with_its_follow_on_changes(e, 1),
        2 => prepare_load_reads_npc_data_class_and_the_race_with_its_follow_on_changes(e, 2),
        3 => prepare_load_applies_the_face_and_reports_what_changed(e, 0),
        4 => prepare_load_applies_the_face_and_reports_what_changed(e, 1),
        5 => prepare_load_applies_the_face_and_reports_what_changed(e, 2),
        6 => prepare_load_applies_the_sex_bit_and_the_load_flag(e, 0),
        7 => prepare_load_applies_the_sex_bit_and_the_load_flag(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_init_item() {
    Diff::new(entry!(
        0x0060_3370,
        actor_inventory::tesnpc_init_item(Ptr<TESNPC>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0047_8be0, 0x0048_cd90])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_item_does_nothing_for_a_form_that_is_already_initialized(e),
        1 => prepare_init_item_initializes_components_and_resolves_class_and_combat_style(e),
        2 => prepare_init_item_keeps_a_valid_combat_style_and_a_set_height(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0040_4040])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_load_game() {
    Diff::new(entry!(
        0x004d_3cc0,
        actor_inventory::inventory_changes_load_game(Ptr<InventoryChanges>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_the_entries_in_a_length_prefixed_block_and_load_reads_them_back(e),
        1 => prepare_save_logs_the_bytes_and_a_wrong_load_tag_and_length(e),
        2 => prepare_load_deletes_entries_whose_form_is_missing(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_save_npc() {
    Diff::new(entry!(
        0x0060_8f00,
        actor_inventory::save_npc(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_the_blocks_the_change_flags_ask_for(e, 0),
        1 => prepare_save_writes_the_blocks_the_change_flags_ask_for(e, 1),
        2 => prepare_save_writes_the_blocks_the_change_flags_ask_for(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_best_ammunition() {
    Diff::new(entry!(
        0x004c_6f60,
        actor_inventory::best_ammunition(Ptr<InventoryChanges>, u32, u32) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_best_ammunition_is_the_most_desirable_of_container_and_changes(e, 0),
        1 => prepare_best_ammunition_is_the_most_desirable_of_container_and_changes(e, 1),
        2 => prepare_best_ammunition_is_the_most_desirable_of_container_and_changes(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_give_items() {
    Diff::new(entry!(
        0x0048_21a0,
        actor_inventory::give_items(Ptr<TESContainer>, Ptr, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .goes_by_address(&[0x0040_ea20])
    .translation_calls_plainly(&[0x0048_26d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_give_items_to_a_reference_and_the_player(e, 0),
        1 => prepare_give_items_to_a_reference_and_the_player(e, 1),
        2 => prepare_give_items_to_a_reference_and_the_player(e, 2),
        3 => prepare_give_items_to_a_reference_and_the_player(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0040_6f60])
    .goes_by_address(&[0x0048_72e0])
    .ignore_calls(&[0x0040_eb10])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_load_game() {
    Diff::new(entry!(
        0x004b_e930,
        actor_inventory::item_change_load_game(Ptr<ItemChange>)
    ))
    .goes_by_address(&[0x0085_7aa0])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_reads_the_form_the_number_and_the_lists(e, 0),
        1 => prepare_load_reads_the_form_the_number_and_the_lists(e, 1),
        2 => prepare_load_logs_a_wrong_tag_and_a_wrong_length(e, 0),
        3 => prepare_load_logs_a_wrong_tag_and_a_wrong_length(e, 1),
        4 => prepare_load_logs_a_wrong_tag_and_a_wrong_length(e, 2),
        5 => prepare_load_logs_a_wrong_tag_and_a_wrong_length(e, 3),
        6 => prepare_load_logs_a_wrong_tag_and_a_wrong_length(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_best_slot_armor() {
    Diff::new(entry!(
        0x004c_8220,
        actor_inventory::best_slot_armor(Ptr<InventoryChanges>, u32, i32, u8) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_best_armor_of_a_slot_scores_the_container_and_the_changes(e, 0),
        1 => prepare_best_armor_of_a_slot_scores_the_container_and_the_changes(e, 1),
        2 => prepare_best_armor_of_a_slot_scores_the_container_and_the_changes(e, 2),
        3 => prepare_best_armor_of_a_slot_scores_the_container_and_the_changes(e, 3),
        4 => prepare_best_armor_of_a_slot_scores_the_container_and_the_changes(e, 4),
        5 => prepare_best_armor_returns_a_worn_one_that_can_not_be_taken_off(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0af0])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_rebuild_head() {
    Diff::new(entry!(
        0x0060_56f0,
        actor_inventory::rebuild_head(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(&[0x004b_3e60, 0x0061_3970, 0x0061_3b20])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_head_rebuild_attaches_the_skin_and_builds_the_face_parameters(e),
        1 => prepare_head_rebuild_stops_early_without_setting_actor_race_or_nodes(e, 0),
        2 => prepare_head_rebuild_stops_early_without_setting_actor_race_or_nodes(e, 1),
        3 => prepare_head_rebuild_stops_early_without_setting_actor_race_or_nodes(e, 2),
        4 => prepare_head_rebuild_stops_early_without_setting_actor_race_or_nodes(e, 3),
        5 => prepare_head_rebuild_stops_early_without_setting_actor_race_or_nodes(e, 4),
        6 => prepare_head_rebuild_searches_the_first_childs_children_when_there_is_one(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_merge_changes() {
    Diff::new(entry!(
        0x004c_3380,
        actor_inventory::merge_changes(Ptr<InventoryChanges>, u32, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_merging_changes_adds_numbers_and_counts_of_equal_lists(e, 0),
        1 => prepare_merging_changes_adds_numbers_and_counts_of_equal_lists(e, 1),
        2 => prepare_merging_changes_adds_numbers_and_counts_of_equal_lists(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_tesnpc_init_values() {
    Diff::new(entry!(
        0x0060_3be0,
        actor_inventory::tesnpc_init_values(Ptr<TESNPC>, bool)
    ))
    .goes_by_address(&[0x0040_4040])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_values_computes_attributes_and_skills_from_the_class(e),
        1 => prepare_init_values_hands_a_tag_skills_overflow_to_the_following_ones(e, 0),
        2 => prepare_init_values_hands_a_tag_skills_overflow_to_the_following_ones(e, 1),
        3 => prepare_init_values_sets_the_ai_value_from_the_class_when_the_component_asks(e, 0),
        4 => prepare_init_values_sets_the_ai_value_from_the_class_when_the_component_asks(e, 1),
        5 => prepare_init_values_ignores_the_class_for_the_player_base_with_that_class(e, 0),
        6 => prepare_init_values_ignores_the_class_for_the_player_base_with_that_class(e, 1),
        7 => prepare_init_values_does_nothing_without_race_class_or_auto_calc(e, 0),
        8 => prepare_init_values_does_nothing_without_race_class_or_auto_calc(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0064_8c10])
    .run()
    .assert_same();
}

#[test]
fn inventory_add_counted_item() {
    Diff::new(entry!(
        0x004c_1520,
        actor_inventory::add_counted_item(Ptr<InventoryChanges>, u32, i32, u32, u32, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_object_makes_an_entry_with_a_counted_list(e),
        1 => prepare_add_object_reuses_a_single_item_list(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_equip_item() {
    Diff::new(entry!(
        0x004b_ffe0,
        actor_inventory::equip_item(Ptr<InventoryChanges>, u32, i32, u32, u32, u8, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0047_b200, 0x004c_0c90])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_equip_makes_an_entry_and_a_worn_list_for_a_new_form(e, 0),
        1 => prepare_equip_makes_an_entry_and_a_worn_list_for_a_new_form(e, 1),
        2 => prepare_equip_splits_one_item_off_a_stack(e, 0),
        3 => prepare_equip_splits_one_item_off_a_stack(e, 1),
        4 => prepare_equip_wears_the_given_list_and_does_nothing_for_a_worn_entry(e, 0),
        5 => prepare_equip_wears_the_given_list_and_does_nothing_for_a_worn_entry(e, 1),
        6 => prepare_equip_wears_the_given_list_and_does_nothing_for_a_worn_entry(e, 2),
        7 => prepare_equip_tells_the_owner_and_counts_the_container(e),
        8 => prepare_equip_announces_armor_to_the_process(e, 0),
        9 => prepare_equip_announces_armor_to_the_process(e, 1),
        10 => prepare_equip_announces_armor_to_the_process(e, 2),
        11 => prepare_equip_announces_armor_to_the_process(e, 3),
        12 => prepare_equip_a_weapon_keeps_a_new_item_in_the_process(e, 0),
        13 => prepare_equip_a_weapon_keeps_a_new_item_in_the_process(e, 1),
        14 => prepare_equip_a_weapon_keeps_a_new_item_in_the_process(e, 2),
        15 => prepare_equip_a_weapon_reuses_the_kept_item_or_drops_a_refused_one(e, 0),
        16 => prepare_equip_a_weapon_reuses_the_kept_item_or_drops_a_refused_one(e, 1),
        17 => prepare_equip_a_weapon_on_the_player_or_an_actor_that_asks_not_to_attach(e, 0),
        18 => prepare_equip_a_weapon_on_the_player_or_an_actor_that_asks_not_to_attach(e, 1),
        19 => prepare_equip_ammunition_keeps_an_item_in_the_process(e, 0),
        20 => prepare_equip_ammunition_keeps_an_item_in_the_process(e, 1),
        21 => prepare_equip_ammunition_keeps_an_item_in_the_process(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0db0])
    .run()
    .assert_same();
}

#[test]
fn inventory_visible_stack_count() {
    Diff::new(entry!(
        0x004c_8fd0,
        actor_inventory::visible_stack_count(Ptr<InventoryChanges>, u8) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_stack_count_adds_container_objects_and_changes_that_show(e, 0),
        1 => prepare_stack_count_adds_container_objects_and_changes_that_show(e, 1),
        2 => prepare_stack_count_adds_container_objects_and_changes_that_show(e, 2),
        3 => prepare_stack_count_adds_container_objects_and_changes_that_show(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0db0])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_swap_eyes() {
    Diff::new(entry!(
        0x0060_a950,
        actor_inventory::swap_eyes(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_swap_eyes_does_nothing_without_a_biped_head_node(e),
        1 => prepare_swap_eyes_retextures_usable_eye_shapes(e, 0),
        2 => prepare_swap_eyes_retextures_usable_eye_shapes(e, 1),
        3 => prepare_swap_eyes_attaches_a_new_texturing_property_to_unusable_shapes(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_b230, 0x00a6_9dd0, 0x00a6_aa40])
    .goes_by_address(&[0x0040_6f60])
    .run()
    .assert_same();
}

#[test]
fn inventory_load_legacy_face_data() {
    Diff::new(entry!(
        0x0060_9f60,
        actor_inventory::load_legacy_face_data(Ptr<TESNPC>, Ptr)
    ))
    .goes_by_address(&[0x0061_41f0, 0x00a6_e870, 0x00a6_e8e0])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_old_face_load_stops_when_nothing_differs_and_logs_missing_forms(e, 0),
        1 => prepare_old_face_load_stops_when_nothing_differs_and_logs_missing_forms(e, 1),
        2 => prepare_old_face_load_rebuilds_the_actors_head_when_something_changed(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_unequip_item() {
    Diff::new(entry!(
        0x004c_0cf0,
        actor_inventory::unequip_item(
            Ptr<InventoryChanges>,
            u32,
            u32,
            i32,
            u32,
            u32,
            u8,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_taking_off_a_worn_armor_deletes_the_emptied_entry(e),
        1 => prepare_taking_off_power_armor_tells_the_process_at_the_end(e),
        2 => prepare_taking_off_without_an_entry_or_a_worn_list_changes_nothing(e, 0),
        3 => prepare_taking_off_without_an_entry_or_a_worn_list_changes_nothing(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0db0])
    .run()
    .assert_same();
}

#[test]
fn inventory_copy_template() {
    Diff::new(entry!(
        0x0060_4ba0,
        actor_inventory::copy_template(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0047_86e0, 0x0048_d630])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_template_copy_does_nothing_without_a_template(e),
        1 => prepare_template_copy_takes_each_flagged_part_from_the_template(e),
        2 => prepare_template_copy_copies_only_the_flagged_parts(e),
        3 => prepare_template_copy_prefers_an_explicit_npc_over_the_stored_template(e),
        4 => prepare_template_copy_builds_a_default_source_for_a_leveled_template(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x006e_5cc0, 0x0065_21e0, 0x0065_29a0])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_best_weapon() {
    Diff::new(entry!(
        0x004c_7400,
        actor_inventory::best_weapon(Ptr<InventoryChanges>, u32, u32, i32, u8) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0064_6060, 0x0052_2c80, 0x0064_4540])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0, 0x004c_8f30])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| prepare_best_weapon_is_the_one_with_the_highest_rating(e, c.word(0)))
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_add_object() {
    Diff::new(entry!(
        0x004c_29a0,
        actor_inventory::add_object(Ptr<InventoryChanges>, u32, u32, i32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_adding_an_object_without_an_entry_makes_one_and_drops_a_plain_list(e),
        1 => prepare_adding_an_object_merges_an_equal_list_into_the_entry(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_trim_loaded_stacks() {
    Diff::new(entry!(
        0x004c_bbc0,
        actor_inventory::trim_loaded_stacks(Ptr<InventoryChanges>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_fix_trims_the_extra_lists_to_the_number_in_the_container(e),
        1 => prepare_load_fix_drops_the_health_extra_that_equals_the_base_health(e),
        2 => prepare_a_default_health_list_is_unlinked_from_its_own_node(e),
        3 => prepare_load_fix_reconciles_worn_leveled_ammunition(e, 1),
        4 => prepare_load_fix_reconciles_worn_leveled_ammunition(e, 5),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0db0])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_get_next_oei_fast_inventory_item() {
    Diff::new(entry!(
        0x004c_a330,
        actor_inventory::inventory_changes_get_next_oei_fast_inventory_item(
            Ptr<InventoryChanges>,
            u32,
        ) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_fast_stack_owned_by_the_inventory_owner_does_not_copy_its_lists(e, 0),
        1 => prepare_a_fast_stack_owned_by_the_inventory_owner_does_not_copy_its_lists(e, 1),
        2 => prepare_fast_iteration_returns_the_same_stacks_one_call_at_a_time(e, 0),
        3 => prepare_fast_iteration_returns_the_same_stacks_one_call_at_a_time(e, 1),
        4 => prepare_fast_iteration_returns_the_same_stacks_one_call_at_a_time(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}

#[test]
fn inventory_stack_by_index() {
    Diff::new(entry!(
        0x004c_94f0,
        actor_inventory::stack_by_index(Ptr<InventoryChanges>, i32) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_stack_by_index_walks_the_container_then_the_changes(e, 0),
        1 => prepare_stack_by_index_walks_the_container_then_the_changes(e, 1),
        2 => prepare_stack_by_index_walks_the_container_then_the_changes(e, 2),
        3 => prepare_a_stack_owned_by_the_inventory_owner_does_not_copy_its_lists(e, 0),
        4 => prepare_a_stack_owned_by_the_inventory_owner_does_not_copy_its_lists(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}

#[test]
fn inventory_add_reference() {
    Diff::new(entry!(
        0x004c_1c90,
        actor_inventory::add_reference(Ptr<InventoryChanges>, u32, i32, u32, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0056_8bd0])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_adding_a_reference_gives_armor_its_full_health_and_a_new_entry(e),
        1 => prepare_adding_a_persistent_reference_keeps_its_list_in_the_entry(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_copy_container_objects() {
    Diff::new(entry!(
        0x004d_26d0,
        actor_inventory::copy_container_objects(
            Ptr<InventoryChanges>,
            Ptr<InventoryChanges>,
            u32,
            u8,
        )
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| {
        match c.word(0){0=>prepare_container_objects_are_copied_into_the_target_changes(e),
1=>prepare_changes_entries_are_copied_into_the_target_changes(e),
2=>prepare_copying_a_container_object_with_an_entry_adds_the_numbers_and_honours_the_filters(e, 0),
3=>prepare_copying_a_container_object_with_an_entry_adds_the_numbers_and_honours_the_filters(e, 1),
4=>prepare_copying_an_entry_with_a_script_keeps_its_lists(e),
5=>prepare_copying_a_container_object_skips_what_its_lists_already_hold(e),
_=>unreachable!(),
}
    })
    .goes_by_address(&[0x0041_8630])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_remove_items() {
    Diff::new(entry!(
        0x004c_37d0,
        actor_inventory::remove_items(
            Ptr<InventoryChanges>,
            u32,
            u32,
            u8,
            i32,
            u32,
            u8,
            u32,
            u32,
            u32,
            u8,
            u8,
            u32,
        ) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removal_with_the_drop_flag_places_the_items_in_the_world(e),
        1 => prepare_dropping_a_referenced_list_of_the_entry_returns_what_was_placed(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0057_5d70])
    .goes_by_address(&[0x0056_7490])
    .run()
    .assert_same();
}
