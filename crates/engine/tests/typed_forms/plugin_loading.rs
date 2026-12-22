use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::forms::plugin_loading;
use plugin_loading::{FileHeader, Form, TESDataHandler, TESFile};
use std::cell::RefCell;
use std::rc::Rc;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;
const ADDON_NODE_ARRAY_CONSTRUCT: u32 = 0x0047_00a0;
const ADDON_NODE_ARRAY_DESTRUCT: u32 = 0x0047_0070;
const ALIGNED_NEW: u32 = 0x00aa_13e0;
const ALLOCATE_BLOCK: u32 = 0x00aa_1070;
const ALLOCATE_POINTERS: u32 = 0x0096_afc0;
const ALL_FORMS_CLEAR: u32 = 0x0043_8af0;
const ALL_FORMS_MAP: u32 = 0x011c_54c0;
const ALWAYS_TRUE: u32 = 0x008d_0360;
const ARRAY_AT: u32 = 0x0087_7a30;
const ARRAY_SET_AT_GROW: u32 = 0x0047_0000;
const ARRAY_SIZE: u32 = 0x0065_8930;
const BAD_FORMS_FLAG: u32 = 0x011c_54b9;
const BAD_FORMS_SET_FLAG: u32 = 0x0046_1300;
const BAD_FORM_LIST_CLEAR: u32 = 0x0055_9c30;
const BAD_FORM_LIST_CONSTRUCT: u32 = 0x0048_f200;
const BAD_FORM_LIST_DESTRUCT: u32 = 0x0054_da00;
const BAD_FORM_LIST_FIRST: u32 = 0x0055_9450;
const BAD_FORM_LIST_IS_EMPTY: u32 = 0x0076_b610;
const BAD_FORM_LIST_NEXT: u32 = 0x0057_cbe0;
const BIPED_ICON_TEXT: u32 = 0x0048_1230;
const BIPED_MODEL_TYPE_DESCRIPTOR: u32 = 0x0118_3978;
const BODY_PART_DATA_GENERATE_DEFAULT: u32 = 0x005e_53a0;
const BOUND_OBJECT_GET_BOUND_SIZE: u32 = 0x0050_ebf0;
const BOUND_OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_3108;
const BSA_PATH_FORMAT: u32 = 0x0101_882c;
const BSA_SEARCH_FORMAT: u32 = 0x0101_8834;
const BSFILE_CONSTRUCT: u32 = 0x00b0_0260;
const BSFILE_DESTRUCT: u32 = 0x00af_f240;
const BSFILE_EXIST: u32 = 0x00af_fc60;
const BSFILE_FLAG_2C: u32 = 0x0089_05f0;
const BSFILE_READ: u32 = 0x00b0_0650;
const BSFILE_WRITE: u32 = 0x0044_e120;
const CAMERA_PATH_CREATE_DEFAULT: u32 = 0x0058_b850;
const CAMERA_PATH_MANAGER: u32 = 0x011c_a700;
const CAMERA_PATH_MANAGER_CONSTRUCT: u32 = 0x0058_b770;
const CAMERA_PATH_MANAGER_DESTRUCT: u32 = 0x0058_b7d0;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_ARRAY_CONSTRUCT: u32 = 0x0047_0040;
const CELL_ARRAY_DESTRUCT: u32 = 0x0046_ffd0;
const CELL_ARRAY_SET_GROW_BY: u32 = 0x0055_9490;
const CELL_DETACH: u32 = 0x0055_2bd0;
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const CELL_GET_LOWEST_PROCESS: u32 = 0x0055_1620;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_IS_PERSISTENT: u32 = 0x0055_16c0;
const CELL_REMOVE_REFERENCE: u32 = 0x0054_ca90;
const CELL_SET_BYTE_26: u32 = 0x0045_12a0;
const CELL_SET_LOWEST_PROCESS: u32 = 0x0055_1480;
const CELL_SET_PROCESS_FLAG: u32 = 0x0054_af40;
const CELL_STEP_54B260: u32 = 0x0054_b260;
const CELL_STEP_54DE80: u32 = 0x0054_de80;
const CELL_TYPE_WORD: u32 = 0x0118_72b4;
const CELL_UNLOAD_STEP_1: u32 = 0x0055_08b0;
const CELL_UNLOAD_STEP_2: u32 = 0x0054_b750;
const CELL_UNLOAD_STEP_3: u32 = 0x0054_6970;
const CELL_UNLOAD_STEP_4: u32 = 0x0096_1f30;
const CHARACTER_CONSTRUCT: u32 = 0x008d_1d30;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_HEADER_ENDIAN: u32 = 0x0041_41e0;
const CHUNK_ID_HEDR: u32 = 0x5244_4548;
const CHUNK_XCLC: u32 = 0x434c_4358;
const CLIMATE_CONSTRUCT: u32 = 0x0052_aaa0;
const CLIMATE_LIST_ACCESSOR: u32 = 0x0050_0940;
const CLIMATE_MAKE_DEFAULT: u32 = 0x0052_b0f0;
const CLOSE_ALL_GROUPS: u32 = 0x0047_3830;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
const COMBAT_STYLE_CONSTRUCT: u32 = 0x0050_5010;
const COMBAT_STYLE_LIST_ACCESSOR: u32 = 0x0046_10b0;
const COMPARE_FILE_TIME: u32 = 0x00fd_f06c;
const CONFIG: u32 = 0x0200_0000;
const CONFIG_ERRNO: u32 = CONFIG + 12;
const CONFIG_READY: u32 = CONFIG;
const CONFIG_SEEK_RESULT: u32 = CONFIG + 8;
const CONFIG_SIZE: u32 = CONFIG + 4;
const COORDS_INIT: u32 = 0x0054_0720;
const CREATE_FILE_A: u32 = 0x00fd_f088;
const CREATURE_CONSTRUCT: u32 = 0x008d_43a0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_SINGLETON: u32 = 0x011c_3f2c;
const DEAD_MONEY_NAME: u32 = 0x0101_9a04;
const DECOMPRESSED_FORM_SIZE: u32 = 0x0047_27d0;
const DEFAULT_BUFFER_SIZE: u32 = 0x0118_6740;
const DEFAULT_HEADER_VERSION: u32 = 0x0101_9dd4;
const DEFAULT_OBJECT_MANAGER_INSTANCE: u32 = 0x0058_d680;
const DELETE_SYSTEM_FILE: u32 = 0x00af_f0b0;
const DESTRUCTIBLE_CHECK: u32 = 0x0047_53d0;
const DESTRUCTOR_CALLEES: [u32; 11] = [
    INVENTORY_CHANGES_DELETE,
    FILES_LIST_DESTROY,
    OBJECT_LIST_DESTRUCT,
    IDLE_MANAGER_DESTRUCT,
    CAMERA_PATH_MANAGER_DESTRUCT,
    HANDLER_OPERATOR_DELETE,
    ALL_FORMS_CLEAR,
    HANDLER_LIST_DESTRUCT,
    BAD_FORM_LIST_DESTRUCT,
    CELL_ARRAY_DESTRUCT,
    ADDON_NODE_ARRAY_DESTRUCT,
];
const DESTRUCT_CLEANUP_A: u32 = 0x0047_3d90;
const DESTRUCT_CLEANUP_B: u32 = 0x0047_3a10;
const DIRECTORY: &str = "Data\\";
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const EDITOR_ID_MAP: u32 = 0x011c_54c8;
const EDITOR_ID_MAP_ADD: u32 = 0x0047_0200;
const ENCOUNTER_ZONE_CREATE_NO_ZONE: u32 = 0x0052_6340;
const ENTRY_GET_OBJECT: u32 = 0x0044_ddc0;
const ENTRY_GET_WORN: u32 = 0x004b_ddd0;
const ENTRY_SET_COUNT: u32 = 0x006e_cd40;
const EQUIP_TYPE_GENERATE_DEFAULT_MENU_ICONS: u32 = 0x0047_9570;
const ERRNO: u32 = 0x00ec_85e3;
const EXPECTED_HEADER_VERSION: u32 = 0x0101_9de8;
const EXTRA_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_GET_DATA: u32 = 0x0041_0220;
const EXTRA_GET_MERCHANT_CONTAINER: u32 = 0x0042_1400;
const EXTRA_GET_ORIGINAL_REFERENCE: u32 = 0x0041_8630;
const EXTRA_GET_SCRIPT: u32 = 0x0041_8800;
const EXTRA_ITEMS_IN_LIST: u32 = 0x0040_fe20;
const EXTRA_REMOVE_ORIGINAL_REFERENCE: u32 = 0x0041_8600;
const EXTRA_REMOVE_OWNERSHIP: u32 = 0x0041_aed0;
const FACTION_LIST_ACCESSOR: u32 = 0x0087_1a30;
const FACTION_SET_RANK_NAME_STEP: u32 = 0x0048_bfc0;
const FACTION_STEP_5FD460: u32 = 0x005f_d460;
const FAKE_DESTRUCTOR: u32 = 0x7100_0000;
const FAKE_OPEN: u32 = 0x7100_0020;
const FAKE_SEEK: u32 = 0x7100_0010;
const FAKE_SIZE: u32 = 0x7100_0030;
const FAKE_SLOT_A: u32 = 0x7100_0100;
const FAKE_SLOT_B: u32 = 0x7100_0110;
const FAKE_SLOT_C: u32 = 0x7100_0120;
const FAKE_SLOT_D: u32 = 0x7100_0130;
const FAKE_VTABLE: u32 = 0x0200_1000;
const FALLBACK_HEADER_VERSION: u32 = 0x0101_9de0;
const FILES_LIST_DESTROY: u32 = 0x0047_3270;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CLOSE: u32 = 0x0047_1130;
const FILE_COMPILE_INDEX: u32 = 0x0047_3250;
const FILE_CONSTRUCT: u32 = 0x0047_0710;
const FILE_DESTRUCT: u32 = 0x0047_09f0;
const FILE_DIRECTORY: u32 = 0x0046_2e80;
const FILE_FINDER_EXIST: u32 = 0x0045_6a20;
const FILE_GEN_INDEX_TABLE: u32 = 0x0047_1870;
const FILE_GET_ACTIVE: u32 = 0x0047_1d60;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_GET_CHUNK_ID: u32 = 0x0047_26b0;
const FILE_GET_FORM_ID: u32 = 0x008d_8ac0;
const FILE_GET_INDEX_FILE: u32 = 0x0047_1a10;
const FILE_GET_MASTER: u32 = 0x0047_1c20;
const FILE_GET_OPTIMIZED: u32 = 0x0047_1ca0;
const FILE_GET_RECORD_TYPE: u32 = 0x0047_2660;
const FILE_INDEX_COUNT: u32 = 0x0047_1ad0;
const FILE_IS_READY: u32 = 0x0089_05f0;
const FILE_MAP_REMOVE_AT: u32 = 0x0040_5430;
const FILE_MUST_ENDIAN_CONVERT: u32 = 0x0040_1680;
const FILE_NAME: u32 = 0x0089_1170;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_NEXT_FORM: u32 = 0x0047_2150;
const FILE_OPEN: u32 = 0x0047_0c70;
const FILE_OPEN_HEADER: u32 = 0x0047_1400;
const FILE_SEEK: u32 = 0x0047_3d00;
const FILE_SET_FLAG_BIT_2: u32 = 0x0047_1d00;
const FILE_SKIP_GROUP: u32 = 0x0047_3660;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FIND_DATA_FILE_NAME: u32 = 0x2c;
const FIND_DATA_SIZE_HIGH: u32 = 0x1c;
const FIND_DATA_SIZE_LOW: u32 = 0x20;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIND_FIRST_FILE_A: u32 = 0x00fd_f070;
const FIND_NEXT_FILE_A: u32 = 0x00fd_f068;
const FLAG_BIT_40: u32 = 0x40;
const FLAG_MASTER: u32 = 0x01;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const FORMAT_MESSAGE: u32 = 0x00fd_f090;
const FORMAT_S: u32 = 0x0040_6d00;
const FORM_BY_ID: u32 = 0x0048_39c0;
const FORM_CONSTRUCTORS: [(u8, u32, u32); 104] = [
    (0x04, 0xa0, 0x0059_22e0),  // TXST
    (0x05, 0x24, 0x0059_0210),  // MICN
    (0x06, 0x28, 0x005a_6320),  // GLOB
    (0x07, 0x60, 0x005f_6610),  // CLAS
    (0x08, 0x4c, 0x005f_c680),  // FACT
    (0x09, 0x50, 0x005e_72c0),  // HDPT
    (0x0a, 0x4c, 0x005f_daa0),  // HAIR
    (0x0b, 0x34, 0x005f_c050),  // EYES
    (0x0c, 0x524, 0x0061_0210), // RACE
    (0x0d, 0x6c, 0x005e_2b70),  // SOUN
    (0x0e, 0x54, 0x0058_98c0),  // ASPC
    (0x0f, 0x60, 0x0061_7da0),  // SKIL
    (0x10, 0xb0, 0x0040_7020),  // MGEF
    (0x11, 0x54, 0x005a_a0f0),  // SCPT
    (0x12, 0x28, 0x0054_0c50),  // LTEX
    (0x13, 0x44, 0x0040_9080),  // ENCH
    (0x14, 0x44, 0x0040_e160),  // SPEL
    (0x15, 0x90, 0x0051_04f0),  // ACTI
    (0x16, 0x98, 0x004f_e640),  // TACT
    (0x17, 0xa8, 0x004f_faa0),  // TERM
    (0x18, 0x190, 0x0051_29f0), // ARMO
    (0x19, 0xc4, 0x0051_4500),  // BOOK
    (0x1a, 0x154, 0x0051_5440), // CLOT
    (0x1b, 0x9c, 0x0051_60f0),  // CONT
    (0x1c, 0x90, 0x0051_73e0),  // DOOR
    (0x1d, 0xa4, 0x0040_98f0),  // INGR
    (0x1e, 0xc8, 0x0050_c6c0),  // LIGH
    (0x1f, 0xac, 0x0051_a6a0),  // MISC
    (0x20, 0x58, 0x0051_b140),  // STAT
    (0x21, 0x50, 0x004f_e260),  // SCOL
    (0x22, 0x74, 0x004f_ba00),  // MSTT
    (0x23, 0x50, 0x004f_c1b0),  // PWAT
    (0x24, 0x68, 0x0050_9a10),  // GRAS
    (0x25, 0x94, 0x0051_b6e0),  // TREE
    (0x26, 0x9c, 0x0050_8450),  // FLOR
    (0x27, 0x94, 0x0050_8e00),  // FURN
    (0x28, 0x388, 0x0051_d770), // WEAP
    (0x29, 0xdc, 0x0050_26b0),  // AMMO
    (0x2a, 0x20c, 0x0060_1170), // NPC_
    (0x2b, 0x160, 0x005f_7230), // CREA
    (0x2c, 0x70, 0x0050_adf0),  // LVLC
    (0x2d, 0x70, 0x0050_a770),  // LVLN
    (0x2e, 0xac, 0x0050_a5a0),  // KEYM
    (0x2f, 0xd8, 0x0040_2820),  // ALCH
    (0x30, 0x40, 0x005e_7a90),  // IDLM
    (0x31, 0x80, 0x005e_8060),  // NOTE
    (0x32, 0xb4, 0x004f_93b0),  // COBJ
    (0x33, 0xd0, 0x004f_ce60),  // PROJ
    (0x34, 0x4c, 0x0050_b400),  // LVLI
    (0x35, 0x36c, 0x0058_07f0), // WTHR
    (0x36, 0x58, 0x0052_aaa0),  // CLMT
    (0x37, 0x38, 0x004f_0770),  // REGN
    (0x39, 0xe0, 0x0054_15b0),  // CELL
    (0x3a, 0x68, 0x0055_a2f0),  // REFR
    (0x41, 0xec, 0x0058_2c20),  // WRLD
    (0x42, 0x2c, 0x0053_3120),  // LAND
    (0x43, 0x108, 0x0068_eb80), // NAVM
    (0x47, 0x6c, 0x0060_c4b0),  // QUST
    (0x48, 0x54, 0x005f_e040),  // IDLE
    (0x49, 0x80, 0x0067_07c0),  // PACK
    (0x4a, 0x108, 0x0050_5010), // CSTY
    (0x4b, 0x40, 0x005a_66e0),  // LSCR
    (0x4c, 0x4c, 0x0050_b8f0),  // LVSP
    (0x4d, 0x3c, 0x0051_1950),  // ANIO
    (0x4e, 0x194, 0x0057_eba0), // WATR
    (0x4f, 0x170, 0x0050_5c40), // EFSH
    (0x51, 0xa8, 0x004f_abf0),  // EXPL
    (0x52, 0x24, 0x004f_9cd0),  // DEBR
    (0x53, 0xb0, 0x0052_b310),  // IMGS
    (0x54, 0x730, 0x0052_b8f0), // IMAD
    (0x55, 0x24, 0x0058_f9d0),  // FLST
    (0x56, 0x50, 0x005e_aab0),  // PERK
    (0x57, 0x74, 0x005e_4af0),  // BPTD
    (0x58, 0x60, 0x004f_8b00),  // ADDN
    (0x59, 0xc4, 0x0066_fe40),  // AVIF
    (0x5a, 0x20, 0x0059_1b70),  // RADS
    (0x5b, 0x78, 0x0058_bd30),  // CAMS
    (0x5c, 0x38, 0x0058_a380),  // CPTH
    (0x5d, 0x24, 0x005e_ffc0),  // VTYP
    (0x5e, 0x78, 0x0058_db40),  // IPCT
    (0x5f, 0x4c, 0x0058_e810),  // IPDS
    (0x60, 0x190, 0x0051_1e40), // ARMA
    (0x61, 0x30, 0x0052_5c40),  // ECZN
    (0x62, 0x40, 0x0059_0530),  // MESG
    (0x63, 0x148, 0x005e_d680), // RGDL
    (0x65, 0x44, 0x0052_65c0),  // LGTM
    (0x66, 0x34, 0x0059_1200),  // MUSC
    (0x67, 0xb0, 0x0051_9cc0),  // IMOD
    (0x68, 0x50, 0x0061_53c0),  // REPU
    (0x6a, 0x5c, 0x005a_7c50),  // RCPE
    (0x6b, 0x28, 0x005a_77b0),  // RCCT
    (0x6c, 0x9c, 0x0050_3bd0),  // CHIP
    (0x6d, 0x220, 0x0050_4480), // CSNO
    (0x6e, 0x70, 0x005a_7160),  // LSCT
    (0x6f, 0xc4, 0x0059_7610),  // MSET
    (0x70, 0xb8, 0x0059_5310),  // ALOC
    (0x71, 0x7c, 0x005f_4e00),  // CHAL
    (0x72, 0x30, 0x0059_9c40),  // AMEF
    (0x73, 0xbc, 0x0059_a370),  // CCRD
    (0x74, 0xcc, 0x0059_ae60),  // CMNY
    (0x75, 0x2c, 0x0059_b880),  // CDCK
    (0x76, 0x20, 0x0040_10b0),  // DEHY
    (0x77, 0x20, 0x0040_1a10),  // HUNG
    (0x78, 0x20, 0x0040_20f0),  // SLPD
];
const FORM_FLAGS: u32 = 0x0044_ddc0;
const FORM_FLAG_BIT_5_AT_8: u32 = 0x0044_0d80;
const FORM_GET_ID: u32 = 0x0084_e3a0;
const FORM_GET_TYPE: u32 = 0x0040_1170;
const FORM_HAS_FLAG_BIT_5: u32 = 0x0044_0d80;
const FORM_HEADER_SIZE: u32 = 0x0047_1840;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_ID_CHECK: u32 = 0x0048_4b40;
const FORM_SET_DESTRUCTIBLE: u32 = 0x0048_46a0;
const FORM_SET_FIRE_OFF: u32 = 0x0048_4a70;
const FORM_SET_FLAG_BIT_0: u32 = 0x0048_44f0;
const FORM_STEP_483720: u32 = 0x0048_3720;
const FORM_STEP_483870: u32 = 0x0048_3870;
const FORM_STEP_484AB0: u32 = 0x0048_4ab0;
const FORM_TAG_TABLE: u32 = 0x0118_7008;
const FORM_TYPE_CELL: u32 = 0x39;
const FORM_TYPE_DEFAULT_OBJECTS: u32 = 0x64;
const FORM_TYPE_FROM_STRING: u32 = 0x0048_6890;
const FORM_TYPE_GRUP: u32 = 0x02;
const FORM_TYPE_INDEX: u32 = 0x0040_1170;
const FORM_TYPE_LABEL: u32 = 0x004b_1b60;
const FORM_TYPE_NAME: u32 = 0x0044_0e30;
const FORM_TYPE_TOFT: u32 = 0x50;
const FORM_TYPE_TOPIC_INFO: u32 = 0x46;
const FORM_TYPE_WORLD_SPACE: u32 = 0x41;
const FORM_VTABLE: u32 = 0x0200_2000;
const FORM_VTABLE_DELETE: u32 = 0x10;
const FREE_ARRAY_ELEMENTS: u32 = 0x004e_de70;
const FREE_BLOCK: u32 = 0x00aa_10f0;
const FREE_DECOMPRESSED_FORM: u32 = 0x0047_3960;
const FTOL2: u32 = 0x00ec_62c0;
const GAME_DAY_VALUE: u32 = 0x0101_8f8c;
const GAME_HOUR_VALUE: u32 = 0x0101_8f7c;
const GAME_MONTH_VALUE: u32 = 0x0101_8f98;
const GAME_YEAR_VALUE: u32 = 0x0101_8fa8;
const GET_FILE_SIZE: u32 = 0x00fd_f084;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const GET_LIST_FILE: u32 = 0x0046_2f40;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const GLOBAL_FILE_MAP: u32 = 0x011c_40b0;
const GLOBAL_FILE_MAP_USERS: u32 = 0x011c_40b4;
const GLOBAL_FORM_CONSTRUCT: u32 = 0x005a_6320;
const GLOBAL_LIST_ACCESSOR: u32 = 0x0046_1190;
const GROUP_TYPE_WORD: u32 = 0x0118_7020;
const HANDLER_BSFILE_CONSTRUCT: u32 = 0x00b0_0260;
const HANDLER_FILE_NAME: u32 = 0x0089_1170;
const HANDLER_FILE_TABLE: u32 = 0x0045_dfc0;
const HANDLER_FIND_CLOSE: u32 = 0x00fd_f064;
const HANDLER_FLAG: u32 = 0x0042_26e0;
const HANDLER_FORM_TYPE_NAME: u32 = 0x0046_12b0;
const HANDLER_INVALID_HANDLE: u32 = 0xffff_ffff;
const HANDLER_IS_CLEARING_DATA: u32 = 0x0042_26e0;
const HANDLER_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const HANDLER_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const HANDLER_LIST_IS_EMPTY: u32 = 0x0082_56d0;
const HANDLER_LIST_NEXT: u32 = 0x0072_6070;
const HANDLER_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const HANDLER_MEMSET: u32 = 0x0040_3d30;
const HANDLER_OPERATOR_DELETE: u32 = 0x0040_1030;
const HANDLER_OPERATOR_NEW: u32 = 0x0040_1000;
const HANDLER_REPORT_ERROR: u32 = 0x0046_a330;
const HANDLER_SET_CLEARING_DATA: u32 = 0x0045_0b40;
const HANDLER_SPRINTF: u32 = 0x00ec_623a;
const HEADER_VERSION: u32 = 0x0046_94c0;
const HIGHEST_HEADER_VERSION: u32 = 0x0101_a208;
const HONEST_HEARTS_NAME: u32 = 0x0101_99f4;
const ICON_TYPE_DESCRIPTOR: u32 = 0x0118_3200;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const IDLE_MANAGER_CONSTRUCT: u32 = 0x005f_faf0;
const IDLE_MANAGER_DESTRUCT: u32 = 0x005f_fb60;
const IMAGE_SPACE_CONSTRUCT: u32 = 0x0052_b310;
const IMAGE_SPACE_LIST_ACCESSOR: u32 = 0x0089_1170;
const IMAGE_SPACE_MODIFIER_CONSTRUCT: u32 = 0x0052_b8f0;
const IMAGE_SPACE_MODIFIER_LIST_ACCESSOR: u32 = 0x0046_10d0;
const IMAGE_SPACE_MODIFIER_STEP: u32 = 0x0053_30a0;
const IMAGE_SPACE_STEP: u32 = 0x0052_b780;
const IMPACT_DATA_SET_CREATE_DEFAULT: u32 = 0x0058_ea10;
const INFLATE: u32 = 0x00b4_4000;
const INFLATE_END: u32 = 0x00b4_5db0;
const INFLATE_INIT: u32 = 0x00b4_3fe0;
const INSPECT_HAVOK_OBJECTS: u32 = 0x0062_bd00;
const INVALID_HANDLE: u32 = 0xffff_ffff;
const INVENTORY_CHANGES_CLEAR_ALL: u32 = 0x004d_3660;
const INVENTORY_CHANGES_CONSTRUCT: u32 = 0x004b_efb0;
const INVENTORY_CHANGES_COPY_ITEMS: u32 = 0x004d_26d0;
const INVENTORY_CHANGES_DELETE: u32 = 0x0043_1920;
const INVENTORY_CHANGES_GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
const INVENTORY_CHANGES_RUN_SCRIPTS: u32 = 0x004d_2480;
const IS_DLC_PACKAGE_NAME: u32 = 0x0046_feb0;
const ITEM_NAME_TEXT: u32 = 0x0040_8da0;
const KEY_ARRAY_ELEMENT: u32 = 0x0087_7a30;
const KEY_ARRAY_SET_AT_GROW: u32 = 0x0047_0000;
const LAND_UNLOAD_VERTICES: u32 = 0x0053_6d80;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_APPEND: u32 = 0x0090_5820;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_FIRST_NODE: u32 = 0x0055_9450;
const LIST_FORM_CONSTRUCT: u32 = 0x0058_f9d0;
const LIST_FORM_LIST_ACCESSOR: u32 = 0x0046_1230;
const LIST_HEAD_ITEM: u32 = 0x0068_15c0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_ITEM_SLOT: u32 = 0x0068_15c0;
const LIST_NEXT: u32 = 0x0072_6070;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LIST_STORE_ITEM: u32 = 0x0072_6c60;
const LOADING_FILES_FORMAT: u32 = 0x0101_89a0;
const LOAD_FORM_DONE: u32 = 0x011c_3f28;
const LOAD_FORM_TOTAL: u32 = 0x011c_3f24;
const LOCAL_FREE: u32 = 0x00fd_f08c;
const LOG: u32 = 0x005b_5e40;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LONESOME_ROAD_NAME: u32 = 0x0101_99d4;
const LSTRCAT: u32 = 0x00fd_f074;
const LSTRCAT_A: u32 = 0x00fd_f074;
const LSTRCPY: u32 = 0x00fd_f078;
const LSTRCPY_A: u32 = 0x00fd_f078;
const MAGIC_SYSTEM_GENERATE_DEFAULT_OBJECTS: u32 = 0x0040_ca50;
const MAIN_RENDER_MENU_BACKGROUND: u32 = 0x0087_1dc0;
const MAKE_PATH_S: u32 = 0x00ec_825b;
const MAP_DESTRUCTOR: u32 = 0x7100_0100;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_NEXT: u32 = 0x006b_7f20;
const MAP_VTABLE: u32 = 0x0200_2000;
const MBSICMP: u32 = 0x00ec_858a;
const MENU_STEP_86FF70: u32 = 0x0086_ff70;
const MESSAGE_FORM_CONSTRUCT: u32 = 0x0059_0530;
const MESSAGE_FORM_LIST_ACCESSOR: u32 = 0x0046_1250;
const MESSAGE_OUTPUT: u32 = 0x00c3_c220;
const MODEL_HAS_NAME: u32 = 0x0048_cee0;
const MODEL_KIND_NAMES: u32 = 0x0118_a2d8;
const MODEL_KIND_TYPES: u32 = 0x0118_a598;
const MODEL_TYPE_DESCRIPTOR: u32 = 0x0118_31e8;
const MUST_ENDIAN_CONVERT: u32 = 0x0040_1680;
const NAMED_EDITOR_ID: u32 = 0x0200_0130;
const NAMED_VTABLE: u32 = 0x0200_0000;
const NAM_PATH_FORMAT: u32 = 0x0101_8810;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;
const NOTE_FAILURE: u32 = 0x0046_1300;
const OBJECT_011DDF38: u32 = 0x011d_df38;
const OBJECT_011DDF38_TEST: u32 = 0x0042_ce10;
const OBJECT_011DEA0C: u32 = 0x011d_ea0c;
const OBJECT_011E0E80_STEP: u32 = 0x0097_40a0;
const OBJECT_LIST_ADD: u32 = 0x0051_02b0;
const OBJECT_LIST_CONSTRUCT: u32 = 0x0051_00d0;
const OBJECT_LIST_DESTRUCT: u32 = 0x0051_0110;
const OBJECT_NEXT: u32 = 0x007a_f430;
const OLD_FILE_VERSION_LIMIT: u32 = 0x0101_8a90;
const OLD_WORLD_BLUES_NAME: u32 = 0x0101_99e4;
const OPEN_ARCHIVE: u32 = 0x00af_4be0;
const PATTERN_ESM: u32 = 0x0101_8824;
const PATTERN_ESP: u32 = 0x0101_881c;
const PERCENT_SCALE: u32 = 0x0101_7a40;
const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const PROPERTY_CAST: u32 = 0x0065_3270;
const READ_CHUNK_HEADER: u32 = 0x0047_2d30;
const READ_FILE: u32 = 0x00fd_f080;
const READ_FORM_HEADER: u32 = 0x0047_2bc0;
const READ_HEADER_STATUS: u32 = 0x0047_1400;
const READ_STREAM: u32 = 0x0300_0100;
const RECORD_FLAG_COMPRESSED: u32 = 0x0004_0000;
const RECORD_TAG_01187014: u32 = 0x0118_7014;
const RECORD_TAG_01187020: u32 = 0x0118_7020;
const RECORD_TAG_011873C8: u32 = 0x0118_73c8;
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
const REFERENCE_CREATE: u32 = 0x0056_4480;
const REFERENCE_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const REFERENCE_GET_PARENT_CELL: u32 = 0x008d_6f30;
const REFERENCE_GET_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_HAS_CONTAINER: u32 = 0x0055_d310;
const REFERENCE_MUST_PERSIST: u32 = 0x0056_5260;
const REFERENCE_SET_LOCATION: u32 = 0x0057_5830;
const REFERENCE_SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const REFERENCE_SET_PERSISTS: u32 = 0x0056_5480;
const REFERENCE_SET_ROTATION: u32 = 0x0057_5700;
const REFERENCE_STEP_564C60: u32 = 0x0056_4c60;
const REFERENCE_STEP_564E00: u32 = 0x0056_4e00;
const REGION_DATA_MANAGER_CONSTRUCT: u32 = 0x004f_3660;
const REGION_LIST_CONSTRUCT: u32 = 0x004f_6320;
const REGISTER_ACTOR_VALUES: u32 = 0x0066_f260;
const RELEASE_FILE: u32 = 0x0048_3710;
const RENAME: u32 = 0x00ec_862c;
const SAVE_LOAD_ACTIVE: u32 = 0x0047_c850;
const SAVE_LOAD_ANNOUNCE: u32 = 0x0086_32a0;
const SAVE_LOAD_GAME_SINGLETON: u32 = 0x011d_e45c;
const SAVE_LOAD_TICK: u32 = 0x0086_1ea0;
const SAVE_RECORD_COUNTER: u32 = 0x011c_40a8;
const SCALAR_DELETE: u32 = 0x0046_01a0;
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_GUARD_CLOSE: u32 = 0x0040_4ee0;
const SCOPE_GUARD_OPEN: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const SCRIPT_EFFECT_CONSTRUCT: u32 = 0x0040_7020;
const SCRIPT_EFFECT_STEP: u32 = 0x0040_9060;
const SEEK_FROM_END: u32 = 0x010a_2488;
const SEEN: u32 = CONFIG + 0x100;
const SETTING_011C3F80: u32 = 0x011c_3f80;
const SETTING_011C3FA8: u32 = 0x011c_3fa8;
const SETTING_011C3FD4: u32 = 0x011c_3fd4;
const SETTING_011C4054: u32 = 0x011c_4054;
const SETTING_011C4060: u32 = 0x011c_4060;
const SETTING_011C4080: u32 = 0x011c_4080;
const SETTING_SKIP_ICON_CHECK: u32 = 0x011c_3f98;
const SETTING_SKIP_MODEL_CHECK: u32 = 0x011c_408c;
const SETTING_VALUE: u32 = 0x0040_8d60;
const SET_FLAG_01202DF0: u32 = 0x0044_ada0;
const SET_LOADING_TEXT: u32 = 0x0070_3c00;
const SET_SOUND_FILE: u32 = 0x0048_9100;
const SKIP_TO_NEXT_CHUNK: u32 = 0x0047_26f0;
const SKY_CONSTRUCT: u32 = 0x0063_9d40;
const SKY_SET_CURRENT_CLIMATE: u32 = 0x0063_c8f0;
const SNPRINTF: u32 = 0x0040_6d00;
const SOUND_GENERATE_DEFAULT_OBJECTS: u32 = 0x005e_3600;
const SPLIT_PATH_S: u32 = 0x00ec_7f1e;
const SPRINTF: u32 = 0x00ec_623a;
const STEP_61A040: u32 = 0x0061_a040;
const STRCAT_S: u32 = 0x0040_6d50;
const STRCPY_S: u32 = 0x0040_6d30;
const STRICMP: u32 = 0x0040_4dc0;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const STRING_COMPARE_N: u32 = 0x0045_64f0;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_COPY_S: u32 = 0x0040_6d30;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_LENGTH: u32 = 0x0044_a670;
const STUB_RETURNS_ZERO: u32 = 0x0047_3880;
const SUMMARY_SET: u32 = 0x0043_8390;
const SWAP_U16: u32 = 0x0040_7a90;
const SWAP_U32: u32 = 0x0040_1080;
const SWAP_WORD: u32 = 0x0040_1080;
const TAG_FILE_HEADER: u32 = 0x3453_4554;
const TAG_GROUP: u32 = TAG_HEADER_ONLY;
const TAG_HEADER_ONLY: u32 = 0x5055_5247;
const TAG_OTHER_HEADER_ONLY: u32 = 0x5055_5248;
const TAG_RECORD: u32 = 0x5252_4552;
const TES_CLEAN_UP_UNUSED_TEXTURES: u32 = 0x0045_2490;
const TES_EXTENSION: u32 = 0x0101_9dd8;
const TES_GET_FACE_COUNT: u32 = 0x0045_6670;
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURE_INFO: u32 = 0x0055_85e0;
const TEXTURE_SET_CREATE_NULL: u32 = 0x0059_3140;
const TEXTURE_TYPE_DESCRIPTOR: u32 = 0x0118_3218;
const TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const THREAD_FILE_MAP_BEGIN: u32 = 0x004b_9ba0;
const THREAD_FILE_MAP_CLEAR: u32 = 0x0043_8af0;
const THREAD_FILE_MAP_CONSTRUCT: u32 = 0x0047_44a0;
const THREAD_FILE_MAP_LOOKUP: u32 = 0x0085_3130;
const THREAD_FILE_MAP_NEXT: u32 = 0x006b_7f20;
const THREAD_FILE_MAP_SET_AT: u32 = 0x0084_4700;
const TIME_SCALE_VALUE: u32 = 0x0101_8f5c;
const TLS_FLAG_WORD: u32 = 0x294;
const TOPIC_INFO_CONSTRUCT: u32 = 0x0061_ccd0;
const TOPIC_INFO_LIST_FUNCTION: u32 = 0x0061_f360;
const TYPE_FROM_FORM_TAG: u32 = 0x0048_6890;
const UPDATE_BSA: u32 = 0x0101_8804;
const WARNING_COUNT: u32 = 0x0043_b2b0;
const WEAPON_GET_CURRENT_AMMO: u32 = 0x0052_5980;
const WEATHER_CONSTRUCT: u32 = 0x0058_07f0;
const WEATHER_LIST_ACCESSOR: u32 = 0x0043_6aa0;
const WEATHER_MAKE_DEFAULT: u32 = 0x0058_1c00;
const WORLD_GET_EXT_CELL_DATA: u32 = 0x0058_5940;
const WORLD_SPACE_LIST_ACCESSOR: u32 = 0x0046_0140;
const WORLD_STEP_5857B0: u32 = 0x0058_57b0;
const WORLD_STEP_589F50: u32 = 0x0058_9f50;
const WORLD_TYPE_WORD: u32 = 0x0118_7314;
const WORLD_UNLOAD_CELL: u32 = 0x0058_5e00;
const RECORD_CALLS: &[u32] = &[
    MAKE_PATH_S,
    0x0040_1000,
    0x0040_1030,
    0x0040_1080,
    0x0040_1170,
    0x0040_1460,
    0x0040_1660,
    0x0040_1680,
    0x0040_3550,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3d30,
    0x0040_4a70,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_5430,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_6d90,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_fe20,
    0x0040_ff60,
    0x0041_0220,
    0x0041_41e0,
    0x0041_69d0,
    0x0041_81e0,
    0x0041_8520,
    0x0041_8600,
    0x0041_8630,
    0x0041_8770,
    0x0041_8800,
    0x0041_aeb0,
    0x0041_aed0,
    0x0041_d390,
    0x0041_faf0,
    0x0042_0a60,
    0x0042_1400,
    0x0042_26e0,
    0x0042_5fd0,
    0x0042_cde0,
    0x0042_ce10,
    0x0042_fa20,
    0x0042_fa40,
    0x0043_1920,
    0x0043_b2b0,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_b9d0,
    0x0043_d410,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_0d80,
    0x0044_4850,
    0x0044_a670,
    0x0044_ada0,
    0x0044_ddc0,
    0x0045_0b40,
    0x0045_0b80,
    0x0045_11e0,
    0x0045_12a0,
    0x0045_2490,
    0x0045_64f0,
    0x0045_6670,
    0x0045_6a20,
    0x0045_afb0,
    0x0045_d930,
    0x0045_d950,
    0x0045_df10,
    0x0045_df40,
    0x0045_df70,
    0x0045_dfa0,
    0x0045_dfc0,
    0x0046_0090,
    0x0046_00b0,
    0x0046_00d0,
    0x0046_0140,
    0x0046_01a0,
    0x0046_01d0,
    0x0046_03b0,
    0x0046_0fd0,
    0x0046_1010,
    0x0046_1030,
    0x0046_1050,
    0x0046_1090,
    0x0046_10b0,
    0x0046_1170,
    0x0046_11b0,
    0x0046_11d0,
    0x0046_11f0,
    0x0046_1210,
    0x0046_1230,
    0x0046_1250,
    0x0046_12b0,
    0x0046_1300,
    0x0046_1780,
    0x0046_17b0,
    0x0046_1bc0,
    0x0046_2230,
    0x0046_2270,
    0x0046_2d40,
    0x0046_2e10,
    0x0046_2e60,
    0x0046_2e80,
    0x0046_2ea0,
    0x0046_2ec0,
    0x0046_4df0,
    0x0046_4f30,
    0x0046_4fc0,
    0x0046_5110,
    0x0046_7bb0,
    0x0046_7bd0,
    0x0046_94c0,
    0x0046_94e0,
    0x0046_95a0,
    0x0046_9860,
    0x0046_a010,
    0x0046_a060,
    0x0046_a330,
    0x0046_dcc0,
    0x0046_dce0,
    0x0046_dd00,
    0x0046_e850,
    0x0046_e880,
    0x0046_e8c0,
    0x0046_e8e0,
    0x0046_e910,
    0x0046_eb00,
    0x0046_eb20,
    0x0046_eb40,
    0x0046_eb60,
    0x0046_eb80,
    0x0046_eba0,
    0x0046_ebd0,
    0x0046_ebf0,
    0x0046_f070,
    0x0046_f0c0,
    0x0046_f310,
    0x0046_faf0,
    0x0046_fd30,
    0x0046_fe90,
    0x0046_feb0,
    0x0046_ffb0,
    0x0047_0000,
    0x0047_0040,
    0x0047_00a0,
    0x0047_00d0,
    0x0047_0200,
    0x0047_0470,
    0x0047_0710,
    0x0047_0b90,
    0x0047_0bb0,
    0x0047_0c70,
    0x0047_0ca0,
    0x0047_1110,
    0x0047_1130,
    0x0047_1400,
    0x0047_1840,
    0x0047_1850,
    0x0047_1870,
    0x0047_1a10,
    0x0047_1ad0,
    0x0047_1c20,
    0x0047_1c50,
    0x0047_1ca0,
    0x0047_1d00,
    0x0047_1d60,
    0x0047_1de0,
    0x0047_1e10,
    0x0047_1e60,
    0x0047_1f70,
    0x0047_1f80,
    0x0047_20a0,
    0x0047_20d0,
    0x0047_2100,
    0x0047_2380,
    0x0047_2620,
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_27d0,
    0x0047_2890,
    0x0047_3110,
    0x0047_3210,
    0x0047_3250,
    0x0047_32d0,
    0x0047_32f0,
    0x0047_3310,
    0x0047_33a0,
    0x0047_3640,
    0x0047_3660,
    0x0047_36c0,
    0x0047_3880,
    0x0047_3930,
    0x0047_3960,
    0x0047_3a10,
    0x0047_3d00,
    0x0047_3d20,
    0x0047_3d70,
    0x0047_3d90,
    0x0047_3f00,
    0x0047_3f20,
    0x0047_44a0,
    0x0047_4790,
    0x0047_53d0,
    0x0047_9570,
    0x0047_c850,
    0x0047_cdb0,
    0x0047_ce10,
    0x0047_d1a0,
    0x0048_1110,
    0x0048_1150,
    0x0048_1230,
    0x0048_3710,
    0x0048_3720,
    0x0048_3870,
    0x0048_39c0,
    0x0048_44f0,
    0x0048_46a0,
    0x0048_4a70,
    0x0048_4ab0,
    0x0048_4b40,
    0x0048_4f50,
    0x0048_6890,
    0x0048_9100,
    0x0048_cee0,
    0x0048_f200,
    0x0049_c680,
    0x004b_9ba0,
    0x004b_fba0,
    0x004d_2480,
    0x004f_d3e0,
    0x0050_ebf0,
    0x0051_02b0,
    0x0052_6340,
    0x0052_b780,
    0x0053_3120,
    0x0053_40e0,
    0x0053_6d80,
    0x0054_0720,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_70a0,
    0x0054_af40,
    0x0054_da00,
    0x0054_ddd0,
    0x0054_de80,
    0x0055_08b0,
    0x0055_1480,
    0x0055_1620,
    0x0055_16c0,
    0x0055_7760,
    0x0055_9450,
    0x0055_d310,
    0x0056_4480,
    0x0056_4c60,
    0x0056_4e00,
    0x0056_4eb0,
    0x0056_5260,
    0x0056_53d0,
    0x0056_5480,
    0x0056_fa00,
    0x0057_5690,
    0x0057_5700,
    0x0057_cbe0,
    0x0058_2c20,
    0x0058_5e00,
    0x0058_7550,
    0x0058_7ff0,
    0x0058_9f50,
    0x0058_b850,
    0x0058_d680,
    0x005b_5e40,
    0x005d_43c0,
    0x005e_53a0,
    0x005f_36f0,
    0x0061_8580,
    0x0061_a040,
    0x0061_f360,
    0x0062_4700,
    0x0063_f7b0,
    0x0065_3270,
    0x0065_8930,
    0x0066_f260,
    0x0068_15c0,
    0x0068_eb80,
    0x006b_5c30,
    0x006b_7f20,
    0x006e_cd40,
    0x0070_3c00,
    0x0070_ec90,
    0x0072_6070,
    0x0072_6c60,
    0x0076_b610,
    0x007a_f430,
    0x0082_56d0,
    0x0084_4700,
    0x0084_e3a0,
    0x0085_3130,
    0x0086_ff70,
    0x0087_1dc0,
    0x0087_7a30,
    0x0089_05f0,
    0x0089_1170,
    0x008a_1710,
    0x008d_0360,
    0x008d_6f30,
    0x008d_8ac0,
    0x0094_df60,
    0x0096_1f30,
    0x0096_a2d0,
    0x0096_d470,
    0x0097_40a0,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_a040,
    0x00a5_ecb0,
    0x00aa_13e0,
    0x00af_4be0,
    0x00af_f0b0,
    0x00af_f240,
    0x00af_fc60,
    0x00b0_0260,
    0x00b0_0650,
    0x00b4_3fe0,
    0x00b5_eeb0,
    0x00ec_43fb,
    0x00ec_4835,
    0x00ec_623a,
    0x00ec_62c0,
    0x00ec_85e3,
    0x00ec_862c,
    0x0040_9060,
    0x0043_fa80,
    0x0046_1820,
    0x0046_2d80,
    0x0047_0650,
    0x0047_3180,
    0x0047_3830,
    0x004b_ddd0,
    0x0054_6970,
    0x0054_6fb0,
    0x005f_65d0,
    0x005f_d460,
    0x0086_1ea0,
    0x0086_32a0,
];

fn file_access_hook(e: &mut Engine, arguments: &[u32]) -> Option<u32> {
    if arguments.len() == 2 {
        let _ = e.mem.u8(arguments[0] + 0x20);
    }
    Some(0)
}
type Appended = Rc<RefCell<Vec<(u32, u32)>>>;
type ScriptedForm = (u32, u32, u32);
struct ScriptedFile {
    forms: Vec<ScriptedForm>,
    current: usize,

    chunks: Vec<u32>,
    chunk: usize,
}
#[derive(Default)]
struct ScanLog {
    added: Vec<(u32, u32)>,
    appended: Vec<(u32, u32)>,
    removed_items: Vec<(u32, u32)>,
    summary: Option<(u32, Vec<u8>)>,
    nam_path: Option<Vec<u8>>,
    created: Vec<u32>,
}
struct ScanEnv {
    this: Ptr<TESDataHandler>,
    old_file: u32,
    directory: u32,
    file_time_order: Rc<RefCell<i32>>,
    old_file_present: Rc<RefCell<bool>>,
    header_status: Rc<RefCell<u32>>,
}
struct ReferenceWorld {
    cast_result: Rc<RefCell<u32>>,
    parent_cell: Rc<RefCell<u32>>,
    preferred_cell: Rc<RefCell<u32>>,
    found_cell: Rc<RefCell<u32>>,
    must_persist: Rc<RefCell<bool>>,
    save_flag: Rc<RefCell<bool>>,
    reference: u32,
}
struct Reader {
    file: u32,
    cursor: Rc<RefCell<usize>>,
}
struct Probe {
    object: u32,
}
struct Placement {
    this: Ptr<TESDataHandler>,
    position: u32,
    rotation: u32,
}
struct ModelWorld {
    form: u32,
}
fn accept_groups_with_offset_above(e: &mut Engine, limit: u32) {
    e.register_double(FAKE_SLOT_A, move |e, a| {
        ret((e.mem.u32(a[1] + 0x18) > limit) as u32)
    });
}

fn add_engine(e: &mut Engine) -> (Ptr<TESDataHandler>, Appended) {
    let this = handler_engine(e);
    e.register_double(FORM_GET_TYPE, |e, a| handler_ret(e.mem.u8(a[0] + 4) as u32));
    let appended: Appended = Rc::default();
    let shared = appended.clone();
    e.register_double(LIST_ADD, move |e, a| {
        shared.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    (this, appended)
}

fn build_list(e: &mut Engine, items: &[u32]) -> u32 {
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

fn c_string(e: &mut Engine, handler_text: &str) -> u32 {
    let at = e.mem.alloc(handler_text.len() as u32 + 1);
    e.mem.set_cstr(at, handler_text.as_bytes());
    at
}

fn calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(called, _)| *called == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn calls_to(log: &[(u32, Vec<u32>)], addr: u32) -> Vec<Vec<u32>> {
    log.iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, args)| args.clone())
        .collect()
}

fn cell(e: &mut Engine, interior: bool) -> u32 {
    let cell = e.mem.alloc(0x40);
    e.mem.set_u8(cell + 0x24, interior as u8);
    cell
}

fn compressed_file(e: &mut Engine, length: u32, data: Vec<u8>) -> Ptr<TESFile> {
    let (file, _) = open_file(e);
    set_tag(e, file, TAG_RECORD, length, RECORD_FLAG_COMPRESSED);
    serve_reads(e, data);
    file
}

fn copy_c_string(e: &mut Engine, destination: u32, handler_text: &[u8]) {
    e.mem.set_cstr(destination, handler_text);
}

fn current_form(file: Ptr<TESFile>) -> Ptr<Form> {
    file.at(TESFile::m_currentform)
}

fn default_objects_engine(e: &mut Engine, found: bool) -> Ptr<TESDataHandler> {
    let this = handler_engine(e);
    for page in [0x011c_3000, 0x011c_c000, 0x0101_8000] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (GAME_YEAR_VALUE, 77.0f32),
        (GAME_MONTH_VALUE, 7.0),
        (GAME_DAY_VALUE, 17.0),
        (GAME_HOUR_VALUE, 12.0),
        (TIME_SCALE_VALUE, 30.0),
    ] {
        e.mem.set_f32(address, value);
    }
    let object_list = e.mem.alloc(0x10);
    e.set(this, TESDataHandler::pObjectList, Ptr::new(object_list));
    let table = vec![0x0351_0000u32; 0x140];
    let table: Vec<u32> = table
        .iter()
        .enumerate()
        .map(|(i, base)| base + 4 * i as u32)
        .collect();
    e.put_vtable(0x0350_0000, &table);
    for slot in (0..0x500u32).step_by(4) {
        e.register_double(0x0351_0000 + slot, |_, _| handler_ret(0));
    }
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| {
        handler_ret(e.mem.alloc(a[0].max(0x100)))
    });
    let mut constructors: Vec<u32> = [
        0x005f_c680u32,
        0x0051_b140,
        GLOBAL_FORM_CONSTRUCT,
        WEATHER_CONSTRUCT,
        CLIMATE_CONSTRUCT,
        LIST_FORM_CONSTRUCT,
        MESSAGE_FORM_CONSTRUCT,
        IMAGE_SPACE_CONSTRUCT,
        IMAGE_SPACE_MODIFIER_CONSTRUCT,
        SCRIPT_EFFECT_CONSTRUCT,
        COMBAT_STYLE_CONSTRUCT,
    ]
    .to_vec();
    constructors.extend([
        0x004fabf0,
        0x0051d770,
        0x005fc050,
        0x005104f0,
        0x005104f0,
        0x005effc0,
        0x005effc0,
        0x0057eba0,
        0x0051b140,
        0x0051a6a0,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x005173e0,
        0x0051b140,
        0x0051b140,
        0x0051b140,
        0x0051_a6a0,
        0x0051_60f0,
        0x0051_d770,
        0x0060_1170,
    ]);
    for constructor in constructors {
        e.register_double(constructor, |e, a| {
            for offset in [0u32, 0x30, 0x3c, 0x48] {
                e.mem.set_u32(a[0] + offset, 0x0350_0000);
            }
            handler_ret(a[0])
        });
    }
    e.register_double(SKY_CONSTRUCT, |_, a| handler_ret(a[0]));
    e.register_double(FORM_BY_ID, move |_, _| {
        handler_ret(if found { 0x1234 } else { 0 })
    });
    e.register_double(DYNAMIC_CAST, |_, a| handler_ret(a[0]));
    e.register_double(STRING_LENGTH, |_, _| handler_ret(0));
    let manager = object_with(e, 0x0352_0000, &[(0x14, 0x0352_1000)]);
    e.register_double(0x0352_1000, |_, _| handler_ret(0));
    e.register_double(DEFAULT_OBJECT_MANAGER_INSTANCE, move |_, _| {
        handler_ret(manager)
    });
    do_nothing(
        e,
        &[
            SCOPE_ENTER,
            SCOPE_LEAVE,
            REGISTER_ACTOR_VALUES,
            CAMERA_PATH_CREATE_DEFAULT,
            SET_SOUND_FILE,
            LIST_ADD,
            OBJECT_LIST_ADD,
            LIST_REMOVE_ITEM,
            EDITOR_ID_MAP_ADD,
            STEP_61A040,
            FACTION_SET_RANK_NAME_STEP,
            FACTION_STEP_5FD460,
            FORM_STEP_484AB0,
            WEATHER_MAKE_DEFAULT,
            CLIMATE_MAKE_DEFAULT,
            SKY_SET_CURRENT_CLIMATE,
            IMAGE_SPACE_STEP,
            IMAGE_SPACE_MODIFIER_STEP,
            MAGIC_SYSTEM_GENERATE_DEFAULT_OBJECTS,
            SOUND_GENERATE_DEFAULT_OBJECTS,
            IMPACT_DATA_SET_CREATE_DEFAULT,
            EQUIP_TYPE_GENERATE_DEFAULT_MENU_ICONS,
            BODY_PART_DATA_GENERATE_DEFAULT,
            TEXTURE_SET_CREATE_NULL,
            ENCOUNTER_ZONE_CREATE_NO_ZONE,
            SCRIPT_EFFECT_STEP,
        ],
    );

    for accessor in [
        0x0046_0ff0u32,
        0x0043_c490,
        0x0046_11b0,
        0x0045_a730,
        FACTION_LIST_ACCESSOR,
        GLOBAL_LIST_ACCESSOR,
        WEATHER_LIST_ACCESSOR,
        CLIMATE_LIST_ACCESSOR,
        LIST_FORM_LIST_ACCESSOR,
        MESSAGE_FORM_LIST_ACCESSOR,
        IMAGE_SPACE_LIST_ACCESSOR,
        IMAGE_SPACE_MODIFIER_LIST_ACCESSOR,
        COMBAT_STYLE_LIST_ACCESSOR,
    ] {
        e.register_double(accessor, |_, a| handler_ret(a[0] + 0x10));
    }
    let world_list = e.mem.alloc(8);
    e.mem.set_u32(world_list, 0x5555);
    e.register_double(WORLD_SPACE_LIST_ACCESSOR, move |_, _| {
        handler_ret(world_list)
    });
    e.register_double(LIST_HEAD_ITEM, |_, a| handler_ret(a[0]));
    this
}

fn do_nothing(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn engine(e: &mut Engine) {
    start_log(e);
    for page in [
        0x0101_9000,
        0x0101_a000,
        0x010a_2000,
        0x0118_6000,
        0x0118_7000,
        0x011c_3000,
        0x011f_6000,
        CONFIG,
        FAKE_VTABLE,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(RECORD_TAG_01187014, TAG_FILE_HEADER);
    e.set_global(RECORD_TAG_01187020, TAG_HEADER_ONLY);
    e.set_global(RECORD_TAG_011873C8, TAG_OTHER_HEADER_ONLY);
    e.set_global(DEFAULT_BUFFER_SIZE, 0x4000u32);
    e.set_global(DEFAULT_HEADER_VERSION, 1.34f32);
    e.set_global(FALLBACK_HEADER_VERSION, 0.85f32);
    e.set_global(EXPECTED_HEADER_VERSION, 0.85f64);
    e.mem.set_cstr(TES_EXTENSION, b".tes");
    e.mem.set_u32(CONFIG_READY, 1);
    e.mem.set_u32(CONFIG_SIZE, 0x1234);

    e.register_double(LIST_ITEM_SLOT, |_, a| ret(a[0]));
    e.register_double(LIST_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(LIST_REMOVE_HEAD, |e, a| {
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
    e.register_double(LIST_CLEAR, |_, _| Ret::default());
    e.register_double(LIST_DESTRUCT, |_, _| Ret::default());
    e.register_double(LIST_CONSTRUCT, |_, _| Ret::default());
    e.register_double(STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(STRCPY_S, |e, a| e.call(0x00ec_65a6, &a[..3]));
    e.register_double(STRCAT_S, |e, a| e.call(0x00ec_6bd2, &a[..3]));
    e.register_double(SNPRINTF, |e, a| {
        let name = e.mem.cstr(a[3]);
        e.mem.set_cstr(a[0], &name);
        Ret::default()
    });
    e.register_double(STRICMP, |e, a| e.call(0x00ec_68e4, &a[..2]));
    e.register_double(FILE_NAME, |_, a| ret(a[0] + 0x20));
    e.register_double(SWAP_U32, |e, a| {
        let value = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], value.swap_bytes());
        ret(value.swap_bytes())
    });
    e.register_double(SWAP_U16, |e, a| {
        let value = e.mem.u16(a[0]);
        e.mem.set_u16(a[0], value.swap_bytes());
        ret(value.swap_bytes() as u32)
    });
    e.register_double(FORM_HEADER_SIZE, |_, _| ret(0x18));
    e.register_double(FREE_DECOMPRESSED_FORM, |_, _| Ret::default());
    e.register_double(ALWAYS_TRUE, |_, _| ret(1));

    e.register_double(FIND_FIRST_FILE, |e, a| {
        let path = e.mem.cstr(a[0]);
        if path.ends_with(b"Fallout.esm") {
            e.mem.set_u32(a[1] + 0x1c, 0);
            e.mem.set_u32(a[1] + 0x20, 0x1000);
            ret(5)
        } else if path.ends_with(b"Mod.tes") {
            ret(7)
        } else {
            ret(INVALID_HANDLE)
        }
    });
    e.register_double(FIND_CLOSE, |_, _| ret(1));
    e.register_double(GET_LAST_ERROR, |_, _| ret(5));
    e.register_double(FORMAT_MESSAGE, |e, a| {
        let text = e.mem.alloc(8);
        e.mem.set_cstr(text, b"boom");
        e.mem.set_u32(a[4], text);
        ret(4)
    });
    e.register_double(LOCAL_FREE, |_, _| Ret::default());
    e.register_double(LSTRCPY, |e, a| e.call(0x00ec_6370, &a[..2]));
    e.register_double(LSTRCAT, |e, a| e.call(0x00ec_6bd2, &[a[0], 0x104, a[1]]));
    e.register_double(ERRNO, |_, _| ret(CONFIG_ERRNO));

    e.put_vtable(
        FAKE_VTABLE,
        &[
            FAKE_DESTRUCTOR,
            0,
            0,
            0,
            0,
            FAKE_SEEK,
            0,
            0,
            FAKE_OPEN,
            0,
            FAKE_SIZE,
        ],
    );
    e.register_double(FAKE_DESTRUCTOR, |_, _| Ret::default());
    e.register_double(FAKE_SEEK, |e, a| {
        let forced = e.mem.u32(CONFIG_SEEK_RESULT);
        let position = if forced != 0 { forced } else { a[1] };
        e.mem.set_u32(a[0] + 0x38, position);
        e.mem.set_u32(a[0] + 0x150, position);
        Ret::default()
    });
    e.register_double(FAKE_OPEN, |_, _| Ret::default());
    e.register_double(FAKE_SIZE, |e, _| ret(e.mem.u32(CONFIG_SIZE)));
    e.register_double(BSFILE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], FAKE_VTABLE);
        let ready = e.mem.u32(CONFIG_READY);
        e.mem.set_u8(a[0] + 0x2c, ready as u8);
        ret(a[0])
    });
    e.register_double(FILE_IS_READY, |e, a| ret(e.mem.u8(a[0] + 0x2c) as u32));
}

fn engine2(e: &mut Engine) {
    engine(e);
    for page in [0x011c_5000, 0x011d_e000, FORM_VTABLE] {
        e.map(page, 0x1000);
    }
    e.set_global(SEEK_FROM_END, 2u32);
    e.set_global(HIGHEST_HEADER_VERSION, 1.34f32 as f64);
    e.register_double(MUST_ENDIAN_CONVERT, |e, a| {
        ret(e.mem.u8(a[0] + 0x299) as u32)
    });
    e.register_double(CHUNK_HEADER_ENDIAN, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id.swap_bytes());
        let size = e.mem.u16(a[0] + 4);
        e.mem.set_u16(a[0] + 4, size.swap_bytes());
        Ret::default()
    });
    e.register_double(FILE_DIRECTORY, |_, a| ret(a[0] + 0x124));
    e.register_double(TYPE_FROM_FORM_TAG, |_, _| ret(99));
}

fn engine3(e: &mut Engine) {
    engine2(e);
    for page in [0x011c_4000, MAP_VTABLE] {
        e.map(page, 0x1000);
    }
    e.register_double(SCOPE_GUARD_OPEN, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_CLOSE, |_, _| Ret::default());
    e.register_double(ALLOCATE_BLOCK, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(FREE_BLOCK, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(ALLOCATE_POINTERS, |e, a| ret(e.mem.alloc(a[0] * 4)));
    e.register_double(FREE_ARRAY_ELEMENTS, |e, a| e.call(FREE_BLOCK, &a[..1]));
    e.register_double(THREAD_FILE_MAP_CLEAR, |_, _| Ret::default());
    e.put_vtable(MAP_VTABLE, &[MAP_DESTRUCTOR]);
}

fn fake_bsfile(e: &mut Engine) -> Ptr {
    let file = Ptr::new(e.mem.alloc(0x160));
    e.mem.set_u32(file.addr(), FAKE_VTABLE);
    e.mem.set_u8(file.addr() + 0x2c, 1);
    file
}

fn file_named(e: &mut Engine, name: &str) -> u32 {
    let file = e.mem.alloc(0x42c);
    e.mem.set_cstr(file + 0x20, name.as_bytes());
    e.register_double(HANDLER_FILE_NAME, |_, a| handler_ret(a[0] + 0x20));
    file
}

fn form_factory(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let sizes = Rc::new(RefCell::new(Vec::new()));
    for (allocator, name) in [(HANDLER_OPERATOR_NEW, 0u32), (ALIGNED_NEW, 1u32)] {
        let log = sizes.clone();
        e.register_double(allocator, move |e, a| {
            log.borrow_mut().push((name, a[0]));
            handler_ret(e.mem.alloc(a[0]))
        });
    }
    for &(_, _, construct) in FORM_CONSTRUCTORS.iter() {
        e.register_double(construct, |_, a| handler_ret(a[0]));
    }
    sizes
}

fn form_of_type(e: &mut Engine, form_type: u32) -> Ptr {
    let form = Ptr::<()>::new(e.mem.alloc(0x100));
    e.mem.set_u8(form.addr() + 4, form_type as u8);
    form
}

fn form_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr {
    for (offset, function) in slots {
        e.mem.set_u32(FORM_VTABLE + offset, *function);
    }
    let form = Ptr::new(e.mem.alloc(0x20));
    e.mem.set_u32(form.addr(), FORM_VTABLE);
    form
}

fn global_map(e: &mut Engine, entries: Vec<(u32, u32)>) -> u32 {
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, MAP_VTABLE);
    e.set_global(GLOBAL_FILE_MAP, map);
    let walk = entries.clone();
    e.register_double(THREAD_FILE_MAP_BEGIN, move |_, _| {
        ret(if walk.is_empty() { 0 } else { 1 })
    });
    let walk = entries.clone();
    e.register_double(THREAD_FILE_MAP_NEXT, move |e, a| {
        let index = e.mem.u32(a[1]) as usize - 1;
        e.mem.set_u32(a[2], walk[index].0);
        e.mem.set_u32(a[3], walk[index].1);
        let next = if index + 1 < walk.len() { index + 2 } else { 0 };
        e.mem.set_u32(a[1], next as u32);
        Ret::default()
    });
    e.register_double(THREAD_FILE_MAP_LOOKUP, move |e, a| {
        match entries.iter().find(|(key, _)| *key == a[1]) {
            Some((_, file)) => {
                e.mem.set_u32(a[2], *file);
                ret(1)
            }
            None => ret(0),
        }
    });
    map
}

fn group_entry(e: &mut Engine, id: u32) -> u32 {
    let group = e.mem.alloc(0x1c);
    e.mem.set_u32(group, TAG_GROUP);
    e.mem.set_u32(group + 0x18, id);
    group
}

fn group_header(e: &mut Engine, label: u32, group_type: u32) -> u32 {
    let header = e.mem.alloc(0x18);
    e.mem.set_u32(header + 8, label);
    e.mem.set_u32(header + 0xc, group_type);
    header
}

fn handler_build_list(e: &mut Engine, head: u32, items: &[u32]) -> Vec<u32> {
    let mut nodes = vec![head];
    for _ in 1..items.len() {
        nodes.push(e.mem.alloc(8));
    }
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(nodes[i], *item);
        let next = nodes.get(i + 1).copied().unwrap_or(0);
        e.mem.set_u32(nodes[i] + 4, next);
    }
    nodes
}

fn handler_engine(e: &mut Engine) -> Ptr<TESDataHandler> {
    for page in [
        0x011c_5000,
        0x011c_9000,
        0x011c_a000,
        0x011c_b000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    e.new_object::<TESDataHandler>()
}

fn handler_engine2(e: &mut Engine) -> Ptr<TESDataHandler> {
    let this = handler_engine(e);
    for page in [0x011c_3000, 0x011d_d000, 0x0118_7000] {
        e.map(page, 0x1000);
    }
    e.set_global(DATA_HANDLER_SINGLETON, this.addr());
    this
}

fn handler_engine3(e: &mut Engine) -> Ptr<TESDataHandler> {
    let this = handler_engine2(e);
    for page in [0x011c_4000, 0x0101_7000, 0x0101_8000, 0x0118_7000] {
        e.map(page, 0x1000);
    }
    do_nothing(e, &[SCOPE_ENTER, SCOPE_LEAVE]);
    e.mem.set_cstr(BSA_SEARCH_FORMAT, b"Data\\%s*.bsa");
    e.mem.set_cstr(BSA_PATH_FORMAT, b"DATA\\%s");
    e.mem
        .set_cstr(LOADING_FILES_FORMAT, b"Loading Files %d%% (%s)");
    e.set_global(PERCENT_SCALE, 100.0f64);
    e.set_global(OLD_FILE_VERSION_LIMIT, 0.2f64);
    this
}

fn handler_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn handler_text(e: &mut Engine, value: &[u8]) -> u32 {
    let block = e.mem.alloc(value.len() as u32 + 1);
    e.mem.set_cstr(block, value);
    block
}

fn icon_form(e: &mut Engine, form_type: u8, cast_offset: u32, name: &[u8]) -> u32 {
    let form = object_with(e, 0x0344_0000, &[(0x130, 0x0344_1000)]);
    e.mem.set_u8(form + 4, form_type);
    let object = if cast_offset == 0x18 {
        let biped = e.mem.alloc(0x100);
        e.put_vtable(0x0345_0000, &[0x7fff_0000; 8]);
        e.mem.set_u32(0x0345_0000 + 0x18, 0x0345_1000);
        e.mem.set_u32(biped + 0x8c, 0x0345_0000);
        let icon_text = handler_text(e, name);
        e.mem.set_u32(biped + 0x20, icon_text);
        biped
    } else {
        let object = object_with(e, 0x0345_0000, &[(0x18, 0x0345_1000)]);
        if !name.is_empty() {
            let name = handler_text(e, name);
            e.mem.set_u32(object + 0x20, name);
        }
        object
    };
    e.mem.set_u32(form + cast_offset, object);
    form
}

fn icon_vtables(e: &mut Engine) {
    let editor = handler_text(e, b"Ed");
    let directory = handler_text(e, b"Dir\\");
    e.register_double(0x0344_1000, move |_, _| handler_ret(editor));
    e.register_double(0x0345_1000, move |_, _| handler_ret(directory));
}

fn index_setup(e: &mut Engine, names: &[&[u8]], loaded: &[&[u8]]) -> (Ptr<TESFile>, u32, Vec<u32>) {
    let file = new_file(e);
    let name_blocks: Vec<u32> = names.iter().map(|n| text(e, n)).collect();
    let masters = build_list(e, &name_blocks);
    e.mem.write(file.addr() + 0x3ec, &e.mem.bytes(masters, 8));
    e.set(file, TESFile::iMasterCount, names.len() as u32);
    let mut files = Vec::new();
    for name in loaded {
        let other = new_file(e);
        e.mem.set_cstr(other.addr() + 0x20, name);
        files.push(other.addr());
    }
    let list = build_list(e, &files);
    (file, list, files)
}

fn install_barter_accessors(e: &mut Engine) {
    e.register_double(LIST_HEAD_ITEM, |_, a| handler_ret(a[0]));
    e.register_double(HANDLER_LIST_NEXT, |e, a| handler_ret(e.mem.u32(a[0] + 4)));
    e.register_double(ENTRY_GET_OBJECT, |e, a| handler_ret(e.mem.u32(a[0] + 8)));
    e.register_double(REFERENCE_EXTRA_DATA_LIST, |_, a| handler_ret(a[0] + 0x44));
    e.register_double(EXTRA_GET_CONTAINER_CHANGES, |e, a| {
        handler_ret(e.mem.u32(a[0] + 0x10))
    });
    e.register_double(EXTRA_GET_MERCHANT_CONTAINER, |e, a| {
        handler_ret(e.mem.u32(a[0] + 0x20))
    });
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));
    e.register_double(INVENTORY_CHANGES_CONSTRUCT, |_, a| handler_ret(a[0]));
    e.register_double(INVENTORY_CHANGES_COPY_ITEMS, |_, _| handler_ret(0));
    e.register_double(INVENTORY_CHANGES_RUN_SCRIPTS, |_, _| handler_ret(0));
    e.register_double(INVENTORY_CHANGES_CLEAR_ALL, |_, _| handler_ret(0));
}

fn install_file(e: &mut Engine, handle: u32, content: &'static [u8]) {
    e.register_double(CREATE_FILE_A, move |_, _| handler_ret(handle));
    e.register_double(GET_FILE_SIZE, move |_, _| handler_ret(content.len() as u32));
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));
    e.register_double(READ_FILE, move |e, a| {
        e.mem.write(a[1], content);
        e.mem.set_u32(a[3], content.len() as u32);
        handler_ret(1)
    });
    e.register_double(CLOSE_HANDLE, |_, _| handler_ret(1));
    e.register_double(LOG_MESSAGE, |_, _| handler_ret(0));
}

fn install_icon_doubles(
    e: &mut Engine,
    entries: Vec<(u32, u32)>,
    existing: &'static [&'static [u8]],
) {
    e.set_global(ALL_FORMS_MAP, 0xa11u32);
    e.register_double(MAP_FIRST_POSITION, |_, _| handler_ret(1));
    e.register_double(MAP_GET_NEXT, move |e, a| {
        let position = e.mem.u32(a[1]) as usize;
        let (key, form) = entries[position - 1];
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], form);
        let next = if position < entries.len() {
            position as u32 + 1
        } else {
            0
        };
        e.mem.set_u32(a[1], next);
        handler_ret(0)
    });
    e.register_double(FORM_GET_TYPE, |e, a| handler_ret(e.mem.u8(a[0] + 4) as u32));
    e.register_double(FORM_TYPE_LABEL, |_, a| handler_ret(0x7100 + a[0]));
    e.register_double(DYNAMIC_CAST, |e, a| {
        let offset = match a[3] {
            ICON_TYPE_DESCRIPTOR => 0x10,
            TEXTURE_TYPE_DESCRIPTOR => 0x14,
            BIPED_MODEL_TYPE_DESCRIPTOR => 0x18,
            other => panic!("cast to {other:08x}"),
        };
        handler_ret(e.mem.u32(a[0] + offset))
    });
    e.register_double(MODEL_HAS_NAME, |e, a| {
        handler_ret((e.mem.u32(a[0] + 0x20) != 0) as u32)
    });
    e.register_double(ITEM_NAME_TEXT, |e, a| handler_ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });
    e.register_double(BIPED_ICON_TEXT, |e, a| {
        assert_eq!(a[1], 0);
        handler_ret(e.mem.u32(a[0] + 0x20))
    });
    e.register_double(FORMAT_S, |e, a| {
        let mut joined = e.mem.cstr(a[3]);
        joined.extend(e.mem.cstr(a[4]));
        e.mem.set_cstr(a[0], &joined);
        handler_ret(0)
    });
    e.register_double(FILE_FINDER_EXIST, move |e, a| {
        let path = e.mem.cstr(a[0]);
        handler_ret(existing.contains(&path.as_slice()) as u32)
    });
    e.register_double(LOG_MESSAGE, |_, _| handler_ret(0));
}

fn install_settings(e: &mut Engine, on: &[u32]) {
    e.map(0x0300_0000, 0x1000);
    e.register_double(SETTING_VALUE, |_, a| {
        handler_ret(0x0300_0000 + (a[0] & 0xff))
    });
    for setting in on {
        e.mem.set_u8(0x0300_0000 + (setting & 0xff), 1);
    }
}

fn key_array_doubles(e: &mut Engine) {
    e.register_double(KEY_ARRAY_SET_AT_GROW, |e, a| {
        let base = e.mem.u32(a[0] + 4);
        let element = e.mem.u32(a[2]);
        e.mem.set_u32(base + 4 * a[1], element);
        ret(a[1])
    });
    e.register_double(KEY_ARRAY_ELEMENT, |e, a| {
        let base = e.mem.u32(a[0] + 4);
        ret(base + 4 * a[1])
    });
}

fn list_add_head_double(e: &mut Engine) {
    e.register_double(LIST_ADD_HEAD, |e, a| {
        let item = e.mem.u32(a[1]);
        let old = e.mem.u32(a[0]);
        if old != 0 {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, old);
            let next = e.mem.u32(a[0] + 4);
            e.mem.set_u32(node + 4, next);
            e.mem.set_u32(a[0] + 4, node);
        }
        e.mem.set_u32(a[0], item);
        Ret::default()
    });
}

fn list_removals(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let shared = log.clone();
    e.register_double(LIST_REMOVE_ITEM, move |e, a| {
        shared.borrow_mut().push((a[0], e.mem.u32(a[1])));
        handler_ret(1)
    });
    log
}

fn log_writes(e: &mut Engine, answer: u32) -> Rc<RefCell<Vec<Vec<u8>>>> {
    let writes = Rc::new(RefCell::new(Vec::new()));
    let sink = writes.clone();
    e.register_double(BSFILE_WRITE, move |e, a| {
        assert_eq!(e.mem.u32(a[3]), 1);
        assert_eq!(a[4], 1);
        sink.borrow_mut().push(e.mem.bytes(a[1], a[2]));
        ret(if answer == u32::MAX { a[2] } else { answer })
    });
    writes
}

fn model_world(e: &mut Engine, this: Ptr<TESDataHandler>, visits: u32) -> ModelWorld {
    for page in [0x0118_a000, 0x011c_3000, 0x0120_2000] {
        e.map(page, 0x1000);
    }
    let editor_id = handler_text(e, b"EdId");
    let model_path = handler_text(e, b"a\\b.nif");
    let kind_name = handler_text(e, b"Static");
    e.mem.set_u8(MODEL_KIND_TYPES + 3, 0x28);
    e.mem.set_u32(MODEL_KIND_NAMES + 12, kind_name);
    e.register_double(0x0346_0000, move |_, _| handler_ret(editor_id));
    e.register_double(0x0346_0001, |_, _| handler_ret(0));
    e.register_double(0x0346_0002, move |_, _| handler_ret(model_path));
    let form = object_with(
        e,
        0x0346_1000,
        &[(0x130, 0x0346_0000), (0x154, 0x0346_0001)],
    );
    e.mem.set_u8(form + 4, 0x28);
    let model = object_with(e, 0x0346_2000, &[(0x14, 0x0346_0002)]);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list + 4, form);
    e.set(this, TESDataHandler::pObjectList, Ptr::new(list));
    e.register_double(HANDLER_LIST_NEXT, |e, a| handler_ret(e.mem.u32(a[0] + 4)));
    let remaining = Rc::new(RefCell::new(visits));
    e.register_double(OBJECT_NEXT, move |_, _| {
        let mut remaining = remaining.borrow_mut();
        if *remaining == 0 {
            *remaining = visits;
        }
        *remaining -= 1;
        handler_ret(if *remaining == 0 { 0 } else { form })
    });
    e.register_double(FORM_FLAG_BIT_5_AT_8, |e, a| {
        handler_ret((e.mem.u32(a[0] + 8) & 0x20 != 0) as u32)
    });
    e.register_double(FORM_GET_TYPE, |e, a| handler_ret(e.mem.u8(a[0] + 4) as u32));
    e.register_double(DYNAMIC_CAST, move |_, a| {
        handler_ret(match a[3] {
            MODEL_TYPE_DESCRIPTOR => model,
            BOUND_OBJECT_TYPE_DESCRIPTOR => a[0],
            BIPED_MODEL_TYPE_DESCRIPTOR => 0,
            other => panic!("cast to {other:08x}"),
        })
    });
    e.register_double(MODEL_HAS_NAME, |_, _| handler_ret(1));
    e.register_double(FORMAT_S, |e, a| {
        let handler_text = e.mem.cstr(a[3]);
        e.mem.set_cstr(a[0], &handler_text);
        handler_ret(0)
    });
    e.register_double(LOG_MESSAGE, |_, _| handler_ret(0));
    ModelWorld { form }
}

fn named_form(e: &mut Engine, name: &str, id: u32) -> u32 {
    if !e.mem.is_mapped(NAMED_VTABLE) {
        let mut table = vec![0x7fff_0000u32; 0x80];
        table[0x130 / 4] = NAMED_EDITOR_ID;
        e.put_vtable(NAMED_VTABLE, &table);
        e.register_double(NAMED_EDITOR_ID, |e, a| handler_ret(e.mem.u32(a[0] + 0x10)));
    }
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, NAMED_VTABLE);
    e.mem.set_u32(object + 0xc, id);
    let handler_text = c_string(e, name);
    e.mem.set_u32(object + 0x10, handler_text);
    object
}

fn new_file(e: &mut Engine) -> Ptr<TESFile> {
    e.new_object()
}

fn node_with(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
    object_with(e, vtable, slots)
}

fn object_with(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
    let mut table = vec![0x7fff_0000u32; 0x80];
    for &(offset, target) in slots {
        table[offset as usize / 4] = target;
    }
    e.put_vtable(vtable, &table);
    let object = e.mem.alloc(0x80);
    e.mem.set_u32(object, vtable);
    object
}

fn open_file(e: &mut Engine) -> (Ptr<TESFile>, Ptr) {
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    (file, bsfile)
}

fn placement_setup(e: &mut Engine, base_type: u32, reference_answers: &[(u32, u32)]) -> Placement {
    let this = handler_engine3(e);
    let reference = probe_form(e, reference_answers);
    let position = e.mem.alloc(12);
    e.mem.set_f32(position, 8192.0);
    e.mem.set_f32(position + 4, -4096.0);
    e.mem.set_f32(position + 8, 7.5);
    let rotation = e.mem.alloc(12);
    e.mem.set_f32(rotation, 1.0);
    e.mem.set_f32(rotation + 4, 2.0);
    e.mem.set_f32(rotation + 8, 3.0);
    let _base = 0x0000_1234;
    let base_object = 0x0000_5678;
    e.register_double(FORM_GET_TYPE, move |_, _| handler_ret(base_type));
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));
    let object = reference.object;
    for construct in [CHARACTER_CONSTRUCT, CREATURE_CONSTRUCT, REFERENCE_CONSTRUCT] {
        e.register_double(construct, move |_, _| handler_ret(object));
    }
    e.register_double(CELL_IS_INTERIOR, |_, _| handler_ret(1));
    e.register_double(OBJECT_NEXT, move |_, _| handler_ret(base_object));
    e.register_double(FORM_GET_ID, |_, _| handler_ret(0x0100_0001));
    e.register_double(REFERENCE_GET_PARENT_CELL, |_, _| handler_ret(0));
    e.register_double(REFERENCE_GET_PERSISTS, |_, _| handler_ret(0));
    e.register_double(REFERENCE_MUST_PERSIST, |_, _| handler_ret(0));
    e.register_double(REFERENCE_STEP_564E00, |_, _| handler_ret(0));
    e.register_double(DESTRUCTIBLE_CHECK, |_, _| handler_ret(0));
    e.register_double(DYNAMIC_CAST, |_, _| handler_ret(0));
    e.register_double(TES_IS_CELL_LOADED, |_, _| handler_ret(0));
    e.register_double(FLOAT_TO_INT, |_, a| {
        handler_ret(f32::from_bits(a[0]) as i32 as u32)
    });
    e.set_global(TES_SINGLETON, 0x5000u32);
    do_nothing(
        e,
        &[
            REFERENCE_SET_OBJECT_REFERENCE,
            REFERENCE_SET_LOCATION,
            REFERENCE_SET_ROTATION,
            REFERENCE_SET_PERSISTS,
            REFERENCE_STEP_564C60,
            CELL_ADD_REFERENCE,
            CELL_REMOVE_REFERENCE,
            FORM_SET_DESTRUCTIBLE,
            FORM_SET_FIRE_OFF,
        ],
    );
    Placement {
        this,
        position,
        rotation,
    }
}

fn probe_form(e: &mut Engine, answers: &[(u32, u32)]) -> Probe {
    let vtable = e.mem.alloc(0x600);
    let base = vtable;
    for slot in (0..0x600u32).step_by(4) {
        e.mem.set_u32(vtable + slot, base + slot);
        let answer = answers
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, v)| *v)
            .unwrap_or((slot == 0x20) as u32);
        e.register_double(base + slot, move |_, _| handler_ret(answer));
    }
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    Probe { object }
}

fn publish_current_form(e: &mut Engine, file: u32, script: &ScriptedFile) {
    let (kind, label, extra) = script
        .forms
        .get(script.current)
        .copied()
        .unwrap_or((0, 0, 0));
    e.mem.set_u32(file + 0x240, kind);
    e.mem.set_u32(file + 0x248, label);
    e.mem.set_u32(file + 0x24c, extra);
}

fn reader_setup(e: &mut Engine, records: &[(u32, u32)]) -> (Ptr<TESDataHandler>, Reader) {
    let this = handler_engine3(e);
    let file = file_named(e, "Plugin.esp");
    real_format(e);
    real_ftol2(e);
    e.set_global(LOAD_FORM_TOTAL, 10u32);
    e.set_global(LOAD_FORM_DONE, 0u32);
    let records: Vec<(u32, u32)> = records.to_vec();
    let cursor = Rc::new(RefCell::new(0usize));
    let set_header = {
        let records = records.clone();
        move |e: &mut Engine, file: u32, index: usize| {
            if let Some(&(_, word)) = records.get(index) {
                e.mem.set_u32(file + 0x240 + 0xc, word);
            }
        }
    };
    set_header(e, file, 0);
    let (types, at) = (records.clone(), cursor.clone());
    e.register_double(FILE_GET_RECORD_TYPE, move |_, _| {
        handler_ret(types[*at.borrow()].0)
    });
    let (count, at, header) = (records.len(), cursor.clone(), set_header.clone());
    e.register_double(FILE_NEXT_FORM, move |e, a| {
        *at.borrow_mut() += 1;
        let index = *at.borrow();
        header(e, a[0], index);
        handler_ret((index < count) as u32)
    });
    let (at, header) = (cursor.clone(), set_header);
    e.register_double(FILE_SKIP_GROUP, move |e, a| {
        *at.borrow_mut() += 1;
        let index = *at.borrow();
        header(e, a[0], index);
        handler_ret(1)
    });
    e.register_double(FILE_OPEN, |_, _| handler_ret(1));
    e.register_double(FILE_CLOSE, |_, _| handler_ret(1));
    e.register_double(FILE_GET_FORM_ID, |e, a| {
        handler_ret(e.mem.u32(a[0] + 0x24c))
    });
    e.register_double(FORM_ID_CHECK, |_, a| {
        handler_ret((a[0] != 0 && a[0] <= 0x7ff) as u32)
    });
    real_lists(e);
    let (types, at) = (records.clone(), cursor.clone());
    e.register_double(FORM_GET_TYPE, move |_, _| {
        handler_ret(types[*at.borrow()].0)
    });
    do_nothing(e, &[FORM_STEP_483870, FORM_STEP_483720]);
    e.register_double(FILE_GET_MASTER, |_, _| handler_ret(1));
    e.register_double(FILE_GET_ACTIVE, |_, _| handler_ret(0));
    e.register_double(FORM_BY_ID, |_, _| handler_ret(0));
    e.register_double(FORM_SET_FLAG_BIT_0, |_, _| handler_ret(0));
    e.set_global(SAVE_LOAD_GAME_SINGLETON, 0u32);
    (this, Reader { file, cursor })
}

fn real_format(e: &mut Engine) {
    e.register_double(FORMAT_S, |e, a| {
        let format = e.mem.cstr(a[2]);
        let mut out = Vec::new();
        let mut next = 3;
        let mut i = 0;
        while i < format.len() {
            if format[i] == b'%' {
                i += 1;
                match format[i] {
                    b's' => {
                        out.extend(e.mem.cstr(a[next]));
                        next += 1;
                    }
                    b'd' => {
                        out.extend((a[next] as i32).to_string().into_bytes());
                        next += 1;
                    }
                    other => out.push(other),
                }
            } else {
                out.push(format[i]);
            }
            i += 1;
        }
        e.mem.set_cstr(a[0], &out);
        handler_ret(out.len() as u32)
    });
}

fn real_ftol2(e: &mut Engine) {
    e.register_double(FTOL2, |_, a| {
        let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
        handler_ret(value as i32 as u32)
    });
}

fn real_lists(e: &mut Engine) {
    e.register_double(LIST_HEAD_ITEM, |_, a| handler_ret(a[0]));
    e.register_double(HANDLER_LIST_NEXT, |e, a| handler_ret(e.mem.u32(a[0] + 4)));
    e.register_double(HANDLER_LIST_IS_EMPTY, |e, a| {
        handler_ret((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32)
    });
}

fn real_string_compare(e: &mut Engine) {
    e.register_double(STRING_COMPARE, |e, a| {
        let x = e.mem.cstr(a[0]).to_ascii_lowercase();
        let y = e.mem.cstr(a[1]).to_ascii_lowercase();
        handler_ret(x.cmp(&y) as i32 as u32)
    });
}

fn record_setup(e: &mut Engine, record_type: u32) -> (Ptr<TESDataHandler>, u32) {
    let this = handler_engine3(e);
    let file = file_named(e, "Plugin.esp");
    e.mem.set_u32(file + 0x24c, 0x0100_0abc);
    e.register_double(FILE_GET_RECORD_TYPE, move |_, _| handler_ret(record_type));
    e.register_double(FILE_GET_FORM_ID, |e, a| {
        handler_ret(e.mem.u32(a[0] + 0x24c))
    });
    e.register_double(FILE_GET_MASTER, |_, _| handler_ret(0));
    e.register_double(FILE_GET_ACTIVE, |_, _| handler_ret(0));
    e.register_double(FORM_BY_ID, |_, _| handler_ret(0));
    e.register_double(FORM_SET_FLAG_BIT_0, |_, _| handler_ret(0));

    e.register_double(FORM_GET_TYPE, move |_, _| handler_ret(record_type));
    do_nothing(e, &[FORM_STEP_483870, FORM_STEP_483720]);
    (this, file)
}

fn record_stream(e: &mut Engine, records: Vec<(u32, u32)>) -> Ptr<TESFile> {
    let mut next = 0;
    e.register_double(READ_FORM_HEADER, move |e, a| {
        let (tag, id) = records[next.min(records.len() - 1)];
        next += 1;
        e.mem.set_u32(a[0] + 0x240, tag);
        e.mem.set_u32(a[0] + 0x244, 0x20);
        e.mem.set_u32(a[0] + 0x248, 0);
        e.mem.set_u32(a[0] + 0x24c, id);
        ret((tag != 0) as u32)
    });
    e.register_double(READ_CHUNK_HEADER, |_, _| Ret::default());
    e.register_double(GET_TES_CHUNK, |_, _| Ret::default());
    let (file, _) = open_file(e);
    e.set(file, TESFile::m_filesize, 0x1000);
    e.set(file, TESFile::bHasGroups, true);
    file
}

fn recording_double(e: &mut Engine, target: u32) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let shared = log.clone();
    e.register_double(target, move |_, a| {
        shared
            .borrow_mut()
            .push((a[0], a.get(1).copied().unwrap_or(0)));
        Ret::default()
    });
    log
}

fn reference_block(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
    let reference = e.mem.alloc(0x400);
    let mut table = vec![0x7fff_0000u32; 0x100];
    for &(offset, target) in slots {
        table[offset as usize / 4] = target;
    }
    e.put_vtable(vtable, &table);
    e.mem.set_u32(reference, vtable);
    reference
}

fn reference_setup(
    e: &mut Engine,
    record_type: u32,
    parent_cell: u32,
    load_result: u32,
) -> (Ptr<TESDataHandler>, u32, Probe, Probe) {
    let (this, file) = record_setup(e, record_type);
    let reference = probe_form(e, &[(0x20, load_result), (0x1f4, 0x7777)]);
    let base = probe_form(e, &[]);
    let sub_vtable = e.mem.alloc(8);
    let parent = parent_cell;
    e.register_double(0x0320_0000, move |_, _| handler_ret(parent));
    e.mem.set_u32(sub_vtable, 0x0320_0000);
    e.mem.set_u32(reference.object + 0x18, sub_vtable);
    let (reference_object, base_object) = (reference.object, base.object);
    e.register_double(OBJECT_NEXT, move |_, a| {
        handler_ret(if a[0] == reference_object {
            base_object
        } else {
            0
        })
    });
    e.register_double(REFERENCE_CREATE, move |_, _| handler_ret(reference_object));
    e.register_double(FORM_HAS_FLAG_BIT_5, |_, _| handler_ret(0));
    e.register_double(REFERENCE_GET_PARENT_CELL, |_, _| handler_ret(0));
    e.register_double(REFERENCE_GET_PERSISTS, |_, _| handler_ret(0));
    e.register_double(CELL_IS_PERSISTENT, |_, _| handler_ret(0));
    do_nothing(e, &[CELL_ADD_REFERENCE, CELL_REMOVE_REFERENCE]);
    e.set_global(SAVE_LOAD_GAME_SINGLETON, 0u32);
    (this, file, reference, base)
}

fn reference_world(e: &mut Engine) -> ReferenceWorld {
    let mut world = ReferenceWorld {
        cast_result: Rc::default(),
        parent_cell: Rc::default(),
        preferred_cell: Rc::default(),
        found_cell: Rc::default(),
        must_persist: Rc::default(),
        save_flag: Rc::default(),
        reference: 0,
    };
    let position = e.mem.alloc(12);
    e.mem.set_f32(position, 1.5);
    e.mem.set_f32(position + 4, -2.5);
    e.register_double(0x0042_5fd0, |e, a| {
        handler_ret(e.mem.u8(a[0] + 0x24) as u32 & 1)
    });
    let shared = world.cast_result.clone();
    e.register_double(DYNAMIC_CAST, move |_, _| handler_ret(*shared.borrow()));
    let shared = world.parent_cell.clone();
    e.register_double(0x008d_6f30, move |_, _| handler_ret(*shared.borrow()));
    let shared = world.preferred_cell.clone();
    e.register_double(0x005f_36f0, move |_, _| handler_ret(*shared.borrow()));
    e.register_double(0x004f_d3e0, |_, a| {
        assert_eq!(a.len(), 1);
        handler_ret(0x77)
    });
    let shared = world.found_cell.clone();
    e.register_double(0x0046_1bc0, move |_, _| handler_ret(*shared.borrow()));
    let shared = world.must_persist.clone();
    e.register_double(
        0x0056_5260,
        move |_, _| handler_ret(*shared.borrow() as u32),
    );
    let shared = world.save_flag.clone();
    e.register_double(
        0x0056_4e00,
        move |_, _| handler_ret(*shared.borrow() as u32),
    );
    do_nothing(e, &[0x0054_8230, 0x0056_5480, 0x0056_4eb0]);
    world.reference = object_with(e, 0x7100_4000, &[(0x1f4, 0x7000_01f4)]);
    e.register_double(0x7000_01f4, move |_, _| handler_ret(position));
    world
}

fn register_owned_constructors(e: &mut Engine) {
    for addr in [
        OBJECT_LIST_CONSTRUCT,
        REGION_LIST_CONSTRUCT,
        REGION_DATA_MANAGER_CONSTRUCT,
        IDLE_MANAGER_CONSTRUCT,
        CAMERA_PATH_MANAGER_CONSTRUCT,
    ] {
        e.register_double(addr, |_, a| handler_ret(a[0]));
    }
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn scan_engine(
    e: &mut Engine,
    forms: Vec<ScriptedForm>,
    chunks: Vec<u32>,
) -> (Ptr<TESDataHandler>, u32, Rc<RefCell<ScriptedFile>>) {
    let this = handler_engine2(e);
    e.set_global(GROUP_TYPE_WORD, 1u32);
    e.set_global(WORLD_TYPE_WORD, 2u32);
    e.set_global(CELL_TYPE_WORD, 3u32);
    do_nothing(e, &[SCOPE_ENTER, SCOPE_LEAVE, FILE_CLOSE]);
    e.set(this, TESDataHandler::iNumCompile, 1);
    let file = e.mem.alloc(0x400);
    e.mem
        .set_u32(this.at(TESDataHandler::pFileIndex).addr(), file);
    e.register_double(FILE_GET_OPTIMIZED, |_, _| handler_ret(0));
    e.register_double(FILE_OPEN, |_, _| handler_ret(1));
    real_string_compare(e);
    let script = Rc::new(RefCell::new(ScriptedFile {
        forms,
        current: 0,
        chunks,
        chunk: 0,
    }));
    publish_current_form(e, file, &script.borrow());

    for addr in [FILE_NEXT_FORM, FILE_SKIP_GROUP] {
        let shared = script.clone();
        e.register_double(addr, move |e, a| {
            let mut script = shared.borrow_mut();
            script.current += 1;
            script.chunk = 0;
            publish_current_form(e, a[0], &script);
            handler_ret((script.current < script.forms.len()) as u32)
        });
    }
    let shared = script.clone();
    e.register_double(FILE_GET_CHUNK_ID, move |_, _| {
        let script = shared.borrow();
        handler_ret(script.chunks.get(script.chunk).copied().unwrap_or(0))
    });
    let shared = script.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        let mut script = shared.borrow_mut();
        script.chunk += 1;
        handler_ret((script.chunk < script.chunks.len()) as u32)
    });
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));
    e.register_double(HANDLER_OPERATOR_DELETE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(HANDLER_MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register_double(FILE_CHUNK_SIZE, |_, _| handler_ret(4));
    e.register_double(FILE_MUST_ENDIAN_CONVERT, |_, _| handler_ret(0));
    e.register_double(COORDS_INIT, |_, a| handler_ret(a[0]));

    e.register_double(FILE_GET_INDEX_FILE, |_, _| handler_ret(0x777));
    e.register_double(FILE_COMPILE_INDEX, |_, a| {
        handler_ret(if a[0] == 0x777 { 5 } else { 0 })
    });
    e.register_double(FORM_BY_ID, |_, a| handler_ret(a[0] + 0x1000_0000));
    e.register_double(DYNAMIC_CAST, |_, a| handler_ret(a[0] ^ 0x00ff_0000));

    e.register_double(FILE_GET_CHUNK_DATA, |e, a| {
        if a[2] == 0 {
            e.mem.set_cstr(a[1], b"Name");
        } else {
            e.mem.set_u32(a[1], 5);
            e.mem.set_u32(a[1] + 4, -3i32 as u32);
        }
        Ret::default()
    });
    (this, file, script)
}

fn scan_env(e: &mut Engine) -> ScanEnv {
    let this = handler_engine2(e);
    e.map(0x0101_8000, 0x1000);
    e.mem.set_cstr(PATTERN_ESM, b"*.esm");
    e.mem.set_cstr(PATTERN_ESP, b"*.esp");
    e.mem.set_cstr(UPDATE_BSA, b"Update.bsa");
    e.mem.set_cstr(NAM_PATH_FORMAT, b"%s%s.NAM");
    real_lists(e);
    let log = Rc::new(RefCell::new(ScanLog::default()));
    let file_time_order = Rc::new(RefCell::new(-1));
    let old_file_present = Rc::new(RefCell::new(true));
    let header_status = Rc::new(RefCell::new(0u32));
    do_nothing(
        e,
        &[
            SCOPE_ENTER,
            SCOPE_LEAVE,
            FILE_CLOSE,
            HANDLER_FIND_CLOSE,
            BSFILE_DESTRUCT,
            FILE_SET_FLAG_BIT_2,
            OPEN_ARCHIVE,
            FILE_GEN_INDEX_TABLE,
            HANDLER_BSFILE_CONSTRUCT,
            FILE_DESTRUCT,
            HANDLER_OPERATOR_DELETE,
        ],
    );
    e.register_double(STRING_COPY_S, |e, a| {
        let handler_text = e.mem.cstr(a[2]);
        copy_c_string(e, a[0], &handler_text);
        Ret::default()
    });
    e.register_double(LSTRCPY_A, |e, a| {
        let handler_text = e.mem.cstr(a[1]);
        copy_c_string(e, a[0], &handler_text);
        handler_ret(a[0])
    });
    e.register_double(LSTRCAT_A, |e, a| {
        let mut handler_text = e.mem.cstr(a[0]);
        handler_text.extend(e.mem.cstr(a[1]));
        copy_c_string(e, a[0], &handler_text);
        handler_ret(a[0])
    });
    let present = old_file_present.clone();
    e.register_double(FIND_FIRST_FILE_A, move |e, a| {
        let path = e.mem.cstr(a[0]);
        if path.ends_with(b"*.esm") {
            e.mem.set_u32(a[1] + FIND_DATA_SIZE_LOW, 100);
            e.mem.set_u32(a[1] + FIND_DATA_SIZE_HIGH, 0);
            copy_c_string(e, a[1] + FIND_DATA_FILE_NAME, b"New.esm");
            handler_ret(0x41)
        } else if path.ends_with(b"*.esp") || (path.ends_with(b"Old.esm") && !*present.borrow()) {
            handler_ret(HANDLER_INVALID_HANDLE)
        } else {
            handler_ret(0x42)
        }
    });
    e.register_double(HANDLER_FILE_NAME, |_, a| handler_ret(a[0] + 0x20));
    e.register_double(FIND_NEXT_FILE_A, |_, _| handler_ret(0));
    e.register_double(GET_LIST_FILE, |_, _| handler_ret(0));
    let status = header_status.clone();
    e.register_double(FILE_OPEN_HEADER, move |_, _| handler_ret(*status.borrow()));
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));
    let shared = log.clone();
    e.register_double(FILE_CONSTRUCT, move |e, a| {
        let name = e.mem.cstr(a[2]);
        let path = e.mem.cstr(a[1]);
        copy_c_string(e, a[0] + 0x20, &name);
        copy_c_string(e, a[0] + 0x124, &path);
        e.mem.set_u8(a[0] + 0x3f0, name.ends_with(b".esm") as u8);
        shared.borrow_mut().created.push(a[0]);
        handler_ret(a[0])
    });
    e.register_double(SPLIT_PATH_S, |e, a| {
        let name = e.mem.cstr(a[0]);
        let dot = name.iter().rposition(|c| *c == b'.').unwrap();
        copy_c_string(e, a[5], &name[..dot]);
        copy_c_string(e, a[7], &name[dot..]);
        handler_ret(0)
    });
    let shared = log.clone();
    e.register_double(FORMAT_S, move |e, a| {
        let mut handler_text = e.mem.cstr(a[3]);
        handler_text.extend(e.mem.cstr(a[4]));
        handler_text.extend_from_slice(b".NAM");
        copy_c_string(e, a[0], &handler_text);
        shared.borrow_mut().nam_path = Some(handler_text);
        handler_ret(0)
    });
    e.register_double(BSFILE_EXIST, |_, _| handler_ret(1));
    e.register_double(BSFILE_FLAG_2C, |_, _| handler_ret(1));

    e.register_double(HANDLER_BSFILE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 8, READ_STREAM);
        handler_ret(a[0])
    });
    e.register_double(READ_STREAM, |e, a| {
        copy_c_string(e, a[1], b"Summary");
        handler_ret(7)
    });
    let shared = log.clone();
    e.register_double(SUMMARY_SET, move |e, a| {
        shared.borrow_mut().summary = Some((a[0], e.mem.cstr(a[1])));
        handler_ret(a[0])
    });
    e.register_double(IS_DLC_PACKAGE_NAME, |_, _| handler_ret(2));
    e.register_double(FILE_GET_MASTER, |e, a| {
        handler_ret(e.mem.u8(a[0] + 0x3f0) as u32)
    });
    let order = file_time_order.clone();
    e.register_double(COMPARE_FILE_TIME, move |_, _| {
        handler_ret(*order.borrow() as u32)
    });
    let shared = log.clone();
    e.register_double(LIST_ADD, move |e, a| {
        let item = e.mem.u32(a[1]);
        shared.borrow_mut().added.push((a[0], item));
        Ret::default()
    });
    let shared = log.clone();
    e.register_double(LIST_APPEND, move |e, a| {
        let item = e.mem.u32(a[1]);
        shared.borrow_mut().appended.push((a[0], item));
        Ret::default()
    });
    let shared = log.clone();
    e.register_double(LIST_REMOVE_ITEM, move |e, a| {
        let item = e.mem.u32(a[1]);
        shared.borrow_mut().removed_items.push((a[0], item));
        Ret::default()
    });

    e.register_double(HANDLER_LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next + 4));
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        Ret::default()
    });
    e.register_double(FILE_FINDER_EXIST, |_, _| handler_ret(1));
    e.register_double(FILE_INDEX_COUNT, |_, _| handler_ret(0));
    e.register_double(FILE_GET_INDEX_FILE, |_, _| handler_ret(0));
    let old_file = e.mem.alloc(0x430);
    copy_c_string(e, old_file + 0x20, b"Old.esm");
    copy_c_string(e, old_file + 0x124, DIRECTORY.as_bytes());
    e.mem.set_u8(old_file + 0x3f0, 1);
    handler_build_list(e, this.at(TESDataHandler::listFiles).addr(), &[old_file]);
    let directory = c_string(e, DIRECTORY);
    ScanEnv {
        this,
        old_file,
        directory,
        file_time_order,
        old_file_present,
        header_status,
    }
}

fn serve_reads(e: &mut Engine, data: Vec<u8>) {
    let mut position = 0usize;
    e.register_double(BSFILE_READ, move |e, a| {
        let count = (a[2] as usize).min(data.len() - position);
        e.mem.write(a[1], &data[position..position + count]);
        position += count;
        ret(count as u32)
    });
}

fn set_chunk(e: &mut Engine, file: Ptr<TESFile>, size: u32) {
    e.set(file, TESFile::m_actualChunkSize, size);
}

fn set_groups(e: &mut Engine, file: Ptr<TESFile>, groups: &[u32]) {
    let head = build_list(e, groups);
    e.mem.write(file.addr() + 0x290, &e.mem.bytes(head, 8));
}

fn set_name(e: &mut Engine, file: Ptr<TESFile>, path: &[u8], name: &[u8]) {
    e.mem.set_cstr(file.addr() + 0x124, path);
    e.mem.set_cstr(file.addr() + 0x20, name);
}

fn set_tag(e: &mut Engine, file: Ptr<TESFile>, tag: u32, length: u32, flags: u32) {
    let form = current_form(file);
    e.set(form, Form::form, tag);
    e.set(form, Form::length, length);
    e.set(form, Form::flags, flags);
}

fn size_check_setup(e: &mut Engine, name: &[u8], low: u32, high: u32) -> Ptr<TESFile> {
    let file = new_file(e);
    let master = text(e, name);
    let masters = build_list(e, &[master]);
    let recorded = e.mem.alloc(8);
    e.mem.set_u32(recorded, low);
    e.mem.set_u32(recorded + 4, high);
    let sizes = build_list(e, &[recorded]);
    e.mem.write(file.addr() + 0x3ec, &e.mem.bytes(masters, 8));
    e.mem.write(file.addr() + 0x3f4, &e.mem.bytes(sizes, 8));
    file
}

fn start_log(e: &mut Engine) {
    e.call_log = Some(Vec::new());
}

fn stream_file(e: &mut Engine, record_flags: &'static [u32]) -> Ptr<TESFile> {
    let mut next = 0;
    e.register_double(READ_FORM_HEADER, move |e, a| {
        let flags = record_flags[next.min(record_flags.len() - 1)];
        next += 1;
        e.mem.set_u32(a[0] + 0x240, TAG_RECORD);
        e.mem.set_u32(a[0] + 0x244, 0x20);
        e.mem.set_u32(a[0] + 0x248, flags);
        ret(1)
    });
    e.register_double(READ_CHUNK_HEADER, |_, _| Ret::default());
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::m_filesize, 0x1000);
    set_tag(e, file, TAG_RECORD, 0x20, 0);
    file
}

fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let block = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(block, s);
    block
}

fn toft_after(e: &mut Engine, first_type: u32) -> (Ptr<TESDataHandler>, Reader, Probe) {
    let (this, reader) = reader_setup(
        e,
        &[
            (first_type, 0),
            (FORM_TYPE_TOFT, 0x1100),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    let form = probe_form(e, &[]);
    let object = form.object;
    e.register_double(FORM_BY_ID, move |_, _| handler_ret(object));
    e.mem.set_u32(reader.file + 0x264, 0x100);
    (this, reader, form)
}

fn unload_engine(
    e: &mut Engine,
    interior: bool,
    clearing: bool,
    object_test: bool,
) -> (Ptr<TESDataHandler>, u32) {
    let this = handler_engine2(e);
    e.set_global(OBJECT_011DDF38, 0x3300u32);
    e.set_global(PLAYER_SINGLETON, 0x4400u32);
    do_nothing(
        e,
        &[
            SET_FLAG_01202DF0,
            CELL_DETACH,
            OBJECT_011E0E80_STEP,
            CELL_SET_BYTE_26,
            CELL_UNLOAD_STEP_1,
            CELL_UNLOAD_STEP_2,
            CELL_SET_LOWEST_PROCESS,
            CELL_SET_PROCESS_FLAG,
            LAND_UNLOAD_VERTICES,
            CELL_UNLOAD_STEP_3,
            CELL_UNLOAD_STEP_4,
            WORLD_UNLOAD_CELL,
        ],
    );
    e.register_double(FORM_HAS_FLAG_BIT_5, |_, _| handler_ret(0));
    e.register_double(OBJECT_011DDF38_TEST, move |_, _| {
        handler_ret(object_test as u32)
    });

    let mut remaining = 2;
    e.register_double(CELL_GET_LOWEST_PROCESS, move |_, _| {
        let reported = remaining > 0;
        if reported {
            remaining -= 1;
        }
        handler_ret(reported as u32)
    });
    e.register_double(HANDLER_IS_CLEARING_DATA, move |_, _| {
        handler_ret(clearing as u32)
    });
    e.register_double(PLAYER_IS_SLEEPING_OR_RESTING, |_, _| handler_ret(0));
    e.register_double(CELL_IS_INTERIOR, move |_, _| handler_ret(interior as u32));
    e.register_double(CELL_GET_LAND, |_, _| handler_ret(0x5500));
    e.register_double(CELL_GET_WORLD_SPACE, |_, _| handler_ret(0x6600));
    let cell = e.mem.alloc(0x100);
    (this, cell)
}

fn weapon_barter(e: &mut Engine, worn: bool) -> (Ptr<TESDataHandler>, u32, u32, u32) {
    let this = handler_engine(e);
    install_barter_accessors(e);
    let reference = reference_block(e, 0x0349_0000, &[(0x100, 0x0349_1000)]);
    e.register_double(0x0349_1000, |_, _| handler_ret(1));
    e.register_double(REFERENCE_GET_PARENT_CELL, |_, _| handler_ret(0xce11));
    e.register_double(CELL_STEP_54B260, |_, _| handler_ret(0));
    let ammo = 0x0a_44;
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 4, 3);
    e.mem.set_u32(entry + 8, ammo);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, entry);
    let barter = e.mem.alloc(0x20);
    e.mem.set_u32(barter, node);
    e.set(this, TESDataHandler::pBarterContainer, Ptr::new(barter));
    let extra = e.mem.alloc(0x20);
    let extra_node = e.mem.alloc(8);
    e.mem.set_u32(extra_node, extra);
    e.register_double(LIST_FIRST_NODE, move |_, a| {
        handler_ret(if a[0] == entry { extra_node } else { 0 })
    });
    e.register_double(FORM_GET_TYPE, |_, _| handler_ret(0x29));
    e.register_double(ACTOR_GET_CURRENT_WEAPON, |_, _| handler_ret(0x4444));
    e.register_double(WEAPON_GET_CURRENT_AMMO, |_, _| handler_ret(0x0a_44));
    e.register_double(EXTRA_GET_ORIGINAL_REFERENCE, move |_, _| {
        handler_ret(reference)
    });
    e.register_double(EXTRA_GET_COUNT, |_, _| handler_ret(2));
    e.register_double(ENTRY_SET_COUNT, |_, _| handler_ret(0));
    e.register_double(HANDLER_LIST_IS_EMPTY, |_, _| handler_ret(0));
    e.register_double(ENTRY_GET_WORN, move |_, _| handler_ret(worn as u32));
    (this, reference, entry, barter)
}

fn world_forms() -> Vec<ScriptedForm> {
    vec![
        (1, 0x1111, 0),
        (1, 2, 0),
        (2, 0, 0x0100_0aaa),
        (3, 0, 0x0100_0bbb),
    ]
}

fn zlib_doubles(e: &mut Engine, init: i32, inflate: i32, unpacked: &'static [u8]) {
    e.register_double(INFLATE_INIT, move |e, a| {
        for i in 0..14 {
            let word = e.mem.u32(a[0] + 4 * i);
            e.mem.set_u32(SEEN + 0x40 + 4 * i, word);
        }
        ret(init as u32)
    });
    e.register_double(INFLATE, move |e, a| {
        for i in 0..14 {
            let word = e.mem.u32(a[0] + 4 * i);
            e.mem.set_u32(SEEN + 4 * i, word);
        }
        let output = e.mem.u32(a[0] + 0x0c);
        e.mem.write(output, unpacked);
        ret(inflate as u32)
    });
    e.register_double(INFLATE_END, |_, _| Ret::default());
}

fn prepare_decal_count_is_a_bit_field(e: &mut Engine, stage: u32) -> Vec<u32> {
    let property = e.mem.alloc(0x40);
    e.mem.set_u16(property + 0x18, 0xf5a7);
    if stage == 0 {
        return args![property].to_vec();
    }

    e.call(0x0046_ebd0, &args![property]);
    if stage == 1 {
        return args![property, 0xff00u32, 0x28u32].to_vec();
    }

    e.call(0x0046_ebf0, &args![property, 0xff00u32, 0x28u32]);
    args![property, 0x000fu32, 0u32].to_vec()
}

fn prepare_leading_bits_0(e: &mut Engine) -> Vec<u32> {
    let byte = e.mem.alloc(4);
    e.mem.set_u8(byte, 0u8);
    args![byte].to_vec()
}

fn prepare_leading_bits_1(e: &mut Engine) -> Vec<u32> {
    let byte = e.mem.alloc(4);
    e.mem.set_u8(byte, 1u8);
    args![byte].to_vec()
}

fn prepare_leading_bits_2(e: &mut Engine) -> Vec<u32> {
    let byte = e.mem.alloc(4);
    e.mem.set_u8(byte, 15u8);
    args![byte].to_vec()
}

fn prepare_leading_bits_3(e: &mut Engine) -> Vec<u32> {
    let byte = e.mem.alloc(4);
    e.mem.set_u8(byte, 245u8);
    args![byte].to_vec()
}

fn prepare_leading_bits_4(e: &mut Engine) -> Vec<u32> {
    let byte = e.mem.alloc(4);
    e.mem.set_u8(byte, 128u8);
    args![byte].to_vec()
}

fn prepare_classes_and_races_are_sorted_by_name(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(LIST_HEAD_ITEM, |_, a| handler_ret(a[0]));
    e.register_double(HANDLER_LIST_NEXT, |e, a| handler_ret(e.mem.u32(a[0] + 4)));
    e.register_double(ITEM_NAME_TEXT, |e, a| handler_ret(e.mem.u32(a[0] + 0x1c)));
    e.register_double(LIST_COUNT, |e, a| {
        let mut count = 0;
        let mut node = a[0];
        while node != 0 && e.mem.u32(node) != 0 {
            count += 1;
            node = e.mem.u32(node + 4);
        }
        handler_ret(count)
    });
    e.register_double(MBSICMP, |e, a| {
        let first = e.mem.cstr(a[0]).to_ascii_lowercase();
        let second = e.mem.cstr(a[1]).to_ascii_lowercase();
        handler_ret(match first.cmp(&second) {
            std::cmp::Ordering::Less => -1i32 as u32,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })
    });
    e.register_double(LIST_STORE_ITEM, |e, a| {
        let item = e.mem.u32(a[1]);
        if item != 0 {
            e.mem.set_u32(a[0], item);
        }
        handler_ret(0)
    });

    let build = |e: &mut Engine, head: u32, names: &[&[u8]]| -> Vec<u32> {
        let mut items = Vec::new();
        let mut node = head;
        for (i, name) in names.iter().enumerate() {
            let item = e.mem.alloc(0x40);
            let handler_text = handler_text(e, name);

            e.mem.set_u32(item + 0x1c, handler_text);
            e.mem.set_u32(node, item);
            if i + 1 < names.len() {
                let next = e.mem.alloc(8);
                e.mem.set_u32(node + 4, next);
                node = next;
            }
            items.push(item);
        }
        items
    };
    let _ = build(e, this.addr() + 0x80, &[b"b", b"C", b"a"]);
    let _ = build(e, this.addr() + 0x60, &[b"z", b"Y"]);

    e.register_double(ITEM_NAME_TEXT, |e, a| handler_ret(e.mem.u32(a[0] + 4)));
    args![this].to_vec()
}

fn prepare_record_loader_does_not_check_the_form_type_when_the_id_is_unknown(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, file) = record_setup(e, 0x59);

    e.register_double(FORM_ID_CHECK, |_, _| handler_ret(0));
    e.register_double(FORM_BY_ID, |_, _| panic!("no lookup"));
    let form = probe_form(e, &[]);
    e.register_double(FORM_GET_TYPE, |_, _| panic!("no type check"));
    args![this, file, 1u32, form.object, 0u32].to_vec()
}

fn prepare_reference_record_without_a_cell_is_rejected_unless_allowed(e: &mut Engine) -> Vec<u32> {
    let (this, file, _reference, _) = reference_setup(e, 0x3a, 0, 1);
    start_log(e);

    args![this, file, 0u32, 0u32, 1u32].to_vec()
}

fn prepare_scan_adds_a_new_master_file_at_the_end(e: &mut Engine) -> Vec<u32> {
    let env = scan_env(e);
    let (this, _old_file, directory) = (env.this, env.old_file, env.directory);
    let _ = this.at(TESDataHandler::listFiles).addr();
    start_log(e);
    args![this, directory].to_vec()
}

fn prepare_scan_puts_a_new_file_before_a_listed_one_that_is_not_older(e: &mut Engine) -> Vec<u32> {
    let env = scan_env(e);
    *env.file_time_order.borrow_mut() = 1;
    let (this, directory) = (env.this, env.directory);
    let _ = this.at(TESDataHandler::listFiles).addr();
    args![this, directory].to_vec()
}

fn prepare_scan_compares_the_write_times_of_the_listed_and_the_new_file(
    e: &mut Engine,
) -> Vec<u32> {
    let env = scan_env(e);
    let (this, _old_file, directory) = (env.this, env.old_file, env.directory);
    args![this, directory].to_vec()
}

fn prepare_scan_puts_a_new_master_before_a_listed_plugin(e: &mut Engine) -> Vec<u32> {
    let env = scan_env(e);

    e.mem.set_u8(env.old_file + 0x3f0, 0);
    let (this, directory) = (env.this, env.directory);
    let _ = this.at(TESDataHandler::listFiles).addr();
    args![this, directory].to_vec()
}

fn prepare_scan_removes_listed_files_that_fail_to_open(e: &mut Engine) -> Vec<u32> {
    let env = scan_env(e);
    *env.header_status.borrow_mut() = 2;
    let (this, _old_file, directory) = (env.this, env.old_file, env.directory);
    let _ = this.at(TESDataHandler::listFiles).addr();
    args![this, directory].to_vec()
}

fn prepare_scan_destroys_listed_files_that_are_gone_from_the_disk(e: &mut Engine) -> Vec<u32> {
    let env = scan_env(e);
    *env.old_file_present.borrow_mut() = false;
    let (this, _old_file, directory) = (env.this, env.old_file, env.directory);
    let _ = this.at(TESDataHandler::listFiles).addr();
    args![this, directory].to_vec()
}

fn prepare_scan_moves_the_masters_of_a_master_up_the_list(e: &mut Engine) -> Vec<u32> {
    let env = scan_env(e);

    let asked = Rc::new(RefCell::new(0u32));
    let shared = asked.clone();
    e.register_double(FILE_INDEX_COUNT, move |_, _| {
        *shared.borrow_mut() += 1;
        handler_ret((*shared.borrow() == 1) as u32)
    });
    e.register_double(FILE_GET_INDEX_FILE, |_, _| handler_ret(0x888));
    e.register_double(LIST_CONTAINS, |_, _| handler_ret(1));
    let (this, _old_file, directory) = (env.this, env.old_file, env.directory);
    let _ = this.at(TESDataHandler::listFiles).addr();
    args![this, directory].to_vec()
}

fn prepare_file_for_a_temporary_id(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine3(e);
    if stage == 0 {
        return args![5u32].to_vec();
    }

    e.call(0x0047_4060, &args![5u32]);
    global_map(e, vec![(5, 0x4321)]);
    if stage == 1 {
        return args![5u32].to_vec();
    }

    e.call(0x0047_4060, &args![5u32]);
    args![6u32].to_vec()
}

fn prepare_nth_master_name_counts_from_one(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (file, _, _) = index_setup(e, &[b"A.esm", b"B.esm"], &[]);
    if stage == 0 {
        return args![file, 1u32].to_vec();
    }

    let _ = e.call(0x0047_1a60, &args![file, 1u32]).u32();
    if stage == 1 {
        return args![file, 2u32].to_vec();
    }

    let _ = e.call(0x0047_1a60, &args![file, 2u32]).u32();

    if stage == 2 {
        return args![file, 3u32].to_vec();
    }

    e.call(0x0047_1a60, &args![file, 3u32]);
    if stage == 3 {
        return args![file, 0u32].to_vec();
    }

    e.call(0x0047_1a60, &args![file, 0u32]);
    let (empty, _, _) = index_setup(e, &[], &[]);
    args![empty, 1u32].to_vec()
}

fn prepare_destroying_a_list_deletes_every_item_and_empties_it(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    e.register_double(LIST_IS_EMPTY, |e, a| {
        ret((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32)
    });
    let deleted = Rc::new(RefCell::new(Vec::new()));
    let sink = deleted.clone();
    e.register_double(SCALAR_DELETE, move |_, a| {
        sink.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    let list = build_list(e, &[0x111, 0, 0x222]);
    args![list].to_vec()
}

fn prepare_open_needs_a_directory_and_a_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    let name = text(e, b"Fallout.esm");
    if stage == 0 {
        return args![file, 0u32, name, 1u32, 0u8].to_vec();
    }

    args![file, name, 0u32, 1u32, 0u8].to_vec()
}

fn prepare_open_finds_the_file_and_creates_the_bsfile(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    e.set(file, TESFile::m_uiBufferAllocSize, 0x4000);
    e.set(file, TESFile::m_currentchunkID, CHUNK_ID_HEDR);
    let directory = text(e, b"Data\\");
    let name = text(e, b"Fallout.esm");
    args![file, directory, name, 1u32, 0u8].to_vec()
}

fn prepare_open_reports_missing_files_in_the_error_code(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    let directory = text(e, b"Data\\");
    let with_extension = text(e, b"Mod.esm");
    let missing = text(e, b"Nothing.esm");
    if stage == 0 {
        return args![file, directory, with_extension, 1u32, 0u8].to_vec();
    }

    args![file, directory, missing, 1u32, 0u8].to_vec()
}

fn prepare_open_in_mode_zero_reads_the_header_and_retries_with_the_fallback_version(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    e.register_double(BSFILE_READ, |e, a| {
        e.mem.set_u32(a[1], TAG_FILE_HEADER);
        ret(0x18)
    });
    e.register_double(READ_FORM_HEADER, |e, a| {
        e.mem.set_u32(a[0] + 0x240, TAG_RECORD);
        ret(1)
    });
    e.register_double(TYPE_FROM_FORM_TAG, |_, _| ret(7));

    let mut reads = 0;
    e.register_double(GET_TES_CHUNK, move |e, a| {
        reads += 1;
        let id = if reads == 1 { 0x1234 } else { CHUNK_ID_HEDR };
        e.mem.set_u32(a[0] + 0x258, id);
        Ret::default()
    });
    let file = new_file(e);
    let directory = text(e, b"Data\\");
    let name = text(e, b"Fallout.esm");
    args![file, directory, name, 0u32, 0u8].to_vec()
}

fn prepare_write_flag_forces_mode_one_and_calls_the_stub(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(STUB_RETURNS_ZERO, |_, _| ret(0));
    let file = new_file(e);
    e.set(file, TESFile::m_currentchunkID, CHUNK_ID_HEDR);
    let directory = text(e, b"Data\\");
    let name = text(e, b"Fallout.esm");
    args![file, directory, name, 0u32, 1u8].to_vec()
}

fn prepare_decompressing_inflates_the_record_into_a_new_buffer(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    zlib_doubles(e, 0, 1, b"hello");
    let mut data = 5u32.to_le_bytes().to_vec();
    data.extend_from_slice(&[0xaa; 8]);
    let file = compressed_file(e, 12, data);
    args![file].to_vec()
}

fn prepare_decompressing_swaps_the_size_word_of_a_foreign_file(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    zlib_doubles(e, 0, 1, b"hi");
    let mut data = 2u32.to_be_bytes().to_vec();
    data.extend_from_slice(&[0xaa; 4]);
    let file = compressed_file(e, 8, data);
    e.set(file, TESFile::bMustEndianConvert, true);
    args![file].to_vec()
}

fn prepare_decompressing_skips_records_that_are_not_compressed(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    zlib_doubles(e, 0, 1, b"x");
    let file = compressed_file(e, 12, vec![0; 12]);

    set_tag(e, file, TAG_RECORD, 0, RECORD_FLAG_COMPRESSED);
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_40a0, &args![file]);

    set_tag(e, file, TAG_HEADER_ONLY, 12, RECORD_FLAG_COMPRESSED);
    if stage == 1 {
        return args![file].to_vec();
    }

    e.call(0x0047_40a0, &args![file]);

    set_tag(e, file, TAG_RECORD, 12, 0);
    if stage == 2 {
        return args![file].to_vec();
    }

    e.call(0x0047_40a0, &args![file]);

    set_tag(e, file, TAG_RECORD, 12, RECORD_FLAG_COMPRESSED);
    e.register_double(TYPE_FROM_FORM_TAG, |_, _| ret(0));
    args![file].to_vec()
}

fn prepare_decompressing_reports_a_short_read(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    zlib_doubles(e, 0, 1, b"x");
    let file = compressed_file(e, 12, vec![1, 0, 0, 0, 7]);
    args![file].to_vec()
}

fn prepare_ext_cell_data_of_an_empty_name_is_null_and_zeroes_the_outputs(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine2(e);
    do_nothing(e, &[SCOPE_ENTER, SCOPE_LEAVE]);
    let out = e.mem.alloc(8);
    e.mem.set_u32(out, 5);
    e.mem.set_u32(out + 4, 6);
    let empty = c_string(e, "");
    start_log(e);
    if stage == 0 {
        return args![this, empty, out, out + 4].to_vec();
    }

    let _ = e.call(0x0046_1cf0, &args![this, empty, out, out + 4]);

    args![this, 0u32, out, out + 4].to_vec()
}

fn prepare_ext_cell_data_from_optimized_files_asks_the_world_spaces(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine2(e);
    real_lists(e);
    do_nothing(e, &[SCOPE_ENTER, SCOPE_LEAVE]);
    e.set(this, TESDataHandler::iNumCompile, 2);
    let index = this.at(TESDataHandler::pFileIndex).addr();
    e.mem.set_u32(index, 0);
    e.mem.set_u32(index + 4, 0xf1);
    e.register_double(FILE_GET_OPTIMIZED, |_, a| {
        handler_ret((a[0] == 0xf1) as u32)
    });
    handler_build_list(
        e,
        this.at(TESDataHandler::listWorldSpaces).addr(),
        &[0xd1, 0xd2, 0xd3],
    );

    e.register_double(WORLD_GET_EXT_CELL_DATA, |e, a| {
        if a[0] == 0xd2 {
            e.mem.set_u32(a[2], 11);
            e.mem.set_u32(a[3], 12);
            handler_ret(1)
        } else {
            handler_ret(0)
        }
    });
    let name = c_string(e, "Goodsprings");
    let out = e.mem.alloc(8);
    start_log(e);
    if stage == 0 {
        return args![this, name, out, out + 4].to_vec();
    }

    let _ = e.call(0x0046_1cf0, &args![this, name, out, out + 4]);

    let name = c_string(e, "Nowhere");
    e.register_double(WORLD_GET_EXT_CELL_DATA, |_, _| handler_ret(0));
    args![this, name, out, out + 4].to_vec()
}

fn prepare_ext_cell_data_is_read_from_the_file(e: &mut Engine) -> Vec<u32> {
    let (this, _file, _) = scan_engine(e, world_forms(), vec![CHUNK_EDID, 0x4141, CHUNK_XCLC]);
    let name = c_string(e, "NAME");
    let out = e.mem.alloc(8);
    start_log(e);
    args![this, name, out, out + 4].to_vec()
}

fn prepare_ext_cell_data_swaps_the_coordinates_of_a_file_that_needs_it(e: &mut Engine) -> Vec<u32> {
    let (this, _, _) = scan_engine(e, world_forms(), vec![CHUNK_EDID, CHUNK_XCLC]);
    e.register_double(FILE_MUST_ENDIAN_CONVERT, |_, _| handler_ret(1));
    e.register_double(SWAP_WORD, |e, a| {
        let word = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], word.swap_bytes());
        Ret::default()
    });
    let name = c_string(e, "name");
    let out = e.mem.alloc(8);
    args![this, name, out, out + 4].to_vec()
}

fn prepare_ext_cell_data_of_a_cell_with_another_name_is_null(e: &mut Engine) -> Vec<u32> {
    let (this, _file, _) = scan_engine(e, world_forms(), vec![CHUNK_EDID, CHUNK_XCLC]);
    let name = c_string(e, "Other");
    let out = e.mem.alloc(8);
    start_log(e);
    args![this, name, out, out + 4].to_vec()
}

fn prepare_ext_cell_data_skips_files_that_do_not_open_or_have_no_world_group(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _file, _) = scan_engine(e, vec![(1, 0x1111, 0), (1, 0x2222, 0)], vec![]);
    let name = c_string(e, "Name");
    let out = e.mem.alloc(8);
    start_log(e);
    if stage == 0 {
        return args![this, name, out, out + 4].to_vec();
    }

    e.call(0x0046_1cf0, &args![this, name, out, out + 4]);

    e.register_double(FILE_OPEN, |_, _| handler_ret(0));
    start_log(e);
    args![this, name, out, out + 4].to_vec()
}

fn prepare_ext_cell_data_walks_the_groups_inside_the_world_group(e: &mut Engine) -> Vec<u32> {
    let forms = vec![(1, 2, 0), (1, 0x77, 4), (1, 0x99, 0), (3, 0, 0x0100_0bbb)];
    let (this, _, _script) = scan_engine(e, forms, vec![CHUNK_EDID, CHUNK_XCLC]);
    e.register_double(FORM_TYPE_FROM_STRING, |_, _| handler_ret(0x50));
    let name = c_string(e, "Name");
    let out = e.mem.alloc(8);
    start_log(e);
    args![this, name, out, out + 4].to_vec()
}

fn prepare_index_file_zero_is_the_file_itself(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (file, list, _files) = index_setup(e, &[b"A.esm", b"B.esm"], &[b"A.esm", b"B.esm"]);
    if stage == 0 {
        return args![file, 0u32].to_vec();
    }

    e.call(0x0047_1a10, &args![file, 0u32]);
    if stage == 1 {
        return args![file, 1u32].to_vec();
    }

    e.call(0x0047_1a10, &args![file, 1u32]);
    if stage == 2 {
        return args![file, list, 0u8].to_vec();
    }

    e.call(0x0047_1870, &args![file, list, 0u8]);
    if stage == 3 {
        return args![file, 1u32].to_vec();
    }

    e.call(0x0047_1a10, &args![file, 1u32]);
    if stage == 4 {
        return args![file, 2u32].to_vec();
    }

    e.call(0x0047_1a10, &args![file, 2u32]);
    args![file, 3u32].to_vec()
}

fn prepare_package_name_0(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"DeadMoney");
    args![this, name].to_vec()
}

fn prepare_package_name_1(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"DEADMONEY.esm");
    args![this, name].to_vec()
}

fn prepare_package_name_2(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"deadmoney.esm");
    args![this, name].to_vec()
}

fn prepare_package_name_3(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"HonestHearts.esm");
    args![this, name].to_vec()
}

fn prepare_package_name_4(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"OldWorldBlues.esm");
    args![this, name].to_vec()
}

fn prepare_package_name_5(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"LonesomeRoad.esm");
    args![this, name].to_vec()
}

fn prepare_package_name_6(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"DeadMoneX");
    args![this, name].to_vec()
}

fn prepare_package_name_7(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"Fallout");
    args![this, name].to_vec()
}

fn prepare_package_name_8(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"D");
    args![this, name].to_vec()
}

fn prepare_package_name_9(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"");
    args![this, name].to_vec()
}

fn prepare_package_name_10(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    e.register_double(STRING_LENGTH, |e, a| {
        handler_ret(e.mem.cstr(a[0]).len() as u32)
    });

    e.register_double(STRING_COMPARE_N, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same =
            first.len() >= n && second.len() >= n && first[..n].eq_ignore_ascii_case(&second[..n]);
        handler_ret(if same { 0 } else { 1 })
    });
    for (address, handler_text) in [
        (DEAD_MONEY_NAME, &b"DeadMoney"[..]),
        (HONEST_HEARTS_NAME, b"HonestHearts"),
        (OLD_WORLD_BLUES_NAME, b"OldWorldBlues"),
        (LONESOME_ROAD_NAME, b"LonesomeRoad"),
    ] {
        e.map(address & !0xfff, 0x1000);
        e.mem.set_cstr(address, handler_text);
    }
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"Dxxxxxxxxxxxxxxx");
    args![this, name].to_vec()
}

fn prepare_a_header_version_above_1_34_is_reported(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let file = new_file(e);
    e.set_global(HIGHEST_HEADER_VERSION, 1.34f32 as f64);
    e.set(
        file.at(TESFile::fileHeaderInfo),
        FileHeader::fVersion,
        1.34f32,
    );
    e.register_double(HEADER_VERSION, |e, a| Ret {
        st0: e.mem.f32(a[0] + 0x3dc) as f64,
        ..Ret::default()
    });
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_38a0, &args![file]);

    e.set(
        file.at(TESFile::fileHeaderInfo),
        FileHeader::fVersion,
        1.5f32,
    );
    e.register_double(WARNING_COUNT, |_, _| Ret::default());
    e.register_double(SPRINTF, |e, a| {
        let name = e.mem.cstr(a[2]);
        let mut text = b"File ".to_vec();
        text.extend_from_slice(&name);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    let reported = Rc::new(RefCell::new(Vec::new()));
    let sink = reported.clone();
    e.register_double(LOG, move |e, a| {
        sink.borrow_mut().push(e.mem.cstr(a[0]));
        Ret::default()
    });
    set_name(e, file, b"Data\\", b"New.esm");
    args![file].to_vec()
}

fn prepare_easy_write_reports_a_short_write(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    let data = e.mem.alloc(0x20);
    let _ = log_writes(e, u32::MAX);
    if stage == 0 {
        return args![file, data, 0x20u32].to_vec();
    }

    e.call(0x0047_3110, &args![file, data, 0x20u32]);

    if stage == 1 {
        return args![file, 0u32, 0x20u32].to_vec();
    }

    e.call(0x0047_3110, &args![file, 0u32, 0x20u32]);

    log_writes(e, 0x10);
    args![file, data, 0x20u32].to_vec()
}

fn prepare_key_check_passes_without_a_map_a_key_or_an_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let file = new_file(e);
    if stage == 0 {
        return args![5u32, file].to_vec();
    }

    e.call(0x0047_3ff0, &args![5u32, file]);

    global_map(e, vec![(5, 0x1234)]);
    if stage == 1 {
        return args![0u32, file].to_vec();
    }

    e.call(0x0047_3ff0, &args![0u32, file]);
    if stage == 2 {
        return args![6u32, file].to_vec();
    }

    e.call(0x0047_3ff0, &args![6u32, file]);
    global_map(e, vec![(5, 0)]);
    args![5u32, file].to_vec()
}

fn prepare_key_check_compares_with_the_root_of_the_parent_chain(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let root = new_file(e);
    let leaf = new_file(e);
    e.set(leaf, TESFile::pThreadSafeParent, root.cast());
    global_map(e, vec![(5, root.addr())]);
    if stage == 0 {
        return args![5u32, leaf].to_vec();
    }

    e.call(0x0047_3ff0, &args![5u32, leaf]);
    global_map(e, vec![(5, 0x9999)]);
    if stage == 1 {
        return args![5u32, leaf].to_vec();
    }

    e.call(0x0047_3ff0, &args![5u32, leaf]);
    global_map(e, vec![(5, root.addr())]);
    if stage == 2 {
        return args![5u32, root].to_vec();
    }

    e.call(0x0047_3ff0, &args![5u32, root]);
    global_map(e, vec![(5, leaf.addr())]);
    args![5u32, root].to_vec()
}

fn prepare_get_global_finds_the_global_by_editor_id(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = handler_engine2(e);
    real_lists(e);
    real_string_compare(e);
    let globals = named_form(e, "GameYear", 1);
    let timescale = named_form(e, "TimeScale", 2);
    handler_build_list(
        e,
        this.at(TESDataHandler::listGlobals).addr(),
        &[0, globals, timescale],
    );

    let name = c_string(e, "timescale");
    if stage == 0 {
        return args![this, name].to_vec();
    }

    e.call(0x0046_1700, &args![this, name]);
    let name = c_string(e, "Missing");
    args![this, name].to_vec()
}

fn prepare_get_global_on_an_empty_list_is_null(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine2(e);
    real_lists(e);
    start_log(e);
    let name = c_string(e, "x");
    args![this, name].to_vec()
}

fn prepare_close_does_nothing_when_the_handler_says_not_to(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(HANDLER_FLAG, |_, _| ret(0));
    e.set_global(DATA_HANDLER, 0x1234u32);
    let file = new_file(e);
    args![file].to_vec()
}

fn prepare_close_destroys_the_bsfile_and_closes_the_groups(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(HANDLER_FLAG, |_, _| ret(1));
    e.set_global(DATA_HANDLER, 0x1234u32);
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    args![file].to_vec()
}

fn prepare_close_replaces_the_original_with_the_saved_temporary_file(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(DELETE_SYSTEM_FILE, |_, _| ret(0));
    e.register_double(RENAME, |_, _| ret(0));
    let file = new_file(e);
    set_name(e, file, b"Data\\", b"Mod.esp");
    let locked = fake_bsfile(e);
    e.set(file, TESFile::m_pLockedFile, locked);
    args![file].to_vec()
}

fn prepare_close_without_an_extension_appends_it_to_the_temporary_name(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(DELETE_SYSTEM_FILE, |_, _| ret(0));
    e.register_double(RENAME, |_, _| ret(0));
    let file = new_file(e);
    set_name(e, file, b"Data\\", b"Mod");
    let locked = fake_bsfile(e);
    e.set(file, TESFile::m_pLockedFile, locked);
    args![file].to_vec()
}

fn prepare_close_reports_a_failed_delete(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(DELETE_SYSTEM_FILE, |_, _| ret(1));
    e.register_double(RENAME, |_, _| ret(0));
    e.register_double(NOTE_FAILURE, |_, _| Ret::default());
    let file = new_file(e);
    set_name(e, file, b"Data\\", b"Mod.esp");
    let locked = fake_bsfile(e);
    e.set(file, TESFile::m_pLockedFile, locked);
    args![file].to_vec()
}

fn prepare_close_reports_a_failed_rename(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(DELETE_SYSTEM_FILE, |_, _| ret(0));
    e.register_double(RENAME, |_, _| ret(1));
    e.register_double(NOTE_FAILURE, |_, _| Ret::default());
    let file = new_file(e);
    set_name(e, file, b"Data\\", b"Mod.esp");
    let locked = fake_bsfile(e);
    e.set(file, TESFile::m_pLockedFile, locked);
    args![file].to_vec()
}

fn prepare_set_offset_seeks_and_loads_the_record_there(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(READ_FORM_HEADER, |e, a| {
        e.mem.set_u32(a[0] + 0x240, TAG_RECORD);
        ret(1)
    });
    e.register_double(GET_TES_CHUNK, |_, _| Ret::default());
    e.register_double(TYPE_FROM_FORM_TAG, |_, _| ret(7));
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::m_filesize, 0x1000);
    e.set(file, TESFile::m_formoffset, 8);
    e.set(file, TESFile::m_chunkoffset, 8);
    args![file, 0x200u32].to_vec()
}

fn prepare_set_offset_refuses_the_end_of_the_file(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    e.set(file, TESFile::m_filesize, 0x1000);
    set_tag(e, file, TAG_RECORD, 1, 2);
    args![file, 0x1000u32].to_vec()
}

fn prepare_set_offset_reports_a_failed_seek(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::m_filesize, 0x1000);
    e.mem.set_u32(CONFIG_SEEK_RESULT, u32::MAX);
    args![file, 0x10u32].to_vec()
}

fn prepare_group_check_is_true_for_a_plugin_that_is_not_a_master_and_not_a_save(
    e: &mut Engine,
) -> Vec<u32> {
    let this = handler_engine3(e);
    e.register_double(FILE_GET_MASTER, |_, _| handler_ret(0));
    e.set_global(SAVE_LOAD_GAME_SINGLETON, 0u32);
    let header = group_header(e, 0, 4);
    args![this, 0x7000u32, header].to_vec()
}

fn prepare_group_check_refuses_the_group_types_4_5_and_9(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = handler_engine3(e);
    e.register_double(FILE_GET_MASTER, |_, _| handler_ret(1));
    e.set_global(SAVE_LOAD_GAME_SINGLETON, 0u32);
    for (group_type, _loaded) in [(3u32, true), (4, false), (5, false), (6, true), (9, false)] {
        let header = group_header(e, 0, group_type);
        e.call(0x0046_95a0, &args![this, 0x7000u32, header]);
    }
    if stage == 0 {
        return args![this, 0x7000u32, 0u32].to_vec();
    }

    e.call(0x0046_95a0, &args![this, 0x7000u32, 0u32]);
    e.register_double(FILE_GET_MASTER, |_, _| panic!("a null file is not asked"));
    let header = group_header(e, 0, 8);
    args![this, 0u32, header].to_vec()
}

fn prepare_raw_image_data_is_found_in_the_file(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = handler_engine(e);
    let path = handler_text(e, b"a.nif");

    install_file(e, 5, b"abcdNiRawImageDataxx");
    start_log(e);
    if stage == 0 {
        return args![this, path].to_vec();
    }

    e.call(0x0046_f0c0, &args![this, path]);

    install_file(e, 5, b"abcdeNiRawImageDatax");
    start_log(e);
    if stage == 1 {
        return args![this, path].to_vec();
    }

    e.call(0x0046_f0c0, &args![this, path]);

    for content in [&b"nothing to see here at all!"[..], b"NiRawImage", b""] {
        let content: &'static [u8] = Box::leak(content.to_vec().into_boxed_slice());
        install_file(e, 5, content);
        start_log(e);
        e.call(0x0046_f0c0, &args![this, path]);
    }

    install_file(e, HANDLER_INVALID_HANDLE, b"abcdNiRawImageDataxx");
    start_log(e);
    args![this, path].to_vec()
}

fn prepare_destroying_the_per_thread_copies_deletes_them_and_the_map(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let file = new_file(e);
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_3a10, &args![file]);
    let map_vtable = 0x0200_2800;
    e.map(map_vtable, 0x100);
    e.mem.set_u32(map_vtable, FAKE_SLOT_D);
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, map_vtable);
    e.set(file, TESFile::pThreadSafeFileMap, Ptr::new(map));
    e.register_double(THREAD_FILE_MAP_BEGIN, |_, _| ret(1));
    let copy = 0x6000u32;
    e.register_double(THREAD_FILE_MAP_NEXT, move |e, a| {
        e.mem.set_u32(a[1], 0);
        e.mem.set_u32(a[3], copy);
        Ret::default()
    });
    e.register_double(RELEASE_FILE, |_, _| Ret::default());
    e.register_double(SCALAR_DELETE, |_, _| Ret::default());
    e.register_double(THREAD_FILE_MAP_CLEAR, |_, _| Ret::default());
    e.register_double(FAKE_SLOT_D, |_, _| Ret::default());
    args![file].to_vec()
}

fn prepare_model_report_is_skipped_by_its_setting(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_SKIP_MODEL_CHECK]);
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_missing_model_is_retried_with_an_x_prefix_and_logged(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_011C3FD4]);
    let _ = model_world(e, this, 1);
    e.register_double(FILE_FINDER_EXIST, |_, _| handler_ret(0));
    e.register_double(SPLIT_PATH_S, |_, _| handler_ret(0));
    e.register_double(STRING_COPY_S, |_, _| handler_ret(0));
    e.register_double(MAKE_PATH_S, |_, _| handler_ret(0));
    start_log(e);
    if stage == 0 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0046_ddb0, &args![this, 0u8]);

    let _formats: Vec<u32> = calls(e, FORMAT_S).iter().map(|c| c[2]).collect();

    let existing = Rc::new(RefCell::new(0u32));
    let counter = existing.clone();
    e.register_double(FILE_FINDER_EXIST, move |_, _| {
        let mut count = counter.borrow_mut();
        *count += 1;
        handler_ret(if *count == 1 { 0 } else { 1 })
    });
    e.register_double(CREATE_FILE_A, |_, _| handler_ret(HANDLER_INVALID_HANDLE));
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_model_without_a_name_is_reported_unless_its_kind_allows_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_011C4054]);
    let _ = model_world(e, this, 1);
    e.register_double(MODEL_HAS_NAME, |_, _| handler_ret(0));
    start_log(e);
    if stage == 0 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0046_ddb0, &args![this, 0u8]);

    e.mem.set_u8(MODEL_KIND_TYPES + 3, 0);
    e.mem.set_u8(MODEL_KIND_TYPES, 0x28);
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_unknown_object_type_is_logged_and_deleted_objects_are_skipped(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[]);
    let world = model_world(e, this, 1);
    e.mem.set_u8(world.form + 4, 0x7e);
    start_log(e);
    if stage == 0 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0046_ddb0, &args![this, 0u8]);

    e.mem.set_u32(world.form + 8, 0x20);
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_existing_model_is_loaded_and_its_textures_checked(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_011C3FA8]);
    let _ = model_world(e, this, 22);
    let tes = e.mem.alloc(0x40);
    e.set_global(TES_SINGLETON, tes);
    let menu = e.mem.alloc(0x40);
    e.set_global(OBJECT_011DEA0C, menu);
    e.register_double(FILE_FINDER_EXIST, |_, _| handler_ret(1));
    e.register_double(MAIN_RENDER_MENU_BACKGROUND, |_, _| handler_ret(0));
    e.register_double(HANDLER_SPRINTF, |_, _| handler_ret(0));
    e.register_double(SET_LOADING_TEXT, |_, _| handler_ret(0));
    e.register_double(MENU_STEP_86FF70, |_, _| handler_ret(0));
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));

    e.register_double(0x0347_0000, |e, _a| {
        let tls = e.tls();
        let warnings = e.mem.u32(tls + 0x2b8);
        e.mem.set_u32(tls + 0x2b8, warnings + 1);

        handler_ret(0)
    });
    e.register_double(0x0347_0003, |_, _| handler_ret(0));
    let scene = object_with(e, 0x0348_0000, &[(0x1c, 0x0347_0003), (0xc, 0x0347_0003)]);
    e.register_double(0x0347_0001, move |_, _| handler_ret(scene));
    e.register_double(0x0347_0002, |_, _| handler_ret(0));
    e.register_double(REFERENCE_CONSTRUCT, |e, a| {
        e.put_vtable(0x0347_1000, &[0x7fff_0000; 0x80]);
        e.mem.set_u32(0x0347_1000 + 0x10, 0x0347_0002);
        e.mem.set_u32(0x0347_1000 + 0x1c8, 0x0347_0000);
        e.mem.set_u32(0x0347_1000 + 0x1d0, 0x0347_0001);
        e.mem.set_u32(a[0], 0x0347_1000);
        handler_ret(a[0])
    });
    e.register_double(REFERENCE_SET_OBJECT_REFERENCE, |_, _| handler_ret(0));
    e.register_double(TES_CLEAN_UP_UNUSED_TEXTURES, |_, _| handler_ret(0));
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_collision_info_is_printed_for_non_actor_models(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_011C4080]);
    let _ = model_world(e, this, 1);
    let tes = e.mem.alloc(0x40);
    e.set_global(TES_SINGLETON, tes);
    let menu = e.mem.alloc(0x40);
    e.set_global(OBJECT_011DEA0C, menu);
    e.register_double(FILE_FINDER_EXIST, |_, _| handler_ret(1));
    e.register_double(MESSAGE_OUTPUT, |_, _| handler_ret(0));
    e.register_double(HANDLER_SPRINTF, |_, _| handler_ret(0));
    e.register_double(SET_LOADING_TEXT, |_, _| handler_ret(0));
    e.register_double(MENU_STEP_86FF70, |_, _| handler_ret(0));
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));

    let scene = object_with(e, 0x0348_0000, &[(0xc, 0x0348_1000), (0x1c, 0x0348_1001)]);
    e.register_double(0x0348_1000, |_, _| handler_ret(0x5ce));
    e.register_double(0x0348_1001, |_, _| handler_ret(0));
    e.register_double(0x0347_0000, |_, _| handler_ret(0));
    e.register_double(0x0347_0001, move |_, _| handler_ret(scene));
    e.register_double(0x0347_0002, |_, _| handler_ret(0));
    e.register_double(REFERENCE_CONSTRUCT, |e, a| {
        e.put_vtable(0x0347_1000, &[0x7fff_0000; 0x80]);
        e.mem.set_u32(0x0347_1000 + 0x10, 0x0347_0002);
        e.mem.set_u32(0x0347_1000 + 0x1c8, 0x0347_0000);
        e.mem.set_u32(0x0347_1000 + 0x1d0, 0x0347_0001);
        e.mem.set_u32(a[0], 0x0347_1000);
        handler_ret(a[0])
    });
    e.register_double(REFERENCE_SET_OBJECT_REFERENCE, |_, _| handler_ret(0));
    e.register_double(NODE_CHILD_COUNT, |_, _| handler_ret(0));
    e.register_double(INSPECT_HAVOK_OBJECTS, |e, a| {
        e.mem.set_u32(a[1], 6);
        e.mem.set_u32(a[2], 4);
        handler_ret(0)
    });
    e.register_double(BOUND_OBJECT_GET_BOUND_SIZE, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    e.register_double(TES_GET_FACE_COUNT, |_, _| handler_ret(3));
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_bad_form_clean_up_destroys_the_forms_and_restores_the_flag(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine3(e);
    let _ = this.addr() + 0x1fc;

    let deleted = Rc::new(RefCell::new(Vec::new()));
    let log = deleted.clone();
    let vtable = 0x0300_0000;
    let mut slots = vec![0x7fff_0000u32; 8];
    slots[FORM_VTABLE_DELETE as usize / 4] = 0x0300_1000;
    e.put_vtable(vtable, &slots);
    let table = e.mem.alloc(16);
    for (i, make_form) in [true, false, true].iter().enumerate() {
        if *make_form {
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            e.mem.set_u32(table + 4 * i as u32, object);
        }
    }
    e.register_double(BAD_FORM_LIST_IS_EMPTY, |_, _| handler_ret(0));
    e.register_double(HANDLER_IS_CLEARING_DATA, |_, _| handler_ret(0));
    e.register_double(BAD_FORM_LIST_FIRST, |_, _| handler_ret(1));
    e.register_double(BAD_FORM_LIST_NEXT, move |e, a| {
        let position = e.mem.u32(a[1]);
        e.mem
            .set_u32(a[1], if position < 3 { position + 1 } else { 0 });
        handler_ret(table + 4 * (position - 1))
    });
    e.register_double(0x0300_1000, move |_, a| {
        log.borrow_mut().push((a[0], a[1]));
        handler_ret(0)
    });
    do_nothing(e, &[HANDLER_SET_CLEARING_DATA, BAD_FORM_LIST_CLEAR]);
    start_log(e);
    args![this].to_vec()
}

fn prepare_bad_form_clean_up_only_logs_when_the_list_is_not_empty_and_the_flag_is_set(
    e: &mut Engine,
) -> Vec<u32> {
    let this = handler_engine3(e);
    e.set_global(BAD_FORMS_FLAG, 1u8);
    e.register_double(BAD_FORM_LIST_IS_EMPTY, |_, _| handler_ret(0));
    do_nothing(e, &[BAD_FORMS_SET_FLAG, LOG_MESSAGE]);
    start_log(e);
    args![this].to_vec()
}

fn prepare_bad_form_clean_up_destroys_the_forms_when_the_flag_is_clear(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine3(e);
    e.set_global(BAD_FORMS_FLAG, 0u8);
    e.register_double(BAD_FORM_LIST_IS_EMPTY, |_, _| handler_ret(0));
    e.register_double(HANDLER_IS_CLEARING_DATA, |_, _| handler_ret(1));
    e.register_double(BAD_FORM_LIST_FIRST, |_, _| handler_ret(0));
    do_nothing(e, &[HANDLER_SET_CLEARING_DATA, BAD_FORM_LIST_CLEAR]);
    start_log(e);
    args![this].to_vec()
}

fn prepare_set_offset_chunk_refuses_a_compressed_record(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    set_tag(e, file, TAG_RECORD, 0x100, RECORD_FLAG_COMPRESSED);
    args![file, 0x120u32].to_vec()
}

fn prepare_set_offset_chunk_moves_inside_the_record(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(GET_TES_CHUNK, |_, _| Ret::default());
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::m_fileoffset, 0x100);
    e.set(file, TESFile::m_chunkoffset, 3);
    e.set(file, TESFile::m_currentchunkID, 9);
    set_tag(e, file, TAG_RECORD, 0x100, 0);
    args![file, 0x150u32].to_vec()
}

fn prepare_set_offset_chunk_refuses_an_offset_outside_the_record(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    e.set(file, TESFile::m_fileoffset, 0x100);
    set_tag(e, file, TAG_RECORD, 0x20, 0);
    e.set(file, TESFile::m_currentchunkID, 9);
    if stage == 0 {
        return args![file, 0x138u32].to_vec();
    }

    e.call(0x0047_24f0, &args![file, 0x138u32]);
    let _ = e.call_log.take().unwrap();

    set_tag(e, file, TAG_RECORD, 0x20, 0);
    args![file, 0x10u32].to_vec()
}

fn prepare_set_offset_chunk_reports_a_failed_seek(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    set_tag(e, file, TAG_RECORD, 0x100, 0);
    e.mem.set_u32(CONFIG_SEEK_RESULT, u32::MAX);
    args![file, 0x20u32].to_vec()
}

fn prepare_add_form_ignores_a_null_form(e: &mut Engine) -> Vec<u32> {
    let (this, _appended) = add_engine(e);
    start_log(e);
    args![this, 0u32].to_vec()
}

fn prepare_add_form_of_type_0x37_uses_the_list_4_bytes_into_its_accessor_result(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _appended) = add_engine(e);
    e.register_double(0x0041_69d0, |_, a| handler_ret(a[0] + 0x300));
    let form = form_of_type(e, 0x37);
    args![this, form].to_vec()
}

fn prepare_add_form_of_type_0x39_goes_to_the_interior_cells_only_when_flagged(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = add_engine(e);
    let _ = this.addr() + 0x1dc;
    e.register_double(ARRAY_SIZE, |_, _| handler_ret(3));
    e.register_double(0x0042_5fd0, |e, a| {
        handler_ret(e.mem.u8(a[0] + 0x24) as u32 & 1)
    });
    let added: Appended = Rc::default();
    let shared = added.clone();
    e.register_double(ARRAY_SET_AT_GROW, move |e, a| {
        shared.borrow_mut().push((a[0], a[1]));
        shared.borrow_mut().push((a[0], e.mem.u32(a[2])));
        Ret::default()
    });
    let form = form_of_type(e, 0x39);
    if stage == 0 {
        return args![this, form].to_vec();
    }

    e.call(0x0046_03b0, &args![this, form]);

    e.mem.set_u8(form.addr() + 0x24, 1);
    args![this, form].to_vec()
}

fn prepare_add_form_of_type_0x10_hands_effect_settings_to_their_registry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _appended) = add_engine(e);
    let cast_result = Rc::new(RefCell::new(0u32));
    let shared = cast_result.clone();
    e.register_double(DYNAMIC_CAST, move |_, _| handler_ret(*shared.borrow()));
    do_nothing(e, &[0x0040_9060]);
    let form = form_of_type(e, 0x10);
    start_log(e);
    if stage == 0 {
        return args![this, form].to_vec();
    }

    e.call(0x0046_03b0, &args![this, form]);

    *cast_result.borrow_mut() = 0xe5;
    args![this, form].to_vec()
}

fn prepare_add_reference_to_the_cell_it_is_in(e: &mut Engine) -> Vec<u32> {
    let (this, _) = add_engine(e);
    let world = reference_world(e);
    let form = form_of_type(e, 0x3a);
    *world.cast_result.borrow_mut() = world.reference;
    let parent = cell(e, true);
    *world.parent_cell.borrow_mut() = parent;
    start_log(e);
    args![this, form].to_vec()
}

fn prepare_add_reference_without_a_parent_cell_tries_the_preferred_cell_then_the_position(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = add_engine(e);
    let world = reference_world(e);
    let form = form_of_type(e, 0x3a);
    *world.cast_result.borrow_mut() = world.reference;
    let preferred = cell(e, true);
    *world.preferred_cell.borrow_mut() = preferred;
    start_log(e);
    if stage == 0 {
        return args![this, form].to_vec();
    }

    e.call(0x0046_03b0, &args![this, form]);

    *world.preferred_cell.borrow_mut() = 0;
    *world.found_cell.borrow_mut() = 0;
    start_log(e);
    args![this, form].to_vec()
}

fn prepare_add_reference_updates_the_persistence_flags(e: &mut Engine) -> Vec<u32> {
    let (this, _) = add_engine(e);
    let world = reference_world(e);
    let form = form_of_type(e, 0x3a);
    *world.cast_result.borrow_mut() = world.reference;
    let parent = cell(e, true);
    *world.parent_cell.borrow_mut() = parent;
    *world.must_persist.borrow_mut() = true;
    *world.save_flag.borrow_mut() = true;
    start_log(e);
    args![this, form].to_vec()
}

fn prepare_add_reference_that_is_not_a_reference_does_nothing(e: &mut Engine) -> Vec<u32> {
    let (this, _) = add_engine(e);
    reference_world(e);
    let form = form_of_type(e, 0x40);
    start_log(e);
    args![this, form].to_vec()
}

fn prepare_add_form_of_other_types_goes_to_the_object_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _) = add_engine(e);
    let cast_result = Rc::new(RefCell::new(0xb0u32));
    let shared = cast_result.clone();
    e.register_double(DYNAMIC_CAST, move |_, _| handler_ret(*shared.borrow()));
    e.register_double(0x0046_12b0, |_, a| handler_ret(0x4a3e_0000 + a[0]));
    do_nothing(e, &[OBJECT_LIST_ADD, LOG_MESSAGE]);
    e.set(this, TESDataHandler::pObjectList, Ptr::new(0x0b1));

    let form = form_of_type(e, 0x03);
    start_log(e);
    if stage == 0 {
        return args![this, form].to_vec();
    }

    e.call(0x0046_03b0, &args![this, form]);

    *cast_result.borrow_mut() = 0;
    start_log(e);
    if stage == 1 {
        return args![this, form].to_vec();
    }

    e.call(0x0046_03b0, &args![this, form]);

    let form = form_of_type(e, 0xf0);
    args![this, form].to_vec()
}

fn prepare_add_form_of_type_0x58_adds_the_addon_node_first(e: &mut Engine) -> Vec<u32> {
    let (this, _) = add_engine(e);
    e.register_double(DYNAMIC_CAST, |_, a| handler_ret(a[0] + 0x1000));
    do_nothing(e, &[0x0046_1820, OBJECT_LIST_ADD]);
    e.set(this, TESDataHandler::pObjectList, Ptr::new(0x0b1));
    let form = form_of_type(e, 0x58);
    start_log(e);
    args![this, form].to_vec()
}

fn prepare_start_form_fills_the_save_header_and_writes_it(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _bsfile) = open_file(e);
    let form = form_with_slots(e, &[]);
    e.register_double(FORM_TYPE_INDEX, |_, _| ret(1));
    e.register_double(FORM_FLAGS, |_, _| ret(0xffff_ffff));
    e.register_double(FORM_ID, |_, _| ret(0x0100_0abc));
    e.mem.set_u32(FORM_TAG_TABLE + 12, TAG_RECORD);
    e.mem.set_u32(CONFIG_SEEK_RESULT, 0x400);
    let _ = log_writes(e, u32::MAX);
    args![file, form].to_vec()
}

fn prepare_create_form_of_type_allocates_and_constructs_by_the_table(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = handler_engine3(e);
    let sizes = form_factory(e);
    start_log(e);
    if stage == 0 {
        return args![0x15u32].to_vec();
    }

    let _ = e.call(0x0046_5110, &args![0x15u32]).u32();

    sizes.borrow_mut().clear();
    args![0x39u32].to_vec()
}

fn prepare_create_form_of_type_uses_the_aligned_allocator_for_two_types(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = handler_engine3(e);
    let _ = form_factory(e);
    if stage == 0 {
        return args![0x04u32].to_vec();
    }

    e.call(0x0046_5110, &args![0x04u32]);
    args![0x43u32].to_vec()
}

fn prepare_create_form_of_type_adjusts_the_result_of_two_types(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = handler_engine3(e);
    form_factory(e);
    if stage == 0 {
        return args![0x22u32].to_vec();
    }

    let _ = e.call(0x0046_5110, &args![0x22u32]).u32();
    args![0x26u32].to_vec()
}

fn prepare_create_form_of_type_0x59_passes_two_extra_arguments(e: &mut Engine) -> Vec<u32> {
    let _ = handler_engine3(e);
    form_factory(e);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    e.register_double(0x0066_fe40, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        handler_ret(a[0])
    });
    args![0x59u32].to_vec()
}

fn prepare_create_form_of_type_returns_null_when_the_allocation_fails(e: &mut Engine) -> Vec<u32> {
    let _ = handler_engine3(e);
    form_factory(e);
    e.register_double(HANDLER_OPERATOR_NEW, |_, _| handler_ret(0));
    e.register_double(0x0051_04f0, |_, _| panic!("no block to construct in"));
    args![0x15u32].to_vec()
}

fn prepare_create_form_of_type_logs_a_type_without_a_row(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = handler_engine3(e);
    form_factory(e);
    e.register_double(HANDLER_FORM_TYPE_NAME, |_, a| {
        handler_ret(0x7777_0000 + a[0])
    });
    do_nothing(e, &[LOG_MESSAGE]);
    start_log(e);
    if stage == 0 {
        return args![0x38u32].to_vec();
    }

    e.call(0x0046_5110, &args![0x38u32]);
    args![0x79u32].to_vec()
}

fn prepare_destructor_frees_both_lists_and_the_tables(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(DESTRUCT_CLEANUP_A, |_, _| Ret::default());
    e.register_double(DESTRUCT_CLEANUP_B, |_, _| Ret::default());
    let file = new_file(e);
    let master_a = e.mem.alloc(8);
    let master_b = e.mem.alloc(8);
    let size = e.mem.alloc(8);
    let buffer = e.mem.alloc(8);
    let table = e.mem.alloc(8);
    let masters = build_list(e, &[master_a, master_b]);
    let sizes = build_list(e, &[size]);
    e.mem.write(file.addr() + 0x3ec, &e.mem.bytes(masters, 8));
    e.mem.write(file.addr() + 0x3f4, &e.mem.bytes(sizes, 8));
    e.set(file, TESFile::m_pBuffer, Ptr::new(buffer));
    e.set(file, TESFile::m_pMasterPtrs, Ptr::new(table));
    args![file].to_vec()
}

fn prepare_first_header_with_the_expected_tag_needs_no_conversion(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(BSFILE_READ, |e, a| {
        e.mem.set_u32(a[1], TAG_FILE_HEADER);
        ret(0x18)
    });
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::bMustEndianConvert, true);
    e.set(file, TESFile::m_Flags, 0);
    args![file].to_vec()
}

fn prepare_first_header_in_the_other_byte_order_is_swapped_and_flagged(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(BSFILE_READ, |e, a| {
        e.mem.set_u32(a[1], TAG_FILE_HEADER.swap_bytes());
        ret(0x18)
    });
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::m_Flags, FLAG_BIT_40);
    args![file].to_vec()
}

fn prepare_first_header_with_an_unknown_tag_leaves_the_bit_alone(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(BSFILE_READ, |e, a| {
        e.mem.set_u32(a[1], 0x0bad_f00d);
        ret(0x18)
    });
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    args![file].to_vec()
}

fn prepare_first_header_does_nothing_without_a_file_or_a_read(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_1e60, &args![file]);

    e.register_double(BSFILE_READ, |_, _| ret(0));
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::bMustEndianConvert, true);
    args![file].to_vec()
}

fn prepare_missing_icons_and_textures_are_logged(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_011C3F80, SETTING_011C4060]);
    icon_vtables(e);
    let icon = icon_form(e, 0x10, 0x10, b"icon.dds");
    let landscape = icon_form(e, 0x12, 0x14, b"rock.dds");
    let no_texture = icon_form(e, 3, 0x14, b"");
    let ignored_texture = icon_form(e, 7, 0x14, b"");
    let empty_biped = icon_form(e, 0x20, 0x18, b"");
    let biped = icon_form(e, 0x20, 0x18, b"worn.dds");
    let quiet_icon = icon_form(e, 0x1e, 0x10, b"x.dds");
    let loud_icon = icon_form(e, 0x1e, 0x10, b"y.dds");
    e.mem.set_u32(loud_icon + 0xa8, 2);
    let nameless_icon = icon_form(e, 0x10, 0x10, b"");
    let plain = icon_form(e, 0x30, 0x18, b"");
    e.mem.set_u32(plain + 0x18, 0);
    let existing: &'static [&'static [u8]] = &[b"Dir\\rock.dds"];
    let entries = [
        icon,
        landscape,
        no_texture,
        ignored_texture,
        empty_biped,
        biped,
        quiet_icon,
        loud_icon,
        nameless_icon,
        plain,
    ];
    install_icon_doubles(
        e,
        entries
            .iter()
            .enumerate()
            .map(|(i, &f)| (i as u32, f))
            .collect(),
        existing,
    );
    start_log(e);
    args![this].to_vec()
}

fn prepare_icon_report_is_skipped_by_its_setting_or_without_forms(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_settings(e, &[SETTING_SKIP_ICON_CHECK]);
    e.set_global(ALL_FORMS_MAP, 0xa11u32);
    e.register_double(MAP_FIRST_POSITION, |_, _| handler_ret(0));
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0046_ec10, &args![this]);

    e.mem.set_u8(0x0300_0000 + 0x98, 0);
    e.set_global(ALL_FORMS_MAP, 0u32);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0046_ec10, &args![this]);

    e.set_global(ALL_FORMS_MAP, 0xa11u32);
    args![this].to_vec()
}

fn prepare_size_check_compares_the_recorded_size_with_the_file_on_disk(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let same = size_check_setup(e, b"Fallout.esm", 0x1000, 0);
    if stage == 0 {
        return args![same].to_vec();
    }

    e.call(0x0047_1af0, &args![same]);
    let grown = size_check_setup(e, b"Fallout.esm", 0x0f00, 0);
    if stage == 1 {
        return args![grown].to_vec();
    }

    e.call(0x0047_1af0, &args![grown]);
    let high_differs = size_check_setup(e, b"Fallout.esm", 0x1000, 1);
    args![high_differs].to_vec()
}

fn prepare_size_check_treats_a_missing_file_as_size_zero(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let never_had_one = size_check_setup(e, b"Gone.esm", 0, 0);
    if stage == 0 {
        return args![never_had_one].to_vec();
    }

    e.call(0x0047_1af0, &args![never_had_one]);
    let lost = size_check_setup(e, b"Gone.esm", 0x10, 0);
    if stage == 1 {
        return args![lost].to_vec();
    }

    e.call(0x0047_1af0, &args![lost]);
    let empty = new_file(e);
    let sizes = build_list(e, &[]);
    let names = build_list(e, &[]);
    e.mem.write(empty.addr() + 0x3ec, &e.mem.bytes(names, 8));
    e.mem.write(empty.addr() + 0x3f4, &e.mem.bytes(sizes, 8));
    args![empty].to_vec()
}

fn prepare_find_form_refuses_what_cannot_be_searched(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let form = form_with_slots(e, &[(0x7c, FAKE_SLOT_A)]);
    e.register_double(FAKE_SLOT_A, |_, _| ret(1));
    let file = record_stream(e, vec![(TAG_RECORD, 1)]);
    if stage == 0 {
        return args![file, 0u32].to_vec();
    }

    e.call(0x0047_34d0, &args![file, 0u32]);

    e.set(file, TESFile::bHasGroups, false);
    if stage == 1 {
        return args![file, form].to_vec();
    }

    e.call(0x0047_34d0, &args![file, form]);
    e.set(file, TESFile::bHasGroups, true);

    let bsfile = e.get(file, TESFile::m_pFile);
    e.mem.set_u8(bsfile.addr() + 0x2c, 0);
    if stage == 2 {
        return args![file, form].to_vec();
    }

    e.call(0x0047_34d0, &args![file, form]);
    e.mem.set_u8(bsfile.addr() + 0x2c, 1);
    if stage == 3 {
        return args![file, form].to_vec();
    }

    e.call(0x0047_34d0, &args![file, form]);

    e.set(file, TESFile::m_pFile, Ptr::NULL);
    args![file, form].to_vec()
}

fn prepare_find_form_scans_the_records_for_its_tag_and_id(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let form = form_with_slots(
        e,
        &[
            (0x7c, FAKE_SLOT_A),
            (0x8c, FAKE_SLOT_B),
            (0x110, FAKE_SLOT_C),
        ],
    );
    e.register_double(FAKE_SLOT_A, |_, _| ret(0));
    e.register_double(FAKE_SLOT_B, |_, _| ret(5));

    e.register_double(FAKE_SLOT_C, |_, _| ret(1));
    e.register_double(FORM_ID, |_, _| ret(0x42));
    e.mem.set_u32(FORM_TAG_TABLE + 5 * 12, TAG_RECORD);
    let file = record_stream(
        e,
        vec![
            (TAG_RECORD, 0x41),
            (TAG_GROUP, 0),
            (TAG_OTHER_HEADER_ONLY, 0),
            (TAG_RECORD, 0x42),
        ],
    );
    args![file, form].to_vec()
}

fn prepare_find_form_skips_the_groups_the_form_refuses(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let form = form_with_slots(
        e,
        &[
            (0x7c, FAKE_SLOT_A),
            (0x8c, FAKE_SLOT_B),
            (0x110, FAKE_SLOT_C),
        ],
    );
    e.register_double(FAKE_SLOT_A, |_, _| ret(0));
    e.register_double(FAKE_SLOT_B, |_, _| ret(5));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let sink = asked.clone();
    e.register_double(FAKE_SLOT_C, move |_, a| {
        sink.borrow_mut().push(a.to_vec());
        ret(0)
    });
    e.register_double(FORM_ID, |_, _| ret(0x42));
    e.mem.set_u32(FORM_TAG_TABLE + 5 * 12, TAG_RECORD);
    let file = record_stream(e, vec![(TAG_GROUP, 0), (TAG_RECORD, 0x42)]);
    args![file, form].to_vec()
}

fn prepare_find_form_gives_up_at_the_end_of_the_records(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let form = form_with_slots(e, &[(0x7c, FAKE_SLOT_A), (0x8c, FAKE_SLOT_B)]);
    e.register_double(FAKE_SLOT_A, |_, _| ret(0));
    e.register_double(FAKE_SLOT_B, |_, _| ret(5));
    e.register_double(FORM_ID, |_, _| ret(0x42));
    e.mem.set_u32(FORM_TAG_TABLE + 5 * 12, TAG_RECORD);
    e.register_double(LOG, |_, _| Ret::default());
    let file = record_stream(e, vec![(TAG_RECORD, 0x41), (0, 0)]);
    args![file, form].to_vec()
}

fn prepare_scene_graph_textures_go_to_the_sink(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = handler_engine(e);
    let cells = e.mem.alloc(0x100);
    for i in 0..16 {
        e.mem.set_u32(cells + 4 * i, 0xa000 + i);
    }
    let texturing = e.mem.alloc(0x40);

    e.mem.set_u16(texturing + 0x18, 0x0020);
    e.register_double(ARRAY_AT, move |_, a| handler_ret(cells + 4 * a[1]));
    e.register_double(PROPERTY_CAST, move |_, a| {
        handler_ret(if a[0] == TEXTURING_PROPERTY_RTTI {
            texturing
        } else {
            0
        })
    });
    e.register_double(NODE_GET_PROPERTY, |_, a| {
        handler_ret(if a[1] == 3 { 1 } else { 0x9000 })
    });
    e.register_double(TEXTURE_INFO, |_, a| handler_ret(a[0]));
    e.register_double(0x0341_0000, |_, _| handler_ret(1));
    e.register_double(0x0341_0001, |_, _| handler_ret(0));
    let geometry = node_with(e, 0x0342_0000, &[(0x1c, 0x0341_0000)]);
    let parent = node_with(e, 0x0343_0000, &[(0x1c, 0x0341_0001), (0xc, 0x0341_0000)]);
    e.register_double(NODE_CHILD_COUNT, |_, _| handler_ret(2));
    e.register_double(NODE_CHILD_AT, move |_, a| {
        handler_ret(if a[1] == 0 { geometry } else { 0 })
    });
    start_log(e);
    if stage == 0 {
        return args![this, parent, 0xbeefu32].to_vec();
    }

    e.call(0x0046_e910, &args![this, parent, 0xbeefu32]);

    let _order: Vec<u32> = calls(e, TEXTURE_INFO).iter().map(|c| c[0]).collect();

    if stage == 1 {
        return args![this, 0u32, 0u32].to_vec();
    }

    e.call(0x0046_e910, &args![this, 0u32, 0u32]);
    e.register_double(PROPERTY_CAST, |_, _| handler_ret(0));
    start_log(e);
    args![this, geometry, 0u32].to_vec()
}

fn prepare_read_chunk_header_reads_six_bytes_from_the_file(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    serve_reads(e, b"EDID\x09\x00".to_vec());
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_2d30, &args![file]);

    serve_reads(e, b"ED".to_vec());
    args![file].to_vec()
}

fn prepare_read_chunk_header_converts_a_foreign_byte_order(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    e.set(file, TESFile::bMustEndianConvert, true);
    serve_reads(e, b"DIDE\x00\x09".to_vec());
    args![file].to_vec()
}

fn prepare_read_chunk_header_of_a_compressed_record_comes_from_the_buffer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    set_tag(e, file, TAG_RECORD, 0x40, RECORD_FLAG_COMPRESSED);
    let decompressed = e.mem.alloc(0x20);
    e.mem.write(decompressed + 4, b"DATA\x03\x00");
    e.set(
        file,
        TESFile::pDecompressedFormBuffer,
        Ptr::new(decompressed),
    );
    e.set(file, TESFile::m_formoffset, 4);
    e.register_double(DECOMPRESSED_FORM_SIZE, |_, _| ret(0x20));
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_2d30, &args![file]);

    e.set(file, TESFile::m_formoffset, 0x20);
    args![file].to_vec()
}

fn prepare_read_chunk_header_of_an_xxxx_chunk_takes_the_size_from_its_data(
    e: &mut Engine,
) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    serve_reads(e, b"XXXX\x04\x00\x00\x01\x00\x00".to_vec());
    e.register_double(SKIP_TO_NEXT_CHUNK, |_, _| ret(1));
    args![file].to_vec()
}

fn prepare_index_table_maps_each_master_to_its_loaded_file(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (file, list, _files) = index_setup(e, &[b"B.esm", b"a.esm"], &[b"A.esm", b"B.esm"]);
    let stale = e.mem.alloc(0x40);
    e.set(file, TESFile::m_pMasterPtrs, Ptr::new(stale));
    args![file, list, 1u8].to_vec()
}

fn prepare_index_table_reports_missing_masters(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (file, list, _files) = index_setup(e, &[b"A.esm", b"Gone.esm"], &[b"A.esm", b"B.esm"]);
    if stage == 0 {
        return args![file, list, 1u8].to_vec();
    }

    e.call(0x0047_1870, &args![file, list, 1u8]);
    let log = e.call_log.take().unwrap();
    let _ = e.get(file, TESFile::m_pMasterPtrs).addr();

    let _ = calls_to(&log, LOG);

    args![file, list, 0u8].to_vec()
}

fn prepare_index_table_without_masters_frees_the_old_table(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    let stale = e.mem.alloc(8);
    e.set(file, TESFile::m_pMasterPtrs, Ptr::new(stale));
    let list = build_list(e, &[]);
    args![file, list, 1u8].to_vec()
}

fn prepare_advancing_over_a_header_only_tag_skips_just_the_header(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let file = stream_file(e, &[0]);
    e.set(file, TESFile::m_fileoffset, 0x100);
    set_tag(e, file, TAG_HEADER_ONLY, 0x500, 0);
    if stage == 0 {
        return args![file].to_vec();
    }

    e.call(0x0047_21d0, &args![file]);

    set_tag(e, file, TAG_OTHER_HEADER_ONLY, 0x500, 0);
    args![file].to_vec()
}

fn prepare_advancing_seeks_and_reads_the_next_header(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = stream_file(e, &[0]);
    e.set(file, TESFile::m_fileoffset, 0x100);
    e.set(file, TESFile::m_formoffset, 5);
    e.set(file, TESFile::m_chunkoffset, 5);
    args![file].to_vec()
}

fn prepare_advancing_does_not_seek_when_the_file_is_already_there(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = stream_file(e, &[0]);
    let bsfile = e.get(file, TESFile::m_pFile);
    e.mem.set_u32(bsfile.addr() + 0x150, 0x38);
    args![file].to_vec()
}

fn prepare_advancing_reports_a_failed_seek(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let file = stream_file(e, &[0]);
    e.mem.set_u32(CONFIG_SEEK_RESULT, u32::MAX);
    args![file].to_vec()
}

fn prepare_advancing_reports_a_record_that_cannot_be_read(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(READ_FORM_HEADER, |_, _| ret(0));
    let file = new_file(e);
    let bsfile = fake_bsfile(e);
    e.set(file, TESFile::m_pFile, bsfile);
    e.set(file, TESFile::m_filesize, 0x1000);
    set_name(e, file, b"Data\\", b"Mod.esp");
    set_tag(e, file, TAG_RECORD, 0x20, 0);
    args![file].to_vec()
}

fn prepare_groups_for_a_form_are_left_alone_for_a_null_form_or_type_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let file = new_file(e);
    if stage == 0 {
        return args![file, 0u32].to_vec();
    }

    e.call(0x0047_36c0, &args![file, 0u32]);
    let form = form_with_slots(e, &[]);
    e.register_double(FORM_TYPE_INDEX, |_, _| ret(1));
    args![file, form].to_vec()
}

fn prepare_groups_the_form_refuses_are_ended(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let file = new_file(e);
    let form = form_with_slots(e, &[(0x110, FAKE_SLOT_A)]);
    e.register_double(FORM_TYPE_INDEX, |_, _| ret(5));
    accept_groups_with_offset_above(e, 1);
    let inner = group_entry(e, 1);
    let outer = group_entry(e, 2);
    set_groups(e, file, &[inner, outer]);
    args![file, form].to_vec()
}

fn prepare_missing_groups_are_started(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let file = new_file(e);
    list_add_head_double(e);
    let form = form_with_slots(e, &[(0x110, FAKE_SLOT_A), (0x114, FAKE_SLOT_B)]);
    e.register_double(FORM_TYPE_INDEX, |_, _| ret(5));

    e.register_double(FAKE_SLOT_A, |_, _| ret(1));
    let built = Rc::new(RefCell::new(Vec::new()));
    let sink = built.clone();
    e.register_double(FAKE_SLOT_B, move |e, a| {
        sink.borrow_mut().push(a.to_vec());
        e.mem.set_u32(a[1], TAG_GROUP);
        Ret::default()
    });
    args![file, form].to_vec()
}

fn prepare_a_form_that_cannot_build_its_group_is_reported(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let file = new_file(e);
    let form = form_with_slots(
        e,
        &[
            (0x110, FAKE_SLOT_A),
            (0x114, FAKE_SLOT_B),
            (0x130, FAKE_SLOT_C),
        ],
    );
    e.register_double(FORM_TYPE_INDEX, |_, _| ret(5));
    e.register_double(FAKE_SLOT_A, |_, _| ret(0));

    e.register_double(FAKE_SLOT_B, |_, _| Ret::default());
    e.register_double(FAKE_SLOT_C, |_, _| ret(0x2222));
    e.register_double(FORM_TYPE_NAME, |_, _| ret(0x1111));
    e.register_double(FORM_ID, |_, _| ret(0xabc));
    args![file, form].to_vec()
}

fn prepare_unregistering_an_unregistered_file_does_nothing(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    let file = new_file(e);
    e.set_global(GLOBAL_FILE_MAP_USERS, 3u32);
    args![file].to_vec()
}

fn prepare_unregistering_the_last_file_deletes_the_map(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    let file = new_file(e);
    e.set(file, TESFile::m_Flags, 0x20);
    let _ = global_map(e, vec![]);
    e.set_global(GLOBAL_FILE_MAP_USERS, 1u32);
    e.register_double(MAP_DESTRUCTOR, |e, a| {
        e.mem.set_u32(SEEN, a[0]);
        e.mem.set_u32(SEEN + 4, a[1]);
        Ret::default()
    });
    args![file].to_vec()
}

fn prepare_unregistering_one_of_several_removes_only_its_keys(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    key_array_doubles(e);
    e.register_double(FILE_MAP_REMOVE_AT, |_, _| Ret::default());
    let file = new_file(e);
    let other = new_file(e);
    e.set(file, TESFile::m_Flags, 0x20 | 0x01);
    let _ = global_map(
        e,
        vec![
            (11, file.addr()),
            (12, other.addr()),
            (13, file.addr()),
            (14, 0),
        ],
    );
    e.set_global(GLOBAL_FILE_MAP_USERS, 2u32);
    args![file].to_vec()
}

fn prepare_a_missing_per_thread_copy_is_built_and_stored(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(READ_HEADER_STATUS, |_, _| ret(0));
    e.register_double(BSFILE_READ, |e, a| {
        e.mem.set_u32(a[1], TAG_FILE_HEADER);
        ret(0x18)
    });
    e.register_double(READ_FORM_HEADER, |e, a| {
        e.mem.set_u32(a[0] + 0x240, TAG_RECORD);
        ret(1)
    });
    e.register_double(TYPE_FROM_FORM_TAG, |_, _| ret(7));
    e.register_double(GET_TES_CHUNK, |e, a| {
        e.mem.set_u32(a[0] + 0x258, CHUNK_ID_HEDR);
        Ret::default()
    });
    e.register_double(HANDLER_FILE_TABLE, |_, a| ret(a[0] + 0x210));
    e.register_double(RELEASE_FILE, |_, _| Ret::default());
    e.map(0x7000, 0x1000);
    e.set_global(DATA_HANDLER, 0x7000u32);
    let this = new_file(e);
    set_name(e, this, b"Data\\", b"Fallout.esm");
    e.set(this, TESFile::cCompileIndex, 5);
    e.set(this, TESFile::m_Flags, FLAG_MASTER);
    let map = e.mem.alloc(0x10);
    e.register_double(THREAD_FILE_MAP_CONSTRUCT, move |_, _a| ret(map));
    let stored = Rc::new(RefCell::new(Vec::new()));
    let sink = stored.clone();
    e.register_double(THREAD_FILE_MAP_SET_AT, move |_, a| {
        sink.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    args![this, 9u32].to_vec()
}

fn prepare_a_known_per_thread_copy_is_answered_without_building(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let this = new_file(e);
    let map = e.mem.alloc(0x10);
    e.set(this, TESFile::pThreadSafeFileMap, Ptr::new(map));
    e.register_double(THREAD_FILE_MAP_LOOKUP, |e, a| {
        e.mem.set_u32(a[2], 0x7777);
        ret(1)
    });
    args![this, 3u32].to_vec()
}

fn prepare_destructor_deletes_the_owned_objects_then_the_members(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    do_nothing(e, &DESTRUCTOR_CALLEES);
    let region_destroy = 0x7000_0000;
    let _ = recording_double(e, region_destroy);
    let region_list = object_with(e, 0x7100_0000, &[(0, region_destroy)]);
    e.set(this, TESDataHandler::pBarterContainer, Ptr::new(0xb0b));
    e.set(this, TESDataHandler::pObjectList, Ptr::new(0x0b1));
    e.set(this, TESDataHandler::pRegionList, Ptr::new(region_list));
    e.set(this, TESDataHandler::pRegionDataManager, Ptr::new(0xd0d));
    e.set_global(IDLE_MANAGER, 0x1d1eu32);
    e.set_global(CAMERA_PATH_MANAGER, 0xca4u32);
    e.set_global(ALL_FORMS_MAP, 0xa11u32);
    start_log(e);
    args![this].to_vec()
}

fn prepare_destructor_skips_the_objects_that_are_not_there(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    do_nothing(e, &DESTRUCTOR_CALLEES);
    start_log(e);
    args![this].to_vec()
}

fn prepare_unload_cell_runs_its_steps_in_the_games_order(e: &mut Engine) -> Vec<u32> {
    let (this, cell) = unload_engine(e, false, false, false);
    start_log(e);
    args![this, cell].to_vec()
}

fn prepare_unload_cell_of_an_interior_cell_leaves_the_land_and_world_alone(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, cell) = unload_engine(e, true, true, false);
    start_log(e);
    args![this, cell].to_vec()
}

fn prepare_unload_cell_sets_the_thread_flag_around_the_work(e: &mut Engine) -> Vec<u32> {
    let (this, cell) = unload_engine(e, true, false, true);
    let word = e.tls() + TLS_FLAG_WORD;
    let seen = Rc::new(RefCell::new(None));
    let shared = seen.clone();
    e.register_double(CELL_DETACH, move |e, _| {
        *shared.borrow_mut() = Some(e.mem.u32(word) & 1);
        Ret::default()
    });
    args![this, cell].to_vec()
}

fn prepare_unload_cell_ignores_null_and_flagged_cells(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, cell) = unload_engine(e, false, false, false);
    start_log(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0046_2290, &args![this, 0u32]);

    e.register_double(FORM_HAS_FLAG_BIT_5, |_, _| handler_ret(1));
    start_log(e);
    args![this, cell].to_vec()
}

fn prepare_barter_container_is_built_for_a_reference_and_its_merchant(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_barter_accessors(e);
    e.register_double(REFERENCE_GET_PARENT_CELL, |_, _| handler_ret(0));
    let reference = e.mem.alloc(0x100);
    let merchant = e.mem.alloc(0x100);

    e.mem.set_u32(reference + 0x44 + 0x10, 0xc1);
    e.mem.set_u32(reference + 0x44 + 0x20, merchant);
    start_log(e);
    if stage == 0 {
        return args![this, reference].to_vec();
    }

    e.call(0x0046_f310, &args![this, reference]);
    let _ = e.get(this, TESDataHandler::pBarterContainer).addr();

    let _ = calls(e, INVENTORY_CHANGES_CONSTRUCT)[1].clone();

    e.mem.set_u32(merchant + 0x44 + 0x10, 0xc2);
    start_log(e);
    args![this, reference].to_vec()
}

fn prepare_equipped_weapon_loses_its_extra_count_in_the_barter_container(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, reference, _entry, _barter) = weapon_barter(e, false);
    let _ = list_removals(e);
    start_log(e);
    args![this, reference].to_vec()
}

fn prepare_worn_weapon_entry_is_removed_from_the_barter_container(e: &mut Engine) -> Vec<u32> {
    let (this, reference, _entry, _barter) = weapon_barter(e, true);
    let _ = list_removals(e);
    args![this, reference].to_vec()
}

fn prepare_chunk_data_of_an_empty_chunk_is_trivially_read(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    let buffer: Ptr = Ptr::new(e.mem.alloc(8));
    args![file, buffer, 0u32].to_vec()
}

fn prepare_chunk_data_reads_the_whole_chunk_from_the_file(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _bsfile) = open_file(e);
    set_chunk(e, file, 5);
    e.set(file, TESFile::m_fileoffset, 0x100);
    e.set(file, TESFile::m_formoffset, 0x10);

    e.set(file, TESFile::m_chunkoffset, 3);
    serve_reads(e, b"hello".to_vec());
    let buffer: Ptr = Ptr::new(e.mem.alloc(8));
    args![file, buffer, 0u32].to_vec()
}

fn prepare_chunk_data_reports_a_short_read(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    set_chunk(e, file, 5);
    serve_reads(e, b"hel".to_vec());
    let buffer: Ptr = Ptr::new(e.mem.alloc(8));
    args![file, buffer, 0u32].to_vec()
}

fn prepare_chunk_data_truncates_to_the_buffer_size(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    set_chunk(e, file, 8);
    e.set(
        file,
        TESFile::m_currentchunkID,
        u32::from_le_bytes(*b"EDID"),
    );
    set_tag(e, file, u32::from_le_bytes(*b"NPC_"), 0x40, 0);
    e.set(current_form(file), Form::iFormID, 0x0100_0007);
    serve_reads(e, b"abcdefgh".to_vec());
    let buffer: Ptr = Ptr::new(e.mem.alloc(8));
    e.mem.write(buffer.addr(), &[0xee; 8]);

    let seen = Rc::new(RefCell::new(None));
    let sink = seen.clone();
    e.register_double(LOG, move |e, a| {
        *sink.borrow_mut() = Some((
            a[0],
            a[1],
            e.mem.cstr(a[2]),
            e.mem.cstr(a[3]),
            a[4],
            a[5],
            a[6],
        ));
        Ret::default()
    });
    args![file, buffer, 4u32].to_vec()
}

fn prepare_chunk_data_reports_a_short_read_of_a_truncated_chunk(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    set_chunk(e, file, 8);
    serve_reads(e, b"a".to_vec());
    let buffer: Ptr = Ptr::new(e.mem.alloc(8));
    args![file, buffer, 4u32].to_vec()
}

fn prepare_chunk_data_of_a_compressed_record_comes_from_the_decompressed_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let (file, _) = open_file(e);
    set_tag(e, file, TAG_RECORD, 0x40, RECORD_FLAG_COMPRESSED);
    let decompressed = e.mem.alloc(0x20);
    e.mem.write(decompressed + 0x16, b"world!");
    e.set(
        file,
        TESFile::pDecompressedFormBuffer,
        Ptr::new(decompressed),
    );
    e.set(file, TESFile::m_formoffset, 0x10);
    set_chunk(e, file, 6);
    let buffer: Ptr = Ptr::new(e.mem.alloc(8));
    if stage == 0 {
        return args![file, buffer, 0u32].to_vec();
    }

    e.call(0x0047_2890, &args![file, buffer, 0u32]);

    let small: Ptr = Ptr::new(e.mem.alloc(8));
    e.register_double(LOG, |_, _| Ret::default());
    args![file, small, 3u32].to_vec()
}

fn prepare_constructor_builds_the_lists_and_the_owned_objects(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    do_nothing(
        e,
        &[
            HANDLER_LIST_CONSTRUCT,
            CELL_ARRAY_CONSTRUCT,
            ADDON_NODE_ARRAY_CONSTRUCT,
            BAD_FORM_LIST_CONSTRUCT,
            CELL_ARRAY_SET_GROW_BY,
        ],
    );
    register_owned_constructors(e);

    e.mem.write(this.addr() + 0x21c, &[0xaa; 0x3fc]);
    for offset in [0x618, 0x619, 0x61a, 0x61b, 0x61c, 0x61d, 0x621, 0x622, 0] {
        e.mem.set_u8(this.addr() + offset, 0x55);
    }
    e.mem.set_u32(this.addr() + 0x62c, 0x1234);
    start_log(e);
    args![this].to_vec()
}

fn prepare_constructor_stores_null_when_an_allocation_fails(e: &mut Engine) -> Vec<u32> {
    let this = handler_engine(e);
    do_nothing(
        e,
        &[
            HANDLER_LIST_CONSTRUCT,
            CELL_ARRAY_CONSTRUCT,
            ADDON_NODE_ARRAY_CONSTRUCT,
            BAD_FORM_LIST_CONSTRUCT,
            CELL_ARRAY_SET_GROW_BY,
        ],
    );
    register_owned_constructors(e);
    e.register_double(HANDLER_OPERATOR_NEW, |_, _| Ret::default());
    e.set_global(IDLE_MANAGER, 0x77u32);
    start_log(e);
    args![this].to_vec()
}

fn prepare_constructor_initialises_and_gives_up_when_the_file_is_missing(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let file = new_file(e);
    let directory = text(e, b"Data\\");
    let name = text(e, b"Gone.esm");

    e.set(file, TESFile::m_filesize, 77);
    e.set(file, TESFile::m_Flags, 0xff);
    args![file, directory, name, 0u32].to_vec()
}

fn prepare_jip_g47_seams_in_the_constructor_and_the_open(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    engine(e);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0047_079d), file_access_hook);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0047_0d56), file_access_hook);
    let file = new_file(e);
    let directory = text(e, b"Data\\");
    let name = text(e, b"Gone.esm");
    e.set_jip_patches(jip_patches::FIXES);
    if stage == 0 {
        return args![file, directory, name, 0u32].to_vec();
    }

    e.call(0x0047_0710, &args![file, directory, name, 0u32]);

    e.set_jip_patches(jip_patches::INSTALLED);
    e.mem.set_u8(file.addr() + 0x29a, 7);
    e.mem.set_u8(file.addr() + 0x20, b'x');
    args![file, directory, name, 0u32].to_vec()
}

fn prepare_constructor_checks_the_header_and_closes_the_opened_file(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(CLOSE_ALL_GROUPS, |_, _| Ret::default());
    e.register_double(READ_HEADER_STATUS, |_, _| ret(1));
    let file = new_file(e);
    let directory = text(e, b"Data\\");
    let name = text(e, b"Fallout.esm");
    e.register_double(BSFILE_READ, |e, a| {
        e.mem.set_u32(a[1], TAG_FILE_HEADER);
        ret(0x18)
    });
    e.register_double(READ_FORM_HEADER, |e, a| {
        e.mem.set_u32(a[0] + 0x240, TAG_RECORD);
        ret(1)
    });
    e.register_double(TYPE_FROM_FORM_TAG, |_, _| ret(7));
    e.register_double(GET_TES_CHUNK, |e, a| {
        e.mem.set_u32(a[0] + 0x258, CHUNK_ID_HEDR);
        Ret::default()
    });
    args![file, directory, name, 0u32].to_vec()
}

fn prepare_placing_needs_a_base_form_and_a_cell_or_a_world_space(e: &mut Engine) -> Vec<u32> {
    let p = placement_setup(e, 0x15, &[]);
    start_log(e);

    e.register_double(CELL_IS_INTERIOR, |_, _| handler_ret(0));

    let (this, position, rotation) = (p.this, p.position, p.rotation);
    args![this, 0u32, position, rotation, 0x6000u32, 0u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_file_loader_reads_the_records_and_reports_the_progress(e: &mut Engine) -> Vec<u32> {
    let (this, reader) = reader_setup(
        e,
        &[
            (FORM_TYPE_GRUP, 4),
            (FORM_TYPE_DEFAULT_OBJECTS, 0),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    let manager = probe_form(e, &[]);
    let manager_object = manager.object;
    e.register_double(DEFAULT_OBJECT_MANAGER_INSTANCE, move |_, _| {
        handler_ret(manager_object)
    });
    start_log(e);
    args![this, reader.file, 1u32].to_vec()
}

fn prepare_file_loader_formats_the_percentage_only_when_it_changes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, reader) = reader_setup(
        e,
        &[
            (FORM_TYPE_GRUP, 4),
            (FORM_TYPE_GRUP, 4),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    e.set_global(LOAD_FORM_TOTAL, 1000u32);

    start_log(e);
    if stage == 0 {
        return args![this, reader.file, 0u32].to_vec();
    }

    e.call(0x0046_7780, &args![this, reader.file, 0u32]);

    e.set_global(LOAD_FORM_DONE, 0u32);
    *reader.cursor.borrow_mut() = 0;
    e.mem.set_u32(reader.file + 0x240 + 0xc, 4);
    e.set_global(LOAD_FORM_TOTAL, 3u32);
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_reports_a_file_that_does_not_open_or_close(e: &mut Engine) -> Vec<u32> {
    let (this, reader) = reader_setup(e, &[(FORM_TYPE_TOFT, 0xffff_ffff)]);
    e.register_double(FILE_OPEN, |_, _| handler_ret(0));
    e.register_double(FILE_CLOSE, |_, _| handler_ret(0));
    do_nothing(e, &[HANDLER_REPORT_ERROR]);
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_result_is_false_when_a_record_fails_and_goes_on(e: &mut Engine) -> Vec<u32> {
    let (this, reader) = reader_setup(
        e,
        &[(FORM_TYPE_TOPIC_INFO, 0), (FORM_TYPE_TOFT, 0xffff_ffff)],
    );
    let info = probe_form(e, &[(0x20, 0)]);
    let object = info.object;
    e.register_double(HANDLER_OPERATOR_NEW, |e, a| handler_ret(e.mem.alloc(a[0])));
    e.register_double(TOPIC_INFO_CONSTRUCT, move |_, _| handler_ret(object));
    e.register_double(TOPIC_INFO_LIST_FUNCTION, |_, _| handler_ret(0));
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_toft_record_with_id_minus_2_moves_the_file(e: &mut Engine) -> Vec<u32> {
    let (this, reader) = reader_setup(e, &[(FORM_TYPE_TOFT, 0xffff_fffe)]);
    e.mem.set_u32(reader.file + 0x264, 0x1000);
    e.mem.set_u32(reader.file + 0x240 + 4, 0x55);
    do_nothing(e, &[FILE_SEEK]);
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_toft_record_after_an_info_record_goes_to_the_topic_info(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, reader, _info) = toft_after(e, FORM_TYPE_TOPIC_INFO);
    do_nothing(e, &[WORLD_STEP_589F50]);
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_toft_record_after_a_world_record_goes_to_the_world_space(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, reader, _world) = toft_after(e, FORM_TYPE_WORLD_SPACE);
    do_nothing(e, &[WORLD_STEP_5857B0]);
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_toft_record_after_a_cell_record_goes_to_an_interior_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, reader, _cell) = toft_after(e, FORM_TYPE_CELL);
    e.register_double(CELL_IS_INTERIOR, |_, _| handler_ret(1));
    do_nothing(e, &[CELL_STEP_54DE80]);
    start_log(e);
    if stage == 0 {
        return args![this, reader.file, 0u32].to_vec();
    }

    e.call(0x0046_7780, &args![this, reader.file, 0u32]);

    let (this, reader, _) = toft_after(e, FORM_TYPE_CELL);
    e.register_double(CELL_IS_INTERIOR, |_, _| handler_ret(0));
    e.register_double(CELL_STEP_54DE80, |_, _| panic!("not an interior cell"));
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_toft_record_without_anything_loaded_does_nothing(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, reader) = reader_setup(
        e,
        &[(FORM_TYPE_TOFT, 0x1100), (FORM_TYPE_TOFT, 0xffff_ffff)],
    );
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_registers_the_editor_id_of_a_loaded_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, reader) = reader_setup(
        e,
        &[
            (FORM_TYPE_DEFAULT_OBJECTS, 0),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    let manager = probe_form(e, &[]);
    let manager_object = manager.object;
    e.register_double(DEFAULT_OBJECT_MANAGER_INSTANCE, move |_, _| {
        handler_ret(manager_object)
    });

    let editor_id = c_string(e, "MyForm");
    let form = probe_form(e, &[(0x130, editor_id)]);
    let form_object = form.object;
    e.register_double(FORM_BY_ID, move |_, _| handler_ret(form_object));
    e.register_double(FORM_GET_TYPE, |_, _| handler_ret(FORM_TYPE_DEFAULT_OBJECTS));
    do_nothing(e, &[FORM_STEP_483870, FORM_STEP_483720]);
    e.set_global(EDITOR_ID_MAP, 0x5500u32);
    do_nothing(e, &[EDITOR_ID_MAP_ADD]);
    start_log(e);
    if stage == 0 {
        return args![this, reader.file, 0u32].to_vec();
    }

    e.call(0x0046_7780, &args![this, reader.file, 0u32]);

    let (this, reader) = reader_setup(
        e,
        &[
            (FORM_TYPE_DEFAULT_OBJECTS, 0),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    let manager = probe_form(e, &[]);
    let manager_object = manager.object;
    e.register_double(DEFAULT_OBJECT_MANAGER_INSTANCE, move |_, _| {
        handler_ret(manager_object)
    });
    let empty = c_string(e, "");
    let form = probe_form(e, &[(0x130, empty)]);
    let form_object = form.object;
    e.register_double(FORM_BY_ID, move |_, _| handler_ret(form_object));
    e.register_double(FORM_GET_TYPE, |_, _| handler_ret(FORM_TYPE_DEFAULT_OBJECTS));
    do_nothing(e, &[FORM_STEP_483870, FORM_STEP_483720]);
    e.register_double(EDITOR_ID_MAP_ADD, |_, _| panic!("no editor id to register"));
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_leaves_the_editor_id_to_the_jg_seam(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{Owner, SiteSlot};
    let (this, reader) = reader_setup(
        e,
        &[
            (FORM_TYPE_DEFAULT_OBJECTS, 0),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    let manager = probe_form(e, &[]);
    let manager_object = manager.object;
    e.register_double(DEFAULT_OBJECT_MANAGER_INSTANCE, move |_, _| {
        handler_ret(manager_object)
    });
    let editor_id = c_string(e, "MyForm");
    let form = probe_form(e, &[(0x130, editor_id)]);
    let form_object = form.object;
    e.register_double(FORM_BY_ID, move |_, _| handler_ret(form_object));
    e.register_double(FORM_GET_TYPE, |_, _| handler_ret(FORM_TYPE_DEFAULT_OBJECTS));
    do_nothing(e, &[FORM_STEP_483870, FORM_STEP_483720]);
    e.set_global(EDITOR_ID_MAP, 0x5500u32);
    e.register_double(EDITOR_ID_MAP_ADD, |_, _| {
        panic!("JG's seam skips the insertion")
    });
    e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0046_79f8), |_, a| {
        a.is_empty().then_some(0)
    });
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_file_loader_tells_the_save_game_about_the_forms_it_loads(e: &mut Engine) -> Vec<u32> {
    let (this, reader) = reader_setup(
        e,
        &[
            (FORM_TYPE_DEFAULT_OBJECTS, 0),
            (FORM_TYPE_TOFT, 0xffff_ffff),
        ],
    );
    let manager = probe_form(e, &[]);
    let manager_object = manager.object;
    e.register_double(DEFAULT_OBJECT_MANAGER_INSTANCE, move |_, _| {
        handler_ret(manager_object)
    });
    let form = probe_form(e, &[]);
    let form_object = form.object;
    e.register_double(FORM_BY_ID, move |_, _| handler_ret(form_object));
    e.register_double(FORM_GET_TYPE, |_, _| handler_ret(FORM_TYPE_DEFAULT_OBJECTS));
    do_nothing(e, &[FORM_STEP_483870, FORM_STEP_483720]);
    e.set_global(SAVE_LOAD_GAME_SINGLETON, 0x4000u32);
    e.register_double(SAVE_LOAD_ACTIVE, |_, _| handler_ret(1));

    e.set_global(SAVE_RECORD_COUNTER, 0xffu32);
    do_nothing(e, &[SAVE_LOAD_TICK, SAVE_LOAD_ANNOUNCE]);
    start_log(e);
    args![this, reader.file, 0u32].to_vec()
}

fn prepare_all_missing_default_objects_are_created(e: &mut Engine) -> Vec<u32> {
    let this = default_objects_engine(e, false);
    start_log(e);
    args![this].to_vec()
}

fn prepare_existing_default_objects_are_kept(e: &mut Engine) -> Vec<u32> {
    let this = default_objects_engine(e, true);
    let _ = list_removals(e);
    start_log(e);
    args![this].to_vec()
}

fn prepare_items_are_taken_out_of_the_barter_container_one_extra_list_at_a_time(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_barter_accessors(e);
    let player = reference_block(e, 0x034a_0000, &[(0x3d0, 0x034a_1000)]);
    e.set_global(PLAYER_SINGLETON, player);
    e.register_double(0x034a_1000, |_, _| handler_ret(0));
    let original = reference_block(e, 0x034b_0000, &[(0x17c, 0x034b_1000)]);
    e.register_double(0x034b_1000, |_, _| handler_ret(0));
    let reference = e.mem.alloc(0x400);
    let form = 0xf0_f0;
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 8, form);

    let found = e.mem.alloc(0x20);
    let list_word = e.mem.alloc(8);
    e.mem.set_u32(found, list_word);
    e.mem.set_u32(found + 8, 0x0f_02);
    let extra = object_with(e, 0x034c_0000, &[(0, 0x034c_1000)]);
    let extra_node = e.mem.alloc(8);
    e.mem.set_u32(extra_node, extra);
    let barter = e.mem.alloc(0x20);
    e.set(this, TESDataHandler::pBarterContainer, Ptr::new(barter));
    e.register_double(INVENTORY_CHANGES_GET_OBJECT_IN_LIST, move |_, a| {
        handler_ret(if a[1] == form { found } else { 0 })
    });
    e.register_double(LIST_FIRST_NODE, move |_, a| {
        handler_ret(if a[0] == found { extra_node } else { 0 })
    });
    e.register_double(EXTRA_GET_COUNT, |_, _| handler_ret(2));
    e.register_double(EXTRA_GET_ORIGINAL_REFERENCE, move |_, _| {
        handler_ret(original)
    });
    e.register_double(EXTRA_REMOVE_ORIGINAL_REFERENCE, |_, _| handler_ret(0));
    e.register_double(EXTRA_REMOVE_OWNERSHIP, |_, _| handler_ret(0));
    e.register_double(EXTRA_ITEMS_IN_LIST, |_, _| handler_ret(1));
    e.register_double(EXTRA_GET_DATA, |_, _| handler_ret(0));
    e.register_double(EXTRA_GET_SCRIPT, |_, _| handler_ret(0));
    e.register_double(REFERENCE_HAS_CONTAINER, |_, _| handler_ret(0));
    let _ = list_removals(e);
    start_log(e);
    if stage == 0 {
        return args![this, entry, 2u32, reference].to_vec();
    }

    e.call(0x0046_f640, &args![this, entry, 2u32, reference]);

    start_log(e);
    if stage == 1 {
        return args![this, entry, 1u32, reference].to_vec();
    }

    e.call(0x0046_f640, &args![this, entry, 1u32, reference]);

    e.register_double(REFERENCE_HAS_CONTAINER, |_, _| handler_ret(1));
    e.register_double(EXTRA_GET_CONTAINER_CHANGES, |_, _| handler_ret(0));
    start_log(e);
    if stage == 2 {
        return args![this, entry, 2u32, reference].to_vec();
    }

    e.call(0x0046_f640, &args![this, entry, 2u32, reference]);

    e.register_double(REFERENCE_HAS_CONTAINER, |_, _| handler_ret(0x0100_0100));
    start_log(e);
    if stage == 3 {
        return args![this, entry, 2u32, reference].to_vec();
    }

    e.call(0x0046_f640, &args![this, entry, 2u32, reference]);

    e.register_double(EXTRA_GET_ORIGINAL_REFERENCE, |_, _| handler_ret(0));
    start_log(e);
    args![this, entry, 5u32, reference].to_vec()
}

fn prepare_barter_container_is_rebuilt_once_when_the_lists_run_out(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = handler_engine(e);
    install_barter_accessors(e);
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 8, 0xf0f0);
    let found = e.mem.alloc(0x20);
    let barter = e.mem.alloc(0x20);
    e.set(this, TESDataHandler::pBarterContainer, Ptr::new(barter));
    e.register_double(INVENTORY_CHANGES_GET_OBJECT_IN_LIST, move |_, _| {
        handler_ret(found)
    });
    e.register_double(LIST_FIRST_NODE, |_, _| handler_ret(0));
    e.register_double(REFERENCE_GET_PARENT_CELL, |_, _| handler_ret(0));
    let reference = e.mem.alloc(0x100);
    start_log(e);
    if stage == 0 {
        return args![this, entry, 3u32, reference].to_vec();
    }

    e.call(0x0046_f640, &args![this, entry, 3u32, reference]);

    e.register_double(INVENTORY_CHANGES_GET_OBJECT_IN_LIST, |_, _| handler_ret(0));
    start_log(e);
    args![this, entry, 3u32, reference].to_vec()
}

#[test]
fn record_decal_count() {
    Diff::new(entry!(0x0046_ebd0, plugin_loading::decal_count(Ptr) -> u16))
        .goes_by_address(RECORD_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_decal_count_is_a_bit_field(e, 0))
        .run()
        .assert_same();
}

#[test]
fn record_masked_record_field() {
    Diff::new(entry!(0x0046_ebf0, plugin_loading::masked_record_field(Ptr, u16, u16) -> i32))
        .goes_by_address(RECORD_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_decal_count_is_a_bit_field(e, 1),
            1 => prepare_decal_count_is_a_bit_field(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn record_count_low_bits() {
    Diff::new(entry!(0x0046_fe10, plugin_loading::count_low_bits(Ptr) -> u32))
        .goes_by_address(RECORD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_leading_bits_0(e),
            1 => prepare_leading_bits_1(e),
            2 => prepare_leading_bits_2(e),
            3 => prepare_leading_bits_3(e),
            4 => prepare_leading_bits_4(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn record_sort_classes_and_races() {
    Diff::new(entry!(
        0x0046_fb50,
        plugin_loading::sort_classes_and_races(Ptr<TESDataHandler>)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_classes_and_races_are_sorted_by_name(e))
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}

#[test]
fn record_load_record_by_id() {
    Diff::new(entry!(
        0x0046_7bd0,
        plugin_loading::load_record_by_id(Ptr<TESDataHandler>, Ptr, u8, Ptr, u8) -> bool
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(RECORD_CALLS)
    .translation_calls_plainly(&[0x0046_0140])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_record_loader_does_not_check_the_form_type_when_the_id_is_unknown(e),
        1 => prepare_reference_record_without_a_cell_is_rejected_unless_allowed(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_append_master_file() {
    Diff::new(entry!(
        0x0046_24b0,
        plugin_loading::append_master_file(Ptr<TESDataHandler>, Ptr) -> bool
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0090_5330, 0x0090_5820])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_scan_adds_a_new_master_file_at_the_end(e),
        1 => prepare_scan_puts_a_new_file_before_a_listed_one_that_is_not_older(e),
        2 => prepare_scan_compares_the_write_times_of_the_listed_and_the_new_file(e),
        3 => prepare_scan_puts_a_new_master_before_a_listed_plugin(e),
        4 => prepare_scan_removes_listed_files_that_fail_to_open(e),
        5 => prepare_scan_destroys_listed_files_that_are_gone_from_the_disk(e),
        6 => prepare_scan_moves_the_masters_of_a_master_up_the_list(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ec_7f1e])
    .run()
    .assert_same();
}

#[test]
fn record_get_file_for_temp_id() {
    Diff::new(entry!(0x0047_4060, plugin_loading::get_file_for_temp_id(u32) -> u32))
        .goes_by_address(RECORD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_file_for_a_temporary_id(e, 0),
            1 => prepare_file_for_a_temporary_id(e, 1),
            2 => prepare_file_for_a_temporary_id(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn record_nth_master_name() {
    Diff::new(entry!(
        0x0047_1a60,
        plugin_loading::nth_master_name(Ptr<TESFile>, u32) -> u32
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_nth_master_name_counts_from_one(e, 0),
        1 => prepare_nth_master_name_counts_from_one(e, 1),
        2 => prepare_nth_master_name_counts_from_one(e, 2),
        3 => prepare_nth_master_name_counts_from_one(e, 3),
        4 => prepare_nth_master_name_counts_from_one(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_destroy_item_list() {
    Diff::new(entry!(0x0047_3270, plugin_loading::destroy_item_list(Ptr)))
        .goes_by_address(RECORD_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_destroying_a_list_deletes_every_item_and_empties_it(e))
        .run()
        .assert_same();
}

#[test]
fn record_open_tes_file() {
    Diff::new(entry!(
        0x0047_0ca0,
        plugin_loading::open_tes_file(Ptr<TESFile>, Ptr, Ptr, u32, u8) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_open_needs_a_directory_and_a_name(e, 0),
        1 => prepare_open_needs_a_directory_and_a_name(e, 1),
        2 => prepare_open_finds_the_file_and_creates_the_bsfile(e),
        3 => prepare_open_reports_missing_files_in_the_error_code(e, 0),
        4 => prepare_open_reports_missing_files_in_the_error_code(e, 1),
        5 => prepare_open_in_mode_zero_reads_the_header_and_retries_with_the_fallback_version(e),
        6 => prepare_write_flag_forces_mode_one_and_calls_the_stub(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_decompress_current_form() {
    Diff::new(entry!(
        0x0047_40a0,
        plugin_loading::decompress_current_form(Ptr<TESFile>)
    ))
    .goes_by_address(&[0x00b4_4000, 0x00b4_5db0])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_decompressing_inflates_the_record_into_a_new_buffer(e),
        1 => prepare_decompressing_swaps_the_size_word_of_a_foreign_file(e),
        2 => prepare_decompressing_skips_records_that_are_not_compressed(e, 0),
        3 => prepare_decompressing_skips_records_that_are_not_compressed(e, 1),
        4 => prepare_decompressing_skips_records_that_are_not_compressed(e, 2),
        5 => prepare_decompressing_skips_records_that_are_not_compressed(e, 3),
        6 => prepare_decompressing_reports_a_short_read(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_get_ext_cell_data_from_file_by_editor_id() {
    Diff::new(entry!(
        0x0046_1cf0,
        plugin_loading::get_ext_cell_data_from_file_by_editor_id(
            Ptr<TESDataHandler>,
            Ptr,
            Ptr,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(&[0x0058_5940, 0x0047_2150])
    .goes_by_address(RECORD_CALLS)
    .translation_calls_plainly(&[0x0046_0140])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_ext_cell_data_of_an_empty_name_is_null_and_zeroes_the_outputs(e, 0),
        1 => prepare_ext_cell_data_of_an_empty_name_is_null_and_zeroes_the_outputs(e, 1),
        2 => prepare_ext_cell_data_from_optimized_files_asks_the_world_spaces(e, 0),
        3 => prepare_ext_cell_data_from_optimized_files_asks_the_world_spaces(e, 1),
        4 => prepare_ext_cell_data_is_read_from_the_file(e),
        5 => prepare_ext_cell_data_swaps_the_coordinates_of_a_file_that_needs_it(e),
        6 => prepare_ext_cell_data_of_a_cell_with_another_name_is_null(e),
        7 => prepare_ext_cell_data_skips_files_that_do_not_open_or_have_no_world_group(e, 0),
        8 => prepare_ext_cell_data_skips_files_that_do_not_open_or_have_no_world_group(e, 1),
        9 => prepare_ext_cell_data_walks_the_groups_inside_the_world_group(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_get_index_file() {
    Diff::new(entry!(
        0x0047_1a10,
        plugin_loading::get_index_file(Ptr<TESFile>, u32) -> Ptr
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_index_file_zero_is_the_file_itself(e, 0),
        1 => prepare_index_file_zero_is_the_file_itself(e, 1),
        2 => prepare_index_file_zero_is_the_file_itself(e, 3),
        3 => prepare_index_file_zero_is_the_file_itself(e, 4),
        4 => prepare_index_file_zero_is_the_file_itself(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_is_dlc_package_name() {
    Diff::new(entry!(
        0x0046_feb0,
        plugin_loading::is_dlc_package_name(Ptr<TESDataHandler>, u32) -> u32
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_package_name_0(e),
        1 => prepare_package_name_1(e),
        2 => prepare_package_name_2(e),
        3 => prepare_package_name_3(e),
        4 => prepare_package_name_4(e),
        5 => prepare_package_name_5(e),
        6 => prepare_package_name_6(e),
        7 => prepare_package_name_7(e),
        8 => prepare_package_name_8(e),
        9 => prepare_package_name_9(e),
        10 => prepare_package_name_10(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_is_file_version_too_high() {
    Diff::new(entry!(
        0x0047_38a0,
        plugin_loading::is_file_version_too_high(Ptr<TESFile>) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_header_version_above_1_34_is_reported(e, 0),
        1 => prepare_a_header_version_above_1_34_is_reported(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_easy_write() {
    Diff::new(entry!(
        0x0047_3110,
        plugin_loading::easy_write(Ptr<TESFile>, u32, u32) -> u32
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_easy_write_reports_a_short_write(e, 0),
        1 => prepare_easy_write_reports_a_short_write(e, 1),
        2 => prepare_easy_write_reports_a_short_write(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_file_matches_key() {
    Diff::new(entry!(
        0x0047_3ff0,
        plugin_loading::file_matches_key(u32, Ptr<TESFile>) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_key_check_passes_without_a_map_a_key_or_an_entry(e, 0),
        1 => prepare_key_check_passes_without_a_map_a_key_or_an_entry(e, 1),
        2 => prepare_key_check_passes_without_a_map_a_key_or_an_entry(e, 2),
        3 => prepare_key_check_passes_without_a_map_a_key_or_an_entry(e, 3),
        4 => prepare_key_check_compares_with_the_root_of_the_parent_chain(e, 0),
        5 => prepare_key_check_compares_with_the_root_of_the_parent_chain(e, 1),
        6 => prepare_key_check_compares_with_the_root_of_the_parent_chain(e, 2),
        7 => prepare_key_check_compares_with_the_root_of_the_parent_chain(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_get_global() {
    Diff::new(entry!(
        0x0046_1700,
        plugin_loading::get_global(Ptr<TESDataHandler>, Ptr) -> Ptr
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_global_finds_the_global_by_editor_id(e, 0),
        1 => prepare_get_global_finds_the_global_by_editor_id(e, 1),
        2 => prepare_get_global_on_an_empty_list_is_null(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_close_tes() {
    Diff::new(entry!(
        0x0047_1130,
        plugin_loading::close_tes(Ptr<TESFile>) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_close_does_nothing_when_the_handler_says_not_to(e),
        1 => prepare_close_destroys_the_bsfile_and_closes_the_groups(e),
        2 => prepare_close_replaces_the_original_with_the_saved_temporary_file(e),
        3 => prepare_close_without_an_extension_appends_it_to_the_temporary_name(e),
        4 => prepare_close_reports_a_failed_delete(e),
        5 => prepare_close_reports_a_failed_rename(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_set_offset() {
    Diff::new(entry!(
        0x0047_23a0,
        plugin_loading::set_offset(Ptr<TESFile>, u32) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_offset_seeks_and_loads_the_record_there(e),
        1 => prepare_set_offset_refuses_the_end_of_the_file(e),
        2 => prepare_set_offset_reports_a_failed_seek(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_group_needs_check() {
    Diff::new(entry!(
        0x0046_95a0,
        plugin_loading::group_needs_check(Ptr<TESDataHandler>, Ptr, Ptr) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_group_check_is_true_for_a_plugin_that_is_not_a_master_and_not_a_save(e),
        1 => prepare_group_check_refuses_the_group_types_4_5_and_9(e, 0),
        2 => prepare_group_check_refuses_the_group_types_4_5_and_9(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_check_for_ni_raw_image_data() {
    Diff::new(entry!(
        0x0046_f0c0,
        plugin_loading::check_for_ni_raw_image_data(Ptr<TESDataHandler>, u32)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_raw_image_data_is_found_in_the_file(e, 0),
        1 => prepare_raw_image_data_is_found_in_the_file(e, 1),
        2 => prepare_raw_image_data_is_found_in_the_file(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_destroy_thread_files() {
    Diff::new(entry!(
        0x0047_3a10,
        plugin_loading::destroy_thread_files(Ptr<TESFile>)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destroying_the_per_thread_copies_deletes_them_and_the_map(e, 0),
        1 => prepare_destroying_the_per_thread_copies_deletes_them_and_the_map(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0043_8af0])
    .run()
    .assert_same();
}

#[test]
fn record_check_models() {
    Diff::new(entry!(
        0x0046_ddb0,
        plugin_loading::check_models(Ptr<TESDataHandler>, u8)
    ))
    .goes_by_address(&[INSPECT_HAVOK_OBJECTS])
    .goes_by_address(RECORD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_report_is_skipped_by_its_setting(e),
        1 => prepare_missing_model_is_retried_with_an_x_prefix_and_logged(e, 0),
        2 => prepare_missing_model_is_retried_with_an_x_prefix_and_logged(e, 1),
        3 => prepare_model_without_a_name_is_reported_unless_its_kind_allows_it(e, 0),
        4 => prepare_model_without_a_name_is_reported_unless_its_kind_allows_it(e, 1),
        5 => prepare_unknown_object_type_is_logged_and_deleted_objects_are_skipped(e, 0),
        6 => prepare_unknown_object_type_is_logged_and_deleted_objects_are_skipped(e, 1),
        7 => prepare_existing_model_is_loaded_and_its_textures_checked(e),
        8 => prepare_collision_info_is_printed_for_non_actor_models(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_clean_up_bad_forms() {
    Diff::new(entry!(
        0x0046_4e50,
        plugin_loading::clean_up_bad_forms(Ptr<TESDataHandler>)
    ))
    .goes_by_address(&[0x0055_9c30])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_bad_form_clean_up_destroys_the_forms_and_restores_the_flag(e),
        1 => prepare_bad_form_clean_up_only_logs_when_the_list_is_not_empty_and_the_flag_is_set(e),
        2 => prepare_bad_form_clean_up_destroys_the_forms_when_the_flag_is_clear(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_set_offset_chunk() {
    Diff::new(entry!(
        0x0047_24f0,
        plugin_loading::set_offset_chunk(Ptr<TESFile>, u32) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_offset_chunk_refuses_a_compressed_record(e),
        1 => prepare_set_offset_chunk_moves_inside_the_record(e),
        2 => prepare_set_offset_chunk_refuses_an_offset_outside_the_record(e, 0),
        3 => prepare_set_offset_chunk_refuses_an_offset_outside_the_record(e, 1),
        4 => prepare_set_offset_chunk_reports_a_failed_seek(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_add_form_to_data_handler() {
    Diff::new(entry!(
        0x0046_03b0,
        plugin_loading::add_form_to_data_handler(Ptr<TESDataHandler>, Ptr) -> bool
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0054_8230])
    .goes_by_address(RECORD_CALLS)
    .translation_calls_plainly(&[0x0046_0140])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_form_ignores_a_null_form(e),
        1 => prepare_add_form_of_type_0x37_uses_the_list_4_bytes_into_its_accessor_result(e),
        2 => prepare_add_form_of_type_0x39_goes_to_the_interior_cells_only_when_flagged(e, 0),
        3 => prepare_add_form_of_type_0x39_goes_to_the_interior_cells_only_when_flagged(e, 1),
        4 => prepare_add_form_of_type_0x10_hands_effect_settings_to_their_registry(e, 0),
        5 => prepare_add_form_of_type_0x10_hands_effect_settings_to_their_registry(e, 1),
        6 => prepare_add_reference_to_the_cell_it_is_in(e),
        7 => {
            prepare_add_reference_without_a_parent_cell_tries_the_preferred_cell_then_the_position(
                e, 0,
            )
        }
        8 => {
            prepare_add_reference_without_a_parent_cell_tries_the_preferred_cell_then_the_position(
                e, 1,
            )
        }
        9 => prepare_add_reference_updates_the_persistence_flags(e),
        10 => prepare_add_reference_that_is_not_a_reference_does_nothing(e),
        11 => prepare_add_form_of_other_types_goes_to_the_object_list(e, 0),
        12 => prepare_add_form_of_other_types_goes_to_the_object_list(e, 1),
        13 => prepare_add_form_of_other_types_goes_to_the_object_list(e, 2),
        14 => prepare_add_form_of_type_0x58_adds_the_addon_node_first(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_start_form() {
    Diff::new(entry!(
        0x0047_2e60,
        plugin_loading::start_form(Ptr<TESFile>, Ptr)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_start_form_fills_the_save_header_and_writes_it(e))
    .run()
    .assert_same();
}

#[test]
fn record_create_form_of_type() {
    Diff::new(entry!(0x0046_5110, plugin_loading::create_form_of_type(u8) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .goes_by_address(RECORD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_create_form_of_type_allocates_and_constructs_by_the_table(e, 0),
            1 => prepare_create_form_of_type_allocates_and_constructs_by_the_table(e, 1),
            2 => prepare_create_form_of_type_uses_the_aligned_allocator_for_two_types(e, 0),
            3 => prepare_create_form_of_type_uses_the_aligned_allocator_for_two_types(e, 1),
            4 => prepare_create_form_of_type_adjusts_the_result_of_two_types(e, 0),
            5 => prepare_create_form_of_type_adjusts_the_result_of_two_types(e, 1),
            6 => prepare_create_form_of_type_0x59_passes_two_extra_arguments(e),
            7 => prepare_create_form_of_type_returns_null_when_the_allocation_fails(e),
            8 => prepare_create_form_of_type_logs_a_type_without_a_row(e, 0),
            9 => prepare_create_form_of_type_logs_a_type_without_a_row(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn record_destroy_file() {
    Diff::new(entry!(
        0x0047_09f0,
        plugin_loading::destroy_file(Ptr<TESFile>)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_destructor_frees_both_lists_and_the_tables(e))
    .run()
    .assert_same();
}

#[test]
fn record_check_first_header() {
    Diff::new(entry!(
        0x0047_1e60,
        plugin_loading::check_first_header(Ptr<TESFile>)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_first_header_with_the_expected_tag_needs_no_conversion(e),
        1 => prepare_first_header_in_the_other_byte_order_is_swapped_and_flagged(e),
        2 => prepare_first_header_with_an_unknown_tag_leaves_the_bit_alone(e),
        3 => prepare_first_header_does_nothing_without_a_file_or_a_read(e, 0),
        4 => prepare_first_header_does_nothing_without_a_file_or_a_read(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_check_icons() {
    Diff::new(entry!(
        0x0046_ec10,
        plugin_loading::check_icons(Ptr<TESDataHandler>)
    ))
    .goes_by_address(&[0x004b_1b60])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_missing_icons_and_textures_are_logged(e),
        1 => prepare_icon_report_is_skipped_by_its_setting_or_without_forms(e, 0),
        2 => prepare_icon_report_is_skipped_by_its_setting_or_without_forms(e, 1),
        3 => prepare_icon_report_is_skipped_by_its_setting_or_without_forms(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_master_size_matches() {
    Diff::new(entry!(
        0x0047_1af0,
        plugin_loading::master_size_matches(Ptr<TESFile>) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_size_check_compares_the_recorded_size_with_the_file_on_disk(e, 0),
        1 => prepare_size_check_compares_the_recorded_size_with_the_file_on_disk(e, 1),
        2 => prepare_size_check_compares_the_recorded_size_with_the_file_on_disk(e, 2),
        3 => prepare_size_check_treats_a_missing_file_as_size_zero(e, 0),
        4 => prepare_size_check_treats_a_missing_file_as_size_zero(e, 1),
        5 => prepare_size_check_treats_a_missing_file_as_size_zero(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_find_form() {
    Diff::new(entry!(
        0x0047_34d0,
        plugin_loading::find_form(Ptr<TESFile>, Ptr) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_find_form_refuses_what_cannot_be_searched(e, 0),
        1 => prepare_find_form_refuses_what_cannot_be_searched(e, 1),
        2 => prepare_find_form_refuses_what_cannot_be_searched(e, 2),
        3 => prepare_find_form_refuses_what_cannot_be_searched(e, 3),
        4 => prepare_find_form_refuses_what_cannot_be_searched(e, 4),
        5 => prepare_find_form_scans_the_records_for_its_tag_and_id(e),
        6 => prepare_find_form_skips_the_groups_the_form_refuses(e),
        7 => prepare_find_form_gives_up_at_the_end_of_the_records(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_check_textures_recurse() {
    Diff::new(entry!(
        0x0046_e910,
        plugin_loading::check_textures_recurse(Ptr<TESDataHandler>, u32, u32)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_scene_graph_textures_go_to_the_sink(e, 0),
        1 => prepare_scene_graph_textures_go_to_the_sink(e, 1),
        2 => prepare_scene_graph_textures_go_to_the_sink(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_read_chunk_header() {
    Diff::new(entry!(
        0x0047_2d30,
        plugin_loading::read_chunk_header(Ptr<TESFile>) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_read_chunk_header_reads_six_bytes_from_the_file(e, 0),
        1 => prepare_read_chunk_header_reads_six_bytes_from_the_file(e, 1),
        2 => prepare_read_chunk_header_converts_a_foreign_byte_order(e),
        3 => prepare_read_chunk_header_of_a_compressed_record_comes_from_the_buffer(e, 0),
        4 => prepare_read_chunk_header_of_a_compressed_record_comes_from_the_buffer(e, 1),
        5 => prepare_read_chunk_header_of_an_xxxx_chunk_takes_the_size_from_its_data(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_gen_index_table() {
    Diff::new(entry!(
        0x0047_1870,
        plugin_loading::gen_index_table(Ptr<TESFile>, Ptr, u8) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_index_file_zero_is_the_file_itself(e, 2),
        1 => prepare_index_table_maps_each_master_to_its_loaded_file(e),
        2 => prepare_index_table_reports_missing_masters(e, 0),
        3 => prepare_index_table_reports_missing_masters(e, 1),
        4 => prepare_index_table_without_masters_frees_the_old_table(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_advance_header() {
    Diff::new(entry!(
        0x0047_21d0,
        plugin_loading::advance_header(Ptr<TESFile>) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_advancing_over_a_header_only_tag_skips_just_the_header(e, 0),
        1 => prepare_advancing_over_a_header_only_tag_skips_just_the_header(e, 1),
        2 => prepare_advancing_seeks_and_reads_the_next_header(e),
        3 => prepare_advancing_does_not_seek_when_the_file_is_already_there(e),
        4 => prepare_advancing_reports_a_failed_seek(e),
        5 => prepare_advancing_reports_a_record_that_cannot_be_read(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_start_and_end_groups_for_form() {
    Diff::new(entry!(
        0x0047_36c0,
        plugin_loading::start_and_end_groups_for_form(Ptr<TESFile>, Ptr)
    ))
    .goes_by_address(&[0x0044_0e30])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_groups_for_a_form_are_left_alone_for_a_null_form_or_type_one(e, 0),
        1 => prepare_groups_for_a_form_are_left_alone_for_a_null_form_or_type_one(e, 1),
        2 => prepare_groups_the_form_refuses_are_ended(e),
        3 => prepare_missing_groups_are_started(e),
        4 => prepare_a_form_that_cannot_build_its_group_is_reported(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_unregister_file() {
    Diff::new(entry!(
        0x0047_3d90,
        plugin_loading::unregister_file(Ptr<TESFile>)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_unregistering_an_unregistered_file_does_nothing(e),
        1 => prepare_unregistering_the_last_file_deletes_the_map(e),
        2 => prepare_unregistering_one_of_several_removes_only_its_keys(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0043_8af0])
    .run()
    .assert_same();
}

#[test]
fn record_get_thread_safe_file_for_thread() {
    Diff::new(entry!(
        0x0047_3ae0,
        plugin_loading::get_thread_safe_file_for_thread(Ptr<TESFile>, u32) -> Ptr<TESFile>
    ))
    .goes_by_address(RECORD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_missing_per_thread_copy_is_built_and_stored(e),
        1 => prepare_a_known_per_thread_copy_is_answered_without_building(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_destroy_handler() {
    Diff::new(entry!(
        0x0045_d970,
        plugin_loading::destroy_handler(Ptr<TESDataHandler>)
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destructor_deletes_the_owned_objects_then_the_members(e),
        1 => prepare_destructor_skips_the_objects_that_are_not_there(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0043_8af0])
    .run()
    .assert_same();
}

#[test]
fn record_unload_cell() {
    Diff::new(entry!(
        0x0046_2290,
        plugin_loading::unload_cell(Ptr<TESDataHandler>, Ptr)
    ))
    .goes_by_address(&[0x0055_2bd0, 0x0054_b750])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_unload_cell_runs_its_steps_in_the_games_order(e),
        1 => prepare_unload_cell_of_an_interior_cell_leaves_the_land_and_world_alone(e),
        2 => prepare_unload_cell_sets_the_thread_flag_around_the_work(e),
        3 => prepare_unload_cell_ignores_null_and_flagged_cells(e, 0),
        4 => prepare_unload_cell_ignores_null_and_flagged_cells(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_create_barter_container() {
    Diff::new(entry!(
        0x0046_f310,
        plugin_loading::create_barter_container(Ptr<TESDataHandler>, u32)
    ))
    .goes_by_address(&[0x004d_26d0, 0x0054_b260, 0x0090_5330])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_barter_container_is_built_for_a_reference_and_its_merchant(e, 0),
        1 => prepare_barter_container_is_built_for_a_reference_and_its_merchant(e, 1),
        2 => prepare_equipped_weapon_loses_its_extra_count_in_the_barter_container(e),
        3 => prepare_worn_weapon_entry_is_removed_from_the_barter_container(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_read_sized_chunk() {
    Diff::new(entry!(
        0x0047_2890,
        plugin_loading::read_sized_chunk(Ptr<TESFile>, Ptr, u32) -> bool
    ))
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_chunk_data_of_an_empty_chunk_is_trivially_read(e),
        1 => prepare_chunk_data_reads_the_whole_chunk_from_the_file(e),
        2 => prepare_chunk_data_reports_a_short_read(e),
        3 => prepare_chunk_data_truncates_to_the_buffer_size(e),
        4 => prepare_chunk_data_reports_a_short_read_of_a_truncated_chunk(e),
        5 => prepare_chunk_data_of_a_compressed_record_comes_from_the_decompressed_form(e, 0),
        6 => prepare_chunk_data_of_a_compressed_record_comes_from_the_decompressed_form(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_tes_data_handler() {
    Diff::new(entry!(
        0x0045_d270,
        plugin_loading::tes_data_handler(Ptr<TESDataHandler>) -> Ptr<TESDataHandler>
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_builds_the_lists_and_the_owned_objects(e),
        1 => prepare_constructor_stores_null_when_an_allocation_fails(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_tes_file() {
    Diff::new(entry!(
        0x0047_0710,
        plugin_loading::tes_file(Ptr<TESFile>, Ptr, Ptr, u32) -> Ptr<TESFile>
    ))
    .goes_by_address(RECORD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_initialises_and_gives_up_when_the_file_is_missing(e),
        1 => prepare_jip_g47_seams_in_the_constructor_and_the_open(e, 0),
        2 => prepare_jip_g47_seams_in_the_constructor_and_the_open(e, 1),
        3 => prepare_constructor_checks_the_header_and_closes_the_opened_file(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_place_reference_in_world() {
    Diff::new(entry!(
        0x0046_98a0,
        plugin_loading::place_reference_in_world(
            Ptr<TESDataHandler>,
            u32,
            Ptr,
            Ptr,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> u32
    ))
    .goes_by_address(RECORD_CALLS)
    .translation_calls_plainly(&[0x0046_9860])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_placing_needs_a_base_form_and_a_cell_or_a_world_space(e))
    .run()
    .assert_same();
}

#[test]
fn record_load_file_records() {
    Diff::new(entry!(
        0x0046_7780,
        plugin_loading::load_file_records(Ptr<TESDataHandler>, Ptr, u8) -> bool
    ))
    .goes_by_address(&[0x0058_57b0, 0x0047_2150])
    .goes_by_address(RECORD_CALLS)
    .translation_calls_plainly(&[0x0046_0140])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_file_loader_reads_the_records_and_reports_the_progress(e),
        1 => prepare_file_loader_formats_the_percentage_only_when_it_changes(e, 0),
        2 => prepare_file_loader_formats_the_percentage_only_when_it_changes(e, 1),
        3 => prepare_file_loader_reports_a_file_that_does_not_open_or_close(e),
        4 => prepare_file_loader_result_is_false_when_a_record_fails_and_goes_on(e),
        5 => prepare_file_loader_toft_record_with_id_minus_2_moves_the_file(e),
        6 => prepare_file_loader_toft_record_after_an_info_record_goes_to_the_topic_info(e),
        7 => prepare_file_loader_toft_record_after_a_world_record_goes_to_the_world_space(e),
        8 => prepare_file_loader_toft_record_after_a_cell_record_goes_to_an_interior_cell(e, 0),
        9 => prepare_file_loader_toft_record_after_a_cell_record_goes_to_an_interior_cell(e, 1),
        10 => prepare_file_loader_toft_record_without_anything_loaded_does_nothing(e),
        11 => prepare_file_loader_registers_the_editor_id_of_a_loaded_form(e, 0),
        12 => prepare_file_loader_registers_the_editor_id_of_a_loaded_form(e, 1),
        13 => prepare_file_loader_leaves_the_editor_id_to_the_jg_seam(e),
        14 => prepare_file_loader_tells_the_save_game_about_the_forms_it_loads(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn record_generate_default_objects() {
    Diff::new(entry!(
        0x0046_a370,
        plugin_loading::generate_default_objects(Ptr<TESDataHandler>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0058_ea10, 0x005e_3600, 0x0090_5330])
    .goes_by_address(&[CLIMATE_MAKE_DEFAULT, IMAGE_SPACE_MODIFIER_CONSTRUCT])
    .goes_by_address(RECORD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_all_missing_default_objects_are_created(e),
        1 => prepare_existing_default_objects_are_kept(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0040_ca50, 0x0063_c8f0])
    .run()
    .assert_same();
}

#[test]
fn record_remove_item_barter_container() {
    Diff::new(entry!(
        0x0046_f640,
        plugin_loading::remove_item_barter_container(Ptr<TESDataHandler>, u32, i32, u32)
    ))
    .goes_by_address(&[0x0090_5330])
    .goes_by_address(RECORD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_items_are_taken_out_of_the_barter_container_one_extra_list_at_a_time(e, 0),
        1 => prepare_items_are_taken_out_of_the_barter_container_one_extra_list_at_a_time(e, 1),
        2 => prepare_items_are_taken_out_of_the_barter_container_one_extra_list_at_a_time(e, 2),
        3 => prepare_items_are_taken_out_of_the_barter_container_one_extra_list_at_a_time(e, 3),
        4 => prepare_items_are_taken_out_of_the_barter_container_one_extra_list_at_a_time(e, 4),
        5 => prepare_barter_container_is_rebuilt_once_when_the_lists_run_out(e, 0),
        6 => prepare_barter_container_is_rebuilt_once_when_the_lists_run_out(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn master_size_stores_both_halves_returned_by_swap() {
    Diff::new(entry!(
        0x0047_17f0,
        plugin_loading::swap_master_size(Ptr, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        let at = e.mem.alloc(8);
        e.mem.set_u32(at, c.word(0));
        e.mem.set_u32(at + 4, c.word(1));
        e.register_double(0x00ec_3bf0, |_, a| Ret {
            eax: a[1].swap_bytes(),
            edx: a[0].swap_bytes(),
            ..Ret::default()
        });
        vec![at, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn plugin_header_opens_rewinds_reads_masters_and_records_group_status() {
    Diff::new(entry!(
        0x0047_1400,
        plugin_loading::load_plugin_header(Ptr<TESFile>) -> u32
    ))
    .goes_by_address(&[
        0x0047_0bc0,
        0x0047_0ca0,
        0x0047_1f80,
        0x0047_2890,
        0x0040_1660,
        0x0040_1680,
        0x0047_26f0,
        0x0047_31c0,
        0x0047_2660,
        0x0047_2150,
        0x0046_4df0,
        0x0047_0b90,
        0x0090_5820,
        0x0040_1000,
        0x0040_37f0,
        0x005a_6b10,
        0x0047_17f0,
        0x0047_1820,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        let mode = c.word(0);
        let swap = c.word(1);
        let file = e.mem.alloc(0x42c);
        let stream = e.mem.alloc(4);
        let table = e.mem.alloc(0x2c);
        e.mem.set_u32(stream, table);
        e.mem.set_u32(table + 0x28, 0x00ff_a000);
        if mode == 2 {
            e.mem.set_u32(file + 0x10, stream);
        }
        e.map(0x0118_7014, 4);
        let tag = u32::from_le_bytes(*b"TES4");
        e.mem.set_u32(0x0118_7014, tag);
        if mode != 1 {
            e.mem.set_u32(file + 0x240, tag);
        }
        e.mem.set_u32(file + 0x248, 0x81);
        e.mem.set_u32(file + 0x3e8, 0x3e00_0012);
        e.mem.set_u8(file + 0x40c, 7);
        e.mem.set_u32(file + 0x258, u32::from_le_bytes(*b"HEDR"));
        e.register_double(0x0047_0ca0, move |e, a| {
            if mode != 0 {
                e.mem.set_u32(a[0] + 0x10, stream);
            }
            ret(u32::from(mode != 0))
        });
        e.register_double(0x00ff_a000, |_, _| ret(0x1234));
        for address in [
            0x0047_0bc0,
            0x0047_1f80,
            0x0040_37f0,
            0x005a_6b10,
            0x0047_2150,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(0x0047_2890, move |e, a| {
            if a[2] == 12 {
                e.mem
                    .set_u32(a[1] + 8, if mode == 3 { 0x1234_5678 } else { 0x42 });
            } else {
                e.mem.set_u64(a[1], 0x0102_0304_0506_0708);
            }
            ret(1)
        });
        e.register_double(0x0040_1660, |_, _| ret(16));
        e.register_double(0x0040_1680, move |_, _| ret(swap));
        e.register_double(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
        e.register_double(0x0046_4df0, |_, a| ret(a[0] + 0x3ec));
        e.register_double(0x0047_0b90, |_, a| ret(a[0] + 0x3f4));
        e.register_double(0x0090_5820, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            Ret::default()
        });
        e.register_double(0x0047_17f0, |e, a| {
            e.mem.set_u64(a[0], e.mem.u64(a[0]).swap_bytes());
            Ret::default()
        });
        let mut tags = [*b"CNAM", *b"SNAM", *b"MAST", *b"DATA", *b"XXXX"].into_iter();
        e.register_double(0x0047_26f0, move |e, a| {
            if let Some(tag) = tags.next() {
                e.mem.set_u32(a[0] + 0x258, u32::from_le_bytes(tag));
                ret(1)
            } else {
                ret(0)
            }
        });
        e.register_double(0x0047_31c0, |e, a| {
            e.mem.set_u8(a[0] + 0x40c, a[1] as u8);
            Ret::default()
        });
        let mut kinds = [
            1,
            1,
            3,
            if mode == 4 {
                0x102
            } else if mode == 5 {
                0
            } else {
                3
            },
        ]
        .into_iter();
        e.register_double(0x0047_2660, move |_, _| ret(kinds.next().unwrap()));
        e.register_double(0x0047_1820, |e, a| {
            e.mem.set_u8(a[0] + 0x298, a[1] as u8);
            Ret::default()
        });
        vec![file]
    })
    .run()
    .assert_same();
}
