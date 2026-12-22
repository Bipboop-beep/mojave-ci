use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::NiTMap;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::forms::inventory_stacks::{self, InventoryChanges, ItemChange};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABS_INT: u32 = 0x00ec_7d40;
const ACTOR_CAN_USE_WEAPON: u32 = 0x008b_c9d0;
const ACTOR_FATIGUE_PERCENTAGE: u32 = 0x0089_3530;
const ACTOR_GET_ANIMATION: u32 = 0x008b_70d0;
const ACTOR_INIT_LIGHTING: u32 = 0x008b_0bd0;
const ACTOR_LIGHTING_ARGUMENT: u32 = 0x0043_fcd0;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_RELOAD_TARGETS: u32 = 0x008b_0b00;
const ACTOR_ROTATION: u32 = 0x0043_0830;
const ACTOR_VALUE_FLOAT: u32 = 0x0066_ef50;
const ACTOR_VALUE_INT: u32 = 0x0066_ef20;
const ACTOR_WEIGHT_CHANGED: u32 = 0x008b_a2f0;
const ADD_CREATED_BASE_OBJECT: u32 = 0x0086_1780;
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
const AFTER_TRANSFER_REFRESH: u32 = 0x0070_4af0;
const AMMO_LIST_OF_SLOT: u32 = 0x0047_4a40;
const ANIMATION_STORE_FLOAT: u32 = 0x004c_0c90;
const ARMOR_DAMAGE_THRESHOLD: u32 = 0x17c;
const ARMOR_RATING_FLOAT: u32 = 0x004b_e060;
const BASE_HEALTH: u32 = 0x0200_1010;
const BIG_VTABLE: u32 = 0x0210_0000;
const BIPED_FILLS_SLOT: u32 = 0x0048_0af0;
const BIPED_FLAG_FOUR: u32 = 0x0048_0d30;
const BIPED_IS_POWER_ARMOR: u32 = 0x0048_0d10;
const BIPED_PLAYABLE: u32 = 0x0048_0d90;
const BUFFER_WORD_17_GET: u32 = 0x0042_8110;
const BUFFER_WORD_17_SET: u32 = 0x0042_8130;
const BUFFER_WORD_20_SET: u32 = 0x0050_f9c0;
const BUFFER_WORD_24_SET: u32 = 0x0070_37c0;
const BUFFER_WORD_2C_GET: u32 = 0x0042_ce30;
const BUFFER_WORD_2C_SET: u32 = 0x0086_cf00;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const CALC_ITEM_PRICE: u32 = 0x0064_7c00;
const CALC_WEAPON_DAMAGE: u32 = 0x0064_4ce0;
const CALLBACK: u32 = 0x0300_0000;
const CAST_BIPED: u32 = CAST_TABLE + 0x20;
const CAST_BOUND: u32 = CAST_TABLE + 0x2c;
const CAST_FULL_NAME: u32 = CAST_TABLE + 0x28;
const CAST_NPC: u32 = CAST_TABLE + 0x24;
const CAST_TABLE: u32 = 0x0200_3000;
const COMBAT_WEAPON_TYPE: u32 = 0x0052_2c80;
const CONTAINER_ADD_TO_CHANGES: u32 = 0x0048_2770;
const CONTAINER_COUNT: u32 = 0x0048_2a90;
const CONTAINER_HAS_FORM: u32 = 0x0048_1eb0;
const CONTAINER_OBJECT_COPY: u32 = 0x0048_2b00;
const CONTAINER_OBJECT_LIST: u32 = 0x0071_7e50;
const CONTAINER_SCALE_COUNTS: u32 = 0x0048_2090;
const CONTAINER_TEMP_CONSTRUCT: u32 = 0x0048_1610;
const CONTAINER_TEMP_DESTRUCT: u32 = 0x0048_1680;
const CREATE_FORM_OF_TYPE: u32 = 0x0046_5110;
const CURRENT_LOAD_FORM: u32 = 0x004f_d3c0;
const CURRENT_SAVE_FORM: u32 = 0x004f_d3e0;
const DESTRUCTOR: u32 = 0x0200_1000;
const DROP_OFFSET_Y: u32 = 0x0101_b268;
const DROP_OFFSET_Z: u32 = 0x0101_8f5c;
const ENCHANTABLE_FORM_VALUE: u32 = 0x004a_8ae0;
const ENTRY_POINT_OUTPUT: u32 = 0x011c_7000;
const ERROR_LOG: u32 = 0x0040_fbe0;
const EXTRA_AFTER_LOAD_GAME: u32 = 0x0042_6020;
const EXTRA_AFTER_LOAD_GAME_BUFFER: u32 = 0x0042_ceb0;
const EXTRA_COMPARE_LIST: u32 = 0x0041_27e0;
const EXTRA_COPY_FOR_REFERENCE: u32 = 0x0041_2490;
const EXTRA_COPY_FROM: u32 = 0x0041_9700;
const EXTRA_COPY_LIST: u32 = 0x0041_1ec0;
const EXTRA_COPY_LIST_FOR_CONTAINER: u32 = 0x0041_21e0;
const EXTRA_DATA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const EXTRA_DATA_LIST_DUPLICATE: u32 = 0x0041_2380;
const EXTRA_FN: u32 = 0x0041_b010;
const FINALIZE_SPLIT: u32 = 0x0041_d000;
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
const EXTRA_GET_SCRIPT: u32 = 0x0041_8800;
const EXTRA_GET_SCRIPT_LOCALS: u32 = 0x0041_8830;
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
const EXTRA_SET_SCRIPT: u32 = 0x0041_9ed0;
const EXTRA_SET_SCRIPT_EVENTS: u32 = 0x0041_9f80;
const EXTRA_SET_WORN: u32 = 0x0041_aa20;
const EXTRA_TEST_D030: u32 = 0x0041_d030;
const FAST_ITERATOR_DESTRUCT: u32 = 0x004c_a1a0;
const FLAG_BYTE_ADDRESS: u32 = 0x0040_8d60;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FORMAT_STRING: u32 = 0x0040_6f60;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_LIST_HEAD: u32 = 0x0050_0940;
const FORM_NAME_SLOT: u32 = 0x130;
const FORM_SCRIPT_OF: u32 = 0x0048_26d0;
const FORM_SET_TEMPORARY: u32 = 0x0048_4490;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_WEIGHT_FIELD: u32 = 0x004e_4620;
const FTOL: u32 = 0x00ec_62c0;
const FULL_NAME_OF_FORM: u32 = 0x0048_2720;
const F_ENCHANT_VALUE: u32 = 0x1c;
const F_HEALTH: u32 = 0x18;
const F_HEALTH_FORM: u32 = 0x14;
const F_RATING: u32 = 0x20;
const F_TYPE: u32 = 0x04;
const F_VALUE: u32 = 0x10;
const F_WEIGHT: u32 = 0x60;
const GAME_DATA_MANAGER_GLOBAL: u32 = 0x011c_3f2c;
const GET_DESIRABILITY: u32 = 0x005f_0d60;
const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
const GET_FORM_AS_HEALTH_FORM: u32 = 0x0048_72e0;
const GET_FORM_HEALTH: u32 = 0x0048_73d0;
const GET_FORM_VALUE: u32 = 0x0048_e8a0;
const GET_WEIGHT: u32 = 0x006b_9130;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const HEAVY_WEAPON_WEIGHT: u32 = 0x0102_0758;
const HOT_KEY_TABLE: u32 = 0xe3c;
const HOT_KEY_TABLE_ENTRY: u32 = 0x006a_7ad0;
const HOT_KEY_TABLE_SET: u32 = 0x0047_a110;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const HUNDRED_FLOAT: u32 = 0x0101_6410;
const INVENTORY_CHANGES_GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
const INVENTORY_REMOVE_ITEM: u32 = 0x004c_0cf0;
const IS_GOLD: u32 = 0x0048_1f10;
const IS_MENU_VISIBLE: u32 = 0x0070_2680;
const ITEM_CHANGE_CONSTRUCT_EMPTY: u32 = 0x0076_b630;
const ITEM_CHANGE_DELETE: u32 = 0x0044_59e0;
const ITEM_SET_FORM: u32 = 0x0040_3550;
const ITEM_SET_NUMBER: u32 = 0x006e_cd40;
const KEY_STATE_TEST_041D: u32 = 0x0070_5020;
const KEY_STATE_TEST_0435: u32 = 0x0070_5000;
const LEVELED_ITEM_CHANCE: u32 = 0x0048_8d50;
const LEVELED_ITEM_FILL_CONTAINER: u32 = 0x0048_7f70;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_COUNT_NONNULL: u32 = 0x005a_e380;
const LIST_DESTROY: u32 = 0x0047_02f0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NODE_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_POP_HEAD: u32 = 0x0063_f7b0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LOAD_BUFFER_LOAD_DATA: u32 = 0x0086_4980;
const LOAD_BUFFER_LOAD_FORM_ID: u32 = 0x0086_48a0;
const LOAD_BUFFER_LOAD_SIZED: u32 = 0x0086_4a60;
const LOAD_BYTES: u32 = 0x0085_79e0;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
const LOAD_VERSION: u32 = 0x008d_f040;
const LOG_FLAG: u32 = 0x0210_2100;
const LOOKUP_CELL: u32 = 0x0210_2200;
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
const MATRIX_FROM_EULER_ANGLES: u32 = 0x00a5_9540;
const MATRIX_TIMES_VECTOR: u32 = 0x004b_4500;
const MEMSET: u32 = 0x0040_3d30;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const NAME_STRING: u32 = STRINGS + 0x600;
const NEAR_FULL_HEALTH: u32 = 0x0102_0858;
const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
const NI_ALLOCATE: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_MAP_CLEAR: u32 = 0x0043_8af0;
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
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const PLAYER_STORE_FORM: u32 = 0x004c_0cd0;
const POINT3_ADD: u32 = 0x0063_c8a0;
const POINT3_CONSTRUCT: u32 = 0x0041_6870;
const PREDICATE: u32 = 0x008c_7aa0;
const PRICE_STEP: u32 = 0x0101_e2bc;
const RATE_WEAPON: u32 = 0x0064_6060;
const REFERENCE_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_FORM_NOTIFY: u32 = 0x0082_48e0;
const REFERENCE_GET_CALC_LEVEL: u32 = 0x0056_7e10;
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
const REFERENCE_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_SCALE: u32 = 0x0059_8040;
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const REFR_CONSTRUCT: u32 = 0x0055_a2f0;
const REFR_EXTRA_LIST: u32 = 0x005d_43c0;
const REFR_HAS_CONTAINER: u32 = 0x0055_d310;
const REFR_SET_HEALTH: u32 = 0x0056_8bd0;
const REFR_UPDATE_WEAPON: u32 = 0x0057_1760;
const ROUND_ARMOR_RESULT: u32 = 0x0047_6b20;
const ROUND_SCORE: u32 = 0x0064_4540;
const CAST_RECORD: u32 = 0x00ec_43fb;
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
const SCRIPT_MAKE_EVENT_LIST: u32 = 0x005a_bf60;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const SEEN_FORMS_CONSTRUCT: u32 = 0x004d_4de0;
const SEEN_FORMS_DESTRUCT: u32 = 0x004d_4eb0;
const SEEN_FORMS_INSERT: u32 = 0x0084_d310;
const SEEN_FORMS_LOOKUP: u32 = 0x0057_c850;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SINGLE_AMMO_OF_SLOT: u32 = 0x0047_4a00;
const STORE_NOTIFY: u32 = 0x0045_34f0;
const STREAM: u32 = 0x0211_0000;
const STRINGS: u32 = 0x0210_3000;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_OBJECT_TO_CHARS: u32 = 0x0040_3df0;
const TASK_QUEUE_ATTACH_WEAPON: u32 = 0x0087_b360;
const TASK_QUEUE_GETTER: u32 = 0x0045_37b0;
const TEMP_REF_GLOBAL: u32 = 0x011c_6444;
const THREAD_VALUE: u32 = 0x0047_b200;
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
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const VCALL_BASE: u32 = 0x0210_1000;
const VTABLE: u32 = 0x0200_0000;
const WEAPON_MOD_ACTION: u32 = 0x180;
const WEAPON_MOD_ACTION_VALUE: u32 = 0x18c;
const WEAPON_MOD_ACTION_VALUE_TWO: u32 = 0x1ac;
const WEAPON_MOD_OBJECT: u32 = 0x350;
const WEAPON_PLAYABLE: u32 = 0x0047_bcf0;
const WEAPON_TYPE_GETTER: u32 = 0x0044_6390;
const WEAPON_VALUE_ID: u32 = 0x008d_85e0;
const WEIGHT_FORM_GET_WEIGHT: u32 = 0x0048_ebc0;
const WORD_AT_0: u32 = 0x0055_9450;
const WORD_AT_4: u32 = 0x0072_6070;
const WORD_AT_8: u32 = 0x0044_ddc0;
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
    0x0040_1000,
    0x0040_1170,
    0x0040_3550,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3d30,
    0x0040_3df0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_6d00,
    0x0040_8d60,
    0x0040_fae0,
    0x0040_fbe0,
    0x0040_fe20,
    0x0040_ff60,
    0x0041_0020,
    0x0041_0220,
    0x0041_0360,
    0x0041_21e0,
    0x0041_2380,
    0x0041_6870,
    0x0041_8520,
    0x0041_8600,
    0x0041_8630,
    0x0041_8660,
    0x0041_8720,
    0x0041_8770,
    0x0041_8800,
    0x0041_8830,
    0x0041_8ab0,
    0x0041_9700,
    0x0041_9970,
    0x0041_9ad0,
    0x0041_9c60,
    0x0041_9ed0,
    0x0041_9f80,
    0x0041_aa20,
    0x0041_aef0,
    0x0041_af10,
    0x0041_c8d0,
    0x0041_d000,
    0x0041_d120,
    0x0041_d360,
    0x0042_2c40,
    0x0042_35e0,
    0x0042_8110,
    0x0042_8130,
    0x0042_8150,
    0x0042_ce30,
    0x0042_dde0,
    0x0042_de90,
    0x0042_dec0,
    0x0042_e5a0,
    0x0043_0830,
    0x0044_59e0,
    0x0044_ddc0,
    0x0046_e8c0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_4a00,
    0x0047_4a40,
    0x0047_5020,
    0x0048_0d90,
    0x0048_1610,
    0x0048_1680,
    0x0048_1eb0,
    0x0048_1f10,
    0x0048_26d0,
    0x0048_2720,
    0x0048_2a90,
    0x0048_39c0,
    0x0048_4490,
    0x0048_73d0,
    0x0048_7f70,
    0x0048_8d50,
    0x0048_e730,
    0x0048_e8a0,
    0x004b_4500,
    0x004b_c5f0,
    0x004b_c780,
    0x004b_ca60,
    0x004b_cd10,
    0x004b_e060,
    0x004b_e180,
    0x004b_e3d0,
    0x004b_e5a0,
    0x004b_e6f0,
    0x004b_ee00,
    0x004b_f0e0,
    0x004b_f330,
    0x004b_fba0,
    0x004b_ffb0,
    0x004c_6ba0,
    0x004c_8f30,
    0x004c_e300,
    0x004d_1380,
    0x004d_4de0,
    0x004d_4eb0,
    0x004f_d3e0,
    0x0050_0940,
    0x0055_9450,
    0x0055_a2f0,
    0x0055_d310,
    0x0056_7e10,
    0x0057_5d70,
    0x0057_c850,
    0x005a_bf60,
    0x005a_c1e0,
    0x005b_5e40,
    0x005d_43c0,
    0x0063_c8a0,
    0x0063_f7b0,
    0x0068_15c0,
    0x006e_cd40,
    0x0070_52f0,
    0x0072_6070,
    0x0076_b630,
    0x007a_f430,
    0x0082_48e0,
    0x0082_56d0,
    0x0082_5c00,
    0x0084_d310,
    0x0084_e3a0,
    0x0085_79b0,
    0x0085_7a10,
    0x0086_1780,
    0x0086_2110,
    0x0086_48a0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5f20,
    0x0086_5ff0,
    0x0086_cf00,
    0x0087_f9f0,
    0x008a_dcf0,
    0x008b_8e90,
    0x008d_6f30,
    0x0096_a2d0,
    0x00aa_1070,
    0x00ec_43fb,
    0x00ec_62c0,
    0x00ec_7d40,
];

macro_rules! read_word {
    ($e:expr, $addr:expr, $off:expr) => {
        $e.register_double($addr, |e, a| returns(e.mem.u32(a[0] + $off)))
    };
}

fn list_call_with_item(e: &mut Engine, method: u32, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(method, &args![list, slot]);
    });
}

fn big_form(e: &mut Engine, form_type: u8, value: u32) -> u32 {
    let f = object(e);
    e.mem.set_u8(f + F_TYPE, form_type);
    set(e, f, F_VALUE, value);
    f
}

fn buffer_setup(e: &mut Engine) -> u32 {
    let buffer = object(e);
    e.mem.set_u32(buffer + 0x17, 0x33);
    e.mem.set_u32(buffer + 0x2c, 0x44);
    e.register_double(BUFFER_WORD_17_GET, |e, a| {
        let value = e.mem.u32(a[0] + 0x17);
        e.mem.set_u32(a[1], value);
        returns(a[1])
    });
    e.register_double(BUFFER_WORD_2C_GET, |e, a| {
        let value = e.mem.u32(a[0] + 0x2c);
        e.mem.set_u32(a[1], value);
        returns(a[1])
    });
    for (address, offset) in [
        (BUFFER_WORD_17_SET, 0x17),
        (BUFFER_WORD_20_SET, 0x20),
        (BUFFER_WORD_24_SET, 0x24),
        (BUFFER_WORD_2C_SET, 0x2c),
    ] {
        e.register_double(address, move |e, a| {
            e.mem.set_u32(a[0] + offset, a[1]);
            Ret::default()
        });
    }
    e.register_double(vcall_address(0), |_, _| returns(0x11));
    e.register_double(vcall_address(4), |_, _| returns(0x22));
    e.register_double(SAVE_BUFFER_START_SIZED, |_, _| returns(0x55));
    e.register_double(LOAD_BUFFER_LOAD_DATA, |_, _| Ret::default());
    buffer
}

fn casts(e: &mut Engine, weapon: u32, enchantable: u32, health_form: u32) {
    set(e, CAST_TABLE, 0, weapon);
    set(e, CAST_TABLE, 4, enchantable);
    set(e, CAST_TABLE, 8, health_form);
}

fn change(e: &mut Engine, list_head: u32, form: u32) -> Ptr<ItemChange> {
    let c = e.new_object::<ItemChange>();
    e.set(c, ItemChange::extra_lists, Ptr::new(list_head));
    e.set(c, ItemChange::form, Ptr::new(form));
    e.set(c, ItemChange::count, 1);
    c
}

fn current_record(e: &mut Engine, at: u32, form_id: u32, flags: u32, version: u8) {
    e.mem.set_u32(at, form_id);
    e.mem.set_u32(at + 5, flags);
    e.mem.set_u8(at + 9, version);
}

fn base_inventory(e: &mut Engine) {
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
    e.register_double(CAST_RECORD, |e, a| {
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

fn entry(e: &mut Engine, form: u32, extras: &[u32], number: i32) -> u32 {
    let head = list(e, extras);
    let c = change(e, head, form);
    e.set(c, ItemChange::count, number);
    c.addr()
}

fn equipment_doubles(e: &mut Engine) {
    container_doubles(e);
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
    e.register_double(PREDICATE, |e, _| returns(e.mem.u8(LOG_FLAG + 4) as u32));
    e.register_double(THREAD_VALUE, |e, _| returns(e.mem.u32(LOG_FLAG + 8)));
    e.register_double(TASK_QUEUE_GETTER, |_, _| returns(0x7777));
    e.register_double(vcall_address(0x1d0), |_, _| returns(0x55));
    e.mem.set_u32(PLAYER, BIG_VTABLE);
}

fn extra(e: &mut Engine) -> u32 {
    let x = e.mem.alloc(0x80);
    e.mem.set_u32(x, VTABLE);
    e.mem.set_f32(x + X_HEALTH, -1.0);
    e.mem.set_f32(x + X_FLOAT, -1.0);
    x
}

fn food(e: &mut Engine, kind: u8, is_food: bool) -> u32 {
    let f = big_form(e, kind, 0);
    set(e, f, 0x3c, BIG_VTABLE);
    set(e, f, 0x40, is_food as u32);
    f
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

fn form_list(e: &mut Engine, forms: &[u32], first_added: u32) -> u32 {
    let list_form = e.mem.alloc(0x40);
    let mut node = list_form + 0x18;
    for (i, form) in forms.iter().enumerate() {
        e.mem.set_u32(node, *form);
        if i + 1 < forms.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    e.mem.set_u32(list_form + 0x20, first_added);
    list_form
}

fn saved_inventory(e: &mut Engine) {
    form_strings(e);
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

fn hot_extra(e: &mut Engine, key: i8) -> u32 {
    let x = extra(e);
    set(e, x, X_HOT_KEY, key as u8 as u32);

    set(e, x, 4, 1);
    set(e, x, X_COUNT, 1);
    x
}

fn inventory(e: &mut Engine, changes: &[u32], owner: u32) -> Ptr<InventoryChanges> {
    let this = e.new_object::<InventoryChanges>();
    let head = list(e, changes);
    e.set(this, InventoryChanges::changes, Ptr::new(head));
    e.set(this, InventoryChanges::owner, Ptr::new(owner));
    this
}

fn inventory_list(e: &Engine, this: Ptr<InventoryChanges>) -> Vec<u32> {
    items(e, e.get(this, InventoryChanges::changes).addr())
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

fn leveled_extra(e: &mut Engine, count: u32, position: u32) -> u32 {
    let x = extra(e);
    set(e, x, X_LEVELED_ITEM, 1);
    set(e, x, X_COUNT, count);
    set(e, x, X_LEVELED_POSITION, position);
    x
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

fn item_lists(e: &mut Engine) {
    base_inventory(e);
}

fn container_doubles(e: &mut Engine) {
    item_lists(e);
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
        STORE_NOTIFY,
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

    e.register_double(CAST_RECORD, |e, a| {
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

fn name_slot(e: &mut Engine) {
    e.register_double(vcall_address(0x130), |_, _| returns(NAME_STRING));
}

fn object(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0x400);
    e.mem.set_u32(o, BIG_VTABLE);
    o
}

fn put_entry(e: &mut Engine, this: Ptr<InventoryChanges>, entry: u32) {
    let head = e.get(this, InventoryChanges::changes).addr();
    list_call_with_item(e, LIST_ADD_TAIL, head, entry);
}

/// What the callback of the item walks saw: `(lists, number, form, user)`.
type Offered = std::rc::Rc<std::cell::RefCell<Vec<(u32, u32, u32, u32)>>>;

fn recording_callback(e: &mut Engine, stop_after: usize) -> Offered {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let log = seen.clone();
    e.register_double(CALLBACK, move |e, a| {
        log.borrow_mut().push((
            e.mem.u32(a[0]),
            e.mem.u32(a[0] + 4),
            e.mem.u32(a[0] + 8),
            a[1],
        ));
        let stop = log.borrow().len() >= stop_after;
        returns(stop as u32)
    });
    seen
}

fn reference_with_changes(e: &mut Engine) -> (u32, Ptr<InventoryChanges>) {
    let reference = object(e);
    let changes = inventory(e, &[], reference);
    e.mem.set_u32(reference + 0x40 + 0x1c, changes.addr());
    (reference, changes)
}

fn returns(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn returns_float(value: f32) -> Ret {
    Ret {
        st0: value as f64,
        ..Ret::default()
    }
}

fn set(e: &mut Engine, base: u32, offset: u32, value: u32) {
    e.mem.set_u32(base + offset, value);
}

fn set_float(e: &mut Engine, base: u32, offset: u32, value: f32) {
    e.mem.set_f32(base + offset, value);
}

fn start_stream(e: &mut Engine) {
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
}

fn stub(e: &mut Engine, address: u32) {
    e.register_double(address, |_, _| Ret::default());
}

fn item_messages(e: &mut Engine) {
    equipment_doubles(e);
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

fn container_counts(e: &mut Engine) {
    item_messages(e);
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
    for address in [FINALIZE_SPLIT, EXTRA_FN, SET_ACTION_FLAG] {
        stub(e, address);
    }
}

fn item_ratings(e: &mut Engine) {
    container_counts(e);
    e.set_global(NEGATIVE_FLOAT_MAX, -3.4e38f32);
    e.register_double(CAST_RECORD, |e, a| {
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

fn item_forms(e: &mut Engine) {
    item_ratings(e);
    e.register_double(CAST_RECORD, |e, a| {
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

fn item_slots(e: &mut Engine) {
    item_forms(e);
    e.register_double(CAST_RECORD, |e, a| {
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

fn scripts_and_lists(e: &mut Engine) {
    item_slots(e);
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

fn form_creation(e: &mut Engine) {
    scripts_and_lists(e);
    e.map(0x0310_0000, 0x1000);
    e.set_global(GAME_DATA_MANAGER_GLOBAL, 0x7000u32);
    e.register_double(CAST_RECORD, |e, a| {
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

fn form_strings(e: &mut Engine) {
    form_creation(e);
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

fn vcall_address(slot: u32) -> u32 {
    VCALL_BASE + slot
}

fn weapon_form(e: &mut Engine, rating: f32, kind: u32) -> u32 {
    let weapon = form(e, 0x28, 0, 100);
    e.mem.set_f32(weapon + 0x30, rating);
    set(e, weapon, 0x34, kind);
    set(e, weapon, 0x98, BIG_VTABLE);
    set(e, weapon, 0x9c, BIG_VTABLE);
    weapon
}

fn word_arg(a: &[u32], i: usize) -> f64 {
    f64::from_bits(a[i] as u64 | (a[i + 1] as u64) << 32)
}

fn worn_plain_extra(e: &mut Engine) -> u32 {
    let x = extra(e);
    set(e, x, X_WORN, 1);
    set(e, x, X_ITEMS_IN_LIST, 1);
    set(e, x, X_HOT_KEY, 0xff);
    x
}

fn prepare_release_list_clears_and_deletes_the_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_lists(e);
    let head = list(e, &[]);
    let this = change(e, head, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004bc5f0, &args![this]);

    let none = change(e, 0, 0);
    args![none].to_vec()
}

fn prepare_copy_constructor_duplicates_every_extra_list(e: &mut Engine) -> Vec<u32> {
    item_lists(e);
    let (a, b) = (extra(e), extra(e));
    let source_list = list(e, &[a, b]);
    let other = change(e, source_list, 0x4321);
    e.set(other, ItemChange::count, 9);
    let this = e.new_object::<ItemChange>();
    args![this, other].to_vec()
}

fn prepare_delete_all_extra_removes_and_deletes_starting_from_the_node(e: &mut Engine) -> Vec<u32> {
    item_lists(e);
    let (a, b) = (extra(e), extra(e));
    let head = list(e, &[a, b]);
    let this = change(e, head, 0);
    args![this].to_vec()
}

fn prepare_shallow_copy_shares_the_extra_lists(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_lists(e);
    let (a, b) = (extra(e), extra(e));
    let source_list = list(e, &[a, b]);
    let other = change(e, source_list, 0x4321);
    let this = e.new_object::<ItemChange>();
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x004bc810, &args![this, other]);

    let _ = items(e, e.get(this, ItemChange::extra_lists).addr());

    let untouched = e.new_object::<ItemChange>();
    args![untouched, Ptr::<ItemChange>::NULL].to_vec()
}

fn prepare_extra_total_default_count_restarts_after_deleting_an_empty_list(
    e: &mut Engine,
) -> Vec<u32> {
    item_lists(e);
    let (a, b) = (extra(e), extra(e));
    for x in [a, b] {
        set(e, x, X_DEFAULT, 1);
    }
    set(e, a, X_COUNT, 4);
    set(e, a, 4, 0x77);
    set(e, b, X_COUNT, 1);
    let head = list(e, &[a, b]);
    let this = change(e, head, 0);
    args![this].to_vec()
}

fn prepare_amount_non_default_extra_counts_and_collapses_stacks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_lists(e);
    let (a, b) = (extra(e), extra(e));
    set(e, a, X_COUNT, 2);
    set(e, a, X_ITEMS_IN_LIST, 2);
    set(e, b, X_COUNT, 1);
    set(e, b, X_ITEMS_IN_LIST, 2);
    let head = list(e, &[a, b]);
    let this = change(e, head, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004bca80, &args![this]);

    let c = extra(e);
    set(e, c, X_COUNT, 3);
    set(e, c, X_ITEMS_IN_LIST, 1);
    let head = list(e, &[c]);
    let other = change(e, head, 0);
    args![other].to_vec()
}

fn prepare_remove_leveled_item_extra_removes_and_unlinks_empty_lists(e: &mut Engine) -> Vec<u32> {
    item_lists(e);
    let (a, b) = (extra(e), extra(e));
    set(e, a, X_LEVELED_ITEM, 0x9000);
    set(e, b, 4, 1);
    let head = list(e, &[a, b]);
    let this = change(e, head, 0);
    args![this].to_vec()
}

fn prepare_set_item_health_stores_the_health_extra(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_lists(e);
    let armor = form(e, 0x18, 0, 100);
    casts(e, 0, 0, armor);
    let owner = e.mem.alloc(0x10);
    set(e, owner, 0, VTABLE);
    let inventory = e.mem.alloc(0x10);
    set(e, inventory, 4, owner);
    let x = extra(e);
    let head = list(e, &[x]);
    let this = change(e, head, armor);

    let health = 50.0f32;
    if stage == 0 {
        return args![this, health, inventory, x, true].to_vec();
    }

    e.call(0x004bd030, &args![this, health, inventory, x, true]);

    let other = extra(e);
    if stage == 1 {
        return args![this, health, inventory, other, true].to_vec();
    }

    e.call(0x004bd030, &args![this, health, inventory, other, true]);
    let _ = items(e, head);

    let bare = change(e, 0, armor);
    if stage == 2 {
        return args![bare, health, inventory, x, true].to_vec();
    }

    e.call(0x004bd030, &args![bare, health, inventory, x, true]);
    let node = e.get(bare, ItemChange::extra_lists).addr();
    let _ = items(e, node);

    casts(e, 0, 0, 0);
    args![this, health, inventory, x, true].to_vec()
}

fn prepare_set_item_health_at_or_above_the_base_removes_the_extra(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_lists(e);
    let armor = form(e, 0x18, 0, 100);
    casts(e, 0, 0, armor);
    let inventory = e.mem.alloc(0x10);
    let x = extra(e);
    let head = list(e, &[x]);
    let this = change(e, head, armor);

    set(e, x, 4, 1);
    if stage == 0 {
        return args![this, 100.0f32, inventory, x, true].to_vec();
    }

    e.call(0x004bd030, &args![this, 100.0f32, inventory, x, true]);

    set(e, x, 4, 0);
    let entry_list = list(e, &[x]);
    let entry = e.mem.alloc(8);
    set(e, entry, 0, entry_list);
    e.register_double(INVENTORY_CHANGES_GET_OBJECT_IN_LIST, |e, _| {
        returns(e.mem.u32(CAST_TABLE + 0x10))
    });
    set(e, CAST_TABLE, 0x10, entry);
    args![this, 150.0f32, inventory, x, true].to_vec()
}

fn prepare_rounding_to_a_multiple(e: &mut Engine, stage: u32) -> Vec<u32> {
    base_inventory(e);
    if stage == 0 {
        return args![1.04f32, 0.1f32].to_vec();
    }

    e.call(0x004bd510, &args![1.04f32, 0.1f32]);
    if stage == 1 {
        return args![1.06f32, 0.1f32].to_vec();
    }

    let _ = e.call(0x004bd510, &args![1.06f32, 0.1f32]).f32();
    args![0.0f32, 0.1f32].to_vec()
}

fn prepare_set_or_clear_the_first_extra_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_lists(e);
    let source = extra(e);
    let x = extra(e);
    let head = list(e, &[x]);
    let this = change(e, head, 0);
    if stage == 0 {
        return args![this, source].to_vec();
    }

    e.call(0x004bd5c0, &args![this, source]);

    let bare = change(e, 0, 0);
    if stage == 1 {
        return args![bare, source].to_vec();
    }

    e.call(0x004bd5c0, &args![bare, source]);
    let node = e.get(bare, ItemChange::extra_lists).addr();
    let _ = items(e, node);

    args![this, Ptr::<()>::NULL].to_vec()
}

fn prepare_mod_object_and_effect_selectors(e: &mut Engine) -> Vec<u32> {
    base_inventory(e);
    let weapon = form(e, 0x28, 0, 0);
    for (i, bit) in [1u32, 2, 4].into_iter().enumerate() {
        let i = i as u32;
        set(e, weapon, WEAPON_MOD_OBJECT + 4 * i, 0x100 + bit);
        set(e, weapon, WEAPON_MOD_ACTION + 4 * i, 0x200 + bit);
        e.mem
            .set_f32(weapon + WEAPON_MOD_ACTION_VALUE + 4 * i, bit as f32);
        e.mem.set_f32(
            weapon + WEAPON_MOD_ACTION_VALUE_TWO + 4 * i,
            10.0 * bit as f32,
        );
        e.call(0x004bd570, &args![weapon, bit]);
        e.call(0x004bd880, &args![weapon, bit]);
        e.call(0x004bd9d0, &args![weapon, bit, 0u32]);
        e.call(0x004bd9d0, &args![weapon, bit, 1u32]);
        e.call(0x004bd9d0, &args![weapon, bit, 2u32]);
    }
    e.call(0x004bd570, &args![weapon, 3u32]);
    args![weapon, 8u32].to_vec()
}

fn prepare_modding_flag_is_set_on_the_first_list_or_a_new_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_lists(e);
    let x = extra(e);
    let head = list(e, &[x]);
    let this = change(e, head, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004bdb40, &args![this]);

    e.call(0x004bdc70, &args![this]);

    let empty = list(e, &[]);
    let bare = change(e, empty, 0);
    if stage == 1 {
        return args![bare].to_vec();
    }

    e.call(0x004bdb40, &args![bare]);
    let _ = items(e, empty);

    let nothing = change(e, 0, 0);
    args![nothing].to_vec()
}

fn prepare_armor_rating_uses_the_rating_and_health_ratio(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_lists(e);
    let armor = form(e, 0x18, 0, 200);
    e.mem.set_f32(armor + F_RATING, 12.75);
    let x = extra(e);
    e.mem.set_f32(x + X_HEALTH, 100.0);
    let head = list(e, &[x]);
    let this = change(e, head, armor);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x004bdf90, &args![this, 0u32]);

    set(e, armor, F_HEALTH, 0);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x004bdf90, &args![this, 0u32]);

    let weapon = form(e, 0x28, 0, 200);
    let this = change(e, head, weapon);
    args![this, 0u32].to_vec()
}

fn prepare_damage_threshold_goes_through_the_armor_rating_formula(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    let armor = form(e, 0x18, 0, 200);
    e.mem.set_f32(armor + ARMOR_DAMAGE_THRESHOLD, 12.75);
    let x = extra(e);
    e.mem.set_f32(x + X_HEALTH, 100.0);
    let head = list(e, &[x]);
    let this = change(e, head, armor);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x004be0b0, &args![this, 0u32]);

    set(e, armor, F_HEALTH, 0);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x004be0b0, &args![this, 0u32]);

    let weapon = form(e, 0x28, 0, 200);
    let other = change(e, head, weapon);
    args![other, 0u32].to_vec()
}

fn prepare_set_worn_adds_a_worn_list_or_removes_and_deletes_the_worn_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);

    let this = change(e, 0, 0);
    if stage == 0 {
        return args![this, 1u32, 5u32, 0u32].to_vec();
    }

    e.call(0x004be3d0, &args![this, 1u32, 5u32, 0u32]);
    let head = e.get(this, ItemChange::extra_lists).addr();
    let _ = items(e, head);

    let (plain, worn) = (extra(e), extra(e));
    set(e, worn, X_WORN, 1);
    let head = list(e, &[plain, worn]);
    let this = change(e, head, 0);
    if stage == 1 {
        return args![this, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(0x004be3d0, &args![this, 0u32, 0u32, 0u32]);

    let head = list(e, &[plain, worn]);
    let this = change(e, head, 0);
    if stage == 2 {
        return args![this, 0u32, 0u32, 1u32].to_vec();
    }

    e.call(0x004be3d0, &args![this, 0u32, 0u32, 1u32]);

    let head = list(e, &[plain]);
    let this = change(e, head, 0);
    args![this, 0u32, 0u32, 1u32].to_vec()
}

fn prepare_save_size_adds_the_header_and_every_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_doubles(e);
    let (a, b) = (extra(e), extra(e));
    set(e, a, X_SAVE_SIZE, 10);
    set(e, b, X_SAVE_SIZE, 20);
    let head = list(e, &[a, b]);
    let this = change(e, head, 0);

    set(e, SAVE_OBJECT, 0x20, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004be5a0, &args![this]);
    set(e, SAVE_OBJECT, 0x20, 0);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004be5a0, &args![this]);

    let empty = list(e, &[]);
    let none = change(e, empty, 0);
    args![none].to_vec()
}

fn prepare_save_size_logging_reports_the_size_with_or_without_the_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    name_slot(e);
    let head = list(e, &[]);
    let this = change(e, head, 0);
    e.mem.set_u8(LOG_FLAG, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004be5a0, &args![this]);

    let saved_form = object(e);
    e.mem.set_u32(LOOKUP_CELL, saved_form);
    current_record(e, 0x0210_2300, 0x14, 0x20, 3);
    set(e, SAVE_OBJECT, 0x88, 0x0210_2300);
    args![this].to_vec()
}

fn prepare_save_writes_the_block_the_ids_and_patches_the_counts(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    let (a, b) = (extra(e), extra(e));
    let head = list(e, &[a, b]);
    let item_form = form(e, 0x28, 0, 0);
    set(e, item_form, 0xc, 0xabc);
    let this = change(e, head, item_form);
    e.set(this, ItemChange::count, 3);
    start_stream(e);
    set(e, SAVE_OBJECT, 0x20, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004be6f0, &args![this]);

    set(e, SAVE_OBJECT, 0x20, 0);
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM + 0x100);
    args![this].to_vec()
}

fn prepare_save_logging_reports_the_bytes_written(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_doubles(e);
    name_slot(e);
    let head = list(e, &[]);
    let item_form = form(e, 0x28, 0, 0);
    let this = change(e, head, item_form);
    start_stream(e);
    e.mem.set_u8(LOG_FLAG, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004be6f0, &args![this]);

    let saved_form = object(e);
    e.mem.set_u32(LOOKUP_CELL, saved_form);
    current_record(e, 0x0210_2300, 0x14, 0x20, 3);
    set(e, SAVE_OBJECT, 0x88, 0x0210_2300);
    args![this].to_vec()
}

fn prepare_load_game_buffer_replaces_the_lists(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_doubles(e);
    let old = extra(e);
    let head = list(e, &[old]);
    let this = change(e, head, 0);
    set(e, CAST_TABLE, 0x2c, 0x5555);
    set(e, SAVE_OBJECT, 0x30, 2);
    if stage == 0 {
        return args![this, 0xb0ffu32].to_vec();
    }

    e.call(0x004bee00, &args![this, 0xb0ffu32]);

    let _ = items(e, head);

    set(e, SAVE_OBJECT, 0x30, 0);
    let bare = change(e, 0, 0);
    if stage == 1 {
        return args![bare, 0xb0ffu32].to_vec();
    }

    e.call(0x004bee00, &args![bare, 0xb0ffu32]);

    set(e, SAVE_OBJECT, 0x30, 1);
    args![bare, 0xb0ffu32].to_vec()
}

fn prepare_constructor_makes_the_list_and_the_scratch_reference_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    e.register_double(REFR_CONSTRUCT, |_, a| returns(a[0]));
    e.register_double(vcall_address(0x100), |_, _| returns(0));
    let owner = object(e);
    let this = e.new_object::<InventoryChanges>();
    if stage == 0 {
        return args![this, owner].to_vec();
    }

    let _ = e.call(0x004befb0, &args![this, owner]);

    let _ = e.get(this, InventoryChanges::changes).addr();

    let _ = e.global::<u32>(TEMP_REF_GLOBAL);

    let other = e.new_object::<InventoryChanges>();
    args![other, Ptr::<()>::NULL].to_vec()
}

fn prepare_destructor_body_deletes_every_change_and_the_list(e: &mut Engine) -> Vec<u32> {
    container_doubles(e);
    e.register_double(vcall_address(0x4c), |_, _| Ret::default());
    let owner = object(e);
    let x = extra(e);
    let (c1, c2) = (entry(e, 0x10, &[x], 1), entry(e, 0x20, &[], 1));
    let this = inventory(e, &[c1, c2], owner);
    let _ = e.get(this, InventoryChanges::changes).addr();
    args![this].to_vec()
}

fn prepare_remove_hot_key_item_unhooks_the_keys_and_drops_emptied_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    let form_a = form(e, 0x28, 0, 0);

    let (x1, x2) = (hot_extra(e, 3), hot_extra(e, 5));
    set(e, x1, 4, 0);
    let entry_a = entry(e, form_a, &[x1, x2], 2);
    let this = inventory(e, &[entry_a], 0);
    let item = change(e, 0, form_a);
    if stage == 0 {
        return args![this, item, 3i32].to_vec();
    }

    e.call(0x004bf330, &args![this, item, 3i32]);

    let (y1, y2, y3) = (hot_extra(e, 3), hot_extra(e, 5), hot_extra(e, -1));
    let entry_b = entry(e, form_a, &[y1, y2, y3], 2);
    let this = inventory(e, &[entry_b], 0);
    if stage == 1 {
        return args![this, item, -1i32].to_vec();
    }

    e.call(0x004bf330, &args![this, item, -1i32]);

    let z = hot_extra(e, 2);
    set(e, z, X_COUNT, 3);
    set(e, z, X_ITEMS_IN_LIST, 1);
    let entry_c = entry(e, form_a, &[z], 2);
    let this = inventory(e, &[entry_c], 0);
    args![this, item, 2i32].to_vec()
}

fn prepare_remove_hot_key_item_deletes_an_entry_left_empty_with_no_items(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    let form_a = form(e, 0x28, 0, 0);
    let x1 = hot_extra(e, 3);
    set(e, x1, 4, 0);
    let entry_a = entry(e, form_a, &[x1], 0);
    let other = entry(e, 0x4444, &[], 1);
    let this = inventory(e, &[other, entry_a], 0);
    let item = change(e, 0, form_a);
    let _ = e.mem.u32(entry_a);
    if stage == 0 {
        return args![this, item, 3i32].to_vec();
    }

    e.call(0x004bf330, &args![this, item, 3i32]);

    let stranger = form(e, 0x28, 0, 0);
    let none = change(e, 0, stranger);
    args![this, none, -1i32].to_vec()
}

fn prepare_set_hot_key_item_ignores_bad_arguments(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_doubles(e);
    let this = inventory(e, &[], 0);
    let item = change(e, 0, 0x10);
    if stage == 0 {
        return args![this, item, 0u32, 8i32].to_vec();
    }

    e.call(0x004bf800, &args![this, item, 0u32, 8i32]);
    if stage == 1 {
        return args![this, item, 0u32, -1i32].to_vec();
    }

    e.call(0x004bf800, &args![this, item, 0u32, -1i32]);
    args![this, Ptr::<ItemChange>::NULL, 0u32, 3i32].to_vec()
}

fn prepare_set_hot_key_item_uses_the_default_list_or_the_given_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    e.mem.set_u32(PLAYER, BIG_VTABLE);
    let form_a = form(e, 0x28, 0, 0);
    let default = hot_extra(e, -1);
    set(e, default, X_DEFAULT, 1);
    let given = hot_extra(e, -1);
    let entry_a = entry(e, form_a, &[default, given], 2);
    let this = inventory(e, &[entry_a], 0);
    let item = change(e, 0, form_a);

    let table_entry = PLAYER + HOT_KEY_TABLE + 0x100 + 16;
    e.mem.set_u32(table_entry, 9);
    if stage == 0 {
        return args![this, item, 0u32, 4i32].to_vec();
    }

    e.call(0x004bf800, &args![this, item, 0u32, 4i32]);

    args![this, item, given, 5i32].to_vec()
}

fn prepare_set_hot_key_item_makes_a_list_for_the_items_outside_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    e.mem.set_u32(PLAYER, BIG_VTABLE);
    let form_a = form(e, 0x28, 0, 0);

    let counted = hot_extra(e, -1);
    set(e, counted, X_COUNT, 2);
    let entry_a = entry(e, form_a, &[counted], 5);
    let this = inventory(e, &[entry_a], 0);
    let item = change(e, 0, form_a);
    e.set(item, ItemChange::count, 5);
    if stage == 0 {
        return args![this, item, 0u32, 6i32].to_vec();
    }

    e.call(0x004bf800, &args![this, item, 0u32, 6i32]);
    let _ = items(e, e.mem.u32(entry_a));

    let worn = hot_extra(e, -1);
    set(e, worn, X_WORN, 1);
    set(e, worn, X_COUNT, 1);
    let entry_b = entry(e, form_a, &[worn], 5);
    let this = inventory(e, &[entry_b], 0);
    args![this, item, 0u32, 6i32].to_vec()
}

fn prepare_set_hot_key_item_counts_a_new_list_from_the_entrys_number(e: &mut Engine) -> Vec<u32> {
    container_doubles(e);
    e.mem.set_u32(PLAYER, BIG_VTABLE);
    let form_a = form(e, 0x28, 0, 0);
    let counted = hot_extra(e, -1);
    set(e, counted, X_COUNT, 2);
    let entry_a = entry(e, form_a, &[counted], 5);
    let this = inventory(e, &[entry_a], 0);
    let item = change(e, 0, form_a);
    e.set(item, ItemChange::count, 9);
    args![this, item, 0u32, 6i32].to_vec()
}

fn prepare_set_hot_key_item_adds_a_change_when_the_form_has_none(e: &mut Engine) -> Vec<u32> {
    container_doubles(e);
    e.mem.set_u32(PLAYER, BIG_VTABLE);
    let form_a = form(e, 0x28, 0, 0);
    let this = inventory(e, &[], 0);
    let item = change(e, 0, form_a);
    e.set(item, ItemChange::count, 5);
    args![this, item, 0u32, 2i32].to_vec()
}

fn prepare_wearing_object_finds_the_worn_list_or_wears_an_unwearable_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    let form_a = form(e, 0x18, 0, 0);
    let (plain, worn, cannot) = (extra(e), extra(e), extra(e));
    set(e, worn, X_WORN, 1);
    set(e, cannot, X_CAN_NOT_WEAR, 1);
    let with_worn = entry(e, form_a, &[plain, worn], 2);
    let this = inventory(e, &[with_worn], 0);
    if stage == 0 {
        return args![this, form_a, 0u32].to_vec();
    }

    e.call(0x004bfda0, &args![this, form_a, 0u32]);

    let with_cannot = entry(e, form_a, &[plain, cannot], 2);
    let other = inventory(e, &[with_cannot], 0);
    if stage == 1 {
        return args![other, form_a, 0u32].to_vec();
    }

    e.call(0x004bfda0, &args![other, form_a, 0u32]);
    if stage == 2 {
        return args![other, form_a, 1u32].to_vec();
    }

    e.call(0x004bfda0, &args![other, form_a, 1u32]);
    args![other, 0x99u32, 1u32].to_vec()
}

fn prepare_remove_all_objects_worn_removes_each_worn_change_until_it_stays(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_doubles(e);
    let form_a = form(e, 0x18, 0, 0);
    let (plain, worn) = (extra(e), extra(e));
    set(e, worn, X_WORN, 1);
    set(e, worn, X_COUNT, 2);
    let (unworn_entry, worn_entry) = (
        entry(e, 0x4444, &[plain], 1),
        entry(e, form_a, &[plain, worn], 3),
    );
    let this = inventory(e, &[unworn_entry, worn_entry], 0);
    let actor = object(e);

    let mut removals = 0;
    e.register_double(INVENTORY_REMOVE_ITEM, move |e, a| {
        removals += 1;
        e.mem.set_u8(a[1], (removals == 1) as u8);
        Ret::default()
    });
    if stage == 0 {
        return args![this, 0u32, actor].to_vec();
    }

    e.call(0x004bfe50, &args![this, 0u32, actor]);

    let _ = |call: &Vec<u32>| {
        let mut words = call.clone();
        words[1] = 0;
        words
    };

    let plain_inventory = inventory(e, &[unworn_entry], 0);
    args![plain_inventory, 0u32, 0u32].to_vec()
}

fn prepare_form_type_search_matches_the_form_type_byte(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_counts(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let cloth = form(e, 0x19, 0, 0);
    let armor = form(e, 0x18, 0, 0);
    give_container(e, owner, &[(3, cloth), (5, armor)]);
    let count = e.mem.alloc(4);
    if stage == 0 {
        return args![this, 0x19u32, count].to_vec();
    }

    e.call(0x004c6ba0, &args![this, 0x19u32, count]);
    if stage == 1 {
        return args![this, 0x18u32, count].to_vec();
    }

    e.call(0x004c6ba0, &args![this, 0x18u32, count]);

    let change = entry(e, cloth, &[], -3);
    put_entry(e, this, change);
    e.mem.set_u32(count, 77);
    if stage == 2 {
        return args![this, 0x19u32, count].to_vec();
    }

    e.call(0x004c6ba0, &args![this, 0x19u32, count]);
    args![this, 0x40u32, count].to_vec()
}

fn prepare_removing_a_form_type_takes_it_from_the_entry(e: &mut Engine, stage: u32) -> Vec<u32> {
    container_counts(e);

    e.map(0, 0x1000);
    e.mem.set_u32(0, BIG_VTABLE);
    let this = inventory(e, &[], 0);
    let armor = form(e, 0x18, 0, 0);
    let change = entry(e, armor, &[], 5);
    put_entry(e, this, change);

    e.set(this, InventoryChanges::weight, 12.0);
    if stage == 0 {
        return args![this, 0x18u32, 0u32, 0i32].to_vec();
    }

    e.call(0x004c6d40, &args![this, 0x18u32, 0u32, 0i32]);

    if stage == 1 {
        return args![this, 0x18u32, 0u32, 3i32].to_vec();
    }

    e.call(0x004c6d40, &args![this, 0x18u32, 0u32, 3i32]);
    args![this, 0x18u32, 0u32, 2i32].to_vec()
}

fn prepare_dropping_into_the_world_builds_the_position_and_places_the_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    container_counts(e);
    e.map(0x011f_0000, 0x10000);
    e.map(0x0300_0000, 0x1000);
    let scratch = 0x0300_0000u32;
    e.set_global(GAME_DATA_MANAGER_GLOBAL, 0x7000u32);
    e.set_global(DROP_OFFSET_Y, 2.0f32);
    e.set_global(DROP_OFFSET_Z, 3.0f32);
    let placed = object(e);
    set(e, placed, 0, BIG_VTABLE);
    e.register_double(REFERENCE_WORLD_SPACE, |_, _| returns(0x333));
    e.register_double(REFERENCE_PARENT_CELL, |_, _| returns(0x444));
    e.register_double(PLACE_OBJECT, |e, a| {
        for i in 0..3 {
            let position = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(0x0300_0000 + 4 * i, position);
            let rotation = e.mem.u32(a[3] + 4 * i);
            e.mem.set_u32(0x0300_0010 + 4 * i, rotation);
        }
        for (i, word) in a.iter().enumerate() {
            e.mem.set_u32(0x0300_0100 + 4 * i as u32, *word);
        }
        returns(e.mem.u32(0x0300_0200))
    });
    e.mem.set_u32(scratch + 0x200, placed);
    let item_form = form(e, 0x1f, 0, 0);
    let actor = object(e);

    let position = e.mem.alloc(12);
    let rotation = e.mem.alloc(12);
    for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, *v);
        e.mem.set_f32(rotation + 4 * i as u32, *v / 10.0);
    }
    let this = inventory(e, &[], 0);
    if stage == 0 {
        return args![this, actor, item_form, 2i32, 0x55u32, position, rotation].to_vec();
    }

    let _ = e
        .call(
            0x004c6dd0,
            &args![this, actor, item_form, 2i32, 0x55u32, position, rotation],
        )
        .u32();

    let actor_position = actor + 0x300;
    let actor_rotation = actor + 0x320;
    for (i, v) in [10.0f32, 20.0, 30.0].iter().enumerate() {
        e.mem.set_f32(actor_position + 4 * i as u32, *v);
        e.mem.set_f32(actor_rotation + 4 * i as u32, 0.5);
    }
    e.register_double(vcall_address(0x1f4), move |_, a| returns(a[0] + 0x300));
    e.register_double(ACTOR_ROTATION, |_, a| returns(a[0] + 0x320));
    e.register_double(MATRIX_FROM_EULER_ANGLES, |_, _| Ret::default());
    e.register_double(POINT3_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[3]);
        Ret::default()
    });
    e.register_double(MATRIX_TIMES_VECTOR, |_, a| returns(a[2]));
    e.register_double(POINT3_ADD, |e, a| {
        for i in 0..3 {
            let sum = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, sum);
        }
        Ret::default()
    });
    args![this, actor, item_form, 1i32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_loaded_ammunition_comes_from_the_actors_ammo_list_or_single_ammo(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_ratings(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let found = e.mem.alloc(4);
    let weapon_actor = e.mem.alloc(0x400);

    e.mem.set_u8(found, 7);
    if stage == 0 {
        return args![this, 0u32, found].to_vec();
    }

    e.call(0x004c7300, &args![this, 0u32, found]);

    let first = form(e, 0x29, 0, 0);
    let second = form(e, 0x29, 0, 0);
    give_container(e, owner, &[(3, first), (5, second)]);
    let ammo_list = form_list(e, &[first, second], 1);
    e.mem.set_u32(weapon_actor + 0xa4, ammo_list);
    if stage == 1 {
        return args![this, weapon_actor, found].to_vec();
    }

    e.call(0x004c7300, &args![this, weapon_actor, found]);

    let third = form(e, 0x29, 0, 0);
    give_container(e, owner, &[(3, first), (0, second)]);
    let _ = third;
    if stage == 2 {
        return args![this, weapon_actor, found].to_vec();
    }

    e.call(0x004c7300, &args![this, weapon_actor, found]);

    e.mem.set_u32(weapon_actor + 0xa4, 0);
    e.mem.set_u32(weapon_actor + 0xa8, second);
    give_container(e, owner, &[(2, second)]);
    e.mem.set_u8(found, 0);
    if stage == 3 {
        return args![this, weapon_actor, found].to_vec();
    }

    e.call(0x004c7300, &args![this, weapon_actor, found]);

    give_container(e, owner, &[]);
    e.mem.set_u8(found, 0);
    args![this, weapon_actor, found].to_vec()
}

fn prepare_worn_item_of_a_slot_is_a_new_change_with_the_worn_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_ratings(e);
    let this = inventory(e, &[], 0);

    let weapon = weapon_form(e, 1.0, 3);
    let weapon_list = worn_plain_extra(e);
    set(e, weapon_list, X_COUNT, 1);
    let armor = form(e, 0x18, 0, 0);
    let biped = e.mem.alloc(8);
    e.mem.set_u32(biped, 3);
    set(e, armor, 0x38, biped);
    let armor_list = worn_plain_extra(e);
    set(e, armor_list, X_COUNT, 2);
    let armor_change = entry(e, armor, &[armor_list], 2);
    let weapon_change = entry(e, weapon, &[weapon_list], 1);
    put_entry(e, this, armor_change);
    put_entry(e, this, weapon_change);
    if stage == 0 {
        return args![this, 3i32, 0u32].to_vec();
    }

    let _ = e.call(0x004c8c10, &args![this, 3i32, 0u32]).u32();

    if stage == 1 {
        return args![this, 5i32, 0u32].to_vec();
    }

    let _ = e.call(0x004c8c10, &args![this, 5i32, 0u32]).u32();

    if stage == 2 {
        return args![this, 5i32, 1u32].to_vec();
    }

    e.call(0x004c8c10, &args![this, 5i32, 1u32]);
    args![this, 7i32, 0u32].to_vec()
}

fn prepare_iterator_body_clears_and_frees_its_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_lists(e);
    let iterator = e.mem.alloc(0x28);
    let list_head = list(e, &[1]);
    e.mem.set_u32(iterator, list_head);
    if stage == 0 {
        return args![iterator].to_vec();
    }

    e.call(0x004ca1a0, &args![iterator]);

    args![iterator].to_vec()
}

fn prepare_best_food_is_the_first_food_of_the_container_then_of_the_changes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_slots(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004cafe0, &args![this]);
    let rock = food(e, 0x30, false);
    let stew = food(e, 0x30, true);
    let apple = food(e, 0x2f, true);
    give_container(e, owner, &[(1, rock), (2, stew)]);
    if stage == 1 {
        return args![this].to_vec();
    }

    let _ = e.call(0x004cafe0, &args![this]).u32();

    let change = entry(e, stew, &[], 1);
    put_entry(e, this, change);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x004cafe0, &args![this]);

    e.set(Ptr::<ItemChange>::new(change), ItemChange::count, -2);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x004cafe0, &args![this]);
    let fruit = entry(e, apple, &[], 3);
    put_entry(e, this, fruit);
    args![this].to_vec()
}

fn prepare_best_food_keeps_the_last_alchemy_items_answer_for_a_later_ingredient(
    e: &mut Engine,
) -> Vec<u32> {
    item_slots(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let stew = food(e, 0x30, true);
    let rock = food(e, 0x2f, false);
    give_container(e, owner, &[(2, stew), (1, rock)]);
    let change = entry(e, stew, &[], -2);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_best_food_changes_pass_also_sees_the_first_passes_alchemy_item(
    e: &mut Engine,
) -> Vec<u32> {
    item_slots(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let stew = food(e, 0x30, true);
    let rock = food(e, 0x2f, false);
    give_container(e, owner, &[(2, stew)]);
    let change = entry(e, stew, &[], -2);
    put_entry(e, this, change);
    let stone = entry(e, rock, &[], 3);
    put_entry(e, this, stone);
    args![this].to_vec()
}

fn prepare_gold_amount_adds_the_container_and_the_changes(e: &mut Engine, stage: u32) -> Vec<u32> {
    item_slots(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004cb320, &args![this]);
    let caps = big_form(e, 0x1e, 0);
    let loose = big_form(e, 0x1e, 0);
    let sword = big_form(e, 0x28, 0);
    give_container(e, owner, &[(100, caps), (7, sword)]);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004cb320, &args![this]);

    let held = entry(e, caps, &[], -30);
    put_entry(e, this, held);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x004cb320, &args![this]);

    let extra_gold = entry(e, loose, &[], 5);
    put_entry(e, this, extra_gold);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x004cb320, &args![this]);
    e.set(Ptr::<ItemChange>::new(extra_gold), ItemChange::count, 0);
    if stage == 4 {
        return args![this].to_vec();
    }

    // Container gold with no change entry that sums below zero is negated (`004cb3f2`).
    e.call(0x004cb320, &args![this]);
    let coins = big_form(e, 0x1e, 0);
    give_container(e, owner, &[(-40, coins)]);
    args![this].to_vec()
}

fn prepare_stolen_items_are_taken_back_with_the_list_that_has_another_owner(
    e: &mut Engine,
) -> Vec<u32> {
    item_slots(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let target = object(e);
    let item = big_form(e, 0x1f, 0);
    let thief = big_form(e, 0x2b, 0);
    let stolen = extra(e);
    set(e, stolen, 4, 1);
    set(e, stolen, X_COUNT, 2);
    set(e, stolen, X_ITEMS_IN_LIST, 1);
    set(e, stolen, X_OWNERSHIP, thief);
    let change = entry(e, item, &[stolen], 2);
    put_entry(e, this, change);
    args![this, owner, target, 0u32].to_vec()
}

fn prepare_leveled_item_form_is_found_by_its_position_among_the_leveled_items(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    item_slots(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let plain = big_form(e, 0x1f, 0);
    let first = big_form(e, 0x7e, 0);
    let second = big_form(e, 0x7e, 0);
    let result_form = big_form(e, 0x1f, 0);
    give_container(e, owner, &[(1, first), (1, plain), (1, second)]);
    let marked = extra(e);
    set(e, marked, 4, 1);
    set(e, marked, 0x7c, 1);
    let change = entry(e, result_form, &[marked], 1);
    put_entry(e, this, change);
    if stage == 0 {
        return args![this, second].to_vec();
    }

    e.call(0x004cba70, &args![this, second]);
    if stage == 1 {
        return args![this, first].to_vec();
    }

    e.call(0x004cba70, &args![this, first]);
    args![this, 0u32].to_vec()
}

fn prepare_duplicating_all_items_gives_the_other_inventory_copies(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    form_creation(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (reference, destination) = reference_with_changes(e);
    let item = big_form(e, 0x1f, 0);
    let loose = big_form(e, 0x20, 0);
    give_container(e, owner, &[(2, item)]);
    let change = entry(e, loose, &[], 3);
    put_entry(e, this, change);
    if stage == 0 {
        return args![this, 1u32, reference].to_vec();
    }

    e.call(0x004cd9c0, &args![this, 1u32, reference]);
    let copies = inventory_list(e, destination);

    let _ = Ptr::<ItemChange>::new(copies[0]);
    let _ = Ptr::<ItemChange>::new(copies[1]);

    if stage == 1 {
        return args![this, 1u32, 0u32].to_vec();
    }

    e.call(0x004cd9c0, &args![this, 1u32, 0u32]);
    args![this, 0u32, reference].to_vec()
}

fn prepare_duplicating_a_scripted_item_clones_its_form_without_the_script(
    e: &mut Engine,
) -> Vec<u32> {
    form_creation(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (reference, _) = reference_with_changes(e);
    let item = big_form(e, 0x1f, 0);
    set(e, item, 0x44, 0x1234);
    give_container(e, owner, &[(2, item)]);
    args![this, 1u32, reference].to_vec()
}

fn prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    form_creation(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let item = big_form(e, 0x1f, 0);
    set(e, item, 0xc, 0x77);
    if stage == 0 {
        return args![this, 0x77u32].to_vec();
    }

    e.call(0x004cfe20, &args![this, 0x77u32]);
    give_container(e, owner, &[(2, item)]);
    if stage == 1 {
        return args![this, 0x77u32].to_vec();
    }

    e.call(0x004cfe20, &args![this, 0x77u32]);
    if stage == 2 {
        return args![this, 0x78u32].to_vec();
    }

    e.call(0x004cfe20, &args![this, 0x78u32]);

    give_container(e, owner, &[(-1, item)]);
    if stage == 3 {
        return args![this, 0x77u32].to_vec();
    }

    e.call(0x004cfe20, &args![this, 0x77u32]);

    give_container(e, owner, &[(2, item)]);
    let cancelling = entry(e, item, &[], -2);
    put_entry(e, this, cancelling);
    if stage == 4 {
        return args![this, 0x77u32].to_vec();
    }

    e.call(0x004cfe20, &args![this, 0x77u32]);

    form_creation(e);
    let this = inventory(e, &[], 0);
    let item = big_form(e, 0x1f, 0);
    let referenced = big_form(e, 0x1f, 0);
    set(e, referenced, 0xc, 0x99);
    let list_with_reference = extra(e);
    set(e, list_with_reference, X_REFERENCE, referenced);
    let change = entry(e, item, &[list_with_reference], 1);
    put_entry(e, this, change);
    if stage == 5 {
        return args![this, 0x99u32].to_vec();
    }

    e.call(0x004cfe20, &args![this, 0x99u32]);
    args![this, 0x9au32].to_vec()
}

fn prepare_script_query_finds_a_form_whose_virtual_says_so(e: &mut Engine, stage: u32) -> Vec<u32> {
    form_creation(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    e.register_double(vcall_address(0x94), |e, a| {
        returns(e.mem.u8(a[0] + 0x50) as u32)
    });
    let plain = big_form(e, 0x1f, 0);
    let special = big_form(e, 0x1f, 0);
    e.mem.set_u8(special + 0x50, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004d0360, &args![this]);
    give_container(e, owner, &[(1, plain)]);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004d0360, &args![this]);
    give_container(e, owner, &[(1, plain), (1, special)]);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x004d0360, &args![this]);

    let cancelling = entry(e, special, &[], -1);
    put_entry(e, this, cancelling);
    args![this].to_vec()
}

fn prepare_scripted_item_query_looks_at_each_form_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    form_creation(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let plain = big_form(e, 0x1f, 0);
    let scripted = big_form(e, 0x1f, 0);
    set(e, scripted, 0x44, 0x1234);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004d0490, &args![this]);
    give_container(e, owner, &[(1, plain)]);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004d0490, &args![this]);
    give_container(e, owner, &[(1, plain), (1, scripted)]);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x004d0490, &args![this]);

    let cancelling = entry(e, scripted, &[], -1);
    put_entry(e, this, cancelling);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x004d0490, &args![this]);
    e.set(Ptr::<ItemChange>::new(cancelling), ItemChange::count, 3);
    args![this].to_vec()
}

fn prepare_inventory_item_without_an_entry_comes_from_the_container(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let wanted = big_form(e, 0x20, 1);
    let other = big_form(e, 0x21, 1);
    give_container(e, owner, &[(2, other), (3, wanted)]);
    if stage == 0 {
        return args![this, wanted, 0u32].to_vec();
    }

    let _ = e.call(0x004d0650, &args![this, wanted, 0u32]).u32();

    let missing = big_form(e, 0x22, 1);
    args![this, missing, 0u32].to_vec()
}

fn prepare_inventory_item_with_an_entry_adds_the_container_count_and_copies_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    give_container(e, owner, &[(2, form_a)]);

    let (plain, other) = (extra(e), extra(e));
    let change = entry(e, form_a, &[plain, other], 5);
    put_entry(e, this, change);
    if stage == 0 {
        return args![this, form_a, 0u32].to_vec();
    }

    let _ = e.call(0x004d0650, &args![this, form_a, 0u32]).u32();

    let (default, second) = (extra(e), extra(e));
    set(e, default, X_DEFAULT, 1);
    let form_b = big_form(e, 0x20, 1);
    let change = entry(e, form_b, &[default, second], 1);
    put_entry(e, this, change);
    if stage == 1 {
        return args![this, form_b, 0u32].to_vec();
    }

    let _ = e.call(0x004d0650, &args![this, form_b, 0u32]).u32();

    let form_c = big_form(e, 0x20, 1);
    let change = entry(e, form_c, &[], 4);
    put_entry(e, this, change);
    args![this, form_c, 0u32].to_vec()
}

fn prepare_inventory_value_sums_container_and_changes_with_the_filters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let plain = big_form(e, 0x20, 10);
    let caps = big_form(e, 0x20, 1);
    e.mem.set_u32(caps + 0xc, 0xf);
    let excluded = big_form(e, 0x20, 50);
    e.mem.set_u32(excluded + O_EXCLUDED, 1);
    let unknown = big_form(e, 0x20, 0xffff_ffff);
    let loose = big_form(e, 0x20, 7);
    give_container(
        e,
        owner,
        &[(2, plain), (100, caps), (1, excluded), (4, unknown)],
    );
    let change = entry(e, loose, &[], 3);
    put_entry(e, this, change);
    if stage == 0 {
        return args![this, 0u32, 0u32].to_vec();
    }

    e.call(0x004d0f40, &args![this, 0u32, 0u32]);
    if stage == 1 {
        return args![this, 0u32, 1u32].to_vec();
    }

    e.call(0x004d0f40, &args![this, 0u32, 1u32]);
    if stage == 2 {
        return args![this, 1u32, 0u32].to_vec();
    }

    e.call(0x004d0f40, &args![this, 1u32, 0u32]);

    let listed = entry(e, plain, &[], 4);
    put_entry(e, this, listed);
    args![this, 0u32, 0u32].to_vec()
}

fn prepare_leveled_position_search_looks_at_every_extra_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    let (first, second) = (leveled_extra(e, 1, 3), leveled_extra(e, 1, 8));
    let change = entry(e, form_a, &[first, second], 2);
    put_entry(e, this, change);
    if stage == 0 {
        return args![this, 8i32].to_vec();
    }

    e.call(0x004d1380, &args![this, 8i32]);
    if stage == 1 {
        return args![this, 3i32].to_vec();
    }

    e.call(0x004d1380, &args![this, 3i32]);
    args![this, 4i32].to_vec()
}

fn prepare_leveled_items_of_the_container_are_expanded_once(e: &mut Engine) -> Vec<u32> {
    saved_inventory(e);
    e.register_double(REFERENCE_GET_CALC_LEVEL, |_, _| returns(7));
    e.register_double(LEVELED_ITEM_CHANCE, |e, a| {
        returns_float(e.mem.f32(a[0] + 8))
    });
    for address in [
        CONTAINER_TEMP_CONSTRUCT,
        CONTAINER_TEMP_DESTRUCT,
        CONTAINER_SCALE_COUNTS,
        CONTAINER_ADD_TO_CHANGES,
    ] {
        stub(e, address);
    }
    e.register_double(LEVELED_ITEM_FILL_CONTAINER, |_, a| returns(a[2]));
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (first, second, plain) = (
        big_form(e, 0x34, 0),
        big_form(e, 0x34, 0),
        big_form(e, 0x20, 0),
    );

    let chance_a = e.mem.alloc(0x10);
    set_float(e, chance_a, 8, 0.5);
    let chance_b = e.mem.alloc(0x10);
    set_float(e, chance_b, 8, 1.0);
    let records: Vec<u32> = [
        (-3i32, first, chance_a),
        (1, plain, 0),
        (2, second, chance_b),
    ]
    .iter()
    .map(|(count, form, chance)| {
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record, *count as u32);
        e.mem.set_u32(record + 4, *form);
        e.mem.set_u32(record + 8, *chance);
        record
    })
    .collect();
    let head = list(e, &records);
    e.mem.set_u32(owner + 0x18, head);

    let form_a = big_form(e, 0x20, 1);
    let seen = leveled_extra(e, 1, 1);
    let change = entry(e, form_a, &[seen], 1);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_container_objects_become_entries_with_their_own_extra_list(e: &mut Engine) -> Vec<u32> {
    saved_inventory(e);
    e.register_double(GET_FORM_AS_HEALTH_FORM, |_, a| returns(a[0] + 0x100));
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (plain, leveled, bare) = (
        big_form(e, 0x20, 0),
        big_form(e, 0x34, 0),
        big_form(e, 0x21, 0),
    );
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_4000, 0x1000);
    e.mem.set_f32(0x0101_41cc, 0.001);
    let extra = e.mem.alloc(12);
    e.mem.set_f32(extra + 8, 1.0);
    let records: Vec<u32> = [(2u32, plain, extra), (5, leveled, 0x98), (4, bare, 0)]
        .iter()
        .map(|(count, form, third)| {
            let record = e.mem.alloc(0x10);
            e.mem.set_u32(record, *count);
            e.mem.set_u32(record + 4, *form);
            e.mem.set_u32(record + 8, *third);
            record
        })
        .collect();
    let head = list(e, &records);
    e.mem.set_u32(owner + 0x18, head);
    args![this].to_vec()
}

fn prepare_leveled_extra_lists_are_taken_out_of_the_changes(e: &mut Engine) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    let form_b = big_form(e, 0x20, 1);
    let (leveled_a, kept) = (leveled_extra(e, 3, 0), extra(e));
    let first = entry(e, form_a, &[leveled_a, kept], 4);
    let leveled_b = leveled_extra(e, 2, 1);
    let second = entry(e, form_b, &[leveled_b], 2);
    put_entry(e, this, first);
    put_entry(e, this, second);
    args![this].to_vec()
}

fn prepare_stacks_of_script_forms_get_their_scripts_run(e: &mut Engine, stage: u32) -> Vec<u32> {
    saved_inventory(e);
    e.register_double(REFR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], BIG_VTABLE);
        returns(a[0])
    });
    e.register_double(EXTRA_SET_SCRIPT, |e, a| {
        e.mem.set_u32(a[0] + X_SCRIPT, a[1]);
        Ret::default()
    });
    e.register_double(SCRIPT_MAKE_EVENT_LIST, |_, _| returns(0));
    stub(e, EXTRA_SET_SCRIPT_EVENTS);
    stub(e, SCRIPT_RUN);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (scripted, plain) = (big_form(e, 0x20, 1), big_form(e, 0x21, 1));
    e.mem.set_u32(scripted + 0x44, 0x777);
    give_container(e, owner, &[(2, scripted), (3, plain)]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004d1960, &args![this]);

    let created = inventory_list(e, this);

    let _ = items(e, e.mem.u32(created[0]));

    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004d1960, &args![this]);

    let other = big_form(e, 0x22, 1);
    e.mem.set_u32(other + 0x44, 0x888);
    let bare = extra(e);
    let change = entry(e, other, &[bare], 3);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_clearing_the_changes_deletes_lists_without_a_container_and_unlisted_ones(
    e: &mut Engine,
) -> Vec<u32> {
    saved_inventory(e);
    e.register_double(REFR_HAS_CONTAINER, |e, a| returns(e.mem.u32(a[0] + 0x30)));
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (no_container, with_container) = (e.mem.alloc(0x100), e.mem.alloc(0x100));
    e.mem.set_u32(with_container + 0x30, 1);
    let (x1, x2, y) = (extra(e), extra(e), extra(e));
    set(e, x1, X_ORIGINAL, no_container);
    set(e, y, X_ORIGINAL, with_container);
    set(e, y, X_ITEMS_IN_LIST, 1);
    set(e, y, X_COUNT, 1);
    let (form_a, form_b) = (big_form(e, 0x20, 1), big_form(e, 0x21, 1));
    let first = entry(e, form_a, &[x1, x2], 2);
    let second = entry(e, form_b, &[y], 1);
    put_entry(e, this, first);
    put_entry(e, this, second);
    args![this].to_vec()
}

fn prepare_clearing_keeps_a_list_the_references_own_changes_still_hold(e: &mut Engine) -> Vec<u32> {
    saved_inventory(e);
    e.register_double(REFR_HAS_CONTAINER, |e, a| returns(e.mem.u32(a[0] + 0x30)));
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let reference = e.mem.alloc(0x100);
    e.mem.set_u32(reference + 0x30, 1);
    let y = extra(e);
    set(e, y, X_ORIGINAL, reference);
    let form_a = big_form(e, 0x20, 1);
    let change = entry(e, form_a, &[y], 1);
    put_entry(e, this, change);

    let other_owner = object(e);
    let other = inventory(e, &[], other_owner);
    let kept = entry(e, form_a, &[y], 1);
    put_entry(e, other, kept);
    e.mem.set_u32(reference + 0x40 + 0x1c, other.addr());
    args![this].to_vec()
}

fn prepare_save_size_adds_the_entries_and_logs_it_when_asked(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    let listed = extra(e);
    set(e, listed, X_SAVE_SIZE, 30);
    let change = entry(e, form_a, &[listed], 2);
    put_entry(e, this, change);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x004d3960, &args![this]);
    e.mem.set_u32(SAVE_OBJECT + 0x20, 1);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x004d3960, &args![this]);

    e.mem.set_u8(LOG_FLAG, 1);
    args![this].to_vec()
}

fn prepare_save_writes_the_entries_in_a_length_prefixed_block_and_load_reads_them_back(
    e: &mut Engine,
) -> Vec<u32> {
    saved_inventory(e);
    e.set_global(PLAYER_GLOBAL, PLAYER);
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
    e.mem.set_u32(SAVE_OBJECT + 0x20, 1);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    e.mem.set_u32(form_a + 0xc, 0x1234);
    let change = entry(e, form_a, &[], 2);
    put_entry(e, this, change);
    args![this].to_vec()
}

fn prepare_save_logs_the_bytes_and_a_wrong_load_tag_and_length(e: &mut Engine) -> Vec<u32> {
    saved_inventory(e);
    e.mem.set_u32(SAVE_OBJECT + 0x14, STREAM);
    e.mem.set_u8(LOG_FLAG, 1);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    args![this].to_vec()
}

fn prepare_buffer_save_writes_a_counted_list_with_the_mode_words_switched(
    e: &mut Engine,
) -> Vec<u32> {
    saved_inventory(e);
    let buffer = buffer_setup(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (form_a, form_b) = (big_form(e, 0x20, 1), big_form(e, 0x21, 1));
    let (x, y) = (extra(e), extra(e));
    let (first, second) = (entry(e, form_a, &[x], 1), entry(e, form_b, &[y], 3));
    put_entry(e, this, first);
    put_entry(e, this, second);
    args![this, buffer].to_vec()
}

fn prepare_buffer_load_reads_the_entries_and_adds_even_a_failed_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    saved_inventory(e);
    let buffer = buffer_setup(e);
    e.register_double(CAST_RECORD, |_, a| returns(a[0]));
    e.register_double(LOAD_BUFFER_LOAD_FORM_ID, |_, _| returns(1));

    let first = std::cell::Cell::new(true);
    e.register_double(LOAD_BUFFER_LOAD_SIZED, move |_, _| {
        returns(if first.replace(false) { 2 } else { 0 })
    });
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    e.mem.set_u32(LOOKUP_CELL, form_a);
    if stage == 0 {
        return args![this, buffer].to_vec();
    }

    e.call(0x004d4160, &args![this, buffer]);
    let _ = inventory_list(e, this);

    let other_owner = object(e);
    let again = inventory(e, &[], other_owner);
    let once = std::cell::Cell::new(true);
    e.register_double(LOAD_BUFFER_LOAD_SIZED, move |_, _| {
        returns(if once.replace(false) { 1 } else { 0 })
    });
    e.mem.set_u32(LOOKUP_CELL, 0);
    args![again, buffer].to_vec()
}

fn prepare_buffer_after_load_step_runs_on_every_list(e: &mut Engine) -> Vec<u32> {
    saved_inventory(e);
    let buffer = buffer_setup(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let form_a = big_form(e, 0x20, 1);
    let x = extra(e);
    let first = entry(e, form_a, &[x], 1);
    put_entry(e, this, first);
    args![this, buffer].to_vec()
}

fn prepare_each_item_stack_is_offered_to_the_callback(e: &mut Engine, stage: u32) -> Vec<u32> {
    saved_inventory(e);
    let owner = object(e);
    let this = inventory(e, &[], owner);
    let (held, excluded, loose) = (
        big_form(e, 0x20, 1),
        big_form(e, 0x21, 1),
        big_form(e, 0x22, 1),
    );
    e.mem.set_u32(excluded + O_EXCLUDED, 1);
    give_container(e, owner, &[(2, held), (6, excluded)]);
    let x = extra(e);
    let change = entry(e, loose, &[x], 3);
    put_entry(e, this, change);
    let _ = e.mem.u32(change);
    let _ = recording_callback(e, 99);
    if stage == 0 {
        return args![this, CALLBACK, 0x77u32, 0u32].to_vec();
    }

    e.call(0x004d4530, &args![this, CALLBACK, 0x77u32, 0u32]);

    let _ = recording_callback(e, 99);
    if stage == 1 {
        return args![this, CALLBACK, 0x78u32, 1u32].to_vec();
    }

    e.call(0x004d4530, &args![this, CALLBACK, 0x78u32, 1u32]);

    let _ = recording_callback(e, 1);
    args![this, CALLBACK, 0x79u32, 0u32].to_vec()
}

fn prepare_the_form_map_is_built_with_zeroed_buckets_and_torn_down(e: &mut Engine) -> Vec<u32> {
    e.map(0x0200_0000, 0x1_0000);
    e.register_double(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register_double(OPERATOR_DELETE, |_, _| Ret::default());
    e.register_double(NI_ALLOCATE, |e, a| returns(e.mem.alloc(a[0])));
    for address in [NI_MAP_CLEAR, NI_FREE] {
        stub(e, address);
    }
    let map = e.mem.alloc(0x10);

    e.call(0x004d4de0, &args![map, 0x25u32]);

    let _ = e.mem.u32(map + 8);

    let base = e.mem.alloc(0x10);
    args![base, 8u32].to_vec()
}

#[test]
fn inventory_release_extra_list() {
    Diff::new(entry!(
        0x004b_c5f0,
        inventory_stacks::release_extra_list(Ptr<ItemChange>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_release_list_clears_and_deletes_the_list(e, 0),
        1 => prepare_release_list_clears_and_deletes_the_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_copy_item_change() {
    Diff::new(entry!(
        0x004b_c650,
        inventory_stacks::copy_item_change(Ptr<ItemChange>, Ptr<ItemChange>) -> Ptr<ItemChange>
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_copy_constructor_duplicates_every_extra_list(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_delete_all_extra() {
    Diff::new(entry!(
        0x004b_c780,
        inventory_stacks::item_change_delete_all_extra(Ptr<ItemChange>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_delete_all_extra_removes_and_deletes_starting_from_the_node(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_share_extra_lists() {
    Diff::new(entry!(
        0x004b_c810,
        inventory_stacks::share_extra_lists(Ptr<ItemChange>, Ptr<ItemChange>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_shallow_copy_shares_the_extra_lists(e, 0),
        1 => prepare_shallow_copy_shares_the_extra_lists(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_get_extra_total_default_count() {
    Diff::new(entry!(
        0x004b_c980,
        inventory_stacks::item_change_get_extra_total_default_count(Ptr<ItemChange>) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_extra_total_default_count_restarts_after_deleting_an_empty_list(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_get_amount_non_default_extra() {
    Diff::new(entry!(
        0x004b_ca80,
        inventory_stacks::item_change_get_amount_non_default_extra(Ptr<ItemChange>) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_amount_non_default_extra_counts_and_collapses_stacks(e, 0),
        1 => prepare_amount_non_default_extra_counts_and_collapses_stacks(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_remove_leveled_item_extra() {
    Diff::new(entry!(
        0x004b_cd10,
        inventory_stacks::item_change_remove_leveled_item_extra(Ptr<ItemChange>) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_leveled_item_extra_removes_and_unlinks_empty_lists(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_set_item_health() {
    Diff::new(entry!(
        0x004b_d030,
        inventory_stacks::item_change_set_item_health(Ptr<ItemChange>, f32, Ptr, Ptr, bool)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_item_health_stores_the_health_extra(e, 0),
        1 => prepare_set_item_health_stores_the_health_extra(e, 1),
        2 => prepare_set_item_health_stores_the_health_extra(e, 2),
        3 => prepare_set_item_health_stores_the_health_extra(e, 3),
        4 => prepare_set_item_health_at_or_above_the_base_removes_the_extra(e, 0),
        5 => prepare_set_item_health_at_or_above_the_base_removes_the_extra(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0041_86f0])
    .run()
    .assert_same();
}

#[test]
fn inventory_round_to_multiple() {
    Diff::new(entry!(0x004b_d510, inventory_stacks::round_to_multiple(f32, f32) -> f32))
        .goes_by_address(INVENTORY_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_rounding_to_a_multiple(e, 0),
            1 => prepare_rounding_to_a_multiple(e, 1),
            2 => prepare_rounding_to_a_multiple(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn inventory_set_mod_flag() {
    Diff::new(entry!(
        0x004b_d5c0,
        inventory_stacks::set_mod_flag(Ptr<ItemChange>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_or_clear_the_first_extra_list(e, 0),
        1 => prepare_set_or_clear_the_first_extra_list(e, 1),
        2 => prepare_set_or_clear_the_first_extra_list(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_find_mod_object() {
    Diff::new(entry!(0x004b_d880, inventory_stacks::find_mod_object(Ptr, u32) -> u32))
        .goes_by_address(INVENTORY_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_mod_object_and_effect_selectors(e))
        .run()
        .assert_same();
}

#[test]
fn inventory_item_change_set_is_modding() {
    Diff::new(entry!(
        0x004b_db40,
        inventory_stacks::item_change_set_is_modding(Ptr<ItemChange>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_modding_flag_is_set_on_the_first_list_or_a_new_one(e, 0),
        1 => prepare_modding_flag_is_set_on_the_first_list_or_a_new_one(e, 1),
        2 => prepare_modding_flag_is_set_on_the_first_list_or_a_new_one(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_armor_rating() {
    Diff::new(entry!(
        0x004b_df90,
        inventory_stacks::armor_rating(Ptr<ItemChange>, u32) -> f32
    ))
    .goes_by_address(&[0x0047_6b20])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_armor_rating_uses_the_rating_and_health_ratio(e, 0),
        1 => prepare_armor_rating_uses_the_rating_and_health_ratio(e, 1),
        2 => prepare_armor_rating_uses_the_rating_and_health_ratio(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_damage_threshold() {
    Diff::new(entry!(
        0x004b_e0b0,
        inventory_stacks::damage_threshold(Ptr<ItemChange>, u32) -> f32
    ))
    .goes_by_address(&[0x0047_6b20])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_damage_threshold_goes_through_the_armor_rating_formula(e, 0),
        1 => prepare_damage_threshold_goes_through_the_armor_rating_formula(e, 1),
        2 => prepare_damage_threshold_goes_through_the_armor_rating_formula(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_item_change_set_worn() {
    Diff::new(entry!(
        0x004b_e3d0,
        inventory_stacks::item_change_set_worn(Ptr<ItemChange>, u8, u8, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_worn_adds_a_worn_list_or_removes_and_deletes_the_worn_one(e, 0),
        1 => prepare_set_worn_adds_a_worn_list_or_removes_and_deletes_the_worn_one(e, 1),
        2 => prepare_set_worn_adds_a_worn_list_or_removes_and_deletes_the_worn_one(e, 2),
        3 => prepare_set_worn_adds_a_worn_list_or_removes_and_deletes_the_worn_one(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_stack_save_size() {
    Diff::new(entry!(
        0x004b_e5a0,
        inventory_stacks::stack_save_size(Ptr<ItemChange>) -> u16
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_size_adds_the_header_and_every_list(e, 0),
        1 => prepare_save_size_adds_the_header_and_every_list(e, 1),
        2 => prepare_save_size_adds_the_header_and_every_list(e, 2),
        3 => prepare_save_size_logging_reports_the_size_with_or_without_the_form(e, 0),
        4 => prepare_save_size_logging_reports_the_size_with_or_without_the_form(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_write_stack_block() {
    Diff::new(entry!(
        0x004b_e6f0,
        inventory_stacks::write_stack_block(Ptr<ItemChange>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_the_block_the_ids_and_patches_the_counts(e, 0),
        1 => prepare_save_writes_the_block_the_ids_and_patches_the_counts(e, 1),
        2 => prepare_save_logging_reports_the_bytes_written(e, 0),
        3 => prepare_save_logging_reports_the_bytes_written(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_load_stack_buffer() {
    Diff::new(entry!(
        0x004b_ee00,
        inventory_stacks::load_stack_buffer(Ptr<ItemChange>, u32)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_game_buffer_replaces_the_lists(e, 0),
        1 => prepare_load_game_buffer_replaces_the_lists(e, 1),
        2 => prepare_load_game_buffer_replaces_the_lists(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_inventory_changes() {
    Diff::new(entry!(
        0x004b_efb0,
        inventory_stacks::inventory_changes_inventory_changes(
            Ptr<InventoryChanges>,
            Ptr,
        ) -> Ptr<InventoryChanges>
    ))
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_makes_the_list_and_the_scratch_reference_once(e, 0),
        1 => prepare_constructor_makes_the_list_and_the_scratch_reference_once(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_destroy_inventory() {
    Diff::new(entry!(
        0x004b_f150,
        inventory_stacks::destroy_inventory(Ptr<InventoryChanges>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_destructor_body_deletes_every_change_and_the_list(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_remove_hot_key_item() {
    Diff::new(entry!(
        0x004b_f330,
        inventory_stacks::inventory_changes_remove_hot_key_item(
            Ptr<InventoryChanges>,
            Ptr<ItemChange>,
            i32,
        )
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_hot_key_item_unhooks_the_keys_and_drops_emptied_lists(e, 0),
        1 => prepare_remove_hot_key_item_unhooks_the_keys_and_drops_emptied_lists(e, 1),
        2 => prepare_remove_hot_key_item_unhooks_the_keys_and_drops_emptied_lists(e, 2),
        3 => prepare_remove_hot_key_item_deletes_an_entry_left_empty_with_no_items(e, 0),
        4 => prepare_remove_hot_key_item_deletes_an_entry_left_empty_with_no_items(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_set_hot_key_item() {
    Diff::new(entry!(
        0x004b_f800,
        inventory_stacks::inventory_changes_set_hot_key_item(
            Ptr<InventoryChanges>,
            Ptr<ItemChange>,
            u32,
            i32,
        )
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_hot_key_item_ignores_bad_arguments(e, 0),
        1 => prepare_set_hot_key_item_ignores_bad_arguments(e, 1),
        2 => prepare_set_hot_key_item_ignores_bad_arguments(e, 2),
        3 => prepare_set_hot_key_item_uses_the_default_list_or_the_given_one(e, 0),
        4 => prepare_set_hot_key_item_uses_the_default_list_or_the_given_one(e, 1),
        5 => prepare_set_hot_key_item_makes_a_list_for_the_items_outside_lists(e, 0),
        6 => prepare_set_hot_key_item_makes_a_list_for_the_items_outside_lists(e, 1),
        7 => prepare_set_hot_key_item_counts_a_new_list_from_the_entrys_number(e),
        8 => prepare_set_hot_key_item_adds_a_change_when_the_form_has_none(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x006a_7ad0])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_wearing_object() {
    Diff::new(entry!(
        0x004b_fda0,
        inventory_stacks::inventory_changes_wearing_object(Ptr<InventoryChanges>, u32, u8) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_wearing_object_finds_the_worn_list_or_wears_an_unwearable_one(e, 0),
        1 => prepare_wearing_object_finds_the_worn_list_or_wears_an_unwearable_one(e, 1),
        2 => prepare_wearing_object_finds_the_worn_list_or_wears_an_unwearable_one(e, 2),
        3 => prepare_wearing_object_finds_the_worn_list_or_wears_an_unwearable_one(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_remove_all_objects_worn() {
    Diff::new(entry!(
        0x004b_fe50,
        inventory_stacks::inventory_changes_remove_all_objects_worn(
            Ptr<InventoryChanges>,
            u32,
            u32,
        )
    ))
    .goes_by_address(&[0x004c_0cf0])
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_all_objects_worn_removes_each_worn_change_until_it_stays(e, 0),
        1 => prepare_remove_all_objects_worn_removes_each_worn_change_until_it_stays(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_find_form_type() {
    Diff::new(entry!(
        0x004c_6ba0,
        inventory_stacks::find_form_type(Ptr<InventoryChanges>, u32, u32) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_form_type_search_matches_the_form_type_byte(e, 0),
        1 => prepare_form_type_search_matches_the_form_type_byte(e, 1),
        2 => prepare_form_type_search_matches_the_form_type_byte(e, 2),
        3 => prepare_form_type_search_matches_the_form_type_byte(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_remove_form_type() {
    Diff::new(entry!(
        0x004c_6d40,
        inventory_stacks::remove_form_type(Ptr<InventoryChanges>, u32, u8, i32)
    ))
    .goes_by_address(&[0x004c_37d0])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removing_a_form_type_takes_it_from_the_entry(e, 0),
        1 => prepare_removing_a_form_type_takes_it_from_the_entry(e, 1),
        2 => prepare_removing_a_form_type_takes_it_from_the_entry(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_drop_item_into_world() {
    Diff::new(entry!(
        0x004c_6dd0,
        inventory_stacks::inventory_changes_drop_item_into_world(
            Ptr<InventoryChanges>,
            u32,
            u32,
            i32,
            u32,
            u32,
            u32,
        ) -> u32
    ))
    .goes_by_address(&[0x0046_98a0])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_dropping_into_the_world_builds_the_position_and_places_the_object(e, 0),
        1 => prepare_dropping_into_the_world_builds_the_position_and_places_the_object(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_9540])
    .run()
    .assert_same();
}

#[test]
fn inventory_loaded_ammunition() {
    Diff::new(entry!(
        0x004c_7300,
        inventory_stacks::loaded_ammunition(Ptr<InventoryChanges>, u32, u32) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004c_8f30])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_loaded_ammunition_comes_from_the_actors_ammo_list_or_single_ammo(e, 0),
        1 => prepare_loaded_ammunition_comes_from_the_actors_ammo_list_or_single_ammo(e, 1),
        2 => prepare_loaded_ammunition_comes_from_the_actors_ammo_list_or_single_ammo(e, 2),
        3 => prepare_loaded_ammunition_comes_from_the_actors_ammo_list_or_single_ammo(e, 3),
        4 => prepare_loaded_ammunition_comes_from_the_actors_ammo_list_or_single_ammo(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_worn_item_at_slot() {
    Diff::new(entry!(
        0x004c_8c10,
        inventory_stacks::worn_item_at_slot(Ptr<InventoryChanges>, i32, u8) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_worn_item_of_a_slot_is_a_new_change_with_the_worn_list(e, 0),
        1 => prepare_worn_item_of_a_slot_is_a_new_change_with_the_worn_list(e, 1),
        2 => prepare_worn_item_of_a_slot_is_a_new_change_with_the_worn_list(e, 2),
        3 => prepare_worn_item_of_a_slot_is_a_new_change_with_the_worn_list(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0041_8750])
    .run()
    .assert_same();
}

#[test]
fn inventory_clear_fast_iterator() {
    Diff::new(entry!(
        0x004c_a1a0,
        inventory_stacks::clear_fast_iterator(u32)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_iterator_body_clears_and_frees_its_list(e, 0),
        1 => prepare_iterator_body_clears_and_frees_its_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_get_best_food() {
    Diff::new(entry!(
        0x004c_afe0,
        inventory_stacks::inventory_changes_get_best_food(Ptr<InventoryChanges>) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_best_food_is_the_first_food_of_the_container_then_of_the_changes(e, 0),
        1 => prepare_best_food_is_the_first_food_of_the_container_then_of_the_changes(e, 1),
        2 => prepare_best_food_is_the_first_food_of_the_container_then_of_the_changes(e, 2),
        3 => prepare_best_food_is_the_first_food_of_the_container_then_of_the_changes(e, 3),
        4 => prepare_best_food_is_the_first_food_of_the_container_then_of_the_changes(e, 4),
        5 => prepare_best_food_keeps_the_last_alchemy_items_answer_for_a_later_ingredient(e),
        6 => prepare_best_food_changes_pass_also_sees_the_first_passes_alchemy_item(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_get_gold_amount() {
    Diff::new(entry!(
        0x004c_b320,
        inventory_stacks::inventory_changes_get_gold_amount(Ptr<InventoryChanges>) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_gold_amount_adds_the_container_and_the_changes(e, 0),
        1 => prepare_gold_amount_adds_the_container_and_the_changes(e, 1),
        2 => prepare_gold_amount_adds_the_container_and_the_changes(e, 2),
        3 => prepare_gold_amount_adds_the_container_and_the_changes(e, 3),
        4 => prepare_gold_amount_adds_the_container_and_the_changes(e, 4),
        5 => prepare_gold_amount_adds_the_container_and_the_changes(e, 5),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_remove_stolen_items() {
    Diff::new(entry!(
        0x004c_b5f0,
        inventory_stacks::inventory_changes_remove_stolen_items(
            Ptr<InventoryChanges>,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(&[0x004c_37d0])
    .goes_by_address(INVENTORY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_stolen_items_are_taken_back_with_the_list_that_has_another_owner(e))
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}

#[test]
fn inventory_leveled_item_form() {
    Diff::new(entry!(
        0x004c_ba70,
        inventory_stacks::leveled_item_form(Ptr<InventoryChanges>, u32) -> u32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_leveled_item_form_is_found_by_its_position_among_the_leveled_items(e, 0),
        1 => prepare_leveled_item_form_is_found_by_its_position_among_the_leveled_items(e, 1),
        2 => prepare_leveled_item_form_is_found_by_its_position_among_the_leveled_items(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_duplicate_all_items() {
    Diff::new(entry!(
        0x004c_d9c0,
        inventory_stacks::inventory_changes_duplicate_all_items(Ptr<InventoryChanges>, u32, u32)
    ))
    .goes_by_address(&[0x004c_3380, 0x0046_03b0, 0x0046_5110])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_duplicating_all_items_gives_the_other_inventory_copies(e, 0),
        1 => prepare_duplicating_all_items_gives_the_other_inventory_copies(e, 1),
        2 => prepare_duplicating_all_items_gives_the_other_inventory_copies(e, 2),
        3 => prepare_duplicating_a_scripted_item_clones_its_form_without_the_script(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005a_e380, 0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_lookup_by_form_id() {
    Diff::new(entry!(
        0x004c_fe20,
        inventory_stacks::lookup_by_form_id(Ptr<InventoryChanges>, u32) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 0),
        1 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 1),
        2 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 2),
        3 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 3),
        4 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 4),
        5 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 5),
        6 => prepare_form_id_query_looks_at_the_container_and_the_references_of_the_lists(e, 6),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_find_script_on_form() {
    Diff::new(entry!(
        0x004d_0360,
        inventory_stacks::find_script_on_form(Ptr<InventoryChanges>) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_script_query_finds_a_form_whose_virtual_says_so(e, 0),
        1 => prepare_script_query_finds_a_form_whose_virtual_says_so(e, 1),
        2 => prepare_script_query_finds_a_form_whose_virtual_says_so(e, 2),
        3 => prepare_script_query_finds_a_form_whose_virtual_says_so(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_find_scripted_item() {
    Diff::new(entry!(
        0x004d_0490,
        inventory_stacks::find_scripted_item(Ptr<InventoryChanges>) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_scripted_item_query_looks_at_each_form_once(e, 0),
        1 => prepare_scripted_item_query_looks_at_each_form_once(e, 1),
        2 => prepare_scripted_item_query_looks_at_each_form_once(e, 2),
        3 => prepare_scripted_item_query_looks_at_each_form_once(e, 3),
        4 => prepare_scripted_item_query_looks_at_each_form_once(e, 4),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_get_inventory_item() {
    Diff::new(entry!(
        0x004d_0650,
        inventory_stacks::inventory_changes_get_inventory_item(
            Ptr<InventoryChanges>,
            u32,
            u32,
        ) -> u32
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inventory_item_without_an_entry_comes_from_the_container(e, 0),
        1 => prepare_inventory_item_without_an_entry_comes_from_the_container(e, 1),
        2 => prepare_inventory_item_with_an_entry_adds_the_container_count_and_copies_lists(e, 0),
        3 => prepare_inventory_item_with_an_entry_adds_the_container_count_and_copies_lists(e, 1),
        4 => prepare_inventory_item_with_an_entry_adds_the_container_count_and_copies_lists(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005a_e380, 0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_sum_inventory_value() {
    Diff::new(entry!(
        0x004d_0f40,
        inventory_stacks::sum_inventory_value(Ptr<InventoryChanges>, u8, u8) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inventory_value_sums_container_and_changes_with_the_filters(e, 0),
        1 => prepare_inventory_value_sums_container_and_changes_with_the_filters(e, 1),
        2 => prepare_inventory_value_sums_container_and_changes_with_the_filters(e, 2),
        3 => prepare_inventory_value_sums_container_and_changes_with_the_filters(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_find_leveled_position() {
    Diff::new(entry!(
        0x004d_1380,
        inventory_stacks::find_leveled_position(Ptr<InventoryChanges>, i32) -> bool
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_leveled_position_search_looks_at_every_extra_list(e, 0),
        1 => prepare_leveled_position_search_looks_at_every_extra_list(e, 1),
        2 => prepare_leveled_position_search_looks_at_every_extra_list(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_collect_leveled_objects() {
    Diff::new(entry!(
        0x004d_1440,
        inventory_stacks::collect_leveled_objects(Ptr<InventoryChanges>)
    ))
    .goes_by_address(&[0x0048_2770])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_leveled_items_of_the_container_are_expanded_once(e))
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_convert_container_objects() {
    Diff::new(entry!(
        0x004d_1610,
        inventory_stacks::convert_container_objects(Ptr<InventoryChanges>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x004c_3380])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_ffb0, 0x004b_fba0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_container_objects_become_entries_with_their_own_extra_list(e))
    .goes_by_address(&[0x0048_72e0])
    .ignore_calls(&[0x0040_eb10])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_collect_leveled_extras() {
    Diff::new(entry!(
        0x004d_17a0,
        inventory_stacks::collect_leveled_extras(Ptr<InventoryChanges>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_leveled_extra_lists_are_taken_out_of_the_changes(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_collect_scripted_stacks() {
    Diff::new(entry!(
        0x004d_1960,
        inventory_stacks::collect_scripted_stacks(Ptr<InventoryChanges>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x004c_3380])
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_stacks_of_script_forms_get_their_scripts_run(e, 0),
        1 => prepare_stacks_of_script_forms_get_their_scripts_run(e, 1),
        2 => prepare_stacks_of_script_forms_get_their_scripts_run(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_changes_clear_all_change_items() {
    Diff::new(entry!(
        0x004d_3660,
        inventory_stacks::inventory_changes_clear_all_change_items(Ptr<InventoryChanges>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clearing_the_changes_deletes_lists_without_a_container_and_unlisted_ones(e),
        1 => prepare_clearing_keeps_a_list_the_references_own_changes_still_hold(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_inventory_save_size() {
    Diff::new(entry!(
        0x004d_3960,
        inventory_stacks::inventory_save_size(Ptr<InventoryChanges>) -> u16
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_size_adds_the_entries_and_logs_it_when_asked(e, 0),
        1 => prepare_save_size_adds_the_entries_and_logs_it_when_asked(e, 1),
        2 => prepare_save_size_adds_the_entries_and_logs_it_when_asked(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_save_entries() {
    Diff::new(entry!(
        0x004d_3ab0,
        inventory_stacks::save_entries(Ptr<InventoryChanges>)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_the_entries_in_a_length_prefixed_block_and_load_reads_them_back(e),
        1 => prepare_save_logs_the_bytes_and_a_wrong_load_tag_and_length(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_save_inventory_buffer() {
    Diff::new(entry!(
        0x004d_4090,
        inventory_stacks::save_inventory_buffer(Ptr<InventoryChanges>, u32)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_buffer_save_writes_a_counted_list_with_the_mode_words_switched(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_load_inventory_buffer() {
    Diff::new(entry!(
        0x004d_4160,
        inventory_stacks::load_inventory_buffer(Ptr<InventoryChanges>, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_buffer_load_reads_the_entries_and_adds_even_a_failed_one(e, 0),
        1 => prepare_buffer_load_reads_the_entries_and_adds_even_a_failed_one(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn inventory_after_buffer_load() {
    Diff::new(entry!(
        0x004d_42f0,
        inventory_stacks::after_buffer_load(Ptr<InventoryChanges>, u32)
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_buffer_after_load_step_runs_on_every_list(e))
    .run()
    .assert_same();
}

#[test]
fn inventory_visit_item_stacks() {
    Diff::new(entry!(
        0x004d_4530,
        inventory_stacks::visit_item_stacks(Ptr<InventoryChanges>, u32, u32, u32) -> i32
    ))
    .goes_by_address(INVENTORY_CALLS)
    .translation_calls_plainly(&[0x004b_fba0, 0x004b_ffb0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_each_item_stack_is_offered_to_the_callback(e, 0),
        1 => prepare_each_item_stack_is_offered_to_the_callback(e, 1),
        2 => prepare_each_item_stack_is_offered_to_the_callback(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_0db0])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn inventory_build_form_map() {
    Diff::new(entry!(
        0x004d_4e40,
        inventory_stacks::build_form_map(Ptr<NiTMap>, u32) -> Ptr<NiTMap>
    ))
    .goes_by_address(INVENTORY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_form_map_is_built_with_zeroed_buckets_and_torn_down(e))
    .run()
    .assert_same();
}
