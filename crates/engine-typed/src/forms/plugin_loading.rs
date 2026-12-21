//! Form records, plugin files and data handler operations.
use super::actor_base_data::{node_item as handler_list_item, node_next as list_next};
use super::component_members::item_slot as list_item_slot;
use super::components::component_delete as delete;
use super::record_streams::component_scope_leave as scope_leave;
use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, BSStringT, NiTArray};
use engine_core::x87::x87_step;
use FormExtra as Extra;
use FormListing as Listing;
layout! {

    #[allow(clippy::upper_case_acronyms)]
    pub struct Form: 0x18 {

        0x00 form: u32,

        0x04 length: u32,

        0x08 flags: u32,

        0x0C iFormID: u32,

        0x10 iVersionControl: u32,

        0x14 sFormVersion: u16,

        0x16 sVCVersion: u16,
    }


    pub struct FileHeader: 0x0C {

        0x00 fVersion: f32,

        0x04 iFormCount: u32,

        0x08 iNextFormID: u32,
    }



    pub struct FormGroup: 0x1C {

        0x00 GroupData: Inline<Form>,


        0x18 iGroupOffset: u32,
    }


    pub struct PathBuffer: 0x104 {}


    pub struct Win32FindData: 0x140 {

        0x1C nFileSizeHigh: u32,

        0x20 nFileSizeLow: u32,
    }



    pub struct TESFile: 0x42C {

        0x000 m_lastError: u32,

        0x004 pThreadSafeParent: Ptr,

        0x008 pThreadSafeFileMap: Ptr,

        0x00C m_pLockedFile: Ptr,

        0x010 m_pFile: Ptr,

        0x020 m_Filename: Inline<PathBuffer>,

        0x124 m_Path: Inline<PathBuffer>,

        0x228 m_pBuffer: Ptr,

        0x22C m_uiBufferAllocSize: u32,

        0x230 m_firstCellOffset: u32,

        0x234 m_currCellOffset: u32,

        0x238 m_pCurrCell: Ptr,

        0x23C m_currRefOffset: u32,

        0x240 m_currentform: Inline<Form>,

        0x258 m_currentchunkID: u32,

        0x25C m_actualChunkSize: u32,

        0x260 m_filesize: u32,

        0x264 m_fileoffset: u32,

        0x268 m_formoffset: u32,

        0x26C m_chunkoffset: u32,

        0x270 m_saveform: Inline<Form>,

        0x288 m_saveformoffset: u32,

        0x28C m_savechunkoffset: u32,

        0x290 m_grouplist: Inline<BSSimpleList>,

        0x298 bHasGroups: bool,

        0x299 bMustEndianConvert: bool,

        0x29A bCloseFileOverride: bool,

        0x29C m_FileInfo: Inline<Win32FindData>,

        0x3DC fileHeaderInfo: Inline<FileHeader>,

        0x3E8 m_Flags: u32,

        0x3EC listMasters: Inline<BSSimpleList>,

        0x3F4 listMastersData: Inline<BSSimpleList>,

        0x3FC iMasterCount: u32,


        0x400 m_pMasterPtrs: Ptr,

        0x404 DeletedFormTime: u64,

        0x40C cCompileIndex: u8,

        0x410 cCreatedBy: Inline<BSStringT>,

        0x418 cSummary: Inline<BSStringT>,

        0x420 pDecompressedFormBuffer: Ptr,

        0x424 iDecompressedFormBufferSize: u32,

        0x428 bCached: bool,

        0x429 bCaching: bool,

        0x42A bDLC: bool,
    }
}
layout! {


    pub struct TESDataHandler: 0x63C {

        0x000 cDLCFlags: u8,

        0x004 pObjectList: Ptr,

        0x008 listPackages: Inline<BSSimpleList>,

        0x010 listWorldSpaces: Inline<BSSimpleList>,

        0x018 listClimates: Inline<BSSimpleList>,

        0x020 listImageSpaces: Inline<BSSimpleList>,

        0x028 listImageSpaceModifiers: Inline<BSSimpleList>,

        0x030 listWeather: Inline<BSSimpleList>,

        0x038 listEnchantmentItems: Inline<BSSimpleList>,

        0x040 listSpellItems: Inline<BSSimpleList>,

        0x048 listHeadParts: Inline<BSSimpleList>,

        0x050 listHair: Inline<BSSimpleList>,

        0x058 listEyes: Inline<BSSimpleList>,

        0x060 listRaces: Inline<BSSimpleList>,

        0x068 listZones: Inline<BSSimpleList>,

        0x070 listLandTexts: Inline<BSSimpleList>,

        0x078 listCameraShots: Inline<BSSimpleList>,

        0x080 listClasses: Inline<BSSimpleList>,

        0x088 listFactions: Inline<BSSimpleList>,

        0x090 listReputations: Inline<BSSimpleList>,

        0x098 listChallenges: Inline<BSSimpleList>,

        0x0A0 listRecipes: Inline<BSSimpleList>,

        0x0A8 listRecipeCategories: Inline<BSSimpleList>,

        0x0B0 listAmmoEffects: Inline<BSSimpleList>,

        0x0B8 listCasinos: Inline<BSSimpleList>,

        0x0C0 listCaravanDecks: Inline<BSSimpleList>,

        0x0C8 listScripts: Inline<BSSimpleList>,

        0x0D0 listSounds: Inline<BSSimpleList>,

        0x0D8 listAcousticSpaces: Inline<BSSimpleList>,

        0x0E0 listRagdolls: Inline<BSSimpleList>,

        0x0E8 listGlobals: Inline<BSSimpleList>,

        0x0F0 listVoiceTypes: Inline<BSSimpleList>,

        0x0F8 listImpactData: Inline<BSSimpleList>,

        0x100 listImpactDataSet: Inline<BSSimpleList>,

        0x108 listTopics: Inline<BSSimpleList>,

        0x110 listTopicInfos: Inline<BSSimpleList>,

        0x118 listQuests: Inline<BSSimpleList>,

        0x120 listCombatStyles: Inline<BSSimpleList>,

        0x128 listLoadScreens: Inline<BSSimpleList>,

        0x130 listWater: Inline<BSSimpleList>,

        0x138 listEffectShaders: Inline<BSSimpleList>,

        0x140 listProjectiles: Inline<BSSimpleList>,

        0x148 listExplosions: Inline<BSSimpleList>,

        0x150 listRadiation: Inline<BSSimpleList>,

        0x158 listDehydration: Inline<BSSimpleList>,

        0x160 listHunger: Inline<BSSimpleList>,

        0x168 listSleepDeprevation: Inline<BSSimpleList>,

        0x170 listDebris: Inline<BSSimpleList>,

        0x178 listPerks: Inline<BSSimpleList>,

        0x180 listPartData: Inline<BSSimpleList>,

        0x188 listNotes: Inline<BSSimpleList>,

        0x190 listListForms: Inline<BSSimpleList>,

        0x198 listMenuIcons: Inline<BSSimpleList>,

        0x1A0 animObjects: Inline<BSSimpleList>,

        0x1A8 listMessages: Inline<BSSimpleList>,

        0x1B0 listLightingTemplates: Inline<BSSimpleList>,

        0x1B8 listMusicTypes: Inline<BSSimpleList>,

        0x1C0 listLoadScreenTypes: Inline<BSSimpleList>,

        0x1C8 listMediaSets: Inline<BSSimpleList>,

        0x1D0 listMediaLocationControllers: Inline<BSSimpleList>,

        0x1D8 pRegionList: Ptr,

        0x1DC arrayInteriorCells: Inline<NiTArray>,

        0x1EC arrayAddonNodes: Inline<NiTArray>,

        0x1FC listBadForms: Inline<()>,

        0x208 iNextID: u32,

        0x20C pActiveFile: Ptr,

        0x210 listFiles: Inline<BSSimpleList>,

        0x218 iNumCompile: u32,

        0x21C pFileIndex: Inline<()>,

        0x618 bMasterSave: bool,

        0x619 bSaveLoadGame: bool,

        0x61A bSaveLoad: bool,

        0x61B bAutoSaving: bool,

        0x61C bExportingPlugin: bool,

        0x61D bClearingData: bool,

        0x61E bHasDesiredFiles: bool,

        0x61F bCheckingModels: bool,

        0x620 bLoadingFiles: bool,

        0x621 bDontRemoveIDs: bool,

        0x622 ucGameSettingsLoadState: u8,

        0x624 pRegionDataManager: Ptr,

        0x628 pBarterContainer: Ptr,

        0x62C pRecipeContainer: Ptr,

        0x630 pSpotterShader: Ptr,

        0x634 pItemDetectedShader: Ptr,

        0x638 pCateyeMobileShader: Ptr,
    }
}
#[derive(Clone, Copy)]
struct ModelCheck {
    form: u32,
    kind: u32,

    excluded: bool,

    model: u32,
    bound: u32,
    biped: u32,

    load_all: bool,

    frame: u32,
}
#[derive(Clone, Copy)]
enum FormExtra {
    None,

    SoundFile(u32, u32),

    Model(u32, u32),

    ModelIfEmpty(u32, u32),

    WeaponByteZero,
}
#[derive(Clone, Copy)]
enum FormListing {
    ObjectList,

    List(u32),
}
#[derive(Clone, Copy)]
struct DefaultForm {
    id: u32,
    descriptor: u32,
    global: u32,
    size: u32,
    constructor: u32,
    editor_id: u32,
    extra: FormExtra,
    listing: FormListing,
}
struct GlobalValueForm {
    id: u32,

    site: u32,
    editor_id: u32,
    value: GameValue,
    global: u32,
}
#[derive(Clone, Copy)]
enum GameValue {
    Memory(u32),

    One,

    Zero,
}
const ACTOR_TYPE_DESCRIPTOR: u32 = 0x0118_46d4;
const ACTOR_VTABLE_SLOT_290: u32 = 0x290;
const ACTOR_VTABLE_SLOT_46C: u32 = 0x46c;
const ALIGNED_FORM_TYPES: [u8; 2] = [0x04, 0x43];
const ALIGNED_NEW: u32 = 0x00aa_13e0;
const ALL_FORMS_MAP: u32 = 0x011c_54c0;
const BAD_FORMS_FLAG: u32 = 0x011c_54b9;
const BAD_FORM_LIST_FIND: u32 = 0x0049_c680;
const PLACED_EXTRA_LIST_BASE_FORM: u32 = 0x011c_a23c;
const BASE_VTABLE_ADDED_TO_CELL: u32 = 0x16c;
const BASE_VTABLE_REMOVED_FROM_CELL: u32 = 0x170;
const BIPED_MODEL_TYPE_DESCRIPTOR: u32 = 0x0118_3978;
const BOUND_OBJECT_GET_BOUND_SIZE: u32 = 0x0050_ebf0;
const BOUND_OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_3108;
const BSFILE_SIZE: u32 = 0x158;
const BUMP_MAP_NAME: u32 = 0x0101_98a0;
const CAMERA_PATH_MANAGER: u32 = 0x011c_a700;
const CAMERA_PATH_MANAGER_CONSTRUCT: u32 = 0x0058_b770;
const CELL_ADD_ERROR_FORMAT: u32 = 0x0101_8a98;
const CELL_SET_BYTE_26: u32 = 0x0045_12a0;
const CELL_TYPE_WORD: u32 = 0x0118_72b4;
const CHARACTER_CONSTRUCT: u32 = 0x008d_1d30;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_ID_HEDR: u32 = 0x5244_4548;
const CHUNK_ID_XXXX: u32 = 0x5858_5858;
const CHUNK_ONAM: u32 = 0x4d41_4e4f;
const CHUNK_XCLC: u32 = 0x434c_4358;
const CLIMATE_CONSTRUCT: u32 = 0x0052_aaa0;
const CLIMATE_LIST_ACCESSOR: u32 = 0x0050_0940;
const CLIMATE_MAKE_DEFAULT: u32 = 0x0052_b0f0;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
const COLLISION_INFO_FILE: u32 = 0x0101_9760;
const COLLISION_INFO_HEADER: u32 = 0x0101_9780;
const COMBAT_STYLE_CONSTRUCT: u32 = 0x0050_5010;
const COMBAT_STYLE_LIST_ACCESSOR: u32 = 0x0046_10b0;
const COMPARE_FILE_TIME: u32 = 0x00fd_f06c;
const CREATE_FILE_A: u32 = 0x00fd_f088;
const CREATE_UNKNOWN_FORM_FORMAT: u32 = 0x0101_8958;
const CREATURE_CONSTRUCT: u32 = 0x008d_43a0;
const DARK_MAP_NAME: u32 = 0x0101_987c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_SINGLETON: u32 = 0x011c_3f2c;
const DEAD_MONEY_NAME: u32 = 0x0101_9a04;
const DECAL_MAP_NAME: u32 = 0x0101_9870;
const DECOMPRESS_LINE: u32 = 0xf8e;
const DEFAULT_BUFFER_SIZE: u32 = 0x0118_6740;
const DEFAULT_FORMS_A: [DefaultForm; 11] = [
    DefaultForm {
        id: 0x1f5,
        descriptor: 0x118620c,
        global: 0x011ca284,
        size: 0xa8,
        constructor: 0x004fabf0,
        editor_id: 0x10195d0,
        extra: Extra::SoundFile(0x30, 0x10195c0),
        listing: Listing::List(0x00460ff0),
    },
    DefaultForm {
        id: 0x1f6,
        descriptor: 0x1183998,
        global: 0x011ca288,
        size: 0x388,
        constructor: 0x0051d770,
        editor_id: 0x10195b0,
        extra: Extra::SoundFile(0x30, 0x10195b0),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x1a,
        descriptor: 0x1186388,
        global: 0x011cb600,
        size: 0x34,
        constructor: 0x005fc050,
        editor_id: 0x10195a0,
        extra: Extra::SoundFile(0x18, 0x1019590),
        listing: Listing::List(0x0043c490),
    },
    DefaultForm {
        id: 0x1b,
        descriptor: 0x1186584,
        global: 0x011ca27c,
        size: 0x90,
        constructor: 0x005104f0,
        editor_id: 0x1019580,
        extra: Extra::SoundFile(0x30, 0x1019574),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x22,
        descriptor: 0x1186584,
        global: 0x011ca280,
        size: 0x90,
        constructor: 0x005104f0,
        editor_id: 0x1019564,
        extra: Extra::SoundFile(0x30, 0x1019558),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x2d,
        descriptor: 0x1186318,
        global: 0x011cb298,
        size: 0x24,
        constructor: 0x005effc0,
        editor_id: 0x1019548,
        extra: Extra::None,
        listing: Listing::List(0x004611b0),
    },
    DefaultForm {
        id: 0x2e,
        descriptor: 0x1186318,
        global: 0x011cb29c,
        size: 0x24,
        constructor: 0x005effc0,
        editor_id: 0x1019534,
        extra: Extra::None,
        listing: Listing::List(0x004611b0),
    },
    DefaultForm {
        id: 0x18,
        descriptor: 0x1184118,
        global: 0x011ca53c,
        size: 0x194,
        constructor: 0x0057eba0,
        editor_id: 0x1019524,
        extra: Extra::None,
        listing: Listing::List(0x0045a730),
    },
    DefaultForm {
        id: 0x12,
        descriptor: 0x1186568,
        global: 0x011ca26c,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019518,
        extra: Extra::Model(0x30, 0x1019504),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0xa,
        descriptor: 0x118654c,
        global: 0x011ca268,
        size: 0xac,
        constructor: 0x0051a6a0,
        editor_id: 0x10194f8,
        extra: Extra::None,
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x1,
        descriptor: 0x1186568,
        global: 0x011ca220,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10194ec,
        extra: Extra::Model(0x30, 0x10194d8),
        listing: Listing::ObjectList,
    },
];
const DEFAULT_FORMS_B: [DefaultForm; 17] = [
    DefaultForm {
        id: 0x15,
        descriptor: 0x1186568,
        global: 0x011ca230,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10162c4,
        extra: Extra::Model(0x30, 0x1011584),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x17,
        descriptor: 0x1186568,
        global: 0x011ca234,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10194cc,
        extra: Extra::Model(0x30, 0x1011584),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x1f,
        descriptor: 0x1186568,
        global: 0x011ca238,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10194c0,
        extra: Extra::Model(0x30, 0x1011584),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x20,
        descriptor: 0x1186568,
        global: 0x011ca23c,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10194b0,
        extra: Extra::Model(0x30, 0x1011584),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x21,
        descriptor: 0x1186568,
        global: 0x011ca240,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10194a0,
        extra: Extra::Model(0x30, 0x1011584),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x3b,
        descriptor: 0x1186568,
        global: 0x011ca244,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019498,
        extra: Extra::Model(0x30, 0x101948c),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x34,
        descriptor: 0x1186568,
        global: 0x011ca248,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x101947c,
        extra: Extra::Model(0x30, 0x1019468),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x32,
        descriptor: 0x1186568,
        global: 0x011ca24c,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019454,
        extra: Extra::Model(0x30, 0x101943c),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x10,
        descriptor: 0x1186568,
        global: 0x011ca224,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019430,
        extra: Extra::Model(0x30, 0x1019420),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x23,
        descriptor: 0x1186568,
        global: 0x011ca228,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019414,
        extra: Extra::Model(0x30, 0x1019400),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x24,
        descriptor: 0x1186568,
        global: 0x011ca22c,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10193f0,
        extra: Extra::Model(0x30, 0x1019400),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x2,
        descriptor: 0x1186568,
        global: 0x011ca250,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10193e0,
        extra: Extra::Model(0x30, 0x10193cc),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x3,
        descriptor: 0x1186568,
        global: 0x011ca254,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x10193c0,
        extra: Extra::Model(0x30, 0x10193ac),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x4,
        descriptor: 0x1186530,
        global: 0x011ca258,
        size: 0x90,
        constructor: 0x005173e0,
        editor_id: 0x101939c,
        extra: Extra::Model(0x3c, 0x1019388),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x6,
        descriptor: 0x1186568,
        global: 0x011ca25c,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019378,
        extra: Extra::Model(0x30, 0x1019364),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x5,
        descriptor: 0x1186568,
        global: 0x011ca260,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x1019354,
        extra: Extra::Model(0x30, 0x1019340),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x33,
        descriptor: 0x1186568,
        global: 0x011ca264,
        size: 0x58,
        constructor: 0x0051b140,
        editor_id: 0x101932c,
        extra: Extra::Model(0x30, 0x1019314),
        listing: Listing::ObjectList,
    },
];
const DEFAULT_FORMS_C: [DefaultForm; 3] = [
    DefaultForm {
        id: 0xf,
        descriptor: 0,
        global: 0,
        size: 0xac,
        constructor: 0x0051_a6a0,
        editor_id: 0x0101_92fc,
        extra: Extra::None,
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0xe,
        descriptor: 0,
        global: 0x011c_3f40,
        size: 0x9c,
        constructor: 0x0051_60f0,
        editor_id: 0x0101_92f4,
        extra: Extra::ModelIfEmpty(0x48, 0x0101_92e0),
        listing: Listing::ObjectList,
    },
    DefaultForm {
        id: 0x1f4,
        descriptor: 0,
        global: 0x011c_a278,
        size: 0x388,
        constructor: 0x0051_d770,
        editor_id: 0x0101_92d8,
        extra: Extra::WeaponByteZero,
        listing: Listing::ObjectList,
    },
];
const DEFAULT_FORMS_D: [DefaultForm; 1] = [DefaultForm {
    id: PLAYER_FORM_ID,
    descriptor: NPC_TYPE_DESCRIPTOR_FOR_DEFAULTS,
    global: 0,
    size: 0x20c,
    constructor: 0x0060_1170,
    editor_id: 0x0101_8f54,
    extra: Extra::None,
    listing: Listing::ObjectList,
}];
const DEFAULT_HEADER_VERSION: u32 = 0x0101_9dd4;
const DEFAULT_OBJECT_GLOBALS: [u32; 25] = [
    0x011c_a220,
    0x011c_a230,
    0x011c_a244,
    0x011c_a248,
    0x011c_a224,
    0x011c_a228,
    0x011c_a22c,
    0x011c_a254,
    0x011c_a258,
    0x011c_a25c,
    0x011c_a260,
    0x011c_a250,
    0x011c_b550,
    0x011c_a268,
    0x011c_a26c,
    0x011c_a53c,
    0x011c_b96c,
    0x011c_b600,
    0x011c_a278,
    0x011c_b298,
    0x011c_b29c,
    0x011c_a27c,
    0x011c_a280,
    0x011c_a284,
    0x011c_a288,
];
const DEFAULT_OBJECT_MANAGER_VTABLE_FINISH: u32 = 0x14;
const DETAIL_MAP_NAME: u32 = 0x0101_98ac;
const EDITOR_ID_MAP: u32 = 0x011c_54c8;
const EFFECT_SETTING_TYPE_DESCRIPTOR: u32 = 0x0118_37c4;
const EMPTY_STRING: u32 = 0x0101_1584;
const EXPECTED_HEADER_VERSION: u32 = 0x0101_9de8;
const EXTRA_GET_MERCHANT_CONTAINER: u32 = 0x0042_1400;
const EXTRA_LIST_VTABLE_DELETE: u32 = 0;
const FACTION_FORM_ID: u32 = 0x13;
const FACTION_GLOBAL: u32 = 0x011c_b550;
const FACTION_LIST_ACCESSOR: u32 = 0x0087_1a30;
const FACTION_TYPE_DESCRIPTOR_FOR_DEFAULTS: u32 = 0x0118_4704;
const FALLBACK_HEADER_VERSION: u32 = 0x0101_9de0;
const FILE_FLAGS_SEQUENTIAL_SCAN: u32 = 0x0800_0001;
const FILE_INDEX_BYTES: u32 = 0x3fc;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FIND_DATA_FILE_NAME: u32 = 0x2c;
const FIND_DATA_LAST_WRITE_TIME: u32 = 0x14;
const FIND_DATA_SIZE: u32 = 0x140;
const FIND_DATA_SIZE_HIGH: u32 = 0x1c;
const FIND_DATA_SIZE_LOW: u32 = 0x20;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIND_FIRST_FILE_A: u32 = 0x00fd_f070;
const FIND_NEXT_FILE_A: u32 = 0x00fd_f068;
const FIRST_LIST: u32 = 0x008;
const FLAG_FIND_DATA_CHANGED: u32 = 0x02;
const FORMAT_MESSAGE: u32 = 0x00fd_f090;
const FORMAT_S: u32 = 0x0040_6d00;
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
const FORM_TAG_TABLE: u32 = 0x0118_7008;
const FORM_TYPE_ACTOR_VALUE: u32 = 0x59;
const FORM_TYPE_ARMA: u32 = 0x60;
const FORM_TYPE_ARMO: u32 = 0x18;
const FORM_TYPE_CAMERA_PATH: u32 = 0x5c;
const FORM_TYPE_CELL: u32 = 0x39;
const FORM_TYPE_CREATURE: u32 = 0x2b;
const FORM_TYPE_DEFAULT_OBJECTS: u32 = 0x64;
const FORM_TYPE_DESCRIPTOR: u32 = 0x0118_3028;
const FORM_TYPE_EXPLOSION: u32 = 0x51;
const FORM_TYPE_GMST: u32 = 0x03;
const FORM_TYPE_GRUP: u32 = 0x02;
const FORM_TYPE_IDLE: u32 = 0x48;
const FORM_TYPE_LAND: u32 = 0x42;
const FORM_TYPE_LIGHT: u8 = 0x1e;
const FORM_TYPE_NAME_TABLE: u32 = 0x0118_7004;
const FORM_TYPE_NAVI: u32 = 0x38;
const FORM_TYPE_NAV_MESH: u32 = 0x43;
const FORM_TYPE_NPC: u32 = 0x2a;
const FORM_TYPE_PROJECTILE: u32 = 0x33;
const FORM_TYPE_SKIL: u32 = 0x0f;
const FORM_TYPE_TES4: u32 = 0x01;
const FORM_TYPE_TOFT: u32 = 0x50;
const FORM_TYPE_TOPIC: u32 = 0x45;
const FORM_TYPE_TOPIC_INFO: u32 = 0x46;
const FORM_TYPE_WORLD_SPACE: u32 = 0x41;
const FORM_VTABLE_AFTER_LOAD: u32 = 0x14;
const FORM_VTABLE_BEFORE_LOAD: u32 = 0x18;
const FORM_VTABLE_DELETE: u32 = 0x10;
const FORM_VTABLE_GET_EDITOR_ID: u32 = 0x130;
const FORM_VTABLE_IS_PARTIAL: u32 = 0x118;
const FORM_VTABLE_SET_ALTERED: u32 = 0xc8;
const FORM_VTABLE_SET_EDITOR_ID: u32 = 0x134;
const FORM_VTABLE_SET_FILE_HOOK: u32 = 0x24;
const FORM_VTABLE_SLOT_128: u32 = 0x128;
const FORM_VTABLE_SLOT_130: u32 = 0x130;
const FTOL2: u32 = 0x00ec_62c0;
const FURNITURE_MARKER_COUNT: u32 = 0x28;
const FURNITURE_MARKER_FIRST_ID: u32 = 0x64;
const FURNITURE_MARKER_FIRST_NAME: u32 = 0x0101_92c4;
const FURNITURE_MARKER_NAME_STRIDE: u32 = 0x14;
const GAME_DAY_VALUE: u32 = 0x0101_8f8c;
const GAME_HOUR_VALUE: u32 = 0x0101_8f7c;
const GAME_MONTH_VALUE: u32 = 0x0101_8f98;
const GAME_VALUE_FORMS: [GlobalValueForm; 6] = [
    GlobalValueForm {
        id: 0x35,
        site: 0x0046_ca2b,
        editor_id: 0x0101_8fac,
        value: GameValue::Memory(GAME_YEAR_VALUE),
        global: 0,
    },
    GlobalValueForm {
        id: 0x36,
        site: 0x0046_cb0d,
        editor_id: 0x0101_8f9c,
        value: GameValue::Memory(GAME_MONTH_VALUE),
        global: 0,
    },
    GlobalValueForm {
        id: 0x37,
        site: 0x0046_cbef,
        editor_id: 0x0101_8f90,
        value: GameValue::Memory(GAME_DAY_VALUE),
        global: 0,
    },
    GlobalValueForm {
        id: 0x38,
        site: 0x0046_ccd1,
        editor_id: 0x0101_8f80,
        value: GameValue::Memory(GAME_HOUR_VALUE),
        global: 0,
    },
    GlobalValueForm {
        id: 0x39,
        site: 0x0046_cdaf,
        editor_id: 0x0101_8f6c,
        value: GameValue::One,
        global: 0,
    },
    GlobalValueForm {
        id: 0x3a,
        site: 0x0046_ce91,
        editor_id: 0x0101_8f60,
        value: GameValue::Memory(TIME_SCALE_VALUE),
        global: 0,
    },
];
const GAME_YEAR_VALUE: u32 = 0x0101_8fa8;
const GENERIC_READ: u32 = 0x8000_0000;
const GET_FILE_SIZE: u32 = 0x00fd_f084;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const GET_LIST_FILE: u32 = 0x0046_2f40;
const GLOBAL_FILE_MAP: u32 = 0x011c_40b0;
const GLOBAL_FILE_MAP_USERS: u32 = 0x011c_40b4;
const GLOBAL_FORM_CONSTRUCT: u32 = 0x005a_6320;
const GLOBAL_LIST_ACCESSOR: u32 = 0x0046_1190;
const GLOSS_MAP_NAME: u32 = 0x0101_9888;
const GLOW_MAP_NAME: u32 = 0x0101_9894;
const GROUP_TYPE_WORD: u32 = 0x0118_7020;
const HANDLER_FIND_CLOSE: u32 = 0x00fd_f064;
const HANDLER_INVALID_HANDLE: u32 = 0xffff_ffff;
const HANDLER_OPERATOR_NEW: u32 = 0x0040_1000;
const HANDLER_SPRINTF: u32 = 0x00ec_623a;
const HELP_MESSAGES: [(u32, u32); 28] = [
    (5, 0x0101_8f04),
    (6, 0x0101_8ef0),
    (14, 0x0101_8ed8),
    (15, 0x0101_8ec8),
    (16, 0x0101_8eb8),
    (17, 0x0101_8ea8),
    (19, 0x0101_8e9c),
    (20, 0x0101_8e88),
    (21, 0x0101_8e7c),
    (22, 0x0101_8e6c),
    (23, 0x0101_8e60),
    (24, 0x0101_8e50),
    (25, 0x0101_8e40),
    (26, 0x0101_8e30),
    (27, 0x0101_8e20),
    (28, 0x0101_8e0c),
    (29, 0x0101_8e00),
    (30, 0x0101_8dec),
    (31, 0x0101_8dd4),
    (32, 0x0101_8db8),
    (33, 0x0101_8da0),
    (34, 0x0101_8d94),
    (35, 0x0101_8d88),
    (36, 0x0101_8d7c),
    (37, 0x0101_8d6c),
    (38, 0x0101_8d5c),
    (39, 0x0101_8d4c),
    (40, 0x0101_8d38),
];
const HELP_MESSAGE_FIRST_ID: u32 = 0x168;
const HIGHEST_HEADER_VERSION: u32 = 0x0101_a208;
const HONEST_HEARTS_NAME: u32 = 0x0101_99f4;
const ICON_FILE_MISSING_FORMAT: u32 = 0x0101_9944;
const ICON_MISSING_FORMAT: u32 = 0x0101_9974;
const ICON_TYPE_DESCRIPTOR: u32 = 0x0118_3200;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const IDLE_MANAGER_CONSTRUCT: u32 = 0x005f_faf0;
const IMAGE_SPACE_CONSTRUCT: u32 = 0x0052_b310;
const IMAGE_SPACE_LIST_ACCESSOR: u32 = 0x0089_1170;
const IMAGE_SPACE_MODIFIER_CONSTRUCT: u32 = 0x0052_b8f0;
const IMAGE_SPACE_MODIFIER_LIST_ACCESSOR: u32 = 0x0046_10d0;
const IMAGE_SPACE_MODIFIER_STEP: u32 = 0x0053_30a0;
const INFLATE_INIT: u32 = 0x00b4_3fe0;
const INFLATE_STATE_SIZE: u32 = 7084;
const INVALID_FORMS_MESSAGE: u32 = 0x0101_88b0;
const INVALID_HANDLE: u32 = 0xffff_ffff;
const INVENTORY_CHANGES_CONSTRUCT: u32 = 0x004b_efb0;
const INVENTORY_CHANGES_GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
const IO_MANAGER: u32 = 0x0120_2d98;
const LANDSCAPE_PATH_FORMAT: u32 = 0x0101_990c;
const LAST_LIST: u32 = 0x1d0;
const LIGHT_OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_3938;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_FORM_CONSTRUCT: u32 = 0x0058_f9d0;
const LIST_FORM_LIST_ACCESSOR: u32 = 0x0046_1230;
const LOADING_CELL: u32 = 0x011c_3f30;
const LOADING_FILES_FORMAT: u32 = 0x0101_89a0;
const LOADING_TOPIC: u32 = 0x011c_beb0;
const LOADING_TOPIC_INFO: u32 = 0x011c_3f38;
const LOADING_WORLD_SPACE: u32 = 0x011c_3f34;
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

const MASTER_PATH_FORMAT: u32 = 0x0101_9f08;
const MENU_ICON_MISSING_FORMAT: u32 = 0x0101_98b8;
const MENU_STEP_86FF70: u32 = 0x0086_ff70;
const MESSAGE_CHUNK_FIRST_READ_FAILED: u32 = 0x0101_a130;
const MESSAGE_CHUNK_SECOND_READ_FAILED: u32 = 0x0101_a078;
const MESSAGE_CHUNK_TOO_BIG: u32 = 0x0101_a0c0;
const MESSAGE_CLOSE_FAILED: u32 = 0x0101_9d7c;
const MESSAGE_COMPRESSED_READ_FAILED: u32 = 0x0101_a2a4;
const MESSAGE_CREATE_GROUP_FAILED: u32 = 0x0101_a198;
const MESSAGE_DELETE_FAILED: u32 = 0x0101_9e68;
const MESSAGE_FORM_CONSTRUCT: u32 = 0x0059_0530;
const MESSAGE_FORM_LIST_ACCESSOR: u32 = 0x0046_1250;
const MESSAGE_INFLATE_FAILED: u32 = 0x0101_a240;
const MESSAGE_INFLATE_INIT_FAILED: u32 = 0x0101_a268;
const MESSAGE_INFLATE_NOT_TERMINATED: u32 = 0x0101_a210;
const MESSAGE_MISSING_MASTER: u32 = 0x0101_9f0c;
const MESSAGE_NEXT_FORM_BAD_FORM: u32 = 0x0101_9f30;
const MESSAGE_NEXT_FORM_SEEK_FAILED: u32 = 0x0101_9f84;
const MESSAGE_NOT_VALID_TES_FILE: u32 = 0x0101_9da4;
const MESSAGE_OUTPUT: u32 = 0x00c3_c220;
const MESSAGE_RENAME_FAILED: u32 = 0x0101_9df0;
const MESSAGE_SET_OFFSET_CHUNK_COMPRESSED: u32 = 0x0101_a040;
const MESSAGE_SET_OFFSET_CHUNK_SEEK_FAILED: u32 = 0x0101_a000;
const MESSAGE_SET_OFFSET_SEEK_FAILED: u32 = 0x0101_9fc0;
const MESSAGE_VERSION_TOO_HIGH: u32 = 0x0101_a1d4;
const MESSAGE_WRITE_ERROR: u32 = 0x0101_a174;
const MOBILE_OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_4920;
const MODEL_COLLISION_FORMAT: u32 = 0x0101_9658;
const MODEL_FRAME_ACTOR_FLAGS: u32 = 0x624;
const MODEL_FRAME_CONVEX_VERTICES: u32 = 0x61c;
const MODEL_FRAME_DIRECTORY: u32 = 0x204;
const MODEL_FRAME_DRIVE: u32 = 0x000;
const MODEL_FRAME_EXTENSION: u32 = 0x30c;
const MODEL_FRAME_MESSAGE: u32 = 0x514;
const MODEL_FRAME_NAME: u32 = 0x004;
const MODEL_FRAME_PATH: u32 = 0x40c;
const MODEL_FRAME_SIZE: u32 = 0x630;
const MODEL_FRAME_TRIANGLE_COLLECTIONS: u32 = 0x620;
const MODEL_INVALID_TYPE_FORMAT: u32 = 0x0101_9604;
const MODEL_KIND_COUNT: u32 = 0x57;
const MODEL_KIND_NAMES: u32 = 0x0118_a2d8;
const MODEL_KIND_TREE: u32 = 10;
const MODEL_KIND_TYPES: u32 = 0x0118_a598;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADING_FORMAT: u32 = 0x0101_96bc;
const MODEL_MESHES_FORMAT: u32 = 0x0101_9710;
const MODEL_NOT_FOUND_FORMAT: u32 = 0x0101_96e0;
const MODEL_NOT_SELECTED_FORMAT: u32 = 0x0101_9628;
const MODEL_PREFIX_FEMALE_BIPED: u32 = 0x0101_9728;
const MODEL_PREFIX_FEMALE_WORLD: u32 = 0x0101_9744;
const MODEL_PREFIX_MALE_BIPED: u32 = 0x0101_9738;
const MODEL_PREFIX_MALE_WORLD: u32 = 0x0101_9754;
const MODEL_TREES_FORMAT: u32 = 0x0101_971c;
const MODEL_TYPE_DESCRIPTOR: u32 = 0x0118_31e8;
const MODEL_WARNINGS_FORMAT: u32 = 0x0101_9680;
const MODEL_X_PREFIX_FORMAT: u32 = 0x0101_970c;
const NAM_PATH_FORMAT: u32 = 0x0101_8810;
const NO_PREFIX: u32 = 0x0101_1584;
const NPC_TYPE_DESCRIPTOR_FOR_DEFAULTS: u32 = 0x0118_3a1c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;
const MODEL_CHECK_MENU: u32 = 0x011d_ea0c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const OBJECT_LIST_CONSTRUCT: u32 = 0x0051_00d0;
const OBJECT_TYPE_DESCRIPTOR: u32 = 0x0118_3128;
const OLD_FILE_VERSION_LIMIT: u32 = 0x0101_8a90;
const OLD_WORLD_BLUES_NAME: u32 = 0x0101_99e4;
const OPEN_EXISTING: u32 = 3;
const PARTIAL_FORM_CLEARED_MESSAGE: u32 = 0x0101_8af8;
const PARTIAL_FORM_FORMAT: u32 = 0x0101_8b50;
const PATH_BUFFER_SIZE: u32 = 0x104;
const PATTERN_ESM: u32 = 0x0101_8824;
const PATTERN_ESP: u32 = 0x0101_881c;
const PERCENT_SCALE: u32 = 0x0101_7a40;
const PERSISTENT_PREFIX: u32 = 0x0101_8aec;
const PERSISTENT_REFERENCE_FORMAT: u32 = 0x0101_8a18;
const PLACE_EXPLOSION: u32 = 0x0046_a190;
const PLACE_PROJECTILE: u32 = 0x0046_a080;
const PLAYER_FORM_ID: u32 = 7;
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const PLAYER_VTABLE_REMOVE_ITEM: u32 = 0x3d0;
const PLAY_CREDITS_GLOBAL: u32 = 0x011c_3f3c;
const RAW_IMAGE_DATA_FORMAT: u32 = 0x0101_9998;
const RAW_IMAGE_DATA_TAG: &[u8; 14] = b"NiRawImageData";
const READ_FILE: u32 = 0x00fd_f080;
const RECORD_FLAG_DELETED: u32 = 0x20;
const RECORD_FLAG_PARTIAL: u32 = 0x4000;
const FIRST_HEADER_TAG: u32 = 0x0118_7014;
const GROUP_HEADER_TAG: u32 = 0x0118_7020;
const OTHER_HEADER_ONLY_TAG: u32 = 0x0118_73c8;
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
const REFERENCE_CREATE: u32 = 0x0056_4480;
const REFERENCE_FORM_TYPES: [u32; 8] = [0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x69];
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
const REFERENCE_SET_BASE_TYPE: u32 = 0x004f_15a0;
const REFERENCE_SET_LOCATION: u32 = 0x0057_5830;
const REFERENCE_TYPE_DESCRIPTOR: u32 = 0x0118_41cc;
const REFERENCE_VTABLE_GET_POSITION: u32 = 0x1f4;
const REFERENCE_VTABLE_REMOVE_ITEM: u32 = 0x17c;
const REFERENCE_VTABLE_SET_CELL: u32 = 0x228;
const REFERENCE_VTABLE_SET_EXTRA: u32 = 0x1cc;
const REFERENCE_VTABLE_SLOT_100: u32 = 0x100;
const REFERENCE_VTABLE_SLOT_1C8: u32 = 0x1c8;
const REFERENCE_VTABLE_SLOT_1CC: u32 = 0x1cc;
const REFERENCE_VTABLE_SLOT_1D0: u32 = 0x1d0;
const REFERENCE_VTABLE_SLOT_1F4: u32 = 0x1f4;
const REFERENCE_VTABLE_SLOT_48: u32 = 0x48;
const REGION_DATA_MANAGER_CONSTRUCT: u32 = 0x004f_3660;
const REGION_LIST_CONSTRUCT: u32 = 0x004f_6320;
const RETURN_CODE_FAILED_TO_WRITE: u32 = 9;
const RETURN_CODE_FOUND_AS_TES: u32 = 0xc;
const RETURN_CODE_NOT_FOUND: u32 = 2;
const RETURN_CODE_WRITE_ERROR: u32 = 10;
const SAVED_FORM_FLAGS_MASK: u32 = 0x3003_2fe0;
const SAVE_LOAD_GAME_SINGLETON: u32 = 0x011d_e45c;
const SAVE_RECORD_COUNTER: u32 = 0x011c_40a8;
const SCAN_ARCHIVE_PATH: u32 = 0x664;
const SCAN_BASE_NAME: u32 = 0x348;
const SCAN_EXTENSION: u32 = 0x44c;
const SCAN_FILE_SLOT: u32 = 0x8c0;
const SCAN_FIND_DATA: u32 = 0x208;
const SCAN_FIND_PATH: u32 = 0x104;
const SCAN_FRAME_SIZE: u32 = 0x8c8;
const SCAN_NAM_PATH: u32 = 0x45c;
const SCAN_OTHER_SLOT: u32 = 0x8c4;
const SCAN_SEARCH_DIRECTORY: u32 = 0x000;
const SCAN_STREAM: u32 = 0x768;
const SCAN_SUMMARY: u32 = 0x560;
const SCOPE_GUARD_KIND: u32 = 0x30;
const SCRIPT_EFFECT_CONSTRUCT: u32 = 0x0040_7020;
const SEEK_FROM_END: u32 = 0x010a_2488;
const SEEK_MODE: u32 = 0x010a_2480;
const SETTING_CHECK_ICONS: u32 = 0x011c_3f80;
const SETTING_LOAD_MODELS: u32 = 0x011c_3fa8;
const SETTING_REPORT_MISSING_MODELS: u32 = 0x011c_3fd4;
const SETTING_REPORT_UNSELECTED_MODELS: u32 = 0x011c_4054;
const SETTING_CHECK_TEXTURES: u32 = 0x011c_4060;
const SETTING_PRINT_COLLISION_INFO: u32 = 0x011c_4080;
const SETTING_SKIP_ICON_CHECK: u32 = 0x011c_3f98;
const SETTING_SKIP_MODEL_CHECK: u32 = 0x011c_408c;
const SKILL_TYPE_DESCRIPTOR: u32 = 0x0118_6518;
const SNPRINTF: u32 = 0x0040_6d00;
const SOURCE_FILE: u32 = 0x0101_86b8;
const SOURCE_FILE_NAME: u32 = 0x0101_a2e0;
const SPECIAL_BASE_FORM_WORDS: [u32; 9] = [
    0x011c_a230,
    0x011c_a234,
    0x011c_a220,
    0x011c_a250,
    0x011c_a244,
    0x011c_a248,
    0x011c_a224,
    0x011c_a228,
    0x011c_a22c,
];
const SPRINTF: u32 = 0x00ec_623a;
const STRICMP: u32 = 0x0040_4dc0;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const TES_EXTENSION: u32 = 0x0101_9dd8;
const TES_FILE_SIZE: u32 = 0x42c;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURE_FILE_MISSING_FORMAT: u32 = 0x0101_98e0;
const TEXTURE_MISSING_FORMAT: u32 = 0x0101_991c;
const TEXTURE_TYPE_DESCRIPTOR: u32 = 0x0118_3218;
const TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const TIME_SCALE_VALUE: u32 = 0x0101_8f5c;
const TOPIC_INFO_CONSTRUCT: u32 = 0x0061_ccd0;
const TWO_STRINGS_FORMAT: u32 = 0x0101_996c;
const UNKNOWN_FORM_TYPE_FORMAT: u32 = 0x0101_8670;
const UNKNOWN_ID_FORMAT: u32 = 0x0101_89ec;
const UNKNOWN_RECORD_MESSAGE: u32 = 0x0101_89b8;
const UPDATE_BSA: u32 = 0x0101_8804;
const WEAPON_GET_CURRENT_AMMO: u32 = 0x0052_5980;
const WEATHER_CONSTRUCT: u32 = 0x0058_07f0;
const WEATHER_LIST_ACCESSOR: u32 = 0x0043_6aa0;
const WEATHER_MAKE_DEFAULT: u32 = 0x0058_1c00;
const WORLD_GET_CELL_FROM_WORLD_COORD: u32 = 0x0058_7550;
const WORLD_SPACE_FORM_ID: u32 = 0x3c;
const WORLD_SPACE_TYPE_DESCRIPTOR: u32 = 0x0118_3fd0;
const WORLD_SPACE_TYPE_DESCRIPTOR_FOR_DEFAULTS: u32 = 0x0118_3fd0;
const WORLD_TYPE_WORD: u32 = 0x0118_7314;
const WRONG_TYPE_FORMAT: u32 = 0x0101_8b98;
const ZALLOC_HOOK: u32 = 0x0047_4460;
const ZFREE_HOOK: u32 = 0x0047_4480;
const ZLIB_VERSION: u32 = 0x0101_a29c;
const Z_DATA_ERROR: i32 = -3;
const Z_MEM_ERROR: i32 = -4;
const Z_NEED_DICT: i32 = 2;
const Z_STREAM_END: i32 = 1;
const Z_STREAM_ERROR: i32 = -2;
const Z_STREAM_SIZE: u32 = 0x38;

fn add_default_form_to_object_list(e: &mut Engine, this: Ptr<TESDataHandler>, form: u32) {
    let object_list = e.get(this, TESDataHandler::pObjectList);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_02b0,
        crate::forms::operations::query_offset(
            e,
            crate::word_as(object_list),
            crate::word_as(form)
        )
    );
}

fn add_form_to_list(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    accessor: u32,
    form: u32,
    slot: u32,
) {
    let local = if slot == 0 { e.mem.alloc(4) } else { slot };
    e.mem.set_u32(local, form);
    let list = e.call(accessor, &args![this]).u32();
    crate::forms::unplaced_a_005::prepend(e, list, local);
    if slot == 0 {
        e.mem.free(local);
    }
}

fn add_form_to_object_list(e: &mut Engine, this: Ptr<TESDataHandler>, form: Ptr) -> bool {
    let object = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(FORM_TYPE_DESCRIPTOR),
            crate::word_as(OBJECT_TYPE_DESCRIPTOR),
            0u32
        )
    ))
    .ptr::<()>();
    if object.is_null() {
        let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
        let type_name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_12b0, crate::forms::unplaced_members::form_type_name(e, crate::word_as(form_type)); words form_type);
        e.call(LOG_MESSAGE, &args![UNKNOWN_FORM_TYPE_FORMAT, type_name]);
        return false;
    }
    let object_list = e.get(this, TESDataHandler::pObjectList);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_02b0,
        crate::forms::operations::query_offset(
            e,
            crate::word_as(object_list),
            crate::word_as(object)
        )
    );
    true
}

fn add_plugin_file(e: &mut Engine, this: Ptr<TESDataHandler>, directory: Ptr, frame: u32) {
    let find_data = frame + SCAN_FIND_DATA;
    let file_name = find_data + FIND_DATA_FILE_NAME;
    let base_name = frame + SCAN_BASE_NAME;
    let nam_path = frame + SCAN_NAM_PATH;
    let summary = frame + SCAN_SUMMARY;
    let stream = frame + SCAN_STREAM;
    let file_slot = frame + SCAN_FILE_SLOT;

    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x42cu32)
    )
    .addr();
    let file = if block != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_0710,
            crate::forms::plugin_loading::tes_file(
                e,
                crate::word_as(block),
                crate::word_as(directory),
                crate::word_as(file_name),
                0u32
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(file_slot, file);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1130,
        crate::forms::plugin_loading::close_tes(e, crate::word_as(file))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2d40,
        crate::forms::components::tesdatahandler_query_split_path_s(
            e,
            crate::word_as(Ptr::<()>::new(file_name)),
            crate::word_as(Ptr::<()>::NULL),
            0u32,
            crate::word_as(Ptr::<()>::NULL),
            0u32,
            crate::word_as(Ptr::<()>::new(base_name)),
            0x104u32,
            crate::word_as(Ptr::<()>::new(frame + SCAN_EXTENSION)),
            0x10u32
        )
    );
    e.call(
        FORMAT_S,
        &args![nam_path, 0x104u32, NAM_PATH_FORMAT, directory, base_name],
    );
    engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(stream), crate::word_as(nam_path), 0u32, 0x100u32, 1u8); words stream, nam_path, 0u32, 0x100u32, 1u32);
    if engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_fc60,
        crate::archives::files::exist(e, crate::word_as(stream))
    ) && (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0089_05f0,
        crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(stream))
    ) != 0)
    {
        let length = typed_call!(
            crate::forms::FAMILY,
            0x0046_2d80,
            crate::forms::file_records::tesdatahandler_update_frame_bytes(
                e,
                Ptr::new(stream),
                Ptr::new(summary),
                0x100
            )
        );
        e.mem.set_u8(summary + length, 0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_2ec0,
            crate::dispatch::forward::bs_string_t_forward_to_member_summary_set(
                e,
                crate::word_as(Ptr::<()>::new(file)),
                crate::word_as(Ptr::<()>::new(summary))
            )
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1d00, crate::forms::components::tesfile_clear_flag_bit_4(e, crate::word_as(file), true); words file, 1u32);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2e60, crate::forms::fields::tesdatahandler_write_u8_at_428(e, crate::word_as(Ptr::<()>::new(file)), crate::word_as(1u8)); words Ptr::<()>::new(file), 1u8);
    }
    let package = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_feb0,
        crate::forms::plugin_loading::is_dlc_package_name(
            e,
            crate::word_as(this),
            crate::word_as(base_name)
        )
    );
    if package != 0 {
        let mask = 1u32.wrapping_shl(package.wrapping_sub(1));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2e10, crate::forms::methods::tesdatahandler_clear(e, crate::word_as(this), crate::word_as(mask.to_le_bytes()[0]), true); words this, mask.to_le_bytes()[0], true);
    }

    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    let mut previous = 0;
    let mut inserted = false;
    while node != 0 && handler_list_item(e, node) != 0 {
        let other = handler_list_item(e, node);
        let compare = if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(other))
        ) && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        ) {
            true
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(other))
        ) {
            false
        } else {
            !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1c20,
                crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
            )
        };
        if compare {
            let other_info = e
                .call(0x0046_2ea0, &engine_core::args![Ptr::<()>::new(other)])
                .u32();
            let order = e
                .call(
                    COMPARE_FILE_TIME,
                    &args![
                        other_info + FIND_DATA_LAST_WRITE_TIME,
                        find_data + FIND_DATA_LAST_WRITE_TIME
                    ],
                )
                .i32();
            if order >= 0 {
                inserted = true;
                crate::forms::unplaced_a_005::prepend(e, node, file_slot);
                break;
            }
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        ) {
            inserted = true;
            crate::forms::unplaced_a_005::prepend(e, node, file_slot);
            break;
        }
        previous = node;
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if !inserted {
        if previous != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(previous),
                    crate::word_as(file_slot)
                )
            );
        } else {
            let files: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0045_dfc0,
                crate::forms::lifecycle::tesdatahandler_address_of_list_files(
                    e,
                    crate::word_as(this)
                )
            ))
            .ptr();
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(files),
                    crate::word_as(file_slot)
                )
            );
        }
    }
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f240,
        crate::archives::files::destruct(e, crate::word_as(stream))
    );
}

fn add_reference_to_cell(e: &mut Engine, this: Ptr<TESDataHandler>, form: Ptr) {
    let reference = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(FORM_TYPE_DESCRIPTOR),
            crate::word_as(REFERENCE_TYPE_DESCRIPTOR),
            0u32
        )
    ))
    .ptr::<()>();
    if reference.is_null() {
        return;
    }
    let tes: u32 = e.global(TES_SINGLETON);
    let mut cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    if cell == 0 {
        cell = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        );
        if cell == 0 {
            cell = cell_at_reference_position(e, this, reference);
        }
    } else if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        cell = cell_at_reference_position(e, this, reference);
    }
    if cell != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(cell), crate::word_as(reference), crate::word_as(0u32)); registers cell, reference, 0u32);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_5260,
            crate::cell_refs::refr_animation::must_ref_persist(e, crate::word_as(reference))
        ) {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(reference), 1u8); words reference, 1u32);
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0056_4e00,
            crate::forms::fallout_shared::related_flagged(e, crate::word_as(reference))
        ) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0056_4eb0, crate::forms::fallout_shared::set_flag_8000(e, crate::word_as(reference), 1u8); words reference, 1u32);
        }
    }
}

fn cell_at_reference_position(e: &mut Engine, this: Ptr<TESDataHandler>, reference: Ptr) -> u32 {
    let tes: u32 = e.global(TES_SINGLETON);

    let world_space = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    );
    let position = e.vcall(reference.addr(), 0x1f4, &args![]).u32();
    let y = e.mem.f32(position + 4);
    let position = e.vcall(reference.addr(), 0x1f4, &args![]).u32();
    let x = e.mem.f32(position);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1bc0, crate::forms::operations::tes_data_handler_get_cell_from_world_coord(e, crate::word_as(this), crate::word_as(x), crate::word_as(y), crate::word_as(world_space), 1u8); words this, x, y, world_space, 1u32).addr()
}

fn check_biped_icon(e: &mut Engine, form: u32, biped: u32, buffer: u32) {
    if !setting_is_set(e, SETTING_CHECK_ICONS) {
        return;
    }
    let icon = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1230,
        crate::forms::component_members::icon_text(e, crate::word_as(biped), 0u32)
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(icon))
    ) == 0
    {
        let (label, editor_id) = form_report_words(e, form);
        e.call(LOG_MESSAGE, &args![ICON_MISSING_FORMAT, label, editor_id]);
        return;
    }
    let directory = {
        let parameters = args![Ptr::<()>::new(biped)];
        e.inline_helper().call(0x0046_f090, &parameters).u32()
    };
    e.call(
        FORMAT_S,
        &args![buffer, 0x104u32, TWO_STRINGS_FORMAT, directory, icon],
    );
    if !file_exists(e, buffer) {
        let (label, editor_id) = form_report_words(e, form);
        e.call(
            LOG_MESSAGE,
            &args![MENU_ICON_MISSING_FORMAT, icon, label, editor_id],
        );
    }
}

fn check_form_icon(e: &mut Engine, form: u32, icon: u32, buffer: u32) {
    if !setting_is_set(e, SETTING_CHECK_ICONS) {
        return;
    }
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 0x1e
        && !e
            .call(0x0046_f070, &engine_core::args![Ptr::<()>::new(form)])
            .bool()
    {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(icon))
    ) == 0
    {
        let (label, editor_id) = form_report_words(e, form);
        e.call(LOG_MESSAGE, &args![ICON_MISSING_FORMAT, label, editor_id]);
        return;
    }
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(icon))
    );
    let directory = e.vcall(icon, 0x18, &args![]).u32();
    e.call(
        FORMAT_S,
        &args![buffer, 0x104u32, TWO_STRINGS_FORMAT, directory, name],
    );
    if !file_exists(e, buffer) {
        let (label, editor_id) = form_report_words(e, form);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(icon))
        );
        e.call(
            LOG_MESSAGE,
            &args![ICON_FILE_MISSING_FORMAT, name, label, editor_id],
        );
    }
}

fn check_form_texture(e: &mut Engine, form: u32, texture: u32, buffer: u32) {
    if !setting_is_set(e, SETTING_CHECK_TEXTURES) {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(texture))
    ) == 0
    {
        let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
        if form_type != 7 && form_type != 0x41 {
            let (label, editor_id) = form_report_words(e, form);
            e.call(
                LOG_MESSAGE,
                &args![TEXTURE_MISSING_FORMAT, label, editor_id],
            );
        }
        return;
    }
    let landscape = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 0x12;
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
    );
    let directory = e.vcall(texture, 0x18, &args![]).u32();
    let format = if landscape {
        LANDSCAPE_PATH_FORMAT
    } else {
        TWO_STRINGS_FORMAT
    };
    e.call(FORMAT_S, &args![buffer, 0x104u32, format, directory, name]);
    if !file_exists(e, buffer) {
        let (label, editor_id) = form_report_words(e, form);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
        );
        e.call(
            LOG_MESSAGE,
            &args![TEXTURE_FILE_MISSING_FORMAT, name, label, editor_id],
        );
    }
}

fn check_model_object(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    load_all: bool,
    form: u32,
    frame: u32,
    counter: &mut i32,
) {
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, form)) {
        return;
    }
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32().to_le_bytes()[0];
    let mut kind = 0u32;
    while kind < MODEL_KIND_COUNT && e.mem.u8(MODEL_KIND_TYPES + kind) != form_type {
        kind += 1;
    }
    if kind >= MODEL_KIND_COUNT {
        let editor_id = e.vcall(form, FORM_VTABLE_SLOT_130, &args![]).u32();
        e.call(LOG_MESSAGE, &args![MODEL_INVALID_TYPE_FORMAT, editor_id]);
        return;
    }
    let excluded = e.vcall(form, 0x154, &args![]).bool();
    let cast = |e: &mut Engine, target: u32| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(OBJECT_TYPE_DESCRIPTOR),
                crate::word_as(target),
                0u32
            )
        )
    };
    let model = cast(e, MODEL_TYPE_DESCRIPTOR);
    let bound = cast(e, BOUND_OBJECT_TYPE_DESCRIPTOR);
    let biped = cast(e, BIPED_MODEL_TYPE_DESCRIPTOR);
    let steps = if model != 0 {
        1
    } else if biped != 0 {
        4
    } else {
        0
    };
    let check = ModelCheck {
        form,
        kind,
        excluded,
        model,
        bound,
        biped,
        load_all,
        frame,
    };
    for step in (1..=steps).rev() {
        check_model_step(e, this, &check, step, counter);
    }
}

fn check_model_step(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    check: &ModelCheck,
    step: u32,
    counter: &mut i32,
) {
    let mut model = check.model;
    let mut prefix = EMPTY_STRING;
    if check.biped != 0 {
        match step {
            1 => {
                model = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1110,
                    crate::forms::components::tes_biped_model_form_get_world_tes_model_ov2(
                        e,
                        crate::word_as(check.biped),
                        0u32
                    )
                );
                prefix = MODEL_PREFIX_MALE_WORLD;
            }
            2 => {
                model = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1110,
                    crate::forms::components::tes_biped_model_form_get_world_tes_model_ov2(
                        e,
                        crate::word_as(check.biped),
                        1u32
                    )
                );
                prefix = MODEL_PREFIX_FEMALE_WORLD;
            }
            3 => {
                model = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1150,
                    crate::forms::components::tes_biped_model_form_get_biped_tes_model_ov2(
                        e,
                        crate::word_as(check.biped),
                        0u32
                    )
                );
                prefix = MODEL_PREFIX_MALE_BIPED;
            }
            4 => {
                model = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1150,
                    crate::forms::components::tes_biped_model_form_get_biped_tes_model_ov2(
                        e,
                        crate::word_as(check.biped),
                        1u32
                    )
                );
                prefix = MODEL_PREFIX_FEMALE_BIPED;
            }
            _ => {}
        }
    }
    if check.excluded {
        return;
    }
    let kind_name = e.mem.u32(MODEL_KIND_NAMES + 4 * check.kind);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0
    {
        if check.kind != 0xc
            && check.kind != 6
            && setting_is_set(e, SETTING_REPORT_UNSELECTED_MODELS)
        {
            let expected_empty = match check.kind {
                0 => true,
                0xb => e
                    .call(0x0046_e8c0, &engine_core::args![Ptr::<()>::new(check.form)])
                    .bool(),
                _ => false,
            };
            if !expected_empty {
                let editor_id = e.vcall(check.form, FORM_VTABLE_SLOT_130, &args![]).u32();
                e.call(
                    LOG_MESSAGE,
                    &args![MODEL_NOT_SELECTED_FORMAT, prefix, kind_name, editor_id],
                );
            }
        }
        return;
    }
    let path = check.frame + MODEL_FRAME_PATH;
    let model_path = e.vcall(model, 0x14, &args![]).u32();
    let format = if check.kind == MODEL_KIND_TREE {
        MODEL_TREES_FORMAT
    } else {
        MODEL_MESHES_FORMAT
    };
    e.call(FORMAT_S, &args![path, 0x104u32, format, model_path]);
    if !file_exists(e, path) {
        if setting_is_set(e, SETTING_REPORT_MISSING_MODELS) {
            report_missing_model(e, this, check, model, prefix, kind_name);
        }
    } else if check.bound != 0
        && (setting_is_set(e, SETTING_LOAD_MODELS)
            || check.load_all
            || setting_is_set(e, SETTING_PRINT_COLLISION_INFO))
    {
        load_and_check_model(e, this, check, model, prefix, kind_name, counter);
    }
}

fn clear_current_form(e: &mut Engine, this: Ptr<TESFile>) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.at(TESFile::m_currentform)),
            crate::word_as(0i32),
            0x18u32
        )
    );
}

fn construct_reference(e: &mut Engine, size: u32, construct: u32) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if memory == 0 {
        0
    } else if construct == IMAGE_SPACE_MODIFIER_CONSTRUCT {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_b8f0,
            super::image_modifier::construct(e, Ptr::new(memory))
        )
        .addr()
    } else {
        e.call(construct, &args![memory]).u32()
    }
}

fn decompress_current_form_inner(e: &mut Engine, this: Ptr<TESFile>, block: Ptr) {
    let size_word = block.byte_add(4);
    let stream = block.byte_add(8);
    let state_area = block.byte_add(8 + Z_STREAM_SIZE);
    let form = this.at(TESFile::m_currentform);
    if e.get(form, Form::length) == 0 {
        return;
    }
    let header_only_tag: u32 = e.global(GROUP_HEADER_TAG);
    if e.get(form, Form::form) == header_only_tag
        || !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2100,
            crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
        )
    {
        return;
    }
    let tag = e.get(form, Form::form);
    let form_type = crate::word_as::<u8>(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_6890,
        crate::forms::tesform::form_type_from_string(e, crate::word_as(tag))
    ));
    if form_type == 0 {
        return;
    }
    let length = e.get(form, Form::length);
    let raw = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(length.wrapping_add(1)))
    )
    .addr();
    if raw == 0 {
        return;
    }
    let file = e.get(this, TESFile::m_pFile);
    let read = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0650,
        crate::archives::files::read_f(
            e,
            crate::word_as(file),
            crate::word_as(raw),
            crate::word_as(length)
        )
    );
    if read != e.get(form, Form::length) {
        log(e, &args![MESSAGE_COMPRESSED_READ_FAILED]);
        delete(e, raw);
        return;
    }

    let first = e.mem.u32(raw);
    e.mem.set_u32(size_word.addr(), first);
    let compressed = raw + 4;
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(this))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(size_word), 0u32)
        );
    }
    let decompressed_size = e.mem.u32(size_word.addr());
    let terminator = raw + e.get(form, Form::length);
    e.mem.set_u8(terminator, 0);
    let output = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(decompressed_size))
    )
    .addr();
    e.set(this, TESFile::pDecompressedFormBuffer, Ptr::new(output));
    e.set(
        this,
        TESFile::iDecompressedFormBufferSize,
        decompressed_size,
    );

    e.mem.set_u32(stream.addr() + 0x20, ZALLOC_HOOK);
    e.mem.set_u32(stream.addr() + 0x24, ZFREE_HOOK);
    e.mem.set_u32(stream.addr() + 0x28, 0);
    e.mem.set_u32(stream.addr() + 0x04, 0);
    e.mem.set_u32(stream.addr(), 0);
    e.mem.set_u32(stream.addr() + 0x1C, state_area.addr());
    let init = e
        .call(INFLATE_INIT, &args![stream, ZLIB_VERSION, Z_STREAM_SIZE])
        .u32() as i32;
    if init != 0 {
        inflate_failed(e, this, raw, stream, MESSAGE_INFLATE_INIT_FAILED);
        return;
    }
    let packed_size = e.get(form, Form::length);
    e.mem
        .set_u32(stream.addr() + 0x04, packed_size.wrapping_sub(4));
    e.mem.set_u32(stream.addr(), compressed);
    e.mem.set_u32(stream.addr() + 0x10, decompressed_size);
    let output = e.get(this, TESFile::pDecompressedFormBuffer).addr();
    e.mem.set_u32(stream.addr() + 0x0C, output);
    let result = typed_call!(
        crate::archives::FAMILY,
        0x00b4_4000,
        crate::archives::unplaced_b_g3::inflate(e, stream.addr(), 0)
    );
    if matches!(
        result,
        Z_STREAM_ERROR | Z_NEED_DICT | Z_DATA_ERROR | Z_MEM_ERROR
    ) {
        inflate_failed(e, this, raw, stream, MESSAGE_INFLATE_FAILED);
        return;
    }
    if result != Z_STREAM_END {
        inflate_failed(e, this, raw, stream, MESSAGE_INFLATE_NOT_TERMINATED);
        return;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_5db0,
        crate::dispatch::object_callbacks::update_in_order_2(e, crate::word_as(stream))
    );
    delete(e, raw);
}

fn delete_list_items(e: &mut Engine, mut node: u32) {
    while node != 0 {
        let item = list_item(e, node);
        if item != 0 {
            delete(e, item);
        }
        node = list_next(e, node);
    }
}

fn editor_id_unregistered(form_type: u32) -> bool {
    matches!(form_type, 0x2a..=0x2b | 0x3a..=0x40 | 0x69)
}

fn extra_is_listed(e: &mut Engine, changes: u32, entry_form: u32, extra: u32) -> bool {
    let found = e
        .call(
            INVENTORY_CHANGES_GET_OBJECT_IN_LIST,
            &args![changes, entry_form, 1u32, 0u32],
        )
        .u32();
    if found == 0 || typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found)) == 0 {
        return false;
    }
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found));
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        if handler_list_item(e, node) == extra {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

fn extra_is_plain(e: &mut Engine, extra: u32) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_fe20,
        crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
    ))
    .u32()
        < 2
        && (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8770,
            crate::extra_data::access::count(e, crate::word_as(extra))
        ) as i16)
            <= 1
        && engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8800,
            crate::extra_data::access::script(e, crate::word_as(extra))
        ) == 0
}

fn file_exists(e: &mut Engine, path: u32) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6a20,
        crate::game_update::tes_helpers::file_finder_exist(
            e,
            crate::word_as(path),
            0u32,
            0u32,
            0xffff_ffffu32
        )
    ) != 0
}

fn find_ext_cell_data(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    name: Ptr,
    out_x: Ptr,
    out_y: Ptr,
) -> u32 {
    let file_index = this.at(TESDataHandler::pFileIndex).addr();
    let mut optimized = false;
    let mut index = 0;
    while index < e.get(this, TESDataHandler::iNumCompile) {
        let file = e.mem.u32(file_index + 4 * index);
        if file != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1ca0,
                crate::forms::operations::tes_file_get_optimized_file(e, crate::word_as(file))
            )
        {
            optimized = true;
            break;
        }
        index += 1;
    }
    if optimized {
        let handler: u32 = e.global(DATA_HANDLER_SINGLETON);
        let mut node = typed_call!(crate::dispatch::FAMILY,0x0046_0140,crate::dispatch::refs::at_10(e,Ptr::<()>::new(handler).cast()); inline).cast::<BSSimpleList>().addr();
        loop {
            if node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                return 0;
            }
            let world = handler_list_item(e, node);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_5940, crate::cell_refs::world_terrain::get_ext_cell_data_from_file_by_editor_id(e, crate::word_as(world), crate::word_as(name), crate::word_as(out_x), crate::word_as(out_y)); registers world, name, out_x, out_y)
                .bool()
            {
                return world;
            }
        }
    }
    let mut index = 0;
    while index < e.get(this, TESDataHandler::iNumCompile) {
        let file = e.mem.u32(file_index + 4 * index);
        index += 1;
        if file == 0
            || !engine_core::typed_call!(crate::forms::FAMILY, 0x0047_0c70, crate::forms::operations::tes_file_open_tes(e, crate::word_as(file), 0u32, 0u8); words file, 0u32, 0u32)
        {
            continue;
        }
        let mut world = 0;
        let found = scan_file_for_cell(e, file, name, out_x, out_y, &mut world);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1130,
            crate::forms::plugin_loading::close_tes(e, crate::word_as(file))
        );
        if found {
            return world;
        }
    }
    0
}

fn finish_new_form(e: &mut Engine, form: u32) {
    e.vcall(form, FORM_VTABLE_SET_ALTERED, &args![0u32]);
}

fn finish_placed_reference(e: &mut Engine, reference: u32, existing: u32) -> u32 {
    let actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reference),
            0u32,
            crate::word_as(REFERENCE_TYPE_DESCRIPTOR),
            crate::word_as(ACTOR_TYPE_DESCRIPTOR),
            0u32
        )
    );
    if actor != 0 && !e.vcall(actor, ACTOR_VTABLE_SLOT_290, &args![]).bool() {
        e.vcall(actor, ACTOR_VTABLE_SLOT_46C, &args![]);
    }
    if actor != 0 && existing == 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_a010, crate::forms::methods::tesdatahandler_clear_offset(e, crate::word_as(Ptr::<()>::new(actor)), crate::word_as(0u8)); words Ptr::<()>::new(actor), 0u8);
    }
    reference
}

fn form_by_id_as(e: &mut Engine, form_id: u32, target: u32) -> Ptr {
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(FORM_TYPE_DESCRIPTOR),
            crate::word_as(target),
            0u32
        )
    ))
    .ptr()
}

fn form_report_words(e: &mut Engine, form: u32) -> (u32, u32) {
    let editor_id = e.vcall(form, FORM_VTABLE_SLOT_130, &args![]).u32();
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    let label = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1b60, crate::forms::impact_records::form_type_name(e, crate::word_as(form_type)); registers form_type).u32();
    (label, editor_id)
}

fn inflate_failed(e: &mut Engine, this: Ptr<TESFile>, raw: u32, stream: Ptr, message: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_5db0,
        crate::dispatch::object_callbacks::update_in_order_2(e, crate::word_as(stream))
    );
    log(e, &args![message]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3960,
        crate::forms::methods::tesfile_clear(e, crate::word_as(this))
    );
    delete(e, raw);
}

fn is_generic_form_type(record_type: u32) -> bool {
    matches!(
        record_type,
        0x04..=0x0e | 0x10..=0x14 | 0x16..=0x17 | 0x23 | 0x30..=0x31 | 0x33 | 0x35..=0x37 | 0x47 | 0x49..=0x4b | 0x4d..=0x4f | 0x51..=0x58 | 0x5a..=0x5b | 0x5d..=0x5f | 0x61..=0x63 | 0x65..=0x66 | 0x68 | 0x6a..=0x78
    )
}

fn list_add(e: &mut Engine, list: Ptr, form: Ptr) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), form.addr());
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn list_add_item(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

fn list_for_form_type(e: &mut Engine, this: Ptr<TESDataHandler>, form_type: u32) -> Option<Ptr> {
    let accessor = match form_type {
        0x05 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1210, crate::forms::lifecycle::tesdatahandler_address_of_list_menu_icons(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x06 => 0x0046_1190,
        0x07 => 0x0061_30e0,
        0x08 => 0x0087_1a30,
        0x09 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_4700,
                    crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(this))
                ))
                .ptr::<()>()
                .cast(),
            )
        }
        0x0a => 0x0061_3790,
        0x0b => 0x0043_c490,
        0x0c => 0x004e_a950,
        0x0d => 0x0045_c650,
        0x0e => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1170, crate::forms::lifecycle::tesdatahandler_address_of_list_acoustic_spaces(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x11 => 0x0063_77e0,
        0x12 => 0x0046_10f0,
        0x13 => 0x0041_d8a0,
        0x14 => 0x0087_eaa0,
        0x31 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_11f0, crate::forms::lifecycle::tesdatahandler_address_of_list_notes(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x33 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1010, crate::forms::lifecycle::tesdatahandler_address_of_list_projectiles(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x35 => 0x0043_6aa0,
        0x36 => 0x0050_0940,
        0x37 => {

            let base = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_69d0, crate::extra_data::records::word_1d8(e, crate::word_as(this)));
            return Some(Ptr::new(base + 4));
        }
        0x41 => return Some(typed_call!(crate::dispatch::FAMILY,0x0046_0140,crate::dispatch::refs::at_10(e,this.cast()); inline).cast::<BSSimpleList>().cast()),
        0x47 => 0x0045_5600,
        0x49 => 0x0041_3f40,
        0x4a => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_10b0, crate::forms::lifecycle::tesdatahandler_address_of_list_combat_styles(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x4b => 0x0046_1070,
        0x4d => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1090, crate::forms::lifecycle::tesdatahandler_address_of_anim_objects(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x4e => 0x0045_a730,
        0x4f => 0x0087_4670,
        0x51 => 0x0046_0ff0,
        0x52 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_0fd0, crate::forms::lifecycle::tesdatahandler_address_of_list_debris(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x53 => 0x0089_1170,
        0x54 => 0x0046_10d0,
        0x55 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1230, crate::forms::lifecycle::tesdatahandler_address_of_list_list_forms(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x56 => 0x0046_0fb0,
        0x57 => 0x0045_a330,
        0x5a => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1030, crate::forms::lifecycle::tesdatahandler_address_of_list_radiation(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x5b => 0x0046_1110,
        0x5d => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_11b0, crate::forms::lifecycle::tesdatahandler_address_of_list_voice_types(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x5e => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_11d0, crate::forms::lifecycle::tesdatahandler_address_of_list_impact_data(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x5f => 0x004a_0d10,
        0x61 => 0x0046_1130,
        0x62 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1250, crate::forms::lifecycle::tesdatahandler_address_of_list_messages(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x63 => 0x009d_9f40,
        0x65 => 0x0046_1270,
        0x66 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_0090, crate::forms::lifecycle::tesdatahandler_address_of_list_music_types(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x68 => 0x009c_1a50,
        0x6a => 0x0040_77e0,
        0x6b => 0x0050_3650,
        0x6d => 0x0098_4250,
        0x6e => 0x0046_1290,
        0x6f => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_00b0, crate::forms::lifecycle::tesdatahandler_address_of_list_media_sets(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x70 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_00d0, crate::forms::lifecycle::tesdatahandler_address_of_list_media_location_controllers(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        0x71 => 0x0046_1150,
        0x72 => 0x0098_4230,
        0x75 => 0x0051_4f30,
        0x76 => 0x0050_6390,
        0x77 => 0x0062_d2f0,
        0x78 => {
            return Some(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1050, crate::forms::lifecycle::tesdatahandler_address_of_list_sleep_deprevation(e, crate::word_as(this))))
                    .ptr::<()>()
                    .cast(),
            )
        }
        _ => return None,
    };
    Some(e.call(accessor, &args![this]).ptr())
}

fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = list_item_slot(e, node);
    e.mem.u32(slot)
}

fn load_and_check_model(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    check: &ModelCheck,
    model: u32,
    prefix: u32,
    kind_name: u32,
    counter: &mut i32,
) {
    let frame = check.frame;
    let bound = check.bound;
    let editor_id = e.vcall(bound, FORM_VTABLE_SLOT_130, &args![]).u32();
    let model_path = e.vcall(model, 0x14, &args![]).u32();
    let message = frame + MODEL_FRAME_MESSAGE;
    e.call(
        HANDLER_SPRINTF,
        &args![
            message,
            MODEL_LOADING_FORMAT,
            prefix,
            model_path,
            kind_name,
            editor_id
        ],
    );
    typed_call!(crate::interface::FAMILY, 0x0070_3c00, crate::interface::interface_cpp::fn_00703c00(e, &args![message]); words message);
    let menu = e.global::<u32>(MODEL_CHECK_MENU);
    e.call(MENU_STEP_86FF70, &args![menu]);
    let reference = if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(bound)); registers bound).u32() == FORM_TYPE_NPC {
        construct_reference(e, 0x1c8, CHARACTER_CONSTRUCT)
    } else if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(bound)); registers bound).u32() == FORM_TYPE_CREATURE {
        construct_reference(e, 0x1c0, CREATURE_CONSTRUCT)
    } else {
        construct_reference(e, 0x68, REFERENCE_CONSTRUCT)
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(reference),
            crate::word_as(bound)
        )
    );
    let bound_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(bound)); registers bound).u32();
    let mut skip_load = false;
    if bound_type == FORM_TYPE_NPC || bound_type == FORM_TYPE_CREATURE {
        let load = !setting_is_set(e, SETTING_PRINT_COLLISION_INFO)
            || setting_is_set(e, SETTING_LOAD_MODELS)
            || check.load_all;
        if !load {
            skip_load = true;
        } else {
            let flags = frame + MODEL_FRAME_ACTOR_FLAGS;
            e.mem.set_u16(flags, 0);
            let has_data = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_d1a0,
                crate::forms::actor_base_data::template_chain_mask(
                    e,
                    crate::word_as(bound),
                    crate::word_as(flags)
                )
            ) != 0;
            if has_data && e.mem.u16(flags) & 6 != 0 {
                skip_load = true;
            } else {
                let loader = e.global::<u32>(MODEL_LOADER);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4850, crate::cell_refs::queue::queue_reference(e, crate::word_as(loader), crate::word_as(reference), 0u32, 0u8); words loader, reference, 0u32, 0u32);
                let io_manager = e.global::<u32>(IO_MANAGER);
                engine_core::typed_call!(
                    crate::io_tasks::FAMILY,
                    0x0045_6520,
                    crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(io_manager))
                );
            }
        }
    }
    if !skip_load {
        let warnings_before = {
            let parameters = args![];
            e.inline_helper().call(0x0046_e8a0, &parameters).u32()
        };
        e.vcall(reference, REFERENCE_VTABLE_SLOT_1C8, &args![0u32]);
        let warnings_after = {
            let parameters = args![];
            e.inline_helper().call(0x0046_e8a0, &parameters).u32()
        };
        if warnings_before != warnings_after {
            let editor_id = e.vcall(bound, FORM_VTABLE_SLOT_130, &args![]).u32();
            let model_path = e.vcall(model, 0x14, &args![]).u32();
            e.call(
                LOG_MESSAGE,
                &args![
                    MODEL_WARNINGS_FORMAT,
                    prefix,
                    model_path,
                    kind_name,
                    editor_id
                ],
            );
            e.call(LOG_MESSAGE, &args![EMPTY_STRING]);
        }
    }
    let scene = e
        .vcall(reference, REFERENCE_VTABLE_SLOT_1D0, &args![])
        .u32();
    if scene != 0 {
        let model_path = e.vcall(model, 0x14, &args![]).u32();
        let scene = e
            .vcall(reference, REFERENCE_VTABLE_SLOT_1D0, &args![])
            .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0046_e910,
            crate::forms::plugin_loading::check_textures_recurse(e, this, scene, model_path)
        );
    }
    if setting_is_set(e, SETTING_PRINT_COLLISION_INFO)
        && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(bound)); registers bound).u32() != FORM_TYPE_NPC
        && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(bound)); registers bound).u32() != FORM_TYPE_CREATURE
    {
        print_collision_info(e, check, model, reference);
    }
    if reference != 0 {
        e.vcall(reference, FORM_VTABLE_DELETE, &args![1u32]);
    }
    let previous = *counter;
    *counter += 1;
    if previous > 0x14 {
        let tes = e.global::<u32>(TES_SINGLETON);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2490, crate::game_update::tes_cells::clean_up_unused_textures(e, crate::word_as(tes), 0u8); words tes, 0u32);
        *counter = 0;
    }
}

fn load_cell(e: &mut Engine, this: Ptr<TESDataHandler>, file: Ptr, form: u32) -> bool {
    let mut cell = form;
    let mut created = false;
    if cell == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xe0u32)
        )
        .addr();
        cell = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_15b0, crate::cell_refs::cell_state::tes_object_cell_tes_object_cell(e, crate::word_as(memory)); registers memory).u32()
        };
        created = true;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_01d0,
        crate::forms::methods::tes_data_handler_load_form(
            e,
            crate::word_as(Ptr::<()>::new(cell)),
            crate::word_as(file)
        )
    );
    if e.get(this, TESDataHandler::bSaveLoadGame) {
        e.vcall(cell, FORM_VTABLE_SET_ALTERED, &args![1u32]);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_44f0, crate::forms::tesform::set_flag_1(e, crate::word_as(cell), true); words cell, 1u32);
    if created {
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        ) {
            let cells = this.at(TESDataHandler::arrayInteriorCells).addr();
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(cells)); registers cells).u32();
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), cell);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0047_0000,
                    crate::dispatch::misc_018::ni_t_array_set_at_grow(
                        e,
                        crate::word_as(cells),
                        crate::word_as(count),
                        crate::word_as(slot)
                    )
                );
            });
        } else {
            if e.global::<u32>(LOADING_WORLD_SPACE) == 0 {
                let world_spaces = typed_call!(crate::dispatch::FAMILY,0x0046_0140,crate::dispatch::refs::at_10(e,this.cast()); inline).cast::<BSSimpleList>().addr();
                let first = handler_list_item(e, world_spaces);
                e.set_global(LOADING_WORLD_SPACE, first);
            }
            let world_space = e.global::<u32>(LOADING_WORLD_SPACE);
            if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7670, crate::cell_refs::world_terrain::add_cell(e, crate::word_as(world_space), crate::word_as(cell)); registers world_space, cell).bool() {
                let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0054_4c60,
                    crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
                ))
                .u32();
                let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0054_4c30,
                    crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
                ))
                .u32();
                let world_space = e.global::<u32>(LOADING_WORLD_SPACE);
                let existing = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, crate::word_as(world_space), crate::word_as(x), crate::word_as(y)); registers world_space, x, y).u32();
                let prefix = if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_16c0,
                    crate::cell_refs::cell_members::is_persistent(e, crate::word_as(cell))
                ) {
                    PERSISTENT_PREFIX
                } else {
                    NO_PREFIX
                };
                let world_space = e.global::<u32>(LOADING_WORLD_SPACE);
                let world_id =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world_space));
                let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
                e.call(
                    LOG_MESSAGE,
                    &args![CELL_ADD_ERROR_FORMAT, prefix, cell_id, world_id],
                );
                if cell != 0 {
                    e.vcall(cell, FORM_VTABLE_DELETE, &args![1u32]);
                }
                cell = existing;
            }
        }
    }
    e.set_global(LOADING_CELL, cell);
    true
}

fn load_game_setting(e: &mut Engine, file: Ptr) {
    let scope = scope_enter(e, 9, 0x2111);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) == CHUNK_EDID
    {
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
        );
        e.with_stack(size.max(4), |e, buffer| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    0u32
                )
            );
            let settings = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_4a70,
                crate::magic::methods::effectitem_read_global(e)
            )
            .addr();
            e.vcall(settings, 0x28, &args![file, buffer]);
        });
    }
    scope_leave(e, scope);
}

fn load_header_record(e: &mut Engine, file: Ptr) {
    let mut chunk = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    );
    while chunk != 0 {
        if chunk == CHUNK_ONAM {
            let scope = scope_enter(e, 0x16, 0x1fe0);
            let size = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            );
            let count = size >> 2;
            let bytes = count.saturating_mul(4);
            let buffer = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
            )
            .addr();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
            for index in 0..count {
                let mut id = e.mem.u32(buffer + index * 4);
                if (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                ) != 0)
                {
                    id = e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), id);
                        engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1080,
                            crate::crt::game_wrappers::swap_word_in_place(
                                e,
                                crate::word_as(slot),
                                0u32
                            )
                        );
                        e.mem.u32(slot.addr())
                    });
                }
                let master_index = id >> 24;
                let mut master = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1a10,
                    crate::forms::plugin_loading::get_index_file(
                        e,
                        crate::word_as(file),
                        crate::word_as(master_index + 1)
                    )
                )
                .addr();
                if master == 0 {
                    master = file.addr();
                }
                let compile_index = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3250,
                    crate::forms::records::get_tes_file_c_compile_index(e, crate::word_as(master))
                ) as u32;
                id = (id & 0x00ff_ffff) | compile_index << 24;
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3f20,
                    crate::forms::operations::tesfile_update_operator_new(
                        e,
                        crate::word_as(id),
                        crate::word_as(file)
                    )
                );
            }
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
            );
            chunk = 0;
            scope_leave(e, scope);
        } else if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            chunk = 0;
        } else {
            chunk = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            );
        }
    }
}

fn load_nav_mesh(e: &mut Engine, file: Ptr, form: u32) -> bool {
    let scope = scope_enter(e, 0x2e, 0x270f);
    if form == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x108u32)
        );
        let nav_mesh = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0068_eb80,
                crate::pathing::navmesh::mesh_new(e, crate::word_as(memory))
            )
            .addr()
        };
        e.with_stack(4, |e, pointer| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_4fc0,
                crate::forms::operations::tesdatahandler_query(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(nav_mesh)
                )
            );
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_01d0,
                crate::forms::methods::tes_data_handler_load_form(
                    e,
                    crate::word_as(Ptr::<()>::new(mesh)),
                    crate::word_as(file)
                )
            );
            let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            if crate::forms::unplaced_a_005::read_word_24(e, mesh) != 0 {
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                let member = crate::forms::unplaced_a_005::read_word_24(e, mesh);
                if engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0070_ec90,
                    crate::multibound::getters::word_at_64(e, crate::word_as(member))
                ) == 0
                {
                    let memory = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, 0x10u32)
                    )
                    .addr();
                    let holder = if memory == 0 {
                        0
                    } else {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0046_94e0,
                            crate::forms::lifecycle::tesdatahandler_construct(
                                e,
                                crate::word_as(Ptr::<()>::new(memory))
                            )
                        )
                        .addr()
                    };
                    let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                    let member = crate::forms::unplaced_a_005::read_word_24(e, mesh);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_7760,
                        crate::cell_refs::methods::tesobjectcell_update_release_held(
                            e,
                            crate::word_as(member),
                            crate::word_as(holder)
                        )
                    );
                }
                e.with_stack(4, |e, copy| {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_fa20,
                        crate::extra_data::arrays::navmesh_ptr_copy_new(
                            e,
                            crate::word_as(copy),
                            crate::word_as(pointer)
                        )
                    );
                    let value = e.mem.u32(copy.addr());
                    let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                    let member = crate::forms::unplaced_a_005::read_word_24(e, mesh);
                    let target = engine_core::typed_call!(
                        crate::multibound::FAMILY,
                        0x0070_ec90,
                        crate::multibound::getters::word_at_64(e, crate::word_as(member))
                    );
                    {
                        let parameters = args![Ptr::<()>::new(target), value];
                        e.inline_helper().call(0x0046_9500, &parameters).u32()
                    };
                });
            }
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(pointer))
            );
        });
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_01d0,
            crate::forms::methods::tes_data_handler_load_form(
                e,
                crate::word_as(Ptr::<()>::new(form)),
                crate::word_as(file)
            )
        );
    }
    scope_leave(e, scope);
    true
}

fn load_nav_mesh_info_map(e: &mut Engine, file: Ptr, form: u32) -> bool {
    let scope = scope_enter(e, 0x2e, 0x272d);
    if form == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x40u32)
        )
        .addr();
        let map = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_5c30,
                crate::pathing::navmesh_info_map::construct(e, crate::word_as(memory))
            )
            .addr()
        };
        let tes = e.global::<u32>(TES_SINGLETON);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_afb0,
            crate::cell_refs::tes_p2::tes_set_nav_mesh_info_map(
                e,
                crate::word_as(tes),
                crate::word_as(map)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_01d0,
            crate::forms::methods::tes_data_handler_load_form(
                e,
                crate::word_as(Ptr::<()>::new(map)),
                crate::word_as(file)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_01d0,
            crate::forms::methods::tes_data_handler_load_form(
                e,
                crate::word_as(Ptr::<()>::new(form)),
                crate::word_as(file)
            )
        );
    }
    scope_leave(e, scope);
    true
}

fn load_other_record(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    file: Ptr,
    record_type: u32,
    form: u32,
) -> bool {
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
    let is_new = form == 0;
    let mut created = form;
    if is_new {
        created = typed_call!(
            crate::forms::FAMILY,
            0x0046_5110,
            crate::forms::plugin_loading::create_form_of_type(e, record_type.to_le_bytes()[0])
        )
        .addr();
    }
    if created == 0 {
        let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2270,
            crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
        ))
        .ptr();
        let tag = e.mem.u32(header.addr());
        if tag != 0 {
            e.with_stack(8, |e, handler_text| {
                for byte in 0..4 {
                    e.mem.set_u8(
                        handler_text.addr() + byte,
                        (tag >> (8 * byte)).to_le_bytes()[0],
                    );
                }
                e.mem.set_u8(handler_text.addr() + 4, 0);
                e.call(LOG_MESSAGE, &args![UNKNOWN_ID_FORMAT, handler_text]);
            });
        } else if record_type == 0 {
            e.call(LOG_MESSAGE, &args![UNKNOWN_RECORD_MESSAGE]);
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
        return false;
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_01d0,
        crate::forms::methods::tes_data_handler_load_form(
            e,
            crate::word_as(Ptr::<()>::new(created)),
            crate::word_as(file)
        )
    ) != 0
    {
        if is_new {
            let object_list = e.get(this, TESDataHandler::pObjectList).addr();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_02b0,
                crate::forms::operations::query_offset(
                    e,
                    crate::word_as(object_list),
                    crate::word_as(created)
                )
            );
        }
        true
    } else {
        e.vcall(created, FORM_VTABLE_DELETE, &args![1u32]);
        false
    }
}

fn load_record(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    file: Ptr,
    flag: u8,
    form: u32,
    allow_without_cell: u8,
) -> bool {
    let mut form = form;
    let record_type = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    );
    let state = e.get(this, TESDataHandler::ucGameSettingsLoadState);
    if state == 0 && record_type == FORM_TYPE_GMST {
        e.set(this, TESDataHandler::ucGameSettingsLoadState, 1);
    } else {
        let not_settings = record_type != FORM_TYPE_GMST;
        e.set(
            this,
            TESDataHandler::ucGameSettingsLoadState,
            not_settings as u8,
        );
        if not_settings {
            e.set(this, TESDataHandler::ucGameSettingsLoadState, 2);
        }
    }

    let mut check_form = true;
    if flag != 0 {
        let id = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_8ac0,
            crate::ai::fields::middle_high_process_get_face_skinned_node(e, crate::word_as(file))
        )
        .addr();
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4b40,
            crate::forms::tesform::id_in_low_range(e, crate::word_as(id))
        ) {
            check_form = false;
        }
    }
    if check_form {
        if form == 0 {
            let id = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_8ac0,
                crate::ai::fields::middle_high_process_get_face_skinned_node(
                    e,
                    crate::word_as(file)
                )
            )
            .addr();
            form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
        }
        if form != 0 {
            let mut wrong_type = false;
            if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != record_type {
                if record_type == FORM_TYPE_ARMO || record_type == FORM_TYPE_ARMA {
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != FORM_TYPE_ARMO
                        && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != FORM_TYPE_ARMA
                    {
                        wrong_type = true;
                    }
                } else {
                    wrong_type = true;
                }
            }
            if wrong_type {
                let table_entry = e.mem.u32(FORM_TYPE_NAME_TABLE + record_type * 12);
                let form_type_name = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_0e30,
                    crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                        e,
                        crate::word_as(form)
                    )
                ))
                .u32();
                let file_name = engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0089_1170,
                    crate::scene::frame::member_at_20(e, crate::word_as(file))
                );
                let id = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008d_8ac0,
                    crate::ai::fields::middle_high_process_get_face_skinned_node(
                        e,
                        crate::word_as(file)
                    )
                )
                .addr();
                e.call(
                    LOG_MESSAGE,
                    &args![
                        WRONG_TYPE_FORMAT,
                        id,
                        file_name,
                        form_type_name,
                        table_entry
                    ],
                );
                return false;
            }
        }
    }

    let mut partial = false;
    let has_masters = if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1c20,
        crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
    ) {
        let masters: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_4df0,
            crate::forms::fields::tesdatahandler_member_address_at_3ec(e, crate::word_as(file))
        ))
        .ptr();
        !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, masters))
    } else {
        true
    };
    if has_masters && form != 0 && e.vcall(form, FORM_VTABLE_IS_PARTIAL, &args![]).bool() {
        let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2270,
            crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
        ))
        .ptr();
        if e.mem.u32(header.addr() + 8) & RECORD_FLAG_PARTIAL != 0 {
            partial = true;
        }
    }
    if partial {
        match engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() {
            FORM_TYPE_CELL => e.set_global(LOADING_CELL, form),
            FORM_TYPE_WORLD_SPACE => e.set_global(LOADING_WORLD_SPACE, form),
            FORM_TYPE_TOPIC => e.set_global(LOADING_TOPIC, form),
            _ => {}
        }
        e.vcall(form, FORM_VTABLE_SET_FILE_HOOK, &args![file]);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4f50,
            crate::forms::tesform::set_file(e, crate::word_as(form), crate::word_as(file))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(form), false); words form, 0u32);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1d60,
            crate::forms::operations::tes_file_get_active(e, crate::word_as(file))
        ) {
            e.vcall(form, FORM_VTABLE_SET_ALTERED, &args![1u32]);
        }
        return true;
    }
    if form == 0 {
        let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2270,
            crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
        ))
        .ptr();
        if e.mem.u32(header.addr() + 8) & RECORD_FLAG_PARTIAL != 0 {
            let id = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_8ac0,
                crate::ai::fields::middle_high_process_get_face_skinned_node(
                    e,
                    crate::word_as(file)
                )
            )
            .addr();
            e.call(LOG_MESSAGE, &args![PARTIAL_FORM_FORMAT, id]);
            let owner = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_8ac0,
                crate::ai::fields::middle_high_process_get_face_skinned_node(
                    e,
                    crate::word_as(file)
                )
            )
            .addr()
                >> 24;
            let compile_index = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3250,
                crate::forms::records::get_tes_file_c_compile_index(e, crate::word_as(file))
            ) as u32;
            if owner != compile_index {
                return false;
            }
            e.call(LOG_MESSAGE, &args![PARTIAL_FORM_CLEARED_MESSAGE]);
            let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2270,
                crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
            ))
            .ptr();
            let flags = e.mem.u32(header.addr() + 8);
            e.mem
                .set_u32(header.addr() + 8, flags & !RECORD_FLAG_PARTIAL);
        }
    }
    if form != 0 {
        let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2270,
            crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
        ))
        .ptr();
        if e.mem.u32(header.addr() + 8) & RECORD_FLAG_DELETED == 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_3870,
                crate::forms::tesform::each_component_slot_1(e, crate::word_as(form))
            );
            e.vcall(form, FORM_VTABLE_BEFORE_LOAD, &args![]);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_3720,
                crate::forms::tesform::each_component_slot_0(e, crate::word_as(form))
            );
            e.vcall(form, FORM_VTABLE_AFTER_LOAD, &args![]);
        }
    }

    match record_type {
        FORM_TYPE_TES4 => {
            load_header_record(e, file);
            true
        }
        FORM_TYPE_GMST => {
            load_game_setting(e, file);
            true
        }
        FORM_TYPE_SKIL => {
            if form != 0 {
                let skill = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        0u32,
                        crate::word_as(FORM_TYPE_DESCRIPTOR),
                        crate::word_as(SKILL_TYPE_DESCRIPTOR),
                        0u32
                    )
                );
                if skill != 0 {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0061_7ea0,
                        crate::forms::entry_conditions::fld1_update_reset_tail(
                            e,
                            crate::word_as(skill)
                        )
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0046_01d0,
                        crate::forms::methods::tes_data_handler_load_form(
                            e,
                            crate::word_as(Ptr::<()>::new(skill)),
                            crate::word_as(file)
                        )
                    );
                }
            }
            true
        }
        FORM_TYPE_NAVI => load_nav_mesh_info_map(e, file, form),
        FORM_TYPE_CELL => load_cell(e, this, file, form),
        t if REFERENCE_FORM_TYPES.contains(&t) => {
            load_reference(e, this, file, record_type, form, allow_without_cell)
        }
        FORM_TYPE_WORLD_SPACE => {
            if form == 0 {
                let memory = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0xecu32)
                )
                .addr();
                let world_space = if memory == 0 {
                    0
                } else {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0058_2c20,
                        crate::forms::methods::create_form_of_type_construct(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .addr()
                };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(world_space)),
                        crate::word_as(file)
                    )
                );
                let world_spaces = this.at(TESDataHandler::listWorldSpaces);
                list_add_item(e, world_spaces.addr(), world_space);
                e.set_global(LOADING_WORLD_SPACE, world_space);
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(form)),
                        crate::word_as(file)
                    )
                );
                e.set_global(LOADING_WORLD_SPACE, form);
            }
            true
        }
        FORM_TYPE_LAND => {
            let cell = e.global::<u32>(LOADING_CELL);
            if cell != 0 {
                let mut land = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6fb0,
                    crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                        e,
                        crate::word_as(cell)
                    )
                )
                .addr();
                if land == 0 {
                    let memory = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, 0x2cu32)
                    )
                    .addr();
                    land = if memory == 0 {
                        0
                    } else {
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0053_3120,
                            crate::cell_refs::tesland::tes_object_land_tes_object_land(
                                e,
                                crate::word_as(memory)
                            )
                        )
                    };
                    let cell = e.global::<u32>(LOADING_CELL);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_40e0,
                        crate::cell_refs::tesland::tes_object_land_set_cell(
                            e,
                            crate::word_as(land),
                            crate::word_as(cell)
                        )
                    );
                    let cell = e.global::<u32>(LOADING_CELL);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_70a0,
                        crate::cell_refs::components::tes_object_cell_set_land(
                            e,
                            crate::word_as(cell),
                            crate::word_as(land)
                        )
                    );
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(land)),
                        crate::word_as(file)
                    )
                );
            }
            true
        }
        FORM_TYPE_NAV_MESH => load_nav_mesh(e, file, form),
        FORM_TYPE_TOPIC => {
            let scope = scope_enter(e, 0x35, 0x213b);
            if form == 0 {
                let memory = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x48u32)
                )
                .addr();
                let topic = if memory == 0 {
                    0
                } else {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0061_8580,
                        crate::forms::lifecycle::tes_form_construct(
                            e,
                            crate::word_as(memory),
                            0u32
                        )
                    )
                    .addr()
                };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(topic)),
                        crate::word_as(file)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1780,
                    crate::forms::lifecycle::tesdatahandler_query_topic_list_function(
                        e,
                        crate::word_as(this),
                        crate::word_as(topic)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(form)),
                        crate::word_as(file)
                    )
                );
            }
            scope_leave(e, scope);
            true
        }
        FORM_TYPE_TOPIC_INFO => {
            let scope = scope_enter(e, 0x35, 0x2152);
            let mut form = form;
            let existed = form != 0;
            if !existed {
                let memory = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x50u32)
                )
                .addr();
                form = if memory == 0 {
                    0
                } else {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0061_ccd0,
                        crate::forms::topic_info::construct(
                            e,
                            crate::word_as(memory),
                            crate::word_as(0u32)
                        )
                    )
                };
            }
            e.set_global(LOADING_TOPIC_INFO, form);
            let loaded = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_01d0,
                crate::forms::methods::tes_data_handler_load_form(
                    e,
                    crate::word_as(Ptr::<()>::new(form)),
                    crate::word_as(file)
                )
            );
            if !existed {
                let topic_info = e.global::<u32>(LOADING_TOPIC_INFO);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_17b0,
                    crate::forms::lifecycle::tesdatahandler_query_topic_info_list_function(
                        e,
                        crate::word_as(this),
                        crate::word_as(topic_info)
                    )
                );
            }
            scope_leave(e, scope);
            loaded != 0
        }
        FORM_TYPE_IDLE | FORM_TYPE_CAMERA_PATH => {
            if form == 0 {
                let created = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_5110,
                    crate::forms::plugin_loading::create_form_of_type(
                        e,
                        record_type.to_le_bytes()[0]
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(created),
                        crate::word_as(file)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(form)),
                        crate::word_as(file)
                    )
                );
            }
            true
        }
        FORM_TYPE_ACTOR_VALUE => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_01d0,
                crate::forms::methods::tes_data_handler_load_form(
                    e,
                    crate::word_as(Ptr::<()>::new(form)),
                    crate::word_as(file)
                )
            );
            true
        }
        FORM_TYPE_DEFAULT_OBJECTS => {
            let manager = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_d680,
                crate::forms::bgs_default_object_manager::instance(e)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_01d0,
                crate::forms::methods::tes_data_handler_load_form(
                    e,
                    crate::word_as(Ptr::<()>::new(manager)),
                    crate::word_as(file)
                )
            );
            true
        }
        t if is_generic_form_type(t) => {
            if form == 0 {
                let created = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_5110,
                    crate::forms::plugin_loading::create_form_of_type(
                        e,
                        record_type.to_le_bytes()[0]
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(created),
                        crate::word_as(file)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_03b0,
                    crate::forms::plugin_loading::add_form_to_data_handler(e, this, created)
                );
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01d0,
                    crate::forms::methods::tes_data_handler_load_form(
                        e,
                        crate::word_as(Ptr::<()>::new(form)),
                        crate::word_as(file)
                    )
                );
            }
            true
        }
        _ => load_other_record(e, this, file, record_type, form),
    }
}

fn load_reference(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    file: Ptr,
    record_type: u32,
    form: u32,
    allow_without_cell: u8,
) -> bool {
    let _ = this;
    if e.global::<u32>(LOADING_CELL) == 0 && allow_without_cell == 0 {
        return false;
    }
    let mut is_new = true;
    let reference;
    if form == 0 {
        reference = e
            .call(REFERENCE_CREATE, &args![record_type & 0xff, 1u32])
            .u32();
    } else {
        reference = form;
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let parent = e.vcall(reference + 0x18, 0, &args![]).u32();
        if parent == e.global::<u32>(LOADING_CELL) {
            is_new = false;
        } else if parent != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ca90, crate::cell_refs::scene_effects::tes_object_cell_remove_reference(e, crate::word_as(parent), crate::word_as(reference)); registers parent, reference);
        }
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_01d0,
        crate::forms::methods::tes_data_handler_load_form(
            e,
            crate::word_as(Ptr::<()>::new(reference)),
            crate::word_as(file)
        )
    ) == 0
    {
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) == 0 {
            e.call(REFERENCE_SET_BASE_TYPE, &args![reference, record_type]);
        }
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        ) != 0
        {
            let parent = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ca90, crate::cell_refs::scene_effects::tes_object_cell_remove_reference(e, crate::word_as(parent), crate::word_as(reference)); registers parent, reference);
        }
        let cell = e.global::<u32>(LOADING_CELL);
        if cell != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_16c0,
                crate::cell_refs::cell_members::is_persistent(e, crate::word_as(cell))
            )
        {
            let extra_list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            );
            let cell = e.global::<u32>(LOADING_CELL);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d390,
                crate::extra_data::packages::set_persistent_cell(
                    e,
                    crate::word_as(extra_list),
                    crate::word_as(cell)
                )
            );
        } else {
            let cell = e.global::<u32>(LOADING_CELL);
            e.vcall(reference, REFERENCE_VTABLE_SET_CELL, &args![cell]);
        }
        let bad_forms = this.at(TESDataHandler::listBadForms).addr();
        e.with_stack(8, |e, slots| {
            e.mem.set_u32(slots.addr(), reference);
            let found = e
                .call(BAD_FORM_LIST_FIND, &args![bad_forms, slots, 0u32])
                .u32();
            if found == 0 {
                e.mem.set_u32(slots.addr() + 4, reference);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_00d0,
                    crate::scene::containers::list_add_head(
                        e,
                        crate::word_as(bad_forms),
                        crate::word_as(slots.addr() + 4)
                    )
                );
            }
        });
        is_new = false;
        let mobile = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(reference),
                0u32,
                crate::word_as(REFERENCE_TYPE_DESCRIPTOR),
                crate::word_as(MOBILE_OBJECT_TYPE_DESCRIPTOR),
                0u32
            )
        );
        if mobile != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_d470,
                crate::ai::process_lists::remove_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(mobile),
                    3u32
                )
            );
        }
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) != 0 {
        let flag_bit = {
            let parameters = args![];
            e.inline_helper().call(0x0046_9570, &parameters).bool()
        };
        if flag_bit {
            is_new = false;
        }
        if is_new {
            let cell = e.global::<u32>(LOADING_CELL);
            if cell != 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(cell), crate::word_as(reference), crate::word_as(0u32)); registers cell, reference, 0u32);
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_16c0,
                    crate::cell_refs::cell_members::is_persistent(e, crate::word_as(cell))
                ) {
                    let parent = engine_core::typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                    );
                    if parent != 0 {
                        let position = e.vcall(reference, REFERENCE_VTABLE_GET_POSITION, &args![]);
                        let world_space = engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_ddd0,
                            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
                        );
                        let moved_to = e
                            .call(
                                WORLD_GET_CELL_FROM_WORLD_COORD,
                                &args![world_space, position.u32()],
                            )
                            .u32();
                        if parent != moved_to {
                            if moved_to != 0 {
                                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(moved_to), crate::word_as(reference), crate::word_as(0u32)); registers moved_to, reference, 0u32);
                            } else {
                                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ca90, crate::cell_refs::scene_effects::tes_object_cell_remove_reference(e, crate::word_as(parent), crate::word_as(reference)); registers parent, reference);
                            }
                        }
                    }
                }
            }
            if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference)) {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                e.vcall(base, BASE_VTABLE_ADDED_TO_CELL, &args![]);
            }
        } else if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference)) {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            e.vcall(base, BASE_VTABLE_REMOVED_FROM_CELL, &args![]);
        }
        let save_load = e.global::<u32>(SAVE_LOAD_GAME_SINGLETON);
        if save_load != 0
            && engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            )
            && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
            )
            .addr()
                != 0
        {
            e.vcall(reference, REFERENCE_VTABLE_SET_EXTRA, &args![0u32, 1u32]);
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))
        ) {
            let version = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_94c0,
                crate::forms::fields::tesdatahandler_read_f32_at_3dc(e, crate::word_as(file))
            );
            if (version as f64) < e.global::<f64>(OLD_FILE_VERSION_LIMIT) {
                report_persistent_reference(e, file, reference);
                let flags = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, reference));
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_3550,
                    crate::cell_refs::extra_list::set_next(
                        e,
                        crate::word_as(reference),
                        crate::word_as(flags & 0xffff_fbff)
                    )
                );
            }
        }
    }
    true
}

fn log(e: &mut Engine, words: &[u32]) {
    e.call(LOG, words);
}

fn make_default_faction(e: &mut Engine, this: Ptr<TESDataHandler>) {
    let found = form_by_id_as(e, FACTION_FORM_ID, FACTION_TYPE_DESCRIPTOR_FOR_DEFAULTS).addr();
    e.set_global(FACTION_GLOBAL, found);
    if found != 0 {
        return;
    }
    let form = construct_reference(e, 0x4c, 0x005f_c680);
    e.set_global(FACTION_GLOBAL, form);
    name_new_form(e, form, FACTION_FORM_ID, 0x0101_9304);
    add_form_to_list(e, this, FACTION_LIST_ACCESSOR, form, FACTION_GLOBAL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bfc0,
        crate::forms::reactions::set_modifier(e, Ptr::new(form + 0x24), form, 0x64u32)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x005f_d460,
        crate::forms::record_values::tesfaction_update_rank_list(e, crate::word_as(form))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(form), true); words form, 1u32);
    finish_new_form(e, form);
}

fn make_default_form(e: &mut Engine, this: Ptr<TESDataHandler>, spec: &DefaultForm) {
    let found = if spec.descriptor != 0 {
        form_by_id_as(e, spec.id, spec.descriptor).addr()
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(spec.id))
        )
    };
    if spec.global != 0 {
        e.set_global(spec.global, found);
    }
    if found != 0 {
        return;
    }
    let form = construct_reference(e, spec.size, spec.constructor);
    if spec.global != 0 {
        e.set_global(spec.global, form);
    }
    name_new_form(e, form, spec.id, spec.editor_id);
    match spec.extra {
        Extra::None => {}
        Extra::SoundFile(offset, name) => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(form + offset),
                    crate::word_as(name)
                )
            );
        }
        Extra::Model(offset, path) => {
            e.vcall(form + offset, 0x18, &args![path]);
        }
        Extra::ModelIfEmpty(offset, path) => {
            let model_path = e.vcall(form + offset, 0x14, &args![]).u32();
            let empty = model_path == 0 || {
                let model_path = e.vcall(form + offset, 0x14, &args![]).u32();
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(model_path))
                ) == 0
            };
            if empty {
                e.vcall(form + offset, 0x18, &args![path]);
            }
        }
        Extra::WeaponByteZero => {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0046_dcc0, crate::forms::fields::tesdatahandler_write_u8_at_f4(e, crate::word_as(Ptr::<()>::new(form)), crate::word_as(0u8)); words Ptr::<()>::new(form), 0u8);
        }
    }
    match spec.listing {
        Listing::ObjectList => add_default_form_to_object_list(e, this, form),
        Listing::List(accessor) => add_form_to_list(e, this, accessor, form, spec.global),
    }
    finish_new_form(e, form);
}

fn make_global_value_form(e: &mut Engine, this: Ptr<TESDataHandler>, spec: &GlobalValueForm) {
    let found = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(spec.id))
    );
    if spec.global != 0 {
        e.set_global(spec.global, found);
    }
    if found != 0 {
        return;
    }
    let form = construct_reference(e, 0x28, GLOBAL_FORM_CONSTRUCT);
    if spec.global != 0 {
        e.set_global(spec.global, form);
    }
    name_new_form(e, form, spec.id, spec.editor_id);
    let value = match spec.value {
        GameValue::Memory(address) => e.global::<f32>(address),
        GameValue::One => 1.0f32,
        GameValue::Zero => 0.0f32,
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_dce0,
        crate::forms::fields::tesdatahandler_write_f32_at_24(
            e,
            crate::word_as(Ptr::<()>::new(form)),
            crate::word_as(value)
        )
    );
    add_form_to_list(e, this, GLOBAL_LIST_ACCESSOR, form, spec.global);

    if e.site(spec.site, &[]).is_none() {
        let editor_ids = e.global::<u32>(EDITOR_ID_MAP);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0200,
            crate::scene::string_maps::set_at(
                e,
                crate::word_as(editor_ids),
                crate::word_as(spec.editor_id),
                crate::word_as(form)
            )
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn make_simple_form(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    id: u32,
    size: u32,
    constructor: u32,
    editor_id: u32,
    step: Option<u32>,
    accessor: u32,
) {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    ) != 0
    {
        return;
    }
    let form = construct_reference(e, size, constructor);
    name_new_form(e, form, id, editor_id);
    if step == Some(CLIMATE_MAKE_DEFAULT) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_b0f0,
            super::climate_flora::default_climate(e, Ptr::new(form))
        );
    } else if let Some(step) = step {
        e.call(step, &args![form]);
    }
    add_form_to_list(e, this, accessor, form, 0);
}

fn masters_list(e: &mut Engine, this: Ptr<TESFile>) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4df0,
        crate::forms::fields::tesdatahandler_member_address_at_3ec(e, crate::word_as(this))
    )
    .addr()
}

fn modify_flags(e: &mut Engine, this: Ptr<TESFile>, set: u32, clear: u32) {
    let flags = e.get(this, TESFile::m_Flags);
    e.set(this, TESFile::m_Flags, (flags | set) & !clear);
}

fn move_world_space_to_head(e: &mut Engine, this: Ptr<TESDataHandler>) {
    let world_space = form_by_id_as(
        e,
        WORLD_SPACE_FORM_ID,
        WORLD_SPACE_TYPE_DESCRIPTOR_FOR_DEFAULTS,
    )
    .addr();
    if world_space == 0 {
        return;
    }
    let list = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(this))
    )
    .addr();
    if handler_list_item(e, list) == world_space {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), world_space);
        let list = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(this))
        )
        .addr();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
        let list = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(this))
        )
        .addr();
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn name_new_form(e: &mut Engine, form: u32, id: u32, editor_id: u32) {
    e.vcall(form, FORM_VTABLE_SLOT_128, &args![id, 1u32]);
    e.vcall(form, FORM_VTABLE_SET_EDITOR_ID, &args![editor_id]);
}

fn new_object(e: &mut Engine, size: u32, construct: u32, argument: Option<u32>) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return Ptr::NULL;
    }
    let object = match argument {
        Some(argument) => e.call(construct, &args![block, argument]),
        None => e.call(construct, &args![block]),
    };
    object.ptr()
}

fn open_with_scratch(
    e: &mut Engine,
    this: Ptr<TESFile>,
    directory: Ptr,
    file_name: Ptr,
    open_mode: u32,
    write_flag: u8,
    scratch: u32,
) -> bool {
    let path = scratch;
    let found = scratch + PATH_BUFFER_SIZE;
    let found_with_extension = found + FIND_DATA_SIZE;
    let mut open_mode = open_mode;
    if write_flag != 0 {
        open_mode = 1;
    }
    let remembered_path: Ptr = this.at(TESFile::m_Path).cast();
    let remembered_name: Ptr = this.at(TESFile::m_Filename).cast();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(directory)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(remembered_path),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(directory)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(file_name)
        )
    );

    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0047_0d56, &[this.addr(), file_name.addr()]);
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(remembered_name),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(file_name)
        )
    );

    if e.get(this, TESFile::m_pFile).is_null() {
        let handle = e.call(FIND_FIRST_FILE, &args![path, found]).u32();
        if handle == INVALID_HANDLE {
            e.call(LSTRCPY, &args![path, remembered_path]);
            let dot = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b9d0,
                crate::dispatch::forward::modelloader_forward_strchr(
                    e,
                    crate::word_as(remembered_name),
                    crate::word_as(0x2eu32)
                )
            )
            .addr();
            if dot != 0 {
                e.mem.set_u8(dot, 0);
                e.call(LSTRCAT, &args![path, remembered_name]);
                e.call(LSTRCAT, &args![path, TES_EXTENSION]);
                e.mem.set_u8(dot, b'.');
            } else {
                e.call(LSTRCAT, &args![path, remembered_name]);
                e.call(LSTRCAT, &args![path, TES_EXTENSION]);
            }
            let handle = e
                .call(FIND_FIRST_FILE, &args![path, found_with_extension])
                .u32();
            if handle == INVALID_HANDLE {
                e.set(this, TESFile::m_lastError, RETURN_CODE_NOT_FOUND);
            } else {
                e.set(this, TESFile::m_lastError, RETURN_CODE_FOUND_AS_TES);
                e.call(FIND_CLOSE, &args![handle]);
            }
            return false;
        }
        e.call(FIND_CLOSE, &args![handle]);
        let info = this.at(TESFile::m_FileInfo);
        if engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(
                e,
                crate::word_as(info),
                crate::word_as(found),
                crate::word_as(FIND_DATA_SIZE)
            )
        ) != 0
        {
            modify_flags(e, this, FLAG_FIND_DATA_CHANGED, 0);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(info),
                    crate::word_as(found),
                    crate::word_as(FIND_DATA_SIZE)
                )
            );
        }
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(BSFILE_SIZE))
        )
        .addr();
        let file = if block != 0 {
            let buffer_size = e.get(this, TESFile::m_uiBufferAllocSize);
            engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(block), crate::word_as(path), crate::word_as(open_mode), crate::word_as(buffer_size), 0u8); words block, path, open_mode, buffer_size, 0u32).addr()
        } else {
            0
        };
        e.set(this, TESFile::m_pFile, Ptr::new(file));
        if file == 0 {
            return false;
        }
        e.vcall(file, 0x20, &args![1u32, 0u32]);
        if !(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0089_05f0,
            crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(file))
        ) != 0)
        {
            let error_slot = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_85e3,
                crate::crt::math::errno(e)
            )
            .addr();
            let error = e.mem.u32(error_slot);
            if error == 2 {
                e.set(this, TESFile::m_lastError, RETURN_CODE_NOT_FOUND);
            } else if error == 0xd {
                e.set(this, TESFile::m_lastError, RETURN_CODE_FAILED_TO_WRITE);
            }
            return false;
        }
    }

    let file = e.get(this, TESFile::m_pFile);
    if (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0089_05f0,
        crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(file))
    ) != 0)
        && write_flag != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3880,
            crate::forms::fields::tesfile_return_false(e, crate::word_as(this))
        );
    }
    let file = e.get(this, TESFile::m_pFile);
    let size = e.vcall(file.addr(), 0x28, &args![]).u32();
    e.set(this, TESFile::m_filesize, size);
    if open_mode == 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_1e60,
            crate::forms::plugin_loading::check_first_header(e, this)
        );
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1f80, crate::forms::components::tes_file_tes_rewind(e, crate::word_as(this), crate::word_as((open_mode == 0) as u8)); words this, (open_mode == 0) as u8);
    let mut opened = true;
    if e.get(this, TESFile::m_currentchunkID) != CHUNK_ID_HEDR {
        let version = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_94c0,
            crate::forms::fields::tesdatahandler_read_f32_at_3dc(e, crate::word_as(this))
        );
        let expected: f64 = e.global(EXPECTED_HEADER_VERSION);
        if version as f64 != expected {
            let fallback: f32 = e.global(FALLBACK_HEADER_VERSION);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1110,
                crate::forms::methods::tesfile_set_file_header_info(
                    e,
                    crate::word_as(this),
                    crate::word_as(fallback)
                )
            );
            opened = typed_call!(
                crate::forms::FAMILY,
                0x0047_0ca0,
                crate::forms::plugin_loading::open_tes_file(
                    e, this, directory, file_name, open_mode, 0
                )
            );
        }
    }
    opened
}

#[allow(clippy::too_many_arguments)]
fn place_reference(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    base_form: u32,
    position: Ptr,
    rotation: Ptr,
    cell: u32,
    world_space: u32,
    reference: u32,
    persists: bool,
) {
    if e.vcall(reference, REFERENCE_VTABLE_SLOT_100, &args![])
        .bool()
    {
        let base = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(reference))
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_cdb0,
            crate::forms::actor_base_data::has_actor_template_again(e, crate::word_as(base + 0x30))
        ) {
            let base = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(reference))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_ce10,
                crate::forms::actor_base_data::apply_template(
                    e,
                    crate::word_as(base + 0x30),
                    crate::word_as(reference)
                )
            );
        }
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    if typed_call!(crate::save::FAMILY,0x0046_9860,crate::save::refs::is_created_id(e,this.cast(),id); inline)
    {
        e.vcall(reference, REFERENCE_VTABLE_SLOT_48, &args![0u32]);
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_53d0,
        crate::forms::operations::bgs_destructible_object_form_is_destructible(
            e,
            crate::word_as(base)
        )
    ) {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_46a0, crate::forms::tesform::set_destructible(e, crate::word_as(reference), true); words reference, 1u32);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(reference),
            crate::word_as(position)
        )
    );
    let rotation_x = e.mem.u32(rotation.addr());
    let rotation_y = e.mem.u32(rotation.addr() + 4);
    let rotation_z = e.mem.u32(rotation.addr() + 8);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5700,
        crate::cell_refs::components::tesobjectrefr_angle(
            e,
            crate::word_as(reference),
            crate::word_as(rotation_x),
            crate::word_as(rotation_y),
            crate::word_as(rotation_z)
        )
    );
    let target_cell = if world_space != 0 {
        let x = e.mem.u32(position.addr());
        let x = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
        ) >> 12;
        let y = e.mem.u32(position.addr() + 4);
        let y = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
        ) >> 12;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, crate::word_as(world_space), crate::word_as(x), crate::word_as(y)); registers world_space, x, y).u32()
    } else {
        cell
    };
    if target_cell == 0 {
        e.vcall(reference, REFERENCE_VTABLE_SLOT_1CC, &args![0u32, 0u32]);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(reference), 1u8); words reference, 1u32);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_7ff0,
            crate::cell_refs::operations::tes_world_space_add_persistent_ref(
                e,
                crate::word_as(world_space),
                crate::word_as(reference)
            )
        );
        return;
    }
    let tes = e.global::<u32>(TES_SINGLETON);
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(target_cell), 0u8); words tes, target_cell, 0u32)
    {
        let mut special = false;
        for word in SPECIAL_BASE_FORM_WORDS {
            if base_form == e.global::<u32>(word) {
                special = true;
                break;
            }
        }
        if special {
            let memory = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xacu32)
            );
            let object = if memory == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(memory), 0u32)
                )
                .addr()
            };
            e.vcall(reference, REFERENCE_VTABLE_SLOT_1CC, &args![object, 1u32]);
        }
        e.vcall(reference, REFERENCE_VTABLE_SET_CELL, &args![target_cell]);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(reference))
        ) != 0
        {
            let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(reference)
                )
            ))
            .u32();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_1440,
                crate::forms::inventory_stacks::collect_leveled_objects(e, crate::word_as(changes))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_1610,
                crate::forms::inventory_stacks::convert_container_objects(
                    e,
                    crate::word_as(changes)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_1960,
                crate::forms::inventory_stacks::collect_scripted_stacks(e, crate::word_as(changes))
            );
            if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_cde0,
                crate::extra_data::classes::list_at_is_empty(e, crate::word_as(changes))
            ) {
                let extra_list = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_aeb0,
                    crate::extra_data::setters::remove_container_changes(
                        e,
                        crate::word_as(extra_list)
                    )
                );
            }
        }
        e.vcall(reference, REFERENCE_VTABLE_SET_CELL, &args![0u32]);
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4c60, crate::cell_refs::refr_lifecycle::set_form_flag_100(e, crate::word_as(reference), 1u8); words reference, 1u32);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(target_cell), crate::word_as(reference), crate::word_as(0u32)); registers target_cell, reference, 0u32);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(reference), crate::word_as(persists as u32)); words reference, persists as u32);
    let node = e
        .vcall(reference, REFERENCE_VTABLE_SLOT_1D0, &args![])
        .u32();
    if node != 0 {
        let node_position = e
            .vcall(reference, REFERENCE_VTABLE_SLOT_1F4, &args![])
            .u32();
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(node_position)
            )
        );
        e.with_stack(0x24, |e, buffer| {
            let orientation = e
                .call(REFERENCE_GET_ORIENTATION, &args![reference, buffer])
                .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(orientation)
                )
            );
        });
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_bd00, crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, crate::word_as(node), crate::word_as(1u32)); registers node, 1u32);

        let scene = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00b5_eeb0,
            crate::cell_refs::lighting::add_object(e, crate::word_as(scene), crate::word_as(node))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
        e.with_stack(0x0c, |e, vector| {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(vector), crate::word_as(0u32), 0u8, 0u8); words vector, 0u32, 0u32, 0u32);
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(vector)));
        });
    }
}

fn print_collision_info(e: &mut Engine, check: &ModelCheck, model: u32, reference: u32) {
    let convex = check.frame + MODEL_FRAME_CONVEX_VERTICES;
    let triangles = check.frame + MODEL_FRAME_TRIANGLE_COLLECTIONS;
    e.mem.set_u32(convex, 0);
    e.mem.set_u32(triangles, 0);
    let scene = e
        .vcall(reference, REFERENCE_VTABLE_SLOT_1D0, &args![])
        .u32();
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_bd00,
        crate::env::collision::inspect_havok(
            e,
            crate::word_as(scene),
            crate::word_as(convex),
            crate::word_as(triangles)
        )
    );
    let size = e
        .call(BOUND_OBJECT_GET_BOUND_SIZE, &args![check.bound])
        .f32();
    let mut faces = 0i32;
    let tes = e.global::<u32>(TES_SINGLETON);
    if tes != 0 {
        let scene = e
            .vcall(reference, REFERENCE_VTABLE_SLOT_1D0, &args![])
            .u32();
        let node = if scene == 0 {
            0
        } else {
            e.vcall(scene, 0xc, &args![]).u32()
        };
        faces = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_6670, crate::cell_refs::tes::tes_get_face_count(e, crate::word_as(tes), crate::word_as(node), 1u8); words tes, node, 1u32);
    }
    let convex_count = e.mem.i32(convex);
    let triangle_count = e.mem.i32(triangles);
    let model_path = e.vcall(model, 0x14, &args![]).u32();
    let size = size as f64;
    e.call(
        MESSAGE_OUTPUT,
        &args![
            COLLISION_INFO_FILE,
            MODEL_COLLISION_FORMAT,
            model_path,
            size,
            faces,
            convex_count,
            (x87_step(convex_count as f64) / size).value(),
            (x87_step(convex_count as f64) / faces as f64).value(),
            triangle_count,
            (x87_step(triangle_count as f64) / size).value(),
            (x87_step(triangle_count as f64) / faces as f64).value()
        ],
    );
}

fn register_loaded_form(e: &mut Engine, file: Ptr) {
    let save_load = e.global::<u32>(SAVE_LOAD_GAME_SINGLETON);
    if save_load != 0
        && engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        )
    {
        let count = e.global::<u32>(SAVE_RECORD_COUNTER).wrapping_add(1);
        e.set_global(SAVE_RECORD_COUNTER, count);
        if count & 0xff == 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0086_1ea0,
                crate::forms::record_streams::tes_invoke_get_tick_count_import(
                    e,
                    crate::word_as(save_load)
                )
            );
        }
        let id = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_8ac0,
            crate::ai::fields::middle_high_process_get_face_skinned_node(e, crate::word_as(file))
        )
        .addr();
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        if form != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0086_32a0,
                crate::forms::record_streams::tessaveloadgame_update_operator_new(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(form)
                )
            );
        }
    } else {
        if e.site(0x0046_79f8, &[]).is_some() {
            return;
        }
        let id = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_8ac0,
            crate::ai::fields::middle_high_process_get_face_skinned_node(e, crate::word_as(file))
        )
        .addr();
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        if form != 0 {
            let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
            if !editor_id_unregistered(form_type) {
                let editor_id = e.vcall(form, FORM_VTABLE_GET_EDITOR_ID, &args![]).u32();
                if editor_id != 0 && e.mem.u8(editor_id) != 0 {
                    let map = e.global::<u32>(EDITOR_ID_MAP);
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0047_0200,
                        crate::scene::string_maps::set_at(
                            e,
                            crate::word_as(map),
                            crate::word_as(editor_id),
                            crate::word_as(form)
                        )
                    );
                }
            }
        }
    }
}

fn remove_extra_from_entry(e: &mut Engine, entry: u32, extra: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), extra);
        let list = e.mem.u32(entry);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

fn replace_with_saved_file(e: &mut Engine, this: Ptr<TESFile>, scratch: u32) -> bool {
    let original = scratch;
    let temporary = scratch + PATH_BUFFER_SIZE;
    let path: Ptr = this.at(TESFile::m_Path).cast();
    let name: Ptr = this.at(TESFile::m_Filename).cast();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(original),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(path)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(original),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(name)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(temporary),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(path)
        )
    );
    let dot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b9d0,
        crate::dispatch::forward::modelloader_forward_strchr(
            e,
            crate::word_as(name),
            crate::word_as(0x2eu32)
        )
    )
    .addr();
    if dot != 0 {
        e.mem.set_u8(dot, 0);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(temporary),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(name)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(temporary),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(TES_EXTENSION)
            )
        );
        e.mem.set_u8(dot, b'.');
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(temporary),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(name)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(temporary),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(TES_EXTENSION)
            )
        );
    }
    let locked = e.get(this, TESFile::m_pLockedFile);
    e.vcall(locked.addr(), 0, &args![1u32]);
    e.set(this, TESFile::m_pLockedFile, Ptr::NULL);
    if engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f0b0,
        crate::archives::search_paths::system_file_delete(e, crate::word_as(original))
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1300,
            crate::forms::unplaced_members::set_load_error_seen(e)
        );
        e.set(this, TESFile::m_lastError, RETURN_CODE_FAILED_TO_WRITE);
        log(e, &args![MESSAGE_DELETE_FAILED, original, temporary]);
        return false;
    }
    if engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_862c,
        crate::crt::stdio_b::rename(e, crate::word_as(temporary), crate::word_as(original))
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1300,
            crate::forms::unplaced_members::set_load_error_seen(e)
        );
        e.set(this, TESFile::m_lastError, RETURN_CODE_FAILED_TO_WRITE);
        log(e, &args![MESSAGE_RENAME_FAILED, temporary]);
        return false;
    }
    true
}

fn report_missing_model(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    check: &ModelCheck,
    model: u32,
    prefix: u32,
    kind_name: u32,
) {
    let frame = check.frame;
    let path = frame + MODEL_FRAME_PATH;
    let drive = frame + MODEL_FRAME_DRIVE;
    let name = frame + MODEL_FRAME_NAME;
    let directory = frame + MODEL_FRAME_DIRECTORY;
    let extension = frame + MODEL_FRAME_EXTENSION;
    let model_path = e.vcall(model, 0x14, &args![]).u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2d40,
        crate::forms::components::tesdatahandler_query_split_path_s(
            e,
            crate::word_as(Ptr::<()>::new(model_path)),
            crate::word_as(Ptr::<()>::new(drive)),
            3u32,
            crate::word_as(Ptr::<()>::new(directory)),
            0x104u32,
            crate::word_as(Ptr::<()>::new(name)),
            0x200u32,
            crate::word_as(Ptr::<()>::new(extension)),
            0x100u32
        )
    );
    e.call(
        FORMAT_S,
        &args![path, 0x104u32, MODEL_X_PREFIX_FORMAT, name],
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(name),
            0x200u32,
            crate::word_as(path)
        )
    );
    e.call(
        FORMAT_S,
        &args![path, 0x104u32, MODEL_MESHES_FORMAT, directory],
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(directory),
            0x104u32,
            crate::word_as(path)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_e850,
        crate::dispatch::forward::tesdatahandler_forward_make_path_s(
            e,
            crate::word_as(Ptr::<()>::new(path)),
            0x104u32,
            crate::word_as(Ptr::<()>::new(drive)),
            crate::word_as(Ptr::<()>::new(directory)),
            crate::word_as(Ptr::<()>::new(name)),
            crate::word_as(Ptr::<()>::new(extension))
        )
    );
    if !file_exists(e, path) {
        let editor_id = e.vcall(check.form, FORM_VTABLE_SLOT_130, &args![]).u32();
        let model_path = e.vcall(model, 0x14, &args![]).u32();
        e.call(
            LOG_MESSAGE,
            &args![
                MODEL_NOT_FOUND_FORMAT,
                prefix,
                model_path,
                kind_name,
                editor_id
            ],
        );
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0046_f0c0,
            crate::forms::plugin_loading::check_for_ni_raw_image_data(e, this, path)
        );
    }
}

fn report_persistent_reference(e: &mut Engine, file: Ptr, reference: u32) {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let file_name = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(file))
    );
    let cell = e.global::<u32>(LOADING_CELL);
    let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
    let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c60,
        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
    ))
    .u32();
    let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c30,
        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
    ))
    .u32();
    let cell_editor_id = e.vcall(cell, FORM_VTABLE_GET_EDITOR_ID, &args![]).u32();
    let cell_editor_id = e
        .call(0x0046_4f30, &engine_core::args![cell_editor_id])
        .u32();
    let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
    let base_editor_id = e.vcall(base, FORM_VTABLE_GET_EDITOR_ID, &args![]).u32();
    let base_editor_id = e
        .call(0x0046_4f30, &engine_core::args![base_editor_id])
        .u32();
    let reference_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    e.call(
        LOG_MESSAGE,
        &args![
            PERSISTENT_REFERENCE_FORMAT,
            reference_id,
            base_editor_id,
            base_id,
            cell_editor_id,
            x,
            y,
            cell_id,
            file_name
        ],
    );
}

fn report_set_file_pointer_failure(e: &mut Engine, format: u32) {
    e.with_stack(4, |e, text| {
        let error = e.call(GET_LAST_ERROR, &args![]).u32();
        e.call(
            FORMAT_MESSAGE,
            &args![0x1300u32, 0u32, error, 0x400u32, text, 0u32, 0u32],
        );
        let message = e.mem.u32(text.addr());
        log(e, &args![format, message]);
        e.call(LOCAL_FREE, &args![message]);
    });
}

fn save_skipped_group_type(form_type: u32) -> bool {
    matches!(
        form_type,
        0x03..=0x05 | 0x07 | 0x09..=0x17 | 0x1b..=0x1d | 0x20..=0x21 | 0x23..=0x27 | 0x2c..=0x2d | 0x2f..=0x31 | 0x33..=0x37 | 0x45..=0x46 | 0x48..=0x58 | 0x5b..=0x5c | 0x61 | 0x66 | 0x6f..=0x70
    )
}

fn scan_data_directory(e: &mut Engine, this: Ptr<TESDataHandler>, directory: Ptr, frame: u32) {
    let search_directory = frame + SCAN_SEARCH_DIRECTORY;
    let find_path = frame + SCAN_FIND_PATH;
    let find_data = frame + SCAN_FIND_DATA;
    let file_slot = frame + SCAN_FILE_SLOT;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(search_directory),
            0x104u32,
            crate::word_as(directory)
        )
    );

    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let file = handler_list_item(e, node);
        if file != 0 {
            if typed_call!(
                super::FAMILY,
                0x0047_1400,
                load_plugin_header(e, Ptr::new(file))
            ) != 0
            {
                engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            } else {
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1130,
                crate::forms::plugin_loading::close_tes(e, crate::word_as(file))
            );
        } else {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }

    for pass in 0..2u32 {
        e.call(LSTRCPY_A, &args![find_path, search_directory]);
        let pattern = if pass == 0 { PATTERN_ESM } else { PATTERN_ESP };
        e.call(LSTRCAT_A, &args![find_path, pattern]);
        let handle = e
            .call(FIND_FIRST_FILE_A, &args![find_path, find_data])
            .u32();
        if handle == HANDLER_INVALID_HANDLE {
            continue;
        }
        loop {
            let size_high = e.mem.u32(find_data + FIND_DATA_SIZE_HIGH);
            let size_low = e.mem.u32(find_data + FIND_DATA_SIZE_LOW);
            if size_high != 0 || size_low != 0 {
                let known = e
                    .call(GET_LIST_FILE, &args![this, find_data + FIND_DATA_FILE_NAME])
                    .u32();
                if known == 0 {
                    add_plugin_file(e, this, directory, frame);
                }
            }
            if e.call(FIND_NEXT_FILE_A, &args![handle, find_data]).u32() == 0 {
                break;
            }
        }
        e.call(HANDLER_FIND_CLOSE, &args![handle]);
    }

    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    let mut last = 0;
    while node != 0 && handler_list_item(e, node) != 0 {
        let file = handler_list_item(e, node);
        e.mem.set_u32(file_slot, file);
        let path: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2e80,
            crate::forms::fields::tesdatahandler_member_address_at_124(
                e,
                crate::word_as(Ptr::<()>::new(file))
            )
        ))
        .ptr();
        e.call(LSTRCPY_A, &args![find_path, path]);
        let name = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(file))
        );
        e.call(LSTRCAT_A, &args![find_path, name]);
        let handle = e
            .call(FIND_FIRST_FILE_A, &args![find_path, find_data])
            .u32();
        if handle == HANDLER_INVALID_HANDLE {
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) != 0 || last == 0 {
                engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            } else {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(last),
                        crate::word_as(file_slot)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, last));
            }
            if file != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01a0,
                    crate::forms::destroy::tesdatahandler_scalar_deleting_destructor(
                        e,
                        crate::word_as(Ptr::<()>::new(file)),
                        1u32
                    )
                );
            }
        } else {
            last = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            e.call(HANDLER_FIND_CLOSE, &args![handle]);
        }
    }

    let archive_path = frame + SCAN_ARCHIVE_PATH;
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6a20,
        crate::game_update::tes_helpers::file_finder_exist(
            e,
            crate::word_as(UPDATE_BSA),
            crate::word_as(archive_path),
            1u32,
            0xffff_ffffu32
        )
    ) != 0
    {
        engine_core::typed_call!(crate::archives::FAMILY, 0x00af_4be0, crate::archives::opening::open_archive(e, crate::word_as(UPDATE_BSA), crate::word_as(0u32), 0u8); words UPDATE_BSA, 0u32, 0u32);
    }

    let other_slot = frame + SCAN_OTHER_SLOT;
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let mut moved = false;
        let file = handler_list_item(e, node);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        ) {
            let files: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0045_dfc0,
                crate::forms::lifecycle::tesdatahandler_address_of_list_files(
                    e,
                    crate::word_as(this)
                )
            ))
            .ptr();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1870, crate::forms::plugin_loading::gen_index_table(e, crate::word_as(file), crate::word_as(files), 0u8); words file, files, 0u32);
            let mut index = 0;
            while index
                < engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1ad0,
                    crate::forms::operations::tesfile_query(e, crate::word_as(file))
                )
            {
                let master = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_1a10,
                    crate::forms::plugin_loading::get_index_file(
                        e,
                        crate::word_as(file),
                        crate::word_as(index + 1)
                    )
                )
                .addr();
                e.mem.set_u32(other_slot, master);
                if master != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x005f_65d0,
                        crate::forms::record_values::get_offset(
                            e,
                            crate::word_as(node),
                            crate::word_as(other_slot)
                        )
                    )
                {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(node),
                            crate::word_as(other_slot)
                        )
                    );
                    crate::forms::unplaced_a_005::prepend(e, node, other_slot);
                    moved = true;
                }
                index += 1;
            }
        }
        if !moved {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    )
    .addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let file = handler_list_item(e, node);
        let files: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_dfc0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
        ))
        .ptr();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1870, crate::forms::plugin_loading::gen_index_table(e, crate::word_as(file), crate::word_as(files), 0u8); words file, files, 0u32);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    {
        let parameters = args![this];
        e.inline_helper().call(0x0046_0360, &parameters);
    };
}

fn scan_file_for_cell(
    e: &mut Engine,
    file: u32,
    name: Ptr,
    out_x: Ptr,
    out_y: Ptr,
    world: &mut u32,
) -> bool {
    let file_ptr: Ptr = Ptr::new(file);
    let group_type: u32 = e.global(GROUP_TYPE_WORD);
    let world_type: u32 = e.global(WORLD_TYPE_WORD);
    let cell_type: u32 = e.global(CELL_TYPE_WORD);

    let mut form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2270,
        crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file_ptr))
    )
    .addr();
    let mut found_group = false;
    while form != 0 && !found_group {
        let advanced;
        if e.mem.u32(form) == group_type {
            if e.mem.u32(form + 0xc) == 0 && e.mem.u32(form + 8) == world_type {
                found_group = true;
                advanced = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2150,
                    crate::forms::component_queries::tes_file_next_form(
                        e,
                        crate::word_as(file),
                        crate::word_as(1u32)
                    )
                ; words file, 1u32))
                .bool();
            } else {
                advanced = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3660,
                    crate::forms::operations::tesfile_test_form_header_size(
                        e,
                        crate::word_as(file)
                    )
                );
            }
        } else {
            advanced = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2150,
                crate::forms::component_queries::tes_file_next_form(
                    e,
                    crate::word_as(file),
                    crate::word_as(1u32)
                )
            ; words file, 1u32))
            .bool();
        }
        form = if advanced {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2270,
                crate::forms::fields::tesdatahandler_member_address_at_240(
                    e,
                    crate::word_as(file_ptr)
                )
            )
            .addr()
        } else {
            0
        };
    }
    if !found_group {
        return false;
    }

    form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2270,
        crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file_ptr))
    )
    .addr();
    let mut found = false;
    while form != 0 && !found {
        let mut advanced = false;
        let record_type = e.mem.u32(form);
        if record_type == world_type {
            let mut form_id = e.mem.u32(form + 0xc);
            let owner_index = form_id >> 24;
            let mut owner = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1a10,
                crate::forms::plugin_loading::get_index_file(
                    e,
                    crate::word_as(file),
                    crate::word_as(owner_index + 1)
                )
            )
            .addr();
            if owner == 0 {
                owner = file;
            }
            form_id &= 0x00ff_ffff;
            let compile_index = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3250,
                crate::forms::records::get_tes_file_c_compile_index(e, crate::word_as(owner))
            ) as u32;
            form_id |= compile_index << 24;
            *world = form_by_id_as(e, form_id, WORLD_SPACE_TYPE_DESCRIPTOR).addr();
            advanced = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2150,
                crate::forms::component_queries::tes_file_next_form(
                    e,
                    crate::word_as(file),
                    crate::word_as(1u32)
                )
            ; words file, 1u32))
            .bool();
        } else if record_type == cell_type {
            let mut chunk = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            );
            if chunk == CHUNK_EDID {
                let size = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .wrapping_add(1);
                let buffer = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(size))
                )
                .addr();
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(0u32),
                        crate::word_as(size)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(buffer),
                        0u32
                    )
                );
                if e.call(STRING_COMPARE, &args![buffer, name]).i32() == 0 {
                    found = true;
                    while chunk != 0 {
                        if chunk == CHUNK_XCLC {
                            e.with_stack(12, |e, coordinates| {
                                engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0054_0720,
                                    crate::cell_refs::lifecycle::tesland_construct_2(
                                        e,
                                        crate::word_as(coordinates)
                                    )
                                );
                                engine_core::typed_call!(
                                    crate::crt::FAMILY,
                                    0x0040_3d30,
                                    crate::crt::mem::memset_wrapper(
                                        e,
                                        crate::word_as(coordinates),
                                        crate::word_as(0u32),
                                        12u32
                                    )
                                );
                                engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x0047_2890,
                                    crate::forms::plugin_loading::read_sized_chunk(
                                        e,
                                        crate::word_as(file),
                                        crate::word_as(coordinates),
                                        12u32
                                    )
                                );
                                if (engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x0040_1680,
                                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                                        e,
                                        crate::word_as(file)
                                    )
                                ) != 0)
                                {
                                    engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0046_2230,
                                        crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                                            e,
                                            crate::word_as(coordinates)
                                        )
                                    );
                                }
                                let x = e.mem.u32(coordinates.addr());
                                let y = e.mem.u32(coordinates.addr() + 4);
                                e.mem.set_u32(out_x.addr(), x);
                                e.mem.set_u32(out_y.addr(), y);
                            });
                            chunk = 0;
                        } else if engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0047_26f0,
                            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
                        ) {
                            chunk = engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x0047_26b0,
                                crate::forms::operations::tes_file_get_tes_chunk(
                                    e,
                                    crate::word_as(file)
                                )
                            );
                        } else {
                            chunk = 0;
                        }
                    }
                }
                engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
                );
            }
            advanced = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2150,
                crate::forms::component_queries::tes_file_next_form(
                    e,
                    crate::word_as(file),
                    crate::word_as(1u32)
                )
            ; words file, 1u32))
            .bool();
        } else if record_type == group_type {
            match e.mem.u32(form + 0xc) {
                0 => {
                    if e.mem.u32(form + 8) == world_type {
                        advanced = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2150,
                            crate::forms::component_queries::tes_file_next_form(
                                e,
                                crate::word_as(file),
                                crate::word_as(1u32)
                            )
                        ; words file, 1u32))
                        .bool();
                    } else {
                        let label = e.mem.u32(form + 8);
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_6890,
                            crate::forms::tesform::form_type_from_string(e, crate::word_as(label))
                        );
                    }
                }
                1 | 4 | 5 => {
                    advanced = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2150,
                        crate::forms::component_queries::tes_file_next_form(
                            e,
                            crate::word_as(file),
                            crate::word_as(1u32)
                        )
                    ; words file, 1u32))
                    .bool();
                }
                6 => {
                    advanced = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_3660,
                        crate::forms::operations::tesfile_test_form_header_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                }
                _ => {}
            }
        }
        form = if advanced {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2270,
                crate::forms::fields::tesdatahandler_member_address_at_240(
                    e,
                    crate::word_as(file_ptr)
                )
            )
            .addr()
        } else {
            0
        };
    }
    found
}

fn scope_enter(e: &mut Engine, kind: u32, line: u32) -> Ptr {
    let scope = Ptr::new(e.mem.alloc(4));
    engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(kind), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(line)); words scope, kind, 1u32, SOURCE_FILE, line);
    scope
}

fn seek(e: &mut Engine, file: Ptr, offset: u32) {
    let whence: u32 = e.global(SEEK_MODE);
    e.vcall(file.addr(), 0x14, &args![offset, whence]);
}

fn seek_from_end(e: &mut Engine, file: Ptr, offset: u32) {
    let whence: u32 = e.global(SEEK_FROM_END);
    e.vcall(file.addr(), 0x14, &args![offset, whence]);
}

fn setting_is_set(e: &mut Engine, setting: u32) -> bool {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(value) != 0
}

fn sort_list_by_name(e: &mut Engine, list: u32) {
    let count = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    );
    let mut pass = 0i32;
    while pass < count - 1 {
        let mut node = list;
        while node != 0 {
            if handler_list_item(e, node) == 0 {
                break;
            }
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            if next != 0 {
                let first = handler_list_item(e, node);
                let second = handler_list_item(e, next);
                if first != 0 && second != 0 {
                    let second_name = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_8da0,
                        crate::cell_refs::methods::mapmarkerdata_get_offset(
                            e,
                            crate::word_as(second + 0x18)
                        )
                    );
                    let first_name = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_8da0,
                        crate::cell_refs::methods::mapmarkerdata_get_offset(
                            e,
                            crate::word_as(first + 0x18)
                        )
                    );
                    if engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_fd30,
                        crate::dispatch::forward::tesdatahandler_forward_mbsicmp(
                            e,
                            crate::word_as(first_name),
                            crate::word_as(second_name)
                        )
                    ) > 0
                    {
                        e.with_stack(8, |e, slots| {
                            e.mem.set_u32(slots.addr(), first);
                            e.mem.set_u32(slots.addr() + 4, second);
                            engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0072_6c60,
                                crate::interface::small_units::fn_00726c60(
                                    e,
                                    crate::word_as(node),
                                    crate::word_as(slots.addr() + 4)
                                )
                            );
                            let next =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                            engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0072_6c60,
                                crate::interface::small_units::fn_00726c60(
                                    e,
                                    crate::word_as(next),
                                    slots.addr()
                                )
                            );
                        });
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        pass += 1;
    }
}

fn take_equipped_weapon_from_barter(e: &mut Engine, barter: u32, reference: u32, item: u32) {
    let mut count = 0i32;
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let extra = handler_list_item(e, node);
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8630,
            crate::extra_data::access::original_reference(e, crate::word_as(extra))
        ) != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8630,
                crate::extra_data::access::original_reference(e, crate::word_as(extra))
            ) == reference
        {
            count = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(extra))
            ) as i16 as i32;
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), extra);
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(slot)
                    )
                );
            });
            break;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let entry_count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
        .into_ret()
        .i32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(item),
            crate::word_as(entry_count.wrapping_sub(count))
        )
    );
    let remove = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
        .into_ret()
        .i32()
        <= 0
        || {
            let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            list == 0
                || {
                    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
                }
                || typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(item), 0u8); words item, 0u32)
        };
    if remove {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            let list = e.mem.u32(barter);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
        });
    }
}

// Typed from 0045d270
pub fn tes_data_handler(e: &mut Engine, this: Ptr<TESDataHandler>) -> Ptr<TESDataHandler> {
    for offset in (FIRST_LIST..=LAST_LIST).step_by(8) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.byte_add(offset)))
        );
    }
    let cells = this.at(TESDataHandler::arrayInteriorCells);
    engine_core::typed_call!(crate::scene::FAMILY, 0x0047_0040, crate::scene::containers::cell_primitive_array_new(e, crate::word_as(cells), crate::word_as(0u32), crate::word_as(1u32)); words cells, 0u32, 1u32);
    let addon_nodes = this.at(TESDataHandler::arrayAddonNodes);
    engine_core::typed_call!(crate::scene::FAMILY, 0x0047_00a0, crate::scene::containers::addon_node_primitive_array_new(e, crate::word_as(addon_nodes), crate::word_as(0u32), crate::word_as(1u32)); words addon_nodes, 0u32, 1u32);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(
            e,
            crate::word_as(this.at(TESDataHandler::listBadForms))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.at(TESDataHandler::listFiles))
        )
    );

    e.set(this, TESDataHandler::iNextID, 0x800);
    e.set(this, TESDataHandler::iNumCompile, 0);
    e.set(this, TESDataHandler::pActiveFile, Ptr::NULL);
    e.set(this, TESDataHandler::bMasterSave, false);
    e.set(this, TESDataHandler::bSaveLoadGame, false);
    e.set(this, TESDataHandler::bSaveLoad, false);
    e.set(this, TESDataHandler::bAutoSaving, false);
    e.set(this, TESDataHandler::bExportingPlugin, false);
    e.set(this, TESDataHandler::bClearingData, false);
    e.set(this, TESDataHandler::bHasDesiredFiles, true);
    e.set(this, TESDataHandler::bDontRemoveIDs, false);
    e.set(this, TESDataHandler::cDLCFlags, 0);
    e.set(this, TESDataHandler::ucGameSettingsLoadState, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.at(TESDataHandler::pFileIndex)),
            crate::word_as(0u32),
            crate::word_as(FILE_INDEX_BYTES)
        )
    );

    let object_list = new_object(e, 0x10, OBJECT_LIST_CONSTRUCT, Some(1));
    e.set(this, TESDataHandler::pObjectList, object_list);
    let region_list = new_object(e, 0x10, REGION_LIST_CONSTRUCT, Some(1));
    e.set(this, TESDataHandler::pRegionList, region_list);
    e.set(this, TESDataHandler::pBarterContainer, Ptr::NULL);
    e.set(this, TESDataHandler::pRecipeContainer, Ptr::NULL);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0055_9490, crate::forms::unplaced_a_005::creature_notes_misc::set_u16_at_0e(e, crate::word_as(cells), crate::word_as(100u32)); words cells, 100u32);
    let region_data_manager = new_object(e, 8, REGION_DATA_MANAGER_CONSTRUCT, None);
    e.set(
        this,
        TESDataHandler::pRegionDataManager,
        region_data_manager,
    );
    let idle_manager = new_object(e, 0x28, IDLE_MANAGER_CONSTRUCT, None);
    e.set_global(IDLE_MANAGER, idle_manager.addr());
    let camera_path_manager = new_object(e, 0x28, CAMERA_PATH_MANAGER_CONSTRUCT, None);
    e.set_global(CAMERA_PATH_MANAGER, camera_path_manager.addr());
    e.set(this, TESDataHandler::bCheckingModels, false);
    e.set(this, TESDataHandler::pCateyeMobileShader, Ptr::NULL);
    e.set(this, TESDataHandler::pSpotterShader, Ptr::NULL);
    e.set(this, TESDataHandler::pItemDetectedShader, Ptr::NULL);
    this
}

// Typed from 0045d970
pub fn destroy_handler(e: &mut Engine, this: Ptr<TESDataHandler>) {
    let barter_container = e.get(this, TESDataHandler::pBarterContainer);
    if !barter_container.is_null() {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_1920,
            crate::extra_data::objects::inventory_changes_delete(
                e,
                crate::word_as(barter_container),
                1u32
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfa0,
        crate::forms::operations::tesdatahandler_invoke_files_list_destroy(e, crate::word_as(this))
    );
    let object_list = e.get(this, TESDataHandler::pObjectList);
    if !object_list.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_df10,
            crate::forms::destroy::tes_object_list_scalar_deleting_destructor(
                e,
                crate::word_as(object_list),
                1u32
            )
        );
    }
    let region_list = e.get(this, TESDataHandler::pRegionList);
    if !region_list.is_null() {
        e.vcall(region_list.addr(), 0, &args![1u32]);
    }
    let region_data_manager = e.get(this, TESDataHandler::pRegionDataManager);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(region_data_manager))
    );
    let idle_manager: u32 = e.global(IDLE_MANAGER);
    if idle_manager != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_df40,
            crate::forms::destroy::tes_idle_manager_scalar_deleting_destructor(
                e,
                crate::word_as(Ptr::<()>::new(idle_manager)),
                1u32
            )
        );
    }
    e.set_global(IDLE_MANAGER, 0u32);
    let camera_path_manager: u32 = e.global(CAMERA_PATH_MANAGER);
    if camera_path_manager != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_df70,
            crate::forms::destroy::bgs_camera_path_manager_scalar_deleting_destructor(
                e,
                crate::word_as(Ptr::<()>::new(camera_path_manager)),
                1u32
            )
        );
    }
    e.set_global(CAMERA_PATH_MANAGER, 0u32);
    let all_forms: u32 = e.global(ALL_FORMS_MAP);
    if all_forms != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(e, crate::word_as(all_forms))
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(this.at(TESDataHandler::listFiles))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_da00,
        crate::cell_refs::cell_walks::visited_cells_drop(
            e,
            crate::word_as(this.at(TESDataHandler::listBadForms))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_d950,
        crate::dispatch::forward::tesdatahandler_forward_addon_node_array_destruct(
            e,
            crate::word_as(this.at(TESDataHandler::arrayAddonNodes).cast::<()>())
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_d930,
        crate::dispatch::forward::ni_t_primitive_array_forward_cell_array_destruct(
            e,
            crate::word_as(this.at(TESDataHandler::arrayInteriorCells).cast::<()>())
        )
    );
    for offset in (FIRST_LIST..=LAST_LIST).rev().step_by(8) {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(this.byte_add(offset)))
        );
    }
}

// Typed from 004603b0
pub fn add_form_to_data_handler(e: &mut Engine, this: Ptr<TESDataHandler>, form: Ptr) -> bool {
    if form.is_null() {
        return false;
    }
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    if let Some(list) = list_for_form_type(e, this, form_type) {
        list_add(e, list, form);
        return true;
    }
    match form_type {
        0x10 => {
            let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(FORM_TYPE_DESCRIPTOR),
                    crate::word_as(EFFECT_SETTING_TYPE_DESCRIPTOR),
                    0u32
                )
            ))
            .ptr::<()>();
            if !setting.is_null() {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_9060,
                    crate::magic::effect_processing::update_list_add(e, setting.addr())
                );
            }
            true
        }
        0x39 => {
            if engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(form))
            ) {
                let cells = this.at(TESDataHandler::arrayInteriorCells);
                let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(cells)); registers cells).u32();
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), form.addr());
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0047_0000,
                        crate::dispatch::misc_018::ni_t_array_set_at_grow(
                            e,
                            crate::word_as(cells),
                            crate::word_as(count),
                            crate::word_as(slot)
                        )
                    );
                });
            }
            true
        }
        0x3a | 0x3d | 0x3e | 0x3f | 0x40 | 0x69 => {
            add_reference_to_cell(e, this, form);
            true
        }
        0x58 => {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_1820,
                crate::forms::file_records::tes_data_handler_add_addon_node(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
            add_form_to_object_list(e, this, form)
        }
        _ => add_form_to_object_list(e, this, form),
    }
}

// Typed from 00461700
pub fn get_global(e: &mut Engine, this: Ptr<TESDataHandler>, name: Ptr) -> Ptr {
    let list = this.at(TESDataHandler::listGlobals);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        return Ptr::NULL;
    }
    let mut node = list.addr();
    while node != 0 {
        let item = handler_list_item(e, node);
        if item != 0 {
            let editor_id = e.vcall(item, FORM_VTABLE_GET_EDITOR_ID, &args![]).u32();
            if e.call(STRING_COMPARE, &args![editor_id, name]).i32() == 0 {
                return Ptr::new(item);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    Ptr::NULL
}

// Typed from 00461cf0
pub fn get_ext_cell_data_from_file_by_editor_id(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    name: Ptr,
    out_x: Ptr,
    out_y: Ptr,
) -> Ptr {
    let scope = scope_enter(e, 0x16, 0x1041);
    e.mem.set_u32(out_x.addr(), 0);
    e.mem.set_u32(out_y.addr(), 0);
    let mut result = 0;
    if !name.is_null() && e.mem.u8(name.addr()) != 0 {
        result = find_ext_cell_data(e, this, name, out_x, out_y);
    }
    scope_leave(e, scope);
    Ptr::new(result)
}

// Typed from 00462290
pub fn unload_cell(e: &mut Engine, _this: Ptr<TESDataHandler>, cell: Ptr) {
    engine_core::hitch::one(engine_core::hitch::Count::CellsUnloaded);
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::CellUnloadNs);
    if cell.is_null() || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, cell)) {
        return;
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ada0, crate::cell_refs::fields::modelloader_write_task_manager_flag(e, 1u8); words 1u32);
    let mut remembered = 0u8;
    let object: u32 = e.global(BGS_SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        remembered = {
            let parameters = args![Ptr::<()>::new(object), 0];
            e.inline_helper().call(0x0046_23f0, &parameters).u8()
        };
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_2bd0, crate::cell_refs::cell_state::tes_object_cell_detach(e, crate::word_as(cell), crate::word_as(1u32)); registers cell, 1u32);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_40a0,
        crate::ai::process_lists::remove_effects_of_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(cell)
        )
    );
    e.call(CELL_SET_BYTE_26, &args![cell, 1u32]);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_08b0,
        crate::cell_refs::cell_file::unload_temp_data(e, crate::word_as(cell))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_b750,
        crate::cell_refs::reference_updates::tesobjectcell_invoke_cell_prepare_unload(
            e,
            crate::word_as(cell)
        )
    );
    while engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_1620,
        crate::cell_refs::cell_members::lowest_process_middle_low(e, crate::word_as(cell))
    ) {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_1480, crate::cell_refs::cell_members::set_lowest_process_to_middle_low(e, crate::word_as(cell), 0u8); words cell, 0u32);
    }
    let handler: u32 = e.global(DATA_HANDLER_SINGLETON);
    if !(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
    ) != 0)
    {
        let player: u32 = e.global(PLAYER_SINGLETON);
        let resting = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_af40, crate::cell_refs::components::tesobjectcell_invoke_cell_reference_list(e, crate::word_as(cell), crate::word_as(!resting)); words cell, !resting);
    }
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        let land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_6d80,
            crate::cell_refs::tesland::tes_object_land_un_load_vertices(e, crate::word_as(land))
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6970,
        crate::cell_refs::reference_lifecycle::tesobjectcell_update_extra_list_get_type_1(
            e,
            crate::word_as(cell)
        )
    );
    engine_core::typed_call!(crate::ai::FAMILY, 0x0096_1f30, crate::ai::fields::playercharacter_write_u8_at_54(e, crate::word_as(cell), 0u8); words cell, 0u32);
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_5e00,
            crate::cell_refs::components::tes_world_space_un_load_cell(
                e,
                crate::word_as(world),
                crate::word_as(cell)
            )
        );
    }
    let object: u32 = e.global(BGS_SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        {
            let parameters = args![Ptr::<()>::new(object), remembered];
            e.inline_helper().call(0x0046_23f0, &parameters).u8()
        };
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ada0, crate::cell_refs::fields::modelloader_write_task_manager_flag(e, 0u8); words 0u32);
}

// Typed from 004624b0
pub fn append_master_file(e: &mut Engine, this: Ptr<TESDataHandler>, directory: Ptr) -> bool {
    let scope = scope_enter(e, 0x16, 0x1195);
    e.with_stack(SCAN_FRAME_SIZE, |e, frame| {
        scan_data_directory(e, this, directory, frame.addr());
    });
    scope_leave(e, scope);
    true
}

// Typed from 00464e50
pub fn clean_up_bad_forms(e: &mut Engine, this: Ptr<TESDataHandler>) {
    let list = this.at(TESDataHandler::listBadForms).addr();
    if !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(list))
    ) && e.global::<u8>(BAD_FORMS_FLAG) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1300,
            crate::forms::unplaced_members::set_load_error_seen(e)
        );
        e.call(LOG_MESSAGE, &args![INVALID_FORMS_MESSAGE]);
        return;
    }
    let was_clearing = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_0b40, crate::cell_refs::fields::tes_write_u8_at_61d(e, crate::word_as(this), 1u8); words this, 1u32);
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    e.with_stack(4, |e, position| {
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            let item_slot = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(position))
            );
            let form = e.mem.u32(item_slot);
            if form != 0 {
                e.vcall(form, FORM_VTABLE_DELETE, &args![1u32]);
            }
        }
    });
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9c30,
        crate::cell_refs::reference_updates::remove_all_update_m_ui_count(e, crate::word_as(list))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_0b40, crate::cell_refs::fields::tes_write_u8_at_61d(e, crate::word_as(this), crate::word_as(was_clearing as u32)); words this, was_clearing as u32);
}

// Typed from 00465110
pub fn create_form_of_type(e: &mut Engine, form_type: u8) -> Ptr {
    let scope = scope_enter(e, 0x30, 0x1c18);
    let mut form = 0u32;
    match FORM_CONSTRUCTORS
        .iter()
        .find(|row| row.0 == form_type)
        .copied()
    {
        None => {
            let name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_12b0, crate::forms::unplaced_members::form_type_name(e, crate::word_as(form_type as u32)); words form_type as u32);
            e.call(LOG_MESSAGE, &args![CREATE_UNKNOWN_FORM_FORMAT, name]);
        }
        Some((_, size, construct)) => {
            let allocator = if ALIGNED_FORM_TYPES.contains(&form_type) {
                ALIGNED_NEW
            } else {
                HANDLER_OPERATOR_NEW
            };

            let size = if form_type == FORM_TYPE_LIGHT
                && e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            {
                e.site(0x0046_5488, &[]).unwrap_or(size)
            } else {
                size
            };
            let memory = e.call(allocator, &args![size]).u32();
            let object = if memory == 0 {
                0
            } else if u32::from(form_type) == FORM_TYPE_ACTOR_VALUE {
                e.call(construct, &args![memory, 0xffff_ffffu32, 0u32])
                    .u32()
            } else if construct == 0x0052_65c0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_65c0,
                    crate::forms::unplaced_a_005::lighting_zone::lighting_template_construct(
                        e,
                        Ptr::new(memory)
                    )
                )
                .addr()
            } else {
                match construct {
                    IMAGE_SPACE_MODIFIER_CONSTRUCT => engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_b8f0,
                        super::image_modifier::construct(e, Ptr::new(memory))
                    )
                    .addr(),
                    0x0040_1a10 => engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1a10,
                        crate::forms::unplaced_a_001::hunger_stage_construct(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .into_ret()
                    .u32(),
                    0x0040_20f0 => engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_20f0,
                        crate::forms::unplaced_a_001::sleep_stage_construct(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .into_ret()
                    .u32(),
                    0x0040_2820 => engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_2820,
                        crate::forms::unplaced_a_001::alchemy_item_construct(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .into_ret()
                    .u32(),
                    _ => e.call(construct, &args![memory]).u32(),
                }
            };
            form = match form_type {
                0x22 if object != 0 => object + 0x14,
                0x26 if object != 0 => object + 0x0c,
                _ => object,
            };
        }
    }
    scope_leave(e, scope);
    Ptr::new(form)
}

// Typed from 00467780
pub fn load_file_records(e: &mut Engine, this: Ptr<TESDataHandler>, file: Ptr, first: u8) -> bool {
    if !engine_core::typed_call!(crate::forms::FAMILY, 0x0047_0c70, crate::forms::operations::tes_file_open_tes(e, crate::word_as(file), 0u32, 0u8); words file, 0u32, 0u32)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_a330,
            crate::forms::methods::tesdatahandler_invoke_warnings_file_name(
                e,
                crate::word_as(this),
                4u32
            )
        );
    }
    let mut result = true;
    let mut last_percent = 0i32;
    e.set_global(LOADING_CELL, 0u32);
    e.set_global(LOADING_WORLD_SPACE, 0u32);
    e.set_global(LOADING_TOPIC_INFO, 0u32);
    e.set(this, TESDataHandler::ucGameSettingsLoadState, 0);
    loop {
        let mut advance = true;
        let mut more = true;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
        ) == FORM_TYPE_GRUP
        {
            let header = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2270,
                crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
            ))
            .ptr();
            if !typed_call!(
                crate::forms::FAMILY,
                0x0046_95a0,
                crate::forms::plugin_loading::group_needs_check(e, this, file, header)
            ) {
                advance = false;
                if !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3660,
                    crate::forms::operations::tesfile_test_form_header_size(
                        e,
                        crate::word_as(file)
                    )
                ) {
                    more = false;
                }
            }
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
        ) == FORM_TYPE_TOFT
        {
            let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2270,
                crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
            ))
            .ptr();
            let id = e.mem.u32(header.addr() + 0xc);
            if id == 0xffff_ffff {
                advance = false;
                more = false;
            } else if id == 0xffff_fffe {
                let header: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_2270,
                    crate::forms::fields::tesdatahandler_member_address_at_240(
                        e,
                        crate::word_as(file)
                    )
                ))
                .ptr();
                let length = e.mem.u32(header.addr() + 4);
                let offset = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_7bb0,
                    crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))
                )
                .wrapping_add(0x18);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3d00,
                    crate::forms::fields::tesfile_return_true(
                        e,
                        crate::word_as(file),
                        crate::word_as(offset),
                        crate::word_as(length)
                    )
                );
                advance = false;
                more = false;
            } else if e.global::<u32>(LOADING_TOPIC_INFO) != 0 {
                let topic_info = e.global::<u32>(LOADING_TOPIC_INFO);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_9f50,
                    crate::forms::records::set_bgs_acoustic_space_e_env_type(
                        e,
                        crate::word_as(topic_info),
                        crate::word_as(id)
                    )
                );
            } else if e.global::<u32>(LOADING_WORLD_SPACE) != 0 {
                let offset = id
                    .wrapping_sub(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0046_7bb0,
                        crate::forms::fields::tesdatahandler_read_u32_at_264(
                            e,
                            crate::word_as(file)
                        )
                    ))
                    .wrapping_add(0x18);
                let world_space = e.global::<u32>(LOADING_WORLD_SPACE);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_57b0, crate::cell_refs::world_terrain::adjust_cell_offsets(e, crate::word_as(world_space), crate::word_as(file), crate::word_as(offset)); registers world_space, file, offset);
            } else if e.global::<u32>(LOADING_CELL) != 0 {
                let cell = e.global::<u32>(LOADING_CELL);
                if engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                ) {
                    let masters: Ptr =
                        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0046_4df0,
                            crate::forms::fields::tesdatahandler_member_address_at_3ec(
                                e,
                                crate::word_as(file)
                            )
                        ))
                        .ptr();
                    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, masters)) {
                        let cell = e.global::<u32>(LOADING_CELL);
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_de80,
                            crate::cell_refs::cell_members::set_interior_word_c0(
                                e,
                                crate::word_as(cell),
                                crate::word_as(id)
                            )
                        );
                    }
                }
            }
        } else if !typed_call!(
            crate::forms::FAMILY,
            0x0046_7bd0,
            crate::forms::plugin_loading::load_record_by_id(e, this, file, first, Ptr::NULL, 0)
        ) {
            result = false;
        } else {
            register_loaded_form(e, file);
        }

        let done = e.global::<u32>(LOAD_FORM_DONE).wrapping_add(1);
        e.set_global(LOAD_FORM_DONE, done);
        let total = e.global::<u32>(LOAD_FORM_TOTAL);
        let scale = e.global::<f64>(PERCENT_SCALE);
        let percent = e
            .call(FTOL2, &args![done as f64 / total as f64 * scale])
            .u32() as i32;
        if percent != last_percent {
            last_percent = percent;
            let name = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0089_1170,
                crate::scene::frame::member_at_20(e, crate::word_as(file))
            );
            e.with_stack(0x104, |e, buffer| {
                e.call(
                    FORMAT_S,
                    &args![buffer, 0x104u32, LOADING_FILES_FORMAT, percent, name],
                );
            });
        }
        if advance {
            more = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2150,
                crate::forms::component_queries::tes_file_next_form(
                    e,
                    crate::word_as(file),
                    crate::word_as(1u32)
                )
            ; words file, 1u32))
            .bool();
        }
        if !more {
            break;
        }
    }
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1130,
        crate::forms::plugin_loading::close_tes(e, crate::word_as(file))
    ) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_a330,
            crate::forms::methods::tesdatahandler_invoke_warnings_file_name(
                e,
                crate::word_as(this),
                4u32
            )
        );
    }
    result
}

// Typed from 00467bd0
pub fn load_record_by_id(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    file: Ptr,
    flag: u8,
    form: Ptr,
    allow_without_cell: u8,
) -> bool {
    let scope = scope_enter(e, 0x30, 0x1e99);
    let result = load_record(e, this, file, flag, form.addr(), allow_without_cell);
    scope_leave(e, scope);
    result
}

// Typed from 004695a0
pub fn group_needs_check(
    e: &mut Engine,
    _this: Ptr<TESDataHandler>,
    file: Ptr,
    header: Ptr,
) -> bool {
    let mut loaded = true;
    if !file.is_null()
        && !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        )
    {
        let save_load = e.global::<u32>(SAVE_LOAD_GAME_SINGLETON);
        if save_load == 0
            || !engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            )
        {
            return true;
        }
    }
    if !header.is_null() {
        let group_type = e.mem.u32(header.addr() + 0xc);
        if group_type >= 4 && (group_type <= 5 || group_type == 9) {
            loaded = false;
        }
        if loaded {
            let save_load = e.global::<u32>(SAVE_LOAD_GAME_SINGLETON);
            if save_load != 0
                && engine_core::typed_call!(
                    crate::draw::FAMILY,
                    0x0047_c850,
                    crate::draw::shapes::answers_false(e, crate::word_as(save_load))
                )
            {
                let label = e.mem.u32(header.addr() + 8);
                let form_type = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_6890,
                    crate::forms::tesform::form_type_from_string(e, crate::word_as(label))
                );
                if save_skipped_group_type(form_type) {
                    loaded = false;
                }
            }
        }
    }
    loaded
}

// Typed from 004698a0
#[allow(clippy::too_many_arguments)]
pub fn place_reference_in_world(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    base_form: u32,
    position: Ptr,
    rotation: Ptr,
    cell: u32,
    world_space: u32,
    existing: u32,
    extra_value: u32,
    extra_list_value: u32,
) -> u32 {
    let mut reference = 0u32;
    let mut cell = cell;
    let mut world_space = world_space;
    if cell != 0
        && !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
    {
        cell = 0;
    }
    if cell != 0 {
        world_space = 0;
    }
    if base_form != 0 && (cell != 0 || world_space != 0) {
        let persists;
        if existing != 0 {
            let mut persists_now = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(existing))
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(existing), 0u8); words existing, 0u32);
            let parent = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(existing))
            );
            if parent != 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ca90, crate::cell_refs::scene_effects::tes_object_cell_remove_reference(e, crate::word_as(parent), crate::word_as(existing)); registers parent, existing);
            }
            reference = existing;
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) == 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5690,
                    crate::cell_refs::operations::tes_object_refr_set_object_reference(
                        e,
                        crate::word_as(reference),
                        crate::word_as(base_form)
                    )
                );
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_5260,
                crate::cell_refs::refr_animation::must_ref_persist(e, crate::word_as(reference))
            ) {
                persists_now = true;
            }
            persists = persists_now;
        } else {
            match engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form)); registers base_form).u32() {
                FORM_TYPE_NPC => {
                    reference = construct_reference(e, 0x1c8, CHARACTER_CONSTRUCT);
                }
                FORM_TYPE_CREATURE => {
                    reference = construct_reference(e, 0x1c0, CREATURE_CONSTRUCT);
                }
                FORM_TYPE_PROJECTILE => {
                    return e
                        .call(
                            PLACE_PROJECTILE,
                            &args![this, base_form, position, rotation, cell, world_space],
                        )
                        .u32();
                }
                FORM_TYPE_EXPLOSION => {
                    return e
                        .call(
                            PLACE_EXPLOSION,
                            &args![this, base_form, position, rotation, cell, world_space],
                        )
                        .u32();
                }
                _ => {
                    reference = construct_reference(e, 0x68, REFERENCE_CONSTRUCT);
                }
            }
            if base_form == e.global::<u32>(PLACED_EXTRA_LIST_BASE_FORM) && extra_list_value != 0 {
                let extra_list = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0a60,
                    crate::extra_data::rooms::set_portal_word(
                        e,
                        crate::word_as(extra_list),
                        crate::word_as(0u32),
                        crate::word_as(extra_list_value)
                    )
                );
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5690,
                crate::cell_refs::operations::tes_object_refr_set_object_reference(
                    e,
                    crate::word_as(reference),
                    crate::word_as(base_form)
                )
            );
            if extra_value != 0 {
                let memory = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x10u32)
                )
                .addr();
                let extra = if memory == 0 {
                    0
                } else {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_faf0,
                        crate::extra_data::rooms::primitive_extra_new(
                            e,
                            crate::word_as(memory),
                            crate::word_as(extra_value)
                        )
                    )
                };
                let extra_list = engine_core::typed_call!(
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
                        crate::word_as(extra_list),
                        crate::word_as(extra)
                    )
                );
            }
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_4e00,
                crate::forms::fallout_shared::related_flagged(e, crate::word_as(reference))
            ) {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0056_4eb0, crate::forms::fallout_shared::set_flag_8000(e, crate::word_as(reference), 1u8); words reference, 1u32);
            }
            persists = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_5260,
                crate::cell_refs::refr_animation::must_ref_persist(e, crate::word_as(reference))
            );
            let light = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base_form),
                    0u32,
                    crate::word_as(BOUND_OBJECT_TYPE_DESCRIPTOR),
                    crate::word_as(LIGHT_OBJECT_TYPE_DESCRIPTOR),
                    0u32
                )
            );
            if light != 0 {
                let bit = e
                    .call(0x0046_a060, &engine_core::args![Ptr::<()>::new(light)])
                    .bool();
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4a70, crate::forms::tesform::set_fire_off(e, crate::word_as(reference), crate::word_as(bit as u32)); words reference, bit as u32);
            }
        }
        place_reference(
            e,
            this,
            base_form,
            position,
            rotation,
            cell,
            world_space,
            reference,
            persists,
        );
    }
    finish_placed_reference(e, reference, existing)
}

// Typed from 0046a370
pub fn generate_default_objects(e: &mut Engine, this: Ptr<TESDataHandler>) {
    let scope = scope_enter(e, 0x2f, 0x2a8f);
    for word in DEFAULT_OBJECT_GLOBALS {
        e.set_global(word, 0u32);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_f260,
        crate::forms::actorvalue::actor_value_register_actor_values(e)
    );
    let camera_path_manager = e.global::<u32>(CAMERA_PATH_MANAGER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_b850,
        crate::forms::bgscamerapathmanager::bgs_camera_path_manager_create_default_path(
            e,
            crate::word_as(camera_path_manager)
        )
    );
    for spec in &DEFAULT_FORMS_A {
        make_default_form(e, this, spec);
    }
    move_world_space_to_head(e, this);
    for spec in &DEFAULT_FORMS_B {
        make_default_form(e, this, spec);
    }
    make_default_faction(e, this);
    for spec in &DEFAULT_FORMS_C {
        make_default_form(e, this, spec);
    }
    for index in 0..FURNITURE_MARKER_COUNT {
        let id = FURNITURE_MARKER_FIRST_ID + index;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        ) == 0
        {
            let form = construct_reference(e, 0x58, 0x0051_b140);
            name_new_form(
                e,
                form,
                id,
                FURNITURE_MARKER_FIRST_NAME - FURNITURE_MARKER_NAME_STRIDE * index,
            );
            add_default_form_to_object_list(e, this, form);
            finish_new_form(e, form);
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_a040, crate::forms::unplaced_a_006::create_default_topics(e); registers );
    for spec in &GAME_VALUE_FORMS {
        make_global_value_form(e, this, spec);
    }
    for spec in &DEFAULT_FORMS_D {
        make_default_form(e, this, spec);
    }
    make_simple_form(
        e,
        this,
        0x15e,
        0x36c,
        WEATHER_CONSTRUCT,
        0x0101_8f44,
        Some(WEATHER_MAKE_DEFAULT),
        WEATHER_LIST_ACCESSOR,
    );
    make_simple_form(
        e,
        this,
        0x15f,
        0x58,
        CLIMATE_CONSTRUCT,
        0x0101_8f34,
        Some(CLIMATE_MAKE_DEFAULT),
        CLIMATE_LIST_ACCESSOR,
    );
    let sky = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_c8f0,
        crate::sky::state::set_climate(e, crate::word_as(sky), crate::word_as(0u32), true)
    );
    make_simple_form(
        e,
        this,
        0x163,
        0x24,
        LIST_FORM_CONSTRUCT,
        0x0101_8f24,
        None,
        LIST_FORM_LIST_ACCESSOR,
    );
    make_simple_form(
        e,
        this,
        0x165,
        0x24,
        LIST_FORM_CONSTRUCT,
        0x0101_8f14,
        None,
        LIST_FORM_LIST_ACCESSOR,
    );
    for (index, name) in HELP_MESSAGES {
        let form = construct_reference(e, 0x40, MESSAGE_FORM_CONSTRUCT);
        name_new_form(e, form, HELP_MESSAGE_FIRST_ID + index, name);
        add_form_to_list(e, this, MESSAGE_FORM_LIST_ACCESSOR, form, 0);
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, 0x160u32)
    ) == 0
    {
        for (id, name) in [(0x160u32, 0x0101_8d1cu32), (0x161, 0x0101_8d00)] {
            let form = construct_reference(e, 0xb0, IMAGE_SPACE_CONSTRUCT);
            name_new_form(e, form, id, name);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_b780,
                crate::forms::fallout_shared::set_image_space_defaults(e, crate::word_as(form))
            );
            add_form_to_list(e, this, IMAGE_SPACE_LIST_ACCESSOR, form, 0);
        }
    }
    for (id, name) in [
        (0x162u32, 0x0101_8cf8u32),
        (0x166, 0x0101_8ce8),
        (0x164, 0x0101_8cd0),
    ] {
        make_simple_form(
            e,
            this,
            id,
            0x730,
            IMAGE_SPACE_MODIFIER_CONSTRUCT,
            name,
            Some(IMAGE_SPACE_MODIFIER_STEP),
            IMAGE_SPACE_MODIFIER_LIST_ACCESSOR,
        );
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_ca50,
        crate::magic::methods::generate_magic_defaults(e)
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, 0x14au32)
    ) == 0
    {
        let form = construct_reference(e, 0xb0, SCRIPT_EFFECT_CONSTRUCT);
        name_new_form(e, form, 0x14a, 0x0101_2dec);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_9100,
            crate::forms::lifecycle::tessoundfile_set_sound_file(
                e,
                crate::word_as(form + 0x38),
                engine_core::Ptr::new(0x0101_2dfc)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_9060,
            crate::magic::effect_processing::update_list_add(e, form)
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_3600,
        crate::forms::actor_forms::tes_sound_generate_default_objects(e)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0058_ea10, crate::forms::impact_records::retain_default_impact_set(e); registers );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9570,
        crate::forms::bgs_equip_type::generate_default_menu_icons(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_53a0,
        crate::forms::bgsbodypartdata::bgs_body_part_data_generate_default_body_part_data(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00593140,
        crate::forms::forms_016::bgs_texture_set_create_null_texture_set(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_6340,
        crate::forms::bgs_encounter_zone::create_no_zone(e)
    );
    make_simple_form(
        e,
        this,
        0x3d,
        0x108,
        COMBAT_STYLE_CONSTRUCT,
        0x0101_8cbc,
        None,
        COMBAT_STYLE_LIST_ACCESSOR,
    );
    make_global_value_form(
        e,
        this,
        &GlobalValueForm {
            id: 0x63,
            site: 0x0046_dc77,
            editor_id: 0x0101_8cb0,
            value: GameValue::Zero,
            global: PLAY_CREDITS_GLOBAL,
        },
    );
    let manager = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_d680,
        crate::forms::bgs_default_object_manager::instance(e)
    );
    e.vcall(manager, DEFAULT_OBJECT_MANAGER_VTABLE_FINISH, &args![]);
    scope_leave(e, scope);
}

// Typed from 0046ddb0
pub fn check_models(e: &mut Engine, this: Ptr<TESDataHandler>, load_all: u8) {
    if setting_is_set(e, SETTING_SKIP_MODEL_CHECK) {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_e880, crate::forms::lifecycle::tesdatahandler_set_b_checking_models(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    if setting_is_set(e, SETTING_LOAD_MODELS) {
        let menu = e.global::<u32>(MODEL_CHECK_MENU);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(menu))
        );
    }
    if setting_is_set(e, SETTING_PRINT_COLLISION_INFO) {
        e.call(
            MESSAGE_OUTPUT,
            &args![COLLISION_INFO_FILE, COLLISION_INFO_HEADER],
        );
    }
    let object_list = e.get(this, TESDataHandler::pObjectList);
    let mut node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object_list));
    let mut counter = 0i32;
    e.with_stack(MODEL_FRAME_SIZE, |e, frame| {
        while node != 0 {
            check_model_object(e, this, load_all != 0, node, frame.addr(), &mut counter);
            node = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, node));
        }
    });
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_e880, crate::forms::lifecycle::tesdatahandler_set_b_checking_models(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
}

// Typed from 0046e910
pub fn check_textures_recurse(e: &mut Engine, this: Ptr<TESDataHandler>, node: u32, path: u32) {
    if node == 0 {
        return;
    }
    if e.vcall(node, 0x1c, &args![]).u32() != 0 {
        let alpha = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(node),
                crate::word_as(3u32)
            )
        );
        let property = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(node),
                crate::word_as(5u32)
            )
        );
        let texturing = Ptr::<()>::new(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(TEXTURING_PROPERTY_RTTI),
                crate::word_as(property)
            )
        ));
        if texturing.is_null() {
            return;
        }
        let has_alpha = (alpha != 0) as u32;
        for name in [
            DETAIL_MAP_NAME,
            BUMP_MAP_NAME,
            GLOW_MAP_NAME,
            GLOSS_MAP_NAME,
            DARK_MAP_NAME,
        ] {
            let map = match name {
                DETAIL_MAP_NAME => typed_call!(
                    crate::forms::FAMILY,
                    0x0046_eb20,
                    crate::forms::components::tesdatahandler_get_u32(e, texturing.cast())
                ),
                BUMP_MAP_NAME => typed_call!(
                    crate::forms::FAMILY,
                    0x0046_eb80,
                    crate::forms::components::tesdatahandler_get_u32_4(e, texturing.cast())
                ),
                GLOW_MAP_NAME => typed_call!(
                    crate::forms::FAMILY,
                    0x0046_eb60,
                    crate::forms::components::tesdatahandler_get_u32_3(e, texturing.cast())
                ),
                GLOSS_MAP_NAME => typed_call!(
                    crate::forms::FAMILY,
                    0x0046_eb40,
                    crate::forms::components::tesdatahandler_get_u32_2(e, texturing.cast())
                ),
                DARK_MAP_NAME => typed_call!(
                    crate::forms::FAMILY,
                    0x0046_eb00,
                    crate::forms::components::tesdatahandler_get(e, texturing.cast())
                ),
                _ => unreachable!(),
            };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_e8e0,
                crate::forms::methods::tesdatahandler_invoke_texture_info(
                    e,
                    crate::word_as(this),
                    crate::word_as(map),
                    crate::word_as(node),
                    crate::word_as(name),
                    crate::word_as(path),
                    crate::word_as(has_alpha)
                )
            );
        }
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::forms::FAMILY,
                0x0046_ebd0,
                crate::forms::plugin_loading::decal_count(e, texturing)
            ) as u32
        {
            let map = e
                .call(0x0046_eba0, &engine_core::args![texturing, index])
                .u32();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_e8e0,
                crate::forms::methods::tesdatahandler_invoke_texture_info(
                    e,
                    crate::word_as(this),
                    crate::word_as(map),
                    crate::word_as(node),
                    crate::word_as(DECAL_MAP_NAME),
                    crate::word_as(path),
                    crate::word_as(has_alpha)
                )
            );
            index += 1;
        }
    } else if e.vcall(node, 0xc, &args![]).u32() != 0 {
        let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32();
        let mut index = 0u32;
        while index < count {
            let child = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
            )
            .addr();
            if child != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_e910,
                    crate::forms::plugin_loading::check_textures_recurse(e, this, child, path)
                );
            }
            index += 1;
        }
    }
}

// Typed from 0046ebd0
pub fn decal_count(e: &mut Engine, this: Ptr) -> u16 {
    crate::word_as(typed_call!(
        crate::forms::FAMILY,
        0x0046_ebf0,
        crate::forms::plugin_loading::masked_record_field(e, this, 0xff0, 4)
    ))
}

// Typed from 0046ebf0
pub fn masked_record_field(e: &mut Engine, this: Ptr, mask: u16, shift: u16) -> i32 {
    let word = e.mem.u16(this.addr() + 0x18);
    i32::from(word & mask) >> (shift & 0x1f)
}

// Typed from 0046ec10
pub fn check_icons(e: &mut Engine, _this: Ptr<TESDataHandler>) {
    if setting_is_set(e, SETTING_SKIP_ICON_CHECK) {
        return;
    }
    let all_forms = e.global::<u32>(ALL_FORMS_MAP);
    if all_forms == 0 {
        return;
    }
    e.with_stack(0x110, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let form_slot = frame.addr() + 8;
        let buffer = frame.addr() + 0xc;
        e.mem.set_u32(form_slot, 0);
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(all_forms))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(all_forms),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(form_slot)
                )
            );
            let form = e.mem.u32(form_slot);
            if form == 0 {
                continue;
            }
            let cast = |e: &mut Engine, target: u32| {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        0u32,
                        crate::word_as(FORM_TYPE_DESCRIPTOR),
                        crate::word_as(target),
                        0u32
                    )
                )
            };
            let icon = cast(e, ICON_TYPE_DESCRIPTOR);
            let texture = cast(e, TEXTURE_TYPE_DESCRIPTOR);
            let biped = cast(e, BIPED_MODEL_TYPE_DESCRIPTOR);
            if icon != 0 {
                check_form_icon(e, form, icon, buffer);
            } else if texture != 0 {
                check_form_texture(e, form, texture, buffer);
            } else if biped != 0 {
                check_biped_icon(e, form, biped, buffer);
            }
        }
    });
}

// Typed from 0046f0c0
pub fn check_for_ni_raw_image_data(e: &mut Engine, _this: Ptr<TESDataHandler>, path: u32) {
    let file = e
        .call(
            CREATE_FILE_A,
            &args![
                path,
                GENERIC_READ,
                1u32,
                0u32,
                OPEN_EXISTING,
                FILE_FLAGS_SEQUENTIAL_SCAN,
                0u32
            ],
        )
        .u32();
    if file == HANDLER_INVALID_HANDLE {
        return;
    }
    let size = e.call(GET_FILE_SIZE, &args![file, 0u32]).u32();
    if size != 0 {
        let buffer = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        let read = e.with_stack(4, |e, count| {
            e.call(READ_FILE, &args![file, buffer, size, count, 0u32]);
            e.mem.u32(count.addr())
        });
        if read == size && size > 0xf {
            let mut offset = 0u32;
            while offset < size - 0xf {
                let found = RAW_IMAGE_DATA_TAG
                    .iter()
                    .zip(0u32..)
                    .all(|(&byte, i)| e.mem.i8(buffer + offset + i) == byte as i8);
                if found {
                    e.call(LOG_MESSAGE, &args![RAW_IMAGE_DATA_FORMAT, path]);
                    break;
                }
                offset += 1;
            }
        }
    }
    e.call(CLOSE_HANDLE, &args![file]);
}

// Typed from 0046f310
pub fn create_barter_container(e: &mut Engine, this: Ptr<TESDataHandler>, reference: u32) {
    if e.get(this, TESDataHandler::pBarterContainer).is_null() {
        let container = new_object(e, 0x14, INVENTORY_CHANGES_CONSTRUCT, Some(0));
        e.set(this, TESDataHandler::pBarterContainer, container);
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_faf0,
            crate::forms::methods::tes_data_handler_clear_barter_container(e, crate::word_as(this))
        );
    }
    let barter = e.get(this, TESDataHandler::pBarterContainer).addr();
    let extra_list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let changes = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(extra_list))
    );
    if changes != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x004d_26d0, crate::forms::actor_inventory::copy_container_objects(e, crate::word_as(changes), crate::word_as(barter), crate::word_as(reference), crate::word_as(0u32)); registers changes, barter, reference, 0u32);
    }
    let extra_list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let merchant = e
        .call(EXTRA_GET_MERCHANT_CONTAINER, &args![extra_list])
        .u32();
    if merchant != 0 {
        let extra_list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(merchant)
            )
        );
        let mut changes = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8520,
            crate::extra_data::access::container_changes(e, crate::word_as(extra_list))
        );
        if changes == 0 {
            changes = new_object(e, 0x14, INVENTORY_CHANGES_CONSTRUCT, Some(merchant)).addr();
        } else {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004d_2480,
                crate::game_update::scripts::inventory_run_scripts(
                    e,
                    crate::word_as(changes),
                    crate::word_as(merchant)
                )
            );
        }
        let barter = e.get(this, TESDataHandler::pBarterContainer).addr();
        engine_core::typed_call!(crate::forms::FAMILY, 0x004d_26d0, crate::forms::actor_inventory::copy_container_objects(e, crate::word_as(changes), crate::word_as(barter), crate::word_as(merchant), crate::word_as(0u32)); registers changes, barter, merchant, 0u32);
    }
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    if cell == 0 {
        return;
    }
    let barter = e.get(this, TESDataHandler::pBarterContainer).addr();
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_b260, crate::cell_refs::scene_effects::copy_owned_references(e, crate::word_as(cell), crate::word_as(reference), crate::word_as(barter)); registers cell, reference, barter);
    if !e
        .vcall(reference, REFERENCE_VTABLE_SLOT_100, &args![])
        .bool()
    {
        return;
    }
    let mut node = e.mem.u32(barter);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            return;
        }
        let item = handler_list_item(e, node);
        let base = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == 0x29
            && engine_core::typed_call!(crate::ai::FAMILY, 0x008a_1710, crate::ai::actor_update::current_weapon(e, crate::word_as(reference))) != 0
        {
            let weapon = engine_core::typed_call!(crate::ai::FAMILY, 0x008a_1710, crate::ai::actor_update::current_weapon(e, crate::word_as(reference)));
            let ammo = e
                .call(WEAPON_GET_CURRENT_AMMO, &args![weapon, reference])
                .u32();
            if ammo == base {
                take_equipped_weapon_from_barter(e, barter, reference, item);
                return;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0046f640
pub fn remove_item_barter_container(
    e: &mut Engine,
    this: Ptr<TESDataHandler>,
    entry: u32,
    count: i32,
    reference: u32,
) {
    let mut count = count;
    let barter = e.get(this, TESDataHandler::pBarterContainer).addr();
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    let mut found = e
        .call(
            INVENTORY_CHANGES_GET_OBJECT_IN_LIST,
            &args![barter, form, 1u32, 0u32],
        )
        .u32();
    if found == 0 {
        return;
    }
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found));
    if node != 0 {
        handler_list_item(e, node);
    }
    let mut rebuilt = false;
    while count != 0 {
        let mut original = 0u32;
        let mut taken = 1i32;
        if node == 0 && rebuilt {
            return;
        }
        if node == 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_f310,
                crate::forms::plugin_loading::create_barter_container(e, this, reference)
            );
            rebuilt = true;
            let barter = e.get(this, TESDataHandler::pBarterContainer).addr();
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            found = e
                .call(
                    INVENTORY_CHANGES_GET_OBJECT_IN_LIST,
                    &args![barter, form, 1u32, 0u32],
                )
                .u32();
            if found == 0 {
                return;
            }
            node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found));
            if node != 0 {
                handler_list_item(e, node);
            }
            continue;
        }
        let extra = handler_list_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if extra != 0 {
            taken = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(extra))
            ) as i16 as i32;
            if taken > 0 {
                original = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8630,
                    crate::extra_data::access::original_reference(e, crate::word_as(extra))
                );
                if count >= taken {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8600,
                        crate::extra_data::access::remove_original_reference(
                            e,
                            crate::word_as(extra)
                        )
                    );
                }
                if count < taken {
                    taken = count;
                }
            } else {
                original = 0;
            }
        }
        if original == 0 {
            if node == 0 {
                count = 0;
            } else {
                handler_list_item(e, node);
            }
            continue;
        }

        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(original))
        ) == 0
        {
            let list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(original)
                )
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_aed0,
                crate::extra_data::setters::remove_ownership(e, crate::word_as(list))
            );
            let list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(original)
                )
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8600,
                crate::extra_data::access::remove_original_reference(e, crate::word_as(list))
            );
            let player = e.global::<u32>(PLAYER_SINGLETON);
            e.vcall(
                player,
                PLAYER_VTABLE_REMOVE_ITEM,
                &args![original, taken, 0u32],
            );
            remove_extra_from_entry(e, found, extra);
            node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found));
            if extra_is_plain(e, extra) && extra != 0 {
                e.vcall(extra, EXTRA_LIST_VTABLE_DELETE, &args![1u32]);
            }
        } else {
            let mut keep = 0u32;
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_fe20, crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra)))).u32() != 0
                && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_fe20, crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra)))).u32() != 1
                    || engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(extra), crate::word_as(0x24u32)); words extra, 0x24u32).addr() == 0)
            {
                keep = extra;
            }
            let player = e.global::<u32>(PLAYER_SINGLETON);
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, found));
            e.vcall(
                original,
                REFERENCE_VTABLE_REMOVE_ITEM,
                &args![entry_form, keep, taken, 0u32, 0u32, player, 0u32, 0u32, 1u32, 0u32],
            );
            let mut unlisted = true;
            let list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(original)
                )
            );
            let changes = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8520,
                crate::extra_data::access::container_changes(e, crate::word_as(list))
            );
            if changes != 0 {
                let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, found));
                if extra_is_listed(e, changes, entry_form, extra) {
                    unlisted = false;
                }
            }
            let player_list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(player)
                )
            );
            let changes = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8520,
                crate::extra_data::access::container_changes(e, crate::word_as(player_list))
            );
            if changes != 0 {
                let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, found));
                if extra_is_listed(e, changes, entry_form, extra) {
                    unlisted = false;
                }
            }
            if unlisted && extra != 0 && extra_is_plain(e, extra) {
                remove_extra_from_entry(e, found, extra);
                node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found));
                if extra != 0 {
                    e.vcall(extra, EXTRA_LIST_VTABLE_DELETE, &args![1u32]);
                }
            }
        }
        count = count.wrapping_sub(taken);
        if node != 0 {
            handler_list_item(e, node);
        }
    }
}

// Typed from 0046fb50
pub fn sort_classes_and_races(e: &mut Engine, this: Ptr<TESDataHandler>) {
    sort_list_by_name(e, this.at(TESDataHandler::listClasses).addr());
    sort_list_by_name(e, this.at(TESDataHandler::listRaces).addr());
}

// Typed from 0046fe10
pub fn count_low_bits(e: &mut Engine, this: Ptr) -> u32 {
    [1u8, 2, 4, 8]
        .iter()
        .filter(|&&mask| engine_core::typed_call!(crate::forms::FAMILY, 0x0046_fe90, crate::forms::methods::tesdatahandler_get(e, crate::word_as(this), crate::word_as(mask)); words this, mask))
        .fold(0, |count, _| count + 1)
}

// Typed from 0046feb0
pub fn is_dlc_package_name(e: &mut Engine, _this: Ptr<TESDataHandler>, name: u32) -> u32 {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    ) < 2
    {
        return 0;
    }
    let (package, length, number) = match e.mem.u8(name) {
        b'D' => (DEAD_MONEY_NAME, 9u32, 1u32),
        b'H' => (HONEST_HEARTS_NAME, 0xc, 2),
        b'L' => (LONESOME_ROAD_NAME, 0xc, 4),
        b'O' => (OLD_WORLD_BLUES_NAME, 0xc, 3),
        _ => return 0,
    };
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_64f0,
        crate::game_update::tes_helpers::strnicmp(
            e,
            crate::word_as(name),
            crate::word_as(package),
            crate::word_as(length)
        )
    ))
    .u32()
        == 0
    {
        number
    } else {
        0
    }
}

// Typed from 00470710
pub fn tes_file(
    e: &mut Engine,
    this: Ptr<TESFile>,
    directory: Ptr,
    file_name: Ptr,
    open_mode: u32,
) -> Ptr<TESFile> {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.at(TESFile::m_grouplist))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.at(TESFile::listMasters))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.at(TESFile::listMastersData))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.at(TESFile::cCreatedBy))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.at(TESFile::cSummary))
        )
    );
    e.set(this, TESFile::bCached, false);
    e.set(this, TESFile::bCloseFileOverride, false);

    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0047_079d, &[this.addr()]);
    }
    e.set(this, TESFile::pDecompressedFormBuffer, Ptr::NULL);
    e.set(this, TESFile::iDecompressedFormBufferSize, 0);
    e.set(this, TESFile::m_firstCellOffset, 0);
    e.set(this, TESFile::m_currCellOffset, 0);
    e.set(this, TESFile::m_pCurrCell, Ptr::NULL);
    e.set(this, TESFile::pThreadSafeParent, Ptr::NULL);
    e.set(this, TESFile::pThreadSafeFileMap, Ptr::NULL);
    e.set(this, TESFile::bMustEndianConvert, false);
    e.set(this, TESFile::m_lastError, 0);
    e.set(this, TESFile::m_filesize, 0);
    e.set(this, TESFile::m_fileoffset, 0);
    e.set(this, TESFile::m_formoffset, 0);
    e.set(this, TESFile::m_chunkoffset, 0);
    e.set(this, TESFile::m_Flags, 0);
    e.set(this, TESFile::m_pMasterPtrs, Ptr::NULL);
    e.set(this, TESFile::m_pLockedFile, Ptr::NULL);
    e.set(this, TESFile::m_pFile, Ptr::NULL);
    e.set(this, TESFile::iMasterCount, 0);
    e.set(this, TESFile::cCompileIndex, 0xff);
    e.set(this, TESFile::m_currRefOffset, 0);
    e.set(this, TESFile::m_saveformoffset, 0);
    e.set(this, TESFile::m_savechunkoffset, 0);
    e.set(this, TESFile::m_pBuffer, Ptr::NULL);
    let buffer_size: u32 = e.global(DEFAULT_BUFFER_SIZE);
    e.set(this, TESFile::m_uiBufferAllocSize, buffer_size);
    clear_current_form(e, this);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.at(TESFile::m_FileInfo)),
            crate::word_as(0i32),
            crate::word_as(FIND_DATA_SIZE)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x404)),
            crate::word_as(0i32),
            8u32
        )
    );
    e.set(this, TESFile::m_actualChunkSize, 0);
    e.set(this, TESFile::m_currentchunkID, 0);
    let header = this.at(TESFile::fileHeaderInfo);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(header), crate::word_as(0i32), 0xcu32)
    );
    e.set(header, FileHeader::iNextFormID, 0x800);
    let version: f32 = e.global(DEFAULT_HEADER_VERSION);
    e.set(header, FileHeader::fVersion, version);

    if typed_call!(
        crate::forms::FAMILY,
        0x0047_0ca0,
        crate::forms::plugin_loading::open_tes_file(e, this, directory, file_name, open_mode, 0)
    ) {
        let info = this.at(TESFile::m_FileInfo);
        let size_high = e.get(info, Win32FindData::nFileSizeHigh);
        let size_low = e.get(info, Win32FindData::nFileSizeLow);
        if (size_high != 0 || size_low != 0)
            && typed_call!(super::FAMILY, 0x0047_1400, load_plugin_header(e, this)) != 0
        {
            log(e, &args![MESSAGE_NOT_VALID_TES_FILE, file_name]);
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_1130,
            crate::forms::plugin_loading::close_tes(e, this)
        ) {
            log(e, &args![MESSAGE_CLOSE_FAILED, file_name]);
        }
    }
    this
}

// Typed from 004709f0
pub fn destroy_file(e: &mut Engine, this: Ptr<TESFile>) {
    e.set(this, TESFile::bCloseFileOverride, true);
    typed_call!(
        crate::forms::FAMILY,
        0x0047_1130,
        crate::forms::plugin_loading::close_tes(e, this)
    );
    let first = masters_list(e, this);
    delete_list_items(e, first);
    let list = masters_list(e, this);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let first = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_0b90,
        crate::forms::lifecycle::tesfile_address_of_list_masters_data(e, crate::word_as(this))
    )
    .addr();
    delete_list_items(e, first);
    let list: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_0b90,
        crate::forms::lifecycle::tesfile_address_of_list_masters_data(e, crate::word_as(this))
    ))
    .ptr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let buffer = e.get(this, TESFile::m_pBuffer);
    delete(e, buffer.addr());
    let master_pointers = e.get(this, TESFile::m_pMasterPtrs);
    delete(e, master_pointers.addr());
    e.set(this, TESFile::m_pMasterPtrs, Ptr::NULL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3d90,
        crate::forms::plugin_loading::unregister_file(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3a10,
        crate::forms::plugin_loading::destroy_thread_files(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.at(TESFile::cSummary)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.at(TESFile::cCreatedBy)))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(this.at(TESFile::listMastersData))
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.at(TESFile::listMasters)))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.at(TESFile::m_grouplist)))
    );
}

// Typed from 00470ca0
pub fn open_tes_file(
    e: &mut Engine,
    this: Ptr<TESFile>,
    directory: Ptr,
    file_name: Ptr,
    open_mode: u32,
    write_flag: u8,
) -> bool {
    if directory.is_null() || file_name.is_null() {
        return false;
    }

    let scratch = e.mem.alloc(PATH_BUFFER_SIZE + 2 * FIND_DATA_SIZE);
    let result = open_with_scratch(
        e, this, directory, file_name, open_mode, write_flag, scratch,
    );
    e.mem.free(scratch);
    result
}

// Typed from 00471130
pub fn close_tes(e: &mut Engine, this: Ptr<TESFile>) -> bool {
    let handler: u32 = e.global(DATA_HANDLER);
    if !e.get(this, TESFile::bCloseFileOverride)
        && handler != 0
        && engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
        ) == 0
    {
        return true;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_3830,
        crate::forms::file_records::tes_file_close_all_open_groups(e, crate::word_as(this))
    );
    let file = e.get(this, TESFile::m_pFile);
    if !file.is_null() {
        e.vcall(file.addr(), 0, &args![1u32]);
        e.set(this, TESFile::m_pFile, Ptr::NULL);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3960,
        crate::forms::methods::tesfile_clear(e, crate::word_as(this))
    );
    let locked = e.get(this, TESFile::m_pLockedFile);
    if locked.is_null() {
        return true;
    }
    let scratch = e.mem.alloc(2 * PATH_BUFFER_SIZE);
    let result = replace_with_saved_file(e, this, scratch);
    e.mem.free(scratch);
    result
}

// Typed from 00471870
pub fn gen_index_table(e: &mut Engine, this: Ptr<TESFile>, files: Ptr, report_missing: u8) -> bool {
    let mut master_node = masters_list(e, this);
    let count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1850,
        crate::forms::records::get_tes_file_i_master_count(e, crate::word_as(this))
    );
    let old_table = e.get(this, TESFile::m_pMasterPtrs);
    if !old_table.is_null() {
        delete(e, old_table.addr());
    }
    e.set(this, TESFile::m_pMasterPtrs, Ptr::NULL);
    if count == 0 {
        return true;
    }
    let bytes = if (count as u64 * 4) >> 32 != 0 {
        u32::MAX
    } else {
        count * 4
    };
    let table = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .addr();
    e.set(this, TESFile::m_pMasterPtrs, Ptr::new(table));
    let mut index = 0u32;
    let mut all_found = true;
    while master_node != 0 && list_item(e, master_node) != 0 {
        let mut file_node = files.addr();
        loop {
            if file_node == 0 || list_item(e, file_node) == 0 {
                break;
            }
            let file = list_item(e, file_node);
            let name = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0089_1170,
                crate::scene::frame::member_at_20(e, crate::word_as(file))
            );
            let master = list_item(e, master_node);
            if e.call(STRICMP, &args![master, name]).i32() == 0 {
                e.mem
                    .set_u32(table.wrapping_add(index.wrapping_mul(4)), file);
                break;
            }
            file_node = list_next(e, file_node);
            if file_node == 0 || list_item(e, file_node) == 0 {
                e.mem.set_u32(table.wrapping_add(index.wrapping_mul(4)), 0);
                if report_missing != 0 {
                    let missing = list_item(e, master_node);
                    log(e, &args![MESSAGE_MISSING_MASTER, missing]);
                }
                all_found = false;
            }
        }
        index += 1;
        master_node = list_next(e, master_node);
    }
    all_found
}

// Typed from 00471a10
pub fn get_index_file(e: &mut Engine, this: Ptr<TESFile>, index: u32) -> Ptr {
    if index
        > engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1850,
            crate::forms::records::get_tes_file_i_master_count(e, crate::word_as(this))
        )
    {
        return Ptr::NULL;
    }
    if index == 0 {
        return this.cast();
    }
    let table = e.get(this, TESFile::m_pMasterPtrs);
    if table.is_null() {
        return Ptr::NULL;
    }
    Ptr::new(
        e.mem.u32(
            table
                .addr()
                .wrapping_add(index.wrapping_mul(4))
                .wrapping_sub(4),
        ),
    )
}

// Typed from 00471a60
pub fn nth_master_name(e: &mut Engine, this: Ptr<TESFile>, position: u32) -> u32 {
    let mut node = masters_list(e, this);
    if list_item(e, node) == 0 {
        return 0;
    }
    let mut step = 1;
    while step < position {
        node = list_next(e, node);
        if node == 0 {
            return 0;
        }
        step += 1;
    }
    list_item(e, node)
}

// Typed from 00471af0
pub fn master_size_matches(e: &mut Engine, this: Ptr<TESFile>) -> bool {
    let mut name_node = masters_list(e, this);
    let mut data_node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_0b90,
        crate::forms::lifecycle::tesfile_address_of_list_masters_data(e, crate::word_as(this))
    )
    .addr();
    let mut changed = false;

    let path = e.mem.alloc(PATH_BUFFER_SIZE + FIND_DATA_SIZE);
    let found = Ptr::<Win32FindData>::new(path + PATH_BUFFER_SIZE);
    while name_node != 0
        && list_item(e, name_node) != 0
        && data_node != 0
        && list_item(e, data_node) != 0
    {
        let name = list_item(e, name_node);
        e.call(
            SNPRINTF,
            &args![path, PATH_BUFFER_SIZE, MASTER_PATH_FORMAT, name],
        );
        let recorded = list_item(e, data_node);
        let handle = e.call(FIND_FIRST_FILE, &args![path, found]).u32();
        let recorded_low = e.mem.u32(recorded);
        let recorded_high = e.mem.u32(recorded + 4);
        if handle == INVALID_HANDLE {
            if recorded_low != 0 || recorded_high != 0 {
                changed = true;
            }
        } else {
            e.call(FIND_CLOSE, &args![handle]);
            let low = e.get(found, Win32FindData::nFileSizeLow);
            let high = e.get(found, Win32FindData::nFileSizeHigh);
            if low != recorded_low || high != recorded_high {
                changed = true;
            }
        }
        name_node = list_next(e, name_node);
        data_node = list_next(e, data_node);
    }
    e.mem.free(path);
    changed
}

// Typed from 00471e60
pub fn check_first_header(e: &mut Engine, this: Ptr<TESFile>) {
    let file = e.get(this, TESFile::m_pFile);
    if file.is_null() {
        return;
    }
    seek(e, file, 0);
    clear_current_form(e, this);
    let form = this.at(TESFile::m_currentform);
    if engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0650,
        crate::archives::files::read_f(e, crate::word_as(file), crate::word_as(form), 0x18u32)
    ) == 0
    {
        return;
    }
    let tag: u32 = e.global(FIRST_HEADER_TAG);
    if e.get(form, Form::form) == tag {
        let stream = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1f70,
            crate::forms::fields::tesfile_read_stream_object(e)
        );
        let answer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x008d_0360, crate::cell_refs::answers_true(e, crate::word_as(stream)); registers stream).u8();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1e10, crate::forms::components::tesfile_clear_flag_bit_40(e, crate::word_as(this), crate::word_as(answer != 0)); words this, answer != 0);
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_0650,
            crate::forms::file_records::form_endian(e, form.cast())
        );
        if e.get(form, Form::form) == tag {
            let stream = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_1f70,
                crate::forms::fields::tesfile_read_stream_object(e)
            );
            let answer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x008d_0360, crate::cell_refs::answers_true(e, crate::word_as(stream)); registers stream).u8();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1e10, crate::forms::components::tesfile_clear_flag_bit_40(e, crate::word_as(this), crate::word_as(answer == 0)); words this, answer == 0);
        }
    }
    e.set(this, TESFile::bMustEndianConvert, false);
    let bit = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1de0,
        crate::forms::operations::tesfile_address_of_flag_bit_40(e, crate::word_as(this))
    ) as u8;
    let stream = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1f70,
        crate::forms::fields::tesfile_read_stream_object(e)
    );
    let answer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x008d_0360, crate::cell_refs::answers_true(e, crate::word_as(stream)); registers stream).u8();
    if bit != answer {
        e.set(this, TESFile::bMustEndianConvert, true);
    }
}

// Typed from 004721d0
pub fn advance_header(e: &mut Engine, this: Ptr<TESFile>) -> bool {
    let form = this.at(TESFile::m_currentform);
    let tag = e.get(form, Form::form);
    let header_size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0047_1840,
        crate::ai::fields::explosion_return_constant(e, crate::word_as(this))
    );
    let fileoffset = e.get(this, TESFile::m_fileoffset);
    if tag == e.global::<u32>(GROUP_HEADER_TAG) || tag == e.global::<u32>(OTHER_HEADER_ONLY_TAG) {
        e.set(
            this,
            TESFile::m_fileoffset,
            header_size.wrapping_add(fileoffset),
        );
    } else {
        let length = e.get(form, Form::length);
        e.set(
            this,
            TESFile::m_fileoffset,
            header_size.wrapping_add(length).wrapping_add(fileoffset),
        );
    }
    if e.get(this, TESFile::m_fileoffset) >= e.get(this, TESFile::m_filesize) {
        clear_current_form(e, this);
        return false;
    }
    let target = e.get(this, TESFile::m_fileoffset);
    let file = e.get(this, TESFile::m_pFile);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2380,
        crate::forms::fields::tesfile_read_u32_at_150(e, crate::word_as(file))
    ) != target
    {
        seek(e, file, target);
        let position = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2380,
            crate::forms::fields::tesfile_read_u32_at_150(e, crate::word_as(file))
        );
        e.set(this, TESFile::m_fileoffset, position);
    }
    if e.get(this, TESFile::m_fileoffset) == u32::MAX {
        report_set_file_pointer_failure(e, MESSAGE_NEXT_FORM_SEEK_FAILED);
        return false;
    }
    e.set(this, TESFile::m_formoffset, 0);
    e.set(this, TESFile::m_chunkoffset, 0);
    clear_current_form(e, this);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2620,
        crate::forms::operations::tes_file_get_tes_form_no_ret(e, crate::word_as(this))
    );
    if e.get(form, Form::form) == 0 {
        let name: Ptr = this.at(TESFile::m_Filename).cast();
        let offset = e.get(this, TESFile::m_fileoffset);
        log(e, &args![MESSAGE_NEXT_FORM_BAD_FORM, name, offset]);
        return false;
    }
    true
}

// Typed from 004723a0
pub fn set_offset(e: &mut Engine, this: Ptr<TESFile>, offset: u32) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3960,
        crate::forms::methods::tesfile_clear(e, crate::word_as(this))
    );
    e.set(this, TESFile::m_fileoffset, offset);
    if e.get(this, TESFile::m_fileoffset) >= e.get(this, TESFile::m_filesize) {
        clear_current_form(e, this);
        return false;
    }
    let target = e.get(this, TESFile::m_fileoffset);
    let file = e.get(this, TESFile::m_pFile);
    seek(e, file, target);
    let position = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_20a0,
        crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
    );
    e.set(this, TESFile::m_fileoffset, position);
    if position == u32::MAX {
        report_set_file_pointer_failure(e, MESSAGE_SET_OFFSET_SEEK_FAILED);
        return false;
    }
    e.set(this, TESFile::m_formoffset, 0);
    e.set(this, TESFile::m_chunkoffset, 0);
    clear_current_form(e, this);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(this))
    );
    true
}

// Typed from 004724f0
pub fn set_offset_chunk(e: &mut Engine, this: Ptr<TESFile>, offset: u32) -> bool {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2100,
        crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
    ) {
        log(e, &args![MESSAGE_SET_OFFSET_CHUNK_COMPRESSED]);
        return false;
    }
    let header_size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0047_1840,
        crate::ai::fields::explosion_return_constant(e, crate::word_as(this))
    );
    let inside = offset
        .wrapping_sub(e.get(this, TESFile::m_fileoffset))
        .wrapping_sub(header_size);
    e.set(this, TESFile::m_formoffset, inside);
    let form = this.at(TESFile::m_currentform);
    if inside >= e.get(form, Form::length) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20d0,
            crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
        );
        clear_current_form(e, this);
        return false;
    }
    let file = e.get(this, TESFile::m_pFile);
    seek(e, file, offset);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_20a0,
        crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
    ) == u32::MAX
    {
        report_set_file_pointer_failure(e, MESSAGE_SET_OFFSET_CHUNK_SEEK_FAILED);
        return false;
    }
    e.set(this, TESFile::m_chunkoffset, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_20d0,
        crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(this))
    );
    true
}

// Typed from 00472890
pub fn read_sized_chunk(e: &mut Engine, this: Ptr<TESFile>, buffer: Ptr, max_size: u32) -> bool {
    let chunk_size = e.get(this, TESFile::m_actualChunkSize);
    if chunk_size == 0 {
        return true;
    }
    let compressed = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2100,
        crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
    );
    if e.get(this, TESFile::m_chunkoffset) != 0 {
        if !compressed {
            let header_size = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0047_1840,
                crate::ai::fields::explosion_return_constant(e, crate::word_as(this))
            );
            let position = e
                .get(this, TESFile::m_fileoffset)
                .wrapping_add(header_size)
                .wrapping_add(e.get(this, TESFile::m_formoffset))
                .wrapping_add(6);
            let file = e.get(this, TESFile::m_pFile);
            seek(e, file, position);
        }
        e.set(this, TESFile::m_chunkoffset, 0);
    }
    if max_size != 0 && chunk_size > max_size {
        let wanted = max_size - 1;
        e.mem
            .set_u8(buffer.addr().wrapping_add(max_size).wrapping_sub(1), 0);
        if !compressed {
            let file = e.get(this, TESFile::m_pFile);
            let read = engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00b0_0650,
                crate::archives::files::read_f(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(wanted)
                )
            );
            e.set(this, TESFile::m_chunkoffset, read);
            if read != wanted {
                report_set_file_pointer_failure(e, MESSAGE_CHUNK_FIRST_READ_FAILED);
                return false;
            }
        } else {
            let offset = e.get(this, TESFile::m_formoffset).wrapping_add(6);
            let source = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3930,
                crate::forms::methods::tesfile_query_decompress_current_form(
                    e,
                    crate::word_as(this)
                )
            )
            .wrapping_add(offset);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(source),
                    crate::word_as(wanted)
                )
            );
            e.set(this, TESFile::m_chunkoffset, wanted);
        }

        let chunk_id = e.get(this, TESFile::m_currentchunkID);
        let form = this.at(TESFile::m_currentform);
        let form_tag = e.get(form, Form::form);
        let form_id = e.get(form, Form::iFormID);
        e.with_stack(0x10, |e, text| {
            e.mem.set_u32(text.addr(), chunk_id);
            e.mem.set_u8(text.addr() + 4, 0);
            e.mem.set_u32(text.addr() + 8, form_tag);
            e.mem.set_u8(text.addr() + 12, 0);
            log(
                e,
                &args![
                    MESSAGE_CHUNK_TOO_BIG,
                    chunk_size,
                    text,
                    text.addr() + 8,
                    form_id,
                    max_size,
                    buffer
                ],
            );
        });
        return true;
    }
    if !compressed {
        let file = e.get(this, TESFile::m_pFile);
        let read = engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_0650,
            crate::archives::files::read_f(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(chunk_size)
            )
        );
        e.set(this, TESFile::m_chunkoffset, read);
        if read != chunk_size {
            report_set_file_pointer_failure(e, MESSAGE_CHUNK_SECOND_READ_FAILED);
            return false;
        }
    } else {
        let offset = e.get(this, TESFile::m_formoffset).wrapping_add(6);
        let source = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3930,
            crate::forms::methods::tesfile_query_decompress_current_form(e, crate::word_as(this))
        )
        .wrapping_add(offset);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(source),
                crate::word_as(chunk_size)
            )
        );
        e.set(this, TESFile::m_chunkoffset, chunk_size);
    }
    true
}

// Typed from 00472d30
pub fn read_chunk_header(e: &mut Engine, this: Ptr<TESFile>) -> bool {
    e.with_stack(0x10, |e, header| {
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2100,
            crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
        ) {
            let file = e.get(this, TESFile::m_pFile);
            let read = engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00b0_0650,
                crate::archives::files::read_f(
                    e,
                    crate::word_as(file),
                    crate::word_as(header),
                    6u32
                )
            );
            if read != 6 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_20d0,
                    crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(
                        e,
                        crate::word_as(this)
                    )
                );
                return false;
            }
        } else {
            let offset = e.get(this, TESFile::m_formoffset);
            let buffer = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3930,
                crate::forms::methods::tesfile_query_decompress_current_form(
                    e,
                    crate::word_as(this)
                )
            );
            if buffer == 0
                || offset
                    >= engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0047_27d0,
                        crate::ai::movement::post_animation_actions(e, crate::word_as(this))
                    )
            {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_20d0,
                    crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(
                        e,
                        crate::word_as(this)
                    )
                );
                return false;
            }
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(header),
                    crate::word_as(buffer.wrapping_add(offset)),
                    6u32
                )
            );
        }
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(this))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_41e0,
                crate::extra_data::records::swap_word_short(e, crate::word_as(header))
            );
        }
        let id = e.mem.u32(header.addr());
        e.set(this, TESFile::m_currentchunkID, id);
        let size = e.mem.u16(header.addr() + 4) as u32;
        e.set(this, TESFile::m_actualChunkSize, size);
        if id == CHUNK_ID_XXXX {
            let real_size = header.byte_add(8);
            e.mem.set_u32(real_size.addr(), 0);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(e, this, real_size, 0)
            );
            if (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(this)
                )
            ) != 0)
            {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1080,
                    crate::crt::game_wrappers::swap_word_in_place(
                        e,
                        crate::word_as(real_size),
                        0u32
                    )
                );
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, crate::word_as(this))
            );
            let value = e.mem.u32(real_size.addr());
            e.set(this, TESFile::m_actualChunkSize, value);
        }
        true
    })
}

// Typed from 00472e60
pub fn start_form(e: &mut Engine, this: Ptr<TESFile>, form: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x0047_36c0,
        crate::forms::plugin_loading::start_and_end_groups_for_form(e, this, form)
    );
    let save = this.at(TESFile::m_saveform);
    let flags = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, form));
    e.set(save, Form::flags, flags & SAVED_FORM_FLAGS_MASK);
    let type_index = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    let tag = e.mem.u32(FORM_TAG_TABLE + type_index.wrapping_mul(12));
    e.set(save, Form::form, tag);
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    e.set(save, Form::iFormID, form_id);
    let version = crate::word_as::<u16>(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_0bb0,
        crate::forms::fields::tesfile_return_constant(e)
    ));
    e.set(save, Form::sFormVersion, version);
    e.set(save, Form::sVCVersion, 0);
    e.set(save, Form::iVersionControl, 0);
    e.set(save, Form::length, 0);
    let file = e.get(this, TESFile::m_pFile);
    seek_from_end(e, file, 0);
    let position = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_20a0,
        crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
    );
    e.set(this, TESFile::m_saveformoffset, position);
    e.set(this, TESFile::m_savechunkoffset, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0047_3110,
        crate::forms::plugin_loading::easy_write(e, this, save.addr(), 0x18)
    );
}

// Typed from 00473110
pub fn easy_write(e: &mut Engine, this: Ptr<TESFile>, data: u32, size: u32) -> u32 {
    if data != 0 {
        let file = e.get(this, TESFile::m_pFile);
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_3180,
            crate::forms::file_records::bs_file_update_bsfile_write(e, file, data, size)
        ) < size
        {
            let error_slot = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_85e3,
                crate::crt::math::errno(e)
            )
            .addr();
            let _error = e.mem.u32(error_slot);
            e.set(this, TESFile::m_lastError, RETURN_CODE_WRITE_ERROR);
            log(e, &args![MESSAGE_WRITE_ERROR]);
            return e.get(this, TESFile::m_lastError);
        }
    }
    e.set(this, TESFile::m_lastError, 0);
    e.get(this, TESFile::m_lastError)
}

// Typed from 00473270
pub fn destroy_item_list(e: &mut Engine, list: Ptr) {
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let item = list_item(e, list.addr());
        if item != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_01a0,
                crate::forms::destroy::tesdatahandler_scalar_deleting_destructor(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 004734d0
pub fn find_form(e: &mut Engine, this: Ptr<TESFile>, form: Ptr) -> bool {
    if form.is_null()
        || engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3640,
            crate::forms::lifecycle::tesfile_get_b_has_groups(e, crate::word_as(this))
        ) == 0
    {
        return false;
    }
    let file = e.get(this, TESFile::m_pFile);
    if file.is_null()
        || !(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0089_05f0,
            crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(file))
        ) != 0)
    {
        return false;
    }
    if e.vcall(form.addr(), 0x7c, &args![this]).bool() {
        return true;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1f80, crate::forms::components::tes_file_tes_rewind(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    let current = this.at(TESFile::m_currentform);
    while e.get(current, Form::form) == e.global::<u32>(FIRST_HEADER_TAG) {
        {
            let parameters = args![this, 1];
            e.inline_helper().call(0x0047_2150, &parameters).bool()
        };
    }
    let type_index = e.vcall(form.addr(), 0x8c, &args![]).u32();
    let wanted_tag = e.mem.u32(FORM_TAG_TABLE + type_index.wrapping_mul(12));
    let wanted_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    loop {
        let tag = e.get(current, Form::form);
        if tag == 0 {
            return false;
        }
        if tag == e.global::<u32>(GROUP_HEADER_TAG) {
            if e.vcall(form.addr(), 0x110, &args![current, 1u32, 0u32])
                .bool()
            {
                {
                    let parameters = args![this, 1];
                    e.inline_helper().call(0x0047_2150, &parameters).bool()
                };
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3660,
                    crate::forms::operations::tesfile_test_form_header_size(
                        e,
                        crate::word_as(this)
                    )
                );
            }
        } else if tag == wanted_tag && e.get(current, Form::iFormID) == wanted_id {
            return true;
        } else {
            {
                let parameters = args![this, 1];
                e.inline_helper().call(0x0047_2150, &parameters).bool()
            };
        }
    }
}

// Typed from 004736c0
pub fn start_and_end_groups_for_form(e: &mut Engine, this: Ptr<TESFile>, form: Ptr) {
    if form.is_null() || engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 1 {
        return;
    }
    let mut group;
    let mut outermost_refused = 0u32;
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_32f0,
        crate::forms::lifecycle::tesfile_address_of_m_grouplist(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        group = list_item(e, node);
        if group != 0
            && !e
                .vcall(form.addr(), 0x110, &args![group, 1u32, 1u32])
                .bool()
        {
            outermost_refused = group;
        }
        node = list_next(e, node);
    }
    if outermost_refused != 0 {
        group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_32d0,
            crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
        );
        while group != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_33a0,
                crate::forms::components::tes_file_end_group(e, crate::word_as(this))
            );
            if group == outermost_refused {
                group = 0;
            } else {
                group = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_32d0,
                    crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
                );
            }
        }
    }
    group = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_32d0,
        crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
    );
    loop {
        if group != 0
            && e.vcall(form.addr(), 0x110, &args![group, 0u32, 1u32])
                .bool()
        {
            return;
        }
        let made = e.with_stack(0x18, |e, header| {
            e.vcall(form.addr(), 0x114, &args![header, group]);
            if e.get(header.cast::<Form>(), Form::form) == e.global::<u32>(GROUP_HEADER_TAG) {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3310,
                    crate::forms::components::tes_file_start_group(
                        e,
                        crate::word_as(this),
                        crate::word_as(header)
                    )
                );
                true
            } else {
                false
            }
        });
        if !made {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let name = e.vcall(form.addr(), 0x130, &args![]).u32();
            let type_name = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_0e30,
                crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                    e,
                    crate::word_as(form)
                )
            ))
            .u32();
            log(
                e,
                &args![MESSAGE_CREATE_GROUP_FAILED, type_name, name, form_id],
            );
            return;
        }
        group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_32d0,
            crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
        );
    }
}

// Typed from 004738a0
pub fn is_file_version_too_high(e: &mut Engine, this: Ptr<TESFile>) -> bool {
    let version = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_94c0,
        crate::forms::fields::tesdatahandler_read_f32_at_3dc(e, crate::word_as(this))
    ) as f64;
    let highest: f64 = e.global(HIGHEST_HEADER_VERSION);
    if version > highest {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
        let name = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(this))
        );
        e.with_stack(PATH_BUFFER_SIZE, |e, text| {
            e.call(SPRINTF, &args![text, MESSAGE_VERSION_TOO_HIGH, name]);
            log(e, &args![text]);
        });
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
        true
    } else {
        false
    }
}

// Typed from 00473a10
pub fn destroy_thread_files(e: &mut Engine, this: Ptr<TESFile>) {
    let map = e.get(this, TESFile::pThreadSafeFileMap);
    if map.is_null() {
        return;
    }
    e.with_stack(12, |e, slots| {
        let position = slots;
        let key = slots.byte_add(4);
        let value = slots.byte_add(8);
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            e.mem.set_u32(key.addr(), 0);
            e.mem.set_u32(value.addr(), 0);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let file = e.mem.u32(value.addr());
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(file))
            );
            if file != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_01a0,
                    crate::forms::destroy::tesdatahandler_scalar_deleting_destructor(
                        e,
                        crate::word_as(file),
                        1u32
                    )
                );
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
    let map = e.get(this, TESFile::pThreadSafeFileMap);
    if !map.is_null() {
        e.vcall(map.addr(), 0, &args![1u32]);
    }
    e.set(this, TESFile::pThreadSafeFileMap, Ptr::NULL);
}

// Typed from 00473ae0
pub fn get_thread_safe_file_for_thread(
    e: &mut Engine,
    this: Ptr<TESFile>,
    thread: u32,
) -> Ptr<TESFile> {
    let mut copy = 0u32;
    let map = e.get(this, TESFile::pThreadSafeFileMap);
    if !map.is_null() {
        copy = e.with_stack(4, |e, slot| {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(map),
                    crate::word_as(thread),
                    crate::word_as(slot)
                )
            );
            e.mem.u32(slot.addr())
        });
    }
    if copy == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(TES_FILE_SIZE))
        )
        .addr();
        let created = if block != 0 {
            let name = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0089_1170,
                crate::scene::frame::member_at_20(e, crate::word_as(this))
            );
            let directory = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2e80,
                crate::forms::fields::tesdatahandler_member_address_at_124(e, crate::word_as(this))
            )
            .addr();
            typed_call!(
                crate::forms::FAMILY,
                0x0047_0710,
                crate::forms::plugin_loading::tes_file(
                    e,
                    Ptr::new(block),
                    Ptr::new(directory),
                    Ptr::new(name),
                    0
                )
            )
        } else {
            Ptr::NULL
        };
        let new_file = created;
        let master = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1c50, crate::forms::components::tesfile_clear(e, crate::word_as(new_file), crate::word_as(master)); words new_file, master);
        let compile_index = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3250,
            crate::forms::records::get_tes_file_c_compile_index(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3210, crate::forms::methods::tesfile_initialize_file_header_info(e, crate::word_as(new_file), crate::word_as(compile_index)); words new_file, compile_index);
        let handler: u32 = e.global(DATA_HANDLER);
        let table = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_dfc0,
            crate::forms::lifecycle::tesdatahandler_address_of_list_files(
                e,
                crate::word_as(handler)
            )
        )
        .addr();
        typed_call!(
            crate::forms::FAMILY,
            0x0047_1870,
            crate::forms::plugin_loading::gen_index_table(e, new_file, Ptr::new(table), 0)
        );
        {
            let parameters = args![new_file, this];
            e.inline_helper().call(0x0047_3cb0, &parameters);
        };
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_0c70, crate::forms::operations::tes_file_open_tes(e, crate::word_as(new_file), 0u32, crate::word_as(0u8)); words new_file, 0u32, 0u8);
        if e.get(this, TESFile::pThreadSafeFileMap).is_null() {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x10u32)
            )
            .addr();
            let table = if block != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_44a0,
                    crate::forms::operations::ni_t_pointer_map_construct(
                        e,
                        crate::word_as(block),
                        0x25u32
                    )
                )
                .addr()
            } else {
                0
            };
            e.set(this, TESFile::pThreadSafeFileMap, Ptr::new(table));
        }
        let map = e.get(this, TESFile::pThreadSafeFileMap);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(map),
                crate::word_as(thread),
                crate::word_as(new_file)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(new_file))
        );
        copy = new_file.addr();
    }
    Ptr::new(copy)
}

// Typed from 00473d90
pub fn unregister_file(e: &mut Engine, this: Ptr<TESFile>) {
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3d70,
        crate::forms::operations::tesfile_address_of_flag_registered(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3d20, crate::forms::components::tesfile_clear_flag_registered(e, crate::word_as(this), false); words this, false);
    let users = e.global::<u32>(GLOBAL_FILE_MAP_USERS).wrapping_sub(1);
    e.set_global(GLOBAL_FILE_MAP_USERS, users);
    if users == 0 {
        let map: u32 = e.global(GLOBAL_FILE_MAP);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
        );
        let map: u32 = e.global(GLOBAL_FILE_MAP);
        if map != 0 {
            e.vcall(map, 0, &args![1u32]);
        }
        e.set_global(GLOBAL_FILE_MAP, 0u32);
        return;
    }

    e.with_stack(0x20, |e, block| {
        let array = block.cast::<NiTArray>();
        let position = block.byte_add(0x10);
        let key = block.byte_add(0x14);
        let value = block.byte_add(0x18);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_4790,
            crate::forms::operations::tesfile_construct(e, crate::word_as(array), 100u32, 100u32)
        );
        let mut count = 0u32;
        let map: u32 = e.global(GLOBAL_FILE_MAP);
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            e.mem.set_u32(value.addr(), 0);
            e.mem.set_u32(key.addr(), 0);
            let map: u32 = e.global(GLOBAL_FILE_MAP);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            if e.mem.u32(value.addr()) == this.addr() {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0047_0000,
                    crate::dispatch::misc_018::ni_t_array_set_at_grow(
                        e,
                        crate::word_as(array),
                        crate::word_as(count),
                        crate::word_as(key)
                    )
                );
                count += 1;
            }
        }
        for index in 0..count {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            let removed_key = e.mem.u32(slot);
            let map: u32 = e.global(GLOBAL_FILE_MAP);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0040_5430,
                crate::ai::combat_threat_map::remove_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(removed_key)
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3f00,
            crate::forms::operations::tesfile_destruct(e, crate::word_as(array))
        );
    });
}

// Typed from 00473ff0
pub fn file_matches_key(e: &mut Engine, key: u32, file: Ptr<TESFile>) -> bool {
    let map: u32 = e.global(GLOBAL_FILE_MAP);
    if map == 0 || key == 0 {
        return true;
    }
    let (found, registered) = e.with_stack(4, |e, slot| {
        let found = (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(slot)
            )
        ) != 0);
        (found, e.mem.u32(slot.addr()))
    });
    if !found || registered == 0 {
        return true;
    }
    let mut expected = {
        let parameters = args![file];
        e.inline_helper()
            .call(0x0047_3c70, &parameters)
            .ptr::<TESFile>()
    }
    .addr();
    if expected == 0 {
        expected = file.addr();
    }
    registered == expected
}

// Typed from 00474060
pub fn get_file_for_temp_id(e: &mut Engine, key: u32) -> u32 {
    let map: u32 = e.global(GLOBAL_FILE_MAP);
    if map == 0 {
        return 0;
    }
    e.with_stack(4, |e, slot| {
        if (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(slot)
            )
        ) != 0)
        {
            e.mem.u32(slot.addr())
        } else {
            0
        }
    })
}

// Typed from 004740a0
pub fn decompress_current_form(e: &mut Engine, this: Ptr<TESFile>) {
    e.with_stack(8 + Z_STREAM_SIZE + INFLATE_STATE_SIZE, |e, block| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(block), crate::word_as(SCOPE_GUARD_KIND), 1u8, crate::word_as(SOURCE_FILE_NAME), crate::word_as(DECOMPRESS_LINE)); words block, SCOPE_GUARD_KIND, 1u32, SOURCE_FILE_NAME, DECOMPRESS_LINE);
        decompress_current_form_inner(e, this, block);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(block)));
    });
}

// Typed from 004717f0
pub fn swap_master_size(e: &mut Engine, value: Ptr, _unused: u32) {
    let low = e.mem.u32(value.addr());
    let high = e.mem.u32(value.addr() + 4);
    let result = e.call(0x00ec_3bf0, &args![low, high]);
    e.mem.set_u32(value.addr(), result.eax);
    e.mem.set_u32(value.addr() + 4, result.edx);
}

fn header_text(e: &mut Engine, file: Ptr<TESFile>, destination: Ptr) {
    let size = super::record_loaders::size_of_chunk(e, file.cast());
    e.with_stack(size, |e, buf| {
        super::record_loaders::read_sized(e, file.cast(), buf, 0x200);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(e, destination, buf, 0u32)
        );
    });
}
fn read_master(e: &mut Engine, file: Ptr<TESFile>, data: bool) {
    let size = if data {
        8
    } else {
        super::record_loaders::size_of_chunk(e, file.cast())
    };
    let block = super::models::allocate(e, size);
    super::record_loaders::read_sized(e, file.cast(), Ptr::new(block), if data { 8 } else { 0 });
    if data && super::record_loaders::convert_endian(e, file.cast()) {
        typed_call!(
            super::FAMILY,
            0x0047_17f0,
            swap_master_size(e, Ptr::new(block), 0u32)
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), block);
        let list = if data {
            typed_call!(
                super::FAMILY,
                0x0047_0b90,
                super::lifecycle::tesfile_address_of_list_masters_data(e, file.cast())
            )
        } else {
            typed_call!(
                super::FAMILY,
                0x0046_4df0,
                super::fields::tesdatahandler_member_address_at_3ec(e, file.cast())
            )
        };
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(e, list, slot)
        );
    });
    if !data {
        let count = e.get(file, TESFile::iMasterCount);
        e.set(file, TESFile::iMasterCount, count.wrapping_add(1));
    }
}
fn header_chunks(e: &mut Engine, file: Ptr<TESFile>) {
    loop {
        match &e.get(file, TESFile::m_currentchunkID).to_le_bytes() {
            b"HEDR" => {
                let header = file.at(TESFile::fileHeaderInfo);
                super::record_loaders::read_sized(e, file.cast(), header.cast(), 12);
                if super::record_loaders::convert_endian(e, file.cast()) {
                    typed_call!(
                        super::FAMILY,
                        0x005a_6b10,
                        super::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                            e,
                            header.cast()
                        )
                    );
                }
                let next = e.get(header, FileHeader::iNextFormID);
                if next < 0x800 {
                    e.set(header, FileHeader::iNextFormID, 0x800);
                }
                let index = e.get(file, TESFile::cCompileIndex);
                let next = e.get(header, FileHeader::iNextFormID);
                e.set(
                    header,
                    FileHeader::iNextFormID,
                    (u32::from(index) << 24) | (next & 0x00ff_ffff),
                );
            }
            b"CNAM" => header_text(e, file, file.at(TESFile::cCreatedBy).cast()),
            b"SNAM" => header_text(e, file, file.at(TESFile::cSummary).cast()),
            b"MAST" => read_master(e, file, false),
            b"DATA" => read_master(e, file, true),
            _ => {}
        }
        if !typed_call!(
            super::FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file.cast())
        ) {
            break;
        }
    }
}

fn rewind_header(e: &mut Engine, file: Ptr<TESFile>) {
    typed_call!(
        super::FAMILY,
        0x0047_1f80,
        super::components::tes_file_tes_rewind(e, file.cast(), 1u8)
    );
}

// Typed from 00471400
pub fn load_plugin_header(e: &mut Engine, file: Ptr<TESFile>) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0047_0bc0,
        super::inventory_updates::tesfile_update_list_remove_head(e, file.cast())
    );
    if e.get(file, TESFile::m_pFile).is_null() {
        let directory = file.at(TESFile::m_Path).cast();
        let name = file.at(TESFile::m_Filename).cast();
        if !typed_call!(
            super::FAMILY,
            0x0047_0ca0,
            open_tes_file(e, file, directory, name, 0u32, 0u8)
        ) {
            return 2;
        }
    } else {
        rewind_header(e, file);
    }
    let stream = e.get(file, TESFile::m_pFile);
    let size = e.vcall(stream.addr(), 0x28, &[]).u32();
    e.set(file, TESFile::m_filesize, size);
    let record = file.at(TESFile::m_currentform);
    if e.mem.u32(record.addr()) != e.global::<u32>(FIRST_HEADER_TAG) {
        return 0xb;
    }
    header_chunks(e, file);
    let source = e.mem.u32(record.addr() + 8);
    for bit in [1u32, 0x10, 0x80] {
        let flags = e.get(file, TESFile::m_Flags);
        e.set(file, TESFile::m_Flags, (flags & !bit) | (source & bit));
    }
    let index = e.get(file, TESFile::m_Flags) >> 24;
    typed_call!(
        super::FAMILY,
        0x0047_31c0,
        super::methods::tesfile_set_m_flags(e, file.cast(), index)
    );
    while typed_call!(
        super::FAMILY,
        0x0047_2660,
        super::operations::tes_file_get_tes_form(e, file.cast())
    ) == 1
    {
        typed_call!(
            super::FAMILY,
            0x0047_2150,
            super::component_queries::tes_file_next_form(e, file.cast(), 1u8)
        );
    }
    let kind = super::object_records::record_kind(e, file.cast());
    typed_call!(
        super::FAMILY,
        0x0047_1820,
        super::lifecycle::tes_file_set_b_has_groups(
            e,
            file.cast(),
            u8::from(matches!(kind, 0 | 2))
        )
    );
    rewind_header(e, file);
    0
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0047_1400, load_plugin_header(Ptr<TESFile>) -> u32),
        entry!(0x0047_17f0, swap_master_size(Ptr, u32)),
        entry!(
            0x0045_d270,
            tes_data_handler(Ptr<TESDataHandler>) -> Ptr<TESDataHandler>
        ),
        entry!(0x0045_d970, destroy_handler(Ptr<TESDataHandler>)),
        entry!(
            0x0046_03b0,
            add_form_to_data_handler(Ptr<TESDataHandler>, Ptr) -> bool
        ),
        entry!(0x0046_1700, get_global(Ptr<TESDataHandler>, Ptr) -> Ptr),
        entry!(
            0x0046_1cf0,
            get_ext_cell_data_from_file_by_editor_id(Ptr<TESDataHandler>, Ptr, Ptr, Ptr) -> Ptr
        ),
        entry!(0x0046_2290, unload_cell(Ptr<TESDataHandler>, Ptr)),
        entry!(
            0x0046_24b0,
            append_master_file(Ptr<TESDataHandler>, Ptr) -> bool
        ),
        entry!(0x0046_4e50, clean_up_bad_forms(Ptr<TESDataHandler>)),
        entry!(0x0046_5110, create_form_of_type(u8) -> Ptr),
        entry!(
            0x0046_7780,
            load_file_records(Ptr<TESDataHandler>, Ptr, u8) -> bool
        ),
        entry!(
            0x0046_7bd0,
            load_record_by_id(Ptr<TESDataHandler>, Ptr, u8, Ptr, u8) -> bool
        ),
        entry!(
            0x0046_95a0,
            group_needs_check(Ptr<TESDataHandler>, Ptr, Ptr) -> bool
        ),
        entry!(
            0x0046_98a0,
            place_reference_in_world(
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
        ),
        entry!(0x0046_a370, generate_default_objects(Ptr<TESDataHandler>)),
        entry!(0x0046_ddb0, check_models(Ptr<TESDataHandler>, u8)),
        entry!(
            0x0046_e910,
            check_textures_recurse(Ptr<TESDataHandler>, u32, u32)
        ),
        entry!(0x0046_ebd0, decal_count(Ptr) -> u16),
        entry!(0x0046_ebf0, masked_record_field(Ptr, u16, u16) -> i32),
        entry!(0x0046_ec10, check_icons(Ptr<TESDataHandler>)),
        entry!(
            0x0046_f0c0,
            check_for_ni_raw_image_data(Ptr<TESDataHandler>, u32)
        ),
        entry!(
            0x0046_f310,
            create_barter_container(Ptr<TESDataHandler>, u32)
        ),
        entry!(
            0x0046_f640,
            remove_item_barter_container(Ptr<TESDataHandler>, u32, i32, u32)
        ),
        entry!(0x0046_fb50, sort_classes_and_races(Ptr<TESDataHandler>)),
        entry!(0x0046_fe10, count_low_bits(Ptr) -> u32),
        entry!(
            0x0046_feb0,
            is_dlc_package_name(Ptr<TESDataHandler>, u32) -> u32
        ),
        entry!(
            0x0047_0710,
            tes_file(Ptr<TESFile>, Ptr, Ptr, u32) -> Ptr<TESFile>
        ),
        entry!(0x0047_09f0, destroy_file(Ptr<TESFile>)),
        entry!(
            0x0047_0ca0,
            open_tes_file(Ptr<TESFile>, Ptr, Ptr, u32, u8) -> bool
        ),
        entry!(0x0047_1130, close_tes(Ptr<TESFile>) -> bool),
        entry!(0x0047_1870, gen_index_table(Ptr<TESFile>, Ptr, u8) -> bool),
        entry!(0x0047_1a10, get_index_file(Ptr<TESFile>, u32) -> Ptr),
        entry!(0x0047_1a60, nth_master_name(Ptr<TESFile>, u32) -> u32),
        entry!(0x0047_1af0, master_size_matches(Ptr<TESFile>) -> bool),
        entry!(0x0047_1e60, check_first_header(Ptr<TESFile>)),
        entry!(0x0047_21d0, advance_header(Ptr<TESFile>) -> bool),
        entry!(0x0047_23a0, set_offset(Ptr<TESFile>, u32) -> bool),
        entry!(0x0047_24f0, set_offset_chunk(Ptr<TESFile>, u32) -> bool),
        entry!(
            0x0047_2890,
            read_sized_chunk(Ptr<TESFile>, Ptr, u32) -> bool
        ),
        entry!(0x0047_2d30, read_chunk_header(Ptr<TESFile>) -> bool),
        entry!(0x0047_2e60, start_form(Ptr<TESFile>, Ptr)),
        entry!(0x0047_3110, easy_write(Ptr<TESFile>, u32, u32) -> u32),
        entry!(0x0047_3270, destroy_item_list(Ptr)),
        entry!(0x0047_34d0, find_form(Ptr<TESFile>, Ptr) -> bool),
        entry!(
            0x0047_36c0,
            start_and_end_groups_for_form(Ptr<TESFile>, Ptr)
        ),
        entry!(0x0047_38a0, is_file_version_too_high(Ptr<TESFile>) -> bool),
        entry!(0x0047_3a10, destroy_thread_files(Ptr<TESFile>)),
        entry!(
            0x0047_3ae0,
            get_thread_safe_file_for_thread(Ptr<TESFile>, u32) -> Ptr<TESFile>
        ),
        entry!(0x0047_3d90, unregister_file(Ptr<TESFile>)),
        entry!(0x0047_3ff0, file_matches_key(u32, Ptr<TESFile>) -> bool),
        entry!(0x0047_4060, get_file_for_temp_id(u32) -> u32),
        entry!(0x0047_40a0, decompress_current_form(Ptr<TESFile>)),
    ]
}
