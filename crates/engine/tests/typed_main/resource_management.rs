use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::main_unit::resource_management;
use resource_management::{IntSeenData, TESSound};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABSOLUTE_VALUE: u32 = 0x0072_fa60;
const ACQUIRE_OBJECT_CONSTRUCT: u32 = 0x0090_6dc0;
const ACTOR_BASE_004181E0: u32 = 0x0041_81e0;
const ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const ALLOCATE: u32 = 0x00aa_1070;
const AMBIENT_LOOP: u32 = 0x011d_d0d8;
const AMBIENT_REPLACED_FLAG: u32 = 0x011d_cfb0;
const ARRAY_CONSTRUCT: u32 = 0x0084_5300;
const ARRAY_COUNT: u32 = 0x0044_ddc0;
const ARRAY_DESTROY: u32 = 0x0072_ba80;
const ARRAY_ELEMENT: u32 = 0x0069_50d0;
const ARRAY_NEXT_INDEX: u32 = 0x0084_5460;
const ARRAY_REALLOCATE: u32 = 0x006a_2770;
const AUDIO: u32 = 0x5000_0000;
const AUDIO_00AD7740: u32 = 0x00ad_7740;
const AUDIO_ALLOCATE: u32 = 0x0040_1000;
const AUDIO_DATA_HANDLER: u32 = 0x011c_3f2c;
const AUDIO_ELAPSED_TIME: u32 = 0x0063_d040;
const AUDIO_FORM_ID: u32 = 0x0084_e3a0;
const AUDIO_GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_IS_MUTED: u32 = 0x005b_b4d0;
const AUDIO_LISTENER_UNDERWATER: u32 = 0x00ad_7c50;
const AUDIO_MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const AUDIO_MAP_NEXT: u32 = 0x006b_7f20;
const AUDIO_PAUSE: u32 = 0x007e_b8a0;
const AUDIO_PRECACHE: u32 = 0x00ad_7fa0;
const AUDIO_PRECACHE_FORM: u32 = 0x00ad_8100;
const AUDIO_RESUME: u32 = 0x007e_c380;
const AUDIO_SET_ENVIRONMENT: u32 = 0x00ad_79b0;
const AUDIO_SET_GAME_HOUR: u32 = 0x00ad_77f0;
const AUDIO_SET_MUTE: u32 = 0x00ad_7230;
const BIT_COUNT: u32 = 0x011a_31ec;
const BIT_SQUARE_SIZE: u32 = 0x011a_31e8;
const BUFFER_LOAD_RAW: u32 = 0x0086_4980;
const BUFFER_LOAD_VARIABLE: u32 = 0x0086_4a60;
const CELLS_MAP_NITMAP_BASE_CONSTRUCT: u32 = 0x0084_4690;
const CELLS_MAP_NITMAP_BASE_DESTRUCT: u32 = 0x0084_4840;
const CELLS_MAP_NITMAP_VTABLE: u32 = 0x0107_ebe8;
const CELLS_MAP_VTABLE: u32 = 0x0107_e950;
const CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT: u32 = 0x0084_4a40;
const CELL_BLOCKS_MAP_NITMAP_VTABLE: u32 = 0x0107_ec28;
const CELL_BLOCK_KEY: u32 = 0x0054_41b0;
const CELL_COORDINATE_KEY: u32 = 0x0058_7410;
const CELL_GET_ACOUSTIC_SPACE: u32 = 0x0054_7590;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_SUB_BLOCK_KEY: u32 = 0x0054_4210;
const CHANCE_DIVISOR: u32 = 0x0107_c898;
const COPY_SOUND_DATA: u32 = 0x004e_75d0;
const COPY_STRING: u32 = 0x0040_6d30;
const CURRENT_SPACE: u32 = 0x011d_cfb4;
const CURRENT_TIME_SLOT: u32 = 0x011d_cfac;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_FLAG: u32 = 0x0045_16b0;
const DATA_HANDLER_HEAD_NODE: u32 = 0x0051_f550;
const DAWN_TIME: u32 = 0x011f_6dc0;
const DAY_TIME: u32 = 0x011f_6dcc;
const DELETE: u32 = 0x0ed0_0000;
const DUSK_TIME: u32 = 0x011f_6dd8;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const ENTRY_TEST_MASK: u32 = 0x0046_1580;
const EXTERIOR_BLOCK_KEY: u32 = 0x0054_4280;
const EXTERIOR_SUB_BLOCK_KEY: u32 = 0x0054_42c0;
const FALLBACK_HEIGHT: u32 = 0x004d_c200;
const FALLBACK_WIDTH: u32 = 0x004d_c1f0;
const FAS_FADE_IN_TIME: u32 = 0x011d_d094;
const FAS_FADE_OUT_TIME: u32 = 0x011d_d050;
const FAS_FADE_START_TIME: u32 = 0x011d_d044;
const FILE_CURRENT_FORM: u32 = 0x0046_2270;
const FILE_FOR_TEMP_ID: u32 = 0x0047_4060;
const FILE_GET_OPTIMIZED: u32 = 0x0047_1ca0;
const FILE_MAP_GET_AT: u32 = 0x0085_3130;
const FILE_MAP_NITMAP_BASE_DESTRUCT: u32 = 0x0084_4e80;
const FILE_MAP_SET_AT: u32 = 0x0084_4700;
const FILE_NEXT_FORM: u32 = 0x0047_2150;
const FILE_POSITION: u32 = 0x0046_7bb0;
const FILE_REWIND: u32 = 0x0047_1f80;
const FILE_SET_OFFSET: u32 = 0x0047_23a0;
const FILE_SKIP_GROUP: u32 = 0x0047_3660;
const FIVE: u32 = 0x0102_0998;
const FLOAT_ABSOLUTE_VALUE: u32 = 0x0040_8840;
const FLOAT_TO_INT_00406D90: u32 = 0x0040_6d90;
const FORMS_IN_FILE_MAP_VTABLE: u32 = 0x0107_e9d0;
const FORMS_MAP_NITMAP_BASE_CONSTRUCT: u32 = 0x0084_4590;
const FORMS_MAP_NITMAP_BASE_DESTRUCT: u32 = 0x0084_4660;
const FORMS_MAP_NITMAP_DESTRUCT: u32 = 0x0084_4600;
const FORMS_MAP_TEST_FLAGS: u32 = 0x0045_2420;
const FORMS_MAP_VTABLE: u32 = 0x0107_e930;
const FORM_BY_ID: u32 = 0x0048_39c0;
const FORM_PARENT_CELL: u32 = 0x0059_bb30;
const FORM_DATA_GET_AT: u32 = 0x0084_43f0;
const FORM_DATA_MAKE: u32 = 0x004b_0680;
const FORM_DATA_NITMAP_BASE_DESTRUCT: u32 = 0x0084_44d0;
const FORM_DATA_NITMAP_DESTRUCT: u32 = 0x0084_4470;
const FORM_DATA_SET_AT: u32 = 0x0084_4310;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_KEY_00460140: u32 = 0x0046_0140;
const FORM_OBJECT_0068EFB0: u32 = 0x0068_efb0;
const FORM_TEST_00425FD0: u32 = 0x0042_5fd0;
const FORM_TEST_00440DA0: u32 = 0x0044_0da0;
const FORM_TEST_00549580: u32 = 0x0054_9580;
const FORM_TEST_00565450: u32 = 0x0056_5450;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_VTABLE: u32 = 0x0700_0000;
const GET_CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
const GET_LOCATION_CELL_OR_WORLD: u32 = 0x0084_6190;
const GET_SAVED_ACQUIRE_OBJECT: u32 = 0x008d_8520;
const GET_SOUND: u32 = 0x0046_16c0;
const HALF: u32 = 0x0101_6248;
const HALF_SECOND_SCALE: u32 = 0x0103_01a8;
const HANDLER_GET_COMPILED_FILE: u32 = 0x0046_5010;
const HANDLER_LOAD_RECORD: u32 = 0x0046_7bd0;
const HEIGHT_OFFSET: u32 = 0x0102_31d8;
const IMPACT_MIXER_INIT_FOOTSTEPS: u32 = 0x0083_9ab0;
const IMPACT_MIXER_UPDATE: u32 = 0x0083_9d30;
const INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
const INIT_WORN: u32 = 0x0060_47c0;
const INT_SEEN_DATA_VTABLE: u32 = 0x0108_3fe4;
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const LAST_REGION_UPDATE: u32 = 0x011d_cfc0;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LENGTH: u32 = 0x0ed0_001c;
const LISTENER_POSITION_FUNCTION: u32 = 0x00ff_0002;
const LISTENER_POSITION_SLOT: u32 = 0xc;
const LIST_NODE_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NODE_NEXT: u32 = 0x0072_6070;
const LOCK_ACOUSTIC_SPACE: u32 = 0x011d_cfa7;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MAP_INITIALIZER: u32 = 0x0084_53a0;
const MAP_IS_EMPTY: u32 = 0x0069_b080;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const MEMBER_DESTRUCT_0044FB00: u32 = 0x0044_fb00;
const MEMORY_FREE: u32 = 0x00aa_10f0;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const MEMSET: u32 = 0x0040_3d30;
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
const MINUS_ONE: u32 = 0x0101_a6b0;
const MODE_HEIGHT: u32 = 0x004d_e0f0;
const MODE_SET: u32 = 0x004d_e070;
const MODE_VALID: u32 = 0x004d_e080;
const MODE_WIDTH: u32 = 0x004d_e0e0;
const NAME_SLOT: u32 = 0x0090_0130;
const NEXT_SPACE: u32 = 0x011d_cfb8;
const NIGHT_TIME: u32 = 0x011f_6de4;
const NO_ACTIVATION_SOUND: u32 = 0x011d_cfa8;
const OBJECT_SET_00693EF0: u32 = 0x0069_3ef0;
const OFFSET_DATA_ARRAY_BASE_DESTRUCT: u32 = 0x0084_4fa0;
const ONE_HUNDRED: u32 = 0x0101_7a40;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const PAIR_CONSTRUCT: u32 = 0x0096_a2d0;
const PAIR_IS_SET: u32 = 0x005c_a4f0;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_CONSTRUCTOR: u32 = 0x0086_70e0;
const PLAYER_POSITION_FUNCTION: u32 = 0x00ff_0001;
const PROCESS_LISTS_REMOVE_REFERENCE: u32 = 0x0096_d470;
const QUEUE_INIT_PACKAGE_LOCATIONS: u32 = 0x0084_a520;
const RANDOM_CHANCE: u32 = 0x004d_ff00;
const RANDOM_NUMBER: u32 = 0x0048_7f50;
const REFR_BASE_FORM: u32 = 0x007a_f430;
const REFR_GET_SCALE: u32 = 0x0056_7400;
const REFR_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REFR_PARENT_CELL_008D6F30: u32 = 0x008d_6f30;
const REFERENCE_SET_SCALE: u32 = 0x0056_7490;
const REFR_TEST_00437B90: u32 = 0x0043_7b90;
const REGION_DATA_LIST: u32 = 0x0096_11e0;
const REGION_DATA_LIST_FIND: u32 = 0x004f_35b0;
const REGION_DATA_SOUND_LIST: u32 = 0x0048_d150;
const REGION_LOOP_FADE_IN_TIME: u32 = 0x011d_d06c;
const REGION_LOOP_FADE_OUT_TIME: u32 = 0x011d_cfe4;
const REGION_UPDATE_DISABLED: u32 = 0x011d_cfa6;
const RENDERER: u32 = 0x004b_c3f0;
const RETURNS_THIS_006815C0: u32 = 0x0068_15c0;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
const SCALE_SOURCE_009CDAE0: u32 = 0x009c_dae0;
const SCALE_VALUE_00598040: u32 = 0x0059_8040;
const SCOPE_GUARD_ENTER_00404EB0: u32 = 0x0040_4eb0;
const SCOPE_GUARD_LEAVE_00404EE0: u32 = 0x0040_4ee0;
const SCRAP_ARRAY_BASE_CONSTRUCT: u32 = 0x0084_5430;
const SEEK: u32 = 0x0ed0_0014;
const SEEK_ARGUMENT_010A2480: u32 = 0x010a_2480;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SET_SAVED_ACQUIRE_OBJECT: u32 = 0x0040_7800;
const SKY_GET_GAME_HOUR: u32 = 0x0096_6a20;
const SLOT_KIND: u32 = 0x7100_008c;
const SLOT_LOCATION: u32 = 0x7100_0138;
const SLOT_NAME: u32 = 0x7100_0130;
const SLOT_POSITION: u32 = 0x7100_01f4;
const SLOT_REFERENCE: u32 = 0x7100_00f0;
const SOUND_FILE_NAME: u32 = 0x0051_1840;
const SOUND_FLAG_BITS: u32 = 0x005e_39b0;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_CONSTRUCT_WITH_ID: u32 = 0x0057_bd10;
const SOUND_HANDLE_DELETE: u32 = 0x007b_3fa0;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
const SOUND_HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
const SOUND_HANDLE_IS_PLAYING: u32 = 0x00ad_8930;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_RESET: u32 = 0x0041_88d0;
const SOUND_HANDLE_SET_CURVE: u32 = 0x00ad_8c20;
const SOUND_HANDLE_SET_FLAG_BYTE: u32 = 0x004f_15a0;
const SOUND_HANDLE_SET_MIN_MAX: u32 = 0x00ad_8be0;
const SOUND_HANDLE_SET_PITCH: u32 = 0x00ad_8ad0;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_SET_PRIORITY: u32 = 0x00ad_9030;
const SOUND_HANDLE_SET_REVERB: u32 = 0x00ad_8c70;
const SOUND_HANDLE_SET_STATIC_ATTENUATION: u32 = 0x00ad_89b0;
const SOUND_HANDLE_SET_TIME_BYTES: u32 = 0x00ad_8e20;
const SOUND_HANDLE_START_FADE: u32 = 0x00ad_8d60;
const SOUND_MAX_DISTANCE: u32 = 0x0055_3b90;
const SPACE_ENVIRONMENT: u32 = 0x0068_a810;
const SPACE_FLAG: u32 = 0x0058_a200;
const SPACE_REGION_OWNER: u32 = 0x0067_33e0;
const SPACE_SOUND_0: u32 = 0x005f_36f0;
const SPACE_SOUND_1: u32 = 0x009e_32d0;
const SPACE_SOUND_2: u32 = 0x0063_9b40;
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
const STATE: u32 = 0x7300_0000;
const STREAM_READY_008905F0: u32 = 0x0089_05f0;
const STREAM_READ_BYTES: u32 = 0x0046_2d80;
const SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT: u32 = 0x0084_4940;
const SUB_BLOCKS_MAP_NITMAP_VTABLE: u32 = 0x0107_ec08;
const TABLE: u32 = 0x0ed1_0000;
const RESOURCE_TABLE: u32 = 0x011d_d87c;
const TAG_BY_FORM_TYPE: u32 = 0x0118_7008;
const TAG_CELL: u32 = 0x0118_72b4;
const TAG_GRUP: u32 = 0x0118_7020;
const TAG_TES4: u32 = 0x0118_7014;
const TAG_TOFT: u32 = 0x0118_73c8;
const TAG_WRLD: u32 = 0x0118_7314;
const TERRAIN_HIDE_TREE: u32 = 0x006f_cfa0;
const TES: u32 = 0x011d_ea10;
const TEST_HANDLER_BUSY: u32 = 0x011d_d310;
const TEST_HANDLER_HEAD: u32 = 0x011d_d314;
const TEST_NOW: u32 = 0x011d_d304;
const TEST_SOUND_FORM: u32 = 0x011d_d30c;
const TEST_TOP_MENU: u32 = 0x011d_d308;
const TEST_UNDERWATER: u32 = 0x011d_d300;
const TES_METHOD_00455690: u32 = 0x0045_5690;
const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const TES_SAVE_READ: u32 = 0x0085_79e0;
const TES_SAVE_WRITE: u32 = 0x0085_79b0;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const TIME_STEP: u32 = 0x0103_4200;
const TLS_FLAGS: u32 = 0x294;
const TWO_DOUBLE: u32 = 0x0101_1590;
const FORM_TYPE_NAME: u32 = 0x0044_0e30;
const UNDERWATER_LOOP: u32 = 0x011d_d0a0;
const UPDATE_ACOUSTIC_SPACE: u32 = 0x011d_cfb1;
const WEATHER_BYTE: u32 = 0x0063_dd50;
const WORD_GETTER_0044EDB0: u32 = 0x0044_edb0;
const WORLD_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
pub(super) const RESOURCES_CALLS: &[u32] = &[
    AUDIO_ELAPSED_TIME,
    WEATHER_BYTE,
    0x0040_1000,
    0x0040_1020,
    0x0040_1170,
    0x0040_13e0,
    0x0040_1680,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_5430,
    0x0040_6d30,
    0x0040_6d90,
    0x0040_7800,
    0x0040_8840,
    0x0041_81e0,
    0x0041_88d0,
    0x0041_8900,
    0x0041_a250,
    0x0042_5fd0,
    0x0043_7b90,
    0x0044_0da0,
    0x0044_ddc0,
    0x0044_edb0,
    0x0045_16b0,
    0x0045_2420,
    0x0045_3a70,
    0x0045_5690,
    0x0046_0140,
    0x0046_12b0,
    0x0046_1580,
    0x0046_16c0,
    0x0046_2230,
    0x0046_2270,
    0x0046_7bb0,
    0x0047_1ca0,
    0x0047_1f80,
    0x0047_2000,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_3660,
    0x0047_39b0,
    0x0048_3710,
    0x0048_39c0,
    0x0048_4e60,
    0x0048_5d50,
    0x0048_6890,
    0x0048_7f50,
    0x0048_d150,
    0x004b_0680,
    0x004b_9ba0,
    0x004d_e070,
    0x004d_e080,
    0x004f_35b0,
    0x0051_1840,
    0x0051_f550,
    0x0054_0720,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_7590,
    0x0054_9580,
    0x0054_ddd0,
    0x0055_0890,
    0x0055_3b90,
    0x0056_5450,
    0x0056_7400,
    0x0057_bd10,
    0x0058_6170,
    0x0058_7410,
    0x0058_a200,
    0x0059_8040,
    0x005b_5e40,
    0x005b_b4d0,
    0x005c_a4f0,
    0x005e_39b0,
    0x005f_36f0,
    0x0063_9b40,
    0x0067_33e0,
    0x0068_15c0,
    0x0068_a810,
    0x0068_efb0,
    0x0069_3ef0,
    0x0069_b080,
    0x006a_2770,
    0x006b_7f20,
    0x006f_cfa0,
    0x0070_2450,
    0x0072_6070,
    0x0072_ba80,
    0x0072_fa60,
    0x007a_f430,
    0x007b_3fa0,
    0x007e_b8a0,
    0x0082_56d0,
    0x0082_d660,
    0x0082_d680,
    0x0082_d6a0,
    0x0082_d6c0,
    0x0082_d6e0,
    0x0082_d700,
    0x0082_d720,
    0x0082_eae0,
    0x0082_eb70,
    0x0082_f520,
    0x0082_f550,
    0x0084_1190,
    0x0084_1320,
    0x0084_1340,
    0x0084_1460,
    0x0084_1580,
    0x0084_1660,
    0x0084_16c0,
    0x0084_17e0,
    0x0084_18b0,
    0x0084_1990,
    0x0084_19f0,
    0x0084_1b20,
    0x0084_1ca0,
    0x0084_1e20,
    0x0084_1ea0,
    0x0084_1fc0,
    0x0084_20a0,
    0x0084_2180,
    0x0084_2310,
    0x0084_2600,
    0x0084_2730,
    0x0084_27f0,
    0x0084_3150,
    0x0084_3170,
    0x0084_3190,
    0x0084_31c0,
    0x0084_3220,
    0x0084_3240,
    0x0084_3270,
    0x0084_32e0,
    0x0084_3380,
    0x0084_3bb0,
    0x0084_3be0,
    0x0084_3c10,
    0x0084_3c90,
    0x0084_3fe0,
    0x0084_4160,
    0x0084_4600,
    0x0084_4700,
    0x0084_4eb0,
    0x0084_5300,
    0x0084_53a0,
    0x0084_5430,
    0x0084_54f0,
    0x0084_6190,
    0x0084_a520,
    0x0084_e3a0,
    0x0085_3130,
    0x0085_79b0,
    0x0085_79e0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5e50,
    0x0086_5f20,
    0x0086_5ff0,
    0x0087_a060,
    0x0087_a090,
    0x0087_a0c0,
    0x0087_a0e0,
    0x0087_a100,
    0x0089_05f0,
    0x008d_6f30,
    0x008d_8520,
    0x0090_6dc0,
    0x0093_1850,
    0x0096_11e0,
    0x0096_6a20,
    0x0096_a2d0,
    0x0096_d470,
    0x009c_dae0,
    0x009e_32d0,
    0x00ad_7230,
    0x00ad_7480,
    0x00ad_7550,
    0x00ad_7740,
    0x00ad_77f0,
    0x00ad_79b0,
    0x00ad_7c50,
    0x00ad_7fa0,
    0x00ad_8100,
    ARRAY_ELEMENT,
    ARRAY_NEXT_INDEX,
    ALLOCATE,
    0x0084_4c90,
    FILE_FOR_TEMP_ID,
    HANDLER_GET_COMPILED_FILE,
];

type Entries = Rc<RefCell<Vec<(u32, u32, u32)>>>;
type Writes = Rc<RefCell<Vec<(u32, Vec<u8>)>>>;
pub(super) struct World<'a> {
    e: &'a mut Engine,

    map: Rc<RefCell<Vec<(u32, u32)>>>,

    chances: Rc<RefCell<VecDeque<bool>>>,

    randoms: Rc<RefCell<VecDeque<u32>>>,
}
fn map_doubles(e: &mut Engine, entries: Vec<(u32, u32)>) {
    let n = entries.len() as u32;
    e.register_double(AUDIO_MAP_FIRST_POSITION, move |_, _| ret(u32::from(n > 0)));
    let entries = Rc::new(entries);
    e.register_double(AUDIO_MAP_NEXT, move |e, a| {
        let position = e.mem.u32(a[1]);
        assert_eq!(e.mem.u32(a[2]), 0);
        assert_eq!(e.mem.u32(a[3]), 0);
        let (key, value) = entries[position as usize - 1];
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], value);
        let next = if position < entries.len() as u32 {
            position + 1
        } else {
            0
        };
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn reconstruct_rig(e: &mut Engine) -> Entries {
    let entries = n088_rig(e);
    e.map(0x0118_7000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    for (tag, word) in [
        (TAG_TES4, 0x5434_4553u32),
        (TAG_GRUP, 0x5055_5247),
        (TAG_CELL, 0x4c4c_4543),
        (TAG_WRLD, 0x444c_5257),
        (TAG_TOFT, 0x5446_4f54),
    ] {
        e.set_global(tag, word);
    }
    e.set_global(DATA_HANDLER, 0x0aaa_0000u32);
    n088_quiet(
        e,
        &[
            FILE_REWIND,
            HANDLER_LOAD_RECORD,
            MAP_INITIALIZER,
            0x0084_4ff0,
            ARRAY_CONSTRUCT,
            SAVE_GAME_WARNING,
        ],
    );
    e.register_double(FILE_GET_OPTIMIZED, |_, _| n088_ret(0));
    e.register_double(FILE_POSITION, |_, _| n088_ret(0x100));
    e.register_double(PAIR_IS_SET, |e, a| {
        n088_ret(u32::from(e.mem.u32(a[0]) != 0))
    });
    e.register_double(MEMORY_MANAGER, |_, _| n088_ret(0x0bbb_0000));
    e.register_double(THREAD_SCRAP_HEAP, |_, _| n088_ret(0x0ccc_0000));

    e.register_double(SCRAP_ARRAY_BASE_CONSTRUCT, |e, a| {
        let buffer = e.mem.alloc(0x200);
        e.mem.set_u32(a[0] + 4, buffer);
        Ret::default()
    });
    e.register_double(ARRAY_NEXT_INDEX, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        n088_ret(size)
    });
    e.register_double(ARRAY_COUNT, |e, a| n088_ret(e.mem.u32(a[0] + 8)));
    e.register_double(ARRAY_ELEMENT, |e, a| {
        n088_ret(e.mem.u32(a[0] + 4) + 8 * a[1])
    });
    entries
}

fn n088_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn n088_quiet(e: &mut Engine, addresses: &[u32]) {
    for a in addresses {
        e.register_double(*a, |_, _| Ret::default());
    }
}

fn n088_rig(e: &mut Engine) -> Entries {
    let entries: Entries = Rc::new(RefCell::new(vec![]));
    let table = entries.clone();
    e.register_double(FILE_MAP_GET_AT, move |e, a| {
        let hit = table
            .borrow()
            .iter()
            .find(|(m, k, _)| *m == a[0] && *k == a[1])
            .map(|(_, _, v)| *v);
        match hit {
            Some(v) => {
                e.mem.set_u32(a[2], v);
                n088_ret(1)
            }
            None => n088_ret(0),
        }
    });
    let table = entries.clone();
    e.register_double(FILE_MAP_SET_AT, move |_, a| {
        table.borrow_mut().push((a[0], a[1], a[2]));
        Ret::default()
    });
    e.register_double(AUDIO_ALLOCATE, |e, a| n088_ret(e.mem.alloc(a[0])));
    e.register_double(ALLOCATE, |e, a| n088_ret(e.mem.alloc(a[0].max(4))));
    n088_quiet(
        e,
        &[
            MEMSET,
            FORMS_MAP_NITMAP_BASE_CONSTRUCT,
            CELLS_MAP_NITMAP_BASE_CONSTRUCT,
            PAIR_CONSTRUCT,
            FORM_DATA_SET_AT,
        ],
    );
    e.register_double(FORM_DATA_MAKE, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        n088_ret(a[0])
    });
    e.register_double(AUDIO_FORM_ID, |e, a| n088_ret(e.mem.u32(a[0] + 0xc)));
    e.register_double(FORM_TYPE, |e, a| n088_ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register_double(SLOT_KIND, |e, a| n088_ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register_double(SLOT_REFERENCE, |e, a| n088_ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(FORM_TEST_00565450, |e, a| n088_ret(e.mem.u32(a[0] + 0x24)));
    let mut slots = vec![0u32; 0x100];
    slots[0x8c / 4] = SLOT_KIND;
    slots[0xf0 / 4] = SLOT_REFERENCE;
    slots[0x130 / 4] = SLOT_NAME;
    slots[0x138 / 4] = SLOT_LOCATION;
    slots[0x1f4 / 4] = SLOT_POSITION;
    e.put_vtable(FORM_VTABLE, &slots);
    entries
}

fn n072_engine(e: &mut Engine) {
    e.map(0x011a_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.set_global::<f32>(BIT_SQUARE_SIZE, 256.0);
    e.set_global::<u32>(BIT_COUNT, 0x100);
    e.set_global::<f64>(TWO_DOUBLE, 2.0);
    e.set_global::<u32>(TES_SAVE_LOAD_GAME, 0x6000);
}

fn stream(e: &mut Engine, records: Vec<[u32; 5]>, jumps: Vec<(u32, usize)>) -> u32 {
    let header = e.mem.alloc(0x14);
    let records = Rc::new(records);
    let at = Rc::new(RefCell::new(0usize));
    let show = {
        let records = records.clone();
        move |e: &mut Engine, index: usize| {
            let words = records.get(index).copied().unwrap_or([0; 5]);
            for (i, w) in words.iter().enumerate() {
                e.mem.set_u32(header + 4 * i as u32, *w);
            }
        }
    };
    show(e, 0);
    e.register_double(FILE_CURRENT_FORM, move |_, _| n088_ret(header));
    for address in [FILE_NEXT_FORM, FILE_SKIP_GROUP] {
        let at = at.clone();
        let show = show.clone();
        e.register_double(address, move |e, _| {
            let next = *at.borrow() + 1;
            *at.borrow_mut() = next;
            show(e, next);
            Ret::default()
        });
    }
    let at = at.clone();
    e.register_double(FILE_SET_OFFSET, move |e, a| {
        let index = jumps.iter().find(|(o, _)| *o == a[1]).unwrap().1;
        *at.borrow_mut() = index;
        show(e, index);
        Ret::default()
    });
    header
}

fn array(e: &mut Engine, buffer: u32, size: u32, allocated: u32) -> u32 {
    e.put_vtable(0x0600_0000, &[0, 0x7000_0004]);
    let a = e.mem.alloc(0x10);
    e.mem.set_u32(a, 0x0600_0000);
    e.mem.set_u32(a + 4, buffer);
    e.mem.set_u32(a + 8, size);
    e.mem.set_u32(a + 0xc, allocated);
    a
}

fn rig(e: &mut Engine, file: u32, known: u32) -> (Ptr, u32) {
    let entries = n088_rig(e);
    e.register_double(FORM_GET_FILE, move |_, _| file.into_ret());
    e.register_double(FORM_BY_ID, |_, _| 0u32.into_ret());
    e.register_double(FILE_FOR_TEMP_ID, move |_, _| file.into_ret());
    e.register_double(HANDLER_GET_COMPILED_FILE, move |_, _| file.into_ret());
    e.map(0x011c_3000, 0x1000);
    e.map(0x0118_7000, 0x1000);
    e.set_global(TAG_BY_FORM_TYPE + 0xc * 0x20, 0x4f42_4a53u32);
    e.register_double(FORM_TYPE_NAME, |_, _| 0x0300_0000u32.into_ret());
    e.register_double(NAME_SLOT, |_, _| 0x0300_1000u32.into_ret());
    e.register_double(AUDIO_FORM_ID, |_, _| 0x0001_2345u32.into_ret());
    e.register_double(FORM_KEY_00460140, |_, a| (a[0] ^ 0xff).into_ret());
    let world = form(e, 0x41, 0x0001_2345, false);
    e.register_double(CELL_GET_WORLD_SPACE, move |_, _| world.into_ret());
    e.register_double(SAVE_GAME_WARNING, |_, _| Ret::default());
    let form = form(e, 0x20, 0x0001_2345, false);
    e.mem.set_u32(FORM_VTABLE + 0x130, NAME_SLOT);
    let this = Ptr::new(e.mem.alloc(0x34));
    if known != 0 {
        let map = e.mem.alloc(0x1c);
        entries.borrow_mut().push((this.addr(), file, map));
    }
    (this, form)
}

fn int_vtable(e: &mut Engine) {
    e.put_vtable(
        INT_SEEN_DATA_VTABLE,
        &[0, 0x0087_a200, 0x0087_a2a0, 0, 0x0087_a330, 0, 0x0087_a3e0],
    );
}

fn quiet(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        e.register_double(*a, |_, _| Ret::default());
    }
}

fn reader(e: &mut Engine) -> (u32, u32) {
    e.register_double(LIST_NODE_NEXT, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4),
        ..Ret::default()
    });
    for slot in 0..3u32 {
        e.register_double(0x0093_0000 + slot * 4, |_, a| Ret {
            eax: a.len() as u32,
            ..Ret::default()
        });
    }
    e.put_vtable(0x0093_1000, &[0x0093_0000, 0x0093_0004, 0x0093_0008]);
    let object = e.mem.alloc(0x120);
    let inner = e.mem.alloc(8);
    e.mem.set_u32(inner, 0x0093_1000);
    e.mem.set_u32(object + 4, inner);
    (object, inner)
}

fn apply_world(e: &mut Engine) -> (World<'_>, u32, u32) {
    let mut w = World::new(e);
    let sound = w.sound(0x50, 1 | 0x800 | 0x1000 | 0x2000 | 0x10, (3, 4), 9);
    w.e.mem.set_u8(sound + 0x44, 2);
    w.e.mem.set_u16(sound + 0x4c, 0x1234);
    for i in 0..5 {
        w.e.mem.set_u16(sound + 0x50 + 2 * i, 10 + i as u16);
    }
    w.e.mem.set_u16(sound + 0x5a, 0x55);
    w.e.mem.set_u32(sound + 0x5c, 0x1ff);
    w.e.mem.set_u8(sound + 0x46, 0x66);
    let handle = w.e.mem.alloc(0xc);
    (w, sound, handle)
}

fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}

fn ambient_world(e: &mut Engine, hour: f32, flag: u8) -> (World<'_>, u32, u32) {
    let mut w = World::new(e);
    let player = w.region_setup(&[], hour, 0);
    let sounds = [
        w.sound(0xa0, 0, (0, 0), 0),
        w.sound(0xa1, 0, (0, 0), 0),
        w.sound(0xa2, 0, (0, 0), 0),
        w.sound(0xa3, 0, (0, 0), 0),
    ];
    let space = w.space(flag, sounds);
    let other = w.space(flag, sounds);
    let cell = w.object();
    w.e.mem.set_u32(cell + 0x100, space);
    w.e.mem.set_u32(player + 0x40, cell);
    w.e.set_global(CURRENT_SPACE, space);
    (w, space, other)
}

fn b052_rig(e: &mut Engine, ready: bool) -> (u32, u32) {
    e.map(0x010a_2000, 0x1000);
    e.mem.set_u32(SEEK_ARGUMENT_010A2480, 0x2480);
    let mut slots = vec![0u32; 8];
    slots[0] = DELETE;
    slots[5] = SEEK;
    slots[7] = LENGTH;
    e.put_vtable(TABLE, &slots);
    for no_op in [
        DELETE,
        SEEK,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
        MEMBER_DESTRUCT_0044FB00,
        OPERATOR_DELETE,
    ] {
        e.register_double(no_op, |_, _| Ret::default());
    }
    e.register_double(LENGTH, |_, _| 0x300u32.into_ret());
    e.register_double(STREAM_READ_BYTES, |_, a| (a[2] + 1).into_ret());
    if ready {
        e.register_double(STREAM_READY_008905F0, |_, _| 1u32.into_ret());
    } else {
        e.register_double(STREAM_READY_008905F0, |_, _| 0u32.into_ret());
    }
    let stream = e.mem.alloc(4);
    e.mem.set_u32(stream, TABLE);
    let this = e.mem.alloc(0x138);
    e.mem.set_u32(this + 0x108, stream);
    e.mem.set_u32(this + 0x128, 0x100);
    e.mem.set_u32(this + 0x130, 0xf0);
    (this, stream)
}

fn section(e: &mut Engine, x: u8, y: u8, next: u32) -> u32 {
    let s = e.mem.alloc(0x2c);
    e.mem.set_u32(s, INT_SEEN_DATA_VTABLE);
    e.mem.set_u8(s + 0x24, x);
    e.mem.set_u8(s + 0x25, y);
    e.mem.set_u32(s + 0x28, next);
    s
}

fn audio_engine(e: &mut Engine, muted: bool) {
    engine(e);
    e.mem.set_u32(STATE, u32::from(muted));
    e.register_double(AUDIO_IS_MUTED, |e, _| e.mem.u32(STATE).into_ret());
    e.register_double(AUDIO_SET_MUTE, |e, a| {
        e.mem.set_u32(STATE, a[1]);
        Ret::default()
    });
    e.register_double(AUDIO_PAUSE, |_, _| Ret::default());
    e.register_double(AUDIO_RESUME, |_, _| Ret::default());
    e.register_double(AUDIO_00AD7740, |_, _| Ret::default());
}

fn engine(e: &mut Engine) {
    e.map(STATE, 0x40);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.register_double(RENDERER, |_, _| 0x4000u32.into_ret());
    e.register_double(AUDIO_INSTANCE, |_, _| 0x5000u32.into_ret());
}

fn value(entries: &Entries, map: u32, key: u32) -> Option<u32> {
    entries
        .borrow()
        .iter()
        .find(|(m, k, _)| *m == map && *k == key)
        .map(|(_, _, v)| *v)
}

fn arrays(e: &mut Engine) -> u32 {
    let arrays = e.mem.alloc(0x20);
    let first = e.mem.alloc(0x100);
    let second = e.mem.alloc(0x100);
    e.mem.set_u32(arrays + 4, first);
    e.mem.set_u32(arrays + 0x14, second);
    arrays
}

fn seen_word(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn form(e: &mut Engine, kind: u8, id: u32, reference: bool) -> u32 {
    let f = e.mem.alloc(0x40);
    e.mem.set_u32(f, FORM_VTABLE);
    e.mem.set_u8(f + 4, kind);
    e.mem.set_u32(f + 0xc, id);
    e.mem.set_u32(f + 0x20, u32::from(reference));
    f
}

pub(super) fn space_world(e: &mut Engine) -> (World<'_>, u32) {
    let mut w = World::new(e);
    let player = w.player(&[]);
    w.e.mem.set_u8(REGION_UPDATE_DISABLED, 1);
    w.e.set_global(NO_ACTIVATION_SOUND, 1u32);
    (w, player)
}

fn prepare_screen_sizes_from_the_mode_or_the_fallback(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.register_double(MODE_SET, |e, _| (e.mem.u32(STATE) & 1).into_ret());
    e.register_double(MODE_VALID, |e, _| ((e.mem.u32(STATE) >> 1) & 1).into_ret());
    e.register_double(MODE_WIDTH, |_, _| Ret {
        st0: 1279.9,
        ..Ret::default()
    });
    e.register_double(MODE_HEIGHT, |_, _| Ret {
        st0: 719.5,
        ..Ret::default()
    });
    e.register_double(FALLBACK_WIDTH, |_, _| 800u32.into_ret());
    e.register_double(FALLBACK_HEIGHT, |_, _| 600u32.into_ret());
    e.mem.set_u32(STATE, 3);
    if stage == 0 {
        return args![0u32].to_vec();
    }

    e.call(0x008672f0, &args![0u32]);
    if stage == 1 {
        return args![0u32].to_vec();
    }

    e.call(0x00867340, &args![0u32]);
    if stage == 2 {
        return args![0u32].to_vec();
    }

    e.call(0x00867390, &args![0u32]);
    let state = [0u32, 1, 2][0];

    e.mem.set_u32(STATE, state);
    if stage == 3 {
        return args![0u32].to_vec();
    }

    e.call(0x008672f0, &args![0u32]);
    if stage == 4 {
        return args![0u32].to_vec();
    }

    e.call(0x00867340, &args![0u32]);
    if stage == 5 {
        return args![0u32].to_vec();
    }

    e.call(0x00867390, &args![0u32]);

    let state = [0u32, 1, 2][1];

    e.mem.set_u32(STATE, state);
    if stage == 6 {
        return args![0u32].to_vec();
    }

    e.call(0x008672f0, &args![0u32]);
    if stage == 7 {
        return args![0u32].to_vec();
    }

    e.call(0x00867340, &args![0u32]);
    if stage == 8 {
        return args![0u32].to_vec();
    }

    e.call(0x00867390, &args![0u32]);

    let state = [0u32, 1, 2][2];

    e.mem.set_u32(STATE, state);
    if stage == 9 {
        return args![0u32].to_vec();
    }

    e.call(0x008672f0, &args![0u32]);
    if stage == 10 {
        return args![0u32].to_vec();
    }

    e.call(0x00867340, &args![0u32]);
    args![0u32].to_vec()
}

fn prepare_queries_look_through_the_children(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = n088_rig(e);

    let values: Rc<Vec<(u32, Vec<u32>)>> = Rc::new(vec![
        (0x10, vec![0x20, 0x21]),
        (0x11, vec![0x22]),
        (0x30, vec![0x10, 0x11]),
        (0x40, vec![0x30]),
    ]);
    let v = values.clone();
    e.register_double(AUDIO_MAP_FIRST_POSITION, move |_, a| {
        n088_ret(u32::from(
            v.iter().any(|(m, l)| *m == a[0] && !l.is_empty()),
        ))
    });
    let v = values.clone();
    e.register_double(AUDIO_MAP_NEXT, move |e, a| {
        let list = &v.iter().find(|(m, _)| *m == a[0]).unwrap().1;
        let position = e.mem.u32(a[1]) as usize;
        e.mem.set_u32(a[3], list[position - 1]);
        let next = if position < list.len() {
            position + 1
        } else {
            0
        };
        e.mem.set_u32(a[1], next as u32);
        Ret::default()
    });
    e.register_double(FORMS_MAP_TEST_FLAGS, |_, a| {
        n088_ret(u32::from(a[0] == 0x22 && a[1] == 4))
    });
    if stage == 0 {
        return ([0x10, 4]).to_vec();
    }

    e.call(0x0084_1660, &[0x10, 4]);
    if stage == 1 {
        return ([0x11, 4]).to_vec();
    }

    e.call(0x0084_1660, &[0x11, 4]);
    if stage == 2 {
        return ([0x30, 4]).to_vec();
    }

    e.call(0x0084_1990, &[0x30, 4]);
    if stage == 3 {
        return ([0x30, 2]).to_vec();
    }

    e.call(0x0084_1990, &[0x30, 2]);

    let blocks = e.mem.alloc(0x18);
    e.mem.set_u32(blocks + 0x10, 0x22);
    if stage == 4 {
        return ([blocks, 4]).to_vec();
    }

    e.call(0x0084_1e20, &[blocks, 4]);
    e.mem.set_u32(blocks + 0x10, 0);
    ([blocks, 4]).to_vec()
}

fn prepare_slot_four_and_eight_forwarders(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (object, _inner) = reader(e);
    if stage == 0 {
        return args![object + 0xc].to_vec();
    }

    e.call(0x0083_1ee0, &args![object + 0xc]);
    args![object + 0xc].to_vec()
}

fn prepare_two_argument_forwarder(e: &mut Engine) -> Vec<u32> {
    let (object, _inner) = reader(e);
    args![object + 0xc, 5u32, 6u32].to_vec()
}

fn prepare_store_table_entry_stores_into_the_table(e: &mut Engine) -> Vec<u32> {
    e.map(RESOURCE_TABLE, 0x40);
    args![3u32, 0x1234u32].to_vec()
}

fn prepare_array_helpers(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = reconstruct_rig(e);

    let this = e.mem.alloc(0x14);
    if stage == 0 {
        return ([this, 5, 6, 0x0ddd_0000]).to_vec();
    }

    e.call(0x0084_4f00, &[this, 5, 6, 0x0ddd_0000]);

    let offsets = e.mem.alloc(0x14);

    e.call(0x0084_3190, &[offsets]);

    if stage == 1 {
        return ([offsets, 0x9000, 0x44]).to_vec();
    }

    e.call(0x0084_31c0, &[offsets, 0x9000, 0x44]);
    if stage == 2 {
        return ([offsets, 0x9100, 0x45]).to_vec();
    }

    e.call(0x0084_31c0, &[offsets, 0x9100, 0x45]);
    let _ = e.mem.u32(offsets + 4);

    e.call(0x0084_4160, &[offsets, 1]);

    let arrays = arrays(e);
    let plain = form(e, 0x20, 1, false);
    let cell = form(e, 0x39, 2, false);
    let world = form(e, 0x41, 3, false);
    let reference = form(e, 0x3a, 4, true);
    let entry = e.mem.alloc(8);
    for (f, _index) in [
        (plain, 0u32),
        (cell, 0),
        (world, 1),
        (reference, 2),
        (plain, 1),
    ] {
        e.mem.set_u32(entry, f);
        e.mem.set_u32(entry + 4, 7);
        e.call(0x0084_3270, &[arrays, entry]);
    }

    let _ = e.mem.u32(arrays + 4);
    let _ = e.mem.u32(arrays + 0x14);
    e.call(0x0084_32e0, &[arrays, 1]);
    e.call(0x0084_32e0, &[arrays, 3]);
    if stage == 3 {
        return ([arrays, 0]).to_vec();
    }

    e.call(0x0084_3330, &[arrays, 0]);
    ([arrays, 4]).to_vec()
}

fn prepare_small_members(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = e.mem.alloc(0x34);
    e.mem.set_u8(this + 0x14, 0x5a);
    e.call(0x0084_3150, &[this]);
    e.mem.set_u32(this, 7);
    e.mem.set_u32(this + 4, 8);
    e.mem.set_u32(this + 8, 9);
    e.call(0x0084_3170, &[this]);

    e.register_double(ARRAY_COUNT, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.mem.set_u32(this + 8, 3);
    e.mem.set_u32(this + 0x18, 4);
    e.call(0x0084_3bb0, &[this]);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_FLAGS, 0x10);
    if stage == 0 {
        return ([0, 0x100]).to_vec();
    }

    e.call(0x0084_3c10, &[0, 0x100]);
    if stage == 1 {
        return ([0, 1]).to_vec();
    }

    e.call(0x0084_3c10, &[0, 1]);
    ([0, 0]).to_vec()
}

fn prepare_n089_00837520_only_enters_and_leaves_the_guard(e: &mut Engine) -> Vec<u32> {
    e.register_double(SCOPE_GUARD_ENTER_00404EB0, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_LEAVE_00404EE0, |_, _| Ret::default());
    args![1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32, 9u32].to_vec()
}

fn prepare_cell_maps_find_or_make_their_children(e: &mut Engine, stage: u32) -> Vec<u32> {
    let entries = n088_rig(e);
    e.register_double(FORM_TEST_00425FD0, |e, a| n088_ret(e.mem.u32(a[0] + 0x28)));
    e.register_double(CELL_GET_DATA_X, |_, _| n088_ret(3));
    e.register_double(CELL_GET_DATA_Y, |_, _| n088_ret(4));
    e.register_double(CELL_COORDINATE_KEY, |_, a| n088_ret(a[0] << 16 | a[1]));
    e.register_double(CELL_SUB_BLOCK_KEY, |_, _| n088_ret(0x51));
    e.register_double(EXTERIOR_SUB_BLOCK_KEY, |_, a| {
        n088_ret(0x5200 + a[0] + a[1])
    });
    let interior = form(e, 0x39, 0x0100_0001, false);
    e.mem.set_u32(interior + 0x28, 1);
    let exterior = form(e, 0x39, 0x0100_0002, false);
    let item = form(e, 0x20, 0x0100_0003, false);

    let cells = e.mem.alloc(0x10);
    if stage == 0 {
        return ([cells, interior, item, 0, 9]).to_vec();
    }

    e.call(0x0084_1460, &[cells, interior, item, 0, 9]);
    let _map = value(&entries, cells, 0x0100_0001).unwrap();
    if stage == 1 {
        return ([cells, interior, interior, 0, 0x80]).to_vec();
    }

    e.call(0x0084_1460, &[cells, interior, interior, 0, 0x80]);

    if stage == 2 {
        return ([cells, exterior, item, 0, 9]).to_vec();
    }

    e.call(0x0084_1460, &[cells, exterior, item, 0, 9]);

    if stage == 3 {
        return ([cells, 0xdead, 0x0001_0005, 0xffff_fffe, item, 0, 9]).to_vec();
    }

    e.call(
        0x0084_1580,
        &[cells, 0xdead, 0x0001_0005, 0xffff_fffe, item, 0, 9],
    );

    let sub_blocks = e.mem.alloc(0x10);
    if stage == 4 {
        return ([sub_blocks, interior, item, 0, 9]).to_vec();
    }

    e.call(0x0084_17e0, &[sub_blocks, interior, item, 0, 9]);
    let _cells = value(&entries, sub_blocks, 0x51).unwrap();

    if stage == 5 {
        return ([sub_blocks, 0x0d00_0000, 2, 3, item, 0, 9]).to_vec();
    }

    e.call(0x0084_18b0, &[sub_blocks, 0x0d00_0000, 2, 3, item, 0, 9]);
    let _ = value(&entries, sub_blocks, 0x5205).unwrap();

    let known = e.mem.alloc(0x10);
    let forms = e.mem.alloc(0x14);
    entries.borrow_mut().push((sub_blocks, 0x5207, known));
    entries.borrow_mut().push((known, 0x0003_0004, forms));
    ([sub_blocks, 0, 3, 4, item, 0, 9]).to_vec()
}

fn prepare_mysterious_stranger_two_plays_the_second_sound(e: &mut Engine) -> Vec<u32> {
    let _ = World::new(e);
    ([]).to_vec()
}

fn prepare_world_spaces_and_file_maps_add_cell_forms(e: &mut Engine, stage: u32) -> Vec<u32> {
    let entries = n088_rig(e);
    let world = form(e, 0x41, 0x0100_0010, false);
    e.register_double(CELL_GET_WORLD_SPACE, move |_, _| n088_ret(world));
    e.register_double(FORM_TEST_00425FD0, |e, a| n088_ret(e.mem.u32(a[0] + 0x28)));
    e.register_double(CELL_BLOCK_KEY, |_, _| n088_ret(0x61));
    e.register_double(CELL_SUB_BLOCK_KEY, |_, _| n088_ret(0x62));
    e.register_double(EXTERIOR_BLOCK_KEY, |_, _| n088_ret(0x63));
    e.register_double(EXTERIOR_SUB_BLOCK_KEY, |_, _| n088_ret(0x64));
    e.register_double(CELL_COORDINATE_KEY, |_, _| n088_ret(0x65));
    e.register_double(CELL_GET_DATA_X, |_, _| n088_ret(1));
    e.register_double(CELL_GET_DATA_Y, |_, _| n088_ret(2));
    let cell = form(e, 0x39, 0x0100_0001, false);
    let item = form(e, 0x20, 0x0100_0003, false);

    let worlds = e.mem.alloc(0x10);
    if stage == 0 {
        return ([worlds, cell, item, 0, 9]).to_vec();
    }

    e.call(0x0084_1fc0, &[worlds, cell, item, 0, 9]);
    let _ = value(&entries, worlds, 0x0100_0010).unwrap();

    if stage == 1 {
        return ([worlds, world, 1, 2, item, 0, 9]).to_vec();
    }

    e.call(0x0084_20a0, &[worlds, world, 1, 2, item, 0, 9]);

    let file_map = e.mem.alloc(0x1c);
    e.mem.set_u32(cell + 0x28, 1);
    if stage == 2 {
        return ([file_map, cell, item, 0, 9]).to_vec();
    }

    e.call(0x0084_2600, &[file_map, cell, item, 0, 9]);
    let _ = e.mem.u32(file_map + 0x10);

    e.mem.set_u32(cell + 0x28, 0);
    if stage == 3 {
        return ([file_map, cell, item, 0, 9]).to_vec();
    }

    e.call(0x0084_2600, &[file_map, cell, item, 0, 9]);
    let _ = e.mem.u32(file_map + 0x14);

    ([file_map, world, 1, 2, item, 0, 9]).to_vec()
}

fn prepare_destructors_store_their_vtables_and_run_their_bases(e: &mut Engine) -> Vec<u32> {
    let _ = n088_rig(e);
    n088_quiet(
        e,
        &[
            MAP_REMOVE_ALL,
            OPERATOR_DELETE,
            FORM_DATA_NITMAP_DESTRUCT,
            FORMS_MAP_NITMAP_DESTRUCT,
            CELLS_MAP_NITMAP_BASE_DESTRUCT,
            SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT,
            CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT,
            FORM_DATA_NITMAP_BASE_DESTRUCT,
            FORMS_MAP_NITMAP_BASE_DESTRUCT,
            FILE_MAP_NITMAP_BASE_DESTRUCT,
            OFFSET_DATA_ARRAY_BASE_DESTRUCT,
            0x0084_4e80,
            0x0084_54f0,
            0x0084_4ff0,
            0x7000_0000,
        ],
    );
    e.register_double(AUDIO_MAP_FIRST_POSITION, |_, _| n088_ret(0));

    for (address, _vtable, _base) in [
        (0x0084_11f0u32, FORMS_MAP_VTABLE, FORM_DATA_NITMAP_DESTRUCT),
        (0x0084_13a0, CELLS_MAP_VTABLE, FORMS_MAP_NITMAP_DESTRUCT),
        (
            0x0084_1720,
            CELLS_MAP_NITMAP_VTABLE,
            CELLS_MAP_NITMAP_BASE_DESTRUCT,
        ),
        (
            0x0084_1a60,
            SUB_BLOCKS_MAP_NITMAP_VTABLE,
            SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT,
        ),
        (
            0x0084_1f00,
            CELL_BLOCKS_MAP_NITMAP_VTABLE,
            CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT,
        ),
        (
            0x0084_21f0,
            FORMS_IN_FILE_MAP_VTABLE,
            FORMS_MAP_NITMAP_DESTRUCT,
        ),
        (
            0x0084_47e0,
            CELLS_MAP_NITMAP_VTABLE,
            CELLS_MAP_NITMAP_BASE_DESTRUCT,
        ),
        (
            0x0084_48e0,
            SUB_BLOCKS_MAP_NITMAP_VTABLE,
            SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT,
        ),
        (
            0x0084_49e0,
            CELL_BLOCKS_MAP_NITMAP_VTABLE,
            CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT,
        ),
    ] {
        let this = e.mem.alloc(0x20);

        e.call(address, &[this]);
    }

    for (address, _callee) in [
        (0x0084_11c0u32, FORM_DATA_NITMAP_DESTRUCT),
        (0x0084_1370, FORMS_MAP_NITMAP_DESTRUCT),
        (0x0084_16f0, CELLS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_1a30, SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_1ed0, CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_21c0, FORMS_MAP_NITMAP_DESTRUCT),
        (0x0084_4180, FORM_DATA_NITMAP_DESTRUCT),
        (0x0084_41b0, FORMS_MAP_NITMAP_DESTRUCT),
        (0x0084_41e0, CELLS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_4210, SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_4240, CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_4270, 0x0084_4e80),
        (0x0084_50b0, FORM_DATA_NITMAP_BASE_DESTRUCT),
        (0x0084_50e0, FORMS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_5110, CELLS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_5140, SUB_BLOCKS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_5170, CELL_BLOCKS_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_51a0, 0x0084_54f0),
        (0x0084_51d0, FILE_MAP_NITMAP_BASE_DESTRUCT),
        (0x0084_5200, OFFSET_DATA_ARRAY_BASE_DESTRUCT),
        (0x0084_31f0, 0x0084_4ff0),
    ] {
        for (flags, _frees) in [(0u32, 0usize), (3, 1)] {
            let this = e.mem.alloc(0x20);

            e.call(address, &[this, flags]);
        }
    }

    let value = e.mem.alloc(4);
    e.put_vtable(0x0710_0000, &[0x7000_0000]);
    e.mem.set_u32(value, 0x0710_0000);
    e.register_double(AUDIO_MAP_FIRST_POSITION, |_, _| n088_ret(1));
    e.register_double(AUDIO_MAP_NEXT, move |e, a| {
        e.mem.set_u32(a[1], 0);
        e.mem.set_u32(a[3], value);
        Ret::default()
    });
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x10, value);
    e.mem.set_u32(this + 0x14, value);
    ([this]).to_vec()
}

fn prepare_create_makes_the_player_inside_the_scope_variant_0(e: &mut Engine) -> Vec<u32> {
    let allocated = [true, false][0];

    engine(e);
    e.mem.set_u32(STATE, u32::from(allocated));
    e.register_double(SCOPE_GUARD_ENTER_00404EB0, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_LEAVE_00404EE0, |_, _| Ret::default());
    e.register_double(ALLOCATE, |e, _| {
        if e.mem.u32(STATE) != 0 { 0x6000u32 } else { 0 }.into_ret()
    });
    e.register_double(PLAYER_CONSTRUCTOR, |_, a| (a[0] + 1).into_ret());
    args![].to_vec()
}

fn prepare_create_makes_the_player_inside_the_scope_variant_1(e: &mut Engine) -> Vec<u32> {
    let allocated = [true, false][1];

    engine(e);
    e.mem.set_u32(STATE, u32::from(allocated));
    e.register_double(SCOPE_GUARD_ENTER_00404EB0, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_LEAVE_00404EE0, |_, _| Ret::default());
    e.register_double(ALLOCATE, |e, _| {
        if e.mem.u32(STATE) != 0 { 0x6000u32 } else { 0 }.into_ret()
    });
    e.register_double(PLAYER_CONSTRUCTOR, |_, a| (a[0] + 1).into_ret());
    args![].to_vec()
}

fn prepare_loop_points_are_reported_when_either_is_set(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (begin, end, answer) = [
        (0u32, 0u32, false),
        (5, 0, true),
        (0, 9, true),
        (5, 9, true),
    ][0];

    let mut w = World::new(e);
    let sound = w.sound(0x51, 0, (0, 0), 0);
    w.e.mem.set_u32(sound + 0x44 + 0x1c, begin);
    w.e.mem.set_u32(sound + 0x44 + 0x20, end);
    let out = w.e.mem.alloc(8);
    w.e.mem.set_u32(out, 0xdead);
    w.e.mem.set_u32(out + 4, 0xbeef);
    if stage == 0 {
        return args![sound, out, out + 4].to_vec();
    }

    e.call(0x0082d740, &args![sound, out, out + 4]);
    let _expected = if answer {
        (begin, end)
    } else {
        (0xdead, 0xbeef)
    };

    let (begin, end, answer) = [
        (0u32, 0u32, false),
        (5, 0, true),
        (0, 9, true),
        (5, 9, true),
    ][1];

    let mut w = World::new(e);
    let sound = w.sound(0x51, 0, (0, 0), 0);
    w.e.mem.set_u32(sound + 0x44 + 0x1c, begin);
    w.e.mem.set_u32(sound + 0x44 + 0x20, end);
    let out = w.e.mem.alloc(8);
    w.e.mem.set_u32(out, 0xdead);
    w.e.mem.set_u32(out + 4, 0xbeef);
    if stage == 1 {
        return args![sound, out, out + 4].to_vec();
    }

    e.call(0x0082d740, &args![sound, out, out + 4]);
    let _expected = if answer {
        (begin, end)
    } else {
        (0xdead, 0xbeef)
    };

    let (begin, end, answer) = [
        (0u32, 0u32, false),
        (5, 0, true),
        (0, 9, true),
        (5, 9, true),
    ][2];

    let mut w = World::new(e);
    let sound = w.sound(0x51, 0, (0, 0), 0);
    w.e.mem.set_u32(sound + 0x44 + 0x1c, begin);
    w.e.mem.set_u32(sound + 0x44 + 0x20, end);
    let out = w.e.mem.alloc(8);
    w.e.mem.set_u32(out, 0xdead);
    w.e.mem.set_u32(out + 4, 0xbeef);
    if stage == 2 {
        return args![sound, out, out + 4].to_vec();
    }

    e.call(0x0082d740, &args![sound, out, out + 4]);
    let _expected = if answer {
        (begin, end)
    } else {
        (0xdead, 0xbeef)
    };

    let (begin, end, answer) = [
        (0u32, 0u32, false),
        (5, 0, true),
        (0, 9, true),
        (5, 9, true),
    ][3];

    let mut w = World::new(e);
    let sound = w.sound(0x51, 0, (0, 0), 0);
    w.e.mem.set_u32(sound + 0x44 + 0x1c, begin);
    w.e.mem.set_u32(sound + 0x44 + 0x20, end);
    let out = w.e.mem.alloc(8);
    w.e.mem.set_u32(out, 0xdead);
    w.e.mem.set_u32(out + 4, 0xbeef);
    if stage == 3 {
        return args![sound, out, out + 4].to_vec();
    }

    e.call(0x0082d740, &args![sound, out, out + 4]);
    let _ = if answer {
        (begin, end)
    } else {
        (0xdead, 0xbeef)
    };

    let _ = World::new(e);
    args![0u32, 1u32, 2u32].to_vec()
}

fn prepare_mysterious_stranger_plays_one_and_precaches_two(e: &mut Engine) -> Vec<u32> {
    let _ = World::new(e);
    ([]).to_vec()
}

fn prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let entries = n088_rig(e);
    e.register_double(FORM_TEST_00425FD0, |_, _| n088_ret(1));
    e.register_double(CELL_BLOCK_KEY, |_, _| n088_ret(0x61));
    e.register_double(CELL_SUB_BLOCK_KEY, |_, _| n088_ret(0x62));
    e.register_double(EXTERIOR_BLOCK_KEY, |_, a| n088_ret(0x6300 + a[0]));
    e.register_double(EXTERIOR_SUB_BLOCK_KEY, |_, _| n088_ret(0x64));
    e.register_double(CELL_COORDINATE_KEY, |_, _| n088_ret(0x65));
    let cell = form(e, 0x39, 0x0100_0001, false);
    let persistent = form(e, 0x3a, 0x0100_0002, true);
    e.mem.set_u32(persistent + 0x24, 1);
    let plain = form(e, 0x3a, 0x0100_0003, true);

    let blocks = e.mem.alloc(0x18);
    e.mem.set_u8(blocks + 0x14, 1);
    if stage == 0 {
        return ([blocks, cell, persistent, 0, 9]).to_vec();
    }

    e.call(0x0084_1b20, &[blocks, cell, persistent, 0, 9]);
    let _ = e.mem.u32(blocks + 0x10);
    if stage == 1 {
        return ([blocks, cell, persistent, 0, 9]).to_vec();
    }

    e.call(0x0084_1b20, &[blocks, cell, persistent, 0, 9]);

    if stage == 2 {
        return ([blocks, cell, plain, 0, 9]).to_vec();
    }

    e.call(0x0084_1b20, &[blocks, cell, plain, 0, 9]);
    let sub_blocks = value(&entries, blocks, 0x61).unwrap();

    let _ = value(&entries, sub_blocks, 0x62).unwrap();

    let other = e.mem.alloc(0x18);
    if stage == 3 {
        return ([other, cell, persistent, 0, 9]).to_vec();
    }

    e.call(0x0084_1b20, &[other, cell, persistent, 0, 9]);

    let exterior = e.mem.alloc(0x18);
    if stage == 4 {
        return ([exterior, 0x0d00_0000, 2, 3, persistent, 0, 9]).to_vec();
    }

    e.call(
        0x0084_1ca0,
        &[exterior, 0x0d00_0000, 2, 3, persistent, 0, 9],
    );
    ([exterior, 0x0d00_0000, 2, 3, 0, 0x55, 9]).to_vec()
}

fn prepare_add_form_adds_to_a_new_file_map(e: &mut Engine) -> Vec<u32> {
    let (this, form) = rig(e, 0x7000, 0);
    args![this, form, 9u32].to_vec()
}

fn prepare_add_form_uses_the_known_map_or_warns_without_a_file(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, form) = rig(e, 0x7000, 0x0e00_0000);
    if stage == 0 {
        return args![this, form, 9u32].to_vec();
    }

    e.call(0x0084_3630, &args![this, form, 9u32]);

    let (this, form) = rig(e, 0, 0);
    if stage == 1 {
        return args![this, form, 9u32].to_vec();
    }

    e.call(0x0084_3630, &args![this, form, 9u32]);

    args![this, 0u32, 9u32].to_vec()
}

fn prepare_int_load_game_ov2_builds_the_chain(e: &mut Engine) -> Vec<u32> {
    n072_engine(e);
    e.register_double(BUFFER_LOAD_VARIABLE, |_, _| 3u32.into_ret());
    e.register_double(BUFFER_LOAD_RAW, |e, a| {
        e.mem.set_u8(a[1], a[2] as u8);
        Ret::default()
    });
    e.register_double(AUDIO_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    let first = section(e, 0, 0, 0);
    args![first, 0x8000u32].to_vec()
}

fn prepare_setting_the_current_space_fades_the_ambient_loop_out(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    w.set_playing(AMBIENT_LOOP);
    w.e.set_global(CURRENT_SPACE, 1u32);
    let space = w.space(0, [0; 4]);
    args![space].to_vec()
}

fn prepare_setting_the_same_space_does_nothing_and_null_skips_the_environment(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = World::new(e);
    w.e.set_global(CURRENT_SPACE, 0x4444u32);
    if stage == 0 {
        return args![0x4444u32].to_vec();
    }

    w.e.call(0x0082eae0, &args![0x4444u32]);
    args![0u32].to_vec()
}

fn prepare_mute_audio_mutes_once_and_remembers_it(e: &mut Engine, stage: u32) -> Vec<u32> {
    audio_engine(e, false);
    if stage == 0 {
        return args![0u32].to_vec();
    }

    e.call(0x008671a0, &args![0u32]);

    audio_engine(e, true);
    if stage == 1 {
        return args![0u32].to_vec();
    }

    e.call(0x008671a0, &args![0u32]);

    audio_engine(e, false);
    e.register_double(AUDIO_SET_MUTE, |_, _| Ret::default());
    args![0u32].to_vec()
}

fn prepare_clear_acoustic_space_obeys_the_lock_and_the_match(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (locked, current, argument, _cleared) = [
        (0u8, 0x10u32, 0u32, true),
        (0, 0x10, 0x10, true),
        (0, 0x10, 0x20, false),
        (0, 0, 0, false),
        (1, 0x10, 0, false),
    ][0];

    let w = World::new(e);
    w.e.mem.set_u8(LOCK_ACOUSTIC_SPACE, locked);
    w.e.set_global(CURRENT_SPACE, current);
    if stage == 0 {
        return args![argument].to_vec();
    }

    w.e.call(0x0082eb70, &args![argument]);

    let (locked, current, argument, _cleared) = [
        (0u8, 0x10u32, 0u32, true),
        (0, 0x10, 0x10, true),
        (0, 0x10, 0x20, false),
        (0, 0, 0, false),
        (1, 0x10, 0, false),
    ][1];

    let w = World::new(e);
    w.e.mem.set_u8(LOCK_ACOUSTIC_SPACE, locked);
    w.e.set_global(CURRENT_SPACE, current);
    if stage == 1 {
        return args![argument].to_vec();
    }

    w.e.call(0x0082eb70, &args![argument]);

    let (locked, current, argument, _cleared) = [
        (0u8, 0x10u32, 0u32, true),
        (0, 0x10, 0x10, true),
        (0, 0x10, 0x20, false),
        (0, 0, 0, false),
        (1, 0x10, 0, false),
    ][2];

    let w = World::new(e);
    w.e.mem.set_u8(LOCK_ACOUSTIC_SPACE, locked);
    w.e.set_global(CURRENT_SPACE, current);
    if stage == 2 {
        return args![argument].to_vec();
    }

    w.e.call(0x0082eb70, &args![argument]);

    let (locked, current, argument, _cleared) = [
        (0u8, 0x10u32, 0u32, true),
        (0, 0x10, 0x10, true),
        (0, 0x10, 0x20, false),
        (0, 0, 0, false),
        (1, 0x10, 0, false),
    ][3];

    let w = World::new(e);
    w.e.mem.set_u8(LOCK_ACOUSTIC_SPACE, locked);
    w.e.set_global(CURRENT_SPACE, current);
    if stage == 3 {
        return args![argument].to_vec();
    }

    w.e.call(0x0082eb70, &args![argument]);

    let (locked, current, argument, _cleared) = [
        (0u8, 0x10u32, 0u32, true),
        (0, 0x10, 0x10, true),
        (0, 0x10, 0x20, false),
        (0, 0, 0, false),
        (1, 0x10, 0, false),
    ][4];

    let w = World::new(e);
    w.e.mem.set_u8(LOCK_ACOUSTIC_SPACE, locked);
    w.e.set_global(CURRENT_SPACE, current);
    args![argument].to_vec()
}

fn prepare_int_seen_data_save_game_saves_every_section(e: &mut Engine) -> Vec<u32> {
    let first = e.mem.alloc(0x2c);
    let second = e.mem.alloc(0x2c);
    e.mem.set_u32(first + 0x28, second);
    e.register_double(SAVE_DATA, |_, _| Ret::default());
    e.register_double(START_VARIABLE_SIZED_VALUE, |_, _| seen_word(0x77));
    e.register_double(SAVE_VARIABLE_SIZED_VALUE, |_, _| Ret::default());
    args![first, 0x9000u32].to_vec()
}

fn prepare_add_reference_ov2_and_the_file_of_a_form_id(e: &mut Engine, stage: u32) -> Vec<u32> {
    let entries = n088_rig(e);
    e.map(0x011c_3000, 0x1000);
    e.set_global(DATA_HANDLER, 0x0aaa_0000u32);

    let loaded = form(e, 0x20, 0x0200_0001, false);
    e.register_double(FORM_BY_ID, move |_, a| {
        n088_ret(if a[0] == 0x0200_0001 { loaded } else { 0 })
    });
    e.register_double(FORM_GET_FILE, |_, _| n088_ret(0x0f10_0000));
    e.register_double(FILE_FOR_TEMP_ID, |_, a| {
        n088_ret(if a[0] == 0xff00_0001 { 0x0f20_0000 } else { 0 })
    });
    e.register_double(HANDLER_GET_COMPILED_FILE, |_, a| {
        n088_ret(0x0f30_0000 + a[1])
    });
    let this = e.mem.alloc(0x34);
    for (id, _file) in [
        (0x0200_0001u32, 0x0f10_0000u32),
        (0xff00_0001, 0x0f20_0000),
        (0x0300_0002, 0x0f30_0003),
    ] {
        e.call(0x0084_3fe0, &[this, 0xdead, id]);
    }

    e.register_double(FORM_KEY_00460140, |_, _| n088_ret(0x1111));
    e.register_double(SLOT_NAME, |_, _| n088_ret(0x0300_1000));
    e.register_double(SAVE_GAME_WARNING, |_, _| Ret::default());
    for key in [
        EXTERIOR_BLOCK_KEY,
        EXTERIOR_SUB_BLOCK_KEY,
        CELL_COORDINATE_KEY,
    ] {
        e.register_double(key, |_, _| n088_ret(0x70));
    }
    if stage == 0 {
        return ([this, 0, 1, 2, 0x0200_0001, 9]).to_vec();
    }

    e.call(0x0084_38b0, &[this, 0, 1, 2, 0x0200_0001, 9]);

    let world = form(e, 0x41, 0x0400_0004, false);
    if stage == 1 {
        return ([this, world, 1, 2, 0x0300_0002, 9]).to_vec();
    }

    e.call(0x0084_38b0, &[this, world, 1, 2, 0x0300_0002, 9]);

    let _ = value(&entries, this, 0x0f30_0003).unwrap();

    e.register_double(HANDLER_GET_COMPILED_FILE, |_, _| n088_ret(0));
    ([this, world, 1, 2, 0x0300_0002, 9]).to_vec()
}

fn prepare_deleting_the_file_maps_and_the_destructor(e: &mut Engine) -> Vec<u32> {
    e.put_vtable(0x0610_0000, &[0x7000_0000]);
    quiet(
        e,
        &[
            0x7000_0000,
            MAP_REMOVE_ALL,
            0x0084_54f0,
            0x0084_4e80,
            0x0040_1030,
        ],
    );
    let first = e.mem.alloc(4);
    let second = e.mem.alloc(4);
    e.mem.set_u32(first, 0x0610_0000);
    e.mem.set_u32(second, 0x0610_0000);
    map_doubles(e, vec![(1, first), (2, 0), (3, second)]);
    let this = e.mem.alloc(0x34);
    e.mem.set_u32(this + 0x30, 9);
    ([this]).to_vec()
}

fn prepare_length_asks_the_stream(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _) = b052_rig(e, true);
    let result = e.mem.alloc(8);
    e.mem.set_u32(this + 0x12c, 5);
    if stage == 0 {
        return args![this, result].to_vec();
    }

    e.call(0x0082_f570, &args![this, result]);

    let (this, _) = b052_rig(e, false);
    let result = e.mem.alloc(8);
    e.mem.set_u64(result, 7);
    args![this, result].to_vec()
}

fn prepare_int_save_game_writes_the_count_once(e: &mut Engine) -> Vec<u32> {
    n072_engine(e);
    int_vtable(e);
    let written: Writes = Rc::default();
    let log = written.clone();
    e.register_double(TES_SAVE_WRITE, move |e, a| {
        log.borrow_mut().push((a[1], e.mem.bytes(a[1], a[2])));
        Ret::default()
    });
    let third = section(e, 5, 6, 0);
    let second = section(e, 3, 4, third);
    let first = section(e, 1, 2, second);
    args![first, 0u32].to_vec()
}

fn prepare_in_hearing_range_compares_each_axis_to_the_reach(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (position, _answer) = [
        ((10.0f32, 20.0f32, 30.0f32), true),
        ((210.0, 20.0, 30.0), true),
        ((211.0, 20.0, 30.0), false),
        ((10.0, -180.0, 30.0), true),
        ((10.0, -181.0, 30.0), false),
        ((10.0, 20.0, 231.0), false),
    ][0];

    let mut w = World::new(e);
    w.listener();
    let object = w.object();
    w.e.mem.set_u8(object + 0x45, 2);
    if stage == 0 {
        return args![object, position.0, position.1, position.2, 1.0f32].to_vec();
    }

    let _result =
        w.e.call(
            0x0082eca0,
            &args![object, position.0, position.1, position.2, 1.0f32],
        )
        .bool();

    let (position, _answer) = [
        ((10.0f32, 20.0f32, 30.0f32), true),
        ((210.0, 20.0, 30.0), true),
        ((211.0, 20.0, 30.0), false),
        ((10.0, -180.0, 30.0), true),
        ((10.0, -181.0, 30.0), false),
        ((10.0, 20.0, 231.0), false),
    ][1];

    let mut w = World::new(e);
    w.listener();
    let object = w.object();
    w.e.mem.set_u8(object + 0x45, 2);
    if stage == 1 {
        return args![object, position.0, position.1, position.2, 1.0f32].to_vec();
    }

    let _result =
        w.e.call(
            0x0082eca0,
            &args![object, position.0, position.1, position.2, 1.0f32],
        )
        .bool();

    let (position, _answer) = [
        ((10.0f32, 20.0f32, 30.0f32), true),
        ((210.0, 20.0, 30.0), true),
        ((211.0, 20.0, 30.0), false),
        ((10.0, -180.0, 30.0), true),
        ((10.0, -181.0, 30.0), false),
        ((10.0, 20.0, 231.0), false),
    ][2];

    let mut w = World::new(e);
    w.listener();
    let object = w.object();
    w.e.mem.set_u8(object + 0x45, 2);
    if stage == 2 {
        return args![object, position.0, position.1, position.2, 1.0f32].to_vec();
    }

    let _result =
        w.e.call(
            0x0082eca0,
            &args![object, position.0, position.1, position.2, 1.0f32],
        )
        .bool();

    let (position, _answer) = [
        ((10.0f32, 20.0f32, 30.0f32), true),
        ((210.0, 20.0, 30.0), true),
        ((211.0, 20.0, 30.0), false),
        ((10.0, -180.0, 30.0), true),
        ((10.0, -181.0, 30.0), false),
        ((10.0, 20.0, 231.0), false),
    ][3];

    let mut w = World::new(e);
    w.listener();
    let object = w.object();
    w.e.mem.set_u8(object + 0x45, 2);
    if stage == 3 {
        return args![object, position.0, position.1, position.2, 1.0f32].to_vec();
    }

    let _result =
        w.e.call(
            0x0082eca0,
            &args![object, position.0, position.1, position.2, 1.0f32],
        )
        .bool();

    let (position, _answer) = [
        ((10.0f32, 20.0f32, 30.0f32), true),
        ((210.0, 20.0, 30.0), true),
        ((211.0, 20.0, 30.0), false),
        ((10.0, -180.0, 30.0), true),
        ((10.0, -181.0, 30.0), false),
        ((10.0, 20.0, 231.0), false),
    ][4];

    let mut w = World::new(e);
    w.listener();
    let object = w.object();
    w.e.mem.set_u8(object + 0x45, 2);
    if stage == 4 {
        return args![object, position.0, position.1, position.2, 1.0f32].to_vec();
    }

    let _ =
        w.e.call(
            0x0082eca0,
            &args![object, position.0, position.1, position.2, 1.0f32],
        )
        .bool();

    let (position, _answer) = [
        ((10.0f32, 20.0f32, 30.0f32), true),
        ((210.0, 20.0, 30.0), true),
        ((211.0, 20.0, 30.0), false),
        ((10.0, -180.0, 30.0), true),
        ((10.0, -181.0, 30.0), false),
        ((10.0, 20.0, 231.0), false),
    ][5];

    let mut w = World::new(e);
    w.listener();
    let object = w.object();
    w.e.mem.set_u8(object + 0x45, 2);
    args![object, position.0, position.1, position.2, 1.0f32].to_vec()
}

fn prepare_in_hearing_range_needs_an_object_and_a_listener(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut w = World::new(e);
    let object = w.object();
    if stage == 0 {
        return args![object, 0.0f32, 0.0f32, 0.0f32, 1.0f32].to_vec();
    }

    w.listener();
    args![0u32, 10.0f32, 20.0f32, 30.0f32, 1.0f32].to_vec()
}

fn prepare_int_load_game_reads_the_count_and_chains_sections(e: &mut Engine) -> Vec<u32> {
    n072_engine(e);
    int_vtable(e);
    e.register_double(TES_SAVE_READ, |e, a| {
        if a[2] == 2 {
            e.mem.set_u16(a[1], 2);
        } else {
            e.mem.set_u8(a[1], 9);
        }
        Ret::default()
    });
    e.register_double(AUDIO_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    let first = section(e, 0, 0, 0);
    args![first, 0xffffu32].to_vec()
}

fn prepare_add_reference_finds_the_file_by_the_form_or_its_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, form) = rig(e, 0x7000, 0x0e00_0000);
    e.register_double(FORM_TEST_00425FD0, |_, _| 1u32.into_ret());
    if stage == 0 {
        return args![this, form, 5u32, 6u32].to_vec();
    }

    e.call(0x0084_3750, &args![this, form, 5u32, 6u32]);

    e.register_double(FORM_TEST_00425FD0, |_, _| 0x100u32.into_ret());
    args![this, form, 5u32, 6u32].to_vec()
}

fn prepare_add_reference_warns_without_a_file(e: &mut Engine) -> Vec<u32> {
    let (this, form) = rig(e, 0, 0);
    e.register_double(FORM_TEST_00425FD0, |_, _| 1u32.into_ret());
    args![this, form, 5u32, 6u32].to_vec()
}

fn prepare_array_set_size(e: &mut Engine, stage: u32) -> Vec<u32> {
    quiet(
        e,
        &[
            0x0084_54f0,
            ARRAY_REALLOCATE,
            ARRAY_CONSTRUCT,
            ARRAY_DESTROY,
        ],
    );
    e.register_double(0x7000_0004, |_, _| ret(0x0800_0000));

    let a = array(e, 0x1000, 4, 8);
    if stage == 0 {
        return ([a, 0, 2]).to_vec();
    }

    e.call(0x0084_4ae0, &[a, 0, 2]);

    let a = array(e, 0, 0, 0);
    if stage == 1 {
        return ([a, 3, 0]).to_vec();
    }

    e.call(0x0084_4ae0, &[a, 3, 0]);

    let a = array(e, 0x1000, 2, 4);
    if stage == 2 {
        return ([a, 6, 0]).to_vec();
    }

    e.call(0x0084_4ae0, &[a, 6, 0]);

    let a = array(e, 0x1000, 2, 8);
    if stage == 3 {
        return ([a, 5, 1]).to_vec();
    }

    e.call(0x0084_4ae0, &[a, 5, 1]);

    let a = array(e, 0x1000, 6, 8);
    if stage == 4 {
        return ([a, 2, 1]).to_vec();
    }

    e.call(0x0084_4ae0, &[a, 2, 1]);

    let a = array(e, 0x1000, 6, 8);
    if stage == 5 {
        return ([a, 3, 1]).to_vec();
    }

    e.call(0x0084_4ae0, &[a, 3, 1]);

    ([a, 1, 0x100]).to_vec()
}

fn prepare_read_moves_the_position_up_to_the_length(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _stream) = b052_rig(e, true);
    let result = e.mem.alloc(4);
    if stage == 0 {
        return args![this, 0xb000u32, 8u32, 0u32, result].to_vec();
    }

    e.call(0x0082_f3c0, &args![this, 0xb000u32, 8u32, 0u32, result]);

    if stage == 1 {
        return args![this, 0xb000u32, 0x20u32, 0u32, result].to_vec();
    }

    e.call(0x0082_f3c0, &args![this, 0xb000u32, 0x20u32, 0u32, result]);

    let (this, _) = b052_rig(e, false);
    args![this, 0xb000u32, 8u32, 0u32, result].to_vec()
}

fn prepare_resolve_sound_name_null_name_is_false(e: &mut Engine) -> Vec<u32> {
    let _ = World::new(e);
    args![0u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_resolve_sound_name_merges_the_sound_flags(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let sound = w.sound(0x44, 0x40 | 1 | 0x800 | 0x10, (0, 0), 0);
    w.e.set_global(TEST_SOUND_FORM, sound);
    let buffer = w.e.mem.alloc(0x104);
    let flags = w.e.mem.alloc(4);
    let out = w.e.mem.alloc(4);
    w.e.mem.set_u32(flags, 2);
    args![0x1234u32, buffer, flags, out].to_vec()
}

fn prepare_resolve_sound_name_defaults_to_the_second_flag_bit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut w = World::new(e);
    let sound = w.sound(0x45, 0, (0, 0), 0);
    w.e.set_global(TEST_SOUND_FORM, sound);
    let buffer = w.e.mem.alloc(0x104);
    let flags = w.e.mem.alloc(4);
    let out = w.e.mem.alloc(4);
    if stage == 0 {
        return args![7u32, buffer, flags, out].to_vec();
    }

    w.e.mem.set_u32(flags, 1);
    args![7u32, buffer, flags, out].to_vec()
}

fn prepare_resolve_sound_name_without_a_buffer_fails(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let sound = w.sound(0x46, 0, (0, 0), 0);
    w.e.set_global(TEST_SOUND_FORM, sound);
    let flags = w.e.mem.alloc(4);
    let out = w.e.mem.alloc(4);
    args![9u32, 0u32, flags, out].to_vec()
}

fn prepare_reconstruct_every_file(e: &mut Engine) -> Vec<u32> {
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_d000, 0x1000);
    e.set_global(0x011c_3f2c, 0x0aaa_0000u32);
    e.set_global(0x011d_df38, 0x0bbb_0000u32);
    let this = e.mem.alloc(0x34);
    e.mem.set_u32(this + 0x30, 0x40);

    e.put_vtable(0x0620_0000, &{
        let mut s = vec![0x7000_0000u32; 0x270 / 4];
        s[0x88 / 4] = 0x7000_0088;
        s[0xf0 / 4] = 0x7000_00f0;
        s
    });
    e.register_double(0x7000_0000, |_, _| Ret::default());
    e.register_double(ENTRY_TEST_MASK, |_, _| Ret::default());
    e.register_double(0x7000_00f0, |e, a| ret(u32::from(e.mem.u32(a[0] + 4) == 1)));
    e.register_double(0x7000_0088, |_, _| Ret::default());
    e.register_double(0x0040_13e0, |e, a| ret(u32::from(e.mem.u32(a[0] + 4) == 2)));
    let form = |e: &mut Engine, kind: u32| {
        let f = e.mem.alloc(8);
        e.mem.set_u32(f, 0x0620_0000);
        e.mem.set_u32(f + 4, kind);
        f
    };
    let forms = vec![form(e, 0), form(e, 1), form(e, 2), form(e, 1)];

    let list = Rc::new(RefCell::new(forms.clone()));
    let slots = e.mem.alloc(0x40);
    let l = list.clone();
    e.register_double(ARRAY_COUNT, move |_, a| {
        ret(if a[0] == this + 0x10 {
            l.borrow().len() as u32
        } else {
            0
        })
    });
    let l = list.clone();
    e.register_double(ARRAY_ELEMENT, move |e, a| {
        let f = l.borrow()[a[1] as usize];
        e.mem.set_u32(slots + 4 * a[1], f);
        ret(slots + 4 * a[1])
    });
    let l = list.clone();
    e.register_double(0x0084_4c90, move |_, a| {
        l.borrow_mut().remove(a[1] as usize);
        Ret::default()
    });

    let keep = forms[3];
    e.register_double(0x007a_f430, move |_, a| ret(u32::from(a[0] == keep)));
    quiet(e, &[ARRAY_REALLOCATE, ARRAY_DESTROY, 0x0055_0890]);
    e.register_double(0x0045_16b0, |_, _| ret(0x1203));
    e.register_double(0x0047_39b0, |_, a| ret(a[0] + 0x100));
    let first_map = e.mem.alloc(0x1c);
    let second_map = e.mem.alloc(0x1c);
    map_doubles(e, vec![(0x10, first_map), (0x11, second_map)]);
    ([this]).to_vec()
}

fn prepare_apply_settings_copies_every_value_to_the_handle(e: &mut Engine) -> Vec<u32> {
    let (w, sound, handle) = apply_world(e);
    let extra = w.e.mem.alloc(4);
    args![handle, sound, extra].to_vec()
}

fn prepare_apply_settings_defaults_the_distances_and_skips_optional_parts(
    e: &mut Engine,
) -> Vec<u32> {
    let (w, sound, handle) = apply_world(e);
    w.e.mem.set_u8(sound + 0x44, 0);
    w.e.mem.set_u8(sound + 0x45, 0);
    w.e.mem.set_u16(sound + 0x4e, 0);
    w.e.mem.set_u32(sound + 0x48, 0);
    args![handle, sound, 0u32].to_vec()
}

fn prepare_apply_settings_time_bytes_need_only_one_nonzero(e: &mut Engine) -> Vec<u32> {
    let (w, sound, handle) = apply_world(e);
    w.e.mem.set_u16(sound + 0x4e, 0x0700);
    args![handle, sound, 0u32].to_vec()
}

fn prepare_apply_settings_null_sound_returns_zero(e: &mut Engine) -> Vec<u32> {
    let (_, _, handle) = apply_world(e);
    args![handle, 0u32, 0u32].to_vec()
}

fn prepare_file_map_add_form_places_each_kind(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = n088_rig(e);
    e.map(0x0118_7000, 0x1000);
    e.set_global(TAG_BY_FORM_TYPE + 0xc * 0x20, 0x4f42_4a53u32);
    let world = form(e, 0x41, 0x0100_0010, false);
    let cell = form(e, 0x39, 0x0100_0001, false);
    e.register_double(CELL_GET_WORLD_SPACE, move |e, a| {
        n088_ret(e.mem.u32(a[0] + 0x2c))
    });
    e.register_double(FORM_TEST_00425FD0, |_, _| n088_ret(1));
    e.register_double(CELL_GET_DATA_X, |_, _| n088_ret(1));
    e.register_double(CELL_GET_DATA_Y, |_, _| n088_ret(2));
    for key in [
        CELL_BLOCK_KEY,
        CELL_SUB_BLOCK_KEY,
        EXTERIOR_BLOCK_KEY,
        EXTERIOR_SUB_BLOCK_KEY,
        CELL_COORDINATE_KEY,
    ] {
        e.register_double(key, |_, _| n088_ret(0x70));
    }
    e.register_double(RETURNS_THIS_006815C0, |_, a| n088_ret(a[0]));
    e.register_double(FORM_PARENT_CELL, |e, a| n088_ret(e.mem.u32(a[0] + 0x30)));
    e.register_double(FLOAT_TO_INT_00406D90, |_, a| {
        n088_ret(f32::from_bits(a[0]) as i32 as u32)
    });
    let reference = form(e, 0x3a, 0x0100_0002, true);
    let file_map = e.mem.alloc(0x1c);

    e.register_double(SLOT_LOCATION, |_, _| n088_ret(0));
    e.register_double(REFR_GET_WORLD_SPACE, move |_, _| n088_ret(world));
    let position = e.mem.alloc(12);
    e.mem.set_u32(position, 8192.0f32.to_bits());
    e.mem.set_u32(position + 4, (-4096.5f32).to_bits());
    e.register_double(SLOT_POSITION, move |_, _| n088_ret(position));
    if stage == 0 {
        return ([file_map, reference, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, reference, 9]);

    e.register_double(REFR_GET_WORLD_SPACE, |_, _| n088_ret(0));
    e.register_double(REFR_PARENT_CELL_008D6F30, move |_, _| n088_ret(cell));
    if stage == 1 {
        return ([file_map, reference, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, reference, 9]);

    e.register_double(SLOT_LOCATION, |e, a| {
        e.mem.set_u32(a[3], 0x99);
        n088_ret(1)
    });
    e.register_double(GET_LOCATION_CELL_OR_WORLD, move |e, a| {
        e.mem.set_u32(a[1], cell);
        Ret::default()
    });
    if stage == 2 {
        return ([file_map, reference, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, reference, 9]);

    e.register_double(GET_LOCATION_CELL_OR_WORLD, |_, _| Ret::default());
    if stage == 3 {
        return ([file_map, reference, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, reference, 9]);

    let typed = form(e, 0x43, 0x0100_0004, false);
    e.mem.set_u32(typed + 0x30, cell);
    e.mem.set_u32(cell + 0x2c, world);
    if stage == 4 {
        return ([file_map, typed, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, typed, 9]);

    e.mem.set_u32(cell + 0x2c, 0);
    if stage == 5 {
        return ([file_map, typed, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, typed, 9]);

    e.mem.set_u32(typed + 0x30, 0);
    if stage == 6 {
        return ([file_map, typed, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, typed, 9]);
    if stage == 7 {
        return ([file_map, cell, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, cell, 9]);
    if stage == 8 {
        return ([file_map, world, 9]).to_vec();
    }

    e.call(0x0084_2310, &[file_map, world, 9]);

    let other = form(e, 0x20, 0x0100_0005, false);
    ([file_map, other, 9]).to_vec()
}

fn prepare_finishing_an_entry(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = n088_rig(e);
    e.map(0x011d_d000, 0x1000);
    e.set_global(SAVE_LOAD_GAME, 0x0bbb_0000u32);
    let refr = form(e, 0x3a, 1, true);
    let entry = e.mem.alloc(8);
    e.mem.set_u32(entry, refr);

    let mut slots = vec![0u32; 0x100];
    slots[0xf0 / 4] = SLOT_REFERENCE;
    for slot in [0x1d0u32, 0xfc, 0x100, 0x21c, 0x260, 0xf8] {
        slots[slot as usize / 4] = 0x7200_0000 + slot;
    }
    e.put_vtable(0x0720_0000, &slots);
    e.mem.set_u32(refr, 0x0720_0000);
    e.register_double(0x7200_01d0, |e, a| n088_ret(e.mem.u32(a[0] + 0x30)));
    e.register_double(0x7200_00fc, |e, a| n088_ret(e.mem.u32(a[0] + 0x34)));
    e.register_double(0x7200_0100, |e, a| n088_ret(e.mem.u32(a[0] + 0x38)));
    e.register_double(0x7200_021c, |e, a| n088_ret(e.mem.u32(a[0] + 0x3c)));
    e.register_double(0x7200_00f8, |_, _| n088_ret(0));
    n088_quiet(
        e,
        &[
            0x7200_0260,
            REFERENCE_SET_SCALE,
            TERRAIN_HIDE_TREE,
            PROCESS_LISTS_REMOVE_REFERENCE,
            SET_SAVED_ACQUIRE_OBJECT,
            QUEUE_INIT_PACKAGE_LOCATIONS,
            INIT_DEFAULT_WORN,
            INIT_WORN,
            OBJECT_SET_00693EF0,
            0x7000_0000,
        ],
    );
    e.register_double(SCALE_SOURCE_009CDAE0, |_, _| Ret {
        st0: 1.5,
        ..Ret::default()
    });
    e.register_double(REFR_GET_SCALE, |_, _| Ret {
        st0: 1.25,
        ..Ret::default()
    });
    e.register_double(SCALE_VALUE_00598040, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    e.register_double(ENTRY_TEST_MASK, |_, a| n088_ret(u32::from(a[1] == 8)));
    e.register_double(REFR_BASE_FORM, |_, _| n088_ret(0x0d00_0000));
    e.register_double(FORM_TEST_00549580, |_, _| n088_ret(1));
    e.register_double(FORM_TEST_00440DA0, |_, _| n088_ret(1));
    e.register_double(REFR_GET_WORLD_SPACE, |_, _| n088_ret(0x0d10_0000));
    e.register_double(WORLD_GET_TERRAIN_MANAGER, |_, _| n088_ret(0x0d20_0000));
    e.register_double(REFR_TEST_00437B90, |e, a| n088_ret(e.mem.u32(a[0] + 0x2c)));
    let acquire = e.mem.alloc(4);
    e.put_vtable(0x0730_0000, &[0x7000_0000]);
    e.mem.set_u32(acquire, 0x0730_0000);
    e.register_double(GET_SAVED_ACQUIRE_OBJECT, move |e, a| {
        n088_ret(if e.mem.u32(a[0] + 0x28) != 0 {
            acquire
        } else {
            0
        })
    });
    e.register_double(GET_CURRENT_PROCESS_TYPE, |_, _| n088_ret(2));
    e.register_double(ACQUIRE_OBJECT_CONSTRUCT, |_, a| n088_ret(a[0]));
    e.register_double(ACTOR_BASE_004181E0, |_, _| n088_ret(0x0d30_0000));

    e.mem.set_u32(refr + 0x30, 0x0d40_0000);
    e.mem.set_u32(refr + 0x34, 1);
    e.mem.set_u32(refr + 0x38, 1);
    e.mem.set_u32(refr + 0x2c, 1);
    e.mem.set_u32(refr + 0x28, 1);
    if stage == 0 {
        return ([0x1234, entry]).to_vec();
    }

    e.call(0x0084_3c90, &[0x1234, entry]);

    e.register_double(REFR_GET_SCALE, |_, _| Ret {
        st0: 1.5,
        ..Ret::default()
    });
    e.mem.set_u32(refr + 0x2c, 0);
    e.mem.set_u32(refr + 0x28, 0);
    e.mem.set_u32(refr + 0x3c, 1);
    if stage == 1 {
        return ([0, entry]).to_vec();
    }

    e.call(0x0084_3c90, &[0, entry]);

    e.register_double(REFR_GET_SCALE, |_, _| Ret {
        st0: f64::NAN,
        ..Ret::default()
    });
    if stage == 2 {
        return ([0, entry]).to_vec();
    }

    e.call(0x0084_3c90, &[0, entry]);

    let other = form(e, 0x43, 2, false);
    e.mem.set_u32(other, 0x0720_0000);
    e.mem.set_u32(other + 0x20, 0);
    e.register_double(SLOT_REFERENCE, |e, a| n088_ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(FORM_OBJECT_0068EFB0, |_, _| n088_ret(0x0d50_0000));
    e.register_double(FORM_TEST_00440DA0, |_, _| n088_ret(0x0201));
    e.mem.set_u32(entry, other);
    if stage == 3 {
        return ([0, entry]).to_vec();
    }

    e.call(0x0084_3c90, &[0, entry]);

    e.register_double(0x7200_00f8, |_, _| n088_ret(1));
    e.put_vtable(0x0740_0000, &[0, 0, 0, 0, 0x7400_0010]);
    e.mem.set_u32(other + 0x30, 0x0740_0000);
    e.register_double(0x7400_0010, |_, _| Ret::default());
    ([0, entry]).to_vec()
}

fn prepare_update_stops_after_the_footsteps_when_region_updates_are_disabled(
    e: &mut Engine,
) -> Vec<u32> {
    space_world(e);
    Vec::new()
}

fn prepare_update_precaches_the_no_activation_sound_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (mut w, _) = space_world(e);
    w.e.set_global(NO_ACTIVATION_SOUND, 0u32);
    w.e.set_global(AUDIO_DATA_HANDLER, 0x6666u32);
    let form = w.sound(0x88, 0, (0, 0), 0);
    w.e.set_global(TEST_SOUND_FORM, form);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    ([]).to_vec()
}

fn prepare_update_takes_the_acoustic_space_of_the_cell(e: &mut Engine) -> Vec<u32> {
    let (mut w, player) = space_world(e);
    let space = w.space(0, [0; 4]);
    let cell = w.object();
    w.e.mem.set_u32(cell + 0x100, space);
    w.e.mem.set_u32(player + 0x40, cell);
    ([]).to_vec()
}

fn prepare_update_clears_the_space_without_a_cell(e: &mut Engine) -> Vec<u32> {
    let (mut w, _) = space_world(e);
    let space = w.space(0, [0; 4]);
    w.e.set_global(CURRENT_SPACE, space);
    ([]).to_vec()
}

fn prepare_update_keeps_the_space_while_the_player_is_in_a_transition(e: &mut Engine) -> Vec<u32> {
    let (mut w, player) = space_world(e);
    let space = w.space(0, [0; 4]);
    w.e.set_global(CURRENT_SPACE, space);
    w.e.mem.set_u8(player + 0x5f9, 1);
    ([]).to_vec()
}

fn prepare_update_switches_to_the_flagged_space_of_the_cell_at_once(e: &mut Engine) -> Vec<u32> {
    let (mut w, player) = space_world(e);
    let old = w.space(0, [0; 4]);
    let new = w.space(1, [0; 4]);
    let cell = w.object();
    w.e.mem.set_u32(cell + 0x100, new);
    w.e.mem.set_u32(player + 0x40, cell);
    w.e.set_global(CURRENT_SPACE, old);
    w.e.set_global(NEXT_SPACE, new);
    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    ([]).to_vec()
}

fn prepare_update_applies_or_drops_a_pending_space_change(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (mut w, player) = space_world(e);
    let space = w.space(0, [0; 4]);
    let other = w.space(0, [0; 4]);
    let cell = w.object();
    w.e.mem.set_u32(cell + 0x100, space);
    w.e.mem.set_u32(player + 0x40, cell);
    w.e.set_global(CURRENT_SPACE, space);

    w.e.set_global(NEXT_SPACE, space);
    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    w.e.set_global(NEXT_SPACE, other);
    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    ([]).to_vec()
}

fn prepare_update_starts_and_stops_the_underwater_loop(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (mut w, player) = space_world(e);
    let cell = w.object();
    w.e.mem.set_u32(player + 0x40, cell);
    w.e.mem.set_u8(TEST_UNDERWATER, 1);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    w.set_playing(UNDERWATER_LOOP);
    if stage == 1 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    w.e.mem.set_u8(TEST_UNDERWATER, 0);
    ([]).to_vec()
}

fn prepare_update_hands_the_game_hour_to_the_audio_and_stores_the_time(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let player = w.region_setup(&[], 12.0, 0);
    w.e.mem.set_u32(player + 0x7dc, 0x5555);
    ([]).to_vec()
}

fn prepare_update_without_a_sky_uses_hour_zero(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    w.region_setup(&[], 12.0, 0);
    let tes = w.object();
    w.e.set_global(TES, tes);
    ([]).to_vec()
}

fn prepare_update_skips_the_tes_hook_when_the_top_menu_matches(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    w.region_setup(&[], 12.0, 0);
    w.e.mem.set_u8(TEST_TOP_MENU, 1);
    ([]).to_vec()
}

fn prepare_quick_update_drains_the_map_when_the_list_is_empty(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    w.region_setup(&[], 12.0, 0);
    w.e.set_global(TEST_NOW, 1500u32);
    let first = w.e.mem.alloc(0xc);
    let second = w.e.mem.alloc(0xc);
    w.map.borrow_mut().extend([(0x11, first), (0x22, second)]);
    ([]).to_vec()
}

fn prepare_quick_update_leaves_the_map_when_the_list_has_sounds(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (0, 0));
    w.region_setup(&[entry], 12.0, 0);
    w.e.set_global(TEST_NOW, 1500u32);
    let handle = w.e.mem.alloc(0xc);
    w.map.borrow_mut().push((0x31, handle));
    ([]).to_vec()
}

fn prepare_full_update_starts_a_looping_region_sound_and_tracks_it(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let (_sound, entry) = w.looping_entry(0x31, 0, (0, 0));
    w.region_setup(&[entry], 12.0, 0);
    ([]).to_vec()
}

fn prepare_full_update_fades_out_a_playing_loop_that_the_weather_rules_out(
    e: &mut Engine,
) -> Vec<u32> {
    let mut w = World::new(e);

    let (_, entry) = w.looping_entry(0x31, 1, (0, 0));
    w.region_setup(&[entry], 12.0, 2);
    let handle = w.e.mem.alloc(0xc);
    w.set_playing(handle);
    w.map.borrow_mut().push((0x31, handle));
    ([]).to_vec()
}

fn prepare_full_update_restarts_a_stopped_loop_that_is_allowed_again(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);

    let (_, entry) = w.looping_entry(0x31, 3, (0, 0));
    w.region_setup(&[entry], 12.0, 2);
    let handle = w.e.mem.alloc(0xc);

    w.e.mem.set_u32(handle, 0x99);
    w.map.borrow_mut().push((0x31, handle));
    ([]).to_vec()
}

fn prepare_full_update_without_a_weather_mask_ignores_the_entry_flags(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);

    let (_, entry) = w.looping_entry(0x31, 1, (0, 0));
    w.region_setup(&[entry], 12.0, 0);
    ([]).to_vec()
}

fn prepare_full_update_honors_the_time_window_of_a_sound(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (hour, _allowed) = [(1.0f32, true), (12.0, false), (0.5, false)][0];

    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (8, 16));
    w.region_setup(&[entry], hour, 0);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _allowed) = [(1.0f32, true), (12.0, false), (0.5, false)][1];

    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (8, 16));
    w.region_setup(&[entry], hour, 0);
    if stage == 1 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _allowed) = [(1.0f32, true), (12.0, false), (0.5, false)][2];

    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (8, 16));
    w.region_setup(&[entry], hour, 0);
    ([]).to_vec()
}

fn prepare_full_update_honors_a_window_that_wraps_past_midnight(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (hour, _allowed) = [(2.0f32, true), (0.2, true), (1.0, false)][0];

    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (20, 4));
    w.region_setup(&[entry], hour, 0);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _allowed) = [(2.0f32, true), (0.2, true), (1.0, false)][1];

    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (20, 4));
    w.region_setup(&[entry], hour, 0);
    if stage == 1 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _allowed) = [(2.0f32, true), (0.2, true), (1.0, false)][2];

    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (20, 4));
    w.region_setup(&[entry], hour, 0);
    ([]).to_vec()
}

fn prepare_full_update_ignores_a_window_narrower_than_a_step(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (2, 2));
    w.region_setup(&[entry], 20.0, 0);
    ([]).to_vec()
}

fn prepare_full_update_plays_a_one_shot_around_the_listener_on_a_good_roll(
    e: &mut Engine,
) -> Vec<u32> {
    let mut w = World::new(e);

    let sound = w.sound(0x32, 0x40, (0, 0), 0);
    let entry = w.region_sound(sound, 0, 20_000_000);
    w.region_setup(&[entry], 12.0, 0);
    w.listener();

    w.chances.borrow_mut().extend([true, true, false]);
    w.randoms.borrow_mut().extend([0u32, 5]);
    ([]).to_vec()
}

fn prepare_full_update_one_shot_uses_the_player_when_there_is_no_listener(
    e: &mut Engine,
) -> Vec<u32> {
    let mut w = World::new(e);
    let sound = w.sound(0x32, 0, (0, 0), 0);
    let entry = w.region_sound(sound, 0, 20_000_000);
    w.region_setup(&[entry], 12.0, 0);
    w.chances.borrow_mut().extend([true, false, false]);
    ([]).to_vec()
}

fn prepare_full_update_one_shot_needs_the_roll(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let sound = w.sound(0x32, 0, (0, 0), 0);
    let entry = w.region_sound(sound, 0, 20_000_000);
    w.region_setup(&[entry], 12.0, 0);
    ([]).to_vec()
}

fn prepare_full_update_removes_a_tracked_sound_that_left_the_list(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);

    let sound = w.sound(0x32, 0, (0, 0), 0);
    let entry = w.region_sound(sound, 0, 0);
    w.region_setup(&[entry], 12.0, 0);
    let stale = w.e.mem.alloc(0xc);
    w.map.borrow_mut().push((0x99, stale));
    ([]).to_vec()
}

fn prepare_full_update_does_not_rewind_the_list_between_tracked_sounds(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (0, 0));
    w.region_setup(&[entry], 12.0, 0);
    let stale = w.e.mem.alloc(0xc);
    let kept = w.e.mem.alloc(0xc);
    w.set_playing(kept);
    w.map.borrow_mut().extend([(0x99, stale), (0x31, kept)]);
    ([]).to_vec()
}

fn prepare_full_update_keeps_everything_after_the_first_match(e: &mut Engine) -> Vec<u32> {
    let mut w = World::new(e);
    let (_, entry) = w.looping_entry(0x31, 0, (0, 0));
    w.region_setup(&[entry], 12.0, 0);
    let kept = w.e.mem.alloc(0xc);
    let late = w.e.mem.alloc(0xc);
    w.set_playing(kept);
    w.map.borrow_mut().extend([(0x31, kept), (0x99, late)]);
    ([]).to_vec()
}

fn prepare_ambient_loop_of_a_flagged_space_plays_the_first_sound(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, _, _) = ambient_world(e, 12.0, 1);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    w.e.set_global(TEST_NOW, 6000u32);
    ([]).to_vec()
}

fn prepare_ambient_loop_of_a_flagged_space_is_replaced_when_a_change_is_pending(
    e: &mut Engine,
) -> Vec<u32> {
    let (mut w, _, other) = ambient_world(e, 12.0, 1);
    w.set_playing(AMBIENT_LOOP);
    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    w.e.set_global(NEXT_SPACE, other);
    w.e.mem.set_u8(AMBIENT_REPLACED_FLAG, 1);
    ([]).to_vec()
}

fn prepare_ambient_loop_of_a_flagged_space_fades_a_playing_invalid_loop_by_half(
    e: &mut Engine,
) -> Vec<u32> {
    let (w, _, _) = ambient_world(e, 12.0, 1);

    w.e.mem.set_u32(AMBIENT_LOOP + 8, 1);
    ([]).to_vec()
}

fn prepare_ambient_loop_picks_the_sound_by_the_hour(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (hour, _slot, _expected) = [
        (4.0f32, 3u32, 0xa3u32),
        (8.0, 0, 0xa0),
        (12.0, 1, 0xa1),
        (20.0, 2, 0xa2),
        (23.0, 3, 0xa3),
    ][0];

    let (w, _, other) = ambient_world(e, hour, 0);

    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    w.e.set_global(NEXT_SPACE, other);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _slot, _expected) = [
        (4.0f32, 3u32, 0xa3u32),
        (8.0, 0, 0xa0),
        (12.0, 1, 0xa1),
        (20.0, 2, 0xa2),
        (23.0, 3, 0xa3),
    ][1];

    let (w, _, other) = ambient_world(e, hour, 0);

    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    w.e.set_global(NEXT_SPACE, other);
    if stage == 1 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _slot, _expected) = [
        (4.0f32, 3u32, 0xa3u32),
        (8.0, 0, 0xa0),
        (12.0, 1, 0xa1),
        (20.0, 2, 0xa2),
        (23.0, 3, 0xa3),
    ][2];

    let (w, _, other) = ambient_world(e, hour, 0);

    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    w.e.set_global(NEXT_SPACE, other);
    if stage == 2 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _slot, _expected) = [
        (4.0f32, 3u32, 0xa3u32),
        (8.0, 0, 0xa0),
        (12.0, 1, 0xa1),
        (20.0, 2, 0xa2),
        (23.0, 3, 0xa3),
    ][3];

    let (w, _, other) = ambient_world(e, hour, 0);

    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    w.e.set_global(NEXT_SPACE, other);
    if stage == 3 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (hour, _slot, _expected) = [
        (4.0f32, 3u32, 0xa3u32),
        (8.0, 0, 0xa0),
        (12.0, 1, 0xa1),
        (20.0, 2, 0xa2),
        (23.0, 3, 0xa3),
    ][4];

    let (w, _, other) = ambient_world(e, hour, 0);

    w.e.mem.set_u8(UPDATE_ACOUSTIC_SPACE, 1);
    w.e.set_global(NEXT_SPACE, other);
    ([]).to_vec()
}

fn prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][0];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 0 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][1];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 1 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][2];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 2 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][3];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 3 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][4];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 4 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][5];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 5 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][6];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 6 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][7];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 7 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][8];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    if stage == 8 {
        return ([]).to_vec();
    }

    w.e.call(0x0082d7c0, &[]);

    let (slot, hour, _changes) = [
        (0u32, 9.0f32, false),
        (0, 11.0, true),
        (1, 17.0, false),
        (1, 19.0, true),
        (2, 21.0, false),
        (2, 23.0, true),
        (3, 5.0, false),
        (3, 7.0, true),
        (3, 23.0, false),
        (9, 12.0, false),
    ][9];

    let (w, _, _) = ambient_world(e, hour, 0);
    w.e.set_global(CURRENT_TIME_SLOT, slot);
    ([]).to_vec()
}

fn prepare_ambient_loop_is_faded_out_without_a_player(e: &mut Engine) -> Vec<u32> {
    let (w, _, _) = ambient_world(e, 12.0, 0);
    w.e.set_global(PLAYER, 0u32);
    w.e.mem.set_u8(TEST_TOP_MENU, 1);

    w.e.map(0, 0x1000);
    ([]).to_vec()
}

fn prepare_region_sounds_come_from_the_current_spaces_region_data(e: &mut Engine) -> Vec<u32> {
    let (mut w, space, _) = ambient_world(e, 12.0, 0);
    let (_, entry) = w.looping_entry(0x31, 0, (0, 0));
    let list = w.list(&[entry]);

    let owner = w.object();
    let data_list = w.object();
    let region_entry = w.object();
    w.e.mem.set_u32(space + 0x48, owner);
    w.e.mem.set_u32(owner + 0x18, data_list);
    w.e.mem.set_u32(data_list + 0x20, region_entry);
    let (item, next) = (word(w.e, list), word(w.e, list + 4));
    w.e.mem.set_u32(region_entry + 0xc, item);
    w.e.mem.set_u32(region_entry + 0x10, next);
    ([]).to_vec()
}

fn prepare_reconstruct_forms_walks_an_interior_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    let entries = reconstruct_rig(e);
    let grup = 0x5055_5247;
    let cell_tag = 0x4c4c_4543;
    let _ = stream(
        e,
        vec![
            [0x5434_4553, 0, 0, 0, 0],
            [grup, 0x100, cell_tag, 0, 0],
            [grup, 0x80, 7, 2, 0],
            [grup, 0x60, 8, 3, 0],
            [cell_tag, 0x20, 0, 0x1234, 0],
            [grup, 0x40, 0x1234, 6, 0],
            [0x5246_4552, 0x10, 0, 0x55, 0],
            [0x5246_4552, 0x10, 0, 0x56, 0],
        ],
        vec![],
    );
    let file = 0x0f00_0000;
    let this = e.mem.alloc(0x1c);
    e.mem.set_u32(this + 0x18, 2);
    let blocks = e.mem.alloc(0x18);
    e.mem.set_u32(this + 0x10, blocks);
    let forms = e.mem.alloc(0x14);
    {
        let mut table = entries.borrow_mut();
        table.push((blocks, 7, 0x0e00_0000));
        table.push((0x0e00_0000, 8, 0x0e10_0000));
        table.push((0x0e10_0000, 0x1234, forms));
    }
    e.register_double(FORMS_MAP_TEST_FLAGS, move |_, a| {
        n088_ret(u32::from(a[1] == 1 || a[1] == 2))
    });
    let cell = form(e, 0x39, 0x1234, false);
    let reference = form(e, 0x20, 0x55, false);
    e.register_double(FORM_BY_ID, move |_, a| {
        n088_ret(if a[0] == 0x1234 { cell } else { 0 })
    });
    e.register_double(WORD_GETTER_0044EDB0, |_, _| n088_ret(0x10));
    e.register_double(FORM_DATA_GET_AT, move |e, a| {
        e.mem.set_u32(a[2], reference);
        e.mem.set_u32(a[2] + 4, 3);
        n088_ret(1)
    });
    let arrays = arrays(e);
    if stage == 0 {
        return ([this, file, arrays]).to_vec();
    }

    e.call(0x0084_27f0, &[this, file, arrays]);

    let _ = e.mem.u32(arrays + 0x14);

    let _ = e.mem.u32(arrays + 4);

    e.mem.set_u32(this + 0x18, 0);
    ([this, file, arrays]).to_vec()
}

fn prepare_reconstruct_forms_stores_and_follows_group_offsets(e: &mut Engine) -> Vec<u32> {
    let entries = reconstruct_rig(e);
    e.register_double(FILE_GET_OPTIMIZED, |_, _| n088_ret(1));
    let grup = 0x5055_5247;
    let world_tag = 0x444c_5257;
    let _ = stream(
        e,
        vec![
            [grup, 0x100, world_tag, 0, 0],
            [grup, 0x80, 0x3c, 1, 0x9000],
            [0x5446_4f54, 0, 0, u32::MAX, 0],
            [grup, 0x200, 0x77, 7, 0],
            [grup, 0x40, 0x3c, 1, 0],
        ],
        vec![(0x9000, 4)],
    );
    let file = 0x0f00_0000;
    let this = e.mem.alloc(0x1c);
    e.mem.set_u32(this + 0x18, 5);
    let worlds = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0x14, worlds);
    let blocks = e.mem.alloc(0x18);
    e.mem.set_u32(blocks + 0x10, 0x0e20_0000);
    entries.borrow_mut().push((worlds, 0x0100_003c, blocks));
    e.register_double(ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });
    e.register_double(FORMS_MAP_TEST_FLAGS, |_, a| {
        n088_ret(u32::from(a[0] == 0x0e20_0000 && a[1] == 5))
    });
    let arrays = arrays(e);
    ([this, file, arrays]).to_vec()
}
impl<'a> World<'a> {
    fn new(e: &'a mut Engine) -> World<'a> {
        for page in [
            0x0101_6000,
            0x0101_7000,
            0x0101_a000,
            0x0102_0000,
            0x0102_3000,
            0x0103_0000,
            0x0103_4000,
            0x0107_c000,
            0x011c_3000,
            0x011d_c000,
            0x011d_d000,
            0x011d_e000,
            0x011f_6000,
            AUDIO,
        ] {
            e.map(page, 0x1000);
        }
        e.set_global(MILLISECONDS_PER_SECOND, 1000.0f64);
        e.set_global(HALF_SECOND_SCALE, 500.0f64);
        e.set_global(ONE_HUNDRED, 100.0f64);
        e.set_global(FIVE, 5.0f64);
        e.set_global(TIME_STEP, 0.09375f64);
        e.set_global(CHANCE_DIVISOR, 20000000.0f64);
        e.set_global(HALF, 0.5f32);
        e.set_global(MINUS_ONE, -1.0f64);
        e.set_global(HEIGHT_OFFSET, 256.0f64);

        for (setting, value) in [
            (FAS_FADE_START_TIME, 3.0f32),
            (FAS_FADE_OUT_TIME, 5.0),
            (REGION_LOOP_FADE_IN_TIME, 0.6),
            (FAS_FADE_IN_TIME, 2.0),
            (REGION_LOOP_FADE_OUT_TIME, 1.0),
            (DAWN_TIME, 6.0),
            (DAY_TIME, 10.0),
            (DUSK_TIME, 18.0),
            (NIGHT_TIME, 22.0),
        ] {
            e.set_global(setting + 4, value);
        }

        e.set_global(AMBIENT_LOOP, u32::MAX);
        e.set_global(UNDERWATER_LOOP, u32::MAX);

        let map: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
        let chances: Rc<RefCell<VecDeque<bool>>> = Rc::default();
        let randoms: Rc<RefCell<VecDeque<u32>>> = Rc::default();

        for address in [
            AUDIO_SET_GAME_HOUR,
            AUDIO_SET_ENVIRONMENT,
            AUDIO_PRECACHE,
            AUDIO_PRECACHE_FORM,
            SOUND_HANDLE_PLAY,
            SOUND_HANDLE_SET_POSITION,
            SOUND_HANDLE_SET_PRIORITY,
            SOUND_HANDLE_SET_STATIC_ATTENUATION,
            SOUND_HANDLE_SET_MIN_MAX,
            SOUND_HANDLE_SET_CURVE,
            SOUND_HANDLE_SET_REVERB,
            SOUND_HANDLE_SET_TIME_BYTES,
            SOUND_HANDLE_SET_PITCH,
            SOUND_HANDLE_FADE_OUT_AND_RELEASE,
            SOUND_HANDLE_START_FADE,
            SOUND_HANDLE_DESTROY,
            SOUND_HANDLE_DELETE,
            SOUND_HANDLE_SET_FLAG_BYTE,
            SOUND_HANDLE_CONSTRUCT_WITH_ID,
            IMPACT_MIXER_INIT_FOOTSTEPS,
            IMPACT_MIXER_UPDATE,
            TES_METHOD_00455690,
            LOG_MESSAGE,
            COPY_STRING,
            MEMORY_FREE,
            OPERATOR_DELETE,
            MAP_REMOVE_ALL,
            SAVE_FORM_ID,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.register_double(AUDIO_INSTANCE, |_, _| AUDIO.into_ret());
        e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
        e.register_double(GET_SOUND, |e, _| word(e, TEST_SOUND_FORM).into_ret());
        e.register_double(SOUND_FILE_NAME, |e, a| word(e, a[0] + 0x30).into_ret());
        e.register_double(COPY_SOUND_DATA, |e, a| {
            for i in 0..9 {
                let value = e.mem.u32(a[0] + 0x44 + 4 * i);
                e.mem.set_u32(a[1] + 4 * i, value);
            }
            a[1].into_ret()
        });
        e.register_double(SOUND_FLAG_BITS, |_, a| {
            let bits = if a[0] & 0x10 != 0 {
                0x10
            } else if a[0] & 0x200 != 0 {
                0x0200_0000
            } else if a[0] & 0x400 != 0 {
                0x0400_0000
            } else {
                0
            };
            u32::into_ret(bits)
        });
        e.register_double(DATA_HANDLER_FLAG, |e, _| {
            e.mem.u8(TEST_HANDLER_BUSY).into_ret()
        });
        e.register_double(DATA_HANDLER_HEAD_NODE, |e, _| {
            word(e, TEST_HANDLER_HEAD).into_ret()
        });
        e.register_double(SOUND_MAX_DISTANCE, |e, a| e.mem.u8(a[0] + 0x45).into_ret());
        e.register_double(WORD_GETTER_0044EDB0, |e, a| word(e, a[0] + 0x10).into_ret());
        e.register_double(FLOAT_ABSOLUTE_VALUE, |_, a| {
            f32::from_bits(a[0]).abs().into_ret()
        });
        e.register_double(REFR_PARENT_CELL_008D6F30, |e, a| {
            word(e, a[0] + 0x40).into_ret()
        });
        e.register_double(CELL_GET_ACOUSTIC_SPACE, |e, a| {
            word(e, a[0] + 0x100).into_ret()
        });
        e.register_double(SPACE_FLAG, |e, a| e.mem.u8(a[0] + 0x30).into_ret());
        e.register_double(SPACE_ENVIRONMENT, |e, a| word(e, a[0] + 0x4c).into_ret());
        e.register_double(SPACE_REGION_OWNER, |e, a| word(e, a[0] + 0x48).into_ret());
        e.register_double(REGION_DATA_LIST, |e, a| word(e, a[0] + 0x18).into_ret());
        e.register_double(REGION_DATA_LIST_FIND, |e, a| {
            assert_eq!(a[1], 7);
            word(e, a[0] + 0x20).into_ret()
        });
        e.register_double(REGION_DATA_SOUND_LIST, |_, a| (a[0] + 0xc).into_ret());
        e.register_double(SPACE_SOUND_0, |e, a| word(e, a[0] + 0x34).into_ret());
        e.register_double(SPACE_SOUND_1, |e, a| word(e, a[0] + 0x38).into_ret());
        e.register_double(SPACE_SOUND_2, |e, a| word(e, a[0] + 0x3c).into_ret());
        e.register_double(AUDIO_FORM_ID, |e, a| word(e, a[0] + 0xc).into_ret());
        e.register_double(LIST_NODE_IS_EMPTY, |e, a| {
            (word(e, a[0]) == 0 && word(e, a[0] + 4) == 0).into_ret()
        });
        e.register_double(LIST_NODE_NEXT, |e, a| word(e, a[0] + 4).into_ret());
        e.register_double(GET_SAVED_ACQUIRE_OBJECT, |e, a| {
            word(e, a[0] + 0x68).into_ret()
        });
        e.register_double(SKY_GET_GAME_HOUR, |e, a| e.mem.f32(a[0] + 0xec).into_ret());
        e.register_double(WEATHER_BYTE, |e, a| e.mem.u8(a[0] + a[1] + 0xe0).into_ret());
        e.register_double(AUDIO_LISTENER_UNDERWATER, |e, _| {
            e.mem.u8(TEST_UNDERWATER).into_ret()
        });
        e.register_double(AUDIO_ELAPSED_TIME, |e, _| word(e, TEST_NOW).into_ret());
        e.register_double(ABSOLUTE_VALUE, |_, a| (a[0] as i32).abs().into_ret());
        e.register_double(IS_TOP_MENU_ID, |e, a| {
            assert_eq!(a[0], 0x3f5);
            e.mem.u8(TEST_TOP_MENU).into_ret()
        });

        e.register_double(SOUND_HANDLE_IS_PLAYING, |e, a| {
            (word(e, a[0] + 8) == 1).into_ret()
        });
        e.register_double(SOUND_HANDLE_IS_VALID, |e, a| {
            (word(e, a[0]) != u32::MAX).into_ret()
        });
        e.register_double(SOUND_HANDLE_ASSIGN, |e, a| {
            for i in 0..3 {
                let value = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, value);
            }
            a[0].into_ret()
        });
        e.register_double(SOUND_HANDLE_RESET, |e, a| {
            e.mem.set_u32(a[0], u32::MAX);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0);
            ().into_ret()
        });
        e.register_double(SOUND_HANDLE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], u32::MAX);
            a[0].into_ret()
        });
        e.register_double(AUDIO_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(AUDIO_GET_SOUND_HANDLE_BY_NAME, |e, a| {
            e.mem.set_u32(a[1], 0x4321);
            a[1].into_ret()
        });
        e.register_double(AUDIO_GET_SOUND_HANDLE_BY_FILENAME, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            e.mem.set_u32(a[1] + 8, 1);
            a[1].into_ret()
        });
        e.register_double(RANDOM_CHANCE, {
            let chances = chances.clone();
            move |_, _| chances.borrow_mut().pop_front().unwrap_or(false).into_ret()
        });
        e.register_double(RANDOM_NUMBER, {
            let randoms = randoms.clone();
            move |_, _| randoms.borrow_mut().pop_front().unwrap_or(0).into_ret()
        });

        e.register_double(AUDIO_MAP_FIRST_POSITION, {
            let map = map.clone();
            move |_, _| u32::from(!map.borrow().is_empty()).into_ret()
        });
        e.register_double(AUDIO_MAP_NEXT, {
            let map = map.clone();
            move |e, a| {
                let position = e.mem.u32(a[1]) as usize;
                let (key, handle) = map.borrow()[position - 1];
                e.mem.set_u32(a[2], key);
                e.mem.set_u32(a[3], handle);
                let next = if position < map.borrow().len() {
                    position + 1
                } else {
                    0
                };
                e.mem.set_u32(a[1], next as u32);
                ().into_ret()
            }
        });
        e.register_double(MAP_REMOVE_AT, {
            let map = map.clone();
            move |_, a| {
                map.borrow_mut().retain(|(key, _)| *key != a[1]);
                ().into_ret()
            }
        });
        e.register_double(FILE_MAP_SET_AT, {
            let map = map.clone();
            move |_, a| {
                map.borrow_mut().push((a[1], a[2]));
                ().into_ret()
            }
        });
        e.register_double(FILE_MAP_GET_AT, {
            let map = map.clone();
            move |e, a| {
                let found = map.borrow().iter().find(|(key, _)| *key == a[1]).copied();
                if let Some((_, handle)) = found {
                    e.mem.set_u32(a[2], handle);
                }
                found.is_some().into_ret()
            }
        });
        e.register_double(MAP_IS_EMPTY, {
            let map = map.clone();
            move |_, _| map.borrow().is_empty().into_ret()
        });
        World {
            e,
            map,
            chances,
            randoms,
        }
    }

    fn object(&mut self) -> u32 {
        self.e.mem.alloc(0x1000)
    }

    fn sound(&mut self, form_id: u32, flags: u32, time: (u8, u8), max: u8) -> u32 {
        let sound = self.object();
        self.e.mem.set_u32(sound + 0xc, form_id);
        self.e.mem.set_u32(sound + 0x30, 0x7000_0000 + form_id);
        self.e.mem.set_u32(sound + 0x48, flags);
        self.e
            .mem
            .set_u16(sound + 0x4e, (time.0 as u16) << 8 | time.1 as u16);
        self.e.mem.set_u8(sound + 0x45, max);
        sound
    }

    fn region_sound(&mut self, sound: u32, flags: u32, chance: u32) -> u32 {
        let entry = self.e.mem.alloc(0xc);
        self.e.mem.set_u32(entry, sound);
        self.e.mem.set_u32(entry + 4, flags);
        self.e.mem.set_u32(entry + 8, chance);
        entry
    }

    fn list(&mut self, items: &[u32]) -> u32 {
        let head = self.e.mem.alloc(8);
        let mut node = head;
        for (index, item) in items.iter().enumerate() {
            self.e.mem.set_u32(node, *item);
            if index + 1 < items.len() {
                let next = self.e.mem.alloc(8);
                self.e.mem.set_u32(node + 4, next);
                node = next;
            }
        }
        head
    }

    fn point(&mut self, x: f32, y: f32, z: f32) -> u32 {
        let point = self.e.mem.alloc(0xc);
        for (i, value) in [x, y, z].into_iter().enumerate() {
            self.e.mem.set_f32(point + 4 * i as u32, value);
        }
        point
    }

    fn object_with_slot(&mut self, slot: u32, function: u32) -> u32 {
        let object = self.object();
        let vtable = self.e.mem.alloc(0x400);
        self.e.mem.set_u32(vtable + slot, function);
        self.e.mem.set_u32(object, vtable);
        object
    }

    fn player(&mut self, items: &[u32]) -> u32 {
        let player = self.object_with_slot(0x1f4, PLAYER_POSITION_FUNCTION);
        let list = self.list(items);
        let (item, next) = (word(self.e, list), word(self.e, list + 4));
        self.e.mem.set_u32(player + 0x774, item);
        self.e.mem.set_u32(player + 0x778, next);
        let position = self.point(100.0, 200.0, 300.0);
        self.e
            .register_double(PLAYER_POSITION_FUNCTION, move |_, _| position.into_ret());
        self.e.set_global(PLAYER, player);
        player
    }

    fn sky(&mut self, game_hour: f32, weather_mask: u8) -> u32 {
        let sky = self.object();
        let weather = self.object();
        self.e.mem.set_f32(sky + 0xec, game_hour);
        self.e.mem.set_u32(sky + 0x10, weather);
        self.e.mem.set_u8(weather + 0xe0 + 0xb, weather_mask);
        let tes = self.object();
        self.e.mem.set_u32(tes + 0x68, sky);
        self.e.set_global(TES, tes);
        sky
    }

    fn listener(&mut self) {
        let listener = self.object_with_slot(LISTENER_POSITION_SLOT, LISTENER_POSITION_FUNCTION);
        let position = self.point(10.0, 20.0, 30.0);
        self.e
            .register_double(LISTENER_POSITION_FUNCTION, move |_, _| position.into_ret());
        self.e.mem.set_u32(AUDIO + 0x10, listener);
    }

    fn space(&mut self, flag: u8, sounds: [u32; 4]) -> u32 {
        let space = self.object();
        self.e.mem.set_u8(space + 0x30, flag);
        self.e.mem.set_u32(space + 0x4c, 0x77);
        for (i, sound) in sounds.into_iter().enumerate() {
            self.e.mem.set_u32(space + 0x34 + 4 * i as u32, sound);
        }
        space
    }

    fn set_playing(&mut self, handle: u32) {
        self.e.mem.set_u32(handle, 0x99);
        self.e.mem.set_u32(handle + 8, 1);
    }

    fn region_setup(&mut self, items: &[u32], hour: f32, weather: u8) -> u32 {
        let player = self.player(items);
        self.e.set_global(NO_ACTIVATION_SOUND, 1u32);
        self.sky(hour, weather);
        self.e.set_global(LAST_REGION_UPDATE, 1000u32);
        self.e.set_global(TEST_NOW, 3000u32);
        player
    }

    fn looping_entry(&mut self, form_id: u32, entry_flags: u32, time: (u8, u8)) -> (u32, u32) {
        let sound = self.sound(form_id, 0x10, time, 0);
        let entry = self.region_sound(sound, entry_flags, 0);
        (sound, entry)
    }
}

#[test]
fn resources_movie_screen_size() {
    Diff::new(entry!(0x0086_7390, resource_management::movie_screen_size(Ptr) -> u32))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 2),
            1 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 5),
            2 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 8),
            3 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 11),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_bgs_movie_player_get_screen_width() {
    Diff::new(
        entry!(0x0086_72f0, resource_management::bgs_movie_player_get_screen_width(Ptr) -> u32),
    )
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 0),
        1 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 3),
        2 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 6),
        3 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 9),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_movie_player_get_screen_height() {
    Diff::new(
        entry!(0x0086_7340, resource_management::bgs_movie_player_get_screen_height(Ptr) -> u32),
    )
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 1),
        1 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 4),
        2 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 7),
        3 => prepare_screen_sizes_from_the_mode_or_the_fallback(e, 10),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_any_cell_flags() {
    Diff::new(entry!(0x0084_1990, resource_management::any_cell_flags(Ptr, u32) -> bool))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_queries_look_through_the_children(e, 2),
            1 => prepare_queries_look_through_the_children(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_forward_stream_slot_four() {
    Diff::new(entry!(0x0083_1ee0, resource_management::forward_stream_slot_four(Ptr) -> u32))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_slot_four_and_eight_forwarders(e, 0))
        .run()
        .assert_same();
}

#[test]
fn resources_forward_stream_slot_eight() {
    Diff::new(entry!(0x0083_1f10, resource_management::forward_stream_slot_eight(Ptr) -> u32))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_slot_four_and_eight_forwarders(e, 1))
        .run()
        .assert_same();
}

#[test]
fn resources_invoke_stream_operation() {
    Diff::new(
        entry!(0x0083_1eb0, resource_management::invoke_stream_operation(Ptr, u32, u32) -> u32),
    )
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_two_argument_forwarder(e))
    .run()
    .assert_same();
}

#[test]
fn resources_any_form_flags() {
    Diff::new(entry!(0x0084_1660, resource_management::any_form_flags(Ptr, u32) -> bool))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_queries_look_through_the_children(e, 0),
            1 => prepare_queries_look_through_the_children(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_store_table_entry() {
    Diff::new(entry!(
        0x0083_74e0,
        resource_management::store_table_entry(u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_store_table_entry_stores_into_the_table(e))
    .run()
    .assert_same();
}

#[test]
fn resources_insert_form_entry() {
    Diff::new(entry!(0x0084_31c0, resource_management::insert_form_entry(Ptr, u32, u32) -> u32))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_array_helpers(e, 1),
            1 => prepare_array_helpers(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_set_reconstruction_flag() {
    Diff::new(entry!(
        0x0084_3c10,
        resource_management::set_reconstruction_flag(Ptr, bool)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_small_members(e, 0),
        1 => prepare_small_members(e, 1),
        2 => prepare_small_members(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_enter_and_leave_table_scope() {
    Diff::new(entry!(
        0x0083_7520,
        resource_management::enter_and_leave_table_scope(
            u32, u32, u32, u32, u32, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_n089_00837520_only_enters_and_leaves_the_guard(e))
    .run()
    .assert_same();
}

#[test]
fn resources_interior_subblock_map() {
    Diff::new(entry!(
        0x0084_17e0,
        resource_management::interior_subblock_map(Ptr, u32, u32, u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cell_maps_find_or_make_their_children(e, 4))
    .goes_by_address(&[0x0054_4210])
    .goes_by_address(&[0x0084_4590])
    .run()
    .assert_same();
}

#[test]
fn resources_file_has_flags() {
    Diff::new(entry!(0x0084_1e20, resource_management::file_has_flags(Ptr, u32) -> bool))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_queries_look_through_the_children(e, 4),
            1 => prepare_queries_look_through_the_children(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_exterior_subblock_map() {
    Diff::new(entry!(
        0x0084_18b0,
        resource_management::exterior_subblock_map(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_maps_find_or_make_their_children(e, 5),
        1 => prepare_cell_maps_find_or_make_their_children(e, 6),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_42c0])
    .goes_by_address(&[0x0084_4590])
    .run()
    .assert_same();
}

#[test]
fn resources_exterior_cell_map() {
    Diff::new(entry!(
        0x0084_1580,
        resource_management::exterior_cell_map(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cell_maps_find_or_make_their_children(e, 3))
    .run()
    .assert_same();
}

#[test]
fn resources_play_stranger_cue() {
    Diff::new(entry!(
        0x0082_ee10,
        resource_management::play_stranger_cue()
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mysterious_stranger_two_plays_the_second_sound(e))
    .goes_by_address(&[0x00ad_8830])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_world_spaces_map_add_cell_form_ov2() {
    Diff::new(entry!(
        0x0084_20a0,
        resource_management::bgs_reconstruct_world_spaces_map_add_cell_form_ov2(
            Ptr, u32, u32, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_world_spaces_and_file_maps_add_cell_forms(e, 1))
    .goes_by_address(&[0x0054_4280, 0x0054_42c0])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_file_map_add_cell_form_ov2() {
    Diff::new(entry!(
        0x0084_2730,
        resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form_ov2(
            Ptr, u32, u32, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_world_spaces_and_file_maps_add_cell_forms(e, 4))
    .goes_by_address(&[0x0054_4280, 0x0054_42c0])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_form_entry_at() {
    Diff::new(entry!(0x0084_3330, resource_management::form_entry_at(Ptr, u32) -> u32))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_array_helpers(e, 3),
            1 => prepare_array_helpers(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_destroy_forms_in_file() {
    Diff::new(entry!(
        0x0084_21f0,
        resource_management::destroy_forms_in_file(Ptr)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_destructors_store_their_vtables_and_run_their_bases(e))
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_movie_player_create() {
    Diff::new(entry!(
        0x0086_6ff0,
        resource_management::bgs_movie_player_create()
    ))
    .goes_by_address(&[PLAYER_CONSTRUCTOR])
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_makes_the_player_inside_the_scope_variant_0(e),
        1 => prepare_create_makes_the_player_inside_the_scope_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_world_spaces_map_add_cell_form() {
    Diff::new(entry!(
        0x0084_1fc0,
        resource_management::bgs_reconstruct_world_spaces_map_add_cell_form(
            Ptr, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_world_spaces_and_file_maps_add_cell_forms(e, 0))
    .goes_by_address(&[0x0054_41b0, 0x0054_4210])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_construct_scrap_array() {
    Diff::new(
        entry!(0x0084_4f00, resource_management::construct_scrap_array(Ptr, u32, u32, u32) -> Ptr),
    )
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_array_helpers(e, 0))
    .run()
    .assert_same();
}

#[test]
fn resources_sound_loop_points() {
    Diff::new(entry!(0x0082_d740, resource_management::sound_loop_points(u32, Ptr, Ptr) -> bool))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_loop_points_are_reported_when_either_is_set(e, 0),
            1 => prepare_loop_points_are_reported_when_either_is_set(e, 1),
            2 => prepare_loop_points_are_reported_when_either_is_set(e, 2),
            3 => prepare_loop_points_are_reported_when_either_is_set(e, 3),
            4 => prepare_loop_points_are_reported_when_either_is_set(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_fallout_audio_mysterious_stranger_appears() {
    Diff::new(entry!(
        0x0082_ed80,
        resource_management::fallout_audio_mysterious_stranger_appears()
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mysterious_stranger_plays_one_and_precaches_two(e))
    .goes_by_address(&[0x00ad_8830])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_cell_blocks_map_add_cell_form_ov2() {
    Diff::new(entry!(
        0x0084_1ca0,
        resource_management::bgs_reconstruct_cell_blocks_map_add_cell_form_ov2(
            Ptr, u32, u32, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(e, 4),
        1 => prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(e, 5),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_4280, 0x0054_42c0])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_cell_blocks_map_add_cell_form() {
    Diff::new(entry!(
        0x0084_1b20,
        resource_management::bgs_reconstruct_cell_blocks_map_add_cell_form(Ptr, u32, u32, u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(e, 0),
        1 => prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(e, 1),
        2 => prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(e, 2),
        3 => prepare_cell_blocks_maps_add_persistent_forms_to_their_own_map(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_41b0, 0x0054_4210])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_all_files_map_add_form() {
    Diff::new(entry!(
        0x0084_3630,
        resource_management::bgs_reconstruct_forms_in_all_files_map_add_form(Ptr, u32, u32)
    ))
    .goes_by_address(&[0x0044_0e30])
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_form_adds_to_a_new_file_map(e),
        1 => prepare_add_form_uses_the_known_map_or_warns_without_a_file(e, 0),
        2 => prepare_add_form_uses_the_known_map_or_warns_without_a_file(e, 1),
        3 => prepare_add_form_uses_the_known_map_or_warns_without_a_file(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0084_4590])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_file_map_add_cell_form() {
    Diff::new(entry!(
        0x0084_2600,
        resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form(
            Ptr, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_spaces_and_file_maps_add_cell_forms(e, 2),
        1 => prepare_world_spaces_and_file_maps_add_cell_forms(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_41b0, 0x0054_4210])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_int_seen_data_load_game_ov2() {
    Diff::new(entry!(
        0x0087_a570,
        resource_management::int_seen_data_load_game_ov2(Ptr<IntSeenData>, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_int_load_game_ov2_builds_the_chain(e))
    .run()
    .assert_same();
}

#[test]
fn resources_set_audio_space() {
    Diff::new(entry!(
        0x0082_eae0,
        resource_management::set_audio_space(u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_setting_the_current_space_fades_the_ambient_loop_out(e),
        1 => prepare_setting_the_same_space_does_nothing_and_null_skips_the_environment(e, 0),
        2 => prepare_setting_the_same_space_does_nothing_and_null_skips_the_environment(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ad_8da0])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_movie_player_mute_audio() {
    Diff::new(entry!(
        0x0086_71a0,
        resource_management::bgs_movie_player_mute_audio(Ptr)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mute_audio_mutes_once_and_remembers_it(e, 0),
        1 => prepare_mute_audio_mutes_once_and_remembers_it(e, 1),
        2 => prepare_mute_audio_mutes_once_and_remembers_it(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_fallout_audio_clear_acoustic_space() {
    Diff::new(entry!(
        0x0082_eb70,
        resource_management::fallout_audio_clear_acoustic_space(u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_acoustic_space_obeys_the_lock_and_the_match(e, 0),
        1 => prepare_clear_acoustic_space_obeys_the_lock_and_the_match(e, 1),
        2 => prepare_clear_acoustic_space_obeys_the_lock_and_the_match(e, 2),
        3 => prepare_clear_acoustic_space_obeys_the_lock_and_the_match(e, 3),
        4 => prepare_clear_acoustic_space_obeys_the_lock_and_the_match(e, 4),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ad_8da0])
    .run()
    .assert_same();
}

#[test]
fn resources_int_seen_data_save_game_ov2() {
    Diff::new(entry!(
        0x0087_a4e0,
        resource_management::int_seen_data_save_game_ov2(Ptr<IntSeenData>, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_int_seen_data_save_game_saves_every_section(e))
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_all_files_map_add_reference_ov2() {
    Diff::new(entry!(
        0x0084_38b0,
        resource_management::bgs_reconstruct_forms_in_all_files_map_add_reference_ov2(
            Ptr, u32, u32, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_reference_ov2_and_the_file_of_a_form_id(e, 0),
        1 => prepare_add_reference_ov2_and_the_file_of_a_form_id(e, 1),
        2 => prepare_add_reference_ov2_and_the_file_of_a_form_id(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_4280, 0x0054_42c0])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_interior_cell_map() {
    Diff::new(entry!(
        0x0084_1460,
        resource_management::interior_cell_map(Ptr, u32, u32, u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_maps_find_or_make_their_children(e, 0),
        1 => prepare_cell_maps_find_or_make_their_children(e, 1),
        2 => prepare_cell_maps_find_or_make_their_children(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_delete_file_maps() {
    Diff::new(entry!(
        0x0084_35a0,
        resource_management::delete_file_maps(Ptr)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_deleting_the_file_maps_and_the_destructor(e))
    .goes_by_address(&[0x0043_8af0])
    .run()
    .assert_same();
}

#[test]
fn resources_stream_length() {
    Diff::new(entry!(0x0082_f570, resource_management::stream_length(Ptr, Ptr) -> u64))
        .family(&engine_typed::main_unit::MAIN)
        .goes_by_address(RESOURCES_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_length_asks_the_stream(e, 0),
            1 => prepare_length_asks_the_stream(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn resources_int_seen_data_save_game() {
    Diff::new(entry!(
        0x0087_a330,
        resource_management::int_seen_data_save_game(Ptr<IntSeenData>, u8)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_int_save_game_writes_the_count_once(e))
    .run()
    .assert_same();
}

#[test]
fn resources_in_hearing_range() {
    Diff::new(
        entry!(0x0082_eca0, resource_management::in_hearing_range(u32, f32, f32, f32, f32) -> bool),
    )
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_in_hearing_range_compares_each_axis_to_the_reach(e, 0),
        1 => prepare_in_hearing_range_compares_each_axis_to_the_reach(e, 1),
        2 => prepare_in_hearing_range_compares_each_axis_to_the_reach(e, 2),
        3 => prepare_in_hearing_range_compares_each_axis_to_the_reach(e, 3),
        4 => prepare_in_hearing_range_compares_each_axis_to_the_reach(e, 4),
        5 => prepare_in_hearing_range_compares_each_axis_to_the_reach(e, 5),
        6 => prepare_in_hearing_range_needs_an_object_and_a_listener(e, 0),
        7 => prepare_in_hearing_range_needs_an_object_and_a_listener(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_int_seen_data_load_game() {
    Diff::new(entry!(
        0x0087_a3e0,
        resource_management::int_seen_data_load_game(Ptr<IntSeenData>, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_int_load_game_reads_the_count_and_chains_sections(e))
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_all_files_map_add_reference() {
    Diff::new(entry!(
        0x0084_3750,
        resource_management::bgs_reconstruct_forms_in_all_files_map_add_reference(
            Ptr, u32, u32, u32
        )
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_reference_finds_the_file_by_the_form_or_its_world(e, 0),
        1 => prepare_add_reference_finds_the_file_by_the_form_or_its_world(e, 1),
        2 => prepare_add_reference_warns_without_a_file(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_41b0, 0x0054_4210])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_resize_form_array() {
    Diff::new(entry!(
        0x0084_4ae0,
        resource_management::resize_form_array(Ptr, u32, u8)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_array_set_size(e, 0),
        1 => prepare_array_set_size(e, 1),
        2 => prepare_array_set_size(e, 2),
        3 => prepare_array_set_size(e, 3),
        4 => prepare_array_set_size(e, 4),
        5 => prepare_array_set_size(e, 5),
        6 => prepare_array_set_size(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_read_stream_bytes() {
    Diff::new(
        entry!(0x0082_f3c0, resource_management::read_stream_bytes(Ptr, u32, u32, u32, Ptr) -> u32),
    )
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_read_moves_the_position_up_to_the_length(e, 0),
        1 => prepare_read_moves_the_position_up_to_the_length(e, 1),
        2 => prepare_read_moves_the_position_up_to_the_length(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn resources_fallout_audio_resolve_sound_name() {
    Diff::new(entry!(0x0082_d280, resource_management::fallout_audio_resolve_sound_name(u32, u32, Ptr, Ptr) -> bool))
       .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_resolve_sound_name_null_name_is_false(e),
1=>prepare_resolve_sound_name_merges_the_sound_flags(e),
2=>prepare_resolve_sound_name_defaults_to_the_second_flag_bit(e, 0),
3=>prepare_resolve_sound_name_defaults_to_the_second_flag_bit(e, 1),
4=>prepare_resolve_sound_name_without_a_buffer_fails(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn resources_reconstruct_all_files() {
    Diff::new(entry!(
        0x0084_39e0,
        resource_management::reconstruct_all_files(Ptr)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_reconstruct_every_file(e))
    .run()
    .assert_same();
}

#[test]
fn resources_fallout_audio_apply_settings_from_master_file() {
    Diff::new(entry!(
        0x0082_d400,
        resource_management::fallout_audio_apply_settings_from_master_file(
            Ptr,
            Ptr<TESSound>,
            Ptr,
        ) -> u32
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_apply_settings_copies_every_value_to_the_handle(e),
        1 => prepare_apply_settings_defaults_the_distances_and_skips_optional_parts(e),
        2 => prepare_apply_settings_time_bytes_need_only_one_nonzero(e),
        3 => prepare_apply_settings_null_sound_returns_zero(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x00ad_89b0,
        0x00ad_8e20,
        0x00ad_8be0,
        0x00ad_8c20,
        0x00ad_8c70,
        0x00ad_9030,
        0x00ad_8ad0,
    ])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_file_map_add_form() {
    Diff::new(entry!(
        0x0084_2310,
        resource_management::bgs_reconstruct_forms_in_file_map_add_form(Ptr, u32, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .translation_calls_plainly(&[0x0084_1250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_file_map_add_form_places_each_kind(e, 0),
        1 => prepare_file_map_add_form_places_each_kind(e, 1),
        2 => prepare_file_map_add_form_places_each_kind(e, 2),
        3 => prepare_file_map_add_form_places_each_kind(e, 3),
        4 => prepare_file_map_add_form_places_each_kind(e, 4),
        5 => prepare_file_map_add_form_places_each_kind(e, 5),
        6 => prepare_file_map_add_form_places_each_kind(e, 6),
        7 => prepare_file_map_add_form_places_each_kind(e, 7),
        8 => prepare_file_map_add_form_places_each_kind(e, 8),
        9 => prepare_file_map_add_form_places_each_kind(e, 9),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x0054_41b0,
        0x0054_4210,
        0x0054_4280,
        0x0054_42c0,
        0x0057_5d70,
    ])
    .goes_by_address(&[0x0084_4590, 0x0084_4690])
    .run()
    .assert_same();
}

#[test]
fn resources_finish_form_entry() {
    Diff::new(entry!(
        0x0084_3c90,
        resource_management::finish_form_entry(Ptr, u32)
    ))
    .goes_by_address(&[0x0057_5d70])
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_finishing_an_entry(e, 0),
        1 => prepare_finishing_an_entry(e, 1),
        2 => prepare_finishing_an_entry(e, 2),
        3 => prepare_finishing_an_entry(e, 3),
        4 => prepare_finishing_an_entry(e, 4),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005f_9e00])
    .goes_by_address(&[0x0056_7490])
    .run()
    .assert_same();
}

#[test]
fn resources_fallout_audio_update_region_sounds() {
    Diff::new(entry!(
        0x0082_d7c0,
        resource_management::fallout_audio_update_region_sounds()
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
        48, 49, 50, 51, 52, 53, 54,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_stops_after_the_footsteps_when_region_updates_are_disabled(e),
        1 => prepare_update_precaches_the_no_activation_sound_once(e, 0),
        2 => prepare_update_precaches_the_no_activation_sound_once(e, 1),
        3 => prepare_update_takes_the_acoustic_space_of_the_cell(e),
        4 => prepare_update_clears_the_space_without_a_cell(e),
        5 => prepare_update_keeps_the_space_while_the_player_is_in_a_transition(e),
        6 => prepare_update_switches_to_the_flagged_space_of_the_cell_at_once(e),
        7 => prepare_update_applies_or_drops_a_pending_space_change(e, 0),
        8 => prepare_update_applies_or_drops_a_pending_space_change(e, 1),
        9 => prepare_update_starts_and_stops_the_underwater_loop(e, 0),
        10 => prepare_update_starts_and_stops_the_underwater_loop(e, 1),
        11 => prepare_update_starts_and_stops_the_underwater_loop(e, 2),
        12 => prepare_update_hands_the_game_hour_to_the_audio_and_stores_the_time(e),
        13 => prepare_update_without_a_sky_uses_hour_zero(e),
        14 => prepare_update_skips_the_tes_hook_when_the_top_menu_matches(e),
        15 => prepare_quick_update_drains_the_map_when_the_list_is_empty(e),
        16 => prepare_quick_update_leaves_the_map_when_the_list_has_sounds(e),
        17 => prepare_full_update_starts_a_looping_region_sound_and_tracks_it(e),
        18 => prepare_full_update_fades_out_a_playing_loop_that_the_weather_rules_out(e),
        19 => prepare_full_update_restarts_a_stopped_loop_that_is_allowed_again(e),
        20 => prepare_full_update_without_a_weather_mask_ignores_the_entry_flags(e),
        21 => prepare_full_update_honors_the_time_window_of_a_sound(e, 0),
        22 => prepare_full_update_honors_the_time_window_of_a_sound(e, 1),
        23 => prepare_full_update_honors_the_time_window_of_a_sound(e, 2),
        24 => prepare_full_update_honors_a_window_that_wraps_past_midnight(e, 0),
        25 => prepare_full_update_honors_a_window_that_wraps_past_midnight(e, 1),
        26 => prepare_full_update_honors_a_window_that_wraps_past_midnight(e, 2),
        27 => prepare_full_update_ignores_a_window_narrower_than_a_step(e),
        28 => prepare_full_update_plays_a_one_shot_around_the_listener_on_a_good_roll(e),
        29 => prepare_full_update_one_shot_uses_the_player_when_there_is_no_listener(e),
        30 => prepare_full_update_one_shot_needs_the_roll(e),
        31 => prepare_full_update_removes_a_tracked_sound_that_left_the_list(e),
        32 => prepare_full_update_does_not_rewind_the_list_between_tracked_sounds(e),
        33 => prepare_full_update_keeps_everything_after_the_first_match(e),
        34 => prepare_ambient_loop_of_a_flagged_space_plays_the_first_sound(e, 0),
        35 => prepare_ambient_loop_of_a_flagged_space_plays_the_first_sound(e, 1),
        36 => prepare_ambient_loop_of_a_flagged_space_is_replaced_when_a_change_is_pending(e),
        37 => prepare_ambient_loop_of_a_flagged_space_fades_a_playing_invalid_loop_by_half(e),
        38 => prepare_ambient_loop_picks_the_sound_by_the_hour(e, 0),
        39 => prepare_ambient_loop_picks_the_sound_by_the_hour(e, 1),
        40 => prepare_ambient_loop_picks_the_sound_by_the_hour(e, 2),
        41 => prepare_ambient_loop_picks_the_sound_by_the_hour(e, 3),
        42 => prepare_ambient_loop_picks_the_sound_by_the_hour(e, 4),
        43 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 0),
        44 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 1),
        45 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 2),
        46 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 3),
        47 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 4),
        48 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 5),
        49 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 6),
        50 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 7),
        51 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 8),
        52 => prepare_ambient_loop_changes_when_the_hour_passes_the_current_slot(e, 9),
        53 => prepare_ambient_loop_is_faded_out_without_a_player(e),
        54 => prepare_region_sounds_come_from_the_current_spaces_region_data(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x00ad_8930,
        0x00ad_8da0,
        0x00ad_8830,
        0x00ad_8d60,
        0x00ad_8ce0,
        0x00ad_9030,
    ])
    .goes_by_address(&[0x004d_ff00])
    .goes_by_address(&[0x0083_9ab0, 0x0083_9d30])
    .run()
    .assert_same();
}

#[test]
fn resources_bgs_reconstruct_forms_in_file_map_reconstruct_forms() {
    Diff::new(entry!(
        0x0084_27f0,
        resource_management::bgs_reconstruct_forms_in_file_map_reconstruct_forms(Ptr, u32, u32)
    ))
    .family(&engine_typed::main_unit::MAIN)
    .goes_by_address(RESOURCES_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_reconstruct_forms_walks_an_interior_cell(e, 0),
        1 => prepare_reconstruct_forms_walks_an_interior_cell(e, 1),
        2 => prepare_reconstruct_forms_stores_and_follows_group_offsets(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0046_7bd0, 0x0047_23a0, 0x0047_2150, 0x0084_43f0])
    .run()
    .assert_same();
}
