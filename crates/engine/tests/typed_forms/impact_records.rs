use engine_core::abi::{Arg, RetVal};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::{NiPoint3, NiTMap};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_core::{layout, x87::x87_load32};
use engine_typed::forms::impact_records;
use impact_records::TESWeather;
use impact_records::{
    BGSDestructibleObjectForm, DestructibleObjectData, DestructibleObjectStage, ObjWeap,
    TesObjectWeap,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR_GET_BIPED_SLOT: u32 = 0x1ec;
const ACTOR_GET_HEIGHT: u32 = 0x0088_53a0;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_VALUE_GET_BY_INDEX: u32 = 0x0066_ef50;
const ACTOR_VALUE_GET_INT_BY_INDEX: u32 = 0x0066_ef20;
const ACTOR_WORD_40: u32 = 0x008d_6f30;
const ADD_CHUNK_ARRAY: u32 = 0x0048_56f0;
const ADD_CHUNK_ARRAY_OV2: u32 = 0x0048_5710;
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
const ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
const ADD_WORD_CHUNK: u32 = 0x0048_5910;
const ALLOCATE: u32 = 0x0040_1000;
const AMMO_FORM_INIT_ITEM: u32 = 0x00474bc0;
const AMMO_FORM_SAVE: u32 = 0x0047_4af0;
const AMMO_GET_VALUE_FROM_OBJECT: u32 = 0x004f_d3c0;
const ANIMATIONS_FIND_GROUP: u32 = 0x0049_5740;
const ANIMATIONS_GET_SEQUENCE: u32 = 0x0049_6500;
const ANIM_GROUP_ACTION_TIME: u32 = 0x005f_3780;
const ANIM_GROUP_ID: u32 = 0x005f_2440;
const ANIM_GROUP_LOOKUP: u32 = 0x005f_2370;
const ARROW_NAME: u32 = 0x0102_031c;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const ATTRIBUTES: u32 = 0x004f_adc0;
const BIPED_MODEL_LIST_INIT_ITEM: u32 = 0x00474da0;
const BIPED_MODEL_LIST_SAVE: u32 = 0x0047_4d60;
const BODY_OF_OBJECT: u32 = 0x004a_e750;
const BODY_VALUE: u32 = 0x004b_4ea0;
const BOUND_RADIUS: u32 = 0x0084_d030;
const CASING_RANGE: u32 = 0x0101_e704;
const CAST_CLASS: u32 = 0x011f_a010;
const CHECKED_CAST: u32 = 0x0043_b300;
const CHILD_AT: u32 = 0x0043_b4a0;
const CHILD_COUNT: u32 = 0x0043_b480;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_BNAM: u32 = 0x4d41_4e42;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_DEST: u32 = 0x5453_4544;
const CHUNK_DMDL: u32 = 0x4c44_4d44;
const CHUNK_DMDS: u32 = 0x5344_4d44;
const CHUNK_DMDT: u32 = 0x5444_4d44;
const CHUNK_DSTD: u32 = 0x4454_5344;
const CHUNK_DSTF: u32 = 0x4654_5344;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_IAD_0: u32 = 0x4441_4900;
const CHUNK_IMPF: u32 = 0x4650_4d49;
const CHUNK_IMPS: u32 = 0x5350_4d49;
const CHUNK_INAM: u32 = 0x4d41_4e49;
const CHUNK_LNAM: u32 = 0x4d41_4e4c;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_SIZE: u32 = 0x0040_1660;
const CLAMP_INT: u32 = 0x0064_7ba0;
const CLAMP_UINT: u32 = 0x0064_7bd0;
const CLOSE_FORM: u32 = 0x0048_5680;
const COLLISION_OBJECT_OWNER: u32 = 0x006f_a820;
const COLOUR_CONSTRUCT: u32 = 0x0041_4430;
const COMBAT_STYLE_DODGE_FATIGUE_BASE: u32 = 0x0048_ee50;
const COMBAT_STYLE_DODGE_FATIGUE_MULT: u32 = 0x006d_2c40;
const COMBAT_STYLE_DODGE_NO_ATTACK_MULT: u32 = 0x009a_1260;
const COMBAT_STYLE_DODGE_SPEED_BASE: u32 = 0x0099_e040;
const COMBAT_STYLE_DODGE_SPEED_MULT: u32 = 0x006d_6d90;
const COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
const CONDITION_CURVE_SCALE_DOUBLE: u32 = 0x0105_1680;
const COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
const COPY_FACE_COORD: u32 = 0x0065_29a0;
const CREATE_EXPLOSION: u32 = 0x009a_c9c0;
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const CRITICAL_DATA_ENDIAN: u32 = 0x0053_5aa0;
const CRT_ARC_TANGENT: u32 = 0x00ec_9010;
const CRT_FMOD: u32 = 0x00ec_9130;
const CRT_MEMCPY_S: u32 = 0x00ec_7c66;
const CRT_MEMSET: u32 = 0x00ec_61c0;
const CURRENT_LANGUAGE_WORKER: u32 = 0x00a2_2cb0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEBRIS_CONSTRUCT: u32 = 0x0068_2c40;
const DEBRIS_FINISH: u32 = 0x007e_6580;
const DEBUG_OFFSET: u32 = 0x0101_7b78;
const DEFAULT_A0: u32 = 0x0101_712c;
const DEFAULT_A4: u32 = 0x0101_7718;
const DEFAULT_DIRECTION: u32 = 0x011a_946c;
const DEFAULT_FACE_COORD: u32 = 0x0065_21e0;
const DEGREES_TO_RADIANS_DOUBLE: u32 = 0x0102_3128;
const DESTRUCTIBLE_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const DESTRUCTIBLE_FORM_INIT_ITEM: u32 = 0x00478be0;
const DESTRUCTIBLE_FORM_SAVE: u32 = 0x0047_7f20;
const DESTRUCTIBLE_LOG_MESSAGE: u32 = 0x005b_5e40;
const DESTRUCTIBLE_ONE: u32 = 0x0101_2070;
const DESTRUCTIBLE_OPERATOR_DELETE: u32 = 0x0040_1030;
const DESTRUCTIBLE_OPERATOR_NEW: u32 = 0x0040_1000;
const DYNAMIC_CAST: u32 = 0x0065_3270;
const EDITOR_MARKER_NAME: u32 = 0x0102_030c;
const EFFECT_DATA_CONSTRUCT: u32 = 0x00b6_68b0;
const EGT_PATH: u32 = 0x0065_37d0;
const EMBEDDED_WEAPON_NODE: u32 = 0x35C;
const ENCHANTABLE_FORM_INIT_ITEM: u32 = 0x00483210;
const ENCHANTABLE_FORM_SAVE: u32 = 0x0047_bd70;
const EQUIPMENT_ADD_CHUNK_ARRAY: u32 = 0x0048_56f0;
const EQUIPMENT_ADD_CHUNK_DATA: u32 = 0x0048_5990;
const EQUIPMENT_ADD_CHUNK_WORD: u32 = 0x0048_5910;
const EQUIPMENT_FULL_NAME_SAVE: u32 = 0x0048_7010;
const EQUIPMENT_GET_FORM_ID: u32 = 0x0084e3a0;
const EQUIPMENT_LOG_MESSAGE: u32 = 0x005b5e40;
const EQUIPMENT_LOOKUP_FORM: u32 = 0x004839c0;
const EQUIPMENT_MODEL_SAVE: u32 = 0x0048_91d0;
const EQUIPMENT_MODEL_SAVE_FLAGS: u32 = 0x0048_9240;
const EQUIPMENT_OPERATOR_NEW: u32 = 0x00aa_13e0;
const EQUIPMENT_RANDOM_FLOAT: u32 = 0x0047_6b70;
const EQUIPMENT_REFERENCE_POSITION: u32 = 0x0043_6aa0;
const EQUIPMENT_RT_DYNAMIC_CAST: u32 = 0x00ec43fb;
const EQUIPMENT_STRING_LENGTH: u32 = 0x0040_48e0;
const EQUIPMENT_TEXTURE_SAVE: u32 = 0x0048_e370;
const EQUIPMENT_VECTOR_CONSTRUCT: u32 = 0x0041_6870;
const EQUIPMENT_ZERO: u32 = 0x0101_2060;
const EQUIP_TYPE_SAVE: u32 = 0x0047_9350;
const EXTRA_DATA_NAME: u32 = 0x0044_8a80;
const EXTRA_DATA_TEST: u32 = 0x0044_8a60;
const EYE_LIST: u32 = 0x0050_3650;
const FACE_CALLEES: [u32; 22] = [
    0x0060_3ad0,
    COPY_FACE_COORD,
    0x0096_a610,
    HOLDER_INIT,
    0x0060_44e0,
    0x0060_ba10,
    HOLDER_RELEASE,
    APPEND_FACE_DATA,
    0x0060_2170,
    0x0062_4700,
    0x0060_5d40,
    0x0061_3870,
    0x0061_3100,
    0x0060_3b50,
    0x0060_47a0,
    0x0041_69d0,
    0x0060_2150,
    0x0060_2130,
    0x0043_c490,
    0x0040_4dc0,
    PATH_TEXT,
    0x005f_dfa0,
];
const FACE_COORDS_DIFFER: u32 = 0x0065_2900;
const FADE_NODE_PREFIX: u32 = 0x0102_0300;
const FAKE_SLOT_10: u32 = 0x00a0_0010;
const FAKE_SLOT_100: u32 = 0x00a0_0100;
const FAKE_SLOT_14: u32 = 0x00a0_0014;
const FAKE_SLOT_148: u32 = 0x00a0_0148;
const FAKE_SLOT_188: u32 = 0x00a0_0188;
const FAKE_SLOT_224: u32 = 0x00a0_0224;
const FAKE_SLOT_4: u32 = 0x00a0_0004;
const FAKE_SLOT_8: u32 = 0x00a0_0008;
const FAKE_SLOT_C: u32 = 0x00a0_000c;
const FAKE_TABLE: u32 = 0x00b0_0000;
const FILE: u32 = 0x0e00_0000;
const FIND_NODE_BY_NAME: u32 = 0x004a_ae30;
const FIRST_ITEM: u32 = 0x0043_b230;
const FIVE_HUNDREDTHS_DOUBLE: u32 = 0x0103_c7c8;
const FIXED_STRINGS: [(u32, u32); 54] = [
    (0x011c_61a4, 0x0101_e460), // pBip01
    (0x011c_61a8, 0x0102_05ac), // pBip
    (0x011c_61ac, 0x0101_f63c), // pBip01Head
    (0x011c_61b0, 0x0102_05a0), // pBip01Neck
    (0x011c_61b4, 0x0102_0594), // pBip01Spine
    (0x011c_61b8, 0x0102_0584), // pBip01Spine1
    (0x011c_61bc, 0x0102_0578), // pMagicNode
    (0x011c_61c0, 0x0102_0564), // pSpecialIdle_Cast
    (0x011c_61c4, 0x0102_054c), // pSpecialIdle_AreaEffect
    (0x011c_61c8, 0x0102_0540), // pAttachSound
    (0x011c_61cc, 0x0102_0530), // pSoundMarker
    (0x011c_61d0, 0x0102_051c), // pSkinnedDecalNode
    (0x011c_61d4, 0x0101_e484), // pDecalNode
    (0x011c_61d8, 0x0102_050c), // pModelSwapNode
    (0x011c_61dc, 0x0101_1f30), // pOpenString
    (0x011c_61e0, 0x0101_abac), // pCloseString
    (0x011c_61e4, 0x0102_0504), // pDVPG
    (0x011c_61e8, 0x0102_0500), // pPrn
    (0x011c_61ec, 0x0101_3be8), // pWeapon
    (0x011c_61f0, 0x0102_030c), // pEditorMarker
    (0x011c_61f4, 0x0102_04f0), // pEditorMarker0
    (0x011c_61f8, 0x0102_04e0), // pEditorMarker1
    (0x011c_61fc, 0x0102_04d0), // pEditorMarker2
    (0x011c_6200, 0x0102_04c4), // pArrowQuiver
    (0x011c_6204, 0x0102_04b4), // pMarkerSource
    (0x011c_6208, 0x0102_04a4), // pMarkerTarget
    (0x011c_620c, 0x0102_0498), // pAttachLight
    (0x011c_6210, 0x0102_0490), // pSkin
    (0x011c_6214, 0x0102_0484), // pFaceGenEars
    (0x011c_6218, 0x0102_047c), // pUnequip
    (0x011c_621c, 0x0102_0470), // pLaserSightsName
    (0x011c_6220, 0x0102_0464), // pAimSightsName
    (0x011c_6224, 0x0102_045c), // pGrass
    (0x011c_6228, 0x0101_e47c), // pDecal
    (0x011c_622c, 0x0102_044c), // pPermanentDecal
    (0x011c_6230, 0x0102_0440), // pGrabLeft
    (0x011c_6234, 0x0102_0434), // pGrabRight
    (0x011c_6238, 0x0102_042c), // pArrow0
    (0x011c_623c, 0x0102_0420), // pArrowBone
    (0x011c_6240, 0x0102_0408), // pRaceHeadBiped
    (0x011c_6244, 0x0102_03f0), // pRaceHeadSkinned
    (0x011c_6248, 0x0102_03e4), // pHeadAnims
    (0x011c_624c, 0x0102_03d8), // pEntryPoint
    (0x011c_6250, 0x0102_03c4), // pBip01LUpperArm
    (0x011c_6254, 0x0102_03b4), // pBip01LForearm
    (0x011c_6258, 0x0102_03a0), // pBip01RUpperArm
    (0x011c_625c, 0x0102_0394), // pBip01Yaw
    (0x011c_6260, 0x0102_0388), // pBip01Pitch
    (0x011c_6264, 0x0102_0378), // pBip01Looking
    (0x011c_6268, 0x0102_0370), // pTalking
    (0x011c_626c, 0x0102_0364), // pCamera1st
    (0x011c_6270, 0x0102_0358), // pCamera3rd
    (0x011c_6274, 0x0102_0330), // pHeadMeshExp
    (0x011c_6278, 0x0102_0324), // pPinnedLimb
];
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_COPY: u32 = 0x0048_af40;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIXED_STRING_SPINE: u32 = 0x011c_61b4;
const FIXED_STRING_SPINE1: u32 = 0x011c_61b8;
const FLOATS_NEAR: u32 = 0x0040_eb10;
const FLOAT_60: u32 = 0x0060_4210;
const FLOAT_68: u32 = 0x0060_42d0;
const FLOAT_ABSOLUTE_VALUE: u32 = 0x0040_8820;
const FLOAT_MAX: u32 = 0x0101_6970;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const MARKER_VALUE: u32 = 0x0053_7bd0;
const FOG_FAR_DEFAULT: u32 = 0x0103_17c8;
const FOG_POWER_DEFAULT: u32 = 0x0103_17c4;
const FOLDED_GETTER: u32 = 0x0066_29f0;
const FORMAT: u32 = 0x0040_6d00;
const FORMULA_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FORMULA_FLOAT_MAX: u32 = 0x0040_4010;
const FORM_ADD_COMPILE_INDEX: u32 = 0x00485d50;
const FORM_CLOSE_FORM: u32 = 0x0048_5680;
const FORM_FLAG_8_SET: u32 = 0x0040_13e0;
const FORM_FLAG_8_TEST: u32 = 0x004013e0;
const FORM_GET_FILE: u32 = 0x00484e60;
const FORM_GET_OBJECT_TYPE_NAME_SLOT: u32 = 0x130;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_NAME_BY_INDEX: u32 = 0x0118_a2d8;
const FORM_NAME_BY_TYPE: u32 = 0x0118_7004;
const FORM_SAVE_DATA: u32 = 0x0048_5e00;
const FORM_SET_FLAG_8: u32 = 0x00484ab0;
const FORM_SLOT_NAME: u32 = 0x0f00_0205;
const FORM_START_FORM: u32 = 0x0048_55a0;
const FORM_TYPE_BYTE: u32 = 0x0040_1170;
const FORTY_EIGHT_DOUBLE: u32 = 0x0103_57a0;
const FREE: u32 = 0x0040_1030;
const FULL_TURN: u32 = 0x0101_ff48;
const FULL_TURN_FLOAT: u32 = 0x0101_ff50;
const FIRE_RATE_FACTOR: u32 = 0x004e_4620;
const EQUIPMENT_CLASS: u32 = 0x0052_2c80;
const RATING_FACTOR: u32 = 0x0064_79e0;
const COMBAT_RATING_MODIFIER: u32 = 0x006b_05d0;
const ATTACK_RATE_FACTOR: u32 = 0x0082_1640;
const ACTOR_RATING_VALUE: u32 = 0x008a_7f80;
const CHARACTER_VALUE: u32 = 0x008d_1eb0;
const GEOMETRY_DATA: u32 = 0x0054_95f0;
const GET_BASE_FORM: u32 = 0x007a_f430;
const GET_BHK_COLLISION_OBJECT: u32 = 0x0043_b610;
const GET_CHILD_AT: u32 = 0x0043_b4a0;
const GET_CHILD_COUNT: u32 = 0x0043_b480;
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const GET_COMPONENT_DATA: u32 = 0x0072_6070;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const GET_CRITICAL_EFFECT: u32 = 0x0051f4d0;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const GET_EXTRA_LIST: u32 = 0x005d_43c0;
const GET_FILE: u32 = 0x0048_4e60;
const GET_FORM_ID: u32 = 0x0084_e3a0;
const GET_FORM_TYPE: u32 = 0x0040_1170;
const GET_INTEGER_SETTING_VALUE: u32 = 0x0043_d4d0;
const GET_MODIFIER: u32 = 0x0058_22a0;
const GET_OBJECT_HEALTH: u32 = 0x0041_b6b0;
const GET_PROJECTILE: u32 = 0x00525a90;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const GET_REFERENCE_WORD: u32 = 0x008d_6f30;
const GET_SCALE: u32 = 0x0056_7400;
const GET_SCOPE_EFFECT: u32 = 0x0051f550;
const GET_SETTING_VALUE: u32 = 0x0040_3e20;
const GET_SEX: u32 = 0x005f_0cc0;
const GET_SHELL_CASING_MODEL: u32 = 0x0046_00d0;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const GET_TES_FORM: u32 = 0x0047_2660;
const GET_TRANSFORM: u32 = 0x0046_1130;
const GET_TRANSLATION: u32 = 0x0045_bb80;
const GET_VATS_SPECIAL_EFFECT: u32 = 0x0051f510;
const GET_WEAPON_TYPE: u32 = 0x00446390;
const GET_WORLD_BOUND: u32 = 0x0043_d450;
const GF_ASKED: u32 = 0x0535_0000;
const GRAPH_TABLE: u32 = 0x0300_4000;
const HAIR_LIST: u32 = 0x0045_bb80;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_TURN: u32 = 0x0101_ff40;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const HELD: u32 = 0x0055_9450;
const HOLDER_INIT: u32 = 0x0063_3c90;
const HOLDER_RELEASE: u32 = 0x0045_cec0;
const HUNDRED: u32 = 0x0101_7a40;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const HUNDRED_FLOAT: u32 = 0x0101_6410;
const IMAGE_SPACE_PARAMETERS_ENDIAN: u32 = 0x00b8_ad00;
const INVERSE_SQRT_TABLE: u32 = 0x011f_4aa8;
const IN_KIND_RANGE: u32 = 0x004a_2c20;
const IS_OF_CLASS: u32 = 0x0043_b300;
const SECOND_EXCLUDED_CLASS: u32 = 0x011f_9140;
const FIRST_EXCLUDED_CLASS: u32 = 0x0126_817c;
const IS_SWAPPED_BYTE_ORDER: u32 = 0x0040_1500;
const IS_SWAPPED_BYTE_ORDER_FILE: u32 = 0x0040_1680;
const ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_d8d0;
const ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2: u32 = 0x004b_da70;
const JAM_SETTING_TABLE: u32 = 0x0119_b26c;
const LANGUAGE_NAMES: u32 = 0x0118_8f84;
const APPEND_FACE_DATA: u32 = 0x005a_e3d0;
const APPEND_RACE_ENTRY: u32 = 0x0090_5820;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_ITEM: u32 = 0x0068_15c0;
const LIST_REMOVE_ALL: u32 = 0x0047_0470;
const LOAD_FORM: u32 = 0x0048_5110;
const LOG: u32 = 0x005b_5e40;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const MAP_COUNT: u32 = 0x0084_e3a0;
const MAP_FIRST: u32 = 0x004b_9ba0;
const MAP_LOOKUP: u32 = 0x0085_3130;
const MAP_NEXT: u32 = 0x006b_7f20;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const MAP_SET_AT: u32 = 0x006f_9a80;
const MARKER_CONTROLLER: u32 = 0x011c_6324;
const MARKER_CONTROLLER_CLASS: u32 = 0x011f_36ac;
const MARKER_ROOT: u32 = 0x011c_6328;
const MARKER_WORD_A: u32 = 0x011c_61f0;
const MARKER_WORD_B: u32 = 0x011c_61f4;
const MARKER_WORD_C: u32 = 0x011c_61f8;
const MARKER_WORD_D: u32 = 0x011c_61fc;
const MARK_AS_CHANGED: u32 = 0x00a6_7090;
const MATRIX_GET_COLUMN: u32 = 0x0043_9f50;
const MATRIX_MULTIPLY_VECTOR: u32 = 0x004b_4500;
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;
const MEMCMP: u32 = 0x00ec_4835;
const MEMCPY: u32 = 0x0040_1460;
const MEMSET: u32 = 0x0040_3d30;
const MESSAGE_ICON_SAVE: u32 = 0x0047_a240;
const MINUS_ONE: u32 = 0x0101_2054;
const MIN_FLOAT: u32 = 0x0040_ebd0;
const MOBILE_GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const MODEL_GET_MODEL_SLOT: u32 = 0x14;
const MODEL_HAS_FILE: u32 = 0x0048_cee0;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_QUEUE: u32 = 0x0044_3d30;
const MODEL_NAME_LENGTH: u32 = 0x0048_cee0;
const MODEL_SAVE: u32 = 0x0048_91d0;
const MODEL_SLOT_COMPARE: u32 = 0x0f00_0204;
const MODEL_SLOT_COPY: u32 = 0x0f00_0203;
const MODEL_SLOT_DELETE: u32 = 0x0f00_0202;
const MODEL_SLOT_LOAD: u32 = 0x0f00_0201;
const MODEL_TEXTURE_SWAP_INIT_ITEM: u32 = 0x0048aa80;
const MODEL_TEXTURE_SWAP_SAVE: u32 = 0x0048_a520;
const NAME_HOLDER: u32 = 0x0041_3f40;
const NAME_LENGTH: u32 = 0x0047_4cb0;
const NAME_TEXT: u32 = 0x0043_b1b0;
const NEEDS_SWAP: u32 = 0x0040_1680;
const NEGATIVE_HALF_TURN: u32 = 0x0101_ff58;
const NEGATIVE_ONE: u32 = 0x0101_2054;
const NEGATIVE_ONE_DOUBLE: u32 = 0x0101_a6b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const NEXT_ITEM: u32 = 0x004a_8a90;
const NI_ARRAY_NEW: u32 = 0x00aa_1070;
const NI_LINES_CONSTRUCT: u32 = 0x00a7_46e0;
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
const NI_TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4410;
const NODE_CONTAINER: u32 = 0x0f00_0010;
const NODE_DATA: u32 = 0x0068_15c0;
const NODE_FOLLOWING: u32 = 0x0072_6070;
const NODE_HOLDER_CONSTRUCT: u32 = 0x0063_3c90;
const NODE_HOLDER_DESTROY: u32 = 0x0045_cec0;
const NODE_IS_END: u32 = 0x0082_56d0;
const NODE_NEXT: u32 = 0x0072_6070;
const NODE_WORLD_ROTATION: u32 = 0x0046_1130;
const NODE_WORLD_TRANSLATION: u32 = 0x0045_bb80;
const NOTIFY: u32 = 0x0045_34f0;
const NO_HEALTH: u32 = 0x0101_a6b0;
const NO_LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00b6_fc90;
const NO_MOD_MODEL_FORM_ID: u32 = 0x0017_35d4;
const NODE_FILTER: u32 = 0x011f_2250;
const ONE: u32 = 0x0101_2070;
const ONE_AND_A_HALF_DOUBLE: u32 = 0x0101_6ff0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_HUNDREDTH_DOUBLE: u32 = 0x0101_6408;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OWNER_NAME_FLAG: u32 = 0x100;
const PATH_TEXT: u32 = 0x0040_8da0;
const PICKUP_PUTDOWN_SOUNDS_INIT_ITEM: u32 = 0x0047b6a0;
const PICKUP_PUTDOWN_SOUNDS_SAVE: u32 = 0x0047_b560;
const PICK_BLOCKED_A: u32 = 0x0082_4060;
const PICK_BLOCKED_B: u32 = 0x0045_6610;
const PICK_OBJECTS: u32 = 0x00e9_8e20;
const PICK_SET_ROOT: u32 = 0x0070_5fc0;
const PI_DOUBLE: u32 = 0x0101_ff40;
const PLATFORM_NAMES: u32 = 0x0118_9038;
const PLATFORM_SWAP_ENABLED: u32 = 0x011d_8a84;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_BIPED_FLAG: u32 = 0x004e_af60;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const PLAYER_GET_ANIMATIONS: u32 = 0x0095_0a60;
const PLAYER_GET_CURRENT_3D: u32 = 0x0095_0be0;
const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
const POINT3_ADD: u32 = 0x0043_9e90;
const POINT3_ADD_ASSIGN: u32 = 0x0063_c8a0;
const POINT3_CONSTRUCT: u32 = 0x0041_6870;
const POINT3_EMPTY_CONSTRUCTOR: u32 = 0x0068_15c0;
const POINT3_LENGTH: u32 = 0x0045_7990;
const POINT3_SCALED: u32 = 0x004a_3760;
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const POINT3_UNITIZE: u32 = 0x004a_0c10;
const POINTER_GET: u32 = 0x0055_9450;
const POINTS_FIRST: u32 = 0x0049_ec60;
const POINTS_SECOND: u32 = 0x004a_8030;
const POINT_COUNT: u32 = 0x0045_6650;
const POINT_MAP_CONSTRUCT: u32 = 0x004b_9950;
const POINT_MAP_DESTRUCT: u32 = 0x004b_9cd0;
const POINT_MAP_FIND: u32 = 0x004b_9b20;
const POINT_MAP_FIRST: u32 = 0x004b_9ba0;
const POINT_MAP_NEXT: u32 = 0x004b_9bf0;
const POINT_MAP_SET_AT: u32 = 0x004b_9a20;
const POINT_NEAR_NODE: u32 = 0x004b_61d0;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const PRINT_ERROR: u32 = 0x005b_5e40;
const PROCESS_AMMO_ITEM_SLOT: u32 = 0x14c;
const PROCESS_GET_WEAPON_NODE_SLOT: u32 = 0x190;
const PROCESS_WEAPON_ITEM_SLOT: u32 = 0x148;
const QUARTER_FLOAT: u32 = 0x0101_622c;
const QUARTER_TURN: u32 = 0x0101_ff38;
const QUEUE_TEXTURE_SET: u32 = 0x0059_30e0;
const RACE_FACE_COORD: u32 = 0x005d_9fb0;
const RACE_LOOKUP_FORM: u32 = 0x0048_39c0;
const RACE_SLOTS: u32 = 0x0300_0000;
const RANDOM: u32 = 0x0048_7f50;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const RANGE_NODE_SET_CURRENT: u32 = 0x00c4_55a0;
const REFERENCE_GET_3D: u32 = 0x0f00_0001;
const REFERENCE_GET_3D_SLOT: u32 = 0x1d0;
const REFERENCE_GET_VALUE: u32 = 0x0f00_0006;
const REFERENCE_IS_ACTOR: u32 = 0x0f00_0002;
const REFERENCE_IS_ACTOR_SLOT: u32 = 0x100;
const REFERENCE_NOOP: u32 = 0x0f00_0005;
const REFERENCE_POSITION: u32 = 0x0f00_0004;
const REFERENCE_SLOT_144: u32 = 0x0f00_0008;
const REFERENCE_SLOT_224: u32 = 0x0f00_0003;
const REFERENCE_SLOT_338: u32 = 0x0f00_0007;
const REFERENCE_TEST_A: u32 = 0x0044_0da0;
const REFERENCE_TEST_B: u32 = 0x0044_0d80;
const RELOAD_JAM_SETTING_TABLE: u32 = 0x0119_b2bc;
const REPAIR_ITEM_LIST_INIT_ITEM: u32 = 0x0047b8e0;
const REPAIR_ITEM_LIST_SAVE: u32 = 0x0047_b8a0;
const ROUND_FLOAT: u32 = 0x0047_6b20;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAVE_SWAPS_ENDIAN: u32 = 0x0040_1500;
const SCABBARD_NAME: u32 = 0x0101_fa04;
const SCRIPTABLE_FORM_INIT_ITEM: u32 = 0x0048cd90;
const SCRIPTABLE_FORM_SAVE: u32 = 0x0048_cca0;
const SETTING_ARROW_GRAVITY_BASE: u32 = 0x011c_f044;
const SETTING_ARROW_GRAVITY_MULT: u32 = 0x011c_ec88;
const SETTING_ARROW_WEAK_GRAVITY: u32 = 0x011c_fdf0;
const SETTING_CRIPPLED_ARMS_1H_SPREAD_PENALTY: u32 = 0x011c_e60c;
const SETTING_CRIPPLED_ARMS_2H_SPREAD_PENALTY: u32 = 0x011c_ef38;
const SETTING_CRIPPLED_ARM_1H_SPREAD_PENALTY: u32 = 0x011c_f068;
const SETTING_CRIPPLED_ARM_2H_SPREAD_PENALTY: u32 = 0x011c_f008;
const SETTING_DAMAGE_ARM_CONDITION_BASE: u32 = 0x011c_fcb0;
const SETTING_DAMAGE_ARM_CONDITION_MULT: u32 = 0x011c_faec;
const SETTING_DAMAGE_SKILL_BASE: u32 = 0x011c_ece8;
const SETTING_DAMAGE_SKILL_MULT: u32 = 0x011c_f350;
const SETTING_DAMAGE_WEAPON_MULT: u32 = 0x011c_e2c0;
const SETTING_GET_FLOAT_POINTER: u32 = 0x00403e20;
const SETTING_GUN_SHELL_CAMERA_DISTANCE: u32 = 0x011c_f57c;
const SETTING_GUN_SHELL_DIRECTION_RANDOMIZE: u32 = 0x011c_f4b0;
const SETTING_GUN_SHELL_EJECT_SPEED: u32 = 0x011c_f498;
const SETTING_GUN_SHELL_LIFETIME: u32 = 0x011c_e7c0;
const SETTING_GUN_SHELL_ROTATE_RANDOMIZE: u32 = 0x011c_e0e4;
const SETTING_GUN_SHELL_ROTATE_SPEED: u32 = 0x011c_f1d4;
const SETTING_KNOCKDOWN_AGIL_BASE: u32 = 0x011c_e78c;
const SETTING_KNOCKDOWN_AGIL_MULT: u32 = 0x011c_e064;
const SETTING_KNOCKDOWN_BASE_HEALTH_THRESHOLD: u32 = 0x011c_f1a4;
const SETTING_KNOCKDOWN_CHANCE: u32 = 0x011c_e808;
const SETTING_KNOCKDOWN_CURRENT_HEALTH_THRESHOLD: u32 = 0x011c_ebc8;
const SETTING_KNOCKDOWN_DAMAGE_BASE: u32 = 0x011c_eecc;
const SETTING_KNOCKDOWN_DAMAGE_MULT: u32 = 0x011c_ecd0;
const SETTING_MIN_GUN_SPREAD_VALUE: u32 = 0x011c_eb8c;
const SETTING_POINTER: u32 = 0x0040_3e20;
const SETTING_RUNNING_SPREAD_PENALTY: u32 = 0x011c_e830;
const SETTING_STANDING_SPREAD_PENALTY: u32 = 0x011c_f648;
const SETTING_UNAIMED_SPREAD_PENALTY: u32 = 0x011c_edd0;
const SETTING_VALUE_POINTER: u32 = 0x00408d60;
const SETTING_WALKING_SPREAD_PENALTY: u32 = 0x011c_f654;
const SETTING_WEAP_STRENGTH_REQ_PENALTY: u32 = 0x011c_e534;
const SETTING_WOBBLE_TO_SKILL_CONVERSION: u32 = 0x011c_f7f8;
const SET_FLOAT_AT_0X10: u32 = 0x0062_1b20;
const SET_FORM_FLAG_8: u32 = 0x0048_4ab0;
const SET_OBJECT_HEALTH: u32 = 0x0041_b6e0;
const SET_REFERENCE_ID: u32 = 0x0057_bd60;
const SET_SCOPE_EFFECT: u32 = 0x0051f570;
const SET_SHADER_FLAG: u32 = 0x0044_1130;
const SET_STRING: u32 = 0x0048_9100;
const SET_TEXTURE_EFFECT_DATA: u32 = 0x00b6_75c0;
const SET_TEXTURE_NAME: u32 = 0x0048_9100;
const SET_VATS_SPECIAL_EFFECT: u32 = 0x0051f530;
const SINE_COSINE: u32 = 0x0041_69a0;
const SINGULAR_DETERMINANT: u32 = 0x0101_7cf8;
const SMART_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const SMART_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const SMART_POINTER_GET: u32 = 0x0055_9450;
const SMART_POINTER_RELEASE: u32 = 0x0045_cec0;
const SNAP_TOLERANCE: u32 = 0x0101_7d00;
const SOUND_RECORD_CTOR: u32 = 0x004b_0680;
const SPAWN_DEBRIS: u32 = 0x004f_a6f0;
const SPLIT_BEAM_MULT_DOUBLE: u32 = 0x0105_1678;
const SQUARE_ROOT_OF_TWO: u32 = 0x0101_ff98;
const START_FORM: u32 = 0x0048_55a0;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const STRING_COMPARE_NO_CASE: u32 = 0x00ec_7ec0;
const STRING_COMPARE_SECOND: u32 = 0x0040_8b20;
const STRING_CONCAT: u32 = 0x0040_6d50;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_C_STR: u32 = 0x0055_9450;
const STRING_FREE: u32 = 0x0040_37d0;
const STRING_INIT: u32 = 0x0040_37b0;
const STRING_LENGTH: u32 = 0x0044_a670;
const STRING_TEXT: u32 = 0x0040_8d60;
const SWAPS_BYTE_ORDER: u32 = 0x0040_1500;
const SWAP_ON_SAVE: u32 = 0x0040_1500;
const SWAP_RECORD: u32 = 0x005a_6b10;
const SWAP_SOUND: u32 = 0x0046_2230;
const SWAP_WORD: u32 = 0x0040_1080;
const SWAP_WORD_IN_PLACE: u32 = 0x0040_1080;
const TEN_DOUBLE: u32 = 0x0102_0758;
const TEN_THOUSAND_DOUBLE: u32 = 0x0102_f078;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURE_SAVE: u32 = 0x0048_e370;
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
const THREE_DOUBLE: u32 = 0x0102_1928;
const THREE_QUARTERS_DOUBLE: u32 = 0x0101_de30;
const THREE_QUARTER_TURN: u32 = 0x0101_ff34;
const TINT_ALPHA: u32 = 0x0101_6248;
const TRANSFORM_CONSTRUCT: u32 = 0x0047_6a80;
const TRANSFORM_INVERT_NON_UNIFORM: u32 = 0x004b_4880;
const TRANSFORM_POINTS: u32 = 0x004b_4a10;
const TRUNCATE_FLOAT: u32 = 0x0040_4090;
const TWO: u32 = 0x0101_62c0;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_POW_32: u32 = 0x0101_a6b8;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const VATS_SPECIAL_ENDIAN: u32 = 0x0067_ff10;
const VECTOR_ADD_ASSIGN: u32 = 0x0063_c8a0;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const VECTOR_LENGTH: u32 = 0x0045_7990;
const VECTOR_SCALE_ASSIGN: u32 = 0x0043_9180;
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
const VOICE_TYPE: u32 = 0x0060_4780;
const VTABLE: u32 = 0x0200_0000;
const WEAPON_DAMAGE_FIGURE: u32 = 0x0064_5380;
const WEAPON_FLAG_20_TEST: u32 = 0x0046_e8c0;
const WEAPON_FLAG_4_TEST: u32 = 0x004a_d010;
const WEAPON_FLAG_TEST: u32 = 0x0052_4b40;
const WEAPON_GET_AMMO_OBJECT: u32 = 0x0052_5a90;
const WEAPON_GET_ATTACK_ANIM_GROUP: u32 = 0x0051_e2a0;
const WEAPON_GET_ATTACK_ANIM_GROUP_2: u32 = 0x0051_f5f0;
const WEAPON_GET_CLIP_ROUNDS: u32 = 0x004f_e160;
const WEAPON_GET_FIELD_19C: u32 = 0x0066_3b60;
const WEAPON_GET_FIELD_8D8160: u32 = 0x008d_8160;
const WEAPON_GET_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
const WEAPON_GET_NUM_PROJECTILES: u32 = 0x0052_5b20;
const WEAPON_GET_SKILL: u32 = 0x008d_85e0;
const WEAPON_GET_TYPE: u32 = 0x0044_6390;
const WEAPON_IS_GUN_TYPE: u32 = 0x004c_0c30;
const WEAPON_IS_THROWN_TYPE: u32 = 0x004c_0bf0;
const WEATHER_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const WEATHER_ALLOCATE: u32 = 0x0040_1000;
const WEATHER_CHUNK_CNAM: u32 = 0x4d41_4e43;
const WEATHER_CHUNK_DATA: u32 = 0x4154_4144;
const WEATHER_CHUNK_DNAM: u32 = 0x4d41_4e44;
const WEATHER_CHUNK_EDID: u32 = 0x4449_4445;
const WEATHER_CHUNK_ENAM: u32 = 0x4d41_4e45;
const WEATHER_CHUNK_FNAM: u32 = 0x4d41_4e46;
const WEATHER_CHUNK_HNAM: u32 = 0x4d41_4e48;
const WEATHER_CHUNK_MNAM: u32 = 0x4d41_4e4d;
const WEATHER_CHUNK_MODL: u32 = 0x4c44_4f4d;
const WEATHER_CHUNK_NAM0: u32 = 0x304d_414e;
const WEATHER_CHUNK_OBND: u32 = 0x444e_424f;
const WEATHER_CHUNK_ONAM: u32 = 0x4d41_4e4f;
const WEATHER_CHUNK_PNAM: u32 = 0x4d41_4e50;
const WEATHER_CHUNK_SIZE: u32 = 0x0040_1660;
const WEATHER_CHUNK_SNAM: u32 = 0x4d41_4e53;
const WEATHER_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const WEATHER_FILE: u32 = 0x0e00_0000;
const WEATHER_FORM_ID: u32 = 0x0084_e3a0;
const WEATHER_GET_CHUNK_DATA: u32 = 0x0047_27f0;
const WEATHER_GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const WEATHER_GET_FILE: u32 = 0x0048_4e60;
const WEATHER_GET_TES_CHUNK: u32 = 0x0047_26b0;
const WEATHER_GET_TES_FORM: u32 = 0x0047_2660;
const WEATHER_LIST_ADD: u32 = 0x0090_5820;
const WEATHER_LOAD_FORM: u32 = 0x0048_5110;
const WEATHER_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
const WEATHER_LOAD_TEXTURE_CHUNK: u32 = 0x0048_e3d0;
const WEATHER_LOG: u32 = 0x005b_5e40;
const WEATHER_LOOKUP_FORM: u32 = 0x0048_39c0;
const WEATHER_MEMSET: u32 = 0x0040_3d30;
const WEATHER_NEEDS_SWAP: u32 = 0x0040_1680;
const WEATHER_NEXT_CHUNK: u32 = 0x0047_26f0;
const WEATHER_SET_FORM_FLAG_8: u32 = 0x0048_4ab0;
const WEATHER_SWAP_WORD: u32 = 0x0040_1080;
const WORD_48: u32 = 0x0067_33e0;
const WORD_4F8: u32 = 0x0060_7350;
const WORD_70: u32 = 0x004f_d380;
const WORD_AT_0X18: u32 = 0x0096_11e0;
const WORD_AT_0X1C: u32 = 0x0044_1110;
const WORD_AT_EIGHT: u32 = 0x0044_ddc0;
const WORLD_MODEL: u32 = 0x200;
const WORLD_MODEL_MOD_1: u32 = 0x270;
const WORLD_MODEL_MOD_12: u32 = 0x2D0;
const WORLD_MODEL_MOD_123: u32 = 0x330;
const WORLD_MODEL_MOD_13: u32 = 0x2F0;
const WORLD_MODEL_MOD_2: u32 = 0x290;
const WORLD_MODEL_MOD_23: u32 = 0x310;
const WORLD_MODEL_MOD_3: u32 = 0x2B0;
const WORLD_TRANSFORM: u32 = 0x0046_1130;
const ZERO: u32 = 0x0101_2060;
const ZERO_DOUBLE: u32 = 0x0101_2060;
pub(super) const RECORDS_CALLS: &[u32] = &[
    CURRENT_LANGUAGE_WORKER,
    NO_LIGHTING_PROPERTY_CONSTRUCT,
    0x00a7_46e0,
    0x0043_9410,
    0x0048_a520,
    0x00aa_1070,
    0x004b_5f60,
    0x004b_5f70,
    0x004b_5f80,
    0x004b_5f90,
    0x0048_3210,
    0x0047_b8e0,
    0x0060_5d40,
    0x0040_4090,
    0x0047_4bc0,
    0x0047_4da0,
    0x0047_8be0,
    0x0040_1000,
    0x0040_1030,
    0x0040_1050,
    0x0040_1080,
    0x0040_1170,
    0x0040_13e0,
    0x0040_1460,
    0x0040_1500,
    0x0040_1660,
    0x0040_1680,
    0x0040_3570,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4010,
    0x0040_48e0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_5430,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_8b20,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_b460,
    0x0040_ebd0,
    0x0041_3f40,
    0x0041_4430,
    0x0041_6870,
    0x0041_69a0,
    0x0041_69d0,
    0x0041_b6b0,
    0x0041_b6e0,
    0x0042_e150,
    0x0043_6aa0,
    0x0043_8170,
    0x0043_81b0,
    0x0043_9180,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_b1b0,
    0x0043_b230,
    0x0043_b300,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_b4d0,
    0x0043_b4f0,
    0x0043_b610,
    0x0043_c490,
    0x0043_d450,
    0x0043_d4d0,
    0x0043_f8d0,
    0x0043_fcd0,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_1110,
    0x0044_6390,
    0x0044_8a80,
    0x0044_a670,
    0x0044_ddc0,
    0x0045_0f90,
    0x0045_1ef0,
    0x0045_34f0,
    0x0045_37b0,
    0x0045_6610,
    0x0045_6650,
    0x0045_68c0,
    0x0045_7990,
    0x0045_8620,
    0x0045_bb80,
    0x0045_cec0,
    0x0046_00d0,
    0x0046_1130,
    0x0046_2230,
    0x0047_0470,
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_27f0,
    0x0047_4af0,
    0x0047_4d60,
    0x0047_51d0,
    0x0047_52e0,
    0x0047_5a90,
    0x0047_5ab0,
    0x0047_68c0,
    0x0047_6a00,
    0x0047_6a20,
    0x0047_6a40,
    0x0047_6a80,
    0x0047_6ab0,
    0x0047_6b20,
    0x0047_6b70,
    0x0047_6c70,
    0x0047_6c90,
    0x0047_6cb0,
    0x0047_6dd0,
    0x0047_6ec0,
    0x0047_7230,
    0x0047_72e0,
    0x0047_7560,
    0x0047_78a0,
    0x0047_7a50,
    0x0047_7f20,
    0x0047_81b0,
    0x0047_8570,
    0x0047_8600,
    0x0047_8690,
    0x0047_8e90,
    0x0047_8f70,
    0x0047_8fd0,
    0x0047_9110,
    0x0047_9140,
    0x0047_9350,
    0x0047_a240,
    0x0047_b560,
    0x0047_b8a0,
    0x0047_bd70,
    0x0048_39c0,
    0x0048_4530,
    0x0048_4650,
    0x0048_4ab0,
    0x0048_4e60,
    0x0048_5110,
    0x0048_51b0,
    0x0048_5270,
    0x0048_55a0,
    0x0048_5680,
    0x0048_56d0,
    0x0048_56f0,
    0x0048_5710,
    0x0048_5910,
    0x0048_5990,
    0x0048_5d50,
    0x0048_5e00,
    0x0048_7010,
    0x0048_7f50,
    0x0048_9100,
    0x0048_91d0,
    0x0048_9240,
    0x0048_93e0,
    0x0048_a3d0,
    0x0048_af40,
    0x0048_cee0,
    0x0048_e370,
    0x0048_ee50,
    0x0049_5740,
    0x0049_6500,
    0x0049_ec60,
    0x004a_0c10,
    0x004a_3760,
    0x004a_8030,
    0x004a_8a90,
    0x004a_ae30,
    0x004a_d010,
    0x004b_0680,
    0x004b_1680,
    0x004b_2800,
    0x004b_4500,
    0x004b_45b0,
    0x004b_4880,
    0x004b_5260,
    0x004b_52f0,
    0x004b_5400,
    0x004b_5b20,
    0x004b_5bf0,
    0x004b_5c80,
    0x004b_5d10,
    0x004b_5fa0,
    0x004b_6360,
    0x004b_6630,
    0x004b_6ce0,
    0x004b_6e90,
    0x004b_6f90,
    0x004b_70f0,
    0x004b_71a0,
    0x004b_7220,
    0x004b_7240,
    0x004b_7580,
    0x004b_7660,
    0x004b_9900,
    0x004b_9950,
    0x004b_9b20,
    0x004b_9ba0,
    0x004b_9cd0,
    0x004c_0bf0,
    0x004e_4620,
    0x004e_af60,
    0x004f_adc0,
    0x004f_d380,
    0x004f_d3c0,
    0x0050_3650,
    0x0051_e2a0,
    0x0051_f4b0,
    0x0051_f4f0,
    0x0051_f510,
    0x0051_f530,
    0x0051_f550,
    0x0051_f590,
    0x0052_0ff0,
    0x0052_4b40,
    0x0052_4c90,
    0x0052_5340,
    0x0052_5420,
    0x0052_5430,
    0x0052_5700,
    0x0052_5ae0,
    0x0053_5aa0,
    0x0053_7bd0,
    0x0054_95f0,
    0x0055_9450,
    0x0056_6950,
    0x0056_7400,
    0x0056_fa00,
    0x0056_fa90,
    0x0057_a3c0,
    0x0057_b200,
    0x0058_13b0,
    0x0058_1fb0,
    0x0058_22a0,
    0x0058_e810,
    0x0058_f740,
    0x005a_a500,
    0x005a_c750,
    0x005b_5e40,
    0x005d_43c0,
    0x005d_9fb0,
    0x005d_d590,
    0x005d_d6f0,
    0x005e_58f0,
    0x005f_0b00,
    0x005f_0cc0,
    0x005f_2370,
    0x005f_2440,
    0x005f_3780,
    0x0060_2130,
    0x0060_2150,
    0x0060_3ad0,
    0x0060_3b50,
    0x0060_44c0,
    0x0060_4780,
    0x0060_47a0,
    0x0060_7350,
    0x0060_ba10,
    0x0061_30c0,
    0x0061_30e0,
    0x0061_3100,
    0x0061_31a0,
    0x0061_3790,
    0x0061_3870,
    0x0061_39b0,
    0x0061_3a60,
    0x0061_3ad0,
    0x0061_3fb0,
    0x0061_41f0,
    0x0061_4630,
    0x0063_3c90,
    0x0063_c8a0,
    0x0064_4a30,
    0x0064_4a50,
    0x0064_50c0,
    0x0064_5dc0,
    0x0064_6230,
    0x0064_7810,
    0x0064_7870,
    0x0065_2110,
    0x0065_21e0,
    0x0065_2900,
    0x0065_29a0,
    0x0065_3270,
    0x0065_37d0,
    0x0066_28c0,
    0x0066_3b60,
    0x0066_b0d0,
    0x0066_ef20,
    0x0066_ef50,
    0x0067_33e0,
    0x0067_ff10,
    0x0068_15c0,
    0x006a_78f0,
    0x006a_7ad0,
    0x006b_05d0,
    0x006b_7f20,
    0x006d_2c40,
    0x006d_6d90,
    0x006f_9a80,
    0x006f_a820,
    0x0070_5fc0,
    0x0072_6070,
    0x007a_f430,
    0x007c_b2e0,
    0x007e_6580,
    0x0082_1640,
    0x0082_4060,
    0x0082_56d0,
    0x0082_5c00,
    0x0084_4700,
    0x0084_d030,
    0x0084_e3a0,
    0x0087_4480,
    0x0087_af50,
    0x0088_53a0,
    0x008a_7f80,
    0x008d_1eb0,
    0x008d_6f30,
    0x008d_8160,
    0x008d_8520,
    0x008d_85e0,
    0x0093_06d0,
    0x0095_0a60,
    0x0095_0b00,
    0x0095_0be0,
    0x0096_11e0,
    0x0096_a610,
    0x0099_e040,
    0x009a_1260,
    0x009a_3830,
    0x009a_51e0,
    0x009a_54a0,
    0x009b_c8f0,
    0x00a5_9d30,
    0x00a5_a040,
    0x00a5_bdd0,
    0x00a5_c570,
    0x00a6_7090,
    0x00aa_13e0,
    0x00ec_43fb,
    0x00ec_4835,
    0x00ec_6130,
    0x00ec_623a,
    0x00ec_62c0,
    0x00ec_7ec0,
];

const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}
type Arrays<'a> = (&'a [[f32; 3]], &'a [[f32; 3]]);
type Shared<T> = Rc<RefCell<T>>;
layout! {

    struct TestNode: 0x40 {
        0x20 bound: u32,
    }
}
fn stage_at(
    e: &Engine,
    data: Ptr<DestructibleObjectData>,
    index: u32,
) -> Ptr<DestructibleObjectStage> {
    let stages = e.get(data, DestructibleObjectData::pStagesArray);
    Ptr::new(e.mem.u32(stages.addr().wrapping_add(index.wrapping_mul(4))))
}
fn copy_words(e: &mut Engine, dst: u32, src: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(src + 4 * i);
        e.mem.set_u32(dst + 4 * i, word);
    }
}
fn weapon_data(this: Ptr<TesObjectWeap>) -> Ptr<ObjWeap> {
    this.at(TesObjectWeap::data)
}
type EquipmentLog = Rc<RefCell<Vec<Vec<u32>>>>;
type FileChunks = Rc<RefCell<(Vec<(u32, Vec<u8>)>, usize)>>;
type Log = Vec<(u32, Vec<u32>)>;
type Maps = Rc<RefCell<BTreeMap<u32, Vec<(u32, u32)>>>>;
type Script = Rc<RefCell<(Vec<(u32, u32)>, usize)>>;
type VirtualCall = (u32, Vec<u32>);
type WeatherScript = Rc<RefCell<(Vec<(u32, u32)>, usize)>>;
type WrittenChunk = (u32, Vec<u8>);
struct PickWorld {
    object: Ptr,
    origin: Ptr,
    direction: Ptr,
    root: Ptr<TestNode>,
}
struct SnapWorld {
    first: Ptr,
    second: Ptr,
}
struct Graph {
    children: Rc<RefCell<BTreeMap<u32, Vec<u32>>>>,
    virtuals: Shared<Vec<VirtualCall>>,
}
#[derive(Clone, Copy, Default)]
struct StageSpec {
    damage_stage: u8,
    percentage: u8,
    flags: u8,
    rate: u32,
    explosion: u32,
    debris: u32,
    count: u32,
    model: u32,
}
fn make_node(e: &mut Engine, cast_mask: u32, accepts: bool, children: &[u32]) -> u32 {
    let node = destructible_object_with_vtable(e, 0x100, &[(0xc, NODE_CONTAINER)]);
    e.mem.set_u32(node + 0x20, cast_mask);
    e.mem.set_u32(node + 0x24, accepts as u32);
    for i in 0..3u32 {
        e.mem.set_f32(node + 0x80 + 4 * i, 1.0 + i as f32);
    }
    for i in 0..13u32 {
        e.mem.set_u32(node + 0x30 + 4 * i, 100 + i);
    }
    if !children.is_empty() {
        let container = e.mem.alloc(0x80);
        e.mem.set_u32(container, children.len() as u32);
        for (i, child) in children.iter().enumerate() {
            e.mem.set_u32(container + 4 + 4 * i as u32, *child);
        }
        e.mem.set_u32(node + 8, container);
    }
    node
}

fn destructible_object_with_vtable(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(size);
    let table = e.mem.alloc(0x400);
    e.mem.set_u32(object, table);
    for &(offset, function) in slots {
        e.mem.set_u32(table + offset, function);
    }
    object
}

fn form_id_getter(e: &mut Engine) {
    e.register_double(EQUIPMENT_GET_FORM_ID, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0xC),
        ..Ret::default()
    });
}

fn only(log: &Log, addr: u32) -> Vec<Vec<u32>> {
    log.iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, w)| w.clone())
        .collect()
}

fn load_engine(e: &mut Engine, chunks: Vec<(u32, Vec<u8>)>, swapped: u32) -> FileChunks {
    destructible_engine(e);
    memory_doubles(e);
    model_doubles(e);
    e.register_double(GET_COMPONENT_DATA, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(0x0052_8cb0, |_, _| Ret::default());
    e.register_double(0x0047_5220, |_, _| Ret::default());
    e.register_double(DESTRUCTIBLE_DYNAMIC_CAST, |_, a| ret(a[0]));
    e.register_double(GET_FORM_ID, |_, _| ret(0xabc));
    e.register_double(FORM_SLOT_NAME, |_, _| ret(0x4444));
    noop(
        e,
        &[
            DESTRUCTIBLE_LOG_MESSAGE,
            0x0048_93e0,
            0x0048_a7b0,
            0x0050_3210,
            0x0040_1080,
        ],
    );

    file_doubles(e, chunks, swapped)
}

fn file_doubles(e: &mut Engine, chunks: Vec<(u32, Vec<u8>)>, swapped: u32) -> FileChunks {
    let state: FileChunks = Rc::new(RefCell::new((chunks, 0)));
    let s = state.clone();
    e.register_double(0x0047_26b0, move |_, _| {
        let mut s = s.borrow_mut();
        s.1 += 1;
        let tag = s.0.get(s.1 - 1).map_or(0, |chunk| chunk.0);
        ret(tag)
    });
    let s = state.clone();
    e.register_double(0x0047_26f0, move |_, _| {
        let s = s.borrow();
        ret((s.1 < s.0.len()) as u32)
    });
    let s = state.clone();
    e.register_double(0x0040_1660, move |_, _| {
        let s = s.borrow();
        ret(s.0[s.1 - 1].1.len() as u32)
    });
    let s = state.clone();
    e.register_double(0x0047_2890, move |e, a| {
        let s = s.borrow();
        e.mem.write(a[1], &s.0[s.1 - 1].1);
        Ret::default()
    });
    e.register_double(IS_SWAPPED_BYTE_ORDER_FILE, move |_, _| ret(swapped));
    e.register_double(0x0040_3570, |_, _| ret(0x1_0004));
    state
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn destructible_engine(e: &mut Engine) {
    for page in [
        0x0101_2000u32,
        0x0101_7000,
        0x0101_a000,
        0x011c_4000,
        0x011c_6000,
        0x011c_3000,
        0x011c_e000,
        0x011c_f000,
        0x011f_6000,
        0x011f_1000,
        0x011d_d000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ZERO, 0.0f64);
    e.set_global(DESTRUCTIBLE_ONE, 1.0f64);
    e.set_global(HUNDRED, 100.0f64);
    e.set_global(NO_HEALTH, -1.0f64);
    e.set_global(TWO_POW_32, 4294967296.0f64);
    e.set_global(MINUS_ONE, -1.0f32);

    e.register_double(TRUNCATE_FLOAT, |_, a| {
        f32::from_bits(a[0]).trunc().into_ret()
    });
}

fn memory_doubles(e: &mut Engine) {
    e.register_double(DESTRUCTIBLE_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(DESTRUCTIBLE_OPERATOR_DELETE, |_, _| Ret::default());
    e.register_double(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        ret(a[0])
    });
}

fn model_doubles(e: &mut Engine) {
    noop(e, &[MODEL_SLOT_LOAD, MODEL_SLOT_DELETE, MODEL_SLOT_COPY]);

    e.register_double(MODEL_SLOT_COMPARE, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register_double(0x0048_a3d0, |e, _| ret(make_model(e)));
}

fn noop(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn make_model(e: &mut Engine) -> u32 {
    destructible_object_with_vtable(
        e,
        0x40,
        &[
            (0x08, MODEL_SLOT_COPY),
            (0x0c, MODEL_SLOT_COMPARE),
            (0x10, MODEL_SLOT_DELETE),
            (0x18, MODEL_SLOT_LOAD),
        ],
    )
}

fn knockdown_world(e: &mut Engine) -> Ptr {
    formula_engine(e);
    let target = object_with_vtable(e, 0);
    e.register_double(FAKE_SLOT_C, |_, _| 100.0f32.into_ret());
    e.register_double(FAKE_SLOT_4, |_, _| 200.0f32.into_ret());
    returns_f32(e, ACTOR_VALUE_GET_BY_INDEX, 5.0);
    e.set_global(SETTING_KNOCKDOWN_BASE_HEALTH_THRESHOLD, 50.0f32);
    e.set_global(SETTING_KNOCKDOWN_CURRENT_HEALTH_THRESHOLD, 20.0f32);
    e.set_global(SETTING_KNOCKDOWN_AGIL_BASE, 2.0f32);
    e.set_global(SETTING_KNOCKDOWN_AGIL_MULT, 1.0f32);
    e.set_global(SETTING_KNOCKDOWN_DAMAGE_BASE, 10.0f32);
    e.set_global(SETTING_KNOCKDOWN_DAMAGE_MULT, 1.0f32);
    e.set_global(SETTING_KNOCKDOWN_CHANCE, 0.5f32);
    target
}

pub(super) fn formula_engine(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0101_f000,
        0x0102_0000,
        0x0102_1000,
        0x0102_3000,
        0x0102_f000,
        0x0103_5000,
        0x0103_c000,
        0x0105_1000,
        0x0118_a000,
        0x0119_b000,
        0x011d_e000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x011c_e000, 0x2000);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(HALF_DOUBLE, 0.5f64);
    e.set_global(TWO_DOUBLE, 2.0f64);
    e.set_global(THREE_DOUBLE, 3.0f64);
    e.set_global(TEN_DOUBLE, 10.0f64);
    e.set_global(HUNDRED_DOUBLE, 100.0f64);
    e.set_global(THOUSAND_DOUBLE, 1000.0f64);
    e.set_global(TEN_THOUSAND_DOUBLE, 10000.0f64);
    e.set_global(ONE_AND_A_HALF_DOUBLE, 1.5f64);
    e.set_global(THREE_QUARTERS_DOUBLE, 0.75f64);
    e.set_global(FORTY_EIGHT_DOUBLE, 48.0f64);
    e.set_global(ONE_HUNDREDTH_DOUBLE, 0.01f32 as f64);
    e.set_global(FIVE_HUNDREDTHS_DOUBLE, 0.05f32 as f64);
    e.set_global(CONDITION_CURVE_SCALE_DOUBLE, 0.68f32 as f64);
    e.set_global(PI_DOUBLE, std::f32::consts::PI as f64);
    e.set_global(
        DEGREES_TO_RADIANS_DOUBLE,
        (std::f32::consts::PI / 180.0) as f64,
    );
    e.set_global(SPLIT_BEAM_MULT_DOUBLE, 1.3f64);
    e.set_global(HUNDRED_FLOAT, 100.0f32);
    e.set_global(QUARTER_FLOAT, 0.25f32);
    e.register_double(GET_SETTING_VALUE, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register_double(GET_INTEGER_SETTING_VALUE, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });

    e.register_double(FLOAT_MIN, |_, a| {
        let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        let result = if second <= first || first.is_nan() || second.is_nan() {
            second
        } else {
            first
        };
        result.into_ret()
    });
    e.register_double(FORMULA_FLOAT_MAX, |_, a| {
        let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        let result = if second >= first || first.is_nan() || second.is_nan() {
            second
        } else {
            first
        };
        result.into_ret()
    });
    e.set_global(PLAYER_REFERENCE, Ptr::<()>::NULL);
}

fn object_with_vtable(e: &mut Engine, offset: u32) -> Ptr {
    let mut slots = vec![0u32; 0x90];
    slots[1] = FAKE_SLOT_4;
    slots[2] = FAKE_SLOT_8;
    slots[3] = FAKE_SLOT_C;
    slots[4] = FAKE_SLOT_10;
    slots[5] = FAKE_SLOT_14;
    slots[0x100 / 4] = FAKE_SLOT_100;
    slots[0x148 / 4] = FAKE_SLOT_148;
    slots[0x188 / 4] = FAKE_SLOT_188;
    slots[0x224 / 4] = FAKE_SLOT_224;
    e.put_vtable(FAKE_TABLE + offset, &slots);
    let new_object = e.mem.alloc(0x400);
    e.mem.set_u32(new_object, FAKE_TABLE + offset);
    Ptr::new(new_object)
}

fn returns_f32(e: &mut Engine, addr: u32, value: f32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn damage_world(e: &mut Engine) -> Ptr {
    formula_engine(e);
    e.set_global(SETTING_DAMAGE_WEAPON_MULT, 2.0f32);
    e.set_global(SETTING_DAMAGE_ARM_CONDITION_BASE, 0.25f32);
    e.set_global(SETTING_DAMAGE_ARM_CONDITION_MULT, 0.75f32);
    let owner = object_with_vtable(e, 0);
    set_owner_values(e, &[(0x38, 5.0), (0x11, 7.0), (0x1b, 100.0), (0x1c, 100.0)]);
    returns_f32(e, ACTOR_VALUE_GET_BY_INDEX, 80.0);
    returns_u32(e, FORMULA_DYNAMIC_CAST, 0);
    owner
}

fn set_owner_values(e: &mut Engine, values: &[(u32, f32)]) {
    let values = values.to_vec();
    e.register_double(FAKE_SLOT_C, move |_, a| {
        values
            .iter()
            .find(|(index, _)| *index == a[1])
            .map_or(0.0, |(_, value)| *value)
            .into_ret()
    });
}

fn returns_u32(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn weather_load_rig(e: &mut Engine, chunks: Vec<(u32, u32)>, swap: bool) -> (u32, u32) {
    let script: WeatherScript = Rc::new(RefCell::new((chunks, 0)));
    e.register_double(WEATHER_GET_TES_FORM, |_, _| 0x35u32.into_ret());
    e.register_double(WEATHER_LOAD_FORM, |_, _| Ret::default());
    e.register_double(WEATHER_SET_FORM_FLAG_8, |_, _| Ret::default());
    let s = script.clone();
    e.register_double(WEATHER_GET_TES_CHUNK, move |_, _| {
        let s = s.borrow();
        s.0.get(s.1).map_or(0, |c| c.0).into_ret()
    });
    let s = script.clone();
    e.register_double(WEATHER_CHUNK_SIZE, move |_, _| {
        let s = s.borrow();
        s.0[s.1].1.into_ret()
    });
    let s = script;
    e.register_double(WEATHER_NEXT_CHUNK, move |_, _| {
        let mut s = s.borrow_mut();
        s.1 += 1;
        (s.1 < s.0.len()).into_ret()
    });
    e.register_double(WEATHER_GET_CHUNK_DATA, |e, a| {
        e.mem.set_u32(a[1], 0x0000_0042);
        Ret::default()
    });
    e.register_double(WEATHER_GET_CHUNK_DATA_SIZED, |e, a| {
        if a[1] != 0 {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0x11);
            }
        }
        Ret::default()
    });
    e.register_double(WEATHER_NEEDS_SWAP, move |_, _| swap.into_ret());
    for addr in [
        WEATHER_SWAP_WORD,
        WEATHER_LOAD_TEXTURE_CHUNK,
        WEATHER_LOAD_MODEL_CHUNK,
        IMAGE_SPACE_PARAMETERS_ENDIAN,
        SWAP_SOUND,
        WEATHER_ADD_COMPILE_INDEX,
        WEATHER_LIST_ADD,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    memset_double(e);
    let sound = e.mem.alloc(8);
    e.register_double(WEATHER_ALLOCATE, move |_, _| sound.into_ret());
    e.put_vtable(0x0f00_8000, &[0; 0x4e]);
    e.mem.set_u32(0x0f00_80e0, 0x0f00_8100);
    e.mem.set_u32(0x0f00_8134, 0x0f00_8200);
    e.register_double(0x0f00_8100, |_, _| Ret::default());
    e.register_double(0x0f00_8200, |_, _| Ret::default());
    let this = e.mem.alloc(0x374);
    e.mem.set_u32(this, 0x0f00_8000);

    (this, sound)
}

fn memset_double(e: &mut Engine) {
    e.register_double(WEATHER_MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        a[0].into_ret()
    });
}

fn shape_engine(e: &mut Engine) {
    engine(e);
    point_doubles(e);
    e.register_double(OPERATOR_NEW, |e, a| ret_u(e.mem.alloc(a[0])));
    e.register_double(NI_OPERATOR_NEW, |e, a| ret_u(e.mem.alloc(a[0])));
    e.register_double(NI_ARRAY_NEW, |e, a| ret_u(e.mem.alloc(a[0])));
    e.register_double(VECTOR_CONSTRUCT, |_, _| Ret::default());
    e.register_double(NI_TRI_SHAPE_CONSTRUCT, |_, a| ret_u(a[0]));
    e.register_double(NI_LINES_CONSTRUCT, |_, a| ret_u(a[0]));
    e.register_double(NO_LIGHTING_PROPERTY_CONSTRUCT, |_, a| ret_u(a[0]));
    e.register_double(ATTACH_PROPERTY, |_, _| Ret::default());
    e.register_double(PREPARE_OBJECT, |_, _| Ret::default());
}

fn engine(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x011d_e000,
        0x0101_f000,
        0x0118_7000,
        0x0118_8000,
        0x0118_9000,
        0x0118_a000,
        0x011c_6000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ONE, 1.0f64);
    e.set_global(NEGATIVE_ONE, -1.0f32);
    e.set_global(FLOAT_MAX, f32::MAX);
    e.set_global(THREE_QUARTER_TURN, 4.712389f32);
    e.set_global(QUARTER_TURN, 1.5707964f32);
    e.set_global(HALF_TURN, 3.1415927410125732f64);
    e.set_global(FULL_TURN, 6.2831854820251465f64);
    e.set_global(FULL_TURN_FLOAT, 6.2831855f32);
    e.set_global(NEGATIVE_HALF_TURN, -3.1415927410125732f64);
    e.set_global(SQUARE_ROOT_OF_TWO, 1.4142135381698608f64);
    e.set_global(SINGULAR_DETERMINANT, 9.99999974752427e-7f64);
    e.set_global(SNAP_TOLERANCE, 0.001f32);
    e.set_global(DEBUG_OFFSET, 10.0f32);
    e.set_global(NEGATIVE_ONE_DOUBLE, -1.0f64);
}

fn ret_u(v: u32) -> Ret {
    Ret {
        eax: v,
        ..Ret::default()
    }
}

fn point_doubles(e: &mut Engine) {
    e.register_double(POINT3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_f32(a[0] + 4 * i as u32, arg_f(a, 1 + i));
        }
        ret_u(a[0])
    });
    e.register_double(POINT3_EMPTY_CONSTRUCTOR, |_, a| ret_u(a[0]));
    e.register_double(POINT3_SUBTRACT, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register_double(POINT3_ADD, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register_double(POINT3_LENGTH, |e, a| {
        let sum: f64 = (0..3)
            .map(|i| (e.mem.f32(a[0] + 4 * i) as f64).powi(2))
            .sum();
        ret_f(sum.sqrt())
    });
    e.register_double(POINT3_UNITIZE, |e, a| {
        let v: Vec<f32> = (0..3).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
        let length = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        for (i, x) in v.iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * i as u32, x / length);
        }
        Ret::default()
    });
    e.register_double(POINT3_SCALED, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[2] + 4 * i) * arg_f(a, 1);
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        ret_u(a[0])
    });
    e.register_double(POINT3_ADD_ASSIGN, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        ret_u(a[0])
    });
}

fn ret_f(v: f64) -> Ret {
    Ret {
        st0: v,
        ..Ret::default()
    }
}

fn arg_f(a: &[u32], i: usize) -> f32 {
    f32::from_bits(a[i])
}

fn face_engine(e: &mut Engine) {
    race_engine(e, &FACE_CALLEES);
    e.map(PLAYER, 4);
    e.mem.set_u32(PLAYER, 0x0900);
    e.map(0x011c_3f2c, 4);
    e.map(0x0119_b4e4, 4);
    e.mem.set_u32(0x0119_b4e4, 0x4e4);
    e.register_double(STRING_TEXT, |_, _| race_ret(0x0500_0000));
    e.map(0x0500_0000, 4);
    e.register_double(NODE_DATA, |_, a| race_ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| race_ret(e.mem.u32(a[0] + 4)));
    e.register_double(NODE_IS_END, |_, _| race_ret(0));
    e.register_double(GET_SEX, |_, _| race_ret(1));
    e.register_double(GET_BASE_FORM, |_, _| race_ret(0x0777));
    e.register_double(0x0061_3870, |_, a| race_ret(0x3870 + a[1]));
    e.register_double(0x0061_3100, |_, _| race_ret(0xff));
    e.register_double(0x0060_2130, |_, _| Ret {
        st0: 1.5,
        ..Ret::default()
    });
    e.register_double(0x0041_69d0, |_, _| race_ret(0x69d0));
    e.register_double(0x0060_2150, |_, _| race_ret(0x2150));
    e.register_double(0x0060_5d40, |_, a| race_ret(0x5d40 + a[0]));
    e.register_double(0x0061_3870, |_, a| race_ret(0x3870 + a[1]));
}

fn race_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn race_engine(e: &mut Engine, callees: &[u32]) {
    e.map(VTABLE, 0x200);
    for i in 0..0x80 {
        e.mem.set_u32(VTABLE + 4 * i, slot(4 * i));
        e.register_double(slot(4 * i), |_, _| Ret::default());
    }
    for &callee in callees {
        e.register_double(callee, |_, _| Ret::default());
    }
}

fn slot(offset: u32) -> u32 {
    RACE_SLOTS + offset
}

fn returning_float(e: &mut Engine, addr: u32, value: f64) {
    e.register_double(addr, move |_, _| Ret {
        st0: value,
        ..Ret::default()
    });
}

fn make_owner(e: &mut Engine, form_type: u8, named: bool) -> u32 {
    let owner = destructible_object_with_vtable(e, 0x200, &[(0x130, FORM_SLOT_NAME)]);
    e.mem.set_u8(owner + 4, form_type);
    e.mem.set_u32(owner + OWNER_NAME_FLAG, named as u32);
    owner
}

fn lighting_engine(e: &mut Engine) -> Graph {
    let g = property_engine(e);
    e.register_double(NI_OPERATOR_NEW, |e, a| ret_u(e.mem.alloc(a[0])));
    e.register_double(NO_LIGHTING_PROPERTY_CONSTRUCT, |_, a| ret_u(a[0]));
    e.register_double(ATTACH_PROPERTY, |_, _| Ret::default());
    e.register_double(SET_SHADER_FLAG, |_, _| Ret::default());
    e.register_double(UPDATE_PROPERTIES, |_, _| Ret::default());
    e.register_double(PREPARE_OBJECT, |_, _| Ret::default());
    e.register_double(BOUND_RADIUS, |e, a| ret_f(e.mem.f32(a[0] + 0xc) as f64));
    g
}

fn property_engine(e: &mut Engine) -> Graph {
    let (e, g) = {
        engine(e);
        let g = graph(e);
        (e, g)
    };
    e.register_double(GET_PROPERTY, |e, a| {
        assert_eq!(a[1], 3);
        ret_u(e.mem.u32(a[0] + 0x30))
    });
    e.register_double(IN_KIND_RANGE, |e, a| {
        ret_u((a[0] != 0 && (1..=0xc).contains(&e.mem.u32(a[0] + 0x1c))) as u32)
    });
    e.register_double(WORD_AT_0X1C, |e, a| ret_u(e.mem.u32(a[0] + 0x1c)));
    e.register_double(NOTIFY, |_, _| Ret::default());
    e.register_double(SET_REFERENCE_ID, |_, _| Ret::default());
    g
}

fn graph(e: &mut Engine) -> Graph {
    let children: Rc<RefCell<BTreeMap<u32, Vec<u32>>>> = Rc::default();
    let virtuals: Shared<Vec<VirtualCall>> = Rc::default();
    {
        let children = children.clone();
        e.register_double(CHILD_COUNT, move |_, a| {
            ret_u(children.borrow().get(&a[0]).map_or(0, |c| c.len() as u32))
        });
    }
    {
        let children = children.clone();
        e.register_double(CHILD_AT, move |_, a| {
            ret_u(children.borrow()[&a[0]][a[1] as usize])
        });
    }
    let mut slots = vec![0u32; 61];
    slots[3] = 0x0300_5000;
    for (slot, double) in [
        (36u32, 0x0300_5010u32),
        (58, 0x0300_5020),
        (60, 0x0300_5030),
    ] {
        slots[slot as usize] = double;
        let virtuals = virtuals.clone();
        e.register_double(double, move |_, a| {
            virtuals.borrow_mut().push((slot * 4, a.to_vec()));
            Ret::default()
        });
    }
    {
        let children = children.clone();
        e.register_double(0x0300_5000, move |_, a| {
            ret_u(if children.borrow().contains_key(&a[0]) {
                a[0]
            } else {
                0
            })
        });
    }

    slots[6] = 0x0300_5040;
    e.register_double(0x0300_5040, |e, a| ret_u(e.mem.u32(a[0] + 0x34)));
    slots[7] = 0x0300_5050;
    e.register_double(0x0300_5050, |e, a| ret_u(e.mem.u32(a[0] + 0x38)));
    e.put_vtable(GRAPH_TABLE, &slots);
    Graph { children, virtuals }
}

fn default_rig(e: &mut Engine, found: u32) {
    impact_engine(e);
    e.register_double(LOOKUP_FORM, move |_, _| found.into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());

    for addr in [0x0048_3370u32, 0x004f_9d90, 0x004f_15a0] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(MEMSET, |_, a| a[0].into_ret());
    e.put_vtable(0x0103_3000, &[0; 0x200]);
    e.mem.set_u32(0x0103_323c + 0x128, 0x0f01_0128);
    e.mem.set_u32(0x0103_323c + 0x134, 0x0f01_0134);
    e.register_double(0x0f01_0128, |_, _| Ret::default());
    e.register_double(0x0f01_0134, |_, _| Ret::default());
    e.set_global(DATA_HANDLER, 0x0555_0000u32);
    e.register_double(ADD_FORM_TO_DATA_HANDLER, |_, _| Ret::default());
}

fn impact_engine(e: &mut Engine) {
    e.map(0x011c_a000, 0x1000);
    e.map(0x011c_3000, 0x1000);
}

fn property_of_kind(e: &mut Engine, kind: u32) -> u32 {
    let property = e.mem.alloc(0x30);
    e.mem.set_u32(property + 0x1c, kind);
    property
}

fn pick_world(e: &mut Engine, blocked: bool, hits: Vec<usize>) -> PickWorld {
    engine(e);
    e.register_double(BOUND_RADIUS, |e, a| ret_f(e.mem.f32(a[0] + 0xc) as f64));
    point_doubles(e);
    e.register_double(GET_WORLD_BOUND, |e, a| ret_u(e.mem.u32(a[0] + 0x20)));
    e.register_double(PICK_BLOCKED_A, |_, _| ret_u(1));
    if blocked {
        e.register_double(PICK_BLOCKED_B, |_, _| ret_u(1));
    } else {
        e.register_double(PICK_BLOCKED_B, |_, _| ret_u(0));
    }
    let container = e.mem.alloc(8);
    e.register_double(CHILD_COUNT, |_, _| ret_u(2));
    e.register_double(CHILD_AT, move |e, a| {
        assert_eq!(a[0], container);
        ret_u(e.mem.u32(container + 4 * a[1]))
    });

    let root_table = 0x0300_0000;
    let leaf_table = 0x0300_1000;
    e.put_vtable(root_table, &[0, 0, 0, 0x0300_2000]);
    e.put_vtable(leaf_table, &[0, 0, 0, 0x0300_2010]);
    e.register_double(0x0300_2000, move |_, _| ret_u(container));
    e.register_double(0x0300_2010, |_, _| ret_u(0));
    let make = |e: &mut Engine, table: u32, radius: f32| {
        let node: Ptr<TestNode> = e.new_object();
        e.mem.set_u32(node.addr(), table);
        let b = bound(e, [0.0; 3], radius);
        e.set(node, TestNode::bound, b);
        node
    };
    let root = make(e, root_table, 1.0);
    let leaves = [make(e, leaf_table, 1.0), make(e, leaf_table, 1.0)];
    e.mem.set_u32(container, leaves[0].addr());
    e.mem.set_u32(container + 4, leaves[1].addr());
    let picked = Rc::new(RefCell::new(Vec::new()));
    let last_root = Rc::new(RefCell::new(0u32));
    {
        let last_root = last_root.clone();
        e.register_double(PICK_SET_ROOT, move |_, a| {
            *last_root.borrow_mut() = a[1];
            Ret::default()
        });
    }
    {
        let picked = picked.clone();
        let leaf_addrs: Vec<u32> = leaves.iter().map(|l| l.addr()).collect();
        e.register_double(PICK_OBJECTS, move |_, a| {
            let root = *last_root.borrow();
            picked.borrow_mut().push(root);
            let hit = hits.iter().any(|&i| leaf_addrs[i] == root) && a[3] == 1;
            ret_u(hit as u32)
        });
    }
    let object = p(e.mem.alloc(16));
    let origin = p(floats(e, &[0.0, 0.0, 0.0]));
    let direction = p(floats(e, &[1.0, 0.0, 0.0]));
    PickWorld {
        object,
        origin,
        direction,
        root,
    }
}

fn floats(e: &mut Engine, values: &[f32]) -> u32 {
    let p = e.mem.alloc(4 * values.len() as u32);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_f32(p + 4 * i as u32, *v);
    }
    p
}

fn bound(e: &mut Engine, centre: [f32; 3], radius: f32) -> u32 {
    floats(e, &[centre[0], centre[1], centre[2], radius])
}

fn p(addr: u32) -> Ptr {
    Ptr::new(addr)
}

fn lighting_property(
    e: &mut Engine,
    base: u32,
    sets: u32,
    textures: Vec<(u32, u32, u32)>,
) -> (u32, Shared<Vec<Vec<u32>>>) {
    let calls: Shared<Vec<Vec<u32>>> = Rc::default();
    let table = base;
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, table);
    e.mem.set_u32(object + 0x1c, 9);
    e.register_double(base + 0x10, move |_, _| ret_u(sets));
    e.register_double(base + 0x20, move |_, a| {
        ret_u(
            textures
                .iter()
                .find(|(slot, set, _)| (*slot, *set) == (a[1], a[2]))
                .map_or(0, |t| t.2),
        )
    });
    let log = calls.clone();
    e.register_double(base + 0x30, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let mut slots = vec![0u32; 62];
    slots[58] = base + 0x10;
    slots[61] = base + 0x20;
    slots[60] = base + 0x30;
    e.put_vtable(table, &slots);
    (object, calls)
}

fn set_field_f32(e: &mut Engine, object: Ptr, offset: u32, value: f32) {
    e.mem.set_f32(object.addr() + offset, value);
}

fn race(e: &mut Engine) -> u32 {
    e.mem.alloc(0x510)
}

fn recording(e: &mut Engine, addr: u32) -> EquipmentLog {
    let log: EquipmentLog = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    e.register_double(addr, move |_, a| {
        sink.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    log
}

fn text(e: &mut Engine, s: &str) -> Ptr {
    let block = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(block, s.as_bytes());
    p(block)
}

fn path_getter(e: &mut Engine, model_vtable: u32) {
    e.register_double(model_vtable, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0x10),
        ..Ret::default()
    });
}

fn load_rig(e: &mut Engine, chunks: Vec<(u32, u32)>, swap: bool) -> u32 {
    impact_engine(e);
    let script: Script = Rc::new(RefCell::new((chunks, 0)));
    e.register_double(GET_TES_FORM, |_, _| 0x5fu32.into_ret());
    e.register_double(LOAD_FORM, |_, _| Ret::default());
    let s = script.clone();
    e.register_double(GET_TES_CHUNK, move |_, _| {
        let s = s.borrow();
        s.0.get(s.1).map_or(0, |c| c.0).into_ret()
    });
    let s = script.clone();
    e.register_double(CHUNK_SIZE, move |_, _| {
        let s = s.borrow();
        s.0[s.1].1.into_ret()
    });
    let s = script;
    e.register_double(NEXT_CHUNK, move |_, _| {
        let mut s = s.borrow_mut();
        s.1 += 1;
        (s.1 < s.0.len()).into_ret()
    });
    e.register_double(GET_CHUNK_DATA_SIZED, |_, _| Ret::default());
    e.register_double(SWAP_WORD, |_, _| Ret::default());
    e.register_double(NEEDS_SWAP, move |_, _| swap.into_ret());
    e.put_vtable(0x0f01_1000, &[0; 0x4e]);
    e.mem.set_u32(0x0f01_10e0, 0x0f01_1100);
    e.mem.set_u32(0x0f01_1134, 0x0f01_1200);
    e.register_double(0x0f01_1100, |_, _| Ret::default());
    e.register_double(0x0f01_1200, |_, _| Ret::default());
    let this = e.mem.alloc(0x4c);
    e.mem.set_u32(this, 0x0f01_1000);

    this
}

fn stage_record() -> Vec<u8> {
    let mut record = vec![70, 1, 3, 5];
    record.extend_from_slice(&9u32.to_le_bytes());
    record.extend_from_slice(&0x5000u32.to_le_bytes());
    record.extend_from_slice(&0x6000u32.to_le_bytes());
    record.extend_from_slice(&4u32.to_le_bytes());
    record
}

fn reference_doubles(e: &mut Engine) {
    e.register_double(REFERENCE_GET_3D, |e, a| ret(e.mem.u32(a[0] + 0x150)));
    e.register_double(REFERENCE_IS_ACTOR, |e, a| ret(e.mem.u32(a[0] + 0x154)));
    e.register_double(REFERENCE_SLOT_224, |e, a| ret(e.mem.u32(a[0] + 0x158)));
    e.register_double(REFERENCE_POSITION, |_, a| ret(a[0] + 0x160));
    e.register_double(REFERENCE_NOOP, |_, _| Ret::default());
    e.register_double(REFERENCE_GET_VALUE, |e, a| ret(e.mem.u32(a[0] + 0x15c)));
    e.register_double(GET_EXTRA_LIST, |_, a| ret(a[0] + 0x180));
    e.register_double(GET_OBJECT_HEALTH, |e, a| e.mem.f32(a[0]).into_ret());
    e.register_double(SET_OBJECT_HEALTH, |e, a| {
        e.mem.set_f32(a[0], f32::from_bits(a[1]));
        Ret::default()
    });
}

fn object(e: &mut Engine, size: u32) -> Ptr {
    Ptr::new(e.mem.alloc(size))
}

fn inverse_sqrt_table(e: &mut Engine) {
    let table = e.mem.alloc(256 * 4);
    for i in 0..256u32 {
        let m = if i < 128 {
            1.0 + i as f64 / 128.0
        } else {
            2.0 * (1.0 + (i - 128) as f64 / 128.0)
        };
        let root = (m.sqrt() as f32).to_bits();

        e.mem.set_u32(table + 4 * i, root & 0x7F_FFFF);
    }
    map_pages(e, &[INVERSE_SQRT_TABLE]);
    e.set_global(INVERSE_SQRT_TABLE, table);
}

fn map_pages(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.map(addr & !0xfff, 0x1000);
    }
}

fn save_doubles(e: &mut Engine) {
    equipment_quiet(
        e,
        &[
            FORM_START_FORM,
            FORM_CLOSE_FORM,
            FORM_SAVE_DATA,
            EQUIPMENT_FULL_NAME_SAVE,
            MODEL_TEXTURE_SWAP_SAVE,
            EQUIPMENT_MODEL_SAVE_FLAGS,
            EQUIPMENT_TEXTURE_SAVE,
            MESSAGE_ICON_SAVE,
            SCRIPTABLE_FORM_SAVE,
            ENCHANTABLE_FORM_SAVE,
            AMMO_FORM_SAVE,
            DESTRUCTIBLE_FORM_SAVE,
            REPAIR_ITEM_LIST_SAVE,
            EQUIP_TYPE_SAVE,
            BIPED_MODEL_LIST_SAVE,
            PICKUP_PUTDOWN_SOUNDS_SAVE,
            EQUIPMENT_MODEL_SAVE,
            CRITICAL_DATA_ENDIAN,
            VATS_SPECIAL_ENDIAN,
            SWAP_WORD_IN_PLACE,
        ],
    );
    returning(e, WEAPON_FLAG_4_TEST, 0);
    returning(e, SWAP_ON_SAVE, 0);
    returning(e, EQUIPMENT_STRING_LENGTH, 0);
    form_id_getter(e);
    let data = Rc::new(RefCell::new(Vec::new()));
    let sink = data.clone();
    e.register_double(EQUIPMENT_ADD_CHUNK_DATA, move |e, a| {
        let field = match a[0] {
            x if x == tag(b"DNAM") => e.mem.u32(a[1] + 0x24),
            x if x == tag(b"CRDT") => e.mem.u32(a[1] + 0x0C),
            _ => e.mem.u32(a[1]),
        };
        sink.borrow_mut().push((a[0], field, a[2]));
        Ret::default()
    });
    recording(e, EQUIPMENT_ADD_CHUNK_WORD);
    recording(e, EQUIPMENT_ADD_CHUNK_ARRAY);
}

fn equipment_quiet(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn returning(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| Ret {
        eax: value,
        ..Ret::default()
    });
}

fn list(e: &mut Engine, forms: &[u32]) -> u32 {
    let mut next = 0;
    for &form in forms.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, form);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

fn casing_scene(e: &mut Engine, within_range: bool) -> (u32, EquipmentLog, u32) {
    vector_helpers(e);
    inverse_sqrt_table(e);
    let actor = e.mem.alloc(0x100);
    give_vtable(
        e,
        actor,
        &[
            (REFERENCE_IS_ACTOR_SLOT, 0x00dd_0100),
            (REFERENCE_GET_3D_SLOT, 0x00dd_01d0),
        ],
    );
    returning(e, 0x00dd_0100, 1);
    returning(e, 0x00dd_01d0, 0x5000);

    let model = e.mem.alloc(0x20);
    let path = e.mem.alloc(16);
    e.mem.set_cstr(path, b"casing.nif");
    give_vtable(e, model, &[(MODEL_GET_MODEL_SLOT, 0x00dd_0014)]);
    returning(e, 0x00dd_0014, path);
    returning(e, GET_SHELL_CASING_MODEL, model);
    returning(e, MODEL_HAS_FILE, 1);
    map_pages(
        e,
        &[
            0x011d_ea2a,
            PLAYER_CHARACTER,
            CASING_RANGE,
            DEFAULT_DIRECTION,
            TWO,
        ],
    );
    e.set_global(PLAYER_CHARACTER, 0x9999u32);
    e.set_global(CASING_RANGE, 128.0f32);
    e.set_global(DEFAULT_DIRECTION, 0.0f32);
    e.set_global(DEFAULT_DIRECTION + 4, 0.0f32);
    e.set_global(DEFAULT_DIRECTION + 8, 1.0f32);
    returning(e, FIND_NODE_BY_NAME, 0x6000);

    returning(e, STRING_C_STR, 0xC0);
    e.register_double(FOLDED_GETTER, |_, _| Ret {
        eax: 0xC1,
        ..Ret::default()
    });
    let node_position = equipment_floats(e, &[10.0, 0.0, 0.0]);
    let camera_position = equipment_floats(e, &[9.0, 0.0, 0.0]);
    e.register_double(NODE_WORLD_TRANSLATION, move |_, a| Ret {
        eax: if a[0] == 0xC1 {
            camera_position
        } else {
            node_position
        },
        ..Ret::default()
    });
    returning(e, POINT_NEAR_NODE, within_range as u32);
    returning_float(e, VECTOR_LENGTH, 1.0);
    let rotation = equipment_floats(e, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    returning(e, NODE_WORLD_ROTATION, rotation);
    e.register_double(MATRIX_GET_COLUMN, |e, a| {
        e.mem.set_f32(a[2], 0.0);
        e.mem.set_f32(a[2] + 4, 0.0);
        e.mem.set_f32(a[2] + 8, 1.0);
        Ret::default()
    });
    returning_float(e, EQUIPMENT_RANDOM_FLOAT, 0.5);
    returning(e, MOBILE_GET_CHAR_CONTROLLER, 0);
    float_settings(
        e,
        &[
            (SETTING_GUN_SHELL_CAMERA_DISTANCE, 500.0),
            (SETTING_GUN_SHELL_DIRECTION_RANDOMIZE, 2.0),
            (SETTING_GUN_SHELL_EJECT_SPEED, 3.0),
            (SETTING_GUN_SHELL_ROTATE_RANDOMIZE, 0.5),
            (SETTING_GUN_SHELL_ROTATE_SPEED, 10.0),
            (SETTING_GUN_SHELL_LIFETIME, 4.0),
        ],
    );
    returning(e, EQUIPMENT_OPERATOR_NEW, 0x8888);
    returning(e, ACTOR_WORD_40, 0x40);
    let debris: EquipmentLog = Rc::new(RefCell::new(Vec::new()));
    let sink = debris.clone();
    e.register_double(DEBRIS_CONSTRUCT, move |_, a| {
        sink.borrow_mut().push(a.to_vec());
        Ret {
            eax: 0x9000,
            ..Ret::default()
        }
    });
    (actor, debris, path)
}

fn vector_helpers(e: &mut Engine) {
    e.register_double(VECTOR_SUBTRACT, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    e.register_double(VECTOR_ADD_ASSIGN, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, value);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(VECTOR_SCALE_ASSIGN, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) * f32::from_bits(a[1]);
            e.mem.set_f32(a[0] + 4 * i, value);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(EQUIPMENT_VECTOR_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(MATRIX_MULTIPLY_VECTOR, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
}

fn float_settings(e: &mut Engine, settings: &[(u32, f32)]) {
    let table: Vec<(u32, u32)> = settings
        .iter()
        .map(|(setting, value)| {
            let cell = e.mem.alloc(8);
            e.mem.set_f32(cell, *value);
            (*setting, cell)
        })
        .collect();
    e.register_double(SETTING_GET_FLOAT_POINTER, move |_, a| Ret {
        eax: table
            .iter()
            .find(|(setting, _)| *setting == a[0])
            .map(|(_, cell)| *cell)
            .unwrap_or_else(|| panic!("unexpected setting {:08x}", a[0])),
        ..Ret::default()
    });
}

fn equipment_floats(e: &mut Engine, values: &[f32]) -> u32 {
    let block = e.mem.alloc(4 * values.len() as u32);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_f32(block + 4 * i as u32, *v);
    }
    block
}

fn give_vtable(e: &mut Engine, object: u32, slots: &[(u32, u32)]) {
    let vtable = e.mem.alloc(0x800);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    e.mem.set_u32(object, vtable);
}

fn set_name(e: &mut Engine, node: u32, name: &str) {
    let t = text(e, name);
    e.mem.set_u32(node + 0x20, t.addr());
}

fn tint_engine(e: &mut Engine) -> Graph {
    engine(e);
    let g = graph(e);
    e.set_global(TINT_ALPHA, 0.5f32);
    e.register_double(SMART_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u(a[0])
    });
    e.register_double(SMART_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u(a[0])
    });
    e.register_double(SMART_POINTER_GET, |e, a| ret_u(e.mem.u32(a[0])));
    e.register_double(SMART_POINTER_RELEASE, |_, _| Ret::default());
    e.register_double(NI_OPERATOR_NEW, |e, a| ret_u(e.mem.alloc(a[0])));
    e.register_double(EFFECT_DATA_CONSTRUCT, |_, a| ret_u(a[0]));
    e.register_double(COLOUR_CONSTRUCT, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        ret_u(a[0])
    });
    e.register_double(GET_PROPERTY, |e, a| {
        assert_eq!(a[1], 3);
        ret_u(e.mem.u32(a[0] + 0x30))
    });
    e.register_double(DYNAMIC_CAST, |_, a| {
        assert_eq!(a[0], CAST_CLASS);
        ret_u(a[1])
    });
    e.register_double(SET_TEXTURE_EFFECT_DATA, |_, _| Ret::default());
    g
}

fn snap_world(e: &mut Engine, first: Arrays, second: Arrays) -> SnapWorld {
    engine(e);
    point_doubles(e);
    math_doubles(e);
    geometry_doubles(e);
    e.register_double(OPERATOR_NEW, |e, a| ret_u(e.mem.alloc(a[0])));
    e.register_double(VECTOR_CONSTRUCT, |_, _| Ret::default());
    e.register_double(TRANSFORM_POINTS, |e, a| {
        copy_words(e, a[2], a[1], 3 * a[0]);
        Ret::default()
    });
    let freed = Rc::new(RefCell::new(Vec::new()));
    {
        let freed = freed.clone();
        e.register_double(OPERATOR_DELETE, move |e, a| {
            freed.borrow_mut().push(a[0]);
            e.mem.free(a[0]);
            Ret::default()
        });
    }
    e.register_double(TRANSFORM_CONSTRUCT, |_, _| Ret::default());
    e.register_double(TRANSFORM_INVERT_NON_UNIFORM, |_, _| Ret::default());
    e.register_double(MATRIX_PRODUCT, |e, a| {
        for i in 0..9 {
            e.mem
                .set_f32(a[1] + 4 * i, if i % 4 == 0 { 1.0 } else { 0.0 });
        }
        ret_u(a[1])
    });
    e.register_double(FLOATS_NEAR, |_, a| {
        ret_u(((arg_f(a, 0) - arg_f(a, 1)).abs() <= arg_f(a, 2)) as u32)
    });
    let map: Rc<RefCell<BTreeMap<u32, [u32; 3]>>> = Rc::default();
    e.register_double(POINT_MAP_CONSTRUCT, |_, a| ret_u(a[0]));
    e.register_double(POINT_MAP_DESTRUCT, |_, _| Ret::default());
    {
        let map = map.clone();
        e.register_double(POINT_MAP_FIND, move |e, a| match map.borrow().get(&a[1]) {
            Some(value) => {
                for (i, w) in value.iter().enumerate() {
                    e.mem.set_u32(a[2] + 4 * i as u32, *w);
                }
                ret_u(1)
            }
            None => ret_u(0),
        });
    }
    {
        let map = map.clone();
        e.register_double(POINT_MAP_SET_AT, move |_, a| {
            map.borrow_mut().insert(a[1], [a[2], a[3], a[4]]);
            Ret::default()
        });
    }
    {
        let map = map.clone();
        e.register_double(POINT_MAP_FIRST, move |_, _| {
            ret_u(!map.borrow().is_empty() as u32)
        });
    }
    {
        let map = map.clone();
        e.register_double(POINT_MAP_NEXT, move |e, a| {
            let index = e.mem.u32(a[1]) - 1;
            let map = map.borrow();
            let (key, value) = map.iter().nth(index as usize).unwrap();
            e.mem.set_u32(a[2], *key);
            for (i, w) in value.iter().enumerate() {
                e.mem.set_u32(a[3] + 4 * i as u32, *w);
            }
            let next = if (index as usize) + 1 < map.len() {
                index + 2
            } else {
                0
            };
            e.mem.set_u32(a[1], next);
            Ret::default()
        });
    }
    e.register_double(GEOMETRY_DATA, |_, a| ret_u(a[0] + 0x1000));
    let changed = Rc::new(RefCell::new(Vec::new()));
    {
        let changed = changed.clone();
        e.register_double(MARK_AS_CHANGED, move |_, a| {
            changed.borrow_mut().push((a[0], a[1]));
            Ret::default()
        });
    }
    let first = geometry(e, first.0, first.1);
    let second = geometry(e, second.0, second.1);
    SnapWorld { first, second }
}

fn math_doubles(e: &mut Engine) {
    e.register_double(CRT_ARC_TANGENT, |_, a| ret_f(f64::take(a, &mut 0).atan()));
    e.register_double(CRT_FMOD, |_, a| {
        let mut i = 0;
        let x = f64::take(a, &mut i);
        let y = f64::take(a, &mut i);
        ret_f(x % y)
    });
    e.register_double(FLOAT_ABSOLUTE_VALUE, |_, a| ret_f(arg_f(a, 0).abs() as f64));
}

fn geometry_doubles(e: &mut Engine) {
    e.register_double(POINTS_FIRST, |e, a| ret_u(e.mem.u32(a[0] + 4)));
    e.register_double(POINTS_SECOND, |e, a| ret_u(e.mem.u32(a[0] + 8)));
    e.register_double(POINT_COUNT, |e, a| ret_u(e.mem.u32(a[0])));
    e.register_double(WORLD_TRANSFORM, |_, a| ret_u(a[0] + 0x68));
}

fn geometry(e: &mut Engine, points: &[[f32; 3]], vectors: &[[f32; 3]]) -> Ptr {
    let object = e.mem.alloc(0x68 + 0x34);
    e.mem.set_u32(object, points.len() as u32);
    let flat = |rows: &[[f32; 3]]| rows.iter().flatten().copied().collect::<Vec<f32>>();
    let point_block = floats(e, &flat(points));
    let v = floats(e, &flat(vectors));
    e.mem.set_u32(object + 4, point_block);
    e.mem.set_u32(object + 8, v);
    for (i, w) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .enumerate()
    {
        e.mem.set_f32(object + 0x68 + 4 * i as u32, *w);
    }
    p(object)
}

fn collision_engine(e: &mut Engine) -> Graph {
    engine(e);
    let g = graph(e);
    e.register_double(GET_BHK_COLLISION_OBJECT, |e, a| {
        ret_u(e.mem.u32(a[0] + 0x10))
    });
    g
}

fn save_stages() -> [StageSpec; 2] {
    [
        StageSpec {
            damage_stage: 2,
            percentage: 80,
            flags: 1,
            rate: 5,
            explosion: 0x5000,
            debris: 0x6000,
            count: 3,
            model: 0,
        },
        StageSpec {
            damage_stage: 4,
            percentage: 40,
            flags: 2,
            rate: 0,
            explosion: 0,
            debris: 0,
            count: 0,
            model: 0x7000,
        },
    ]
}

fn equipment_form_with_id(e: &mut Engine, id: u32) -> u32 {
    let form = e.mem.alloc(0x20);
    e.mem.set_u32(form + 0xC, id);
    form
}

fn log_of(e: &mut Engine) -> Vec<(u32, Vec<u32>)> {
    std::mem::take(e.call_log.as_mut().unwrap())
}

fn arithmetic_doubles(e: &mut Engine) {
    e.register_double(CLAMP_INT, |e, a| {
        let value = e.mem.i32(a[0]).clamp(a[1] as i32, a[2] as i32);
        e.mem.set_i32(a[0], value);
        Ret::default()
    });
    e.register_double(CLAMP_UINT, |e, a| {
        let value = e.mem.u32(a[0]).clamp(a[1], a[2]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
    e.register_double(ROUND_FLOAT, |_, a| f32::from_bits(a[0]).round().into_ret());
}

fn damage(e: &mut Engine, this: Ptr<BGSDestructibleObjectForm>, reference: u32, amount: f32) {
    e.call(0x0047_5b20, &args![this, reference, amount, 0u32]);
}

fn skip_engine(e: &mut Engine) -> (u32, u32, u32) {
    engine(e);
    name_doubles(e);
    e.register_double(WORD_AT_EIGHT, |e, a| ret_u(e.mem.u32(a[0] + 8)));
    e.register_double(IS_OF_CLASS, |e, a| {
        if a[1] == 0 {
            return ret_u(0);
        }
        match a[0] {
            FIRST_EXCLUDED_CLASS => ret_u(e.mem.u32(a[1] + 0x28)),
            SECOND_EXCLUDED_CLASS => ret_u(e.mem.u32(a[1] + 0x2c)),
            other => panic!("class {other:08x}"),
        }
    });
    let object = e.mem.alloc(0x60);
    let inner = e.mem.alloc(0x60);
    e.mem.set_u32(object + 8, inner);
    let context = e.mem.alloc(0x20);
    (object, inner, context)
}

fn name_doubles(e: &mut Engine) {
    e.register_double(NAME_HOLDER, |_, a| ret_u(a[0]));
    e.register_double(NAME_TEXT, |e, a| ret_u(e.mem.u32(a[0] + 0x20)));
    fn differ(e: &mut Engine, a: &[u32]) -> Ret {
        ret_u((constant_text(e, a[0]) != constant_text(e, a[1])) as u32)
    }
    e.register_double(STRING_COMPARE, differ);
    e.register_double(STRING_COMPARE_SECOND, differ);
    e.register_double(STRING_COMPARE_NO_CASE, |e, a| {
        let n = a[2] as usize;
        let x: String = constant_text(e, a[0])
            .to_lowercase()
            .chars()
            .take(n)
            .collect();
        let y: String = constant_text(e, a[1])
            .to_lowercase()
            .chars()
            .take(n)
            .collect();
        ret_u((x != y) as u32)
    });
}

fn constant_text(e: &Engine, address: u32) -> String {
    match address {
        SCABBARD_NAME => "Scb".into(),
        FADE_NODE_PREFIX => "FadeNode ".into(),
        EDITOR_MARKER_NAME => "EditorMarker".into(),
        ARROW_NAME => "Arrow".into(),
        _ => (0..)
            .map(|i| e.mem.u8(address + i))
            .take_while(|&b| b != 0)
            .map(char::from)
            .collect(),
    }
}

fn spread_world(e: &mut Engine) -> (Ptr, Ptr) {
    formula_engine(e);
    let actor = object(e, 0x400);

    let owner_table = FAKE_TABLE + 0x2000;
    let slots = {
        let mut slots = vec![0u32; 8];
        slots[2] = FAKE_SLOT_8;
        slots[3] = FAKE_SLOT_C;
        slots
    };
    e.put_vtable(owner_table, &slots);
    e.mem.set_u32(actor.addr() + 0xa4, owner_table);
    let weapon = object(e, 0x200);
    e.mem.set_u8(weapon.addr() + 0xf4, 3);
    e.set_global(SETTING_STANDING_SPREAD_PENALTY, 0.5f32);
    e.set_global(SETTING_WALKING_SPREAD_PENALTY, 1.0f32);
    e.set_global(SETTING_RUNNING_SPREAD_PENALTY, 2.0f32);
    e.set_global(SETTING_UNAIMED_SPREAD_PENALTY, 4.0f32);
    e.set_global(SETTING_CRIPPLED_ARMS_2H_SPREAD_PENALTY, 8.0f32);
    e.set_global(SETTING_CRIPPLED_ARMS_1H_SPREAD_PENALTY, 16.0f32);
    e.set_global(SETTING_CRIPPLED_ARM_2H_SPREAD_PENALTY, 32.0f32);
    e.set_global(SETTING_CRIPPLED_ARM_1H_SPREAD_PENALTY, 64.0f32);
    e.set_global(SETTING_WOBBLE_TO_SKILL_CONVERSION, 0.5f32);
    e.set_global(SETTING_MIN_GUN_SPREAD_VALUE, 0.25f32);
    returns_u32(e, FAKE_SLOT_8, 0);
    set_owner_values(e, &[(0x1b, 100.0), (0x1c, 100.0), (0x19, 100.0)]);
    returns_f32(e, ACTOR_VALUE_GET_BY_INDEX, 0.0);
    returns_u32(e, WEAPON_GET_FIELD_19C, 0);
    returns_u32(e, WEAPON_GET_SKILL, 0x20);
    returns_u32(e, ACTOR_VALUE_GET_INT_BY_INDEX, 0);
    returns_u32(e, WEAPON_GET_FIELD_8D8160, 0);
    arithmetic_doubles(e);
    e.register_double(HANDLE_ENTRY_POINT, |_, _| Ret::default());

    (actor, weapon)
}

fn components(e: &mut Engine, race: u32) {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 8, 0x0f4c_0008);
    e.mem.set_u32(vtable + 0xc, 0x0f4c_000c);
    e.mem.set_u32(vtable + 0x14, 0x0f4c_0014);
    e.mem.set_u32(vtable + 0x18, 0x0f4c_0018);
    e.register_double(0x0f4c_000c, |e, a| {
        save_copy_compare_ret(u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)))
    });
    e.register_double(0x0f4c_0014, |_, a| save_copy_compare_ret(a[0] + 1));
    e.register_double(0x0f4c_0008, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(0x0f4c_0018, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    let mut at = vec![0x74u32, 0x80, 0x3c8, 0x3e0];
    for sex in 0..2u32 {
        for part in 0..8u32 {
            at.push(0xb0 + sex * 0xc0 + part * 0x18);
            at.push(0x230 + sex * 0x60 + part * 0xc);
        }
        for part in 0..3u32 {
            at.push(0x2f0 + sex * 0x24 + part * 0xc);
            at.push(0x338 + sex * 0x48 + part * 0x18);
        }
    }
    for offset in at {
        e.mem.set_u32(race + offset, vtable);
    }
}

fn save_copy_compare_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn color(e: &mut Engine) -> Ptr {
    p(floats(e, &[1.0, 0.5, 0.25, 0.75]))
}

fn race_calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, w)| w.clone())
        .collect()
}

fn init_rig(e: &mut Engine, flag_set: bool) -> u32 {
    impact_engine(e);
    e.register_double(FORM_FLAG_8_SET, move |_, _| flag_set.into_ret());
    e.register_double(SET_FORM_FLAG_8, |_, _| Ret::default());
    e.register_double(GET_FILE, |_, _| 0x0777u32.into_ret());
    e.register_double(ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });

    e.register_double(LOOKUP_FORM, |_, a| {
        if a[0] & 0xf == 1 {
            0u32.into_ret()
        } else {
            (a[0] + 0x0900_0000).into_ret()
        }
    });
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(FORM_ID, |_, _| 0x4444u32.into_ret());
    e.register_double(LOG, |_, _| Ret::default());
    e.put_vtable(0x0f00_f000, &[0; 0x4d]);
    e.mem.set_u32(0x0f00_f130, 0x0f00_f400);
    e.register_double(0x0f00_f400, |_, _| 0x0abc_0000u32.into_ret());
    let this = e.mem.alloc(0x4c);
    e.mem.set_u32(this, 0x0f00_f000);
    e.mem.set_u32(this + 0x1c, 0x20);
    e.mem.set_u32(this + 0x1c + 11 * 4, 0x31);
    this
}

fn map_doubles(e: &mut Engine) -> Maps {
    let maps: Maps = Rc::new(RefCell::new(BTreeMap::new()));
    let m = maps.clone();
    e.register_double(MAP_FIRST, move |_, a| {
        n085_ret(u32::from(
            m.borrow().get(&a[0]).is_some_and(|v| !v.is_empty()),
        ))
    });
    let m = maps.clone();
    e.register_double(MAP_NEXT, move |e, a| {
        let at = e.mem.u32(a[1]) as usize - 1;
        let pairs = m.borrow()[&a[0]].clone();
        e.mem.set_u32(a[2], pairs[at].0);
        e.mem.set_u32(a[3], pairs[at].1);
        let next = if at + 1 < pairs.len() {
            at as u32 + 2
        } else {
            0
        };
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    let m = maps.clone();
    e.register_double(MAP_COUNT, move |_, a| {
        n085_ret(m.borrow().get(&a[0]).map_or(0, |v| v.len() as u32))
    });
    let m = maps.clone();
    e.register_double(MAP_REMOVE_ALL, move |_, a| {
        m.borrow_mut().insert(a[0], vec![]);
        Ret::default()
    });
    let m = maps.clone();
    e.register_double(MAP_SET_AT, move |_, a| {
        m.borrow_mut().entry(a[0]).or_default().push((a[1], a[2]));
        Ret::default()
    });
    let m = maps.clone();
    e.register_double(MAP_LOOKUP, move |e, a| {
        if let Some(&(_, v)) = m.borrow()[&a[0]].iter().find(|p| p.0 == a[1]) {
            e.mem.set_u32(a[2], v);
        }
        Ret::default()
    });
    maps
}

fn n085_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn gf_handlers(e: &mut Engine, word: u32, answer: bool) {
    use engine_core::extend::{Owner, SiteSlot};
    e.map(GF_ASKED, 0x1000);
    e.mem.set_u32(GF_ASKED + 8, u32::from(answer));
    e.mem.set_u32(GF_ASKED + 12, u32::from(answer));
    e.on_site(SiteSlot::new(Owner::Jip, 0x0052_51a3), |e, a| {
        assert!(a.is_empty());
        e.mem.set_u32(GF_ASKED, e.mem.u32(GF_ASKED) + 1);
        (e.mem.u32(GF_ASKED + 8) != 0).then_some(1)
    });
    e.on_site(SiteSlot::new(Owner::Jip, 0x0052_48ef), |e, a| {
        assert!(a.is_empty());
        e.mem.set_u32(GF_ASKED + 4, e.mem.u32(GF_ASKED + 4) + 1);
        (e.mem.u32(GF_ASKED + 12) != 0).then_some(1)
    });
    e.set_jip_patches(word);
}

fn slot_tree(e: &mut Engine, g: &Graph, slot_word: u32) -> (u32, u32) {
    let accepted = property_of_kind(e, 3);
    let rejected = property_of_kind(e, 0xd);
    let deep = graph_node(e, g, &[]);
    e.mem.set_u32(deep + slot_word, 1);
    e.mem.set_u32(deep + 0x30, accepted);
    let first = graph_node(e, g, &[deep]);
    e.mem.set_u32(first + slot_word, 1);
    e.mem.set_u32(first + 0x30, accepted);
    let second = graph_node(e, g, &[]);
    e.mem.set_u32(second + slot_word, 1);
    e.mem.set_u32(second + 0x30, rejected);
    let third = graph_node(e, g, &[]);
    e.mem.set_u32(third + slot_word, 1);
    let root = graph_node(e, g, &[first, 0, second, third]);
    (root, accepted)
}

fn graph_node(e: &mut Engine, g: &Graph, kids: &[u32]) -> u32 {
    let node = e.mem.alloc(0x60);
    e.mem.set_u32(node, GRAPH_TABLE);
    if !kids.is_empty() {
        g.children.borrow_mut().insert(node, kids.to_vec());
    }
    node
}

fn node_doubles(e: &mut Engine) {
    e.register_double(NODE_CONTAINER, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register_double(GET_CHILD_COUNT, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(GET_CHILD_AT, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register_double(CHECKED_CAST, |e, a| {
        let bit = match a[0] {
            0x0120_2e7c => 1,
            0x0120_2e84 => 2,
            _ => 4,
        };
        ret((e.mem.u32(a[1] + 0x20) & bit != 0) as u32)
    });
    e.register_double(RANGE_NODE_SET_CURRENT, |e, a| ret(e.mem.u32(a[0] + 0x24)));
    e.register_double(GET_TRANSFORM, |_, a| ret(a[0] + 0x30));
    e.register_double(GET_TRANSLATION, |_, a| ret(a[0] + 0x80));
    e.register_double(GET_REFERENCE_WORD, |_, _| ret(0x1234));
    e.register_double(GET_SCALE, |_, _| 1.5f32.into_ret());
}

fn save_engine(e: &mut Engine, swapped: u32) {
    destructible_engine(e);
    memory_doubles(e);
    let chunks: Rc<RefCell<Vec<WrittenChunk>>> = Rc::default();
    let sink = chunks.clone();
    e.register_double(0x0048_5990, move |e, a| {
        sink.borrow_mut().push((a[0], e.mem.bytes(a[1], a[2])));
        Ret::default()
    });
    let sink = chunks.clone();
    e.register_double(0x0048_56d0, move |_, a| {
        sink.borrow_mut().push((a[0], vec![]));
        Ret::default()
    });
    e.register_double(IS_SWAPPED_BYTE_ORDER, move |_, _| ret(swapped));
    e.register_double(GET_FORM_ID, |_, a| ret(a[0] | 0x0100_0000));
    noop(e, &[0x0050_3210, 0x0040_1080, 0x0048_a520]);
}

fn muzzle_doubles(e: &mut Engine) -> (u32, u32, u32) {
    let position = e.mem.alloc(12);
    for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, v);
    }
    let translation = e.mem.alloc(12);
    for (i, v) in [7.0f32, 8.0, 9.0].into_iter().enumerate() {
        e.mem.set_f32(translation + 4 * i as u32, v);
    }
    returning(e, EQUIPMENT_REFERENCE_POSITION, position);
    returning(e, NODE_WORLD_TRANSLATION, translation);
    map_pages(e, &[PLAYER_CHARACTER]);
    e.set_global(PLAYER_CHARACTER, 0x9999u32);
    let result = e.mem.alloc(12);
    (position, translation, result)
}

fn texture_named(e: &mut Engine, name: &str, class: bool) -> u32 {
    let table = 0x0300_6200;
    if !e.mem.is_mapped(table) {
        e.put_vtable(table, &[0u32; 40]);
        e.mem.set_u32(table + 0x9c, 0x0300_6210);
        e.register_double(0x0300_6210, |e, a| ret_u(e.mem.u32(a[0] + 8)));
    }
    let texture = e.mem.alloc(0x20);
    e.mem.set_u32(texture, table);
    let holder = e.mem.alloc(8);
    let t = text(e, name);
    e.mem.set_u32(holder, t.addr());
    e.mem.set_u32(texture + 8, holder);
    e.mem.set_u32(texture + 0x10, class as u32);
    texture
}

fn make_reference(e: &mut Engine, three_d: u32, health: f32) -> u32 {
    let reference = destructible_object_with_vtable(
        e,
        0x200,
        &[
            (0x1d0, REFERENCE_GET_3D),
            (0x100, REFERENCE_IS_ACTOR),
            (0x224, REFERENCE_SLOT_224),
            (0x1f4, REFERENCE_POSITION),
            (0x48, REFERENCE_NOOP),
            (0x1cc, REFERENCE_NOOP),
            (0x338, REFERENCE_SLOT_338),
            (0x144, REFERENCE_SLOT_144),
        ],
    );
    e.mem.set_u32(reference + 0x150, three_d);
    for i in 0..3u32 {
        e.mem
            .set_f32(reference + 0x160 + 4 * i, 10.0 * (i + 1) as f32);
    }
    e.mem.set_f32(reference + 0x180, health);
    reference
}

fn take_log(e: &mut Engine) -> Vec<(u32, Vec<u32>)> {
    e.call_log.take().unwrap_or_default()
}

fn g16_player_casing(word: u32, answer: bool) -> (f32, Vec<Vec<u32>>, usize, u32) {
    let mut e = Engine::new();
    let w = weapon(&mut e);
    let (actor, debris, _) = casing_scene(&mut e, true);
    e.set_global(PLAYER_CHARACTER, actor);
    returning(&mut e, PLAYER_GET_CURRENT_3D, 0x5000);
    let biped = recording(&mut e, PLAYER_BIPED_FLAG);
    map_pages(&mut e, &[NODE_FILTER, TWO]);
    e.set_global(TWO, 2.0f32);
    e.register_double(MIN_FLOAT, |_, a| Ret {
        st0: f32::from_bits(a[0]).min(f32::from_bits(a[1])) as f64,
        ..Ret::default()
    });
    let finish = recording(&mut e, DEBRIS_FINISH);
    gf_handlers(&mut e, word, answer);
    e.call(0x0052_4db0, &args![w, actor]);
    let lifetime = f32::from_bits(debris.borrow()[0][2]);
    let finished = finish.borrow().clone();
    let tests = biped.borrow().len();
    (lifetime, finished, tests, e.mem.u32(GF_ASKED))
}

fn weapon(e: &mut Engine) -> Ptr<TesObjectWeap> {
    e.new_object()
}

fn form_type_double(e: &mut Engine) {
    e.register_double(GET_FORM_TYPE, |e, a| ret(e.mem.u8(a[0] + 4) as u32));
    e.register_double(GET_COMPONENT_DATA, |e, a| ret(e.mem.u32(a[0] + 4)));
}

fn tint_tree(e: &mut Engine, g: &Graph) -> (u32, u32, u32) {
    let first = graph_node(e, g, &[]);
    let second = graph_node(e, g, &[]);
    let root = graph_node(e, g, &[first, second]);
    e.mem.set_u32(root + 0x30, 0x1001);
    e.mem.set_u32(first + 0x30, 0x1002);
    (root, first, second)
}

fn give_model_path(e: &mut Engine, weapon: u32, offset: u32, text: &[u8]) {
    let model = weapon + offset;
    give_vtable(e, model, &[(MODEL_GET_MODEL_SLOT, 0x00dd_0014)]);
    let buffer = e.mem.alloc(16);
    e.mem.set_cstr(buffer, text);
    e.mem.set_u32(model + 0x10, buffer);
}

fn quiet(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn make_component(
    e: &mut Engine,
    health: u32,
    stages: &[StageSpec],
) -> (Ptr<BGSDestructibleObjectForm>, Ptr<DestructibleObjectData>) {
    let component: Ptr<BGSDestructibleObjectForm> = e.new_object();
    let data: Ptr<DestructibleObjectData> = e.new_object();
    e.set(component, BGSDestructibleObjectForm::pData, data);
    e.set(data, DestructibleObjectData::iHealth, health);
    e.set(data, DestructibleObjectData::cNumStages, stages.len() as u8);
    let array = e.mem.alloc(4 * stages.len() as u32 + 4);
    e.set(data, DestructibleObjectData::pStagesArray, Ptr::new(array));
    for (i, spec) in stages.iter().enumerate() {
        let stage: Ptr<DestructibleObjectStage> = e.new_object();
        e.set(
            stage,
            DestructibleObjectStage::cModelDamageStage,
            spec.damage_stage,
        );
        e.set(
            stage,
            DestructibleObjectStage::cHealthPercentage,
            spec.percentage,
        );
        e.set(stage, DestructibleObjectStage::cFlags, spec.flags);
        e.set(
            stage,
            DestructibleObjectStage::iSelfDamagePerSecond,
            spec.rate,
        );
        e.set(
            stage,
            DestructibleObjectStage::pExplosion,
            Ptr::new(spec.explosion),
        );
        e.set(
            stage,
            DestructibleObjectStage::pDebris,
            Ptr::new(spec.debris),
        );
        e.set(stage, DestructibleObjectStage::iDebrisCount, spec.count);
        e.set(
            stage,
            DestructibleObjectStage::pReplacementModel,
            Ptr::new(spec.model),
        );
        e.mem.set_u32(array + 4 * i as u32, stage.addr());
    }
    (component, data)
}

fn actor_with_items(e: &mut Engine, ammo_item: u32, weapon_item: u32) -> (u32, u32) {
    let actor = e.mem.alloc(0x800);
    let process = e.mem.alloc(0x10);
    give_vtable(
        e,
        process,
        &[
            (PROCESS_AMMO_ITEM_SLOT, 0x00dd_014c),
            (PROCESS_WEAPON_ITEM_SLOT, 0x00dd_0148),
        ],
    );
    returning(e, 0x00dd_014c, ammo_item);
    returning(e, 0x00dd_0148, weapon_item);
    e.register_double(ACTOR_PROCESS, move |_, _| Ret {
        eax: process,
        ..Ret::default()
    });
    (actor, process)
}

fn init_engine(e: &mut Engine) {
    destructible_engine(e);
    model_doubles(e);
    e.register_double(0x0048_4e60, |_, _| ret(0x9000));

    e.register_double(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id + 0x1000);
        Ret::default()
    });

    e.register_double(0x0048_39c0, |_, a| {
        ret(if a[0] & 0x20 != 0 { 0 } else { a[0] })
    });
    e.register_double(DESTRUCTIBLE_DYNAMIC_CAST, |_, a| ret(a[0]));
    e.register_double(0x0047_4cb0, |e, a| ret(e.mem.u32(a[0] + OWNER_NAME_FLAG)));
    e.register_double(GET_FORM_ID, |_, _| ret(0xabcdef));
    e.register_double(FORM_SLOT_NAME, |_, _| ret(0x4444));
    e.register_double(GET_FORM_TYPE, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u8(a[0] + 4) as u32
        })
    });
    e.register_double(0x005f_0b00, |_, _| ret(777));
    noop(e, &[DESTRUCTIBLE_LOG_MESSAGE, 0x0048_aa80]);
}

fn damage_engine(e: &mut Engine) {
    destructible_engine(e);
    node_doubles(e);
    reference_doubles(e);
    noop(
        e,
        &[
            REFERENCE_TEST_A,
            REFERENCE_TEST_B,
            NODE_HOLDER_DESTROY,
            0x005a_a500,
            0x0048_4530,
            0x0048_4650,
            0x009b_c8f0,
            0x005a_c750,
            MAP_SET_AT,
            MAP_REMOVE_AT,
            SPAWN_DEBRIS,
            CREATE_EXPLOSION,
            0x0057_a3c0,
            0x0047_78a0,
            0x009a_54a0,
            0x009a_51e0,
        ],
    );
    e.register_double(NODE_HOLDER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(POINTER_GET, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x0043_fcd0, |e, a| ret(e.mem.u32(a[0] + 0x150)));
    e.register_double(0x0047_7a50, |_, _| (-1.0f32).into_ret());
    e.register_double(0x0047_7970, |_, _| (-1.0f32).into_ret());
    e.register_double(SETTING_POINTER, |_, a| ret(a[0]));
    e.register_double(0x0082_5c00, |_, _| ret(0x7777));
    e.set_global(0x011c_e720, 1.0f32);
    e.set_global(0x011c_f1b0, 2.0f32);
    e.set_global(0x011c_eabc, 100.0f32);
    e.set_global(0x011c_e1b8, 5.0f32);
    e.set_global(0x011c_ef20, 9.0f32);
}

fn resolve_rig(e: &mut Engine) -> (u32, u32) {
    let this = e.mem.alloc(0x1c);
    e.mem.set_u32(this + 4, 0x10);
    e.mem.set_u32(this + 0xc, 0x30);
    e.register_double(WEATHER_GET_FILE, |_, _| 0x0777u32.into_ret());

    e.register_double(WEATHER_ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id + 0x0100_0000);
        Ret::default()
    });
    e.register_double(WEATHER_LOOKUP_FORM, |_, a| {
        if a[0] & 0xff == 0x10 {
            (0x0900_0000 + a[0]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register_double(WEATHER_DYNAMIC_CAST, |_, a| {
        if a[0] == 0 {
            0u32.into_ret()
        } else {
            (a[0] + 4).into_ret()
        }
    });
    e.register_double(WEATHER_LOG, |_, _| Ret::default());
    e.register_double(NAME_LENGTH, |_, _| 3u32.into_ret());
    e.register_double(WEATHER_FORM_ID, |_, _| 0x0abcu32.into_ret());
    e.put_vtable(0x0f00_4000, &[0; 0x4d]);
    e.mem.set_u32(0x0f00_4130, 0x0f00_4500);
    e.register_double(0x0f00_4500, |_, _| 0x0f00_7000u32.into_ret());
    let owner = e.mem.alloc(0x18);
    e.mem.set_u32(owner, 0x0f00_4000);

    (this, owner)
}

fn form(e: &mut Engine, id: u32) -> u32 {
    let form = e.mem.alloc(0x18);
    e.mem.set_u32(form + 0xc, id);
    form
}

fn n045_engine(e: &mut Engine) {
    e.register_double(LIST_ITEM, |_, a| a[0].into_ret());
    e.register_double(NODE_FOLLOWING, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_COUNT, |e, a| {
        let mut node = a[0];
        let mut n = 0u32;
        while node != 0 {
            if e.mem.u32(node) != 0 {
                n += 1;
            }
            node = e.mem.u32(node + 4);
        }
        n.into_ret()
    });
    for addr in [
        START_FORM,
        CLOSE_FORM,
        TEXTURE_SAVE,
        MODEL_SAVE,
        ADD_WORD_CHUNK,
        ADD_CHUNK_ARRAY,
        ADD_CHUNK_ARRAY_OV2,
        ADD_CHUNK_DATA,
        IMAGE_SPACE_PARAMETERS_ENDIAN,
        SWAP_SOUND,
        COPY_ALL_COMPONENTS,
        MEMCPY,
        LIST_REMOVE_ALL,
        APPEND_RACE_ENTRY,
    ] {
        e.register_double(addr, ok);
    }
    e.register_double(FORM_ID, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(MEMCMP, |e, a| {
        u32::from(e.mem.bytes(a[0], a[2]) != e.mem.bytes(a[1], a[2])).into_ret()
    });
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn set_rolls(e: &mut Engine, rolls: &[u32]) {
    let mut queue = Vec::from(rolls).into_iter();
    e.register_double(RANDOM, move |_, _| {
        queue
            .next()
            .expect("the code rolled more often than the test queued")
            .into_ret()
    });
}

fn swap_engine(e: &mut Engine) {
    language_state_engine(e);
    for (i, name) in ["PC", "X360", "PS3", "Other"].iter().enumerate() {
        let t = text(e, name);
        e.mem.set_u32(PLATFORM_NAMES + 4 * i as u32, t.addr());
    }
    for (i, name) in ["ENGLISH", "FRENCH", "GERMAN", "ITALIAN", "SPANISH"]
        .iter()
        .enumerate()
    {
        let t = text(e, name);
        e.mem.set_u32(LANGUAGE_NAMES + 4 * i as u32, t.addr());
    }
    e.register_double(CURRENT_LANGUAGE_WORKER, |_, _| ret_u(2));
    e.register_double(STRING_LENGTH, |e, a| ret_u(e.mem.cstr(a[0]).len() as u32));
    e.register_double(STRING_CONCAT, |e, a| {
        let used = e.mem.cstr(a[0]).len() as u32;
        let source = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0] + used, &source);
        ret_u(0)
    });
    e.register_double(CRT_MEMCPY_S, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        ret_u(0)
    });
}

fn language_state_engine(e: &mut Engine) {
    engine(e);
    e.map(0x011d_8000, 0x1000);
}

fn limit_explosion(e: &mut Engine, radius: f32, other: f32) -> u32 {
    let explosion = e.mem.alloc(0x120);
    e.mem.set_f32(explosion + 0x7c, radius);
    e.mem.set_u8(explosion + 0x100, 1);
    e.mem.set_f32(explosion + 0x110, other);
    explosion
}

fn race_object(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    e.mem.set_u32(p, VTABLE);
    p
}

fn measured_engine(e: &mut Engine) -> Graph {
    let g = collision_engine(e);
    e.register_double(COLLISION_OBJECT_OWNER, |_, a| ret_u(a[0]));
    e.register_double(BODY_OF_OBJECT, |_, a| ret_u(a[0]));
    e.register_double(BODY_VALUE, |e, a| ret_f(e.mem.f32(a[0] + 0x14) as f64));
    g
}

fn set_at(e: &mut Engine, map: u32, key: u32, words: [u32; 3]) {
    e.call(
        0x004b_9a20,
        &args![p(map), key, words[0], words[1], words[2]],
    );
}

fn map_engine(e: &mut Engine) -> u32 {
    engine(e);
    e.register_double(0x0300_6300, |_, a| ret_u(a[1] % 4));
    e.register_double(0x0300_6310, |_, a| ret_u((a[1] == a[2]) as u32));
    e.register_double(0x0300_6320, |e, _| ret_u(e.mem.alloc(0x14)));
    e.put_vtable(
        0x0300_6340,
        &[0, 0x0300_6300, 0x0300_6310, 0x004b_9ca0, 0, 0x0300_6320],
    );
    let map = e.mem.alloc(0x10);
    let table = e.mem.alloc(16);
    e.mem.set_u32(map, 0x0300_6340);
    e.mem.set_u32(map + 4, 4);
    e.mem.set_u32(map + 8, table);
    map
}

fn set_list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

fn limit_engine(e: &mut Engine) {
    destructible_engine(e);

    e.register_double(0x0047_7950, |e, a| ret(e.mem.u8(a[0] + 0x100) as u32));
    e.register_double(0x006a_78f0, |e, a| e.mem.f32(a[0] + 0x110).into_ret());
}

fn run(e: &mut Engine, addr: u32, words: &[u32]) -> (Ret, Log) {
    e.call_log = Some(vec![]);
    let r = e.call(addr, words);
    (r, std::mem::take(e.call_log.as_mut().unwrap()))
}

fn marker_engine(e: &mut Engine) -> Graph {
    engine(e);
    e.map(MARKER_ROOT & !0xfff, 0x1000);
    let g = graph(e);
    name_doubles(e);
    e.register_double(EXTRA_DATA_NAME, |_, _| ret_u(0x77));
    e.register_double(GET_EXTRA_DATA, |e, a| {
        assert_eq!(a[1], 0x77);
        ret_u(e.mem.u32(a[0] + 0x2c))
    });
    e.register_double(EXTRA_DATA_TEST, |_, a| {
        assert_eq!(a[1], 0x20);
        ret_u((a[0] == 0x2222) as u32)
    });
    e.register_double(GET_CONTROLLER, |e, a| {
        assert_eq!(a[1], MARKER_CONTROLLER_CLASS);
        ret_u(e.mem.u32(a[0] + 0x24))
    });
    e.register_double(MARKER_VALUE, |e, a| ret_u(e.mem.u32(a[0])));
    e.register_double(WORD_AT_0X18, |e, a| ret_u(e.mem.u32(a[0] + 0x18)));
    e.set_global(MARKER_WORD_A, 0xa);
    e.set_global(MARKER_WORD_B, 0xb);
    e.set_global(MARKER_WORD_C, 0xc);
    e.set_global(MARKER_WORD_D, 0xd);
    g
}

fn base_spec() -> StageSpec {
    StageSpec {
        damage_stage: 1,
        percentage: 50,
        flags: 1,
        rate: 3,
        explosion: 0x5000,
        debris: 0x6000,
        count: 2,
        model: 0,
    }
}

fn save_copy_compare_copy_engine(e: &mut Engine) {
    list_doubles(e);
    e.register_double(RT_DYNAMIC_CAST, |_, a| save_copy_compare_ret(a[0]));
    save_copy_compare_quiet(e, &[COPY_ALL_COMPONENTS, SET_TEXTURE_NAME, COPY_FACE_COORD]);
    e.register_double(VOICE_TYPE, |e, a| {
        save_copy_compare_ret(e.mem.u32(a[0] + 0x4fc + 4 * a[1]))
    });
    e.register_double(FLOAT_60, |e, a| Ret {
        st0: x87_load32(e.mem.u32(a[0] + 0x60 + 4 * a[1])),
        ..Ret::default()
    });
    e.register_double(FLOAT_68, |e, a| Ret {
        st0: x87_load32(e.mem.u32(a[0] + 0x68 + 4 * a[1])),
        ..Ret::default()
    });
    e.register_double(ATTRIBUTES, |_, a| save_copy_compare_ret(a[0] + 0x74));
    e.register_double(WORD_70, |e, a| {
        save_copy_compare_ret(e.mem.u32(a[0] + 0x70))
    });
    e.register_double(WORD_4F8, |e, a| {
        save_copy_compare_ret(u32::from(e.mem.u16(a[0] + 0x4f8)))
    });
    e.register_double(PATH_TEXT, |_, a| save_copy_compare_ret(a[0] + 1));
    e.register_double(LIST_CLEAR, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register_double(APPEND_RACE_ENTRY, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) == 0 {
            e.mem.set_u32(node, item);
            return Ret::default();
        }
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let new = e.mem.alloc(8);
        e.mem.set_u32(new, item);
        e.mem.set_u32(node + 4, new);
        Ret::default()
    });
    e.register_double(RACE_FACE_COORD, |_, a| {
        save_copy_compare_ret(a[0] + 0x100 + a[1])
    });
    e.map(DEFAULT_A0 & !0xfff, 0x1000);
    e.map(DEFAULT_A4 & !0xfff, 0x1000);
    e.map(ZERO_DOUBLE & !0xfff, 0x1000);
    e.set_global::<u32>(DEFAULT_A0, 5.0f32.to_bits());
    e.set_global::<u32>(DEFAULT_A4, 3.0f32.to_bits());
}

fn save_copy_compare_quiet(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        e.register_double(*a, |_, _| Ret::default());
    }
}

fn list_doubles(e: &mut Engine) {
    e.register_double(HAIR_LIST, |_, a| save_copy_compare_ret(a[0] + 8));
    e.register_double(EYE_LIST, |_, a| save_copy_compare_ret(a[0] + 0x10));
    e.register_double(NODE_DATA, |_, a| save_copy_compare_ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| save_copy_compare_ret(e.mem.u32(a[0] + 4)));
    e.register_double(LIST_COUNT, |e, a| {
        let (mut node, mut n) = (a[0], 0);
        while node != 0 {
            n += u32::from(e.mem.u32(node) != 0);
            node = e.mem.u32(node + 4);
        }
        save_copy_compare_ret(n)
    });
    e.register_double(FORM_ID, |e, a| save_copy_compare_ret(e.mem.u32(a[0] + 0xc)));
}

fn copy_engine(e: &mut Engine) {
    destructible_engine(e);
    memory_doubles(e);
    model_doubles(e);
    e.register_double(DESTRUCTIBLE_DYNAMIC_CAST, |_, a| ret(a[0]));
    e.register_double(GET_COMPONENT_DATA, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(0x0052_8cb0, |_, _| Ret::default());
    e.register_double(0x0047_5220, |_, _| Ret::default());
    e.register_double(0x0047_52e0, |_, _| Ret::default());
}

fn init_item_doubles(e: &mut Engine) {
    equipment_quiet(
        e,
        &[
            BIPED_MODEL_LIST_INIT_ITEM,
            SCRIPTABLE_FORM_INIT_ITEM,
            ENCHANTABLE_FORM_INIT_ITEM,
            AMMO_FORM_INIT_ITEM,
            DESTRUCTIBLE_FORM_INIT_ITEM,
            MODEL_TEXTURE_SWAP_INIT_ITEM,
            REPAIR_ITEM_LIST_INIT_ITEM,
            PICKUP_PUTDOWN_SOUNDS_INIT_ITEM,
            FORM_SET_FLAG_8,
            SET_SCOPE_EFFECT,
            SET_VATS_SPECIAL_EFFECT,
        ],
    );
    returning(e, FORM_FLAG_8_TEST, 0);
    returning(e, GET_PROJECTILE, 0);
    returning(e, GET_SCOPE_EFFECT, 0);
    returning(e, GET_CRITICAL_EFFECT, 0);
    returning(e, GET_VATS_SPECIAL_EFFECT, 0);
    returning(e, FORM_GET_FILE, 0x7000);

    e.register_double(FORM_ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });

    e.register_double(EQUIPMENT_LOOKUP_FORM, |_, a| Ret {
        eax: a[0] + 0x1000,
        ..Ret::default()
    });
    e.register_double(EQUIPMENT_RT_DYNAMIC_CAST, |_, a| Ret {
        eax: if a[0] & 0xFF == 0xFF { 0 } else { a[0] },
        ..Ret::default()
    });
    form_id_getter(e);
    equipment_quiet(e, &[EQUIPMENT_LOG_MESSAGE]);

    map_pages(e, &[EQUIPMENT_ZERO, 0x6000]);
    returning(e, SETTING_VALUE_POINTER, 0x6000);
}

fn form_of_type(e: &mut Engine, form_type: u8) -> u32 {
    let form = e.mem.alloc(0x200);
    e.mem.set_u8(form + 4, form_type);
    form
}

fn measured(e: &mut Engine, value: f32) -> u32 {
    let object = e.mem.alloc(0x20);
    e.mem.set_f32(object + 0x14, value);
    object
}

fn prepare_jam_multipliers_read_the_tables(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    for index in 0..10u32 {
        let jam_setting = 0x011c_e000 + 0x100 + 4 * index;
        let reload_setting = 0x011c_e000 + 0x200 + 4 * index;
        e.mem.set_u32(JAM_SETTING_TABLE + 4 * index, jam_setting);
        e.mem
            .set_u32(RELOAD_JAM_SETTING_TABLE + 4 * index, reload_setting);
        e.set_global(jam_setting, (index + 1) as f32 / 10.0);
        e.set_global(reload_setting, 0.5 + index as f32);
    }
    if stage == 0 {
        return args![0i32].to_vec();
    }

    e.call(0x0064_77b0, &args![0i32]);
    if stage == 1 {
        return args![9i32].to_vec();
    }

    e.call(0x0064_77b0, &args![9i32]);
    if stage == 2 {
        return args![10i32].to_vec();
    }

    e.call(0x0064_77b0, &args![10i32]);
    if stage == 3 {
        return args![-1i32].to_vec();
    }

    e.call(0x0064_77b0, &args![-1i32]);
    if stage == 4 {
        return args![0i32].to_vec();
    }

    e.call(0x0064_77e0, &args![0i32]);
    if stage == 5 {
        return args![9i32].to_vec();
    }

    e.call(0x0064_77e0, &args![9i32]);
    args![10i32].to_vec()
}

fn prepare_endian_swaps_the_forty_four_words_in_order(e: &mut Engine) -> Vec<u32> {
    equipment_quiet(e, &[SWAP_WORD_IN_PLACE]);
    let data = Ptr::<ObjWeap>::new(0x1000);
    args![data].to_vec()
}

fn prepare_getters_and_setters_check_their_ranges(e: &mut Engine, stage: u32) -> Vec<u32> {
    save_copy_compare_copy_engine(e);
    let this = race(e);
    components(e, this);
    e.mem.set_u32(this + 0x98, 0x98);
    e.mem.set_u8(this + 0x9d, 0x9d);
    e.call(0x0061_30c0, &args![this, 3u32]);
    e.call(0x0061_3100, &args![this, 1u32]);
    e.call(0x0061_3870, &args![this, 1u32]);
    e.mem.set_u32(this + 0xa0, f32::NAN.to_bits());
    e.call(0x0061_3120, &args![this]);
    e.mem.set_u32(this + 0xa0, 0.5f32.to_bits());
    e.call(0x0061_3120, &args![this]);
    e.mem.set_u32(this + 0xa4, (-1.0f32).to_bits());
    e.call(0x0061_3160, &args![this]);
    if stage == 0 {
        return args![this, 1u32, 7u32, 0x51u32].to_vec();
    }

    e.call(0x0061_39b0, &args![this, 1u32, 7u32, 0x51u32]);
    if stage == 1 {
        return args![this, 2u32, 0u32, 0x52u32].to_vec();
    }

    e.call(0x0061_39b0, &args![this, 2u32, 0u32, 0x52u32]);
    if stage == 2 {
        return args![this, 0u32, 8u32, 0x52u32].to_vec();
    }

    e.call(0x0061_39b0, &args![this, 0u32, 8u32, 0x52u32]);
    if stage == 3 {
        return args![this, 0u32, 2u32, 0x53u32].to_vec();
    }

    e.call(0x0061_3a60, &args![this, 0u32, 2u32, 0x53u32]);
    if stage == 4 {
        return args![this, 0u32, 3u32, 0x54u32].to_vec();
    }

    e.call(0x0061_3a60, &args![this, 0u32, 3u32, 0x54u32]);
    if stage == 5 {
        return args![this, 1u32, 0x55u32].to_vec();
    }

    e.call(0x0061_3ad0, &args![this, 1u32, 0x55u32]);
    args![this, (-1i32) as u32, 0x56u32].to_vec()
}

fn prepare_world_model_is_used_when_it_has_a_path(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = e.mem.alloc(0x400);
    path_getter(e, 0x00dd_0014);
    give_model_path(e, w, WORLD_MODEL, b"world.nif");
    if stage == 0 {
        return args![w].to_vec();
    }

    e.call(0x0052_2d80, &args![w]);
    give_model_path(e, w, WORLD_MODEL, b"");
    args![w].to_vec()
}

fn prepare_condition_curves(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    e.call(0x0064_6d00, &args![0.9f32]);
    let _ = (1.0 - (0.75 - 0.25f64) * (0.68f32 as f64)) as f32;
    e.call(0x0064_6d00, &args![0.25f32]);
    if stage == 0 {
        return args![0.9f32].to_vec();
    }

    e.call(0x0064_6d40, &args![0.9f32]);
    if stage == 1 {
        return args![0.25f32].to_vec();
    }

    e.call(0x0064_6d40, &args![0.25f32]);
    args![f32::NAN].to_vec()
}

fn prepare_fixed_strings_init_sdm_makes_the_54_strings(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let made: Shared<Vec<(u32, u32)>> = Rc::default();
    e.register_double(OPERATOR_NEW, |e, _a| ret_u(e.mem.alloc(4)));
    {
        let made = made.clone();
        e.register_double(FIXED_STRING_CONSTRUCT, move |_, a| {
            made.borrow_mut().push((a[0], a[1]));
            ret_u(a[0])
        });
    }
    if stage == 0 {
        return ([]).to_vec();
    }

    e.call(0x004b_7920, &[]);
    let made = made.borrow();

    for ((_global, _string), (_block, _made_from)) in FIXED_STRINGS.iter().zip(made.iter()) {}

    engine(e);
    e.register_double(OPERATOR_NEW, |_, _| Ret::default());
    e.register_double(FIXED_STRING_CONSTRUCT, |_, _| panic!("constructed"));
    e.set_global(FIXED_STRINGS[0].0, 5u32);
    ([]).to_vec()
}

fn prepare_adjusted_form_byte_adds_the_mod_value_to_the_byte(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    formula_engine(e);
    let object = object(e, 0x140);
    e.mem.set_u8(object.addr() + 0x11c, 200);
    returns_f32(e, WEAPON_GET_MOD_EFFECT_VALUE, 70.9);
    if stage == 0 {
        return args![object, false].to_vec();
    }

    e.call(0x0064_7730, &args![object, false]);
    args![object, true].to_vec()
}

fn prepare_explosion_power_falls_off_with_the_squared_ratio(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    formula_engine(e);
    if stage == 0 {
        return args![10.0f32, 5.0f32].to_vec();
    }

    e.call(0x0064_7920, &args![10.0f32, 5.0f32]);
    if stage == 1 {
        return args![10.0f32, 10.0f32].to_vec();
    }

    e.call(0x0064_7920, &args![10.0f32, 10.0f32]);
    if stage == 2 {
        return args![10.0f32, 20.0f32].to_vec();
    }

    e.call(0x0064_7920, &args![10.0f32, 20.0f32]);
    args![f32::NAN, 5.0f32].to_vec()
}

fn prepare_release_fixed_strings_frees_the_fixed_strings_but_not_the_spine_ones(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let mut expected = vec![];
    for (i, (global, _)) in FIXED_STRINGS.iter().enumerate() {
        if i % 3 != 2 {
            e.set_global(*global, 0x4000 + 16 * i as u32);
            if *global != FIXED_STRING_SPINE && *global != FIXED_STRING_SPINE1 {
                expected.push(args![0x4000 + 16 * i as u32]);
            }
        }
    }
    e.register_double(FIXED_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(OPERATOR_DELETE, |_, _| Ret::default());
    ([]).to_vec()
}

fn prepare_modifiable_count_form_copy_and_compare(e: &mut Engine, stage: u32) -> Vec<u32> {
    n045_engine(e);
    e.register_double(GET_MODIFIER, |e, a| {
        e.mem.u32(a[0] + 4 + a[1] * 4).into_ret()
    });
    let this = e.mem.alloc(0x1c);
    let other = e.mem.alloc(0x1c);
    for i in 0..6 {
        e.mem.set_u32(other + 4 + i * 4, 0x100 + i);
    }
    if stage == 0 {
        return ([this, other]).to_vec();
    }

    e.call(0x0058_2220, &[this, other]);
    if stage == 1 {
        return ([this, 0]).to_vec();
    }

    e.call(0x0058_2220, &[this, 0]);
    if stage == 2 {
        return ([this, 0]).to_vec();
    }

    e.call(0x0058_21b0, &[this, 0]);
    if stage == 3 {
        return ([this, other]).to_vec();
    }

    e.call(0x0058_21b0, &[this, other]);
    ([this, other]).to_vec()
}

fn prepare_object_at_index_stores_the_object_at_the_index(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (object, _inner, context) = skip_engine(e);
    let other = e.mem.alloc(0x60);
    e.mem.set_u32(context + 0x14, 2);
    if stage == 0 {
        return args![p(other), p(context)].to_vec();
    }

    e.call(0x004b_6a00, &args![p(other), p(context)]);
    if stage == 1 {
        return args![p(other), p(context)].to_vec();
    }

    e.call(0x004b_6a00, &args![p(other), p(context)]);

    e.mem.set_u32(context + 0x18, 1);
    e.mem.set_u32(other + 0x28, 1);
    if stage == 2 {
        return args![p(other), p(context)].to_vec();
    }

    e.call(0x004b_6a00, &args![p(other), p(context)]);
    args![p(object), p(context)].to_vec()
}

fn prepare_random_between_returns_the_minimum_when_equal(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    e.register_double(RANDOM_FLOAT, |_, a| {
        ((f32::from_bits(a[0]) + f32::from_bits(a[1])) / 2.0).into_ret()
    });
    if stage == 0 {
        return args![2.0f32, 6.0f32].to_vec();
    }

    e.call(0x0064_65f0, &args![2.0f32, 6.0f32]);
    if stage == 1 {
        return args![6.0f32, 2.0f32].to_vec();
    }

    e.call(0x0064_65f0, &args![6.0f32, 2.0f32]);
    if stage == 2 {
        return args![3.0f32, 3.0f32].to_vec();
    }

    e.call(0x0064_65f0, &args![3.0f32, 3.0f32]);
    args![3.0f32, f32::NAN].to_vec()
}

fn prepare_total_health_comes_from_the_actor_value_or_the_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    destructible_engine(e);
    let (component, _) = make_component(e, 123, &[]);
    let actor_slot = 0x0f00_0001u32;
    let value_slot = 0x0f00_0002u32;
    e.register_double(actor_slot, |e, a| ret(e.mem.u32(a[0] + 0x150)));
    e.register_double(value_slot, |_, _a| 250.7f32.into_ret());
    let reference = destructible_object_with_vtable(e, 0x200, &[(0x100, actor_slot)]);
    let interface_table = e.mem.alloc(0x40);
    e.mem.set_u32(interface_table + 4, value_slot);
    e.mem.set_u32(reference + 0xa4, interface_table);
    if stage == 0 {
        return args![component, reference].to_vec();
    }

    e.call(0x0047_5ab0, &args![component, reference]);

    e.mem.set_u32(reference + 0x150, 1);
    args![component, reference].to_vec()
}

fn prepare_count_until_object_stores_the_count_when_it_meets_the_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (object, inner, context) = skip_engine(e);
    let other = e.mem.alloc(0x60);
    e.mem.set_u32(context + 0xc, 3);
    e.mem.set_u32(context + 0x10, object);
    e.mem.set_u32(context + 0x14, 0x77);
    if stage == 0 {
        return args![p(other), p(context)].to_vec();
    }

    e.call(0x004b_68a0, &args![p(other), p(context)]);
    if stage == 1 {
        return args![p(object), p(context)].to_vec();
    }

    e.call(0x004b_68a0, &args![p(object), p(context)]);

    e.mem.set_u32(context + 0x18, 1);
    e.mem.set_u32(object + 0x28, 1);
    e.mem.set_u32(context + 0x14, 0x77);
    if stage == 2 {
        return args![p(object), p(context)].to_vec();
    }

    e.call(0x004b_68a0, &args![p(object), p(context)]);

    e.mem.set_u32(context + 0x18, 2);
    e.mem.set_u32(inner + 0x2c, 1);
    if stage == 3 {
        return args![p(object), p(context)].to_vec();
    }

    e.call(0x004b_68a0, &args![p(object), p(context)]);

    e.mem.set_u32(inner + 0x2c, 0);
    set_name(e, inner, "Arrow");
    if stage == 4 {
        return args![p(object), p(context)].to_vec();
    }

    e.call(0x004b_68a0, &args![p(object), p(context)]);

    set_name(e, inner, "Quiver");
    args![p(object), p(context)].to_vec()
}

fn prepare_initialize_buckets_builds_the_empty_bucket_array(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.map(0x0102_0000, 0x1000);
    e.register_double(NI_ARRAY_NEW, |e, a| {
        let block = e.mem.alloc(a[0]);
        e.mem.write(block, &vec![0xff; a[0] as usize]);
        ret_u(block)
    });
    let map = e.mem.alloc(0x10);
    args![p(map), 5u32].to_vec()
}

fn prepare_round_up_adds_one_below_the_value(e: &mut Engine, stage: u32) -> Vec<u32> {
    destructible_engine(e);
    let (value, _expected) = [
        (2.5f32, 3.0f32),
        (3.0, 3.0),
        (-2.5, -2.0),
        (0.0001, 1.0),
        (-0.5, 0.0),
        (0.0, 0.0),
    ][0];
    if stage == 0 {
        return args![value].to_vec();
    }

    let _got = e.call(0x0047_6b20, &args![value]).f32();

    let (value, _expected) = [
        (2.5f32, 3.0f32),
        (3.0, 3.0),
        (-2.5, -2.0),
        (0.0001, 1.0),
        (-0.5, 0.0),
        (0.0, 0.0),
    ][1];
    if stage == 1 {
        return args![value].to_vec();
    }

    let _got = e.call(0x0047_6b20, &args![value]).f32();

    let (value, _expected) = [
        (2.5f32, 3.0f32),
        (3.0, 3.0),
        (-2.5, -2.0),
        (0.0001, 1.0),
        (-0.5, 0.0),
        (0.0, 0.0),
    ][2];
    if stage == 2 {
        return args![value].to_vec();
    }

    let _got = e.call(0x0047_6b20, &args![value]).f32();

    let (value, _expected) = [
        (2.5f32, 3.0f32),
        (3.0, 3.0),
        (-2.5, -2.0),
        (0.0001, 1.0),
        (-0.5, 0.0),
        (0.0, 0.0),
    ][3];
    if stage == 3 {
        return args![value].to_vec();
    }

    let _got = e.call(0x0047_6b20, &args![value]).f32();

    let (value, _expected) = [
        (2.5f32, 3.0f32),
        (3.0, 3.0),
        (-2.5, -2.0),
        (0.0001, 1.0),
        (-0.5, 0.0),
        (0.0, 0.0),
    ][4];
    if stage == 4 {
        return args![value].to_vec();
    }

    let _ = e.call(0x0047_6b20, &args![value]).f32();

    let (value, _expected) = [
        (2.5f32, 3.0f32),
        (3.0, 3.0),
        (-2.5, -2.0),
        (0.0001, 1.0),
        (-0.5, 0.0),
        (0.0, 0.0),
    ][5];
    args![value].to_vec()
}

fn prepare_round_up_of_nan_adds_one_like_the_exe(e: &mut Engine, stage: u32) -> Vec<u32> {
    destructible_engine(e);
    e.register_double(TRUNCATE_FLOAT, |_, a| {
        let v = f32::from_bits(a[0]);
        (if v.is_nan() { 0.0f32 } else { v.trunc() }).into_ret()
    });
    let bits = [0x7fc0_0000u32, 0xffc0_0000, 0x7fc1_2345, 0x7f80_0001][0];
    if stage == 0 {
        return args![f32::from_bits(bits)].to_vec();
    }

    let _got = e.call(0x0047_6b20, &args![f32::from_bits(bits)]).f32();

    let bits = [0x7fc0_0000u32, 0xffc0_0000, 0x7fc1_2345, 0x7f80_0001][1];
    if stage == 1 {
        return args![f32::from_bits(bits)].to_vec();
    }

    let _got = e.call(0x0047_6b20, &args![f32::from_bits(bits)]).f32();

    let bits = [0x7fc0_0000u32, 0xffc0_0000, 0x7fc1_2345, 0x7f80_0001][2];
    if stage == 2 {
        return args![f32::from_bits(bits)].to_vec();
    }

    let _ = e.call(0x0047_6b20, &args![f32::from_bits(bits)]).f32();

    let bits = [0x7fc0_0000u32, 0xffc0_0000, 0x7fc1_2345, 0x7f80_0001][3];
    args![f32::from_bits(bits)].to_vec()
}

fn prepare_x_rotation_fills_the_matrix_from_the_sine_and_cosine(e: &mut Engine) -> Vec<u32> {
    e.register_double(SINE_COSINE, |e, a| {
        e.mem.set_f32(a[1], 0.5);
        e.mem.set_f32(a[2], 0.25);
        Ret::default()
    });
    let matrix = e.mem.alloc(36);
    e.mem.write(matrix, &[0xFF; 36]);
    args![matrix, 1.0f32].to_vec()
}

fn prepare_the_stage_array_is_allocated_with_a_stage_for_each_pointer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    destructible_engine(e);
    memory_doubles(e);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    args![this, 3u32].to_vec()
}

fn prepare_a_failed_stage_allocation_leaves_a_null_pointer(e: &mut Engine) -> Vec<u32> {
    destructible_engine(e);
    let mut calls = 0;
    e.register_double(DESTRUCTIBLE_OPERATOR_NEW, move |e, a| {
        calls += 1;
        ret(if calls == 2 { 0 } else { e.mem.alloc(a[0]) })
    });
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    args![this, 2u32].to_vec()
}

fn prepare_requirement_penalties(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    e.set_global(SETTING_WEAP_STRENGTH_REQ_PENALTY, 0.5f32);
    arithmetic_doubles(e);
    if stage == 0 {
        return args![8u32, 5u32, 1u32].to_vec();
    }

    e.call(0x0064_7810, &args![8u32, 5u32, 1u32]);
    if stage == 1 {
        return args![3u32, 5u32, 0u32].to_vec();
    }

    e.call(0x0064_7810, &args![3u32, 5u32, 0u32]);
    if stage == 2 {
        return args![50u32, 5u32, 0u32].to_vec();
    }

    e.call(0x0064_7810, &args![50u32, 5u32, 0u32]);
    if stage == 3 {
        return args![40u32, 10u32, 0u32].to_vec();
    }

    e.call(0x0064_7870, &args![40u32, 10u32, 0u32]);
    if stage == 4 {
        return args![200u32, 10u32, 0u32].to_vec();
    }

    e.call(0x0064_7870, &args![200u32, 10u32, 0u32]);
    args![10u32, 40u32, 0u32].to_vec()
}

fn prepare_swap_copy_replaces_the_maps_and_names(e: &mut Engine) -> Vec<u32> {
    let this: Ptr = Ptr::new(e.mem.alloc(0x15c));
    let source = e.mem.alloc(0x15c);
    let maps = map_doubles(e);
    e.mem.set_u32(source + 4 * 5, 0x6000);
    maps.borrow_mut().insert(0x6000, vec![(1, 2), (3, 3)]);
    let old_map = e.mem.alloc(0x10);
    e.mem.set_u32(this.addr() + 4 * 5, old_map);
    e.register_double(ALLOCATE, |e, a| n085_ret(e.mem.alloc(a[0])));
    e.register_double(CRT_MEMSET, |_, _| Ret::default());
    let map_vtable = e.mem.alloc(4);
    e.mem.set_u32(map_vtable, 0x7600_0000);
    e.mem.set_u32(old_map, map_vtable);
    quiet(e, &[0x7600_0000, MEMCPY]);
    args![this, source].to_vec()
}

fn prepare_find_class_on_object_looks_for_the_class_on_the_object_then_below(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let g = graph(e);
    e.register_double(IS_OF_CLASS, |e, a| {
        ret_u((e.mem.u32(a[1] + 0x28) != 0) as u32)
    });
    let (a, b) = (graph_node(e, &g, &[]), graph_node(e, &g, &[]));
    let inner = graph_node(e, &g, &[a, b]);
    let root = graph_node(e, &g, &[inner]);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5c80, &args![p(root)]);
    e.mem.set_u32(a + 0x28, 1);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5c80, &args![p(root)]);
    e.mem.set_u32(a + 0x28, 0);
    e.mem.set_u32(root + 0x28, 1);
    if stage == 2 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5c80, &args![p(root)]);
    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_has_morpher_controller_looks_at_the_object_then_below(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let g = graph(e);
    e.register_double(GET_CONTROLLER, |e, a| ret_u(e.mem.u32(a[0] + 0x24)));
    let (a, b) = (graph_node(e, &g, &[]), graph_node(e, &g, &[]));
    let inner = graph_node(e, &g, &[a, b]);
    let root = graph_node(e, &g, &[inner]);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5bf0, &args![p(root)]);
    e.mem.set_u32(b + 0x24, 1);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5bf0, &args![p(root)]);
    e.mem.set_u32(b + 0x24, 0);
    e.mem.set_u32(root + 0x24, 1);
    if stage == 2 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5bf0, &args![p(root)]);

    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_find_first_collision_object_takes_the_own_one_or_the_first_below(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = collision_engine(e);
    let a = graph_node(e, &g, &[]);
    let b = graph_node(e, &g, &[]);
    let c = graph_node(e, &g, &[]);
    e.mem.set_u32(b + 0x10, 0xb0);
    e.mem.set_u32(c + 0x10, 0xc0);
    let inner = graph_node(e, &g, &[a]);
    let root = graph_node(e, &g, &[inner, b, c]);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5260, &args![p(root)]);

    let _ = take_log(e);

    e.mem.set_u32(root + 0x10, 0x99);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5260, &args![p(root)]);
    if stage == 2 {
        return args![p(a)].to_vec();
    }

    e.call(0x004b_5260, &args![p(a)]);
    if stage == 3 {
        return args![inner].to_vec();
    }

    e.call(0x004b_5260, &args![inner]);
    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_the_cross_product_is_built_into_out(e: &mut Engine) -> Vec<u32> {
    engine(e);
    point_doubles(e);
    let a = floats(e, &[1.0, 2.0, 3.0]);
    let b = floats(e, &[4.0, 5.0, 6.0]);
    let out = e.mem.alloc(12);
    args![p(a), p(out), p(b)].to_vec()
}

fn prepare_make_triangle_takes_its_vertices_by_value(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    let c = color(e);
    args![1.0f32, 2.0f32, 3.0f32, 4.0f32, 5.0f32, 6.0f32, 7.0f32, 8.0f32, 9.0f32, c, true].to_vec()
}

fn prepare_form_type_name_prefers_the_index_then_the_slot_then_the_table(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    e.set_global(FORM_NAME_BY_INDEX + 4 * 36, 0xaaaa_0001u32);
    if stage == 0 {
        return args![4u8].to_vec();
    }

    e.call(0x004b_1b60, &args![4u8]);

    e.set_global(0x0118_8fbcu32, 0xbbbb_0003u32);
    if stage == 1 {
        return args![3u8].to_vec();
    }

    e.call(0x004b_1b60, &args![3u8]);

    e.set_global(FORM_NAME_BY_INDEX + 4 * 86, 0xcccc_0075u32);
    e.set_global(0x0118_9034u32, 0xdddd_0075u32);
    if stage == 2 {
        return args![0x75u8].to_vec();
    }

    e.call(0x004b_1b60, &args![0x75u8]);

    e.set_global(FORM_NAME_BY_TYPE + 12, 0xeeee_0001u32);
    if stage == 3 {
        return args![1u8].to_vec();
    }

    e.call(0x004b_1b60, &args![1u8]);

    e.set_global(FORM_NAME_BY_TYPE + 12 * 0x78, 0xeeee_0078u32);
    args![0x78u8].to_vec()
}

fn prepare_form_type_name_logs_an_unknown_type_and_uses_entry_zero(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.set_global(FORM_NAME_BY_TYPE, 0x1111_0000u32);
    e.set_global(FORM_NAME_BY_TYPE + 12 * 0x7a, 0x2222_007au32);

    e.register_double(LOG_MESSAGE, |_, _| Ret::default());
    args![0x7au8].to_vec()
}

fn prepare_damage_stage_nodes_get_the_stage(e: &mut Engine, stage: u32) -> Vec<u32> {
    destructible_engine(e);
    node_doubles(e);
    let leaf = make_node(e, 4, true, &[]);
    let skipped = make_node(e, 1, true, &[]);
    let root = make_node(e, 4, true, &[skipped, leaf]);
    if stage == 0 {
        return args![root, 3u8].to_vec();
    }

    e.call(0x0047_6ec0, &args![root, 3u8]);
    args![0u32, 3u8].to_vec()
}

fn prepare_snapping_refuses_missing_inputs_and_still_destroys_the_map(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = snap_world(
        e,
        (&[[0.0; 3]], &[[0.0, 0.0, 1.0]]),
        (&[[0.5, 0.0, 0.0]], &[[9.0, 9.0, 9.0]]),
    );

    let (first, second) = [
        (Ptr::<()>::NULL, w.second),
        (w.first, Ptr::<()>::NULL),
        (w.first, w.first),
    ][0];
    if stage == 0 {
        return args![first, second, 2.0f32, 0u32, false].to_vec();
    }

    let _r = e
        .call(0x004b_3e60, &args![first, second, 2.0f32, 0u32, false])
        .bool();

    let (first, second) = [
        (Ptr::<()>::NULL, w.second),
        (w.first, Ptr::<()>::NULL),
        (w.first, w.first),
    ][1];
    if stage == 1 {
        return args![first, second, 2.0f32, 0u32, false].to_vec();
    }

    let _r = e
        .call(0x004b_3e60, &args![first, second, 2.0f32, 0u32, false])
        .bool();

    let (first, second) = [
        (Ptr::<()>::NULL, w.second),
        (w.first, Ptr::<()>::NULL),
        (w.first, w.first),
    ][2];
    if stage == 2 {
        return args![first, second, 2.0f32, 0u32, false].to_vec();
    }

    let _r = e
        .call(0x004b_3e60, &args![first, second, 2.0f32, 0u32, false])
        .bool();

    let _ = take_log(e);

    let empty = geometry(e, &[], &[]);
    if stage == 3 {
        return args![empty, w.second, 2.0f32, 0u32, false].to_vec();
    }

    let _ = e
        .call(0x004b_3e60, &args![empty, w.second, 2.0f32, 0u32, false])
        .bool();
    args![w.first, empty, 2.0f32, 0u32, false].to_vec()
}

fn prepare_set_item_values_sets_the_value_on_the_items_and_the_children_of_the_class(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let g = graph(e);

    e.register_double(FIRST_ITEM, |e, a| ret_u(e.mem.u32(a[0] + 0xc)));
    e.register_double(NEXT_ITEM, |e, a| ret_u(e.mem.u32(a[0] + 0x30)));
    e.register_double(SET_FLOAT_AT_0X10, |_, _| Ret::default());
    e.register_double(IS_OF_CLASS, |e, a| ret_u(e.mem.u32(a[1] + 0x28)));
    let item = |e: &mut Engine, next: u32| {
        let item = e.mem.alloc(0x40);
        e.mem.set_u32(item + 0x30, next);
        item
    };
    let b = item(e, 0);
    let a = item(e, b);
    let c = item(e, 0);
    let d = item(e, 0);
    let classed = graph_node(e, &g, &[]);
    e.mem.set_u32(classed + 0x28, 1);
    e.mem.set_u32(classed + 0xc, c);
    let other = graph_node(e, &g, &[]);
    e.mem.set_u32(other + 0xc, d);
    let root = graph_node(e, &g, &[0, classed, other]);
    e.mem.set_u32(root + 0xc, a);
    if stage == 0 {
        return args![p(root), 2.5f32].to_vec();
    }

    e.call(0x004b_70f0, &args![p(root), 2.5f32]);
    let _ = take_log(e);
    let _ = 2.5f32.to_bits();
    args![Ptr::<()>::NULL, 1.0f32].to_vec()
}

fn prepare_add_no_lighting_property_recurse_attaches_to_the_objects_without_one(
    e: &mut Engine,
) -> Vec<u32> {
    let g = lighting_engine(e);
    let property = property_of_kind(e, 3);

    let deep = graph_node(e, &g, &[]);
    e.mem.set_u32(deep + 0x34, 1);
    let plain = graph_node(e, &g, &[deep]);
    let held = graph_node(e, &g, &[]);
    e.mem.set_u32(held + 0x34, 1);
    e.mem.set_u32(held + 0x30, property);
    let root = graph_node(e, &g, &[0, plain, held]);
    e.mem.set_u32(root + 0x34, 1);
    args![p(root)].to_vec()
}

fn prepare_add_no_lighting_property_recurse_attaches_null_when_allocation_fails(
    e: &mut Engine,
) -> Vec<u32> {
    let g = lighting_engine(e);
    e.register_double(NI_OPERATOR_NEW, |_, _| Ret::default());
    let root = graph_node(e, &g, &[]);
    e.mem.set_u32(root + 0x34, 1);
    args![p(root)].to_vec()
}

fn prepare_the_segment_builder_makes_a_two_vertex_line(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    let start = p(floats(e, &[1.0, 2.0, 3.0]));
    let end = p(floats(e, &[4.0, 5.0, 6.0]));
    let c0 = p(floats(e, &[0.1, 0.2, 0.3, 0.4]));
    let c1 = p(floats(e, &[0.5, 0.6, 0.7, 0.8]));
    args![start, c0, end, c1, false].to_vec()
}

fn prepare_make_quad_box_copies_the_eight_corners(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    let c = color(e);
    let corners: Vec<Ptr> = (0..8)
        .map(|i| p(floats(e, &[i as f32, 10.0 + i as f32, 20.0 + i as f32])))
        .collect();
    args![
        corners[0], corners[1], corners[2], corners[3], corners[4], corners[5], corners[6],
        corners[7], c, false
    ]
    .to_vec()
}

fn prepare_un_tint_scenegraph_clears_the_effect_data_below_the_node(e: &mut Engine) -> Vec<u32> {
    let g = tint_engine(e);
    let (root, _, _) = tint_tree(e, &g);
    args![p(root)].to_vec()
}

fn prepare_swap_platform_language_texture_path_leaves_other_paths_alone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    swap_engine(e);

    let input = text(e, "pc/x");
    let out = p(e.mem.alloc(0x10));
    e.mem.set_cstr(out.addr(), b"keep");
    if stage == 0 {
        return args![Ptr::<()>::NULL, out, 8u32].to_vec();
    }

    if stage == 1 {
        return args![input, Ptr::<()>::NULL, 8u32].to_vec();
    }

    args![input, out, 0u32].to_vec()
}

fn prepare_remove_scabard_removes_the_scb_child_or_descends_into_a_fade_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let g = graph(e);
    name_doubles(e);
    let leaf = |e: &mut Engine, g: &Graph, name: &str| {
        let node = graph_node(e, g, &[]);
        if !name.is_empty() {
            set_name(e, node, name);
        }
        node
    };

    let (unnamed, other, scb) = (leaf(e, &g, ""), leaf(e, &g, "Weapon"), leaf(e, &g, "Scb"));
    let parent = graph_node(e, &g, &[unnamed, other, scb]);
    if stage == 0 {
        return args![p(parent)].to_vec();
    }

    e.call(0x004b_5b20, &args![p(parent)]);

    g.virtuals.borrow_mut().clear();
    let deep_scb = leaf(e, &g, "Scb");
    let fade = graph_node(e, &g, &[other, deep_scb]);
    set_name(e, fade, "FadeNode 01");
    let top = graph_node(e, &g, &[fade]);
    if stage == 1 {
        return args![p(top)].to_vec();
    }

    e.call(0x004b_5b20, &args![p(top)]);

    g.virtuals.borrow_mut().clear();
    let empty_fade = graph_node(e, &g, &[other]);
    set_name(e, empty_fade, "fadenode x");
    let later_scb = leaf(e, &g, "Scb");
    let top = graph_node(e, &g, &[empty_fade, later_scb]);
    if stage == 2 {
        return args![p(top)].to_vec();
    }

    e.call(0x004b_5b20, &args![p(top)]);

    let bare = leaf(e, &g, "");
    if stage == 3 {
        return args![p(bare)].to_vec();
    }

    e.call(0x004b_5b20, &args![p(bare)]);
    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_swap_load_reads_the_names_or_one_pair(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this: Ptr = Ptr::new(e.mem.alloc(0x15c));
    let file: Ptr = Ptr::new(e.mem.alloc(4));
    let _ = map_doubles(e);
    e.register_double(MEMSET, |_, _| Ret::default());
    e.register_double(GET_CHUNK_DATA_SIZED, |e, a| {
        if a[2] == 0xc {
            for (i, w) in [2u32, 0x10, 0x20].iter().enumerate() {
                e.mem.set_u32(a[1] + 4 * i as u32, *w);
            }
        }
        Ret::default()
    });
    e.register_double(NEEDS_SWAP, |_, _| n085_ret(1));
    quiet(e, &[SWAP_RECORD]);
    e.register_double(ALLOCATE, |e, a| n085_ret(e.mem.alloc(a[0])));
    e.register_double(CRT_MEMSET, |_, _| Ret::default());
    e.register_double(GET_TES_CHUNK, |_, _| n085_ret(CHUNK_IMPS));
    if stage == 0 {
        return args![this, file].to_vec();
    }

    e.call(0x0058_f180, &args![this, file]);

    let _ = e.mem.u32(this.addr() + 8);

    e.register_double(GET_TES_CHUNK, |_, _| n085_ret(CHUNK_IMPF));
    if stage == 1 {
        return args![this, file].to_vec();
    }

    e.call(0x0058_f180, &args![this, file]);

    e.register_double(GET_TES_CHUNK, |_, _| n085_ret(CHUNK_DATA));
    args![this, file].to_vec()
}

fn prepare_egt_data_is_dropped_for_models_with_paths(e: &mut Engine) -> Vec<u32> {
    let callees = [
        STRING_INIT,
        STRING_FREE,
        STRING_COPY,
        STRING_APPEND,
        EGT_PATH,
        0x0065_0780,
    ];
    race_engine(e, &callees);
    e.register_double(HELD, |_, _| race_ret(0x0e67));
    e.register_double(0x0065_2110, |_, _| race_ret(0xcac4e));
    let r = e.mem.alloc(0x510);
    let empty = e.mem.alloc(4);
    let named = e.mem.alloc(4);
    e.mem.set_u8(named, b'm');

    for part in 0..8 {
        for sex in 0..2 {
            let model = r + 0xb0 + sex * 0xc0 + part * 0x18;
            e.mem.set_u32(model, VTABLE);
        }
    }
    e.register_double(slot(0x14), move |_, a| {
        race_ret(if (a[0] - r - 0xb0) % 0xc0 == 0 {
            named
        } else {
            empty
        })
    });
    let male0 = r + 0xb0;
    e.register_double(slot(0xc), move |_, a| race_ret(u32::from(a[1] == male0)));
    args![r].to_vec()
}

fn prepare_notify_first_match_notifies_for_the_first_qualifying_objects_only(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = property_engine(e);
    let (root, _accepted) = slot_tree(e, &g, 0x38);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_6ce0, &args![p(root)]);
    let _ = take_log(e);

    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_queue_impact_resources_queues_models_and_texture_sets(e: &mut Engine) -> Vec<u32> {
    impact_engine(e);
    let set = e.mem.alloc(0x4c);
    let named = e.mem.alloc(0x50);
    let plain = e.mem.alloc(0x50);
    e.mem.set_u32(named + 0x48, 0x0ccc_0000);
    e.mem.set_u32(set + 0x1c, named);
    e.mem.set_u32(set + 0x1c + 5 * 4, plain);
    e.register_double(MODEL_NAME_LENGTH, move |_, a| {
        u32::from(a[0] == named + 0x18).into_ret()
    });
    e.set_global(MODEL_LOADER, 0x0666_0000u32);
    e.register_double(MODEL_LOADER_QUEUE, |_, _| Ret::default());
    e.register_double(WORD_48, |e, a| e.mem.u32(a[0] + 0x48).into_ret());
    e.register_double(QUEUE_TEXTURE_SET, |_, _| Ret::default());
    args![set + 0x18, 0x11u32, 0x22u32].to_vec()
}

fn prepare_arrow_gravity_blends_the_weak_and_strong_values(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    e.set_global(SETTING_ARROW_GRAVITY_BASE, 3.0f32);
    e.set_global(SETTING_ARROW_GRAVITY_MULT, 0.5f32);
    e.set_global(SETTING_ARROW_WEAK_GRAVITY, 2.0f32);
    if stage == 0 {
        return args![0.25f32, 2.0f32].to_vec();
    }

    e.call(0x0064_6660, &args![0.25f32, 2.0f32]);
    args![1.0f32, 10.0f32].to_vec()
}

fn prepare_body_mod_texture_names(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    race_engine(e, &[FORMAT, 0x00ec_623a]);

    e.register_double(0x0060_44c0, |_, a| {
        race_ret(match a[0] {
            0x10 => 0x20,
            0x20 => 0x30,
            _ => 0,
        })
    });
    e.register_double(FORM_ID, |_, a| race_ret(0xff00_0000 | a[0]));
    e.register_double(GET_SEX, |_, _| race_ret(1));
    e.map(0x40, 0x40);
    e.mem.set_u32(0x40, VTABLE);
    e.register_double(slot(0x2c), |_, _| race_ret(0));
    let name: Ptr = Ptr::new(0x0600_0000);
    if stage == 0 {
        return args![0x0abcu32, 0x10u32, name].to_vec();
    }

    e.call(0x0061_47e0, &args![0x0abcu32, 0x10u32, name]);

    let _ = race_calls_to(e, FORMAT);

    e.register_double(GET_SEX, |_, _| race_ret(0));
    e.register_double(slot(0x2c), |_, _| race_ret(1));
    args![0x0abcu32, 0x10u32, name].to_vec()
}

fn prepare_make_rectangle_outlines_the_square(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    let c = color(e);
    args![3.0f32, c, true].to_vec()
}

fn prepare_copy_key_values_copies_the_value_words_of_the_key(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let map = map_engine(e);
    set_at(e, map, 5, [1, 2, 3]);
    set_at(e, map, 9, [4, 5, 6]);
    let out = e.mem.alloc(16);
    e.mem.write(out, &[0xee; 16]);
    if stage == 0 {
        return args![p(map), 5u32, p(out)].to_vec();
    }

    e.call(0x004b_9b20, &args![p(map), 5u32, p(out)]);
    if stage == 1 {
        return args![p(map), 9u32, p(out)].to_vec();
    }

    e.call(0x004b_9b20, &args![p(map), 9u32, p(out)]);

    e.mem.set_u32(out, 0x1111);
    if stage == 2 {
        return args![p(map), 13u32, p(out)].to_vec();
    }

    e.call(0x004b_9b20, &args![p(map), 13u32, p(out)]);
    args![p(map), 2u32, p(out)].to_vec()
}

fn prepare_casing_needs_an_actor_a_model_and_the_node(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = weapon(e);

    let actor = e.mem.alloc(0x100);
    give_vtable(e, actor, &[(REFERENCE_IS_ACTOR_SLOT, 0x00dd_0100)]);
    returning(e, 0x00dd_0100, 0);
    if stage == 0 {
        return args![w, actor].to_vec();
    }

    e.call(0x0052_4db0, &args![w, actor]);
    if stage == 1 {
        return args![w, 0u32].to_vec();
    }

    e.call(0x0052_4db0, &args![w, 0u32]);

    returning(e, 0x00dd_0100, 1);
    returning(e, GET_SHELL_CASING_MODEL, 0x1234);
    returning(e, MODEL_HAS_FILE, 0);
    if stage == 2 {
        return args![w, actor].to_vec();
    }

    e.call(0x0052_4db0, &args![w, actor]);

    returning(e, MODEL_HAS_FILE, 1);
    map_pages(e, &[0x011d_ea2a, PLAYER_CHARACTER]);
    e.set_global(0x011d_ea2a, 1u8);
    e.set_global(PLAYER_CHARACTER, 0x9999u32);
    if stage == 3 {
        return args![w, actor].to_vec();
    }

    e.call(0x0052_4db0, &args![w, actor]);

    e.set_global(0x011d_ea2a, 0u8);
    give_vtable(
        e,
        actor,
        &[
            (REFERENCE_IS_ACTOR_SLOT, 0x00dd_0100),
            (REFERENCE_GET_3D_SLOT, 0x00dd_01d0),
        ],
    );
    returning(e, 0x00dd_01d0, 0x5000);
    returning(e, FIND_NODE_BY_NAME, 0);
    args![w, actor].to_vec()
}

fn prepare_casing_is_not_spawned_out_of_range(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = weapon(e);
    let (actor, _debris, _) = casing_scene(e, false);
    if stage == 0 {
        return args![w, actor].to_vec();
    }

    e.call(0x0052_4db0, &args![w, actor]);

    let (actor, _debris, _) = casing_scene(e, true);
    returning_float(e, VECTOR_LENGTH, 600.0);
    args![w, actor].to_vec()
}

fn prepare_casing_flies_along_the_nodes_rotation_with_a_spread(e: &mut Engine) -> Vec<u32> {
    let w = weapon(e);
    let (actor, _debris, _path) = casing_scene(e, true);
    args![w, actor].to_vec()
}

fn prepare_casing_for_the_first_person_player_is_finished_and_has_a_capped_lifetime(
    e: &mut Engine,
) -> Vec<u32> {
    let w = weapon(e);
    let (actor, _debris, _) = casing_scene(e, true);

    e.set_global(PLAYER_CHARACTER, actor);
    returning(e, PLAYER_GET_CURRENT_3D, 0x5000);
    returning(e, PLAYER_BIPED_FLAG, 0);
    map_pages(e, &[NODE_FILTER, TWO]);
    e.set_global(TWO, 2.0f32);
    e.register_double(MIN_FLOAT, |_, a| Ret {
        st0: f32::from_bits(a[0]).min(f32::from_bits(a[1])) as f64,
        ..Ret::default()
    });
    let _ = recording(e, DEBRIS_FINISH);
    args![w, actor].to_vec()
}

fn prepare_g16_seam_answer_gives_the_player_the_third_person_casing_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    use engine_core::extend::jip_patches;

    let word = [
        jip_patches::FIXES,
        jip_patches::INSTALLED | jip_patches::FIXES | jip_patches::FO3_WPN_DEGRADATION,
    ][0];

    let (_lifetime, _finished, _tests, _asked) = g16_player_casing(word, true);

    let (_lifetime, _finished, _tests, _asked) = g16_player_casing(word, false);

    let w = weapon(e);
    let (actor, _debris, _) = casing_scene(e, true);
    gf_handlers(e, word, true);
    args![w, actor].to_vec()
}

fn prepare_g16_seam_answer_gives_the_player_the_third_person_casing_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    use engine_core::extend::jip_patches;

    let word = [
        jip_patches::FIXES,
        jip_patches::INSTALLED | jip_patches::FIXES | jip_patches::FO3_WPN_DEGRADATION,
    ][1];

    let (_lifetime, _finished, _tests, _asked) = g16_player_casing(word, true);

    let (_lifetime, _finished, _tests, _asked) = g16_player_casing(word, false);

    let w = weapon(e);
    let (actor, _debris, _) = casing_scene(e, true);
    gf_handlers(e, word, true);
    args![w, actor].to_vec()
}

fn prepare_rate_of_fire_of_a_melee_weapon_uses_its_speed(e: &mut Engine) -> Vec<u32> {
    formula_engine(e);
    let weapon = object(e, 0x140);
    e.mem.set_u8(weapon.addr() + 0xf4, 1);
    returns_f32(e, FIRE_RATE_FACTOR, 1.5);
    returns_u32(e, WEAPON_GET_NUM_PROJECTILES, 2);
    args![0u32, weapon, 0u32].to_vec()
}

fn prepare_rate_of_fire_of_a_gun_without_animations(e: &mut Engine) -> Vec<u32> {
    formula_engine(e);
    let weapon = object(e, 0x140);
    e.mem.set_u8(weapon.addr() + 0xf4, 3);
    set_field_f32(e, weapon, 0x130, 3.0);
    returns_u32(e, FORMULA_DYNAMIC_CAST, 0x1234);
    returns_u32(e, PLAYER_GET_ANIMATIONS, 0);
    returns_u32(e, WEAPON_FLAG_TEST, 0);
    returns_f32(e, ATTACK_RATE_FACTOR, 2.0);
    returns_f32(e, FIRE_RATE_FACTOR, 1.5);
    returns_u32(e, WEAPON_GET_NUM_PROJECTILES, 2);
    args![0u32, weapon, 0u32].to_vec()
}

fn prepare_nodes_are_collected_into_the_array(e: &mut Engine, stage: u32) -> Vec<u32> {
    use std::cell::RefCell;
    use std::rc::Rc;
    destructible_engine(e);
    node_doubles(e);
    e.register_double(0x0041_3f40, |_, a| ret(a[0]));

    e.register_double(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register_double(0x009a_3830, |e, a| ret(e.mem.u32(a[0] + 0x44)));
    e.set_global(0x011c_61d8, 0xf11u32);
    let added = Rc::new(RefCell::new(Vec::new()));
    let sink = added.clone();
    e.register_double(0x007c_b2e0, move |e, a| {
        sink.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    let leaf = make_node(e, 0, true, &[]);
    let inner = make_node(e, 0, true, &[leaf]);
    let root = make_node(e, 0, true, &[inner]);
    let root_container = e.mem.u32(root + 8);
    let inner_container = e.mem.u32(inner + 8);

    e.mem.set_u32(root_container + 0x40, 1);
    e.mem.set_u32(root_container + 0x44, 1);
    e.mem.set_u32(inner_container + 0x40, 1);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    let array = e.mem.alloc(0x10);
    if stage == 0 {
        return args![this, root, array].to_vec();
    }

    e.call(0x0047_7230, &args![this, root, array]);
    args![this, 0u32, array].to_vec()
}

fn prepare_owner_value_fraction_divides_the_owner_value_by_the_weapon_float(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    formula_engine(e);
    let owner = object_with_vtable(e, 0);
    let weapon = object(e, 0x140);
    set_owner_values(e, &[(0xe, 12.0)]);
    returns_u32(e, WEAPON_GET_TYPE, 1);
    returns_u32(e, WEAPON_FLAG_TEST, 1);
    returns_f32(e, ATTACK_RATE_FACTOR, 4.0);
    returns_f32(e, CHARACTER_VALUE, 2.0);
    if stage == 0 {
        return args![owner, weapon].to_vec();
    }

    e.call(0x0064_6d80, &args![owner, weapon]);

    returns_f32(e, ATTACK_RATE_FACTOR, 0.0);
    returns_f32(e, CHARACTER_VALUE, -1.0);
    if stage == 1 {
        return args![owner, weapon].to_vec();
    }

    e.call(0x0064_6d80, &args![owner, weapon]);
    args![0u32, 0u32].to_vec()
}

fn prepare_prepare_object_with_no_lighting_recurse_prepares_the_first_one_it_finds(
    e: &mut Engine,
) -> Vec<u32> {
    let g = lighting_engine(e);
    let child = graph_node(e, &g, &[]);
    let root = graph_node(e, &g, &[child]);
    e.mem.set_u32(root + 0x34, 1);
    e.mem.set_u32(child + 0x34, 1);
    args![p(root)].to_vec()
}

fn prepare_prepare_object_with_no_lighting_recurse_needs_a_world_bound_to_go_down(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = lighting_engine(e);
    let held = property_of_kind(e, 3);
    let leaf = graph_node(e, &g, &[]);
    e.mem.set_u32(leaf + 0x34, 1);
    let root = graph_node(e, &g, &[0, leaf]);

    e.mem.set_u32(root + 0x34, 1);
    e.mem.set_u32(root + 0x30, held);
    let bound = floats(e, &[0.0, 0.0, 0.0, 0.0]);
    e.mem.set_u32(root + 0x20, bound);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_6f90, &args![p(root)]);

    let bound = floats(e, &[0.0, 0.0, 0.0, 2.0]);
    e.mem.set_u32(root + 0x20, bound);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_6f90, &args![p(root)]);

    e.mem.set_u32(root + 0x20, 0);
    args![p(root)].to_vec()
}

fn prepare_destruction_form_offset_depends_on_the_form_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    destructible_engine(e);
    form_type_double(e);

    let table: [(u8, i32); 22] = [
        (0x15, 0x68),
        (0x16, 0x68),
        (0x17, 0x68),
        (0x18, 0x14c),
        (0x19, 0x9c),
        (0x1a, 0x144),
        (0x1b, 0x7c),
        (0x1c, 0x68),
        (0x1d, 0x94),
        (0x1e, 0x94),
        (0x1f, 0x84),
        (0x22, -0x14 + 0xc),
        (0x25, 0x54),
        (0x26, -0xc + 0x74),
        (0x27, 0x68),
        (0x28, 0xb4),
        (0x29, 0x88),
        (0x2a, 0x104),
        (0x2b, 0x104),
        (0x2e, 0x84),
        (0x2f, 0xa4),
        (0x33, 0x58),
    ];
    for (form_type, _offset) in table {
        let form = form_of_type(e, form_type);
        let _ = e.call(0x0047_5400, &args![form]).u32();
    }
    let form_type = [0x32u8, 0x67][0];

    let form = form_of_type(e, form_type);
    if stage == 0 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);

    let form_type = [0x32u8, 0x67][1];

    let form = form_of_type(e, form_type);
    if stage == 1 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);

    let form_type = [0x14u8, 0x20, 0x30, 0x68, 0xff][0];

    let form = form_of_type(e, form_type);
    if stage == 2 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);

    let form_type = [0x14u8, 0x20, 0x30, 0x68, 0xff][1];

    let form = form_of_type(e, form_type);
    if stage == 3 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);

    let form_type = [0x14u8, 0x20, 0x30, 0x68, 0xff][2];

    let form = form_of_type(e, form_type);
    if stage == 4 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);

    let form_type = [0x14u8, 0x20, 0x30, 0x68, 0xff][3];

    let form = form_of_type(e, form_type);
    if stage == 5 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);

    let form_type = [0x14u8, 0x20, 0x30, 0x68, 0xff][4];

    let form = form_of_type(e, form_type);
    if stage == 6 {
        return args![form].to_vec();
    }

    e.call(0x0047_5400, &args![form]);
    args![0u32].to_vec()
}

fn prepare_retain_default_impact_set_keeps_a_loaded_default_set(e: &mut Engine) -> Vec<u32> {
    default_rig(e, 0x0d00_0000);
    args![].to_vec()
}

fn prepare_retain_default_impact_set_makes_the_default_set(e: &mut Engine) -> Vec<u32> {
    default_rig(e, 0);
    args![].to_vec()
}

fn prepare_validate_impact_type_checks_the_whole_form_type_word(e: &mut Engine) -> Vec<u32> {
    let this = load_rig(e, vec![], false);
    e.register_double(GET_TES_FORM, |_, _| 0x15fu32.into_ret());
    args![this, FILE].to_vec()
}

fn prepare_validate_impact_type_reads_each_chunk(e: &mut Engine, stage: u32) -> Vec<u32> {
    let chunks = vec![(CHUNK_EDID, 9), (CHUNK_OBND, 0xc), (CHUNK_DATA, 0x30)];
    let this = load_rig(e, chunks, true);
    if stage == 0 {
        return args![this, FILE].to_vec();
    }

    e.call(0x0058_ec00, &args![this, FILE]);

    let this = load_rig(e, vec![(CHUNK_DATA, 0x30)], false);
    args![this, FILE].to_vec()
}

fn prepare_small_debris_is_hidden(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    destructible_engine(e);
    node_doubles(e);
    noop(e, &[0x0045_0f90]);

    e.register_double(0x0043_b610, |e, a| ret(e.mem.u32(a[0] + 0x28)));
    e.register_double(0x006f_a820, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
    e.register_double(0x0043_b4f0, |e, a| {
        let kind = e.mem.u32(a[0] + 0x30);
        e.mem.set_u32(a[1], kind);
        ret(a[1])
    });
    e.register_double(0x0043_b4d0, |e, a| ret(e.mem.u32(a[0]) & 0x7f));
    let with_shape = |e: &mut Engine, node: u32, kind: u32| {
        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0x30, kind);
        let collision = e.mem.alloc(0x40);
        e.mem.set_u32(collision + 0x2c, shape);
        e.mem.set_u32(node + 0x28, collision);
    };
    let small = make_node(e, 0, true, &[]);
    with_shape(e, small, 0x13);
    let big = make_node(e, 0, true, &[]);
    with_shape(e, big, 0x07);
    let plain = make_node(e, 0, true, &[]);
    let parent = make_node(e, 0, true, &[big, plain, small]);
    if stage == 0 {
        return args![parent].to_vec();
    }

    e.call(0x0047_7560, &args![parent]);
    let log = std::mem::take(e.call_log.as_mut().unwrap());
    let _hidden: Vec<_> = log
        .iter()
        .filter(|(a, _)| *a == 0x0045_0f90)
        .cloned()
        .collect();

    if stage == 1 {
        return args![big].to_vec();
    }

    e.call(0x0047_7560, &args![big]);
    args![0u32].to_vec()
}

fn prepare_normalize_uses_the_reciprocal_root_table(e: &mut Engine) -> Vec<u32> {
    inverse_sqrt_table(e);
    let vector = e.mem.alloc(12);
    e.mem.set_f32(vector, 3.0);
    e.mem.set_f32(vector + 4, 4.0);
    e.mem.set_f32(vector + 8, 0.0);
    args![vector].to_vec()
}

fn prepare_normalize_leaves_a_zero_vector_zero(e: &mut Engine, stage: u32) -> Vec<u32> {
    inverse_sqrt_table(e);
    let vector = e.mem.alloc(12);
    if stage == 0 {
        return args![vector].to_vec();
    }

    e.call(0x0052_5340, &args![vector]);

    e.mem.set_f32(vector, 1.0);
    e.mem.set_f32(vector + 4, 1.0);
    args![vector].to_vec()
}

fn prepare_form_type_index_follows_the_switch(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][0];
    if stage == 0 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][1];
    if stage == 1 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][2];
    if stage == 2 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][3];
    if stage == 3 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][4];
    if stage == 4 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][5];
    if stage == 5 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][6];
    if stage == 6 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][7];
    if stage == 7 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][8];
    if stage == 8 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][9];
    if stage == 9 {
        return args![form_type].to_vec();
    }

    e.call(0x004b_1680, &args![form_type]);

    let (form_type, _want) = [
        (3u8, -1),
        (4, 36),
        (5, 38),
        (6, -1),
        (7, 52),
        (0xb, 54),
        (0xc, 53),
        (0x10, 70),
        (0x75, 86),
        (0x76, -1),
        (0xff, -1),
    ][10];
    args![form_type].to_vec()
}

fn prepare_debris_is_spawned_at_the_debris_nodes(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    destructible_engine(e);
    node_doubles(e);
    noop(e, &[SPAWN_DEBRIS]);
    let hit = make_node(e, 2, true, &[]);
    let rejected = make_node(e, 2, false, &[]);
    let root = make_node(e, 0, true, &[rejected, hit]);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    let reference = e.mem.alloc(0x100);
    if stage == 0 {
        return args![this, root, 0x7100u32, 5u32, reference, 4u32].to_vec();
    }

    let _ = e
        .call(
            0x0047_6dd0,
            &args![this, root, 0x7100u32, 5u32, reference, 4u32],
        )
        .i32();

    let log = std::mem::take(e.call_log.as_mut().unwrap());
    let _calls: Vec<_> = log.iter().filter(|(a, _)| *a == SPAWN_DEBRIS).collect();

    args![this, 0u32, 0x7100u32, 5u32, reference, 4u32].to_vec()
}

fn prepare_resolve_impact_slots_resolves_the_slots(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = init_rig(e, false);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0058_edd0, &args![this]);

    let this = init_rig(e, true);
    args![this].to_vec()
}

fn prepare_swap_save_writes_each_pair_and_the_names(e: &mut Engine) -> Vec<u32> {
    let this: Ptr = Ptr::new(e.mem.alloc(0x15c));
    let maps = map_doubles(e);
    e.mem.set_u32(this.addr() + 4 * 3, 0x6000);
    maps.borrow_mut()
        .insert(0x6000, vec![(0x10, 0), (0x20, 0x30)]);
    e.register_double(FORM_ID, |_, a| n085_ret(a[0] + 0x100));
    e.register_double(SAVE_SWAPS_ENDIAN, |_, _| n085_ret(1));
    quiet(e, &[SWAP_RECORD, ADD_CHUNK_ARRAY]);
    let seen = Rc::new(RefCell::new(vec![]));
    let s = seen.clone();
    e.register_double(ADD_CHUNK_DATA, move |e, a| {
        s.borrow_mut().push([0, 4, 8].map(|o| e.mem.u32(a[1] + o)));
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_make_tri_point_builds_a_bipyramid_over_the_colour(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    let c = color(e);
    args![2.0f32, c, false].to_vec()
}

fn prepare_making_a_shape_with_a_property_attaches_and_prepares_it(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    let c = color(e);
    args![1.0f32, c, true].to_vec()
}

fn prepare_a_failed_shape_allocation_gives_a_null_shape(e: &mut Engine) -> Vec<u32> {
    shape_engine(e);
    e.register_double(NI_OPERATOR_NEW, |_, _| ret_u(0));
    let c = color(e);
    args![1.0f32, c, false].to_vec()
}

fn prepare_mod_model_is_chosen_by_the_mod_mask(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = e.mem.alloc(0x400);
    path_getter(e, 0x00dd_0014);
    e.register_double(GET_WEAPON_TYPE, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    form_id_getter(e);
    for offset in [
        WORLD_MODEL_MOD_1,
        WORLD_MODEL_MOD_2,
        WORLD_MODEL_MOD_3,
        WORLD_MODEL_MOD_12,
        WORLD_MODEL_MOD_13,
        WORLD_MODEL_MOD_23,
        WORLD_MODEL_MOD_123,
    ] {
        give_model_path(e, w, offset, b"mod.nif");
    }
    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][0];
    if stage == 0 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);

    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][1];
    if stage == 1 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);

    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][2];
    if stage == 2 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);

    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][3];
    if stage == 3 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);

    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][4];
    if stage == 4 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);

    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][5];
    if stage == 5 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);

    let (mask, _offset) = [
        (1u8, WORLD_MODEL_MOD_1),
        (2, WORLD_MODEL_MOD_2),
        (4, WORLD_MODEL_MOD_3),
        (3, WORLD_MODEL_MOD_12),
        (5, WORLD_MODEL_MOD_13),
        (6, WORLD_MODEL_MOD_23),
        (7, WORLD_MODEL_MOD_123),
    ][6];
    if stage == 6 {
        return args![w, mask as u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, mask as u32, 0u32]);
    if stage == 7 {
        return args![w, 0u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, 0u32, 0u32]);
    give_model_path(e, w, WORLD_MODEL_MOD_1, b"");
    if stage == 8 {
        return args![w, 1u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, 1u32, 0u32]);

    e.mem.set_u32(w + 0xC, NO_MOD_MODEL_FORM_ID);
    args![w, 2u32, 0u32].to_vec()
}

fn prepare_type_zero_weapon_uses_the_world_model_rule(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = e.mem.alloc(0x400);
    path_getter(e, 0x00dd_0014);
    e.register_double(GET_WEAPON_TYPE, |_, _| Ret::default());
    give_model_path(e, w, WORLD_MODEL, b"world.nif");
    give_model_path(e, w, WORLD_MODEL_MOD_1, b"mod.nif");
    if stage == 0 {
        return args![w, 1u32, 0u32].to_vec();
    }

    e.call(0x0052_2df0, &args![w, 1u32, 0u32]);
    args![w, 1u32, 1u32].to_vec()
}

fn prepare_swap_platform_language_textures_replaces_the_textures_whose_paths_change(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    swap_engine(e);
    let g = graph(e);
    e.mem.set_u8(PLATFORM_SWAP_ENABLED, 1);
    e.register_double(GET_PROPERTY, |e, a| ret_u(e.mem.u32(a[0] + 0x30)));
    e.register_double(WORD_AT_0X1C, |e, a| ret_u(e.mem.u32(a[0] + 0x1c)));
    e.register_double(IS_OF_CLASS, |e, a| ret_u(e.mem.u32(a[1] + 0x10)));
    e.register_double(NAME_TEXT, |e, a| ret_u(e.mem.u32(a[0])));
    e.register_double(FIXED_STRING_COPY, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret_u(a[0])
    });
    let destroyed: Shared<u32> = Rc::default();
    {
        let destroyed = destroyed.clone();
        e.register_double(FIXED_STRING_DESTRUCT, move |_, _| {
            *destroyed.borrow_mut() += 1;
            Ret::default()
        });
    }
    e.register_double(SMART_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u(a[0])
    });
    e.register_double(SMART_POINTER_GET, |e, a| ret_u(e.mem.u32(a[0])));
    e.register_double(SMART_POINTER_RELEASE, |_, _| Ret::default());
    let loaded: Shared<Vec<String>> = Rc::default();
    {
        let loaded = loaded.clone();
        e.map(TES_SINGLETON & !0xfff, 0x1000);
        e.set_global(TES_SINGLETON, 0x7e5u32);
        e.register_double(CREATE_TEXTURE_IMAGE, move |e, a| {
            loaded
                .borrow_mut()
                .push(String::from_utf8(e.mem.cstr(a[1])).unwrap());
            e.mem.set_u32(a[2], 0x7700 + loaded.borrow().len() as u32);
            Ret::default()
        });
    }

    let changes = texture_named(e, "t/pc/a.dds", true);
    let not_texture = texture_named(e, "t/pc/b.dds", false);
    let unchanged = texture_named(e, "t/plain/c.dds", true);
    let second_set = texture_named(e, "u/PC/d.dds", true);
    let (lighting, _set_calls) = lighting_property(
        e,
        0x0300_6100,
        2,
        vec![
            (2, 0, changes),
            (3, 0, not_texture),
            (4, 0, unchanged),
            (0, 1, second_set),
        ],
    );
    let (low_kind, _) = lighting_property(e, 0x0300_6400, 1, vec![(0, 0, changes)]);
    e.mem.set_u32(low_kind + 0x1c, 7);
    let child = graph_node(e, &g, &[]);
    e.mem.set_u32(child + 0x30, low_kind);
    let root = graph_node(e, &g, &[child]);
    e.mem.set_u32(root + 0x30, lighting);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_7660, &args![p(root)]);

    let root = graph_node(e, &g, &[child]);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_7660, &args![p(root)]);
    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_init_item_resolves_the_references(e: &mut Engine) -> Vec<u32> {
    let callees = [
        0x0048_4e60,
        0x0048_5d50,
        PRINT_ERROR,
        0x0048_d400,
        0x0048_bc30,
        0x0048_4ab0,
    ];
    race_engine(e, &callees);
    e.register_double(0x0040_13e0, |_, _| race_ret(0));
    e.register_double(FORM_ID, |_, _| race_ret(0x0abc));
    e.register_double(slot(0x130), |_, _| race_ret(0x0def));
    e.register_double(0x0048_4e60, |_, _| race_ret(0x0f11e));

    e.register_double(RACE_LOOKUP_FORM, |_, a| race_ret(a[0] + 1));
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        race_ret(if a[0] == 0x201 { 0 } else { a[0] })
    });
    let r = race_object(e, 0x510);
    e.mem.set_u32(r + 0x4fc, 0x100);
    e.mem.set_u32(r + 0x98, 0x200);
    e.mem.set_u32(r + 0x508, 0x300);
    args![r].to_vec()
}

fn prepare_init_item_does_nothing_when_told_so(e: &mut Engine) -> Vec<u32> {
    race_engine(e, &[]);
    e.register_double(0x0040_13e0, |_, _| race_ret(1));
    let r = race_object(e, 0x510);
    e.mem.set_u32(r + 0x4fc, 0x100);
    args![r].to_vec()
}

fn prepare_explosions_are_created_at_the_accepting_nodes(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    destructible_engine(e);
    node_doubles(e);
    noop(e, &[CREATE_EXPLOSION]);
    let hit = make_node(e, 1, true, &[]);
    let rejected = make_node(e, 1, false, &[]);
    let other_type = make_node(e, 2, true, &[]);
    let root = make_node(e, 1, true, &[rejected, hit, other_type]);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    let reference = e.mem.alloc(0x100);
    if stage == 0 {
        return args![this, root, 0x7000u32, 3u32, reference].to_vec();
    }

    let _ = e
        .call(0x0047_6cb0, &args![this, root, 0x7000u32, 3u32, reference])
        .i32();

    let log = std::mem::take(e.call_log.as_mut().unwrap());
    let calls: Vec<_> = log.iter().filter(|(a, _)| *a == CREATE_EXPLOSION).collect();

    let _ = &calls[0].1;

    let _selectors: Vec<_> = log
        .iter()
        .filter(|(a, _)| *a == RANGE_NODE_SET_CURRENT)
        .map(|(_, a)| (a[0], a[1]))
        .collect();
    args![this, 0u32, 0x7000u32, 3u32, reference].to_vec()
}

fn prepare_dodge_score_adds_speed_and_fatigue_terms(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    let style = object(e, 0x120);
    e.mem.set_u8(style.addr() + 0x58, 10);
    set_field_f32(e, style, 0xc4, 2.0);
    returns_f32(e, COMBAT_STYLE_DODGE_SPEED_MULT, 2.0);
    returns_f32(e, COMBAT_STYLE_DODGE_SPEED_BASE, 3.0);
    returns_f32(e, COMBAT_STYLE_DODGE_FATIGUE_MULT, 4.0);
    returns_f32(e, COMBAT_STYLE_DODGE_FATIGUE_BASE, 5.0);
    returns_f32(e, COMBAT_STYLE_DODGE_NO_ATTACK_MULT, 0.5);
    if stage == 0 {
        return args![style, 10i32, 0.25f32, true].to_vec();
    }

    let _ = e
        .call(0x0064_4990, &args![style, 10i32, 0.25f32, true])
        .f32();
    args![style, 10i32, 0.25f32, false].to_vec()
}

fn prepare_swap_compare_checks_maps_pairs_and_names(e: &mut Engine, stage: u32) -> Vec<u32> {
    let setup = |e: &mut Engine| {
        let this: Ptr = Ptr::new(e.mem.alloc(0x15c));
        let other = e.mem.alloc(0x15c);
        let maps = map_doubles(e);
        e.mem.set_u32(this.addr(), 0x6000);
        e.mem.set_u32(other, 0x6100);
        maps.borrow_mut().insert(0x6000, vec![(1, 2)]);
        maps.borrow_mut().insert(0x6100, vec![(1, 2)]);
        e.register_double(MEMCMP, |_, _| n085_ret(0));
        (this, other, maps)
    };

    let (this, other, maps) = setup(e);
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x0058_f5c0, &args![this, other]);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0058_f5c0, &args![this, 0u32]);

    maps.borrow_mut().insert(0x6100, vec![(1, 9)]);
    if stage == 2 {
        return args![this, other].to_vec();
    }

    e.call(0x0058_f5c0, &args![this, other]);

    maps.borrow_mut().insert(0x6100, vec![(1, 2), (4, 5)]);
    if stage == 3 {
        return args![this, other].to_vec();
    }

    e.call(0x0058_f5c0, &args![this, other]);

    let (this, other, _) = setup(e);
    e.mem.set_u32(other + 4, 0x6200);
    if stage == 4 {
        return args![this, other].to_vec();
    }

    e.call(0x0058_f5c0, &args![this, other]);

    let (this, other, _) = setup(e);
    e.register_double(MEMCMP, |_, _| n085_ret(1));
    args![this, other].to_vec()
}

fn prepare_resolve_weather_resolves_with_an_owner(e: &mut Engine) -> Vec<u32> {
    let (this, owner) = resolve_rig(e);
    args![this, owner].to_vec()
}

fn prepare_resolve_weather_reports_an_unnamed_or_unknown_owner(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, owner) = resolve_rig(e);
    e.register_double(NAME_LENGTH, |_, _| 0u32.into_ret());
    if stage == 0 {
        return args![this, owner].to_vec();
    }

    e.call(0x0058_20a0, &args![this, owner]);

    let (this, _) = resolve_rig(e);
    args![this, 0u32].to_vec()
}

fn prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = measured_engine(e);
    let (v1, v3, v2, v2b) = (
        measured(e, 1.0),
        measured(e, 3.0),
        measured(e, 2.0),
        measured(e, 2.0),
    );
    let leaf = |e: &mut Engine, g: &Graph, collision: u32| {
        let node = graph_node(e, g, &[]);
        e.mem.set_u32(node + 0x10, collision);
        node
    };
    let (n1, n3, n2, n2b) = (
        leaf(e, &g, v1),
        leaf(e, &g, v3),
        leaf(e, &g, v2),
        leaf(e, &g, v2b),
    );
    let root = graph_node(e, &g, &[n1, n3, n2]);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(root)]);

    let ties = graph_node(e, &g, &[n2, n2b]);
    if stage == 1 {
        return args![p(ties)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(ties)]);

    let own_high = measured(e, 5.0);
    let own_equal = measured(e, 3.0);
    let own_low = measured(e, 2.0);
    let parent = graph_node(e, &g, &[n3]);
    e.mem.set_u32(parent + 0x10, own_high);
    if stage == 2 {
        return args![p(parent)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(parent)]);
    e.mem.set_u32(parent + 0x10, own_equal);
    if stage == 3 {
        return args![p(parent)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(parent)]);
    e.mem.set_u32(parent + 0x10, own_low);
    if stage == 4 {
        return args![p(parent)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(parent)]);

    e.mem.set_u32(parent + 0x10, 0);
    if stage == 5 {
        return args![p(parent)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(parent)]);
    let bare = graph_node(e, &g, &[]);
    if stage == 6 {
        return args![p(bare)].to_vec();
    }

    e.call(0x004b_52f0, &args![p(bare)]);
    if stage == 7 {
        return args![Ptr::<()>::NULL].to_vec();
    }

    e.call(0x004b_52f0, &args![Ptr::<()>::NULL]);

    e.mem.set_u32(bare + 0x10, own_low);
    args![p(bare)].to_vec()
}

fn prepare_self_damage_goes_to_every_reference_in_the_map(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    use std::cell::Cell;
    use std::rc::Rc;
    destructible_engine(e);
    reference_doubles(e);
    e.register_double(0x0084_d030, |_, _a| 2.0f32.into_ret());
    e.register_double(0x004b_9ba0, |_, _a| ret(1));
    let actor = make_reference(e, 0, 50.0);
    e.mem.set_u32(actor + 0x154, 1);
    let plain = make_reference(e, 0, 50.0);
    let skipped = make_reference(e, 0, 50.0);
    e.mem.set_u32(skipped + 0x15c, 1);
    let entries = [
        (actor, 10u32, 2u32),
        (plain, 4, 3),
        (skipped, 6, 0),
        (0, 0, 0),
    ];
    let step = Rc::new(Cell::new(0usize));
    let counter = step.clone();
    e.register_double(0x006b_7f20, move |e, a| {
        let (key, value, next) = entries[counter.get()];
        counter.set(counter.get() + 1);
        e.mem.set_u32(a[1], next);
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], value);
        Ret::default()
    });

    e.register_double(REFERENCE_TEST_A, |e, a| ret(e.mem.u32(a[0] + 0x15c)));
    e.register_double(REFERENCE_TEST_B, |_, _| Ret::default());
    e.register_double(0x0043_d4d0, |_, _a| ret(0x011c_3ea8));
    e.set_global(0x011c_3ea8, 1u32);
    noop(e, &[REFERENCE_SLOT_338, REFERENCE_SLOT_144]);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x0047_72f0, &args![]);
    let log = std::mem::take(e.call_log.as_mut().unwrap());
    let _slots: Vec<_> = log
        .iter()
        .filter(|(a, _)| *a == REFERENCE_SLOT_338 || *a == REFERENCE_SLOT_144)
        .cloned()
        .collect();

    e.set_global(0x011c_3ea8, 0u32);
    step.set(0);
    e.register_double(0x0045_37b0, |_, _| ret(0x5000));
    noop(e, &[0x0087_af50]);
    args![].to_vec()
}

fn prepare_swap_init_item_resolves_the_pairs_and_drops_empty_maps(e: &mut Engine) -> Vec<u32> {
    let this: Ptr = Ptr::new(e.mem.alloc(0x15c));
    let maps = map_doubles(e);
    let form = e.mem.alloc(8);
    let vtable = e.mem.alloc(0x134);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(vtable + 0x130, 0x7500_0130);
    e.register_double(0x7500_0130, |_, _| n085_ret(0x4e41));

    e.mem.set_u32(this.addr(), 0x6000);
    let map_vtable = e.mem.alloc(4);
    e.mem.set_u32(map_vtable, 0x7600_0000);
    let second = e.mem.alloc(0x10);
    e.mem.set_u32(second, map_vtable);
    e.mem.set_u32(this.addr() + 4, second);
    maps.borrow_mut()
        .insert(0x6000, vec![(0x11, 0x12), (0x91, 0x92)]);
    maps.borrow_mut().insert(second, vec![(0x93, 0)]);
    quiet(e, &[0x7600_0000, LOG, FREE]);
    e.register_double(ALLOCATE, |e, a| n085_ret(e.mem.alloc(a[0])));
    e.register_double(GET_FILE, |_, _| n085_ret(0x7f));
    e.register_double(ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });
    e.register_double(LOOKUP_FORM, |_, a| n085_ret(a[0]));
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        n085_ret(if a[0] & 0xf0 == 0x10 {
            a[0] + 0x1000
        } else {
            0
        })
    });

    let m = maps.clone();
    e.register_double(FORM_ID, move |_, a| {
        n085_ret(m.borrow().get(&a[0]).map_or(0xabcd, |v| v.len() as u32))
    });
    args![this, form].to_vec()
}

fn prepare_picking_recurses_over_the_children_and_picks_the_leaves(e: &mut Engine) -> Vec<u32> {
    let w = pick_world(e, false, vec![1]);
    args![w.object, w.origin, w.direction, 5.0f32, w.root].to_vec()
}

fn prepare_picking_without_a_hit_is_false(e: &mut Engine) -> Vec<u32> {
    let w = pick_world(e, false, vec![]);
    args![w.object, w.origin, w.direction, 5.0f32, w.root].to_vec()
}

fn prepare_picking_skips_nodes_too_far_from_the_ray_origin(e: &mut Engine) -> Vec<u32> {
    let w = pick_world(e, false, vec![0, 1]);

    let far = p(floats(e, &[100.0, 0.0, 0.0]));
    args![w.object, far, w.direction, 5.0f32, w.root].to_vec()
}

fn prepare_picking_stops_at_a_node_both_checks_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = pick_world(e, true, vec![0, 1]);
    if stage == 0 {
        return args![w.object, w.origin, w.direction, 5.0f32, w.root].to_vec();
    }

    let _ = e
        .call(
            0x004b_2800,
            &args![w.object, w.origin, w.direction, 5.0f32, w.root],
        )
        .bool();

    args![Ptr::<()>::NULL, w.origin, w.direction, 5.0f32, w.root].to_vec()
}

fn prepare_init_item_resolves_the_ids_and_logs_what_it_cannot_find(e: &mut Engine) -> Vec<u32> {
    init_engine(e);
    let owner = make_owner(e, 0x20, true);

    let spec = StageSpec {
        explosion: 0x10,
        debris: 0x20,
        model: 0x7000,
        ..StageSpec::default()
    };
    let (this, _data) = make_component(e, 100, &[spec]);
    args![this, owner].to_vec()
}

fn prepare_init_item_names_the_owner_by_id_without_a_name_and_as_unknown_without_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    init_engine(e);
    let owner = make_owner(e, 0x20, false);
    let spec = StageSpec {
        explosion: 0x20,
        ..StageSpec::default()
    };
    let (this, _) = make_component(e, 100, &[spec]);
    if stage == 0 {
        return args![this, owner].to_vec();
    }

    e.call(0x0047_8be0, &args![this, owner]);
    let _ = log_of(e);

    init_engine(e);
    let failing = StageSpec {
        explosion: 0x20,
        debris: 0x20,
        ..StageSpec::default()
    };
    let (this, _) = make_component(e, 100, &[StageSpec::default(), failing]);
    args![this, 0u32].to_vec()
}

fn prepare_init_item_takes_the_health_of_actor_bases(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (form_type, _health) = [(0x29u8, 100u32), (0x2a, 777), (0x2b, 777), (0x2c, 100)][0];

    init_engine(e);
    let owner = make_owner(e, form_type, false);
    let (this, _data) = make_component(e, 100, &[]);
    if stage == 0 {
        return args![this, owner].to_vec();
    }

    e.call(0x0047_8be0, &args![this, owner]);

    let (form_type, _health) = [(0x29u8, 100u32), (0x2a, 777), (0x2b, 777), (0x2c, 100)][1];

    init_engine(e);
    let owner = make_owner(e, form_type, false);
    let (this, _data) = make_component(e, 100, &[]);
    if stage == 1 {
        return args![this, owner].to_vec();
    }

    e.call(0x0047_8be0, &args![this, owner]);

    let (form_type, _health) = [(0x29u8, 100u32), (0x2a, 777), (0x2b, 777), (0x2c, 100)][2];

    init_engine(e);
    let owner = make_owner(e, form_type, false);
    let (this, _data) = make_component(e, 100, &[]);
    if stage == 2 {
        return args![this, owner].to_vec();
    }

    e.call(0x0047_8be0, &args![this, owner]);

    let (form_type, _health) = [(0x29u8, 100u32), (0x2a, 777), (0x2b, 777), (0x2c, 100)][3];

    init_engine(e);
    let owner = make_owner(e, form_type, false);
    let (this, _data) = make_component(e, 100, &[]);
    if stage == 3 {
        return args![this, owner].to_vec();
    }

    e.call(0x0047_8be0, &args![this, owner]);

    init_engine(e);
    let owner = make_owner(e, 0x2a, false);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    args![this, owner].to_vec()
}

fn prepare_the_time_to_the_first_matching_stage_adds_up_the_stages(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    limit_engine(e);
    let explosion = limit_explosion(e, 5.0, 3.0);
    let stages = [
        StageSpec {
            percentage: 100,
            rate: 2,
            ..StageSpec::default()
        },
        StageSpec {
            percentage: 60,
            rate: 4,
            explosion,
            ..StageSpec::default()
        },
        StageSpec {
            percentage: 20,
            rate: 0,
            ..StageSpec::default()
        },
    ];
    let (this, _) = make_component(e, 100, &stages);
    let out = e.mem.alloc(4);
    if stage == 0 {
        return args![this, 80u32, 2.0f32, 2.0f32, out].to_vec();
    }

    let _result = e
        .call(0x0047_7a50, &args![this, 80u32, 2.0f32, 2.0f32, out])
        .f32();

    e.mem.set_u32(out, 0);
    if stage == 1 {
        return args![this, 80u32, 9.0f32, 2.0f32, out].to_vec();
    }

    let _ = e
        .call(0x0047_7a50, &args![this, 80u32, 9.0f32, 2.0f32, out])
        .f32();

    let stages = [StageSpec {
        percentage: 70,
        rate: 0,
        explosion,
        ..StageSpec::default()
    }];
    let (this, _) = make_component(e, 100, &stages);
    args![this, 80u32, 2.0f32, 2.0f32, 0u32].to_vec()
}

fn prepare_the_total_of_the_walk_includes_every_stage_passed(e: &mut Engine) -> Vec<u32> {
    limit_engine(e);
    let explosion = limit_explosion(e, 5.0, 3.0);
    let stages = [
        StageSpec {
            percentage: 100,
            rate: 2,
            ..StageSpec::default()
        },
        StageSpec {
            percentage: 60,
            rate: 4,
            ..StageSpec::default()
        },
        StageSpec {
            percentage: 20,
            explosion,
            ..StageSpec::default()
        },
    ];
    let (this, _) = make_component(e, 100, &stages);
    args![this, 80u32, 2.0f32, 2.0f32, 0u32].to_vec()
}

fn prepare_a_stage_record_fills_its_stage_and_the_model_chunks_follow(e: &mut Engine) -> Vec<u32> {
    let _ = load_engine(
        e,
        vec![
            (CHUNK_DSTD, stage_record()),
            (CHUNK_DMDL, b"abc\0".to_vec()),
            (CHUNK_DMDT, vec![]),
            (CHUNK_DMDS, vec![1, 2, 3]),
            (CHUNK_DSTF, vec![]),
            (CHUNK_DMDL, b"zzz\0".to_vec()),
        ],
        0,
    );
    let path: Rc<RefCell<Vec<u8>>> = Rc::default();
    let sink = path.clone();
    e.register_double(MODEL_SLOT_LOAD, move |e, a| {
        *sink.borrow_mut() = e.mem.bytes(a[1], 4);
        Ret::default()
    });
    let spec = StageSpec {
        percentage: 10,
        ..StageSpec::default()
    };
    let (this, _data) = make_component(e, 100, &[spec, spec]);
    let file = e.mem.alloc(0x10);
    args![this, file].to_vec()
}

fn prepare_a_stage_record_beyond_the_stage_count_is_ignored(e: &mut Engine) -> Vec<u32> {
    let mut record = stage_record();
    record[1] = 5;
    let _state = load_engine(
        e,
        vec![(CHUNK_DSTD, record), (CHUNK_DMDL, b"abc\0".to_vec())],
        1,
    );
    let (this, _) = make_component(e, 100, &[StageSpec::default()]);
    let file = e.mem.alloc(0x10);
    args![this, file].to_vec()
}

fn prepare_the_header_chunk_fills_the_data_and_allocates_the_stages(e: &mut Engine) -> Vec<u32> {
    let mut header = 500u32.to_le_bytes().to_vec();
    header.extend_from_slice(&[3, 2, 0, 0]);
    let _state = load_engine(e, vec![(CHUNK_DEST, header)], 1);

    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    let file = e.mem.alloc(0x10);
    args![this, file].to_vec()
}

fn prepare_an_old_format_header_is_logged_and_the_data_dropped(e: &mut Engine) -> Vec<u32> {
    let _state = load_engine(e, vec![(CHUNK_DEST, vec![0; 4])], 0);
    let (this, _data) = make_component(e, 100, &[]);
    let table = e.mem.alloc(0x400);
    e.mem.set_u32(table + 0x130, FORM_SLOT_NAME);
    e.mem.set_u32(this.addr(), table);
    let file = e.mem.alloc(0x10);
    args![this, file].to_vec()
}

fn prepare_loading_needs_a_form_and_a_file(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _state = load_engine(e, vec![], 0);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0047_81e0, &args![this, 0u32]);
    args![0u32, 0x1000u32].to_vec()
}

fn prepare_combat_rating_scales_by_class_and_ammunition(e: &mut Engine, stage: u32) -> Vec<u32> {
    formula_engine(e);
    let weapon = object(e, 0x140);
    let holder = object_with_vtable(e, 0);
    returns_u32(e, FORM_TYPE_BYTE, 0x2b);
    returns_f32(e, WEAPON_DAMAGE_FIGURE, 100.0);
    returns_u32(e, EQUIPMENT_CLASS, 3);
    returns_u32(e, FAKE_SLOT_188, 0x6000);
    returns_u32(e, COMBAT_RATING_MODIFIER, 1);
    returns_u32(e, WEAPON_IS_GUN_TYPE, 1);
    let args_for = |ammo: u32| args![holder, weapon, 1.0f32, ammo, 0u32, 0u32];
    if stage == 0 {
        return (args_for(0)).to_vec();
    }

    let _ = e.call(0x0064_6060, &args_for(0)).f32();

    e.mem.set_u32(weapon.addr() + 0x12c, 0x40);
    (args_for(0)).to_vec()
}

fn prepare_combat_rating_of_other_holders_uses_the_owner_sub_object(e: &mut Engine) -> Vec<u32> {
    formula_engine(e);
    let weapon = object(e, 0x140);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    e.register_double(WEAPON_DAMAGE_FIGURE, move |_, a| {
        log.borrow_mut().push(a[0]);
        50.0f32.into_ret()
    });
    returns_u32(e, FORM_TYPE_BYTE, 0x10);
    returns_u32(e, EQUIPMENT_CLASS, 4);
    returns_u32(e, ACTOR_RATING_VALUE, 0);
    args![0x8000u32, weapon, 1.0f32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_remove_editor_markers_removes_the_marker_node_it_starts_on(e: &mut Engine) -> Vec<u32> {
    let g = marker_engine(e);

    let marker = graph_node(e, &g, &[]);
    set_name(e, marker, "EditorMarker");
    e.mem.set_u32(marker + 0x2c, 0x2222);
    let target = graph_node(e, &g, &[]);
    let controller = e.mem.alloc(8);
    e.mem.set_u32(controller, target);
    e.mem.set_u32(marker + 0x24, controller);
    let parent = graph_node(e, &g, &[]);
    e.mem.set_u32(marker + 0x18, parent);
    args![p(marker)].to_vec()
}

fn prepare_remove_editor_markers_searches_the_children_of_a_known_root(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = marker_engine(e);
    let target = graph_node(e, &g, &[]);
    e.set_global(MARKER_ROOT, 0x1234u32);
    e.set_global(MARKER_CONTROLLER, target);
    let marker = graph_node(e, &g, &[]);
    let below = graph_node(e, &g, &[]);
    let marker = {
        g.children.borrow_mut().insert(marker, vec![below]);
        marker
    };
    set_name(e, marker, "EditorMarker");
    let parent = graph_node(e, &g, &[]);
    e.mem.set_u32(marker + 0x18, parent);
    let other = graph_node(e, &g, &[]);
    let root = graph_node(e, &g, &[other, marker]);
    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5d10, &args![p(root)]);

    let _virtuals = g.virtuals.borrow().clone();

    g.virtuals.borrow_mut().clear();
    e.set_global(MARKER_CONTROLLER, 0u32);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5d10, &args![p(root)]);

    g.virtuals.borrow_mut().clear();
    e.mem.set_u32(marker + 0x18, 0);
    args![p(root)].to_vec()
}

fn prepare_remove_editor_markers_remembers_a_root_with_the_extra_data_and_drops_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let g = marker_engine(e);
    let target = graph_node(e, &g, &[]);
    let controller = e.mem.alloc(8);
    e.mem.set_u32(controller, target);
    let leaf = graph_node(e, &g, &[]);
    set_name(e, leaf, "Plain");
    let root = graph_node(e, &g, &[leaf]);
    e.mem.set_u32(root + 0x2c, 0x2222);
    e.mem.set_u32(root + 0x24, controller);

    if stage == 0 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5d10, &args![p(root)]);
    let _ = take_log(e);

    e.mem.set_u32(root + 0x2c, 0x3333);
    if stage == 1 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5d10, &args![p(root)]);
    e.mem.set_u32(root + 0x2c, 0);
    if stage == 2 {
        return args![p(root)].to_vec();
    }

    e.call(0x004b_5d10, &args![p(root)]);
    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_copying_a_stage_replaces_its_model_with_a_copy(e: &mut Engine) -> Vec<u32> {
    destructible_engine(e);
    memory_doubles(e);
    model_doubles(e);
    let from_model = make_model(e);
    let old_model = make_model(e);
    let from = StageSpec {
        percentage: 33,
        model: from_model,
        ..base_spec()
    };
    let to = StageSpec {
        model: old_model,
        ..StageSpec::default()
    };
    let (_, from_data) = make_component(e, 10, &[from]);
    let (_, to_data) = make_component(e, 10, &[to]);
    let from_stage = stage_at(e, from_data, 0);
    let to_stage = stage_at(e, to_data, 0);
    args![to_stage, from_stage].to_vec()
}

fn prepare_copying_a_stage_without_a_model_drops_the_model_and_a_null_source_does_nothing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    destructible_engine(e);
    memory_doubles(e);
    model_doubles(e);
    let old_model = make_model(e);
    let to = StageSpec {
        model: old_model,
        ..StageSpec::default()
    };
    let (_, to_data) = make_component(e, 10, &[to]);
    let (_, from_data) = make_component(e, 10, &[base_spec()]);
    let to_stage = stage_at(e, to_data, 0);
    let from_stage = stage_at(e, from_data, 0);
    if stage == 0 {
        return args![to_stage, 0u32].to_vec();
    }

    e.call(0x0047_8fd0, &args![to_stage, 0u32]);

    args![to_stage, from_stage].to_vec()
}

fn prepare_repair_lowers_the_health_to_the_stage_reached(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    destructible_engine(e);
    node_doubles(e);
    reference_doubles(e);
    noop(e, &[0x0042_e150]);
    e.register_double(0x007a_f430, |_, _| ret(0x4242));
    let stages = [
        StageSpec {
            percentage: 80,
            rate: 5,
            model: 0x100,
            ..StageSpec::default()
        },
        StageSpec {
            percentage: 50,
            rate: 7,
            model: 0x200,
            ..StageSpec::default()
        },
        StageSpec {
            percentage: 20,
            rate: 9,
            ..StageSpec::default()
        },
    ];
    let (this, _) = make_component(e, 100, &stages);

    let reference = make_reference(e, 0, 60.0);
    if stage == 0 {
        return args![this, reference].to_vec();
    }

    e.call(0x0047_7090, &args![this, reference]);
    let _ = std::mem::take(e.call_log.as_mut().unwrap());

    let (high, _) = make_component(
        e,
        100,
        &[StageSpec {
            percentage: 90,
            rate: 3,
            ..StageSpec::default()
        }],
    );
    e.mem.set_f32(reference + 0x180, 60.0);
    if stage == 1 {
        return args![high, reference].to_vec();
    }

    e.call(0x0047_7090, &args![high, reference]);

    let (stop, _) = make_component(
        e,
        100,
        &[StageSpec {
            percentage: 40,
            rate: 0,
            ..StageSpec::default()
        }],
    );
    if stage == 2 {
        return args![stop, reference].to_vec();
    }

    e.call(0x0047_7090, &args![stop, reference]);

    e.mem.set_f32(reference + 0x180, -1.0);
    args![this, reference].to_vec()
}

fn prepare_copy_takes_the_layers_blocks_and_rebuilds_the_sounds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    n045_engine(e);
    let this = e.mem.alloc(0x374);
    let source = e.mem.alloc(0x374);
    e.mem.set_u32(source + 0x368, 1);
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 8, 0x0050_0000);
    e.register_double(0x0050_0000, ok);
    e.mem.set_u32(this + 0x34, vt);
    e.mem.set_u32(this + 0xc8, vt);
    let record = e.mem.alloc(8);
    e.mem.set_u32(record, 0x11);
    e.mem.set_u32(record + 4, 0x22);
    e.mem.set_u32(source + 0x1f8, record);
    e.register_double(ALLOCATE, |_, _| 0x9000u32.into_ret());
    e.register_double(SOUND_RECORD_CTOR, |_, a| a[0].into_ret());
    let added = std::rc::Rc::new(std::cell::Cell::new(0));
    let a2 = added.clone();
    e.register_double(APPEND_RACE_ENTRY, move |e, a| {
        a2.set(e.mem.u32(a[1]));
        Ret::default()
    });
    if stage == 0 {
        return ([this, 0]).to_vec();
    }

    e.call(0x0058_1630, &[this, 0]);

    if stage == 1 {
        return ([this, source]).to_vec();
    }

    e.call(0x0058_1630, &[this, source]);
    let _ = std::mem::take(e.call_log.as_mut().unwrap());

    e.register_double(ALLOCATE, |_, _| Ret::default());
    ([this, source]).to_vec()
}

fn prepare_the_face_nodes_are_built_and_marked(e: &mut Engine) -> Vec<u32> {
    let callees = [
        0x0040_4eb0,
        0x0040_4ee0,
        0x00a5_b950,
        0x0043_81b0,
        0x005d_d590,
        0x005d_d6f0,
        0x0065_4720,
        0x0065_5fa0,
    ];
    face_engine(e);
    for c in callees {
        e.register_double(c, |_, _| Ret::default());
    }
    e.register_double(RACE_FACE_COORD, |_, _| race_ret(0x0c00));
    e.register_double(EYE_LIST, |_, _| race_ret(0));
    e.register_double(0x0043_8170, |_, a| race_ret(a[1]));

    e.register_double(0x00aa_13e0, |e, a| race_ret(e.mem.alloc(a[0])));
    e.register_double(0x0064_9680, |_, a| race_ret(a[0]));
    e.register_double(0x0066_28c0, |e, a| {
        e.mem.set_u32(a[0], VTABLE);
        race_ret(a[0])
    });
    e.register_double(FORM_ID, |_, _| race_ret(7));
    let r = e.mem.alloc(0x510);
    let outs = e.mem.alloc(8);
    args![r, outs, outs + 4, 0x0777u32, 1u32, 0x1ffu32, 0u32].to_vec()
}

fn prepare_tint_scenegraph_makes_the_effect_data_once_and_shares_it(e: &mut Engine) -> Vec<u32> {
    let g = tint_engine(e);
    let (root, _first, _second) = tint_tree(e, &g);
    let colour = p(floats(e, &[0.25, 0.5, 0.75]));
    args![p(root), colour, Ptr::<()>::NULL].to_vec()
}

fn prepare_tint_scenegraph_uses_the_effect_data_it_is_given(e: &mut Engine) -> Vec<u32> {
    let g = tint_engine(e);
    let (root, _, _) = tint_tree(e, &g);
    let colour = p(floats(e, &[1.0, 1.0, 1.0]));
    let data = e.mem.alloc(0x74);
    args![p(root), colour, p(data)].to_vec()
}

fn prepare_missing_data_and_failed_casts_differ_unless_both_are_empty(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    copy_engine(e);
    let (with_data, _) = make_component(e, 100, &[]);
    let without: Ptr<BGSDestructibleObjectForm> = e.new_object();
    let other_without: Ptr<BGSDestructibleObjectForm> = e.new_object();
    if stage == 0 {
        return args![with_data, without].to_vec();
    }

    e.call(0x0047_8900, &args![with_data, without]);
    if stage == 1 {
        return args![without, with_data].to_vec();
    }

    e.call(0x0047_8900, &args![without, with_data]);
    if stage == 2 {
        return args![without, other_without].to_vec();
    }

    e.call(0x0047_8900, &args![without, other_without]);
    args![with_data, 0u32].to_vec()
}

fn prepare_the_replacement_models_are_compared_by_presence_and_by_the_model_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (answer, _expected) = [(0u32, false), (1, true)][0];

    copy_engine(e);
    let ours_model = make_model(e);
    let theirs_model = make_model(e);
    e.mem.set_u32(ours_model + 0x10, answer);
    let spec = StageSpec {
        model: ours_model,
        ..base_spec()
    };
    let (ours, _) = make_component(e, 100, &[spec]);
    let spec = StageSpec {
        model: theirs_model,
        ..base_spec()
    };
    let (theirs, _) = make_component(e, 100, &[spec]);
    args![ours, theirs].to_vec()
}

fn prepare_the_replacement_models_are_compared_by_presence_and_by_the_model_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (answer, _expected) = [(0u32, false), (1, true)][1];

    copy_engine(e);
    let ours_model = make_model(e);
    let theirs_model = make_model(e);
    e.mem.set_u32(ours_model + 0x10, answer);
    let spec = StageSpec {
        model: ours_model,
        ..base_spec()
    };
    let (ours, _) = make_component(e, 100, &[spec]);
    let spec = StageSpec {
        model: theirs_model,
        ..base_spec()
    };
    let (theirs, _) = make_component(e, 100, &[spec]);
    args![ours, theirs].to_vec()
}

fn prepare_compare_checks_sounds_layers_and_blocks(e: &mut Engine, stage: u32) -> Vec<u32> {
    n045_engine(e);
    let this = e.mem.alloc(0x374);
    let source = e.mem.alloc(0x374);
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 0xc, 0x0050_0000);
    e.register_double(0x0050_0000, |_, _| Ret::default());
    e.mem.set_u32(this + 0xc8, vt);
    e.register_double(COMPARE_ALL_COMPONENTS, |_, _| Ret::default());
    let s1 = e.mem.alloc(8);
    let s2 = e.mem.alloc(8);
    e.mem.set_u32(this + 0x1f8, s1);
    e.mem.set_u32(source + 0x1f8, s2);
    if stage == 0 {
        return ([this, 0]).to_vec();
    }

    e.call(0x0058_1880, &[this, 0]);
    if stage == 1 {
        return ([this, source]).to_vec();
    }

    e.call(0x0058_1880, &[this, source]);
    e.mem.set_u8(s2 + 7, 1);
    if stage == 2 {
        return ([this, source]).to_vec();
    }

    e.call(0x0058_1880, &[this, source]);
    e.mem.set_u8(s2 + 7, 0);
    e.mem.set_u32(source + 0x1f8, 0);
    if stage == 3 {
        return ([this, source]).to_vec();
    }

    e.call(0x0058_1880, &[this, source]);
    e.mem.set_u32(source + 0x1f8, s2);
    e.mem.set_u8(source + 0x238 + 0x12f, 3);
    if stage == 4 {
        return ([this, source]).to_vec();
    }

    e.call(0x0058_1880, &[this, source]);
    e.mem.set_u8(source + 0x238 + 0x12f, 0);
    e.mem.set_u32(source + 0x368, 1);
    if stage == 5 {
        return ([this, source]).to_vec();
    }

    e.call(0x0058_1880, &[this, source]);
    e.register_double(COMPARE_ALL_COMPONENTS, |_, _| 1u32.into_ret());
    e.mem.set_u32(source + 0x368, 0);
    ([this, source]).to_vec()
}

fn prepare_save_writes_the_weather_chunks_in_order(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    n045_engine(e);
    let swap = std::rc::Rc::new(std::cell::Cell::new(false));
    let s = swap.clone();
    e.register_double(SWAPS_BYTE_ORDER, move |_, _| u32::from(s.get()).into_ret());
    let this = e.mem.alloc(0x374);
    e.mem.set_u32(this + 0x368, 2);
    let modifier = e.mem.alloc(0x10);
    e.mem.set_u32(modifier + 0xc, 0x77);
    e.mem.set_u32(this + 0x18 + 4 + 2 * 4, modifier);
    let sound = e.mem.alloc(8);
    e.mem.set_u32(this + 0x1f8, sound);
    if stage == 0 {
        return ([this]).to_vec();
    }

    e.call(0x0058_13d0, &[this]);
    let _ = std::mem::take(e.call_log.as_mut().unwrap());

    swap.set(true);
    ([this]).to_vec()
}

fn prepare_muzzle_of_a_non_actor_is_the_fire_node_or_the_position(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = weapon(e);
    let (_, _, result) = muzzle_doubles(e);
    let reference = e.mem.alloc(0x40);
    give_vtable(
        e,
        reference,
        &[
            (REFERENCE_IS_ACTOR_SLOT, 0x00dd_0100),
            (REFERENCE_GET_3D_SLOT, 0x00dd_01d0),
        ],
    );
    returning(e, 0x00dd_0100, 0);
    returning(e, 0x00dd_01d0, 0x5000);
    returning(e, WEAPON_FLAG_20_TEST, 0);
    returning(e, FIND_NODE_BY_NAME, 0x6000);
    if stage == 0 {
        return args![w, result, reference].to_vec();
    }

    let _ = e.call(0x0052_57a0, &args![w, result, reference]).u32();

    returning(e, FIND_NODE_BY_NAME, 0);
    args![w, result, reference].to_vec()
}

fn prepare_muzzle_of_an_actor_is_raised_by_its_height(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = weapon(e);
    let (_, _, result) = muzzle_doubles(e);
    let (actor, process) = actor_with_items(e, 0, 0);
    give_vtable(
        e,
        actor,
        &[
            (REFERENCE_IS_ACTOR_SLOT, 0x00dd_0100),
            (ACTOR_GET_BIPED_SLOT, 0x00dd_01ec),
        ],
    );
    returning(e, 0x00dd_0100, 1);
    returning(e, 0x00dd_01ec, 0x321);

    let vtable = e.mem.u32(process);
    e.mem
        .set_u32(vtable + PROCESS_GET_WEAPON_NODE_SLOT, 0x00dd_0190);
    e.register_double(0x00dd_0190, |_, a| Ret {
        eax: if a[1] == 0x321 { 0x6100 } else { 0 },
        ..Ret::default()
    });
    returning_float(e, ACTOR_GET_HEIGHT, 1.5);
    e.register_double(GET_WEAPON_TYPE, |_, _| Ret {
        eax: 10,
        ..Ret::default()
    });
    if stage == 0 {
        return args![w, result, actor].to_vec();
    }

    e.call(0x0052_57a0, &args![w, result, actor]);

    e.register_double(0x00dd_0190, |_, _| Ret::default());
    args![w, result, actor].to_vec()
}

fn prepare_copying_creates_the_data_and_copies_the_stages(e: &mut Engine) -> Vec<u32> {
    copy_engine(e);
    let source_stages = [
        StageSpec {
            damage_stage: 1,
            percentage: 90,
            flags: 2,
            rate: 3,
            explosion: 0x5000,
            debris: 0x6000,
            count: 7,
            model: 0,
        },
        StageSpec {
            percentage: 30,
            ..StageSpec::default()
        },
    ];
    let (other, source) = make_component(e, 77, &source_stages);
    e.set(source, DestructibleObjectData::cFlags, 3);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    args![this, other].to_vec()
}

fn prepare_copying_over_existing_data_deletes_its_stages_first(e: &mut Engine) -> Vec<u32> {
    copy_engine(e);
    let (other, _) = make_component(
        e,
        50,
        &[StageSpec {
            percentage: 12,
            ..StageSpec::default()
        }],
    );
    let (this, old) = make_component(e, 10, &[StageSpec::default(); 3]);
    let _ = e.get(old, DestructibleObjectData::pStagesArray);
    let _ = stage_at(e, old, 1);
    args![this, other].to_vec()
}

fn prepare_copying_from_nothing_deletes_the_data(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.call_log = Some(Vec::new());
    copy_engine(e);
    let (this, _data) = make_component(e, 10, &[]);
    let empty: Ptr<BGSDestructibleObjectForm> = e.new_object();
    if stage == 0 {
        return args![this, empty].to_vec();
    }

    e.call(0x0047_86e0, &args![this, empty]);
    let _ = log_of(e);

    let (this, _data) = make_component(e, 10, &[]);
    args![this, 0u32].to_vec()
}

fn prepare_mesh_makes_the_default_weather(e: &mut Engine) -> Vec<u32> {
    e.map(0x0103_1000, 0x1000);
    e.mem.set_u32(FOG_FAR_DEFAULT, 0x46d9_999a);
    e.mem.set_u32(FOG_POWER_DEFAULT, 0x4820_0000);
    e.register_double(SET_STRING, |_, _| Ret::default());
    let this = e.mem.alloc(0x374);
    args![this].to_vec()
}

fn prepare_mesh_quiets_a_signalling_fog_default(e: &mut Engine) -> Vec<u32> {
    e.map(0x0103_1000, 0x1000);
    e.mem.set_u32(FOG_FAR_DEFAULT, 0x7f80_0001);
    e.register_double(SET_STRING, |_, _| Ret::default());
    let this = e.mem.alloc(0x374);
    args![this].to_vec()
}

fn prepare_knockdown_needs_health_left_and_a_big_enough_blow(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let target = knockdown_world(e);
    if stage == 0 {
        return args![target, 100i32].to_vec();
    }

    e.call(0x0064_6400, &args![target, 100i32]);
    if stage == 1 {
        return args![target, 150i32].to_vec();
    }

    e.call(0x0064_6400, &args![target, 150i32]);
    args![target, 120i32].to_vec()
}

fn prepare_knockdown_by_a_big_share_of_the_maximum_health(e: &mut Engine) -> Vec<u32> {
    let target = knockdown_world(e);
    e.register_double(FAKE_SLOT_C, |_, _| 300.0f32.into_ret());
    args![target, 120i32].to_vec()
}

fn prepare_knockdown_rolls_against_the_chance(e: &mut Engine, stage: u32) -> Vec<u32> {
    let target = knockdown_world(e);

    set_rolls(e, &[499]);
    if stage == 0 {
        return args![target, 40i32].to_vec();
    }

    e.call(0x0064_6400, &args![target, 40i32]);
    set_rolls(e, &[500]);
    args![target, 40i32].to_vec()
}

fn prepare_knockdown_below_the_current_health_threshold_never_happens(e: &mut Engine) -> Vec<u32> {
    let target = knockdown_world(e);
    args![target, 10i32].to_vec()
}

fn prepare_init_item_does_nothing_when_form_flag_eight_is_set(e: &mut Engine) -> Vec<u32> {
    let w = weapon(e);
    returning(e, FORM_FLAG_8_TEST, 1);
    args![w].to_vec()
}

fn prepare_init_item_resolves_form_ids_and_logs_the_ones_that_do_not(e: &mut Engine) -> Vec<u32> {
    init_item_doubles(e);
    let w = weapon(e);
    give_vtable(
        e,
        w.addr(),
        &[(FORM_GET_OBJECT_TYPE_NAME_SLOT, 0x00dd_0130)],
    );
    returning(e, 0x00dd_0130, 0xBEEF);
    e.mem.set_u32(w.addr() + 0xC, 0x1234);
    e.mem.set_u32(w.addr() + 0x21C, 5);
    e.mem.set_u32(w.addr() + 0x220, 0xFF);
    e.mem.set_u32(w.addr() + 0x250, 6);
    let _ = recording(e, EQUIPMENT_LOG_MESSAGE);
    let _ = recording(e, FORM_SET_FLAG_8);
    args![w].to_vec()
}

fn prepare_init_item_resolves_the_projectile_scope_and_spell_effects(e: &mut Engine) -> Vec<u32> {
    init_item_doubles(e);
    let w = weapon(e);
    form_id_getter(e);

    returning(e, GET_PROJECTILE, 0x30);
    returning(e, GET_SCOPE_EFFECT, 0x31);
    returning(e, GET_CRITICAL_EFFECT, 0x32);
    returning(e, GET_VATS_SPECIAL_EFFECT, 0x33);
    let _ = recording(e, SET_SCOPE_EFFECT);
    let _ = recording(e, SET_VATS_SPECIAL_EFFECT);
    let _ = recording(e, EQUIPMENT_LOG_MESSAGE);
    args![w].to_vec()
}

fn prepare_init_item_clamps_speed_and_multiplier_and_sets_the_flags(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    init_item_doubles(e);
    let w = weapon(e);
    let data = weapon_data(w);
    e.set(data, ObjWeap::fSpeed, -2.0);
    e.set(data, ObjWeap::fAttackMult, 0.0);
    e.set(data, ObjWeap::cReloadAnim, 0x13);
    e.mem.set_u8(0x6000, 1);
    if stage == 0 {
        return args![w].to_vec();
    }

    e.call(0x0051_e420, &args![w]);

    e.set(data, ObjWeap::fSpeed, 0.5);
    e.set(data, ObjWeap::cReloadAnim, 0x12);
    args![w].to_vec()
}

fn prepare_save_writes_ids_for_the_pointers_and_restores_them(e: &mut Engine) -> Vec<u32> {
    save_doubles(e);
    let w = weapon(e);
    let sound = equipment_form_with_id(e, 0x111);
    let impact = equipment_form_with_id(e, 0x222);
    let projectile = equipment_form_with_id(e, 0x333);
    let critical = equipment_form_with_id(e, 0x444);
    let vats = equipment_form_with_id(e, 0x555);
    e.mem.set_u32(w.addr() + 0x21C, sound);
    e.mem.set_u32(w.addr() + 0x24C, impact);
    e.mem.set_u32(w.addr() + 0x118, projectile);
    e.mem.set_u32(w.addr() + 0x1CC, critical);
    e.mem.set_u32(w.addr() + 0x370, vats);
    e.mem.set_u32(w.addr() + 0x364, 2);
    args![w].to_vec()
}

fn prepare_save_writes_the_scope_model_and_effect_only_for_a_scoped_weapon(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    save_doubles(e);
    let models = recording(e, EQUIPMENT_MODEL_SAVE);
    let w = weapon(e);
    let scope_effect = equipment_form_with_id(e, 0x666);
    e.mem.set_u32(w.addr() + 0x218, scope_effect);
    if stage == 0 {
        return args![w].to_vec();
    }

    e.call(0x0052_1730, &args![w]);

    returning(e, WEAPON_FLAG_4_TEST, 1);
    models.borrow_mut().clear();
    args![w].to_vec()
}

fn prepare_save_writes_the_strings_with_their_terminator(e: &mut Engine) -> Vec<u32> {
    save_doubles(e);
    let w = weapon(e);

    let node_string = w.addr() + EMBEDDED_WEAPON_NODE;
    e.register_double(EQUIPMENT_STRING_LENGTH, move |_, a| Ret {
        eax: if a[0] == node_string { 3 } else { 0 },
        ..Ret::default()
    });
    returning(e, STRING_C_STR, 0x9000);
    args![w].to_vec()
}

fn prepare_save_swaps_the_blocks_around_the_chunk_on_a_big_endian_save(e: &mut Engine) -> Vec<u32> {
    save_doubles(e);
    returning(e, SWAP_ON_SAVE, 1);
    let _ = recording(e, CRITICAL_DATA_ENDIAN);
    let _ = recording(e, VATS_SPECIAL_ENDIAN);
    let _ = recording(e, SWAP_WORD_IN_PLACE);
    let w = weapon(e);
    args![w].to_vec()
}

fn prepare_saving_writes_the_header_the_stages_and_their_models(e: &mut Engine) -> Vec<u32> {
    save_engine(e, 0);
    let (this, data) = make_component(e, 100, &save_stages());
    e.set(data, DestructibleObjectData::cFlags, 1);
    args![this].to_vec()
}

fn prepare_saving_swaps_the_records_around_each_write_when_asked(e: &mut Engine) -> Vec<u32> {
    save_engine(e, 1);
    let (this, _) = make_component(e, 100, &save_stages());
    args![this].to_vec()
}

fn prepare_saving_nothing_without_data(e: &mut Engine) -> Vec<u32> {
    save_engine(e, 0);
    let this: Ptr<BGSDestructibleObjectForm> = e.new_object();
    args![this].to_vec()
}

fn prepare_mesh_refuses_other_records(e: &mut Engine) -> Vec<u32> {
    let (this, _) = weather_load_rig(e, vec![], false);
    e.register_double(WEATHER_GET_TES_FORM, |_, _| 0x34u32.into_ret());
    args![this, WEATHER_FILE].to_vec()
}

fn prepare_mesh_reads_modifiers_textures_and_objects(e: &mut Engine) -> Vec<u32> {
    let chunks = vec![
        (WEATHER_CHUNK_EDID, 9),
        (CHUNK_IAD_0, 4),
        (0x4441_4903, 4),
        (0x4441_4906, 4),
        (WEATHER_CHUNK_MNAM, 4),
        (CHUNK_ANAM, 0),
        (CHUNK_BNAM, 0),
        (WEATHER_CHUNK_CNAM, 0),
        (WEATHER_CHUNK_DNAM, 0),
        (WEATHER_CHUNK_ENAM, 0),
        (WEATHER_CHUNK_OBND, 0),
        (WEATHER_CHUNK_MODL, 0),
        (WEATHER_CHUNK_ONAM, 4),
        (0x1234_5678, 4),
    ];
    let (this, _) = weather_load_rig(e, chunks, false);
    args![this, WEATHER_FILE].to_vec()
}

fn prepare_mesh_reads_colours_in_both_sizes_and_swaps(e: &mut Engine) -> Vec<u32> {
    let chunks = vec![
        (WEATHER_CHUNK_PNAM, 0x40),
        (WEATHER_CHUNK_NAM0, 0xf0),
        (WEATHER_CHUNK_DATA, 0xc),
        (WEATHER_CHUNK_FNAM, 0x10),
        (WEATHER_CHUNK_HNAM, 0x38),
        (CHUNK_INAM, 0x130),
        (CHUNK_LNAM, 4),
    ];
    let (this, _) = weather_load_rig(e, chunks, true);
    args![this, WEATHER_FILE].to_vec()
}

fn prepare_mesh_skips_odd_sizes_and_adds_sounds(e: &mut Engine) -> Vec<u32> {
    let chunks = vec![
        (WEATHER_CHUNK_PNAM, 0x41),
        (WEATHER_CHUNK_NAM0, 0xa0),
        (WEATHER_CHUNK_DATA, 0xf),
        (WEATHER_CHUNK_DATA, 7),
        (WEATHER_CHUNK_FNAM, 0x18),
        (WEATHER_CHUNK_SNAM, 8),
    ];
    let (this, _sound) = weather_load_rig(e, chunks, false);
    args![this, WEATHER_FILE].to_vec()
}

fn prepare_mesh_with_a_failed_sound_allocation_reads_into_null(e: &mut Engine) -> Vec<u32> {
    let (this, _) = weather_load_rig(e, vec![(WEATHER_CHUNK_SNAM, 8)], true);
    e.register_double(WEATHER_ALLOCATE, |_, _| 0u32.into_ret());
    args![this, WEATHER_FILE].to_vec()
}

fn prepare_shots_per_second_reads_the_semi_automatic_animation_times(e: &mut Engine) -> Vec<u32> {
    formula_engine(e);
    let weapon = object(e, 0x140);
    e.mem.set_u8(weapon.addr() + 0xf4, 3);
    set_field_f32(e, weapon, 0x130, 1.0);
    let animations = 0x0000_9000u32;
    returns_u32(e, PLAYER_GET_ANIMATIONS, animations);
    returns_u32(e, WEAPON_GET_ATTACK_ANIM_GROUP, 0x10);
    returns_u32(e, WEAPON_GET_ATTACK_ANIM_GROUP_2, 0x10);
    returns_u32(e, WEAPON_GET_TYPE, 3);
    returns_u32(e, ANIM_GROUP_LOOKUP, 0x50);
    returns_u32(e, ANIMATIONS_FIND_GROUP, 0x51);
    returns_u32(e, ANIM_GROUP_ID, 0x10);
    returns_u32(e, ANIMATIONS_GET_SEQUENCE, 0x9100);
    e.register_double(ANIM_GROUP_ACTION_TIME, |_, a| {
        (if a[1] == 1 { 0.5f32 } else { 0.25f32 }).into_ret()
    });
    returns_f32(e, FIRE_RATE_FACTOR, 2.0);
    returns_u32(e, WEAPON_FLAG_TEST, 0);
    returns_u32(e, WEAPON_IS_THROWN_TYPE, 0);
    returns_u32(e, WEAPON_GET_CLIP_ROUNDS, 10);
    let item_change = object(e, 0x40);
    returns_u32(e, ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2, 0);

    let per_clip = (1.0f64 / 10.0) as f32;
    let combined = ((1.0 / 4.0f64) + per_clip as f64) as f32;
    let shots = (1.0 / combined as f64) as f32;
    let _ = (1.0f64 * (2.0 * shots as f64)) as f32;
    args![0u32, weapon, true, item_change].to_vec()
}

fn prepare_compare_finds_each_kind_of_difference(e: &mut Engine, stage: u32) -> Vec<u32> {
    save_copy_compare_copy_engine(e);
    e.register_double(COMPARE_ALL_COMPONENTS, |_, _| save_copy_compare_ret(0));
    e.register_double(MEMCMP, |e, a| {
        let differ = (0..a[2]).any(|i| e.mem.u8(a[0] + i) != e.mem.u8(a[1] + i));
        save_copy_compare_ret(u32::from(differ))
    });
    e.register_double(FACE_COORDS_DIFFER, |e, a| {
        save_copy_compare_ret(e.mem.u32(a[0]) ^ e.mem.u32(a[1]))
    });
    e.register_double(RANDOM, |_, _| save_copy_compare_ret(0x1_2345));
    let pair = |e: &mut Engine| {
        let this = race(e);
        let other = race(e);
        components(e, this);
        components(e, other);
        (this, other)
    };

    let (this, other) = pair(e);
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);
    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][0];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 1 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][1];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 2 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][2];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 3 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][3];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 4 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][4];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 5 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][5];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 6 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][6];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 7 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][7];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 8 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][8];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 9 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][9];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 10 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][10];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 11 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][11];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 12 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (offset, value) = [
        (0x60u32, 1u32),
        (0x508, 1),
        (0x4fc, 1),
        (0x98, 1),
        (0x9d, 1),
        (0xa4, 9.0f32.to_bits()),
        (0x80 + 4, 1),
        (0xb0 + 0xc0 + 4, 1),
        (0x230 + 4, 1),
        (0x2f0 + 0x24 + 4, 1),
        (0x338 + 4, 1),
        (0x3e0 + 4, 1),
        (0x4f8, 1),
    ][12];

    let (this, other) = pair(e);
    e.mem.set_u32(other + offset, value);
    if stage == 13 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    let (this, other) = pair(e);
    let a = form(e, 0x41);
    let b = form(e, 0x42);
    set_list(e, this + 0x10, &[a]);
    set_list(e, other + 0x10, &[b]);
    if stage == 14 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);
    set_list(e, other + 0x10, &[a]);
    if stage == 15 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);
    set_list(e, other + 0x10, &[a, b]);
    if stage == 16 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);
    let (this, other) = pair(e);
    e.mem.set_u32(other + 0x101, 1);
    if stage == 17 {
        return args![this, other].to_vec();
    }

    e.call(0x0061_31c0, &args![this, other]);

    e.register_double(RT_DYNAMIC_CAST, |_, _| save_copy_compare_ret(0));
    args![this, this].to_vec()
}

fn prepare_copy_takes_every_field_of_another_race(e: &mut Engine) -> Vec<u32> {
    save_copy_compare_copy_engine(e);
    let this = race(e);
    let other = race(e);
    components(e, this);
    components(e, other);
    e.mem.set_u32(other + 0x504, 0x504);
    e.mem.set_u32(other + 0x500, 0x500);
    e.mem.set_u32(other + 0x98, 0x98);
    e.mem.set_u16(other + 0x9c, 0x0201);
    e.mem.set_u32(other + 0xa0, 0.0f32.to_bits());
    e.mem.set_u32(other + 0xa4, 4.0f32.to_bits());
    e.mem.set_u8(other + 0x5d, 0x77);
    e.mem.set_u32(other + 0x6c, 6.5f32.to_bits());
    e.mem.set_u32(other + 0x70, 0x70);
    e.mem.set_u16(other + 0x4f8, 0x4f8);
    let hair = form(e, 0x333);
    set_list(e, other + 8, &[hair]);
    set_list(e, this + 8, &[0x999]);
    let (_, log) = run(e, 0x0061_2c90, &args![this, other]);

    let _ = only(&log, SET_TEXTURE_NAME);

    e.register_double(RT_DYNAMIC_CAST, |_, _| save_copy_compare_ret(0));
    let fresh = race(e);
    args![fresh, other].to_vec()
}

fn prepare_spread_sums_the_stance_penalties(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (actor, weapon) = spread_world(e);
    if stage == 0 {
        return args![actor, weapon, 0u32, true, false, false, false].to_vec();
    }

    let _ = e
        .call(
            0x0064_6910,
            &args![actor, weapon, 0u32, true, false, false, false],
        )
        .f32();
    if stage == 1 {
        return args![actor, weapon, 0u32, false, false, true, false].to_vec();
    }

    let _ = e
        .call(
            0x0064_6910,
            &args![actor, weapon, 0u32, false, false, true, false],
        )
        .f32();
    args![actor, weapon, 0u32, false, true, false, true].to_vec()
}

fn prepare_spread_of_the_player_uses_the_perk_factor_and_skill_terms(e: &mut Engine) -> Vec<u32> {
    let (actor, weapon) = spread_world(e);
    e.set_global(PLAYER_REFERENCE, actor);

    e.register_double(HANDLE_ENTRY_POINT, |e, a| {
        if a[0] == 0x36 {
            e.mem.set_f32(a[3], 2.0);
        }
        Ret::default()
    });

    returns_u32(e, ACTOR_VALUE_GET_INT_BY_INDEX, 10);
    args![actor, weapon, 0u32, true, true, true, false].to_vec()
}

fn prepare_calc_weapon_damage_for_fists(e: &mut Engine) -> Vec<u32> {
    let owner = damage_world(e);
    args![owner, 0u32, 1.0f32, 1.5f32, 0u32, false, 0u32, false].to_vec()
}

fn prepare_calc_weapon_damage_takes_the_condition_factor_by_address(e: &mut Engine) -> Vec<u32> {
    let owner = damage_world(e);
    e.register_double(0x0064_6d00, |_, _| f32::into_ret(0.5));
    args![owner, 0u32, 0.625f32, 1.5f32, 0u32, false, 0u32, false].to_vec()
}

fn prepare_calc_weapon_damage_with_mods_and_without_an_owner(e: &mut Engine) -> Vec<u32> {
    formula_engine(e);
    e.set_global(SETTING_DAMAGE_WEAPON_MULT, 2.0f32);
    returns_u32(e, FORMULA_DYNAMIC_CAST, 0);
    let item_change = object(e, 0x40);
    e.register_double(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, |e, a| {
        e.mem.set_f32(a[2], 4.0);
        Ret::default()
    });
    args![0u32, 0u32, 1.0f32, 1.0f32, 0u32, false, item_change, false].to_vec()
}

fn prepare_calc_weapon_damage_for_a_gun_with_ammunition(e: &mut Engine) -> Vec<u32> {
    formula_engine(e);
    e.set_global(SETTING_DAMAGE_WEAPON_MULT, 2.0f32);
    e.set_global(SETTING_DAMAGE_SKILL_BASE, 0.25f32);
    e.set_global(SETTING_DAMAGE_SKILL_MULT, 0.5f32);
    returns_u32(e, FORMULA_DYNAMIC_CAST, 0);
    let weapon = object_with_vtable(e, 0x1000);

    e.mem.set_u8(weapon.addr() + 0xf4, 3);

    let sub_object = weapon.addr() + 0x9c;
    e.mem.set_u32(sub_object, FAKE_TABLE + 0x1000);
    returns_u32(e, FAKE_SLOT_10, 1);
    returns_u32(e, WEAPON_GET_TYPE, 3);
    returns_u32(e, WEAPON_GET_SKILL, 0x20);

    returns_u32(e, WEAPON_GET_AMMO_OBJECT, 0x5000);
    returns_u32(e, AMMO_GET_VALUE_FROM_OBJECT, 3);
    returns_f32(e, RATING_FACTOR, 2.5);
    returns_u32(e, WEAPON_GET_NUM_PROJECTILES, 2);
    returns_u32(e, WEAPON_FLAG_TEST, 0);

    let hundredth = 0.01f32 as f64;
    let skill_factor = (100.0 * hundredth * 0.5 * 1.0 + 0.25) as f32;
    let scaled = (skill_factor as f64 * 1.5) as f32;
    let _ = ((2.0f64 + 2.0 * 2.5) * scaled as f64) as f32;
    args![0u32, weapon, 1.0f32, 1.5f32, 0u32, false, 0u32, false].to_vec()
}

fn prepare_face_data_for_the_race_alone(e: &mut Engine) -> Vec<u32> {
    face_engine(e);
    e.register_double(RACE_FACE_COORD, |_, _| race_ret(0));
    e.register_double(DEFAULT_FACE_COORD, |_, _| race_ret(0x0def));
    let r = e.mem.alloc(0x510);
    let data = e.mem.alloc(0x100);

    let eyes = e.mem.alloc(8);
    e.mem.set_u32(eyes, 0x0e1e);
    e.register_double(EYE_LIST, move |_, _| race_ret(eyes));
    args![r, 0u32, data, 0u32, 0u32].to_vec()
}

fn prepare_face_data_for_an_npc(e: &mut Engine) -> Vec<u32> {
    face_engine(e);
    let r = e.mem.alloc(0x510);
    let data = e.mem.alloc(0x100);
    let npc = 0x0777u32;
    e.mem.set_u8(0x0500_0000, 1);
    e.register_double(0x0060_47a0, |_, _| race_ret(0));
    e.register_double(0x0060_3b50, |_, _| race_ret(0x3b50));
    e.register_double(0x005f_dfa0, |_, _| race_ret(1));

    e.register_double(0x0060_2150, |_, _| race_ret(0));

    let extra = e.mem.alloc(8);
    e.mem.set_u32(extra, 0x0ee);
    let parts = e.mem.alloc(8);
    e.mem.set_u32(parts, 0x0aa);
    e.register_double(0x0060_2170, move |_, _| race_ret(parts));
    e.register_double(0x0062_4700, move |_, a| {
        race_ret(if a[0] == 0x0aa { extra } else { 0 })
    });
    let added = Rc::new(RefCell::new(vec![]));
    let seen = added.clone();
    e.register_double(APPEND_FACE_DATA, move |e, a| {
        seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });

    e.register_double(EYE_LIST, |_, _| race_ret(0));
    let first = e.mem.alloc(0x40);
    let second = e.mem.alloc(0x40);
    let loaded = list(e, &[0, first, second]);
    e.register_double(0x0043_c490, move |_, _| race_ret(loaded));
    e.register_double(PATH_TEXT, |_, a| race_ret(a[0]));
    e.register_double(0x0040_4dc0, move |_, a| {
        race_ret(u32::from(a[0] != second + 0x24))
    });
    args![r, npc, data, 0u32, 0u32].to_vec()
}

fn prepare_the_players_own_face_keeps_the_race_hair_and_no_parts(e: &mut Engine) -> Vec<u32> {
    face_engine(e);
    let r = e.mem.alloc(0x510);
    let data = e.mem.alloc(0x100);
    e.mem.set_u32(data + 0x8c, 1);
    e.register_double(0x0060_47a0, |_, _| race_ret(1));
    e.register_double(0x0060_3b50, |_, _| race_ret(0x3b50));
    args![r, 0x0777u32, data, 0u32, 1u32].to_vec()
}

fn prepare_damage_is_ignored_when_it_does_not_apply(e: &mut Engine) -> Vec<u32> {
    damage_engine(e);
    let stage = StageSpec {
        percentage: 80,
        damage_stage: 1,
        ..StageSpec::default()
    };
    let (this, _) = make_component(e, 100, &[stage]);
    let root = make_node(e, 0, true, &[]);
    let reference = make_reference(e, root, 100.0);

    damage(e, this, reference, 0.0);
    damage(e, this, reference, -5.0);
    args![this, 0u32, 10.0f32, 0u32].to_vec()
}

#[test]
fn records_combat_formulas_get_weapon_condition_jam_mult() {
    Diff::new(entry!(0x0064_77b0, impact_records::combat_formulas_get_weapon_condition_jam_mult(i32) -> f32))
       .goes_by_address(RECORDS_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_jam_multipliers_read_the_tables(e, 0),
1=>prepare_jam_multipliers_read_the_tables(e, 1),
2=>prepare_jam_multipliers_read_the_tables(e, 2),
3=>prepare_jam_multipliers_read_the_tables(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_jam_multipliers() {
    Diff::new(entry!(0x0064_77e0, impact_records::jam_multipliers(i32) -> f32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_jam_multipliers_read_the_tables(e, 4),
            1 => prepare_jam_multipliers_read_the_tables(e, 5),
            2 => prepare_jam_multipliers_read_the_tables(e, 6),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_obj_weap_endian() {
    Diff::new(entry!(
        0x0052_0ff0,
        impact_records::obj_weap_endian(Ptr<ObjWeap>)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_endian_swaps_the_forty_four_words_in_order(e))
    .run()
    .assert_same();
}

#[test]
fn records_set_race_model_name() {
    Diff::new(entry!(
        0x0061_3ad0,
        impact_records::set_race_model_name(Ptr, i32, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_getters_and_setters_check_their_ranges(e, 5),
        1 => prepare_getters_and_setters_check_their_ranges(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_world_model_path() {
    Diff::new(entry!(
        0x0052_2d80,
        impact_records::world_model_path(Ptr<TesObjectWeap>) -> Ptr
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_model_is_used_when_it_has_a_path(e, 0),
        1 => prepare_world_model_is_used_when_it_has_a_path(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_condition_multiplier() {
    Diff::new(entry!(0x0064_6d40, impact_records::condition_multiplier(f32) -> f32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_condition_curves(e, 0),
            1 => prepare_condition_curves(e, 1),
            2 => prepare_condition_curves(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_fixed_strings_init_sdm() {
    Diff::new(entry!(
        0x004b_7920,
        impact_records::fixed_strings_init_sdm()
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fixed_strings_init_sdm_makes_the_54_strings(e, 0),
        1 => prepare_fixed_strings_init_sdm_makes_the_54_strings(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_adjusted_form_byte() {
    Diff::new(entry!(0x0064_7730, impact_records::adjusted_form_byte(Ptr, bool) -> u8))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_adjusted_form_byte_adds_the_mod_value_to_the_byte(e, 0),
            1 => prepare_adjusted_form_byte_adds_the_mod_value_to_the_byte(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_combat_formulas_calc_explosion_power() {
    Diff::new(
        entry!(0x0064_7920, impact_records::combat_formulas_calc_explosion_power(f32, f32) -> f32),
    )
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_explosion_power_falls_off_with_the_squared_ratio(e, 0),
        1 => prepare_explosion_power_falls_off_with_the_squared_ratio(e, 1),
        2 => prepare_explosion_power_falls_off_with_the_squared_ratio(e, 2),
        3 => prepare_explosion_power_falls_off_with_the_squared_ratio(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_set_head_part_name() {
    Diff::new(entry!(
        0x0061_39b0,
        impact_records::set_head_part_name(Ptr, i32, i32, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_getters_and_setters_check_their_ranges(e, 0),
        1 => prepare_getters_and_setters_check_their_ranges(e, 1),
        2 => prepare_getters_and_setters_check_their_ranges(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_set_body_part_name() {
    Diff::new(entry!(
        0x0061_3a60,
        impact_records::set_body_part_name(Ptr, i32, i32, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_getters_and_setters_check_their_ranges(e, 3),
        1 => prepare_getters_and_setters_check_their_ranges(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_release_fixed_strings() {
    Diff::new(entry!(0x004b_8cf0, impact_records::release_fixed_strings()))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| {
            prepare_release_fixed_strings_frees_the_fixed_strings_but_not_the_spine_ones(e)
        })
        .run()
        .assert_same();
}

#[test]
fn records_tes_image_space_modifiable_count_form_copy_component() {
    Diff::new(entry!(
        0x0058_21b0,
        impact_records::tes_image_space_modifiable_count_form_copy_component(Ptr, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_modifiable_count_form_copy_and_compare(e, 2),
        1 => prepare_modifiable_count_form_copy_and_compare(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_tes_image_space_modifiable_count_form_compare_component() {
    Diff::new(entry!(0x0058_2220, impact_records::tes_image_space_modifiable_count_form_compare_component(Ptr, u32) -> bool))
       .goes_by_address(RECORDS_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_modifiable_count_form_copy_and_compare(e, 0),
1=>prepare_modifiable_count_form_copy_and_compare(e, 1),
2=>prepare_modifiable_count_form_copy_and_compare(e, 4),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_object_at_index() {
    Diff::new(entry!(
        0x004b_6a00,
        impact_records::object_at_index(Ptr, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_object_at_index_stores_the_object_at_the_index(e, 0),
        1 => prepare_object_at_index_stores_the_object_at_the_index(e, 1),
        2 => prepare_object_at_index_stores_the_object_at_the_index(e, 2),
        3 => prepare_object_at_index_stores_the_object_at_the_index(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_combat_formulas_get_random_between() {
    Diff::new(
        entry!(0x0064_65f0, impact_records::combat_formulas_get_random_between(f32, f32) -> f32),
    )
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_random_between_returns_the_minimum_when_equal(e, 0),
        1 => prepare_random_between_returns_the_minimum_when_equal(e, 1),
        2 => prepare_random_between_returns_the_minimum_when_equal(e, 2),
        3 => prepare_random_between_returns_the_minimum_when_equal(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_total_actor_health() {
    Diff::new(entry!(
        0x0047_5ab0,
        impact_records::total_actor_health(Ptr<BGSDestructibleObjectForm>, Ptr) -> u32
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_total_health_comes_from_the_actor_value_or_the_data(e, 0),
        1 => prepare_total_health_comes_from_the_actor_value_or_the_data(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_count_until_object() {
    Diff::new(entry!(
        0x004b_68a0,
        impact_records::count_until_object(Ptr, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_count_until_object_stores_the_count_when_it_meets_the_object(e, 0),
        1 => prepare_count_until_object_stores_the_count_when_it_meets_the_object(e, 1),
        2 => prepare_count_until_object_stores_the_count_when_it_meets_the_object(e, 2),
        3 => prepare_count_until_object_stores_the_count_when_it_meets_the_object(e, 3),
        4 => prepare_count_until_object_stores_the_count_when_it_meets_the_object(e, 4),
        5 => prepare_count_until_object_stores_the_count_when_it_meets_the_object(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_initialize_buckets() {
    Diff::new(entry!(
        0x004b_99b0,
        impact_records::initialize_buckets(Ptr<NiTMap>, u32) -> Ptr<NiTMap>
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_initialize_buckets_builds_the_empty_bucket_array(e))
    .run()
    .assert_same();
}

#[test]
fn records_round_health_up() {
    Diff::new(entry!(0x0047_6b20, impact_records::round_health_up(f32) -> f32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_round_up_adds_one_below_the_value(e, 0),
            1 => prepare_round_up_adds_one_below_the_value(e, 1),
            2 => prepare_round_up_adds_one_below_the_value(e, 2),
            3 => prepare_round_up_adds_one_below_the_value(e, 3),
            4 => prepare_round_up_adds_one_below_the_value(e, 4),
            5 => prepare_round_up_adds_one_below_the_value(e, 5),
            6 => prepare_round_up_of_nan_adds_one_like_the_exe(e, 0),
            7 => prepare_round_up_of_nan_adds_one_like_the_exe(e, 1),
            8 => prepare_round_up_of_nan_adds_one_like_the_exe(e, 2),
            9 => prepare_round_up_of_nan_adds_one_like_the_exe(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_nimatrix3_make_x_rotation() {
    Diff::new(entry!(
        0x0052_4ac0,
        impact_records::nimatrix3_make_x_rotation(Ptr, f32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_x_rotation_fills_the_matrix_from_the_sine_and_cosine(e))
    .run()
    .assert_same();
}

#[test]
fn records_allocate_stages() {
    Diff::new(entry!(
        0x0047_8e90,
        impact_records::allocate_stages(Ptr<BGSDestructibleObjectForm>, u8) -> Ptr
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_stage_array_is_allocated_with_a_stage_for_each_pointer(e, 0),
        1 => prepare_the_stage_array_is_allocated_with_a_stage_for_each_pointer(e, 1),
        2 => prepare_a_failed_stage_allocation_leaves_a_null_pointer(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_strength_penalty() {
    Diff::new(entry!(0x0064_7810, impact_records::strength_penalty(u32, u32, u32) -> f32))
        .goes_by_address(&[0x0064_7ba0])
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_requirement_penalties(e, 0),
            1 => prepare_requirement_penalties(e, 1),
            2 => prepare_requirement_penalties(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_copy_impact_swaps() {
    Diff::new(entry!(
        0x0058_f4c0,
        impact_records::copy_impact_swaps(Ptr, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_swap_copy_replaces_the_maps_and_names(e))
    .run()
    .assert_same();
}

#[test]
fn records_find_class_on_object() {
    Diff::new(entry!(0x004b_5c80, impact_records::find_class_on_object(Ptr) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_class_on_object_looks_for_the_class_on_the_object_then_below(e, 0),
            1 => prepare_find_class_on_object_looks_for_the_class_on_the_object_then_below(e, 1),
            2 => prepare_find_class_on_object_looks_for_the_class_on_the_object_then_below(e, 2),
            3 => prepare_find_class_on_object_looks_for_the_class_on_the_object_then_below(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_has_morpher_controller() {
    Diff::new(entry!(0x004b_5bf0, impact_records::has_morpher_controller(Ptr) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_has_morpher_controller_looks_at_the_object_then_below(e, 0),
            1 => prepare_has_morpher_controller_looks_at_the_object_then_below(e, 1),
            2 => prepare_has_morpher_controller_looks_at_the_object_then_below(e, 2),
            3 => prepare_has_morpher_controller_looks_at_the_object_then_below(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_find_first_collision_object() {
    Diff::new(entry!(0x004b_5260, impact_records::find_first_collision_object(Ptr) -> u32))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_first_collision_object_takes_the_own_one_or_the_first_below(e, 0),
            1 => prepare_find_first_collision_object_takes_the_own_one_or_the_first_below(e, 1),
            2 => prepare_find_first_collision_object_takes_the_own_one_or_the_first_below(e, 2),
            3 => prepare_find_first_collision_object_takes_the_own_one_or_the_first_below(e, 3),
            4 => prepare_find_first_collision_object_takes_the_own_one_or_the_first_below(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_compute_cross_product() {
    Diff::new(entry!(
        0x004b_3800,
        impact_records::compute_cross_product(Ptr<NiPoint3>, Ptr, Ptr<NiPoint3>) -> Ptr
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_cross_product_is_built_into_out(e))
    .run()
    .assert_same();
}

#[test]
fn records_make_triangle() {
    Diff::new(entry!(0x004b_3570, impact_records::make_triangle(f32, f32, f32, f32, f32, f32, f32, f32, f32, Ptr, bool) -> u32))
       .goes_by_address(RECORDS_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_make_triangle_takes_its_vertices_by_value(e))
       .goes_by_address(&[0x00a7_4410, 0x00b5_7e30]).run().assert_same();
}

#[test]
fn records_form_type_name() {
    Diff::new(entry!(0x004b_1b60, impact_records::form_type_name(u8) -> u32))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_form_type_name_prefers_the_index_then_the_slot_then_the_table(e, 0),
            1 => prepare_form_type_name_prefers_the_index_then_the_slot_then_the_table(e, 1),
            2 => prepare_form_type_name_prefers_the_index_then_the_slot_then_the_table(e, 2),
            3 => prepare_form_type_name_prefers_the_index_then_the_slot_then_the_table(e, 3),
            4 => prepare_form_type_name_prefers_the_index_then_the_slot_then_the_table(e, 4),
            5 => prepare_form_type_name_logs_an_unknown_type_and_uses_entry_zero(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_update_damage_stage_nodes() {
    Diff::new(entry!(
        0x0047_6ec0,
        impact_records::bgs_destructible_object_form_update_damage_stage_nodes(Ptr, u8)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_damage_stage_nodes_get_the_stage(e, 0),
        1 => prepare_damage_stage_nodes_get_the_stage(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c4_55a0])
    .run()
    .assert_same();
}

#[test]
fn records_snap_nodes() {
    Diff::new(entry!(0x004b_3e60, impact_records::snap_nodes(Ptr, Ptr, f32, u32, bool) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .translation_calls_plainly(&[0x004b_4500, 0x004b_4910])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_snapping_refuses_missing_inputs_and_still_destroys_the_map(e, 0),
            1 => prepare_snapping_refuses_missing_inputs_and_still_destroys_the_map(e, 1),
            2 => prepare_snapping_refuses_missing_inputs_and_still_destroys_the_map(e, 2),
            3 => prepare_snapping_refuses_missing_inputs_and_still_destroys_the_map(e, 3),
            4 => prepare_snapping_refuses_missing_inputs_and_still_destroys_the_map(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_set_item_values() {
    Diff::new(entry!(
        0x004b_70f0,
        impact_records::set_item_values(Ptr, f32)
    ))
    .goes_by_address(&[0x0062_1b20])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_set_item_values_sets_the_value_on_the_items_and_the_children_of_the_class(e, 0)
        }
        1 => {
            prepare_set_item_values_sets_the_value_on_the_items_and_the_children_of_the_class(e, 1)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_add_no_lighting_property_recurse() {
    Diff::new(entry!(
        0x004b_6e90,
        impact_records::add_no_lighting_property_recurse(Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_no_lighting_property_recurse_attaches_to_the_objects_without_one(e),
        1 => prepare_add_no_lighting_property_recurse_attaches_null_when_allocation_fails(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_build_segment() {
    Diff::new(entry!(0x004b_3890, impact_records::build_segment(Ptr, Ptr, Ptr, Ptr, bool) -> u32))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_segment_builder_makes_a_two_vertex_line(e))
        .run()
        .assert_same();
}

#[test]
fn records_make_quad_box() {
    Diff::new(entry!(0x004b_2eb0, impact_records::make_quad_box(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool) -> u32))
       .goes_by_address(RECORDS_CALLS)


       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_make_quad_box_copies_the_eight_corners(e))
       .goes_by_address(&[0x00a7_4410]).run().assert_same();
}

#[test]
fn records_un_tint_scenegraph() {
    Diff::new(entry!(0x004b_6630, impact_records::un_tint_scenegraph(Ptr)))
        .goes_by_address(&[0x00b6_75c0])
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_un_tint_scenegraph_clears_the_effect_data_below_the_node(e))
        .run()
        .assert_same();
}

#[test]
fn records_swap_platform_language_texture_path() {
    Diff::new(entry!(0x004b_7240, impact_records::swap_platform_language_texture_path(Ptr, Ptr, u32) -> bool))
       .goes_by_address(RECORDS_CALLS)
       .translation_calls_plainly(&[0x004b_75a0])

       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_swap_platform_language_texture_path_leaves_other_paths_alone(e, 0),
1=>prepare_swap_platform_language_texture_path_leaves_other_paths_alone(e, 1),
2=>prepare_swap_platform_language_texture_path_leaves_other_paths_alone(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_remove_scabard() {
    Diff::new(entry!(0x004b_5b20, impact_records::remove_scabard(Ptr) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_remove_scabard_removes_the_scb_child_or_descends_into_a_fade_node(e, 0),
            1 => prepare_remove_scabard_removes_the_scb_child_or_descends_into_a_fade_node(e, 1),
            2 => prepare_remove_scabard_removes_the_scb_child_or_descends_into_a_fade_node(e, 2),
            3 => prepare_remove_scabard_removes_the_scb_child_or_descends_into_a_fade_node(e, 3),
            4 => prepare_remove_scabard_removes_the_scb_child_or_descends_into_a_fade_node(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_read_impact_swaps() {
    Diff::new(entry!(
        0x0058_f180,
        impact_records::read_impact_swaps(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0047_2890, 0x005a_6b10])
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_swap_load_reads_the_names_or_one_pair(e, 0),
        1 => prepare_swap_load_reads_the_names_or_one_pair(e, 1),
        2 => prepare_swap_load_reads_the_names_or_one_pair(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_tes_race_kill_egt_data() {
    Diff::new(entry!(
        0x0061_3fd0,
        impact_records::tes_race_kill_egt_data(Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .goes_by_address(&[0x0065_0780])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_egt_data_is_dropped_for_models_with_paths(e))
    .run()
    .assert_same();
}

#[test]
fn records_notify_first_match() {
    Diff::new(entry!(0x004b_6ce0, impact_records::notify_first_match(Ptr)))
        .goes_by_address(&[0x004a_2c20])
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_notify_first_match_notifies_for_the_first_qualifying_objects_only(e, 0),
            1 => prepare_notify_first_match_notifies_for_the_first_qualifying_objects_only(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_queue_impact_resources() {
    Diff::new(entry!(
        0x0058_ef10,
        impact_records::queue_impact_resources(Ptr, u32, u32)
    ))
    .goes_by_address(&[0x0044_3d30, 0x0059_30e0])
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_queue_impact_resources_queues_models_and_texture_sets(e))
    .run()
    .assert_same();
}

#[test]
fn records_skill_penalty() {
    Diff::new(entry!(0x0064_7870, impact_records::skill_penalty(u32, u32, u32) -> f32))
        .goes_by_address(&[0x0064_7bd0])
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_requirement_penalties(e, 3),
            1 => prepare_requirement_penalties(e, 4),
            2 => prepare_requirement_penalties(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_blend_gravity() {
    Diff::new(entry!(0x0064_6660, impact_records::blend_gravity(f32, f32) -> f32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_arrow_gravity_blends_the_weak_and_strong_values(e, 0),
            1 => prepare_arrow_gravity_blends_the_weak_and_strong_values(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_tes_race_get_body_mod_texture_name() {
    Diff::new(entry!(
        0x0061_47e0,
        impact_records::tes_race_get_body_mod_texture_name(Ptr, u32, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_body_mod_texture_names(e, 0),
        1 => prepare_body_mod_texture_names(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_make_rectangle() {
    Diff::new(entry!(0x004b_3b90, impact_records::make_rectangle(f32, Ptr, bool) -> u32))
        .goes_by_address(&[0x00b5_7e30])
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_make_rectangle_outlines_the_square(e))
        .run()
        .assert_same();
}

#[test]
fn records_copy_key_values() {
    Diff::new(entry!(
        0x004b_9b20,
        impact_records::copy_key_values(Ptr<NiTMap>, u32, Ptr) -> bool
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_key_values_copies_the_value_words_of_the_key(e, 0),
        1 => prepare_copy_key_values_copies_the_value_words_of_the_key(e, 1),
        2 => prepare_copy_key_values_copies_the_value_words_of_the_key(e, 2),
        3 => prepare_copy_key_values_copies_the_value_words_of_the_key(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_tes_object_weap_expel_shell_casing() {
    Diff::new(entry!(
        0x0052_4db0,
        impact_records::tes_object_weap_expel_shell_casing(Ptr<TesObjectWeap>, Ptr)
    ))
    .goes_by_address(&[0x0068_2c40, 0x0043_9f50])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&engine_typed::scene::SCENE)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_casing_needs_an_actor_a_model_and_the_node(e, 0),
        1 => prepare_casing_needs_an_actor_a_model_and_the_node(e, 1),
        2 => prepare_casing_needs_an_actor_a_model_and_the_node(e, 2),
        3 => prepare_casing_needs_an_actor_a_model_and_the_node(e, 3),
        4 => prepare_casing_needs_an_actor_a_model_and_the_node(e, 4),
        5 => prepare_casing_is_not_spawned_out_of_range(e, 0),
        6 => prepare_casing_is_not_spawned_out_of_range(e, 1),
        7 => prepare_casing_flies_along_the_nodes_rotation_with_a_spread(e),
        8 => prepare_casing_for_the_first_person_player_is_finished_and_has_a_capped_lifetime(e),
        9 => prepare_g16_seam_answer_gives_the_player_the_third_person_casing_variant_0(e),
        10 => prepare_g16_seam_answer_gives_the_player_the_third_person_casing_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_combat_formulas_get_weapon_rate_of_fire() {
    Diff::new(entry!(0x0064_5d00, impact_records::combat_formulas_get_weapon_rate_of_fire(Ptr, Ptr, Ptr) -> f32))
       .goes_by_address(RECORDS_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_rate_of_fire_of_a_melee_weapon_uses_its_speed(e),
1=>prepare_rate_of_fire_of_a_gun_without_animations(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_collect_damage_nodes() {
    Diff::new(entry!(
        0x0047_7230,
        impact_records::collect_damage_nodes(Ptr<BGSDestructibleObjectForm>, Ptr, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_nodes_are_collected_into_the_array(e, 0),
        1 => prepare_nodes_are_collected_into_the_array(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_owner_value_fraction() {
    Diff::new(entry!(0x0064_6d80, impact_records::owner_value_fraction(Ptr, Ptr) -> f32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_owner_value_fraction_divides_the_owner_value_by_the_weapon_float(e, 0),
            1 => prepare_owner_value_fraction_divides_the_owner_value_by_the_weapon_float(e, 1),
            2 => prepare_owner_value_fraction_divides_the_owner_value_by_the_weapon_float(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_prepare_object_with_no_lighting_recurse() {
    Diff::new(entry!(
        0x004b_6f90,
        impact_records::prepare_object_with_no_lighting_recurse(Ptr)
    ))
    .goes_by_address(&[0x0044_1130, 0x00b5_7e30])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_prepare_object_with_no_lighting_recurse_prepares_the_first_one_it_finds(e),
        1 => prepare_prepare_object_with_no_lighting_recurse_needs_a_world_bound_to_go_down(e, 0),
        2 => prepare_prepare_object_with_no_lighting_recurse_needs_a_world_bound_to_go_down(e, 1),
        3 => prepare_prepare_object_with_no_lighting_recurse_needs_a_world_bound_to_go_down(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_get_destruction_form() {
    Diff::new(entry!(0x0047_5400, impact_records::bgs_destructible_object_form_get_destruction_form(Ptr) -> Ptr))
       .goes_by_address(RECORDS_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_destruction_form_offset_depends_on_the_form_type(e, 0),
1=>prepare_destruction_form_offset_depends_on_the_form_type(e, 1),
2=>prepare_destruction_form_offset_depends_on_the_form_type(e, 2),
3=>prepare_destruction_form_offset_depends_on_the_form_type(e, 3),
4=>prepare_destruction_form_offset_depends_on_the_form_type(e, 4),
5=>prepare_destruction_form_offset_depends_on_the_form_type(e, 5),
6=>prepare_destruction_form_offset_depends_on_the_form_type(e, 6),
7=>prepare_destruction_form_offset_depends_on_the_form_type(e, 7),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_retain_default_impact_set() {
    Diff::new(entry!(
        0x0058_ea10,
        impact_records::retain_default_impact_set()
    ))
    .goes_by_address(&[0x0046_03b0])
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_retain_default_impact_set_keeps_a_loaded_default_set(e),
        1 => prepare_retain_default_impact_set_makes_the_default_set(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_validate_impact_type() {
    Diff::new(entry!(0x0058_ec00, impact_records::validate_impact_type(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0047_2890])
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_validate_impact_type_checks_the_whole_form_type_word(e),
            1 => prepare_validate_impact_type_reads_each_chunk(e, 0),
            2 => prepare_validate_impact_type_reads_each_chunk(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_hide_small_debris() {
    Diff::new(entry!(0x0047_7560, impact_records::bgs_destructible_object_form_hide_small_debris(Ptr) -> bool))
       .goes_by_address(RECORDS_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_small_debris_is_hidden(e, 0),
1=>prepare_small_debris_is_hidden(e, 1),
2=>prepare_small_debris_is_hidden(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_normalize_direction() {
    Diff::new(entry!(
        0x0052_5340,
        impact_records::normalize_direction(Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_normalize_uses_the_reciprocal_root_table(e),
        1 => prepare_normalize_leaves_a_zero_vector_zero(e, 0),
        2 => prepare_normalize_leaves_a_zero_vector_zero(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_form_type_index() {
    Diff::new(entry!(0x004b_1680, impact_records::form_type_index(u8) -> i32))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_form_type_index_follows_the_switch(e, 0),
            1 => prepare_form_type_index_follows_the_switch(e, 1),
            2 => prepare_form_type_index_follows_the_switch(e, 2),
            3 => prepare_form_type_index_follows_the_switch(e, 3),
            4 => prepare_form_type_index_follows_the_switch(e, 4),
            5 => prepare_form_type_index_follows_the_switch(e, 5),
            6 => prepare_form_type_index_follows_the_switch(e, 6),
            7 => prepare_form_type_index_follows_the_switch(e, 7),
            8 => prepare_form_type_index_follows_the_switch(e, 8),
            9 => prepare_form_type_index_follows_the_switch(e, 9),
            10 => prepare_form_type_index_follows_the_switch(e, 10),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_spawn_debris_at_debris_nodes() {
    Diff::new(entry!(
        0x0047_6dd0,
        impact_records::bgs_destructible_object_form_spawn_debris_at_debris_nodes(
            Ptr<BGSDestructibleObjectForm>,
            Ptr,
            Ptr,
            u8,
            Ptr,
            u32,
        ) -> i32
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_debris_is_spawned_at_the_debris_nodes(e, 0),
        1 => prepare_debris_is_spawned_at_the_debris_nodes(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c4_55a0])
    .run()
    .assert_same();
}

#[test]
fn records_resolve_impact_slots() {
    Diff::new(entry!(
        0x0058_edd0,
        impact_records::resolve_impact_slots(Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_resolve_impact_slots_resolves_the_slots(e, 0),
        1 => prepare_resolve_impact_slots_resolves_the_slots(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_impact_swap_save() {
    Diff::new(entry!(0x0058_f080, impact_records::impact_swap_save(Ptr)))
        .goes_by_address(&[0x005a_6b10])
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_swap_save_writes_each_pair_and_the_names(e))
        .run()
        .assert_same();
}

#[test]
fn records_make_tri_point() {
    Diff::new(entry!(0x004b_29b0, impact_records::make_tri_point(f32, Ptr, bool) -> u32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_make_tri_point_builds_a_bipyramid_over_the_colour(e),
            1 => prepare_making_a_shape_with_a_property_attaches_and_prepares_it(e),
            2 => prepare_a_failed_shape_allocation_gives_a_null_shape(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00a7_4410, 0x00b5_7e30])
        .run()
        .assert_same();
}

#[test]
fn records_select_model_for_mods() {
    Diff::new(entry!(
        0x0052_2df0,
        impact_records::select_model_for_mods(Ptr<TesObjectWeap>, u8, bool) -> Ptr
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 0),
        1 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 1),
        2 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 2),
        3 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 3),
        4 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 4),
        5 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 5),
        6 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 6),
        7 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 7),
        8 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 8),
        9 => prepare_mod_model_is_chosen_by_the_mod_mask(e, 9),
        10 => prepare_type_zero_weapon_uses_the_world_model_rule(e, 0),
        11 => prepare_type_zero_weapon_uses_the_world_model_rule(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_swap_platform_language_textures() {
    Diff::new(entry!(0x004b_7660, impact_records::swap_platform_language_textures(Ptr) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_swap_platform_language_textures_replaces_the_textures_whose_paths_change(
                e, 0,
            ),
            1 => prepare_swap_platform_language_textures_replaces_the_textures_whose_paths_change(
                e, 1,
            ),
            2 => prepare_swap_platform_language_textures_replaces_the_textures_whose_paths_change(
                e, 2,
            ),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_tes_race_init_item() {
    Diff::new(entry!(0x0061_28c0, impact_records::tes_race_init_item(Ptr)))
        .goes_by_address(&[0x0048_bc30])
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_init_item_resolves_the_references(e),
            1 => prepare_init_item_does_nothing_when_told_so(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0048_d400])
        .run()
        .assert_same();
}

#[test]
fn records_create_stage_explosions() {
    Diff::new(entry!(
        0x0047_6cb0,
        impact_records::create_stage_explosions(
            Ptr<BGSDestructibleObjectForm>,
            Ptr,
            Ptr,
            u8,
            Ptr,
        ) -> i32
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_explosions_are_created_at_the_accepting_nodes(e, 0),
        1 => prepare_explosions_are_created_at_the_accepting_nodes(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c4_55a0])
    .run()
    .assert_same();
}

#[test]
fn records_dodge_score() {
    Diff::new(entry!(0x0064_4990, impact_records::dodge_score(Ptr, i32, f32, bool) -> f32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_dodge_score_adds_speed_and_fatigue_terms(e, 0),
            1 => prepare_dodge_score_adds_speed_and_fatigue_terms(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_impact_swap_compare() {
    Diff::new(entry!(0x0058_f5c0, impact_records::impact_swap_compare(Ptr, u32) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_swap_compare_checks_maps_pairs_and_names(e, 0),
            1 => prepare_swap_compare_checks_maps_pairs_and_names(e, 1),
            2 => prepare_swap_compare_checks_maps_pairs_and_names(e, 2),
            3 => prepare_swap_compare_checks_maps_pairs_and_names(e, 3),
            4 => prepare_swap_compare_checks_maps_pairs_and_names(e, 4),
            5 => prepare_swap_compare_checks_maps_pairs_and_names(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_resolve_weather() {
    Diff::new(entry!(
        0x0058_20a0,
        impact_records::resolve_weather(Ptr, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_resolve_weather_resolves_with_an_owner(e),
        1 => prepare_resolve_weather_reports_an_unnamed_or_unknown_owner(e, 0),
        2 => prepare_resolve_weather_reports_an_unnamed_or_unknown_owner(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_greatest_value_index() {
    Diff::new(entry!(0x004b_52f0, impact_records::greatest_value_index(Ptr) -> u32))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 0),
            1 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 1),
            2 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 2),
            3 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 3),
            4 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 4),
            5 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 5),
            6 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 6),
            7 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 7),
            8 => prepare_greatest_value_index_picks_the_greatest_value_and_the_first_on_ties(e, 8),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_damage_related_references() {
    Diff::new(entry!(
        0x0047_72f0,
        impact_records::damage_related_references()
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_self_damage_goes_to_every_reference_in_the_map(e, 0),
        1 => prepare_self_damage_goes_to_every_reference_in_the_map(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_impact_swap_init_item() {
    Diff::new(entry!(
        0x0058_f210,
        impact_records::impact_swap_init_item(Ptr, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .goes_by_address(&[MAP_REMOVE_ALL])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_swap_init_item_resolves_the_pairs_and_drops_empty_maps(e))
    .run()
    .assert_same();
}

#[test]
fn records_pick_children() {
    Diff::new(entry!(0x004b_2800, impact_records::pick_children(Ptr, Ptr, Ptr, f32, Ptr) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .goes_by_address(&[PICK_OBJECTS])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_picking_recurses_over_the_children_and_picks_the_leaves(e),
            1 => prepare_picking_without_a_hit_is_false(e),
            2 => prepare_picking_skips_nodes_too_far_from_the_ray_origin(e),
            3 => prepare_picking_stops_at_a_node_both_checks_block(e, 0),
            4 => prepare_picking_stops_at_a_node_both_checks_block(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_init_item() {
    Diff::new(entry!(
        0x0047_8be0,
        impact_records::bgs_destructible_object_form_init_item(Ptr<BGSDestructibleObjectForm>, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .goes_by_address(&[0x0048_aa80])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_item_resolves_the_ids_and_logs_what_it_cannot_find(e),
        1 => {
            prepare_init_item_names_the_owner_by_id_without_a_name_and_as_unknown_without_one(e, 0)
        }
        2 => {
            prepare_init_item_names_the_owner_by_id_without_a_name_and_as_unknown_without_one(e, 1)
        }
        3 => prepare_init_item_takes_the_health_of_actor_bases(e, 0),
        4 => prepare_init_item_takes_the_health_of_actor_bases(e, 1),
        5 => prepare_init_item_takes_the_health_of_actor_bases(e, 2),
        6 => prepare_init_item_takes_the_health_of_actor_bases(e, 3),
        7 => prepare_init_item_takes_the_health_of_actor_bases(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_time_to_matching_stage() {
    Diff::new(entry!(
        0x0047_7a50,
        impact_records::time_to_matching_stage(
            Ptr<BGSDestructibleObjectForm>,
            u8,
            f32,
            f32,
            Ptr,
        ) -> f32
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_time_to_the_first_matching_stage_adds_up_the_stages(e, 0),
        1 => prepare_the_time_to_the_first_matching_stage_adds_up_the_stages(e, 1),
        2 => prepare_the_time_to_the_first_matching_stage_adds_up_the_stages(e, 2),
        3 => prepare_the_total_of_the_walk_includes_every_stage_passed(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_load_chunk() {
    Diff::new(entry!(
        0x0047_81e0,
        impact_records::bgs_destructible_object_form_load_chunk(
            Ptr<BGSDestructibleObjectForm>,
            Ptr,
        )
    ))
    .goes_by_address(&[0x0047_2890])
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .goes_by_address(&[0x0048_a7b0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_stage_record_fills_its_stage_and_the_model_chunks_follow(e),
        1 => prepare_a_stage_record_beyond_the_stage_count_is_ignored(e),
        2 => prepare_the_header_chunk_fills_the_data_and_allocates_the_stages(e),
        3 => prepare_an_old_format_header_is_logged_and_the_data_dropped(e),
        4 => prepare_loading_needs_a_form_and_a_file(e, 0),
        5 => prepare_loading_needs_a_form_and_a_file(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0050_3210])
    .run()
    .assert_same();
}

#[test]
fn records_combat_rating() {
    Diff::new(
        entry!(0x0064_6060, impact_records::combat_rating(Ptr, Ptr, f32, Ptr, Ptr, Ptr) -> f32),
    )
    .goes_by_address(&[WEAPON_DAMAGE_FIGURE])
    .goes_by_address(&[0x004c_0c30, 0x0052_2c80])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_combat_rating_scales_by_class_and_ammunition(e, 0),
        1 => prepare_combat_rating_scales_by_class_and_ammunition(e, 1),
        2 => prepare_combat_rating_of_other_holders_uses_the_owner_sub_object(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_remove_editor_markers() {
    Diff::new(entry!(0x004b_5d10, impact_records::remove_editor_markers(Ptr) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_remove_editor_markers_removes_the_marker_node_it_starts_on(e),
            1 => prepare_remove_editor_markers_searches_the_children_of_a_known_root(e, 0),
            2 => prepare_remove_editor_markers_searches_the_children_of_a_known_root(e, 1),
            3 => prepare_remove_editor_markers_searches_the_children_of_a_known_root(e, 2),
            4 => prepare_remove_editor_markers_remembers_a_root_with_the_extra_data_and_drops_it(
                e, 0,
            ),
            5 => prepare_remove_editor_markers_remembers_a_root_with_the_extra_data_and_drops_it(
                e, 1,
            ),
            6 => prepare_remove_editor_markers_remembers_a_root_with_the_extra_data_and_drops_it(
                e, 2,
            ),
            7 => prepare_remove_editor_markers_remembers_a_root_with_the_extra_data_and_drops_it(
                e, 3,
            ),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_copy_replacement_stage() {
    Diff::new(entry!(
        0x0047_8fd0,
        impact_records::copy_replacement_stage(
            Ptr<DestructibleObjectStage>,
            Ptr<DestructibleObjectStage>,
        )
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copying_a_stage_replaces_its_model_with_a_copy(e),
        1 => {
            prepare_copying_a_stage_without_a_model_drops_the_model_and_a_null_source_does_nothing(
                e, 0,
            )
        }
        2 => {
            prepare_copying_a_stage_without_a_model_drops_the_model_and_a_null_source_does_nothing(
                e, 1,
            )
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_repair_stage_health() {
    Diff::new(entry!(
        0x0047_7090,
        impact_records::repair_stage_health(Ptr<BGSDestructibleObjectForm>, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_repair_lowers_the_health_to_the_stage_reached(e, 0),
        1 => prepare_repair_lowers_the_health_to_the_stage_reached(e, 1),
        2 => prepare_repair_lowers_the_health_to_the_stage_reached(e, 2),
        3 => prepare_repair_lowers_the_health_to_the_stage_reached(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_copy_weather_layers() {
    Diff::new(entry!(
        0x0058_1630,
        impact_records::copy_weather_layers(Ptr<TESWeather>, u32)
    ))
    .goes_by_address(&[0x0090_5820])
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_takes_the_layers_blocks_and_rebuilds_the_sounds(e, 0),
        1 => prepare_copy_takes_the_layers_blocks_and_rebuilds_the_sounds(e, 1),
        2 => prepare_copy_takes_the_layers_blocks_and_rebuilds_the_sounds(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_build_face_nodes() {
    Diff::new(entry!(
        0x0061_3c50,
        impact_records::build_face_nodes(Ptr, u32, u32, u32, u8, u8, u32) -> bool
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .max_calls(4096)
    .setup(|e, c: &Case| {
        let mut args = prepare_the_face_nodes_are_built_and_marked(e);
        args[4] = c.word(0);
        if c.word(1) != 0 {
            // Let the animation allocation fail, but provide both nodes as usual.
            e.register_double(0x00aa_13e0, |e, a| {
                race_ret(if a[0] == 0x1c0 { 0 } else { e.mem.alloc(a[0]) })
            });
        }
        if c.word(2) != 0 {
            // The first update can replace the second output before the caller reads it.
            let first = args[1];
            let second = args[2];
            let replacement = e.mem.alloc(0xf0);
            e.mem.set_u32(replacement, VTABLE);
            e.register_double(0x0065_5fa0, move |e, a| {
                if a[0] == e.mem.u32(first) {
                    e.mem.set_u32(second, replacement);
                } else {
                    assert_eq!(a[0], replacement);
                }
                Ret::default()
            });
        }
        args
    })
    .goes_by_address(&[0x00a5_b950, 0x0064_9680, 0x0065_4720, 0x0065_5fa0])
    .run()
    .assert_same();
}

#[test]
fn records_tint_scenegraph() {
    Diff::new(entry!(
        0x004b_6360,
        impact_records::tint_scenegraph(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00b6_68b0, 0x00b6_75c0])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tint_scenegraph_makes_the_effect_data_once_and_shares_it(e),
        1 => prepare_tint_scenegraph_uses_the_effect_data_it_is_given(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_compare_replacement_models() {
    Diff::new(entry!(
        0x0047_8900,
        impact_records::compare_replacement_models(Ptr<BGSDestructibleObjectForm>, Ptr) -> bool
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_missing_data_and_failed_casts_differ_unless_both_are_empty(e, 0),
        1 => prepare_missing_data_and_failed_casts_differ_unless_both_are_empty(e, 1),
        2 => prepare_missing_data_and_failed_casts_differ_unless_both_are_empty(e, 2),
        3 => prepare_missing_data_and_failed_casts_differ_unless_both_are_empty(e, 3),
        4 => prepare_the_replacement_models_are_compared_by_presence_and_by_the_model_variant_0(e),
        5 => prepare_the_replacement_models_are_compared_by_presence_and_by_the_model_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_compare_weather() {
    Diff::new(entry!(
        0x0058_1880,
        impact_records::compare_weather(Ptr<TESWeather>, u32) -> bool
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_compare_checks_sounds_layers_and_blocks(e, 0),
        1 => prepare_compare_checks_sounds_layers_and_blocks(e, 1),
        2 => prepare_compare_checks_sounds_layers_and_blocks(e, 2),
        3 => prepare_compare_checks_sounds_layers_and_blocks(e, 3),
        4 => prepare_compare_checks_sounds_layers_and_blocks(e, 4),
        5 => prepare_compare_checks_sounds_layers_and_blocks(e, 5),
        6 => prepare_compare_checks_sounds_layers_and_blocks(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_tes_weather_save() {
    Diff::new(entry!(
        0x0058_13d0,
        impact_records::tes_weather_save(Ptr<TESWeather>)
    ))
    .goes_by_address(&[0x00b8_ad00])
    .goes_by_address(RECORDS_CALLS)
    .goes_by_address(&[0x0058_2040])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_the_weather_chunks_in_order(e, 0),
        1 => prepare_save_writes_the_weather_chunks_in_order(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_select_fire_node() {
    Diff::new(entry!(
        0x0052_57a0,
        impact_records::select_fire_node(Ptr<TesObjectWeap>, Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_muzzle_of_a_non_actor_is_the_fire_node_or_the_position(e, 0),
        1 => prepare_muzzle_of_a_non_actor_is_the_fire_node_or_the_position(e, 1),
        2 => prepare_muzzle_of_an_actor_is_raised_by_its_height(e, 0),
        3 => prepare_muzzle_of_an_actor_is_raised_by_its_height(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_copy_destructible_data() {
    Diff::new(entry!(
        0x0047_86e0,
        impact_records::copy_destructible_data(Ptr<BGSDestructibleObjectForm>, Ptr)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copying_creates_the_data_and_copies_the_stages(e),
        1 => prepare_copying_over_existing_data_deletes_its_stages_first(e),
        2 => prepare_copying_from_nothing_deletes_the_data(e, 0),
        3 => prepare_copying_from_nothing_deletes_the_data(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_tes_weather_make_default() {
    Diff::new(entry!(
        0x0058_1c00,
        impact_records::tes_weather_make_default(Ptr<TESWeather>)
    ))
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_makes_the_default_weather(e),
        1 => prepare_mesh_quiets_a_signalling_fog_default(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_knockdown_test() {
    Diff::new(entry!(0x0064_6400, impact_records::knockdown_test(Ptr, i32) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_knockdown_needs_health_left_and_a_big_enough_blow(e, 0),
            1 => prepare_knockdown_needs_health_left_and_a_big_enough_blow(e, 1),
            2 => prepare_knockdown_needs_health_left_and_a_big_enough_blow(e, 2),
            3 => prepare_knockdown_by_a_big_share_of_the_maximum_health(e),
            4 => prepare_knockdown_rolls_against_the_chance(e, 0),
            5 => prepare_knockdown_rolls_against_the_chance(e, 1),
            6 => prepare_knockdown_below_the_current_health_threshold_never_happens(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_tes_object_weap_init_item() {
    Diff::new(entry!(
        0x0051_e420,
        impact_records::tes_object_weap_init_item(Ptr<TesObjectWeap>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0048_cd90])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_item_does_nothing_when_form_flag_eight_is_set(e),
        1 => prepare_init_item_resolves_form_ids_and_logs_the_ones_that_do_not(e),
        2 => prepare_init_item_resolves_the_projectile_scope_and_spell_effects(e),
        3 => prepare_init_item_clamps_speed_and_multiplier_and_sets_the_flags(e, 0),
        4 => prepare_init_item_clamps_speed_and_multiplier_and_sets_the_flags(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_tes_object_weap_save() {
    Diff::new(entry!(
        0x0052_1730,
        impact_records::tes_object_weap_save(Ptr<TesObjectWeap>)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_ids_for_the_pointers_and_restores_them(e),
        1 => prepare_save_writes_the_scope_model_and_effect_only_for_a_scoped_weapon(e, 0),
        2 => prepare_save_writes_the_scope_model_and_effect_only_for_a_scoped_weapon(e, 1),
        3 => prepare_save_writes_the_strings_with_their_terminator(e),
        4 => prepare_save_swaps_the_blocks_around_the_chunk_on_a_big_endian_save(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn records_bgs_destructible_object_form_save() {
    Diff::new(entry!(
        0x0047_7f20,
        impact_records::bgs_destructible_object_form_save(Ptr<BGSDestructibleObjectForm>)
    ))
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_saving_writes_the_header_the_stages_and_their_models(e),
        1 => prepare_saving_swaps_the_records_around_each_write_when_asked(e),
        2 => prepare_saving_nothing_without_data(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0050_3210])
    .run()
    .assert_same();
}

#[test]
fn records_tes_weather_load() {
    Diff::new(entry!(
        0x0058_0990,
        impact_records::tes_weather_load(Ptr<TESWeather>, Ptr) -> bool
    ))
    .goes_by_address(&[0x0047_2890, 0x0090_5820, 0x00b8_ad00])
    .goes_by_address(RECORDS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .goes_by_address(&[0x0048_92d0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_refuses_other_records(e),
        1 => prepare_mesh_reads_modifiers_textures_and_objects(e),
        2 => prepare_mesh_reads_colours_in_both_sizes_and_swaps(e),
        3 => prepare_mesh_skips_odd_sizes_and_adds_sounds(e),
        4 => prepare_mesh_with_a_failed_sound_allocation_reads_into_null(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0048_e3d0])
    .run()
    .assert_same();
}

#[test]
fn records_combat_formulas_get_weapon_shots_per_second() {
    Diff::new(entry!(0x0064_5dc0, impact_records::combat_formulas_get_weapon_shots_per_second(Ptr, Ptr, bool, Ptr) -> f32))
        .family_with_doubles(&engine_typed::forms::FORMS)
       .goes_by_address(RECORDS_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_shots_per_second_reads_the_semi_automatic_animation_times(e))
       .run().assert_same();
}

#[test]
fn records_compare_races() {
    Diff::new(entry!(0x0061_31c0, impact_records::compare_races(Ptr, u32) -> bool))
        .goes_by_address(RECORDS_CALLS)
        .translation_calls_plainly(&[0x0061_37b0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_compare_finds_each_kind_of_difference(e, 0),
            1 => prepare_compare_finds_each_kind_of_difference(e, 1),
            2 => prepare_compare_finds_each_kind_of_difference(e, 2),
            3 => prepare_compare_finds_each_kind_of_difference(e, 3),
            4 => prepare_compare_finds_each_kind_of_difference(e, 4),
            5 => prepare_compare_finds_each_kind_of_difference(e, 5),
            6 => prepare_compare_finds_each_kind_of_difference(e, 6),
            7 => prepare_compare_finds_each_kind_of_difference(e, 7),
            8 => prepare_compare_finds_each_kind_of_difference(e, 8),
            9 => prepare_compare_finds_each_kind_of_difference(e, 9),
            10 => prepare_compare_finds_each_kind_of_difference(e, 10),
            11 => prepare_compare_finds_each_kind_of_difference(e, 11),
            12 => prepare_compare_finds_each_kind_of_difference(e, 12),
            13 => prepare_compare_finds_each_kind_of_difference(e, 13),
            14 => prepare_compare_finds_each_kind_of_difference(e, 14),
            15 => prepare_compare_finds_each_kind_of_difference(e, 15),
            16 => prepare_compare_finds_each_kind_of_difference(e, 16),
            17 => prepare_compare_finds_each_kind_of_difference(e, 17),
            18 => prepare_compare_finds_each_kind_of_difference(e, 18),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn records_copy_race() {
    Diff::new(entry!(0x0061_2c90, impact_records::copy_race(Ptr, u32)))
        .goes_by_address(RECORDS_CALLS)
        .translation_calls_plainly(&[
            0x0061_3120,
            0x0061_3160,
            0x0061_3970,
            0x0061_3a20,
            0x0061_3b20,
            0x0061_3b60,
            0x0061_3bb0,
            0x0061_3c00,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_copy_takes_every_field_of_another_race(e))
        .run()
        .assert_same();
}

#[test]
fn records_stance_spread() {
    Diff::new(entry!(0x0064_6910, impact_records::stance_spread(Ptr, Ptr, u32, bool, bool, bool, bool) -> f32))
       .goes_by_address(RECORDS_CALLS)
       .translation_calls_plainly(&[0x0064_6cb0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_spread_sums_the_stance_penalties(e, 0),
1=>prepare_spread_sums_the_stance_penalties(e, 1),
2=>prepare_spread_sums_the_stance_penalties(e, 2),
3=>prepare_spread_of_the_player_uses_the_perk_factor_and_skill_terms(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_combat_formulas_calc_weapon_damage() {
    Diff::new(entry!(0x0064_4ce0, impact_records::combat_formulas_calc_weapon_damage(Ptr, Ptr, f32, f32, u32, bool, Ptr, bool) -> f32))
       .goes_by_address(&[0x004b_d8d0, 0x0064_79e0])
       .goes_by_address(RECORDS_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_calc_weapon_damage_for_fists(e),
1=>prepare_calc_weapon_damage_takes_the_condition_factor_by_address(e),
2=>prepare_calc_weapon_damage_with_mods_and_without_an_owner(e),
3=>prepare_calc_weapon_damage_for_a_gun_with_ammunition(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn records_tes_race_get_face_gen_data() {
    Diff::new(entry!(
        0x0061_41f0,
        impact_records::tes_race_get_face_gen_data(Ptr, u32, u32, u32, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x005f_dfa0, 0x0060_44e0])
    .goes_by_address(RECORDS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_face_data_for_the_race_alone(e),
        1 => prepare_face_data_for_an_npc(e),
        2 => prepare_the_players_own_face_keeps_the_race_hair_and_no_parts(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0062_4700])
    .run()
    .assert_same();
}

#[test]
fn records_apply_stage_damage() {
    Diff::new(entry!(
        0x0047_5b20,
        impact_records::apply_stage_damage(Ptr<BGSDestructibleObjectForm>, Ptr, f32, u32)
    ))
    .goes_by_address(RECORDS_CALLS)
    .translation_calls_plainly(&[0x0047_68c0, 0x0047_6a80])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_damage_is_ignored_when_it_does_not_apply(e))
    .run()
    .assert_same();
}
