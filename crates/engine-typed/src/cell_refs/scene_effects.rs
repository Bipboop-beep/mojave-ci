//! Reference updates, extra records, image-space modifiers and primitive geometry.
use super::cell_file::form_id;
use super::components::{
    component_construct_base as construct_base, component_extra_list as extra_list_of,
    component_parent_cell as parent_cell_of,
};
use super::model_requests::{ni_pointer_value, node_item};
use super::refr_animation::process_of;
use super::{node_next, node_next as cell_node_next};
use crate::anim_keys::narrow;
use crate::cell_refs::reference_queries::component_reference_extra_list as reference_extra_list;
use crate::geometry::low_half;
use crate::shader::lighting::idx;
use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
use engine_core::x87::x87_step;
use engine_core::x87::{
    fistp_chop, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
layout! {
pub struct ObjectReference: 0x1c {

        0x00 pObjectReference: Ptr,

        0x04 AngleX: f32,
        0x08 AngleY: f32,
        0x0C AngleZ: f32,

        0x10 LocationX: f32,
        0x14 LocationY: f32,
        0x18 LocationZ: f32,
    }
}
layout! {
pub struct LoadedReferenceData: 0x1c {

        0x00 pCurrentWaterObject: Ptr,

        0x04 iUnderwaterCount: i32,

        0x08 fRelevantWaterHeight: f32,

        0x0C fCachedRadius: f32,

        0x18 spPhantom: Ptr,
    }
}
layout! {
pub struct TESObjectREFR: 0x68 {

        0x18 vfptrTESChildCell: u32,

        0x1C pRandomSound: Ptr,

        0x20 data: Inline<ObjectReference>,

        0x3C fRefScale: f32,

        0x40 pParentCell: Ptr,

        0x64 pLoadedData: Ptr,
    }
}
layout! {
pub struct TESObjectCELL: 0xe0 {

        0x08 iFormFlags: u32,

        0x0C iFormID: u32,


        0x24 cCellFlags: u8,

        0x25 cCellGameFlags: u8,

        0x26 cCellState: u8,

        0x48 pCellData: Ptr,

        0x4C pCellLand: Ptr,

        0x50 fWaterHeight: f32,

        0x54 bAutoWaterLoaded: bool,

        0x64 pNavMeshes: Ptr,

        0xA0 iCriticalQueuedRefCount: i32,

        0xA4 iQueuedRefCount: i32,

        0xA8 sNumRefsWithVisibleDistant: i16,

        0xAA sNumLoadedRefsWithVisibleDistant: i16,

        0xB4 spLightMarkerNode: Ptr,

        0xB8 spSoundMarkerNode: Ptr,

        0xBC spMultiBoundNode: Ptr,

        0xC0 pWorldSpace: Ptr,

        0xC4 pLoadedData: Ptr,

        0xC8 fLodFadeInPercent: f32,

        0xCC bLODFadingIn: bool,

        0xCD bFadedIn: bool,

        0xCE bFadingToHighDetail: bool,

        0xCF bFadingToLowDetail: bool,

        0xD0 bDisplayHighDetail: bool,

        0xD1 bCellDetached: bool,

        0xD2 bUpdateTerrain: bool,

        0xD4 spPortalGraph: Ptr,

        0xD8 pLightingTemplate: Ptr,

        0xDC iLightingTemplateInheritanceFlags: u32,
    }
}
layout! {
    pub struct ImageSpaceModifierInstance: 0x1c {

        0x08 bIsWeather: bool,

        0x0C fStrength: f32,

        0x10 spTarget: Ptr,

        0x14 fStartTime: f32,

        0x18 iFlags: u32,
    }
    pub struct ImageSpaceModifierInstanceForm: 0x30 {

        0x1C pImageSpaceMod: Ptr,

        0x20 pLastImageSpaceMod: Ptr,

        0x24 fLastStrength: f32,

        0x28 spLastTarget: Ptr,

        0x2C fTransitionTime: f32,
    }
    pub struct ImageSpaceModifierInstanceTemp: 0x20 {

        0x1C fDuration: f32,
    }
    pub struct ImageSpaceModifierInstanceDOF: 0x30 {

        0x20 fDistance: f32,

        0x24 fRange: f32,

        0x28 fMaskConst: f32,

        0x2C Mode: u32,
    }
    pub struct ImageSpaceModifierInstanceRB: 0x38 {

        0x20 fRampup: f32,

        0x24 fStart: f32,

        0x28 fRampdown: f32,

        0x2C fDownStart: f32,

        0x30 CenterX: u32,

        0x34 CenterY: u32,
    }
    pub struct ImageSpaceModifierInstanceDRB: 0x44 {

        0x20 fRampup: f32,

        0x24 fStart: f32,

        0x28 fRampdown: f32,

        0x2C fDownStart: f32,

        0x30 CenterX: u32,

        0x34 CenterY: u32,

        0x38 fDistance: f32,

        0x3C fRange: f32,

        0x40 Mode: u32,
    }
    pub struct ExtraFriendHits: 0x1C {


        0x0C Hits: Inline<BSSimpleArray>,
    }
    pub struct FactionRank: 0x08 {

        0x00 pFaction: Ptr,

        0x04 cRank: u8,
    }
    pub struct ExtraFactionChanges: 0x10 {


        0x0C pFactionChanges: Ptr,
    }
    pub struct RadioData: 0x10 {

        0x00 fRadius: f32,

        0x04 eRangeType: u32,

        0x08 fStaticPct: f32,

        0x0C pPositionRef: Ptr,
    }
    pub struct ExtraRadioData: 0x1C {

        0x0C Data: Inline<RadioData>,
    }
    pub struct ExtraCombatStyle: 0x10 {

        0x0C pCombatStyle: Ptr,
    }
    pub struct ExtraAmmo: 0x14 {

        0x0C pAmmo: Ptr,

        0x10 iCount: i32,
    }
    pub struct ExtraSayTopicInfoOnceADay: 0x10 {


        0x0C pListofSaidOnceTopicInfos: Ptr,
    }
    pub struct ExtraWaterZoneMap: 0x20 {

        0x1C pHighestWaterZone: Ptr,
    }
    pub struct ExtraFollowerSwimBreadcrumbs: 0x28 {

        0x0C eLeaderState: u32,

        0x1C LeaderNavMeshID: u32,
    }
}
type PlaneConstructor = fn(&mut Engine, Ptr, Ptr, Ptr, Ptr) -> Ptr;
pub type Base = ImageSpaceModifierInstance;
pub type Form = ImageSpaceModifierInstanceForm;
pub type Temp = ImageSpaceModifierInstanceTemp;
pub type Dof = ImageSpaceModifierInstanceDOF;
pub type RadialBlur = ImageSpaceModifierInstanceRB;
pub type DepthRadialBlur = ImageSpaceModifierInstanceDRB;
struct SoundChoice {
    sound: u32,

    primitive: u32,

    direction: [u32; 3],

    spawn_at: [u32; 3],
}
const ALPHA_NAME: u32 = 0x0101_e744;
const AUDIO_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const AUDIO_SPAWN_AT: u32 = 0x00ad_7620;
const BASE_PREFIX: u32 = 0x0103_0f08;
const BASE_VTABLE: u32 = 0x0102_d1cc;
const BLEND_FORMAT: u32 = 0x0102_d28c;
const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
const CANOPY_DISABLED_FLAG: u32 = 0x011c_a090;
const CANOPY_RANDOM_RANGE: u32 = 0x0102_edc0;
const CELL_ADD_SCRIPTED_REF: u32 = 0x0054_5560;
const CELL_ADD_WATER_REF: u32 = 0x0054_56b0;
const CELL_PROCESS_LISTS: u32 = 0x011e_0e80;
const CELL_REMOVE_SCRIPTED_REF: u32 = 0x0054_5590;
const CELL_SLOT_GET_NAME: u32 = 0x130;
const CELL_SLOT_SET_LOADED: u32 = 0xc8;
const COC_SETTING: u32 = 0x011c_a0a8;
const CORNERS: [[bool; 3]; 8] = [
    [true, false, false],
    [false, false, false],
    [false, true, false],
    [true, true, false],
    [true, false, true],
    [false, false, true],
    [false, true, true],
    [true, true, true],
];
const DATA_HANDLER_FIND_CELL: u32 = 0x0046_1c20;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEFAULT_VECTOR: u32 = 0x011f_426c;
const DISABLE_COLLISION_MESSAGE: u32 = 0x0103_0ed8;
const DOF_FORMAT: u32 = 0x0102_d340;
const DOF_VTABLE: u32 = 0x0102_d2a4;
const DOUBLE_SMALL: u32 = 0x0101_6408;
const DOUBLE_THOUSANDTH: u32 = 0x0101_e788;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DRB_VTABLE: u32 = 0x0102_d454;
const EMPTY_STRING: u32 = 0x0101_1584;
const EXTRA_AMMO_TYPE: u32 = 0x0118_48c0;
const EXTRA_COMBAT_STYLE_TYPE: u32 = 0x0118_495c;
const EXTRA_FACTION_CHANGES_VTABLE: u32 = 0x0101_5f30;
const EXTRA_FOLLOWER_SWIM_BREADCRUMBS_VTABLE: u32 = 0x0101_5f7c;
const EXTRA_LIST_GET_MERCHANT_CONTAINER: u32 = 0x0042_1400;
const EXTRA_LIST_GET_OCCLUSION_LINKED_REFS: u32 = 0x0042_0100;
const EXTRA_RADIO_DATA_TYPE: u32 = 0x0118_41e8;
const EXTRA_SAY_TOPIC_INFO_ONCE_A_DAY_VTABLE: u32 = 0x0101_5f3c;
const EXTRA_TYPE_SOUND: u32 = 0x4f;
const EXTRA_TYPE_WATER: u32 = 0x7e;
const FACTION_LIST_OF: u32 = 0x005d_8a70;
const FACTION_MAP_LOOKUP: u32 = 0x0057_c850;
const FEATURE_SETTING: u32 = 0x011c_a118;
const FIND_RECORD_BY_TYPE: u32 = 0x0052_7080;
const FLOAT_MAX: u32 = 0x0101_6970;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_SMALL: u32 = 0x0101_3ea4;
const FORMAT_STRING: u32 = 0x0040_6d00;
const FORM_FORMAT: u32 = 0x0102_d274;
const FORM_TYPE_0D: u32 = 0x0d;
const FORM_TYPE_0E: u32 = 0x0e;
const FORM_TYPE_1C: u32 = 0x1c;
const FORM_TYPE_1E: u32 = 0x1e;
const FORM_TYPE_23: u32 = 0x23;
const FORM_TYPE_25: u32 = 0x25;
const FORM_TYPE_NPC_LIKE: u32 = 0x08;
const FORM_VTABLE: u32 = 0x0102_d12c;
const FRAMES_PER_SECOND: u32 = 0x0101_db88;
const FULL_TURN_THRESHOLD: u32 = 0x0103_0f28;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const GET_FIELD_18: u32 = 0x0096_11e0;
const GET_FIELD_1C: u32 = 0x0044_1110;
const GLOBAL_BASE_FORM_230: u32 = 0x011c_a230;
const GLOBAL_BASE_FORM_234: u32 = 0x011c_a234;
const GLOBAL_BASE_FORM_238: u32 = 0x011c_a238;
const GLOBAL_BASE_FORM_23C: u32 = 0x011c_a23c;
const GLOBAL_BASE_FORM_A: u32 = 0x011c_a240;
const GLOBAL_BASE_FORM_B: u32 = 0x011c_a27c;
const GLOBAL_BASE_FORM_C: u32 = 0x011c_a280;
const GLOBAL_DATA_HANDLER: u32 = 0x011c_3f2c;
const GLOBAL_FLAG_OBJECT: u32 = 0x011d_df38;
const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
const GLOBAL_TES: u32 = 0x011d_ea10;
const GROUND_MARGIN: u32 = 0x0102_e430;
const HALF_PI: u32 = 0x0103_0f38;
const HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const HAVOK_VECTOR_HELPER: u32 = 0x011a_9484;
const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;
const HIT_SETTING_REMOVE: u32 = 0x011c_d580;
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const KIND_LIST_A: u32 = 0x011c_a13c;
const KIND_LIST_B: u32 = 0x011c_a144;
const LIST_OWNER: u32 = 0x011d_ea10;
const LOD_FADE_IN_START: u32 = 0x0118_b694;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const MARKER_FORM_230: u32 = 0x011c_a230;
const MARKER_FORM_240: u32 = 0x011c_a240;
const MASK_PIXEL_DIVISOR: u32 = 0x0102_40c0;
const MEMBER_18_SET_UP: u32 = 0x0068_15c0;
const MESSAGE_CELL_NOT_FOUND: u32 = 0x0102_efc8;
const MINUS_ONE: u32 = 0x0101_2054;
const MOBILE_OBJECT_CONSTRUCT: u32 = 0x0092_eb50;
const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
const MULTI_BOUND_CONSTRUCT: u32 = 0x00c3_5e00;
const MULTI_BOUND_ROOM_CONSTRUCT: u32 = 0x00c3_9640;
const MULTI_BOUND_SLOT_SET_POSITION: u32 = 0x90;
const NODE_SLOT_14: u32 = 0x14;
const NODE_SLOT_ATTACH_CHILD: u32 = 0xdc;
const NODE_SLOT_DETACH_CHILD: u32 = 0xe8;
const NODE_SLOT_GET_FADE_NODE: u32 = 0x10;
const NODE_TYPE: u32 = 0x0120_2de8;
const NOT_STARTED: u32 = 0x0102_d270;
const NOT_WEATHER_TEXT: u32 = 0x0102_0770;
const NO_CACHED_RADIUS: u32 = 0x0101_2054;
const NO_WATER_HEIGHT: u32 = 0x0101_5f5c;
const NULL_TEXT: u32 = 0x0102_d294;
const OBJECT_LOCK_STATE: u32 = 0x011c_d378;
const OBJECT_PROCESS_LISTS: u32 = 0x011e_0e80;
const OBJECT_REFERENCE_MAP: u32 = 0x011c_a304;
const OBJECT_SUBTITLE_SETTING: u32 = 0x011d_8928;
const OCCLUSION_MARKER_FORM_234: u32 = 0x011c_a234;
const OCCLUSION_PLANE_CONSTRUCT: u32 = 0x00c3_35d0;
const WORLD_ORIGIN: u32 = 0x011f_426c;
const OWNERSHIP_VALUE_LIMIT: u32 = 0x0101_2060;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const PORTAL_MARKER_FORM_23C: u32 = 0x011c_a23c;
const PORTAL_SHARED_GEOMETRY_NAME: u32 = 0x0102_edc4;
const PRIMITIVE_SLOT_MAKE_SHAPE: u32 = 0x14;
const PRIMITIVE_SLOT_SHAPE: u32 = 0x1c;
const PROCESS_CONSTRUCT_0B4: u32 = 0x0090_6dc0;
const PROCESS_CONSTRUCT_0C8: u32 = 0x0092_c950;
const PROCESS_CONSTRUCT_25C: u32 = 0x0091_3fe0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PUSH_VELOCITY: u32 = 0x0101_2054;
const QUARTER_TURN_THRESHOLD: u32 = 0x0101_dae8;
const QUEUED_ATTACH_MAP: u32 = 0x011c_a0f4;
const RANDOM_DIVISOR: u32 = 0x0101_7a40;
const RB_FORMAT: u32 = 0x0102_d408;
const RB_VTABLE: u32 = 0x0102_d36c;
const RECORD_TYPE_0X6D: u32 = 0x6d;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REFERENCE_SLOT_224: u32 = 0x224;
const REFERENCE_SLOT_ADD_TO_CELL: u32 = 0x228;
const REFERENCE_SLOT_GET_3D: u32 = 0x1d0;
const REFERENCE_SLOT_IS_ACTOR: u32 = 0x100;
const REFERENCE_SLOT_OTHER_STATE: u32 = 0x24c;
const REFERENCE_SLOT_POSITION: u32 = 0x1f4;
const REFERENCE_SLOT_SET_3D: u32 = 0x1cc;
const REFERENCE_SLOT_STATE_6_OR_5: u32 = 0x240;
const REFERENCE_SLOT_UNLOAD_3D: u32 = 0x1c4;
const REFERENCE_USES_EXTERNAL_EMITTANCE: u32 = 0x0056_94c0;
const RENDERER_LOCK: u32 = 0x004a_0370;
const RENDERER_UNLOCK: u32 = 0x004a_03c0;
const ROOM_MARKER_FORM_238: u32 = 0x011c_a238;
const ROTATION_THRESHOLD: u32 = 0x0103_0f40;
const RTTI_CELL: u32 = 0x0118_3fb4;
const RTTI_FORM_FILTER_FROM: u32 = 0x0118_3108;
const RTTI_FORM_FILTER_TO: u32 = 0x0118_6530;
const RTTI_REFERENCE: u32 = 0x0118_41cc;
const RTTI_REFERENCE_CAST_TARGET: u32 = 0x0118_4920;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_WORLD_SPACE: u32 = 0x0118_3fd0;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const SAY_COMPLETION_CALLBACK: u32 = 0x0057_90f0;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const SHADE_BASE: u32 = 0x0101_e568;
const SHADE_FALLOFF: u32 = 0x0101_2638;
const SHAPE_SLOT_SET_POSITION: u32 = 0xb8;
const SIMPLE_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const SLOT_AS_FORM: u32 = 0x94;
const SLOT_AS_NODE: u32 = 0x0c;
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_GET_POSITION: u32 = 0x170;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_NAME: u32 = 0x130;
const SLOT_POSITION_PTR: u32 = 0x1f4;
const SPHERE_NAME: u32 = 0x0101_ea7c;
const SPHERE_POINTS: u32 = 0x0118_7ac8;
const SPHERE_VERTICES: u32 = 0x70;
const SPRINTF: u32 = 0x00ec_623a;
const STATE_6_OBJECT_POINTER: u32 = 0x011c_95c8;
const STILL_THRESHOLD: u32 = 0x0101_7d00;
const SUBTITLE_FORMAT: u32 = 0x0103_0f1c;
const SURFACE_OWNER_SLOT_SURFACE: u32 = 0x9c;
const SURFACE_SLOT_LOCK_RECT: u32 = 0x4c;
const TEMP_VTABLE: u32 = 0x0102_d50c;
const TES_POINTER: u32 = 0x011d_ea10;
const TEXTURE_SLOT_HEIGHT: u32 = 0x98;
const THREE_HALF_PI: u32 = 0x0103_0f30;
const TWO_PI: u32 = 0x0101_ff48;
const TYPE_BOUNDED_NODE: u32 = 0x0120_2e74;
const TYPE_BOUND_OBJECT_TARGET_A: u32 = 0x0118_3a00;
const TYPE_BOUND_OBJECT_TARGET_B: u32 = 0x0118_9d70;
const TYPE_BOUND_SOURCE: u32 = 0x0118_85fc;
const TYPE_BOUND_TARGET_A: u32 = 0x0118_85dc;
const TYPE_BOUND_TARGET_B: u32 = 0x0118_861c;
const TYPE_FACTION_CHANGES: u32 = 0x5e;
const TYPE_SAY_TOPIC_INFO_ONCE_A_DAY: u32 = 0x73;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const VELOCITY_LIMIT: u32 = 0x0102_0998;
const VELOCITY_SCALE: u32 = 0x0102_90b0;
const WATERLESS_CELL_MESSAGE: u32 = 0x0102_ede0;
const WATER_SYSTEM_ADD_PLACEABLE_WATER: u32 = 0x004e_46b0;
const WATER_WARNING_SETTING: u32 = 0x011c_7adc;
const WEATHER_TEXT: u32 = 0x0102_d288;
const ZERO_VECTOR: u32 = 0x011f_426c;

fn add_faction_entry(e: &mut Engine, list: Ptr, faction: Ptr, rank: u8) {
    let entry = Ptr::<FactionRank>::new(
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr(),
    );
    e.set(entry, FactionRank::cRank, rank);
    e.set(entry, FactionRank::pFaction, faction);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry.addr());
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn add_to_list(e: &mut Engine, instance: Ptr) {
    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                crate::word_as(instance)
            )
        );
        let list = list_head(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_a9b0,
            crate::forms::fallout_shared::append_item(
                e,
                crate::word_as(list),
                crate::word_as(pointer)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer))
        );
    });
}

fn addon_for_node(e: &mut Engine, node: u32) -> u32 {
    let key = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009e_e040,
        crate::ai::operations::dialogue_package_get_actor_started_conversation(
            e,
            crate::word_as(node)
        )
    )
    .addr();
    let handler = global_word(e, GLOBAL_DATA_HANDLER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_17e0,
        crate::forms::components::tes_data_handler_get_addon_node(
            e,
            crate::word_as(handler),
            crate::word_as(key)
        )
    )
    .addr()
}

fn addon_node_sound(e: &mut Engine, node: u32, record: u32, flag: u8) {
    let slot = e.mem.alloc(4);
    let global = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9230,
        crate::forms::fields::read_sound_handle_extra_tag(e)
    )
    .addr();
    let made = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(global))
    )
    .addr();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(made))
    );
    if flag != 0 {
        if first_dword(e, slot) != 0 {
            let global = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_9230,
                crate::forms::fields::read_sound_handle_extra_tag(e)
            )
            .addr();
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_be90, crate::nimain::object_net::remove_extra_data(e, crate::word_as(node), crate::word_as(global)); registers node, global);
            let holder = first_dword(e, slot);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(holder + 0xc))
            );
            let holder = first_dword(e, slot);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8d10,
                crate::bs_audio::handle::release(e, crate::word_as(holder + 0xc))
            );
        }
    } else if first_dword(e, slot) == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x18u32)
        );
        let created = if memory != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_91b0,
                crate::forms::lifecycle::bgs_addon_node_sound_handle_extra_construct(
                    e,
                    crate::word_as(memory)
                )
            )
            .addr()
        } else {
            0
        };
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(created))
        );
        let scratch = e.mem.alloc(0x48);
        let sound = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_1b60,
            crate::pathing::navmesh::info_mesh(e, crate::word_as(record))
        );
        let info = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_75d0,
            crate::cell_refs::reference_updates::copy_water_matrix(
                e,
                crate::word_as(sound),
                crate::word_as(scratch)
            )
        ))
        .u32();
        let kind = e.mem.u32(info + 4);
        let handle_flags = if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_39b0,
            crate::forms::run_005e::map_sound_flags(e, crate::word_as(kind))
        ) != 0
        {
            let sound = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_1b60,
                crate::pathing::navmesh::info_mesh(e, crate::word_as(record))
            );
            let info = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_75d0,
                crate::cell_refs::reference_updates::copy_water_matrix(
                    e,
                    crate::word_as(sound),
                    crate::word_as(scratch + 0x24)
                )
            ))
            .u32();
            let kind = e.mem.u32(info + 4);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_39b0,
                crate::forms::run_005e::map_sound_flags(e, crate::word_as(kind))
            ) | 2
        } else {
            0x102
        };
        e.mem.free(scratch);
        let sound = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_1b60,
            crate::pathing::navmesh::info_mesh(e, crate::word_as(record))
        );
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        let temporary = e.mem.alloc(12);
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let made = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_73b0,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                e,
                crate::word_as(audio),
                crate::word_as(temporary),
                crate::word_as(id),
                crate::word_as(handle_flags)
            )
        )
        .addr();
        let holder = first_dword(e, slot);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(holder + 0xc),
                crate::word_as(made)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
        e.mem.free(temporary);
        let holder = first_dword(e, slot);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(holder + 0xc),
                crate::word_as(node)
            )
        );
        let position = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        let [x, y, z] = position_words(e, position);
        let holder = first_dword(e, slot);
        e.call(HANDLE_SET_POSITION, &args![holder + 0xc, x, y, z]);
        let holder = first_dword(e, slot);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(holder + 0xc), crate::word_as(0u32))
        );
        let holder = first_dword(e, slot);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_bca0, crate::nimain::object_net::add_extra_data_unnamed(e, crate::word_as(node), crate::word_as(holder)); registers node, holder);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(slot))
    );
    e.mem.free(slot);
}

fn array_size(e: &mut Engine, array: Ptr<BSSimpleArray>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

fn array_slot(e: &mut Engine, array: Ptr<BSSimpleArray>, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    ))
    .ptr()
}

fn assign_handle_by_filename(e: &mut Engine, handle: u32, name: u32, flags: u32) {
    let temporary = e.mem.alloc(12);
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let made = e
        .call(
            AUDIO_HANDLE_BY_FILENAME,
            &args![audio, temporary, name, flags, 0u32],
        )
        .u32();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8900,
        crate::extra_data::access::sound_handle_copy(
            e,
            crate::word_as(handle),
            crate::word_as(made)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
    );
    e.mem.free(temporary);
}

fn attach_occlusion_plane(e: &mut Engine, reference: Ptr) {
    let list = reference_extra_list(e, reference);
    let mut plane = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_2120,
        crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
    );
    if plane == 0 {
        plane = construct_scene_object(e, 0xfc, OCCLUSION_PLANE_CONSTRUCT, &[]);
        let list = reference_extra_list(e, reference);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2150,
            crate::extra_data::followers::set_occlusion_plane(
                e,
                crate::word_as(list),
                crate::word_as(plane)
            )
        );
    }
    let orientation = reference_orientation(e, reference);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_6a70,
        crate::extra_data::records::plane_set_rotation(
            e,
            crate::word_as(plane),
            crate::word_as(orientation)
        )
    );
    let position = e
        .vcall(reference.addr(), REFERENCE_SLOT_POSITION, &args![])
        .u32();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69f0,
        crate::extra_data::records::plane_set_center(
            e,
            crate::word_as(plane),
            crate::word_as(position)
        )
    );
    let list = reference_extra_list(e, reference);
    let primitive = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    );
    if primitive != 0 {
        e.with_stack(0x18, |e, buffer| {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3fc0,
                crate::extra_data::records::primitive_radii(
                    e,
                    crate::word_as(primitive),
                    crate::word_as(buffer)
                )
            );
            let width = e.mem.f32(buffer.addr());
            let depth = e.mem.f32(buffer.addr() + 8);
            let size = buffer.byte_add(0xc);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(size),
                    crate::word_as(width),
                    crate::word_as(depth)
                )
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_6a30,
                crate::extra_data::records::plane_set_size(
                    e,
                    crate::word_as(plane),
                    crate::word_as(size)
                )
            );
        });
    }
}

fn attach_portal(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) {
    let list = reference_extra_list(e, reference);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0dd0,
        crate::extra_data::rooms::portal(e, crate::word_as(list))
    ) != 0
    {
        return;
    }
    let list = reference_extra_list(e, reference);
    let primitive = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    );
    let shape = e.vcall(primitive, PRIMITIVE_SLOT_SHAPE, &args![]).u32();
    if shape == 0 {
        return;
    }
    let position = e
        .vcall(reference.addr(), REFERENCE_SLOT_POSITION, &args![])
        .u32();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69f0,
        crate::extra_data::records::plane_set_center(
            e,
            crate::word_as(shape),
            crate::word_as(position)
        )
    );
    let orientation = reference_orientation(e, reference);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_6a70,
        crate::extra_data::records::plane_set_rotation(
            e,
            crate::word_as(shape),
            crate::word_as(orientation)
        )
    );
    let list = reference_extra_list(e, reference);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0e00,
        crate::extra_data::rooms::set_portal(e, crate::word_as(list), crate::word_as(shape))
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let node = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x00c4_f460,
            crate::multibound::portals::new_shared(e, crate::word_as(block), crate::word_as(shape))
        )
        .addr()
    };
    e.with_stack(4, |e, name| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(PORTAL_SHARED_GEOMETRY_NAME)
            )
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(name)); registers node, name);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
    });
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0054_9610,
        crate::dispatch::forward::tesobjectcell_forward_to_member_slot_assign(
            e,
            crate::word_as(Ptr::<()>::new(shape)),
            crate::word_as(node)
        )
    );
    let graph = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
    );
    let graph_node = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6930,
        crate::cell_refs::operations::tesobjectcell_address_of_offset(e, crate::word_as(graph))
    )
    .addr();
    e.vcall(graph_node, NODE_SLOT_ATTACH_CHILD, &args![node, 1u32]);
    let list = reference_extra_list(e, reference);
    let links = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0410,
        crate::extra_data::rooms::portal_ref_data(e, crate::word_as(list))
    );
    if links == 0 {
        return;
    }
    for i in 0..2u32 {
        let linked = e.mem.u32(links + 4 * i);
        if linked == 0 {
            let graph = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f20,
                crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x00c5_b140,
                crate::multibound::portals::add_portal(
                    e,
                    crate::word_as(graph),
                    crate::word_as(shape)
                )
            );
            continue;
        }
        let mut room = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_99b0,
            crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                e,
                crate::word_as(linked)
            )
        ))
        .u32();
        if room == 0 {
            let list = reference_extra_list(e, Ptr::new(linked));
            let master = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_08b0,
                crate::extra_data::rooms::master_room(e, crate::word_as(list))
            );
            room = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_99b0,
                crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                    e,
                    crate::word_as(master)
                )
            ))
            .u32();
        }
        if room != 0 {
            e.with_stack(4, |e, shape_slot| {
                e.mem.set_u32(shape_slot.addr(), shape);
                let target = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_b360,
                    crate::pathing::point::member_b4(e, crate::word_as(room))
                )
                .addr();
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004e_d8c0,
                    crate::scene::unplaced_a_004::list_push_item(
                        e,
                        crate::word_as(target),
                        crate::word_as(shape_slot)
                    )
                );
            });
            if i == 0 {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0097_07f0,
                    crate::ai::process_lists::set_word_fc(
                        e,
                        crate::word_as(shape),
                        crate::word_as(room)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0ba0,
                    crate::extra_data::rooms::portal_set_second_room(
                        e,
                        crate::word_as(shape),
                        crate::word_as(room)
                    )
                );
            }
        }
    }
}

fn attach_room(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) {
    let list = reference_extra_list(e, reference);
    if !engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0810,
        crate::extra_data::rooms::room_is_master(e, crate::word_as(list))
    ) {
        return;
    }
    let list = reference_extra_list(e, reference);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0ed0,
        crate::extra_data::rooms::room(e, crate::word_as(list))
    ) == 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_99b0,
            crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                e,
                crate::word_as(reference)
            )
        ))
        .u32()
            == 0
    {
        let position = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(reference))
        );
        let list = reference_extra_list(e, reference);
        let primitive = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_fbe0,
            crate::extra_data::rooms::primitive(e, crate::word_as(list))
        );
        let shape = e.with_stack(12, |e, copy| {
            for i in 0..3 {
                let word = e.mem.u32(position + 4 * i);
                e.mem.set_u32(copy.addr() + 4 * i, word);
            }
            e.vcall(primitive, PRIMITIVE_SLOT_MAKE_SHAPE, &args![copy])
                .u32()
        });
        let room = construct_scene_object(e, 0xec, MULTI_BOUND_ROOM_CONSTRUCT, &[]);
        let multi_bound = construct_scene_object(e, 0x10, MULTI_BOUND_CONSTRUCT, &[]);
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0043_9920,
            crate::facegen::ninode::set_animation_data(
                e,
                crate::word_as(room),
                crate::word_as(multi_bound)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_ddc0,
            crate::cell_refs::components::ni_pointer_call_member_offset(
                e,
                crate::word_as(multi_bound),
                crate::word_as(shape)
            )
        );
        let position = e
            .vcall(reference.addr(), REFERENCE_SLOT_POSITION, &args![])
            .u32();
        e.vcall(multi_bound, MULTI_BOUND_SLOT_SET_POSITION, &args![position]);
        let list = reference_extra_list(e, reference);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0f00,
            crate::extra_data::rooms::set_room(e, crate::word_as(list), crate::word_as(room))
        );
    }
    let list = reference_extra_list(e, reference);
    let room = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0ed0,
        crate::extra_data::rooms::room(e, crate::word_as(list))
    );
    let multi_bound = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(room))
    );
    let shape = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(multi_bound))
    )
    .addr();
    let position = e
        .vcall(reference.addr(), REFERENCE_SLOT_POSITION, &args![])
        .u32();
    e.vcall(shape, SHAPE_SLOT_SET_POSITION, &args![position]);
    let graph = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c5_aef0,
        crate::multibound::portals::add_room(e, crate::word_as(graph), crate::word_as(room))
    );
}

pub(crate) fn base_form(e: &mut Engine, reference: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
        .into_ret()
        .ptr()
}

pub(crate) fn base_form_of(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr))
}

fn base_form_type(e: &mut Engine, refr: u32) -> u32 {
    let base = base_form_of(e, refr);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32()
}

fn below(value: u32, limit: u32) -> bool {
    value < limit
}

fn body_of(e: &mut Engine, collision: u32) -> u32 {
    if collision == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        )
    }
}

fn cell_child_node(e: &mut Engine, cell: Ptr<TESObjectCELL>, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(cell), crate::word_as(index))
    )
}

pub(crate) fn cell_node_item(e: &mut Engine, node: u32) -> Ptr {
    let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    Ptr::new(e.mem.u32(address))
}

fn check_fell_out(
    e: &mut Engine,
    node_owner: u32,
    refr: u32,
    cell: u32,
    scratch: u32,
) -> (bool, bool) {
    let position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node_owner))
    );
    let [x, y, z] = [
        e.mem.f32(position),
        e.mem.f32(position + 4),
        e.mem.f32(position + 8),
    ];
    if !crt_finite(e, x)
        || !crt_finite(e, y)
        || !crt_finite(e, z)
        || crt_isnan(e, x)
        || crt_isnan(e, y)
        || crt_isnan(e, z)
    {
        return (true, false);
    }
    let mut fell_out = false;
    let mut below_both = false;
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        let bounds_node = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_6fc0,
            crate::multibound::getters::cell_child(e, crate::word_as(cell), 3u32)
        );
        if bounds_node != 0 {
            let source = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, bounds_node));
            let bound = scratch;
            for word in 0..4u32 {
                let value = e.mem.u32(source + word * 4);
                e.mem.set_u32(bound + word * 4, value);
            }
            let me = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    crate::word_as(me),
                    crate::word_as(ZERO_VECTOR)
                )
            ) {
                let me = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                let current = engine_core::typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(node_owner))
                );
                let drop =
                    (x87_step(e.mem.f32(me + 8) as f64) - e.mem.f32(current + 8) as f64).value();
                let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x0084_d030,
                    crate::scripts::run::float_at_c(e, crate::word_as(bound))
                ))
                .f32();
                if (radius as f64) < drop {
                    fell_out = true;
                    let me = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                    let saved = e
                        .vcall(refr, SLOT_GET_POSITION, &args![scratch + 0x10])
                        .u32();
                    let drop =
                        (x87_step(e.mem.f32(me + 8) as f64) - e.mem.f32(saved + 8) as f64).value();
                    let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x0084_d030,
                        crate::scripts::run::float_at_c(e, crate::word_as(bound))
                    ))
                    .f32();
                    if (radius as f64) < drop {
                        below_both = true;
                    }
                }
            }
        }
    } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6fb0,
        crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(e, crate::word_as(cell))
    ))
    .u32()
        != 0
    {
        let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        ))
        .u32();
        let lowest = {
            let arg0 = scratch + 0x20;
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_f440, crate::cell_refs::world_terrain::get_min_max_land_height(e, crate::word_as(land), crate::word_as(arg0)); registers land, arg0)
        }.u32();
        let limit =
            narrow((x87_step(e.mem.f32(lowest) as f64) - e.global::<f64>(GROUND_MARGIN)).value());
        let current = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node_owner))
        );
        if e.mem.f32(current + 8) < limit {
            fell_out = true;
            let saved = e
                .vcall(refr, SLOT_GET_POSITION, &args![scratch + 0x10])
                .u32();
            if e.mem.f32(saved + 8) < limit {
                below_both = true;
            }
        }
    }
    (fell_out, below_both)
}

fn child_at(e: &mut Engine, node: u32, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
    )
    .addr()
}

fn child_count(e: &mut Engine, node: u32) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32()
}

fn child_node(e: &mut Engine, child: u32) -> u32 {
    if child == 0 {
        0
    } else {
        e.vcall(child, SLOT_AS_NODE, &args![]).u32()
    }
}

fn compare_start(e: &mut Engine, this: Ptr, other: Ptr, target_type: u32) -> Option<Ptr> {
    let cast: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(BS_EXTRA_DATA_TYPE),
            crate::word_as(target_type),
            0u32
        )
    ))
    .ptr();
    if cast.is_null() {
        return None;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_f700,
        crate::cell_refs::extra_list::extra_compare(e, crate::word_as(this), crate::word_as(other))
    ) {
        return None;
    }
    Some(cast)
}

fn construct_scene_object(e: &mut Engine, size: u32, constructor: u32, extra: &[u32]) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    );
    if block == 0 {
        return 0;
    }
    if constructor == OCCLUSION_PLANE_CONSTRUCT {
        return engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c3_35d0,
            crate::geometry::occlusion::construct(e, Ptr::new(block))
        )
        .addr();
    }
    let mut words = vec![block];
    words.extend_from_slice(extra);
    e.call(constructor, &words).u32()
}

fn copy_to_destination(e: &mut Engine, reference: Ptr, base: Ptr, destination: Ptr) {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    let change = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c550,
            crate::forms::component_queries::item_change_item_change(
                e,
                crate::word_as(block),
                crate::word_as(base),
                crate::word_as(0u32)
            )
        ))
        .u32()
    } else {
        0
    };
    if e.mem.u32(change) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let new_list = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(change, new_list);
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    let extras = if block != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0041_0360,
            crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
        )
    } else {
        0
    };
    let source = reference_extra_list(e, reference);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_2380,
        crate::extra_data::copy::duplicate_for_container(
            e,
            crate::word_as(extras),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8550,
        crate::extra_data::access::set_original_reference(
            e,
            crate::word_as(extras),
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_aed0,
        crate::extra_data::setters::remove_ownership(e, crate::word_as(extras))
    );
    let change_list = e.mem.u32(change);
    push_front_value(e, change_list, extras);
    let source = reference_extra_list(e, reference);
    let count = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8770, crate::extra_data::access::count(e, crate::word_as(source)); registers source).u32();
    let count = low_half(count) as i16 as i32;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(change),
            crate::word_as(count)
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, crate::word_as(destination), crate::word_as(change), crate::word_as(1u32)); registers destination, change, 1u32);
}

fn copy_vertex(e: &mut Engine, vertices: u32, to: u32, from: u32) {
    for word in 0..3u32 {
        let value = e.mem.u32(vertices + 0xc * from + 4 * word);
        e.mem.set_u32(vertices + 0xc * to + 4 * word, value);
    }
}

fn corner(e: &mut Engine, kept: Ptr, signs: [bool; 3]) -> [u32; 3] {
    let z_at = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_51b0,
        crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(kept), 2u32)
    );
    let z = pushed(e.mem.u32(z_at), signs[2]);
    let y_at = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_51b0,
        crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(kept), 1u32)
    );
    let y = pushed(e.mem.u32(y_at), signs[1]);
    let x_at = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_51b0,
        crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(kept), 0u32)
    );
    let x = pushed(e.mem.u32(x_at), signs[0]);
    e.with_stack(0xc, |e, point| {
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, x, y, z)
        );
        [e.mem.u32(made), e.mem.u32(made + 4), e.mem.u32(made + 8)]
    })
}

fn creature_activation_question(e: &mut Engine, creature: u32) -> bool {
    e.vcall(creature + 0x30, 0x18, &args![]).bool()
}

fn double_words(value: f32) -> (u32, u32) {
    let [a, b, c, d, h, i, j, k] = f64::from(value).to_le_bytes();
    (
        u32::from_le_bytes([a, b, c, d]),
        u32::from_le_bytes([h, i, j, k]),
    )
}
fn crt_finite(e: &mut Engine, value: f32) -> bool {
    let (low, high) = double_words(value);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_7595,
        crate::crt::math::finite(e, low, high)
    ) != 0
}

fn crt_isnan(e: &mut Engine, value: f32) -> bool {
    let (low, high) = double_words(value);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_75b1,
        crate::crt::math::isnan(e, low, high)
    ) != 0
}

fn data_handler_flag(e: &mut Engine) -> bool {
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_16b0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(handler))
    ) != 0)
}

fn cast_object(e: &mut Engine, cell_object: Ptr, from: u32, to: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(cell_object),
            0u32,
            crate::word_as(from),
            crate::word_as(to),
            0u32
        )
    ))
    .ptr()
}

fn extra_list(e: &mut Engine, cell: Ptr<TESObjectCELL>) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(cell))
    ))
    .ptr()
}

fn fade_out_sound_extra(e: &mut Engine, this: u32) {
    let handle = e.mem.alloc(12);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
    );
    let list = extra_list_of(e, this);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8890,
        crate::extra_data::access::sound(e, crate::word_as(list), crate::word_as(handle))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8da0,
            crate::bs_audio::handle::fade_out_and_release(
                e,
                crate::word_as(handle),
                crate::word_as(1000u32)
            )
        );
        let list = extra_list_of(e, this);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0140, crate::cell_refs::extra_list::remove_extra_of_type(e, crate::word_as(list), crate::word_as(EXTRA_TYPE_SOUND)); words list, EXTRA_TYPE_SOUND);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    e.mem.free(handle);
}

fn find_faction_entry(e: &mut Engine, mut node: u32, faction: Ptr) -> Option<Ptr<FactionRank>> {
    while node != 0 && node_item(e, node) != 0 {
        let entry = Ptr::<FactionRank>::new(node_item(e, node));
        if e.get(entry, FactionRank::pFaction) == faction {
            return Some(entry);
        }
        node = node_next(e, node);
    }
    None
}

fn first_dword(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object))
}

fn first_node(e: &mut Engine, cell: Ptr<TESObjectCELL>) -> u32 {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))
    )
    .addr()
}

fn float_abs(e: &mut Engine, value: f32) -> f64 {
    engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(value)); registers value).f64()
}

fn form_type(e: &mut Engine, cell_form: Ptr) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(cell_form)); registers cell_form).u32()
}

fn global_word(e: &Engine, addr: u32) -> u32 {
    e.global::<u32>(addr)
}

fn handle_loaded_model(e: &mut Engine, this: Ptr<TESObjectREFR>, model: u32) {
    let me = this.addr();
    let model_node = e.vcall(model, SLOT_AS_NODE, &args![]).u32();
    let mut target = model;
    if !e.vcall(me, SLOT_IS_ACTOR, &args![]).bool() {
        let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_12d0, crate::havok::world_queries::find_holder_with_scratch(e, crate::word_as(model_node), crate::word_as(1u32)); registers model_node, 1u32).u32();
        if found != 0 {
            target = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, found));
        }
    }
    if target == 0 {
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, 0x011d_5e70u32, crate::word_as(model))
        ) {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            );
            if cell != 0 {
                let world = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_43c0,
                    crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
                );
                if world != 0 {
                    e.vcall(world, 0xd0, &args![model, 0u32, 0u32, 0u32, 0u32]);
                }
            }
        }
        return;
    }
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    if cell == 0 {
        return;
    }
    let world = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    let collision = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(target)); registers target).u32();
    let body = body_of(e, collision);
    if world == 0 {
        return;
    }
    if body != 0 {
        let body_world = e.vcall(body, 0x94, &args![]).u32();
        let this_world = e.vcall(world, 0x94, &args![]).u32();
        if body_world == this_world {
            return;
        }
    }
    e.vcall(world, 0xd4, &args![target, model]);

    let set_dynamic = match jip_ash_pile_test(e, 0x0057_6af0, this.addr()) {
        Some(ash_pile) => ash_pile,
        None => {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            base == global_word(e, GLOBAL_BASE_FORM_B)
                || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this))
                    == global_word(e, GLOBAL_BASE_FORM_C)
        }
    };
    if set_dynamic {
        let body = body_of(e, collision);
        let shape = engine_core::typed_call!(
            crate::collision::FAMILY,
            0x0056_0d80,
            crate::collision::body::linear_velocity(e, crate::word_as(body))
        )
        .addr();
        let probe = e.mem.alloc(16);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, crate::word_as(probe), crate::word_as(shape))
        );
        let flag_object = global_word(e, GLOBAL_FLAG_OBJECT);
        let mut motion = false;
        let mut test_moving = true;
        if (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(flag_object))
        ) || typed_call!(leaf::FAMILY,0x0057_6d30,leaf::form_flag_200000(e,this); inline))
            && body != 0
        {
            let still_object = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0045_8b20,
                crate::scene::frame::zero_vector(e)
            )
            .addr();
            let threshold: f32 = e.global(STILL_THRESHOLD);
            if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8900, crate::cell_refs::tes_p2::fn_00458900(e, crate::word_as(probe), crate::word_as(still_object), crate::word_as(threshold)); registers probe, still_object, threshold)
                .u32()
                != 0
            {
                motion = true;
                test_moving = false;
            }
        }
        if test_moving
            && !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4c10,
                crate::cell_refs::refr_lifecycle::form_flag_100(e, crate::word_as(this))
            )
        {
            motion = true;
        }
        if motion {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_a350,
                crate::havok::display_streams::bhk_world_set_motion(
                    e,
                    crate::word_as(model),
                    crate::word_as(5u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            ; words model, 5u32, 1u32, 0u32, 1u32);
        }
        e.mem.free(probe);
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let base_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).i32();
    if (0x20..=0x21).contains(&base_type) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(model),
                crate::word_as(5u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        ; words model, 5u32, 1u32, 0u32, 1u32);
    } else if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_4c10,
        crate::cell_refs::refr_lifecycle::form_flag_100(e, crate::word_as(this))
    ) {
        let body = body_of(e, collision);
        let rigid = if body != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0062_0b80,
                crate::dispatch::scene::word_8(e, crate::word_as(body))
            )
        } else {
            0
        };
        if rigid != 0 {
            let flags = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f40,
                crate::dispatch::scene::part_e0(e, crate::word_as(rigid))
            )
            .addr();
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0051_7690,
                crate::dispatch::forward::forward_to_member_package_target_get_targ_type(
                    e,
                    crate::word_as(flags)
                )
            ))
            .i32()
                != 5
            {
                let flags = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x009d_9f40,
                    crate::dispatch::scene::part_e0(e, crate::word_as(rigid))
                )
                .addr();
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_7690,
                    crate::dispatch::forward::forward_to_member_package_target_get_targ_type(
                        e,
                        crate::word_as(flags)
                    )
                ))
                .i32()
                    != 4
                {
                    let velocity = e.mem.alloc(16);
                    let down: f32 = e.global(PUSH_VELOCITY);
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_bb20,
                        crate::dispatch::math::times(
                            e,
                            crate::word_as(HAVOK_VECTOR_HELPER),
                            crate::word_as(velocity),
                            crate::word_as(down)
                        )
                    );
                    engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_b8d0,
                        crate::env::velocity::change_linear(
                            e,
                            crate::word_as(model),
                            crate::word_as(velocity),
                            false
                        )
                    );
                    e.mem.free(velocity);
                }
            }
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4c60, crate::cell_refs::refr_lifecycle::set_form_flag_100(e, crate::word_as(this), 0u8); words this, 0u32);
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_a830,
        crate::main_unit::unit::fn_0086a830(e, crate::word_as(this), crate::word_as(model))
    );
}

fn init_havok_for_base_form(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_23e0,
        crate::game_update::tes_cells::reference_has_flags(e, crate::word_as(this), 1u32)
    ) {
        return;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == 0x23 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if !engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2440, crate::game_update::tes_cells::is_cell_water(e, crate::word_as(base))) {

            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_c8f0, crate::cell_refs::placeable_water::init_havok_for_placeable_water(e, crate::word_as(this)));
        }
        return;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this))
        == global_word(e, GLOBAL_BASE_FORM_A)
    {
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_eab0,
            crate::refr_3d::collision::fn_0056eab0(e, crate::word_as(this))
        );
        return;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == 0x0e {
        engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0056_f140, crate::refr_3d::collision::fn_0056f140(e, crate::word_as(this)));
        return;
    }
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(extra))
    ) != 0
    {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == 0x15 {

            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_d7e0, crate::cell_refs::refr_updates::tes_object_refr_init_havok_for_primitive_trigger(e, crate::word_as(this)));
        }
    }
}

pub(crate) fn is_actor(e: &mut Engine, reference: Ptr) -> bool {
    e.vcall(reference.addr(), REFERENCE_SLOT_IS_ACTOR, &args![])
        .bool()
}

pub(crate) fn is_actor_ref(e: &mut Engine, refr: u32) -> bool {
    e.vcall(refr, SLOT_IS_ACTOR, &args![]).bool()
}

fn is_interior(e: &mut Engine, cell: Ptr<TESObjectCELL>) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    )
}

fn is_node(e: &mut Engine, object: u32) -> bool {
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(NODE_TYPE), crate::word_as(object))
    )
}

fn list_and_sound(e: &mut Engine, form: Ptr, instance: Ptr) -> Ptr {
    add_to_list(e, instance);
    if engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(form))
    ) != 0
    {
        play_sound(e, GET_FIELD_1C, form);
    }
    instance
}

fn list_contains(e: &mut Engine, list: u32, value: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(e, crate::word_as(list), crate::word_as(slot))
        ))
        .bool()
    })
}

fn list_head(e: &mut Engine) -> u32 {
    let owner = e.global::<u32>(LIST_OWNER);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(owner))
    )
    .addr()
}

fn lock_enter(e: &mut Engine, cell: Ptr<TESObjectCELL>) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ac0,
        crate::game_update::cells::cell_lock_enter(e, crate::word_as(cell))
    );
}

fn lock_leave(e: &mut Engine, cell: Ptr<TESObjectCELL>) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_1ae0,
        crate::game_update::cells::cell_lock_leave(e, crate::word_as(cell))
    );
}

fn lock_surface(e: &mut Engine, surface_owner: u32, rect: u32) {
    let surface = e
        .vcall(surface_owner, SURFACE_OWNER_SLOT_SURFACE, &args![])
        .u32();
    e.vcall(
        surface,
        SURFACE_SLOT_LOCK_RECT,
        &args![0u32, rect, 0u32, 0u32],
    );
}

fn lock_texture_rect(e: &mut Engine, texture: u32, rect: u32) {
    let surface_owner = crate::forms::unplaced_a_005::read_word_24(e, texture);
    lock_surface(e, surface_owner, rect);
}

fn make_plane_object(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    initialize_plane: PlaneConstructor,
) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    );
    if block == 0 {
        return 0;
    }
    e.with_stack(8, |e, point| {
        let x = reloaded(e.mem.u32(this.addr() + 0x18));
        let z = reloaded(e.mem.u32(this.addr() + 0x20));
        let made = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(point),
                crate::word_as(x),
                crate::word_as(z)
            )
        )
        .addr();
        initialize_plane(
            e,
            Ptr::new(block),
            Ptr::new(WORLD_ORIGIN),
            Ptr::new(made),
            Ptr::new(IDENTITY_ROTATION),
        )
        .addr()
    })
}

fn model_of(e: &mut Engine, refr: u32) -> u32 {
    e.vcall(refr, SLOT_GET_3D, &args![]).u32()
}

fn name_and_id(e: &mut Engine, cell_object: Ptr) -> (u32, u32) {
    let id = form_id(e, cell_object.addr());
    let name = e
        .vcall(cell_object.addr(), CELL_SLOT_GET_NAME, &args![])
        .u32();
    (name, id)
}

fn new_form_instance(e: &mut Engine, form: Ptr, strength: f32, target: Ptr) -> Ptr {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x30u32)
    );
    if memory == 0 {
        return Ptr::NULL;
    }
    let not_started = quiet(e.global::<f32>(NOT_STARTED));
    typed_call!(crate::cell_refs::FAMILY, 0x0052_9700, crate::cell_refs::scene_effects::form_ctor(e, Ptr::new(memory), form, not_started, strength, target); inline).cast()
}

fn new_object(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if memory == 0 {
        0
    } else {
        e.call(constructor, &args![memory]).u32()
    }
}

fn paint_canopy_mask(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    locals: Ptr,
    center_x: f32,
    center_y: f32,
    radius: u32,
) {
    let texture_slot = locals;
    let rect_slot = locals.byte_add(4);
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(RENDERER_LOCK, &args![renderer]);
    let rect = e.mem.u32(rect_slot.addr());
    if e.mem.u32(rect + 4) == 0 {
        let texture = e.mem.u32(texture_slot.addr());
        let owner = crate::forms::unplaced_a_005::read_word_24(e, texture);
        if owner != 0 {
            lock_surface(e, owner, rect);
        }
    }
    let bits = e.mem.u32(e.mem.u32(rect_slot.addr()) + 4);
    let texture = e.mem.u32(texture_slot.addr());
    let stride = e.vcall(texture, TEXTURE_SLOT_HEIGHT, &args![]).i32();

    let cell_x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, center_x as f64)
    ))
    .i32() as u32;
    let cell_y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, center_y as f64)
    ))
    .i32() as u32;
    let radius_float = radius as f64;
    let mut row = cell_y.wrapping_sub(radius);
    while below(row, cell_y.wrapping_add(radius)) {
        let mut column = cell_x.wrapping_sub(radius);
        while below(column, cell_x.wrapping_add(radius)) {
            let dx = center_x as f64 - column as i32 as f64;
            let dy = center_y as f64 - row as i32 as f64;
            let squared = narrow(dx * dx + dy * dy);
            let distance = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0040_19b0,
                crate::pathing::point::root(e, crate::word_as(squared))
            );
            if distance as f64 <= radius_float {
                let r = row as i32;
                let c = column as i32;
                let index = r.wrapping_mul(stride).wrapping_add(c);
                let low = 0.0f32;
                let high = e.global::<f32>(CANOPY_RANDOM_RANGE);
                let random = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_6b70,
                    crate::forms::operations::random_float(
                        e,
                        crate::word_as(low),
                        crate::word_as(high)
                    )
                );
                let base = e.global::<f64>(SHADE_BASE);
                let falloff = e.global::<f64>(SHADE_FALLOFF);
                let shade =
                    fistp_chop((base - random as f64) - (distance as f64 / radius_float) * falloff)
                        .to_le_bytes()[0];
                if (0..0x40).contains(&r) && (0..0x40).contains(&c) {
                    let at = bits.wrapping_add(index as u32);
                    if e.mem.u8(at) != 0 {
                        e.mem.set_u8(at, 0xff);
                    } else {
                        e.mem.set_u8(at, shade);
                    }
                } else {
                    let (index, dx, dy, slot) = if r >= 0x40 && c < 0 {
                        ((r - 0x40) * stride + c + 0x40, -1, 1, 0x1c)
                    } else if r >= 0x40 && c >= 0x40 {
                        ((r - 0x40) * stride + c - 0x40, 1, 1, 0x18)
                    } else if r < 0 && c < 0 {
                        ((r + 0x40) * stride + c + 0x40, -1, -1, 0x20)
                    } else if r < 0 && c >= 0x40 {
                        ((r + 0x40) * stride + c - 0x40, 1, -1, 0x24)
                    } else if r >= 0x40 {
                        ((r - 0x40) * stride + c, 0, 1, 0x08)
                    } else if r < 0 {
                        ((r + 0x40) * stride + c, 0, -1, 0x0c)
                    } else if c >= 0x40 {
                        (r * stride + c - 0x40, 1, 0, 0x10)
                    } else {
                        (r * stride + c + 0x40, -1, 0, 0x14)
                    };
                    let slot = locals.byte_add(slot);
                    let neighbour_y = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c60,
                        crate::game_update::frame::cell_grid_y(e, crate::word_as(this))
                    );
                    let neighbour_x = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0054_4c30,
                        crate::game_update::frame::cell_grid_x(e, crate::word_as(this))
                    );
                    typed_call!(crate::cell_refs::FAMILY, 0x0054_79c0, crate::cell_refs::scene_effects::paint_pixel(e,
                        this,
                        neighbour_x + dx,
                        neighbour_y + dy,
                        slot,
                        index as u32,
                        shade); inline);
                }
            }
            column = column.wrapping_add(1);
        }
        row = row.wrapping_add(1);
    }
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(RENDERER_UNLOCK, &args![renderer]);
}

fn paint_geometry(e: &mut Engine, this: Ptr, slot: u32) {
    let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .addr();
    let colors = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, data));
    let mut index: i32 = 0;
    while index
        < i32::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_8ae0,
            crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
        ))
    {
        crate::dispatch::copy_words(
            e,
            this.addr() + 8,
            colors.wrapping_add((index as u32) << 4),
            4,
        );
        index += 1;
    }
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, crate::word_as(data), 4u32)
    );
}

fn payload<T>(this: Ptr<T>) -> Ptr {
    Ptr::new(this.addr() + 0xc)
}

fn play_sound(e: &mut Engine, getter: u32, form: Ptr) {
    let sound = e.call(getter, &args![form]).u32();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    e.with_stack(12, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_73b0,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(id),
                0x0020_0000u32
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn pointer_value(e: &mut Engine, pointer: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer))
}

fn position_changed(e: &mut Engine, node: Ptr, node_owner: u32, refr: u32, scratch: u32) {
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(refr))
    );
    if cell != 0 {
        let (fell_out, below_both) = check_fell_out(e, node_owner, refr, cell, scratch);
        if fell_out {
            if below_both {
                let point = scratch + 0x30;
                for word in 0..3u32 {
                    let value = e.mem.u32(ZERO_VECTOR + word * 4);
                    e.mem.set_u32(point + word * 4, value);
                }
                let info = scratch + 0x40;
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, info));
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_cfd0,
                    crate::cell_refs::scene_effects::tes_object_cell_get_coc_placement_info(
                        e,
                        crate::word_as(cell),
                        crate::word_as(point),
                        crate::word_as(info)
                    )
                );
                let [x, y, z] = [e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8)];
                e.vcall(refr, 0x174, &args![x, y, z]);
            }
            let model = e.vcall(refr, SLOT_GET_3D, &args![]).u32();
            if model != 0 {
                let position = e
                    .vcall(refr, SLOT_GET_POSITION, &args![scratch + 0x50])
                    .u32();
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(model),
                        crate::word_as(position)
                    )
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fa80,
                    crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                        e,
                        crate::word_as(model),
                        crate::word_as(0x011a_9448u32)
                    )
                );
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_bd00, crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, crate::word_as(model), crate::word_as(1u32)); registers model, 1u32);
            let direction = scratch + 0x60;
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(direction), 0.0f32, 1u8, 0u8); words direction, 0.0f32, 1u32, 0u32);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(model), crate::word_as(direction))
            );
            let body = engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
            );
            if body != 0 {
                let velocity = {
                    let parameters = args![Ptr::<()>::new(body)];
                    e.inline_helper().call(0x0057_7b50, &parameters).f32()
                };
                let scaled =
                    narrow((x87_step(velocity as f64) * e.global::<f64>(VELOCITY_SCALE)).value());
                if scaled as f64 > e.global::<f64>(VELOCITY_LIMIT) {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_7c40,
                        crate::cell_refs::operations::hk_u_float8_invoke_in_order(
                            e,
                            crate::word_as(Ptr::<()>::new(body)),
                            crate::word_as(scaled)
                        )
                    );
                } else {
                    e.vcall(node.addr(), 0xb0, &args![4u32, 0u32, 0u32]);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_3ed0, crate::cell_refs::methods::tesobjectrefr_invoke_argument(e, crate::word_as(node), 0u8); words node, 0u32);
                    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, refr));
                    let name = e.vcall(refr, 0x130, &args![]).u32();
                    e.call(
                        DEBUG_PRINT,
                        &args![DISABLE_COLLISION_MESSAGE, name, form_id],
                    );
                }
            }
        }
    }

    let position = e.vcall(refr, SLOT_POSITION_PTR, &args![]).u32();
    let saved = scratch + 0x70;
    for word in 0..3u32 {
        let value = e.mem.u32(position + word * 4);
        e.mem.set_u32(saved + word * 4, value);
    }
    let flag_object = global_word(e, GLOBAL_FLAG_OBJECT);
    let old_flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(flag_object),
            crate::word_as(0u32)
        )
    ; words flag_object, 0u32))
    .u8();
    let node_position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node_owner))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(refr),
            crate::word_as(node_position)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(flag_object),
            crate::word_as(old_flag)
        )
    ; words flag_object, old_flag);
    e.vcall(refr, 0x48, &args![4u32]);

    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr));
    if base != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == 0x1e
            && !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_8a20, crate::cell_refs::fields::modelloader_test_bit_7_at_8(e, crate::word_as(refr)))
        {
            let position = e.vcall(refr, SLOT_POSITION_PTR, &args![]).u32();
            let water = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b0a0, crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(e, crate::word_as(refr)))).f32();
            if e.mem.f32(position + 8) < water {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4a70, crate::forms::tesform::set_fire_off(e, crate::word_as(refr), true); words refr, 1u32);
                let model = e.vcall(refr, SLOT_GET_3D, &args![]).u32();
                typed_call!(crate::cell_refs::FAMILY, 0x0057_8300, crate::cell_refs::scene_effects::tes_object_refr_remove_addon_nodes(e, model); inline);
                engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_29e0, crate::refr_3d::queries::tes_object_refr_remove_light(e, crate::word_as(refr), 0u8); words refr, 0u32);
            }
        }
    }

    let tes = global_word(e, GLOBAL_TES);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    ) != 0
    {
        return;
    }

    let world_space = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    );
    let mut actor = 0;
    if refr != 0 && e.vcall(refr, SLOT_IS_ACTOR, &args![]).bool() {
        actor = refr;
    }
    if actor != 0 {
        engine_core::typed_call!(crate::ai::FAMILY, 0x008a_e640, crate::ai::actor_melee::set_force_update_quest(e, crate::word_as(actor), 0u8); words actor, 0u32);
    }
    let at = e.vcall(refr, SLOT_POSITION_PTR, &args![]).u32();
    let y = e.mem.f32(at + 4);
    let at = e.vcall(refr, SLOT_POSITION_PTR, &args![]).u32();
    let x = e.mem.f32(at);
    let handler = global_word(e, GLOBAL_DATA_HANDLER);
    let new_cell = e
        .call(0x0046_1bc0, &args![handler, x, y, world_space, 0u32])
        .u32();
    if new_cell == cell {
        return;
    }
    if new_cell == 0 {
        let old_flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_23f0,
            crate::forms::inventory_updates::tesdatahandler_clear(
                e,
                crate::word_as(flag_object),
                crate::word_as(0u32)
            )
        ; words flag_object, 0u32))
        .u8();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(refr),
                crate::word_as(saved)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_23f0,
            crate::forms::inventory_updates::tesdatahandler_clear(
                e,
                crate::word_as(flag_object),
                crate::word_as(old_flag)
            )
        ; words flag_object, old_flag);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node_owner),
                crate::word_as(saved)
            )
        );
        e.vcall(node.addr(), 0xb0, &args![4u32, 0u32, 0u32]);
        return;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_3800,
        crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
            e,
            crate::word_as(refr),
            crate::word_as(0u32),
            crate::word_as(world_space)
        )
    );
    if !e.vcall(refr, SLOT_IS_ACTOR, &args![]).bool()
        && e.vcall(refr, SLOT_GET_3D, &args![]).u32() != 0
    {
        let attach = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_97a0,
            crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(new_cell))
        )
        .addr();
        if attach != 0 {
            if !engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008c_7aa0,
                crate::ai::actor_update::thread_is_special(e)
            ) {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_96b0,
                    crate::cell_refs::scene_effects::tes_object_cell_perform_cell_node_attach(
                        e,
                        crate::word_as(new_cell),
                        crate::word_as(refr),
                        crate::word_as(attach)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_abd0,
                    crate::cell_refs::reference_updates::tesobjectcell_update_reference_get_3_d(
                        e,
                        crate::word_as(refr),
                        crate::word_as(attach)
                    )
                );
            }
        }
    }
}

fn position_words(e: &mut Engine, position: u32) -> [u32; 3] {
    [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ]
}

fn primitive_to_shape_node(e: &mut Engine, me: u32, primitive: u32, target: u32, node: u32) {
    let scratch = e.mem.alloc(0x40);
    let size = scratch;
    let position = scratch + 0x10;
    let reference_position = scratch + 0x20;
    let linked = scratch + 0x30;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3fc0,
        crate::extra_data::records::primitive_radii(
            e,
            crate::word_as(primitive),
            crate::word_as(size)
        )
    );
    let holder = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(primitive))
    );
    let primitive_position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(holder))
    );
    let words = position_words(e, primitive_position);
    put_words(e, position, words);
    let at = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(me))
    );
    let words = position_words(e, at);
    put_words(e, reference_position, words);
    let zero_matches = e
        .call(0x0043_90c0, &args![reference_position, ZERO_VECTOR])
        .bool();
    if zero_matches {
        if e.vcall(node, 0x8c, &args![]).i32() == 1 {
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0043_9680,
                crate::multibound::getters::set_center(
                    e,
                    crate::word_as(node),
                    crate::word_as(size)
                )
            );
            e.vcall(node, 0xb8, &args![position]);
        } else {
            let at = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(me))
            );
            let words = position_words(e, at);
            put_words(e, linked, words);
            let result = e.vcall(primitive, 0x14, &args![linked]).u32();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_ddc0,
                crate::cell_refs::components::ni_pointer_call_member_offset(
                    e,
                    crate::word_as(target),
                    crate::word_as(result)
                )
            );
        }
    } else if e.vcall(node, 0x8c, &args![]).i32() == 1 {
        let result = e.vcall(primitive, 0x14, &args![reference_position]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_ddc0,
            crate::cell_refs::components::ni_pointer_call_member_offset(
                e,
                crate::word_as(target),
                crate::word_as(result)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_9680,
            crate::multibound::getters::set_center(e, crate::word_as(node), crate::word_as(size))
        );
        e.vcall(node, 0xb8, &args![position]);
        let holder = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(primitive))
        );
        let rotation = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(holder))
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_96b0,
            crate::multibound::getters::set_axes(e, crate::word_as(node), crate::word_as(rotation))
        );
    }
    e.mem.free(scratch);
}

fn primitive_to_target(e: &mut Engine, primitive: u32, target: u32) {
    let scratch = e.mem.alloc(0x30);
    let first = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3fc0,
        crate::extra_data::records::primitive_radii(
            e,
            crate::word_as(primitive),
            crate::word_as(scratch)
        )
    );
    let z = e.mem.f32(first + 8);
    let second = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3fc0,
        crate::extra_data::records::primitive_radii(
            e,
            crate::word_as(primitive),
            crate::word_as(scratch + 0x0c)
        )
    );
    let x = e.mem.f32(second);
    let made = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_2dc0,
        crate::dispatch::math::point2_new(
            e,
            crate::word_as(scratch + 0x18),
            crate::word_as(x),
            crate::word_as(z)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_6a30,
        crate::extra_data::records::plane_set_size(e, crate::word_as(target), crate::word_as(made))
    );
    let holder = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(primitive))
    );
    let position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(holder))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69f0,
        crate::extra_data::records::plane_set_center(
            e,
            crate::word_as(target),
            crate::word_as(position)
        )
    );
    let holder = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(primitive))
    );
    let rotation = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(holder))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_6a70,
        crate::extra_data::records::plane_set_rotation(
            e,
            crate::word_as(target),
            crate::word_as(rotation)
        )
    );
    e.mem.free(scratch);
}

fn primitive_vectors(e: &mut Engine, this: u32, choice: &mut SoundChoice) {
    let scratch = e.mem.alloc(0x100);
    let matrix = scratch;
    let position = scratch + 0x30;
    let vector = scratch + 0x40;
    let moved = scratch + 0x50;
    let out = scratch + 0x60;
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa00,
        crate::refr_3d::collision::tes_object_refr_get_orientation(
            e,
            crate::word_as(this),
            crate::word_as(matrix)
        )
    );
    let at = e.vcall(this, SLOT_POSITION_PTR, &args![]).u32();
    let words = position_words(e, at);
    put_words(e, position, words);
    let list = extra_list_of(e, this);
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    );
    let box_vector = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3fc0,
        crate::extra_data::records::primitive_radii(e, crate::word_as(extra), crate::word_as(out))
    );
    let scale: f32 = e.global(MINUS_ONE);
    let scaled = e
        .call(0x004a_3760, &args![out + 0x10, scale, box_vector])
        .u32();
    let words = position_words(e, scaled);
    put_words(e, vector, words);
    let rotated = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_3ae0,
        crate::scene::maths::row_times(
            e,
            crate::word_as(out + 0x20),
            crate::word_as(vector),
            crate::word_as(matrix)
        )
    )
    .addr();
    let words = position_words(e, rotated);
    put_words(e, vector, words);
    let at = e.vcall(this, SLOT_POSITION_PTR, &args![]).u32();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(e, crate::word_as(vector), crate::word_as(at))
    );
    choice.direction = position_words(e, vector);
    let list = extra_list_of(e, this);
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    );
    let box_vector = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3fc0,
        crate::extra_data::records::primitive_radii(
            e,
            crate::word_as(extra),
            crate::word_as(out + 0x30)
        )
    );
    let words = position_words(e, box_vector);
    put_words(e, moved, words);
    let rotated = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_3ae0,
        crate::scene::maths::row_times(
            e,
            crate::word_as(out + 0x40),
            crate::word_as(moved),
            crate::word_as(matrix)
        )
    )
    .addr();
    let words = position_words(e, rotated);
    put_words(e, moved, words);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(e, crate::word_as(moved), crate::word_as(position))
    );
    choice.spawn_at = position_words(e, moved);
    std::mem::swap(&mut choice.spawn_at[1], &mut choice.direction[1]);
    e.mem.free(scratch);
}

fn push_front_value(e: &mut Engine, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn push_reference(e: &mut Engine, cell: Ptr<TESObjectCELL>, item: u32) {
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))
    ))
    .ptr::<()>();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn pushed(bits: u32, negate: bool) -> u32 {
    let bits = x87_quiet_bits(bits);
    if negate {
        bits ^ 0x8000_0000
    } else {
        bits
    }
}

fn put_vertex(e: &mut Engine, vertices: u32, index: u32, point: [u32; 3]) {
    for (word, value) in point.iter().enumerate() {
        e.mem
            .set_u32(vertices + 0xc * index + 4 * idx(word), *value);
    }
}

fn put_words(e: &mut Engine, at: u32, words: [u32; 3]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * idx(i), *word);
    }
}

fn quiet(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

fn rebuild_bound(e: &mut Engine, node: u32) {
    let scratch = e.mem.alloc(0x30);
    let angle_at = scratch;
    let extent_at = scratch + 0x10;
    let centre_at = scratch + 0x20;
    let rotation = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_8550, crate::nimain::matrix3::to_angle_axis(e, crate::word_as(rotation), crate::word_as(angle_at), crate::word_as(scratch + 4), crate::word_as(scratch + 8), crate::word_as(scratch + 12)); registers rotation, angle_at, scratch + 4, scratch + 8, scratch + 12);
    let angle = e.mem.f32(angle_at);
    let mut rotated = float_abs(e, angle) > e.global::<f64>(ROTATION_THRESHOLD);
    let bound_owner = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(node))
    );
    let mut bound = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(bound_owner))
    )
    .addr();
    let mut first = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(bound),
            0u32,
            crate::word_as(TYPE_BOUND_SOURCE),
            crate::word_as(TYPE_BOUND_TARGET_A),
            0u32
        )
    );
    let mut second = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(bound),
            0u32,
            crate::word_as(TYPE_BOUND_SOURCE),
            crate::word_as(TYPE_BOUND_TARGET_B),
            0u32
        )
    );
    let source = if first != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(first))
        )
    } else if second != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(second))
        )
    } else {
        ZERO_VECTOR
    };
    for i in 0..3 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(extent_at + 4 * i, word);
    }
    if rotated {
        let mut angle = angle;
        if angle < 0.0 {
            angle = narrow(f64::from(angle) + e.global::<f64>(TWO_PI));
            e.mem.set_f32(angle_at, angle);
        }
        let to_half = narrow(f64::from(angle) - e.global::<f64>(HALF_PI));
        let mut swap = float_abs(e, to_half) < e.global::<f64>(ROTATION_THRESHOLD);
        if !swap {
            let to_three_half = narrow(f64::from(angle) - e.global::<f64>(THREE_HALF_PI));
            swap = float_abs(e, to_three_half) < e.global::<f64>(QUARTER_TURN_THRESHOLD);
        }
        if swap {
            let (a, b) = (e.mem.u32(extent_at), e.mem.u32(extent_at + 4));
            e.mem.set_u32(extent_at, b);
            e.mem.set_u32(extent_at + 4, a);
            rotated = false;
        }
        let to_full = narrow(f64::from(angle) - e.global::<f64>(TWO_PI));
        if float_abs(e, to_full) < e.global::<f64>(FULL_TURN_THRESHOLD) {
            rotated = false;
        }
    }
    if rotated {
        first = 0;
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x48u32)
        );
        let created = if memory != 0 {
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x00c3_6310,
                crate::multibound::obb::construct(e, crate::word_as(memory))
            )
            .addr()
        } else {
            0
        };
        second = created;
        let rotation = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_96b0,
            crate::multibound::getters::set_axes(
                e,
                crate::word_as(created),
                crate::word_as(rotation)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_ddc0,
            crate::cell_refs::components::ni_pointer_call_member_offset(
                e,
                crate::word_as(bound_owner),
                crate::word_as(created)
            )
        );
        bound = created;
    }
    let position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    );
    for i in 0..3 {
        let word = e.mem.u32(position + 4 * i);
        e.mem.set_u32(centre_at + 4 * i, word);
    }
    let children = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_3470,
        crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
    );
    let only_child = if children == 1 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), 0u32)
        )
        .addr()
    } else {
        0
    };
    if only_child != 0 {
        let world_bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, only_child));
        let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world_bound));
        for i in 0..3 {
            let word = e.mem.u32(centre + 4 * i);
            e.mem.set_u32(centre_at + 4 * i, word);
        }
    }
    e.vcall(bound, 0xb8, &args![centre_at]);
    let scale = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_01e0,
        crate::ai::run_008cfbc0::speed(e, crate::word_as(node))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(extent_at), crate::word_as(scale))
    );
    if first != 0 {
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_9680,
            crate::multibound::getters::set_center(
                e,
                crate::word_as(first),
                crate::word_as(extent_at)
            )
        );
    }
    if second != 0 {
        engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_9680,
            crate::multibound::getters::set_center(
                e,
                crate::word_as(second),
                crate::word_as(extent_at)
            )
        );
    }
    e.vcall(node, 0xbc, &args![]);
    e.mem.free(scratch);
}

fn reference_orientation(e: &mut Engine, reference: Ptr) -> u32 {
    e.with_stack(0x24, |e, buffer| {
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fa00,
            crate::refr_3d::collision::tes_object_refr_get_orientation(
                e,
                crate::word_as(reference),
                crate::word_as(buffer)
            )
        )
        .addr()
    })
}

pub(crate) fn reference_position(e: &mut Engine, reference: Ptr) -> u32 {
    e.vcall(reference.addr(), REFERENCE_SLOT_POSITION, &args![])
        .u32()
}

fn reloaded(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}

fn remove_from_list(e: &mut Engine, node: u32, item: u32) {
    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                crate::word_as(item)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0063_1620,
            crate::pathing::obstacle_containers::obstacle_list_remove(
                e,
                crate::word_as(node),
                crate::word_as(pointer)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer))
        );
    });
}

fn rotation_changed(e: &mut Engine, node_owner: u32, refr: u32, scratch: u32) {
    let angles = scratch + 0x80;
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, angles));
    let matrix = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node_owner))
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(matrix), crate::word_as(angles), crate::word_as(angles + 4), crate::word_as(angles + 8)); registers matrix, angles, angles + 4, angles + 8);
    let flag_object = global_word(e, GLOBAL_FLAG_OBJECT);
    let old_flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(flag_object),
            crate::word_as(0u32)
        )
    ; words flag_object, 0u32))
    .u8();
    let [x, y, z] = [
        e.mem.u32(angles),
        e.mem.u32(angles + 4),
        e.mem.u32(angles + 8),
    ];
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5700,
        crate::cell_refs::components::tesobjectrefr_angle(
            e,
            crate::word_as(refr),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(flag_object),
            crate::word_as(old_flag)
        )
    ; words flag_object, old_flag);
}

fn say_play_sound(
    e: &mut Engine,
    this: u32,
    handle: u32,
    response_name: u32,
    ignore_3d: bool,
    variant: bool,
    read_lip_length: bool,
) {
    let buffer = e.mem.alloc(0x200);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            0x200u32,
            crate::word_as(response_name)
        )
    );
    if read_lip_length {
        let string = e.mem.alloc(8);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(string),
                crate::word_as(buffer),
                crate::word_as(0x200u32)
            )
        ));
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5ad0,
            crate::cell_refs::reference_updates::test_string_copy_into(e, crate::word_as(string))
        ))
        .bool()
        {
            let lip = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_52d0,
                crate::cell_refs::methods::lip_synch_anim_load_from_file(e, crate::word_as(string))
            );
            if lip != 0 {
                let frames = first_dword(e, lip);
                let divisor: f64 = e.global(FRAMES_PER_SECOND);

                let _length_seconds = narrow((x87_step(f64::from(frames)) / divisor).value());
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_5850,
                    crate::cell_refs::destroy::lip_synch_anim_scalar_deleting_destructor(
                        e,
                        crate::word_as(lip),
                        1u32
                    )
                );
            }
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(string))
        );
        e.mem.free(string);
    }

    let base_flags = 0u32;
    let has_3d = !ignore_3d && model_of(e, this) != 0;
    let flags = match (has_3d, variant) {
        (false, true) => base_flags | 0x101,
        (false, false) => base_flags | 0x105,
        (true, true) => base_flags | 0x102,
        (true, false) => {
            let flags = base_flags | 0x106;
            let jip =
                if e.jip_patches() & engine_core::extend::jip_patches::VOICE_MODULATION_FIX != 0 {
                    e.site(0x0057_8e16, &[flags])
                } else {
                    None
                };
            jip.unwrap_or(flags)
        }
    };
    assign_handle_by_filename(e, handle, buffer, flags);
    if !ignore_3d && model_of(e, this) != 0 {
        let model = model_of(e, this);
        let position = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(model))
        );
        let [x, y, z] = position_words(e, position);
        e.call(HANDLE_SET_POSITION, &args![handle, x, y, z]);
        let maximum = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_90d0,
            crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_max(e)
        );
        let minimum = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_90b0,
            crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_min(e)
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8be0,
            crate::bs_audio::handle::set_min_max(
                e,
                crate::word_as(handle),
                crate::word_as(minimum),
                crate::word_as(maximum)
            )
        );
        let model = model_of(e, this);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(handle),
                crate::word_as(model)
            )
        );
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8e60,
        crate::bs_audio::handle::set_completion_callback(
            e,
            crate::word_as(handle),
            crate::word_as(0x0057_90f0u32),
            crate::word_as(id)
        )
    );
    e.mem.free(buffer);
}

fn say_topic_as_actor(e: &mut Engine, actor: u32, topic: u32, flag: u8) {
    if process_of(e, actor) == 0 {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    let player = global_word(e, GLOBAL_PLAYER);
    let dialogue = e
        .call(0x0061_b320, &args![topic, actor, player, 0u32, 0u32, 1u32])
        .u32();
    e.mem.set_u8(actor + 0x7f, 1);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_bd60,
        crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
            e,
            crate::word_as(Ptr::<()>::new(actor)),
            crate::word_as(player)
        )
    );
    if e.vcall(actor, 0x214, &args![]).u32() == 0 {
        let process = process_of(e, actor);
        if e.vcall(process, 0x30c, &args![]).bool() {
            engine_core::typed_call!(crate::ai::FAMILY, 0x0088_1680, crate::ai::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false); words actor, 0u32);
            let process = process_of(e, actor);
            e.vcall(process, 0x1dc, &args![actor, 1u32]);
        }
    }
    let process = process_of(e, actor);
    e.vcall(
        process,
        0x2a4,
        &args![actor, topic, u32::from(flag), 1u32, 1u32, 0u32],
    );
    if dialogue != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c7b0,
            crate::interface::dialogue_item::dialogue_item_first_response(
                e,
                crate::word_as(dialogue)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(dialogue)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c850,
            crate::interface::dialogue_item::dialogue_item_run_result(
                e,
                crate::word_as(dialogue),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c850,
            crate::interface::dialogue_item::dialogue_item_run_result(
                e,
                crate::word_as(dialogue),
                1u32
            )
        );
        let list = extra_list_of(e, actor);
        e.call(0x005a_c750, &args![topic, list, 0x40000u32]);
    }
    let process = process_of(e, actor);
    if !e.vcall(process, 0x30c, &args![]).bool() {
        return;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_bd40,
        crate::cell_refs::components::tesobjectrefr_query_in_order_6(
            e,
            crate::word_as(Ptr::<()>::new(actor))
        )
    );
    let process = process_of(e, actor);
    let response = e.vcall(process, 0x248, &args![]).u32();
    if response == 0 {
        return;
    }
    let current = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(response)
        )
    );

    let record = e.mem.alloc(12);
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3150,
        crate::interface::interface_cpp::interface_get_full_help(e)
    ) != 0)
    {
        let holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
        let text = first_dword(e, holder);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        let buffer = e.mem.alloc(0x110);
        e.call(SPRINTF, &args![buffer, SUBTITLE_FORMAT, name, text]);
        let position = e.vcall(actor, SLOT_POSITION_PTR, &args![]).u32();
        let [x, y, z] = position_words(e, position);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_bd10,
            crate::cell_refs::lifecycle::tesobjectrefr_initialize_field_4(
                e,
                crate::word_as(Ptr::<()>::new(record)),
                0u32
            )
        );
        let [r0, r1, r2] = position_words(e, record);

        let player = e.global::<u32>(GLOBAL_PLAYER);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5210, crate::interface::interface_cpp::interface_show_subtitle(e, crate::word_as(buffer), crate::word_as(r0), crate::word_as(r1), crate::word_as(r2), crate::word_as(x), crate::word_as(y), crate::word_as(z), crate::word_as(player), 0u8); words buffer, r0, r1, r2, x, y, z, player, 0u32);
        e.mem.free(buffer);
    } else {
        let position = e.vcall(actor, SLOT_POSITION_PTR, &args![]).u32();
        let [x, y, z] = position_words(e, position);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_bd10,
            crate::cell_refs::lifecycle::tesobjectrefr_initialize_field_4(
                e,
                crate::word_as(Ptr::<()>::new(record)),
                0u32
            )
        );
        let [r0, r1, r2] = position_words(e, record);
        let holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
        let text = first_dword(e, holder);

        let player = e.global::<u32>(GLOBAL_PLAYER);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5210, crate::interface::interface_cpp::interface_show_subtitle(e, crate::word_as(text), crate::word_as(r0), crate::word_as(r1), crate::word_as(r2), crate::word_as(x), crate::word_as(y), crate::word_as(z), crate::word_as(player), 0u8); words text, r0, r1, r2, x, y, z, player, 0u32);
    }
    e.mem.free(record);
    let process = process_of(e, actor);
    e.vcall(process, 0x24c, &args![0u32]);
}

fn say_topic_as_object(e: &mut Engine, me: u32, topic: u32) {
    let model = e.vcall(me, SLOT_GET_3D, &args![]).u32();

    if !e.vcall(me, 0xfc, &args![]).bool() {
        return;
    }
    if model == 0 {
        let owner = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(me))
        );
        e.vcall(owner, 0x1d0, &args![]);
        return;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ad20,
        crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
            e,
            crate::word_as(Ptr::<()>::new(me)),
            crate::word_as(topic)
        )
    );
    let dialogue = e
        .call(0x0061_b320, &args![topic, me, 0u32, 0u32, 0u32, 0u32])
        .u32();
    if dialogue != 0 {
        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, dialogue));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_ace0,
            crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                e,
                crate::word_as(Ptr::<()>::new(me)),
                crate::word_as(info)
            )
        );
    }
    let player = global_word(e, GLOBAL_PLAYER);

    let handle = e.mem.alloc(16);
    e.vcall(
        me,
        0x13c,
        &args![handle, topic, player, 0u32, 0u32, 0u32, 0u32, 0u32],
    );
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me));
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8e60,
        crate::bs_audio::handle::set_completion_callback(
            e,
            crate::word_as(handle),
            crate::word_as(SAY_COMPLETION_CALLBACK),
            crate::word_as(id)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    e.mem.free(handle);
}

fn set_alpha(e: &mut Engine, this: Ptr, color: u32) {
    let alpha = x87_m32(e.mem.u32(color + 0xc));
    let clear = alpha < x87_load64(e.mem.u64(DOUBLE_THOUSANDTH));
    let object = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x28)
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(u32::from(clear))); words object, u32::from(clear));
}

fn setting_value(e: &mut Engine, setting: u32) -> f32 {
    let slot: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    ))
    .ptr();
    f32::from_bits(e.mem.u32(slot.addr()))
}

fn sound_carrying_type(form_type: u32) -> bool {
    matches!(
        form_type,
        0x0d | 0x15 | 0x17 | 0x1b | 0x1c | 0x1e | 0x1f | 0x20 | 0x22 | 0x23 | 0x2b
    )
}

fn sound_for_base_form(e: &mut Engine, this: u32, form_type: u32) -> SoundChoice {
    let zero = position_words(e, ZERO_VECTOR);
    let mut choice = SoundChoice {
        sound: 0,
        primitive: 0,
        direction: zero,
        spawn_at: zero,
    };
    match form_type {
        0x0d => {
            choice.sound = base_form_of(e, this);
            let list = extra_list_of(e, this);
            choice.primitive = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_fbe0,
                crate::extra_data::rooms::primitive(e, crate::word_as(list))
            );
            if choice.primitive != 0 {
                primitive_vectors(e, this, &mut choice);
            }
        }
        0x15 => {
            let base = base_form_of(e, this);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
            ) != 0
                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b250,
                    crate::forms::file_records::bgs_open_close_form_get_open_state(
                        e,
                        crate::word_as(this)
                    )
                ))
                .i32()
                    == 1
            {
                let loading = e.global::<u32>(GLOBAL_FLAG_OBJECT);
                if !engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loading))
                ) {
                    engine_core::typed_call!(crate::audio::FAMILY, 0x0083_25b0, crate::audio::radio::fn_008325b0(e, crate::word_as(this), 1u8); words this, 1u32);
                }
            }
            let base = base_form_of(e, this);
            choice.sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3a0,
                crate::forms::fields::read_u32_at_74(e, crate::word_as(base))
            );
        }
        0x17 => {
            let base = base_form_of(e, this);
            choice.sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3a0,
                crate::forms::fields::read_u32_at_74(e, crate::word_as(base))
            );
        }
        0x1b => {
            let base = base_form_of(e, this);
            choice.sound = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0091_85e0,
                crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(base))
            );
        }
        0x1c => {
            let base = base_form_of(e, this);
            choice.sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(base))
            );
        }
        0x1e => {
            let base = base_form_of(e, this);
            choice.sound = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_36b0,
                crate::magic::alchemy_item::cost_override(e, crate::word_as(base))
            ))
            .u32();
        }
        0x1f => {
            let base = base_form_of(e, this);
            choice.sound = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008c_dd90,
                crate::ai::run_008caa70::word_at_a8(e, crate::word_as(base))
            );
        }
        0x20 => {
            let base = base_form_of(e, this);
            choice.sound = e.mem.u32(base + 0x54);
        }
        0x22 => {
            let base = base_form_of(e, this);
            let adjusted = if base != 0 { base - 0x14 } else { 0 };
            choice.sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_3fa0,
                crate::forms::run_005e::explosion_id(e, crate::word_as(adjusted))
            );
        }
        0x23 => {
            let base = base_form_of(e, this);
            if base != 0
                && !engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2440,
                    crate::game_update::tes_cells::is_cell_water(e, crate::word_as(base))
                )
                && !engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_32c0,
                    crate::cell_refs::components::teswater_test_form_flag_8000000(
                        e,
                        crate::word_as(base)
                    )
                )
            {
                let inner = e.vcall(base, 0x140, &args![]).u32();
                if inner != 0 {
                    choice.sound = engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_7840,
                        crate::magic::effect_setting::enchant_effect(e, crate::word_as(inner))
                    );
                }
            }
        }
        0x2b if is_actor_ref(e, this) && e.vcall(this, 0x21c, &args![]).bool() => {
            let base = base_form_of(e, this);
            choice.sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_92d0,
                crate::forms::creature::pick_sound(e, crate::word_as(base), 0x15u32)
            );
        }
        _ => {}
    }
    choice
}

fn stamp_age(e: &mut Engine, slot: Ptr) -> f32 {
    let stamp = e.mem.u32(slot.addr());
    e.with_stack(4, |e, holder| {
        e.mem.set_u32(holder.addr(), stamp);
        {
            let parameters = args![holder];
            e.inline_helper().call(0x0043_5e00, &parameters).f32()
        }
    })
}

fn start_instance(e: &mut Engine, form: Ptr, strength: f32, target: Ptr) -> Ptr {
    let instance = new_form_instance(e, form, strength, target);
    list_and_sound(e, form, instance)
}

fn start_sound(e: &mut Engine, this: u32, choice: &SoundChoice) {
    let handle = e.mem.alloc(12);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
    );
    let list = extra_list_of(e, this);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8890,
        crate::extra_data::access::sound(e, crate::word_as(list), crate::word_as(handle))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
        let list = extra_list_of(e, this);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0140, crate::cell_refs::extra_list::remove_extra_of_type(e, crate::word_as(list), crate::word_as(EXTRA_TYPE_SOUND)); words list, EXTRA_TYPE_SOUND);
    }
    let sound = choice.sound;
    if sound != 0 {
        let primitive_flag = if choice.primitive != 0 {
            0x1000_0000
        } else {
            0
        };
        let scratch = e.mem.alloc(0x24);
        let data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_75d0,
            crate::cell_refs::reference_updates::copy_water_matrix(
                e,
                crate::word_as(sound),
                crate::word_as(scratch)
            )
        ))
        .u32();
        let positional = if e.mem.u32(data + 4) & 0x10 != 0 {
            0x10
        } else {
            0
        };
        e.mem.free(scratch);
        let temporary = e.mem.alloc(12);
        if choice.primitive != 0 {
            let [x, y, z] = choice.spawn_at;
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let made = e
                .call(
                    AUDIO_SPAWN_AT,
                    &args![audio, temporary, id, primitive_flag | 0x2012, x, y, z, 0u32],
                )
                .u32();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(made)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
            let [x, y, z] = choice.direction;
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ba0,
                crate::bs_audio::handle::fn_00ad8ba0(
                    e,
                    crate::word_as(handle),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z)
                )
            );
        } else if positional != 0 {
            let at = e.vcall(this, SLOT_POSITION_PTR, &args![]).u32();
            let [x, y, z] = position_words(e, at);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let made = e
                .call(
                    AUDIO_SPAWN_AT,
                    &args![audio, temporary, id, positional | 0x2002, x, y, z, 0u32],
                )
                .u32();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(made)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        } else {
            e.mem.set_u32(this + 0x1c, sound);
        }
        e.mem.free(temporary);
        let list = extra_list_of(e, this);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a800,
            crate::extra_data::setters::set_sound(e, crate::word_as(list), crate::word_as(handle))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    e.mem.free(handle);
}

fn teleport_owner_test(e: &mut Engine, this: u32, check_player: bool) -> bool {
    let teleport = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    ))
    .u32();
    if teleport == 0 {
        return false;
    }
    let cell = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_a2b0,
        crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
            e,
            crate::word_as(teleport)
        )
    );
    let mut owner = 0;
    let mut evil = false;
    if cell != 0 {
        owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
        );
        if owner != 0 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() == 8 {
            evil = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d7c0, crate::forms::actor_base_data::faction_flag_2(e, crate::word_as(owner)));
        } else if owner != 0 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() == 0x2a {
            evil = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d740, crate::forms::actor_base_data::in_evil_factions_only(e, crate::word_as(owner + 0x30)));
        }
    }
    if cell == 0
        || owner == 0
        || !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_43e0,
            crate::cell_refs::operations::tesobjectcell_test_cell_flag_20(e, crate::word_as(cell))
        )
        || evil
    {
        return false;
    }
    if check_player {
        let player = e.global::<u32>(GLOBAL_PLAYER);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6ca0,
            crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank(
                e,
                crate::word_as(cell),
                crate::word_as(player)
            )
        ) {
            return false;
        }
    }
    true
}

fn world_space(e: &mut Engine, cell: Ptr<TESObjectCELL>) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
    ))
    .ptr()
}

// Typed from 00435e40
pub fn extra_friend_hits_remove_old_hits(e: &mut Engine, this: Ptr<ExtraFriendHits>) {
    let hits = this.at(ExtraFriendHits::Hits);
    let mut index: u32 = 0;
    while index < array_size(e, hits) {
        let slot = array_slot(e, hits, index);
        let age = stamp_age(e, slot);
        let setting = setting_value(e, HIT_SETTING_REMOVE);
        if (setting as f64) < (age as f64) {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009a_4320,
                crate::ai::methods::bs_simple_array_body_part_move_items(
                    e,
                    crate::word_as(hits),
                    crate::word_as(index),
                    1u32
                )
            );
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00436780
pub fn copy_talking_object(
    e: &mut Engine,
    _unused_this: Ptr,
    base_object: Ptr,
    source: Ptr,
) -> Ptr {
    if source.is_null() {
        return Ptr::NULL;
    }
    let object = new_object(e, 0x88, MOBILE_OBJECT_CONSTRUCT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(object),
            crate::word_as(base_object)
        )
    );
    let persists = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_53d0, crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(source)); registers source).u32() & 0xff;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_5480, crate::cell_refs::refr_animation::set_ref_persists(e, crate::word_as(object), crate::word_as(persists)); words object, persists);
    let position = typed_call!(crate::dispatch::FAMILY,0x0043_6aa0,crate::dispatch::refs::position(e, source); inline);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(object),
            crate::word_as(position)
        )
    );
    let rotation = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(source))
    );
    let words = [
        e.mem.u32(rotation),
        e.mem.u32(rotation + 4),
        e.mem.u32(rotation + 8),
    ];
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5700,
        crate::cell_refs::components::tesobjectrefr_angle(
            e,
            crate::word_as(object),
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2])
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_bf00,
        crate::forms::fields::bgsmovablestatic_write_u32_at_6c(
            e,
            crate::word_as(object),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(crate::ai::FAMILY, 0x0089_8280, crate::ai::actor_p3::fn_00898280(e, crate::word_as(object), 1u8); words object, 1u32);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_5ae0,
        crate::ai::mobile_object_dialogue::expire_said_once(e, crate::word_as(object))
    );

    let mut cell_set = false;
    if engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(source))
    ) != 0
    {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(source))
        );
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        ) {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(source))
            );
            e.vcall(object, 0x228, &args![cell]);
            cell_set = true;
        }
    }
    if !cell_set {
        let persistent = e.vcall(source.addr() + 0x18, 0, &args![]).u32();
        if persistent != 0 {
            let extra_list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(object)
                )
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d390,
                crate::extra_data::packages::set_persistent_cell(
                    e,
                    crate::word_as(extra_list),
                    crate::word_as(persistent)
                )
            );
        } else {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(source))
            );
            e.vcall(object, 0x228, &args![cell]);
        }
    }

    let player = e.mem.u32(PLAYER);
    let player_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    if player_process != 0 {
        let kind = typed_call!(
            leaf::FAMILY,
            0x0045_cd60,
            leaf::word_at_28(e, player_process)
        );
        let process = match kind {
            0 => new_object(e, 0x46c, HIGH_PROCESS_CONSTRUCT),
            1 => new_object(e, 0x25c, PROCESS_CONSTRUCT_25C),
            2 => new_object(e, 200, PROCESS_CONSTRUCT_0C8),
            3 => new_object(e, 0xb4, PROCESS_CONSTRUCT_0B4),
            _ => 0,
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0040_7800,
            crate::ai::fields::middle_high_process_set_saved_acquire_object(
                e,
                crate::word_as(object),
                crate::word_as(process)
            )
        );
        let kind = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_d450,
            crate::ai::process_lists::add_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(object),
                crate::word_as(kind),
                0u32,
                0u32,
                0u32
            )
        );
    }
    Ptr::new(object)
}

// Typed from 00436cb0
pub fn construct_faction_changes(
    e: &mut Engine,
    this: Ptr<ExtraFactionChanges>,
) -> Ptr<ExtraFactionChanges> {
    construct_base(
        e,
        this.cast(),
        TYPE_FACTION_CHANGES,
        EXTRA_FACTION_CHANGES_VTABLE,
    );
    let list = new_object(e, 8, SIMPLE_LIST_CONSTRUCT);
    e.set(this, ExtraFactionChanges::pFactionChanges, Ptr::new(list));
    this
}

// Typed from 00436e10
pub fn expel_from_faction(e: &mut Engine, this: Ptr<ExtraFactionChanges>, faction: Ptr) {
    let head = e.get(this, ExtraFactionChanges::pFactionChanges);
    if let Some(entry) = find_faction_entry(e, head.addr(), faction) {
        e.set(entry, FactionRank::cRank, 0xff);
        return;
    }
    if e.get(this, ExtraFactionChanges::pFactionChanges).is_null() {
        let list = new_object(e, 8, SIMPLE_LIST_CONSTRUCT);
        e.set(this, ExtraFactionChanges::pFactionChanges, Ptr::new(list));
    }
    let list = e.get(this, ExtraFactionChanges::pFactionChanges);
    add_faction_entry(e, list, faction, 0xff);
}

// Typed from 00436f20
pub fn update_faction_rank(e: &mut Engine, this: Ptr<ExtraFactionChanges>, faction: Ptr, rank: u8) {
    let head = e.get(this, ExtraFactionChanges::pFactionChanges);
    if let Some(entry) = find_faction_entry(e, head.addr(), faction) {
        e.set(entry, FactionRank::cRank, rank);
    }
}

// Typed from 00436f80
pub fn set_or_add_faction_rank(
    e: &mut Engine,
    this: Ptr<ExtraFactionChanges>,
    faction: Ptr,
    rank: u8,
) {
    let head = e.get(this, ExtraFactionChanges::pFactionChanges);
    if let Some(entry) = find_faction_entry(e, head.addr(), faction) {
        e.set(entry, FactionRank::cRank, rank);
        return;
    }
    let list = e.get(this, ExtraFactionChanges::pFactionChanges);
    add_faction_entry(e, list, faction, rank);
}

// Typed from 004370f0
pub fn merge_faction_changes(e: &mut Engine, this: Ptr<ExtraFactionChanges>, other: Ptr) {
    e.with_stack(0x10, |e, map| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_83e0,
            crate::extra_data::object_templates::fn_004383e0(e, crate::word_as(map), 0x25u32)
        );
        let mut node = e.get(this, ExtraFactionChanges::pFactionChanges).addr();
        while node != 0 && node_item(e, node) != 0 {
            let entry = Ptr::<FactionRank>::new(node_item(e, node));
            node = node_next(e, node);
            e.set(entry, FactionRank::cRank, 0xff);
            let faction = e.get(entry, FactionRank::pFaction);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0055_94e0, crate::forms::unplaced_a_005::creature_notes_misc::map_set_at_u8(e, crate::word_as(map), crate::word_as(faction), crate::word_as(1u32)); words map, faction, 1u32);
        }
        if !other.is_null() {
            let mut node = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x005d_8a70, engine_core::typed::shared::address_plus_2c(e, crate::word_as(other.addr() + 0x30)));
            while node != 0 && node_item(e, node) != 0 {
                let entry = Ptr::<FactionRank>::new(node_item(e, node));
                node = node_next(e, node);
                let faction = e.get(entry, FactionRank::pFaction);
                let recorded = e.with_stack(4, |e, value| {
                    let found = e
                        .call(FACTION_MAP_LOOKUP, &args![map, faction, value])
                        .bool();
                    found && e.mem.u8(value.addr()) != 0
                });
                if !recorded {
                    let list = e.get(this, ExtraFactionChanges::pFactionChanges);
                    add_faction_entry(e, list, faction, 0xff);
                }
            }
        }
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_88a0,
            crate::extra_data::object_templates::fn_004388a0(e, crate::word_as(map))
        );
    });
}

// Typed from 00437290
pub fn extra_radio_data_compare(e: &mut Engine, this: Ptr<ExtraRadioData>, other: Ptr) -> bool {
    let Some(cast) = compare_start(e, this.cast(), other, EXTRA_RADIO_DATA_TYPE) else {
        return true;
    };
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(payload(this)),
            crate::word_as(payload(cast)),
            0x10u32
        )
    ))
    .u32()
        != 0
}

// Typed from 00437300
pub fn extra_combat_style_compare(e: &mut Engine, this: Ptr<ExtraCombatStyle>, other: Ptr) -> bool {
    let Some(cast) = compare_start(e, this.cast(), other, EXTRA_COMBAT_STYLE_TYPE) else {
        return true;
    };
    e.mem.u32(this.addr() + 0xc) != e.mem.u32(cast.addr() + 0xc)
}

// Typed from 004373c0
pub fn extra_ammo_compare(e: &mut Engine, this: Ptr<ExtraAmmo>, other: Ptr) -> bool {
    let Some(cast) = compare_start(e, this.cast(), other, EXTRA_AMMO_TYPE) else {
        return true;
    };
    if e.mem.u32(this.addr() + 0x10) != e.mem.u32(cast.addr() + 0x10) {
        return true;
    }
    e.mem.u32(this.addr() + 0xc) != e.mem.u32(cast.addr() + 0xc)
}

// Typed from 00437440
pub fn construct_daily_topic(
    e: &mut Engine,
    this: Ptr<ExtraSayTopicInfoOnceADay>,
) -> Ptr<ExtraSayTopicInfoOnceADay> {
    construct_base(
        e,
        this.cast(),
        TYPE_SAY_TOPIC_INFO_ONCE_A_DAY,
        EXTRA_SAY_TOPIC_INFO_ONCE_A_DAY_VTABLE,
    );
    let list = new_object(e, 8, SIMPLE_LIST_CONSTRUCT);
    e.set(
        this,
        ExtraSayTopicInfoOnceADay::pListofSaidOnceTopicInfos,
        Ptr::new(list),
    );
    this
}

// Typed from 004375c0
pub fn destroy_daily_topic(e: &mut Engine, this: Ptr<ExtraSayTopicInfoOnceADay>) {
    e.mem
        .set_u32(this.addr(), EXTRA_SAY_TOPIC_INFO_ONCE_A_DAY_VTABLE);
    let list = e
        .get(this, ExtraSayTopicInfoOnceADay::pListofSaidOnceTopicInfos)
        .addr();
    while list != 0 && node_item(e, list) != 0 {
        let item = node_item(e, list);
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
    }
    let list = e.get(this, ExtraSayTopicInfoOnceADay::pListofSaidOnceTopicInfos);
    if !list.is_null() {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00437850
pub fn update_water_zone_map(e: &mut Engine, this: Ptr<ExtraWaterZoneMap>, zone: u32, add: bool) {
    let map = this.addr() + 0xc;
    let lowest = e.global::<f32>(LOWEST_FLOAT);
    if add {
        e.with_stack(4, |e, count| {
            e.mem.set_u32(count.addr(), 0);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(map),
                    crate::word_as(zone),
                    crate::word_as(count)
                )
            );
        });
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(e, crate::word_as(map), crate::word_as(zone), 1u32)
        );
        if lowest < f32::from_bits(e.mem.u32(zone + 0x18)) {
            e.set(this, ExtraWaterZoneMap::pHighestWaterZone, Ptr::new(zone));
        }
        return;
    }
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(zone),
                crate::word_as(slot)
            )
        );
        e.mem.u32(slot.addr()) as i32
    });
    if count > 1 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(map),
                crate::word_as(zone),
                (count - 1) as u32
            )
        );
        return;
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(e, crate::word_as(map), crate::word_as(zone))
    );
    let first = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    e.with_stack(12, |e, slots| {
        let position = slots.addr();
        let key = slots.addr() + 4;
        let value = slots.addr() + 8;
        e.mem.set_u32(position, first);
        let mut best = lowest;
        while e.mem.u32(position) != 0 {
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
            let candidate = e.mem.u32(key);
            let height = f32::from_bits(e.mem.u32(candidate + 0x18));
            if best < height {
                best = height;
                e.set(
                    this,
                    ExtraWaterZoneMap::pHighestWaterZone,
                    Ptr::new(candidate),
                );
            }
        }
    });
}

// Typed from 00437d10
pub fn destroy_swim_breadcrumbs(e: &mut Engine, this: Ptr<ExtraFollowerSwimBreadcrumbs>) {
    e.mem
        .set_u32(this.addr(), EXTRA_FOLLOWER_SWIM_BREADCRUMBS_VTABLE);
    let list = this.addr() + 0x20;
    let mut node = list;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let crumb = e.mem.u32(slot);
        if crumb != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(crumb), 1u32)
            );
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        e.mem.set_u32(slot, 0);
        node = node_next(e, node);
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00437e50
pub fn append_swim_breadcrumb(
    e: &mut Engine,
    this: Ptr<ExtraFollowerSwimBreadcrumbs>,
    state: u32,
    x: u32,
    y: u32,
    z: u32,
    nav_mesh: u32,
) -> bool {
    if state == 0 {
        return false;
    }
    let mut appended = false;
    let current = e.get(this, ExtraFollowerSwimBreadcrumbs::eLeaderState);
    if state != current && current != 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x24u32)
        )
        .addr();
        let crumb = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7c10,
                crate::cell_refs::methods::extradataobjects_construct_2(
                    e,
                    crate::word_as(Ptr::<()>::new(memory))
                )
            )
            .addr()
        };
        for offset in [0u32, 4, 8] {
            let word = e.mem.u32(this.addr() + 0x10 + offset);
            e.mem.set_u32(crumb + offset, word);
        }
        let old_nav_mesh = e.get(this, ExtraFollowerSwimBreadcrumbs::LeaderNavMeshID);
        e.mem.set_u32(crumb + 0xc, old_nav_mesh);
        e.mem.set_u32(crumb + 0x10, x);
        e.mem.set_u32(crumb + 0x14, y);
        e.mem.set_u32(crumb + 0x18, z);
        e.mem.set_u32(crumb + 0x1c, nav_mesh);
        e.mem.set_u8(crumb + 0x20, (state == 2) as u8);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), crumb);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(this.addr() + 0x20),
                    crate::word_as(slot)
                )
            );
        });
        appended = true;
    }
    e.mem.set_u32(this.addr() + 0x10, x);
    e.mem.set_u32(this.addr() + 0x14, y);
    e.mem.set_u32(this.addr() + 0x18, z);
    e.set(
        this,
        ExtraFollowerSwimBreadcrumbs::LeaderNavMeshID,
        nav_mesh,
    );
    e.set(this, ExtraFollowerSwimBreadcrumbs::eLeaderState, state);
    appended
}

// Typed from 004a4cc0
pub fn equal_float_lanes(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    (0..4u32).all(|i| {
        x87_m32(e.mem.u32(other.addr() + 4 * i)) == x87_m32(e.mem.u32(this.addr() + 4 * i))
    })
}

// Typed from 004a53e0
pub fn bgs_primitive_plane_set_color(e: &mut Engine, this: Ptr, color: Ptr) {
    let t = this.addr();
    crate::dispatch::copy_words(e, color.addr(), t + 8, 4);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) != 0 {
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                e,
                crate::word_as(geometry)
            )
        )
        .addr();
        let colors = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, data));
        crate::dispatch::copy_words(e, t + 8, colors + 0x70, 4);
        for to in (0..7u32).rev() {
            crate::dispatch::copy_words(e, colors + 0x10 * (to + 1), colors + 0x10 * to, 4);
        }
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, crate::word_as(data), 4u32)
        );
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x28)) != 0 {
        set_alpha(e, this, color.addr());
    }
}

// Typed from 004a55a0
pub fn bgs_primitive_plane_set_radii(e: &mut Engine, this: Ptr, size: Ptr) {
    let t = this.addr();
    let s = size.addr();
    for (index, magnitude) in [(0u32, true), (1, false), (2, true)] {
        let value = if magnitude {
            let at = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_51b0,
                crate::cell_refs::methods::bgsprimitive_get_stride(
                    e,
                    crate::word_as(size),
                    crate::word_as(index)
                )
            );
            let value = reloaded(e.mem.u32(at));
            let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(value)); registers value).f64();
            reloaded(x87_store32(result))
        } else {
            x87_store32(0.0)
        };
        let at = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_51b0,
            crate::cell_refs::methods::bgsprimitive_get_stride(
                e,
                crate::word_as(size),
                crate::word_as(index)
            )
        );
        e.mem.set_u32(at, value);
    }
    for word in 0..3u32 {
        let v = e.mem.u32(s + 4 * word);
        e.mem.set_u32(t + 0x18 + 4 * word, v);
    }
    let kept = Ptr::new(t + 0x18);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) != 0 {
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                e,
                crate::word_as(geometry)
            )
        )
        .addr();
        let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        for (index, signs) in CORNERS.iter().enumerate() {
            let point = corner(e, kept, *signs);
            put_vertex(e, vertices, idx(index), point);
        }
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, crate::word_as(data), 1u32)
        );
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x28)) != 0 {
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x28));
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                e,
                crate::word_as(geometry)
            )
        )
        .addr();
        let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        for index in 0..4u32 {
            let point = corner(e, kept, CORNERS[index as usize]);
            put_vertex(e, vertices, index, point);
        }
        copy_vertex(e, vertices, 4, 0);
        for (index, corner_index) in [(5u32, 4usize), (6, 7), (7, 6), (8, 5)] {
            let point = corner(e, kept, CORNERS[corner_index]);
            put_vertex(e, vertices, index, point);
        }
        for (to, from) in [
            (9u32, 5u32),
            (10, 3),
            (11, 6),
            (12, 1),
            (13, 8),
            (14, 2),
            (15, 7),
        ] {
            copy_vertex(e, vertices, to, from);
        }
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, crate::word_as(data), 1u32)
        );
    }
    e.with_stack(0x40, |e, frame| {

        let point = frame.addr();
        let bound = point + 0x10;
        let zero = x87_store32(0.0);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(zero), 0u8, 0u8); words point, zero, 0u32, 0u32);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c)) == 0 {
            return;
        }
        let mut radius = reloaded(e.mem.u32(s));
        if x87_m32(e.mem.u32(s)) < x87_m32(e.mem.u32(s + 4))
            && x87_m32(e.mem.u32(s + 8)) < x87_m32(e.mem.u32(s + 4))
        {
            radius = reloaded(e.mem.u32(s + 4));
        }
        if x87_m32(e.mem.u32(s + 4)) < x87_m32(e.mem.u32(s + 8))
            && x87_m32(e.mem.u32(s)) < x87_m32(e.mem.u32(s + 8))
        {
            radius = reloaded(e.mem.u32(s + 8));
        }
        engine_core::typed_call!(crate::havok::FAMILY,0x0062_40d0,crate::havok::collision_listener::construct_record(e,crate::word_as(bound)));
        typed_call!(crate::culling::FAMILY,0x004a_51d0,crate::culling::update::set_center_and_radius(e,
            Ptr::new(bound),
            Ptr::new(WORLD_ORIGIN),
            f32::from_bits(reloaded(radius))); inline);
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_5200, crate::cell_refs::operations::bgsprimitive_query_offset(e, crate::word_as(Ptr::<()>::new(geometry)), crate::word_as(Ptr::<()>::new(bound))));
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point)));
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        e.vcall(node, 0xb8, &args![point]);
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(geometry)));
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        e.vcall(node, 0xbc, &[]);
    });
}

// Typed from 004a5f50
pub fn bgs_primitive_plane_make_occlusion_plane(e: &mut Engine, this: Ptr) -> u32 {
    make_plane_object(e, this, 0xfc, |e, block, center, size, rotation| {
        e.inline_helper()
            .call(0x004a_5ff0, &args![block, center, size, rotation])
            .ptr()
    })
}

// Typed from 004a6150
pub fn bgs_primitive_plane_make_portal(e: &mut Engine, this: Ptr) -> u32 {
    make_plane_object(e, this, 0x108, |e, block, center, size, rotation| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_61f0,
            crate::cell_refs::operations::bgsprimitive_construct_2(
                e,
                crate::word_as(block),
                crate::word_as(center),
                crate::word_as(size),
                crate::word_as(rotation)
            )
        ))
        .ptr()
    })
}

// Typed from 004a64e0
pub fn color_box_vertices(e: &mut Engine, this: Ptr, color: Ptr) {
    let t = this.addr();
    crate::dispatch::copy_words(e, color.addr(), t + 8, 4);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) != 0 {
        paint_geometry(e, this, t + 0x24);
        paint_geometry(e, this, t + 0x28);
        set_alpha(e, this, color.addr());
    }
}

// Typed from 004a6640
pub fn build_box_geometry(e: &mut Engine, this: Ptr, size: Ptr) {
    let t = this.addr();
    let s = size.addr();
    for i in 0..3u32 {
        let at = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_51b0,
            crate::cell_refs::methods::bgsprimitive_get_stride(
                e,
                crate::word_as(size),
                crate::word_as(i)
            )
        );
        let value = x87_quiet_bits(e.mem.u32(at));
        let magnitude = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(value)); registers value).f64();
        let stored = x87_store32(magnitude);
        let at = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_51b0,
            crate::cell_refs::methods::bgsprimitive_get_stride(
                e,
                crate::word_as(size),
                crate::word_as(i)
            )
        );
        e.mem.set_u32(at, x87_quiet_bits(stored));
    }
    for word in 0..3u32 {
        let v = e.mem.u32(s + 4 * word);
        e.mem.set_u32(t + 0x18 + 4 * word, v);
    }
    let kept: Ptr = Ptr::new(t + 0x18);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) != 0 {
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                e,
                crate::word_as(geometry)
            )
        )
        .addr();
        let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        for (corner, signs) in CORNERS.iter().enumerate() {
            let z_at = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_51b0,
                crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(kept), 2u32)
            );
            let z = pushed(e.mem.u32(z_at), signs[2]);
            let y_at = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_51b0,
                crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(kept), 1u32)
            );
            let y = pushed(e.mem.u32(y_at), signs[1]);
            let x_at = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_51b0,
                crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(kept), 0u32)
            );
            let x = pushed(e.mem.u32(x_at), signs[0]);
            e.with_stack(0xc, |e, point| {
                let made = typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, point, x, y, z)
                );
                for word in 0..3u32 {
                    let v = e.mem.u32(made + 4 * word);
                    e.mem.set_u32(vertices + 0xc * idx(corner) + 4 * word, v);
                }
            });
        }
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, crate::word_as(data), 1u32)
        );
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x28)) != 0 {
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x28));
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                e,
                crate::word_as(geometry)
            )
        )
        .addr();
        let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        let mut scale = [0u32; 3];
        for (i, word) in scale.iter_mut().enumerate() {
            *word = e.mem.u32(s + 4 * idx(i));
        }
        let small = x87_load64(e.mem.u64(DOUBLE_SMALL));
        for word in scale.iter_mut() {
            let magnitude = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(*word))); registers x87_quiet_bits(*word))
                .f64();
            if magnitude < small {
                *word = x87_quiet_bits(e.mem.u32(FLOAT_SMALL));
            }
        }
        let zero = x87_load64(e.mem.u64(DOUBLE_ZERO));
        let mut index: i32 = 0;
        while index
            < i32::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8ae0,
                crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
            ))
        {
            let vertex = vertices.wrapping_add((index as u32).wrapping_mul(0xc));
            for c in 0..3u32 {
                let sign = if x87_m32(e.mem.u32(vertex + 4 * c)) < zero {
                    x87_quiet_bits(e.mem.u32(FLOAT_MINUS_ONE))
                } else {
                    x87_store32(1.0)
                };
                e.mem.set_u32(vertex + 4 * c, x87_quiet_bits(sign));
            }
            for (c, factor) in scale.iter().enumerate() {
                let at = vertex + 4 * idx(c);
                let v = x87_store32(x87_mul(x87_load32(e.mem.u32(at)), x87_m32(*factor)));
                e.mem.set_u32(at, v);
            }
            engine_core::typed_call!(
                crate::particles::FAMILY,
                0x00a6_7090,
                crate::particles::data::mark_as_changed(e, crate::word_as(data), 1u32)
            );
            index += 1;
        }
    }
    e.with_stack(0x40, |e, frame| {

        let point = frame.addr();
        let bound = point + 0x10;
        let zero = x87_store32(0.0);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(zero), 0u8, 0u8); words point, zero, 0u32, 0u32);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c)) == 0 {
            return;
        }
        let first = e.mem.u32(s);
        let second = e.mem.u32(s + 4);
        let third = e.mem.u32(s + 8);
        let mut radius = x87_quiet_bits(first);
        if x87_m32(first) < x87_m32(second) && x87_m32(third) < x87_m32(second) {
            radius = x87_quiet_bits(e.mem.u32(s + 4));
        }
        if x87_m32(e.mem.u32(s + 4)) < x87_m32(e.mem.u32(s + 8))
            && x87_m32(e.mem.u32(s)) < x87_m32(e.mem.u32(s + 8))
        {
            radius = x87_quiet_bits(e.mem.u32(s + 8));
        }
        engine_core::typed_call!(crate::havok::FAMILY,0x0062_40d0,crate::havok::collision_listener::construct_record(e,crate::word_as(bound)));
        typed_call!(crate::culling::FAMILY,0x004a_51d0,crate::culling::update::set_center_and_radius(e,
            Ptr::new(bound),
            Ptr::new(WORLD_ORIGIN),
            f32::from_bits(x87_quiet_bits(radius))); inline);
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_5200, crate::cell_refs::operations::bgsprimitive_query_offset(e, crate::word_as(geometry), crate::word_as(bound)));
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point)));
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(geometry)));
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        e.vcall(node, 0xbc, &args![]);
    });
}

// Typed from 004a6e30
pub fn box_multibound_shape(e: &mut Engine, this: Ptr, angles: Ptr) -> u32 {
    let t = this.addr();
    let a = angles.addr();
    let small = x87_load64(e.mem.u64(DOUBLE_SMALL));
    let mut rotated = false;
    for i in 0..3u32 {
        let angle = reloaded(e.mem.u32(a + 4 * i));
        let magnitude = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(angle)); registers angle).f64();
        if magnitude > small {
            rotated = true;
        }
    }
    if rotated {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x48u32)
        );
        let shape = if block == 0 {
            0
        } else {
            {
                let parameters = args![
                    Ptr::<()>::new(block),
                    Ptr::<()>::new(WORLD_ORIGIN),
                    Ptr::<()>::new(t + 0x18),
                    Ptr::<()>::new(IDENTITY_ROTATION)
                ];
                e.inline_helper().call(0x004a_70b0, &parameters).ptr::<()>()
            }
            .addr()
        };
        e.with_stack(0x24, |e, matrix| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            let x = reloaded(e.mem.u32(a));
            let y = reloaded(e.mem.u32(a + 4));
            let z = reloaded(e.mem.u32(a + 8));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9540, crate::nimain::matrix3::from_euler_angles_xyz(e, crate::word_as(matrix), crate::word_as(x), crate::word_as(y), crate::word_as(z)); registers matrix, x, y, z);
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0043_96b0,
                crate::multibound::getters::set_axes(
                    e,
                    crate::word_as(shape),
                    crate::word_as(matrix)
                )
            );
        });
        shape
    } else {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x24u32)
        );
        if block == 0 {
            0
        } else {
            {
                let parameters = args![
                    Ptr::<()>::new(block),
                    Ptr::<()>::new(WORLD_ORIGIN),
                    Ptr::<()>::new(t + 0x18)
                ];
                e.inline_helper().call(0x004a_6fc0, &parameters).ptr::<()>()
            }
            .addr()
        }
    }
}

// Typed from 004a7240
pub fn bgs_primitive_sphere_is_inside(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    let radius = e.mem.u32(this.addr() + 0x18);
    let squared = x87_mul(x87_load32(radius), x87_m32(radius));
    let length = f64::from(
        typed_call!(crate::pathing::FAMILY,0x004a_7290,crate::pathing::point::length_squared(e,point.cast()); inline),
    );
    length < squared
}

// Typed from 004a72d0
pub fn bgs_primitive_sphere_build(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) == 0 {
        let colors_block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x700u32)
        )
        .addr();
        let colors = if colors_block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(colors_block),
                    0x10u32,
                    crate::word_as(SPHERE_VERTICES),
                    0x004a_7800u32
                )
            );
            colors_block
        };
        let points_block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x540u32)
        )
        .addr();
        let points = if points_block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(points_block),
                    0xcu32,
                    crate::word_as(SPHERE_VERTICES),
                    crate::word_as(MEMBER_18_SET_UP)
                )
            );
            points_block
        };
        let indices = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xe0u32)
        )
        .addr();
        let radius = e.mem.u32(t + 0x18);
        for index in 0..SPHERE_VERTICES {
            for c in 0..3u32 {
                let unit = e.mem.u64(SPHERE_POINTS + index * 0x18 + 8 * c);
                let unit = x87_store32(x87_load64(unit));
                let value = x87_store32(x87_mul(x87_load32(unit), x87_m32(radius)));
                e.mem
                    .set_u32(points.wrapping_add(index * 0xc + 4 * c), value);
            }
            crate::dispatch::copy_words(e, t + 8, colors.wrapping_add(index << 4), 4);
            e.mem
                .set_u16(indices.wrapping_add(index * 2), low_half(index));
        }
        let lengths = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 2u32)
        )
        .addr();
        e.mem.set_u16(lengths, low_half(SPHERE_VERTICES));
        let strips_block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xc4u32)
        );
        let geometry = if strips_block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1c40, crate::nimain::tri_strips::construct_with_arrays(e, crate::word_as(strips_block), crate::word_as(SPHERE_VERTICES), crate::word_as(points), crate::word_as(0u32), crate::word_as(colors), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0x6eu32), crate::word_as(1u32), crate::word_as(lengths), crate::word_as(indices)); registers strips_block, SPHERE_VERTICES, points, 0u32, colors, 0u32, 0u32, 0u32, 0x6eu32, 1u32, lengths, indices)
            .u32()
        };
        let property_block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x80u32)
        );
        let property = if property_block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_fc90,
                crate::shader::unlit::construct(e, engine_core::ptr::Ptr::new(property_block))
            )
            .addr()
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_8060,
            crate::ai::lifecycle::low_process_set_number_of_items_activated(
                e,
                crate::word_as(property),
                crate::word_as(0x21u32)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(geometry),
                crate::word_as(property)
            )
        );
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(geometry), crate::word_as(0u32), crate::word_as(0u32)); words geometry, 0u32, 0u32);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + 0x24),
                crate::word_as(geometry)
            )
        );
        let alpha_block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x1cu32)
        );
        let alpha = if alpha_block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_91c0,
                crate::cell_refs::operations::ni_alpha_property_construct(
                    e,
                    crate::word_as(alpha_block)
                )
            )
            .addr()
        };
        e.with_stack(0xc, |e, locals| {

            let pointer = locals.addr();
            engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(pointer), crate::word_as(alpha)));
            let text = pointer + 4;
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(text), crate::word_as(ALPHA_NAME))).addr();
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(name)); registers object, name);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(text)));
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(object), 1u8); words object, 1u32);
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(geometry), crate::word_as(object)));
            let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
            let shader = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(geometry), crate::word_as(3u32)));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(shader), crate::word_as(0x20u32), crate::word_as(0u32)); registers shader, 0x20u32, 0u32);
            let node_block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xe4u32));
            let node = if node_block == 0 {
                0
            } else {
                engine_core::typed_call!(crate::culling::FAMILY,0x00b4_e150,crate::culling::fade::construct(e,crate::word_as(node_block))).addr()
            };
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(t + 0x2c), crate::word_as(node)));
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
            let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
            e.vcall(node, 0xdc, &args![geometry, 1u32]);
            let text = pointer + 8;
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(text), crate::word_as(SPHERE_NAME))).addr();
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(name)); registers node, name);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(text)));
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(node)));
            let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(geometry)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer)));
        });
    } else {
        let at = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_51b0,
            crate::cell_refs::methods::bgsprimitive_get_stride(
                e,
                crate::word_as(Ptr::<()>::new(t + 0x18)),
                0u32
            )
        );
        let radius = reloaded(e.mem.u32(at));
        {
            let parameters = args![this, f32::from_bits(radius)];
            e.inline_helper().call(0x004a_78e0, &parameters);
        };
        e.vcall(t, 8, &args![t + 8]);
    }
    e.with_stack(0xc, |e, point| {
        let zero = x87_store32(0.0);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(zero), 0u8, 0u8); words point, zero, 0u32, 0u32);
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point)));
    });
}

// Typed from 004a7830
pub fn bgs_primitive_sphere_set_color(e: &mut Engine, this: Ptr, color: Ptr) {
    let t = this.addr();
    crate::dispatch::copy_words(e, color.addr(), t + 8, 4);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) == 0 {
        return;
    }
    let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
    let data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .addr();
    let colors = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, data));
    for index in 0..SPHERE_VERTICES {
        crate::dispatch::copy_words(e, t + 8, colors.wrapping_add(index << 4), 4);
    }
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, crate::word_as(data), 4u32)
    );
}

// Typed from 004a7aa0
pub fn bgs_primitive_sphere_make_multi_bound_shape(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1cu32)
    );
    if block == 0 {
        return 0;
    }
    let radius = reloaded(e.mem.u32(this.addr() + 0x18));
    e.with_stack(0xc, |e, center| {
        let zero = x87_store32(0.0);
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, center, zero, zero, zero)
        );
        {
            let parameters = args![
                Ptr::<()>::new(block),
                Ptr::<()>::new(made),
                f32::from_bits(radius)
            ];
            e.inline_helper().call(0x004a_7b40, &parameters).ptr::<()>()
        }
        .addr()
    })
}

// Typed from 005293f0
pub fn image_space_modifier_instance_stop(e: &mut Engine, instance: Ptr<Base>) {
    let mut node = list_head(e);
    while node != 0 {
        let node_self = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = pointer_value(e, node_self);
        if item == instance.addr() {
            remove_from_list(e, node, item);
        } else {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

// Typed from 00529490
pub fn construct_default_modifier(e: &mut Engine, this: Ptr<Form>) -> Ptr<Form> {
    typed_call!(crate::cell_refs::FAMILY, 0x0052_9540, crate::cell_refs::scene_effects::construct_modifier_base(e, this.cast(), 0.0, 0.0, Ptr::NULL); inline);
    e.mem.set_u32(this.addr(), FORM_VTABLE);
    e.set(this, Form::pImageSpaceMod, Ptr::NULL);
    e.set(this, Form::pLastImageSpaceMod, Ptr::NULL);
    e.set(this, Form::fLastStrength, 0.0);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(0x28)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, Form::fTransitionTime, 0.0);
    e.set(this.cast::<Base>(), Base::bIsWeather, false);
    this
}

// Typed from 00529540
pub fn construct_modifier_base(
    e: &mut Engine,
    this: Ptr<Base>,
    strength: f32,
    start_time: f32,
    target: Ptr,
) -> Ptr<Base> {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    e.set(this, Base::fStrength, quiet(strength));
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(0x10)),
            crate::word_as(target)
        )
    );
    e.set(this, Base::fStartTime, quiet(start_time));
    this
}

// Typed from 00529700
pub fn form_ctor(
    e: &mut Engine,
    this: Ptr<Form>,
    form: Ptr,
    start_time: f32,
    strength: f32,
    target: Ptr,
) -> Ptr<Form> {
    typed_call!(crate::cell_refs::FAMILY, 0x0052_9540, crate::cell_refs::scene_effects::construct_modifier_base(e, this.cast(), quiet(strength), quiet(start_time), target); inline);
    e.mem.set_u32(this.addr(), FORM_VTABLE);
    e.set(this, Form::pImageSpaceMod, form);
    e.set(this, Form::pLastImageSpaceMod, Ptr::NULL);
    e.set(this, Form::fLastStrength, 0.0);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(0x28)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, Form::fTransitionTime, 0.0);
    e.set(this.cast::<Base>(), Base::bIsWeather, false);
    this
}

// Typed from 005299a0
pub fn form_trigger(e: &mut Engine, form: Ptr, strength: f32, target: Ptr) -> Ptr {
    if form.is_null() {
        return Ptr::NULL;
    }
    let instance = new_form_instance(e, form, strength, target);

    e.site(0x0052_9a37, &[form.addr()]);
    list_and_sound(e, form, instance)
}

// Typed from 00529ae0
pub fn form_trigger_if_not_active(e: &mut Engine, form: Ptr, strength: f32, target: Ptr) -> Ptr {
    if form.is_null() {
        return Ptr::NULL;
    }
    let mut node = list_head(e);
    while node != 0 {
        let node_self = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = pointer_value(e, node_self);
        if item != 0 && e.vcall(item, SLOT_AS_FORM, &args![]).u32() != 0 {
            let as_form = e.vcall(item, SLOT_AS_FORM, &args![]).u32();
            if e.mem.u32(as_form + 0x1c) == form.addr() {
                return Ptr::NULL;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    start_instance(e, form, strength, target)
}

// Typed from 00529c90
pub fn form_stop(e: &mut Engine, form: Ptr) {
    if form.is_null() {
        return;
    }
    let mut played = false;
    let mut node = list_head(e);
    while node != 0 {
        let node_self = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = pointer_value(e, node_self);
        if item != 0 && e.vcall(item, SLOT_AS_FORM, &args![]).u32() != 0 {
            let as_form = e.vcall(item, SLOT_AS_FORM, &args![]).u32();
            if engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(as_form))
            ) == form.addr()
            {
                e.site(0x0052_9d37, &[form.addr()]);
                remove_from_list(e, node, item);
                if engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(form))
                ) != 0
                    && !played
                {
                    played = true;
                    play_sound(e, GET_FIELD_18, form);
                }
                continue;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00529df0
pub fn switch_modifier_form(
    e: &mut Engine,
    this: Ptr<Form>,
    new_form: Ptr,
    transition_time: f32,
    strength: f32,
    target: Ptr,
) -> bool {
    let base: Ptr<Base> = this.cast();
    let current = e.get(this, Form::pImageSpaceMod);
    if !current.is_null()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_9ea0,
            crate::cell_refs::fields::imagespacemodifierinstance_read_u8_at_20(
                e,
                crate::word_as(current)
            )
        ) != 0
    {
        return false;
    }
    if !new_form.is_null()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_9ea0,
            crate::cell_refs::fields::imagespacemodifierinstance_read_u8_at_20(
                e,
                crate::word_as(new_form)
            )
        ) != 0
    {
        return false;
    }
    e.set(this, Form::pLastImageSpaceMod, current);
    let old_strength = quiet(e.get(base, Base::fStrength));
    e.set(this, Form::fLastStrength, old_strength);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(this.byte_add(0x28)),
            crate::word_as(this.byte_add(0x10))
        )
    );
    let now = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0052_9990,
        crate::game_update::image_space::clock(e)
    ))
    .f32();
    e.set(base, Base::fStartTime, now);
    e.set(this, Form::fTransitionTime, quiet(transition_time));
    e.set(this, Form::pImageSpaceMod, new_form);
    e.set(base, Base::fStrength, quiet(strength));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(0x10)),
            crate::word_as(target)
        )
    );
    true
}

// Typed from 00529ec0
pub fn form_print_info(e: &mut Engine, this: Ptr<Form>, buffer: Ptr) {
    let base: Ptr<Base> = this.cast();
    if !e.get(this, Form::pLastImageSpaceMod).is_null() {
        let form = e.get(this, Form::pImageSpaceMod);
        let name = if form.is_null() {
            NULL_TEXT
        } else {
            e.vcall(form.addr(), SLOT_NAME, &args![]).u32()
        };
        let last_form = e.get(this, Form::pLastImageSpaceMod);
        let last_name = e.vcall(last_form.addr(), SLOT_NAME, &args![]).u32();
        e.call(
            FORMAT_STRING,
            &args![buffer, 0x800u32, BLEND_FORMAT, name, last_name],
        );
    } else {
        let form = e.get(this, Form::pImageSpaceMod);
        let name = if form.is_null() {
            NULL_TEXT
        } else {
            e.vcall(form.addr(), SLOT_NAME, &args![]).u32()
        };
        let weather = if e.get(base, Base::bIsWeather) {
            WEATHER_TEXT
        } else {
            NOT_WEATHER_TEXT
        };
        let strength = quiet(e.get(base, Base::fStrength)) as f64;
        e.call(
            FORMAT_STRING,
            &args![buffer, 0x800u32, FORM_FORMAT, weather, name, strength],
        );
    }
}

// Typed from 00529fb0
#[allow(clippy::too_many_arguments)]
pub fn construct_depth_of_field(
    e: &mut Engine,
    this: Ptr<Dof>,
    strength: f32,
    start_time: f32,
    mode: u32,
    distance: f32,
    range: f32,
    mask_constant: f32,
    target: Ptr,
    duration: f32,
) -> Ptr<Dof> {
    typed_call!(crate::cell_refs::FAMILY, 0x0052_a8b0, crate::cell_refs::scene_effects::temp_ctor(e,
        this.cast(),
        quiet(start_time),
        quiet(strength),
        target,
        quiet(duration)); inline);
    e.mem.set_u32(this.addr(), DOF_VTABLE);
    e.set(this, Dof::fDistance, quiet(distance));
    e.set(this, Dof::fRange, quiet(range));
    e.set(this, Dof::fMaskConst, quiet(mask_constant));
    e.set(this, Dof::Mode, mode);
    this
}

// Typed from 0052a240
pub fn dof_print_info(e: &mut Engine, this: Ptr<Dof>, buffer: Ptr) {
    let distance = quiet(e.get(this, Dof::fDistance)) as f64;
    let range = quiet(e.get(this, Dof::fRange)) as f64;
    let strength = quiet(e.get(this.cast::<Base>(), Base::fStrength)) as f64;
    e.call(
        FORMAT_STRING,
        &args![buffer, 0x800u32, DOF_FORMAT, distance, range, strength],
    );
}

// Typed from 0052a290
#[allow(clippy::too_many_arguments)]
pub fn construct_radial_blur(
    e: &mut Engine,
    this: Ptr<RadialBlur>,
    strength: f32,
    start_time: f32,
    target: Ptr,
    duration: f32,
    rampup: f32,
    start: f32,
    rampdown: f32,
    down_start: f32,
    center: Ptr,
) -> Ptr<RadialBlur> {
    typed_call!(crate::cell_refs::FAMILY, 0x0052_a8b0, crate::cell_refs::scene_effects::temp_ctor(e,
        this.cast(),
        quiet(start_time),
        quiet(strength),
        target,
        quiet(duration)); inline);
    e.mem.set_u32(this.addr(), RB_VTABLE);
    e.set(this, RadialBlur::fRampup, quiet(rampup));
    e.set(this, RadialBlur::fStart, quiet(start));
    e.set(this, RadialBlur::fRampdown, quiet(rampdown));
    e.set(this, RadialBlur::fDownStart, quiet(down_start));
    let center_x = e.mem.u32(center.addr());
    let center_y = e.mem.u32(center.addr() + 4);
    e.set(this, RadialBlur::CenterX, center_x);
    e.set(this, RadialBlur::CenterY, center_y);
    this
}

// Typed from 0052a530
pub fn rb_print_info(e: &mut Engine, this: Ptr<RadialBlur>, buffer: Ptr) {
    let strength = quiet(e.get(this.cast::<Base>(), Base::fStrength)) as f64;
    let down_start = quiet(e.get(this, RadialBlur::fDownStart)) as f64;
    let rampdown = quiet(e.get(this, RadialBlur::fRampdown)) as f64;
    let start = quiet(e.get(this, RadialBlur::fStart)) as f64;
    let rampup = quiet(e.get(this, RadialBlur::fRampup)) as f64;
    e.call(
        FORMAT_STRING,
        &args![buffer, 0x800u32, RB_FORMAT, rampup, start, rampdown, down_start, strength],
    );
}

// Typed from 0052a590
#[allow(clippy::too_many_arguments)]
pub fn construct_depth_radial_blur(
    e: &mut Engine,
    this: Ptr<DepthRadialBlur>,
    strength: f32,
    start_time: f32,
    target: Ptr,
    duration: f32,
    mode: u32,
    distance: f32,
    range: f32,
    rampup: f32,
    start: f32,
    rampdown: f32,
    down_start: f32,
    center: Ptr,
) -> Ptr<DepthRadialBlur> {
    typed_call!(crate::cell_refs::FAMILY, 0x0052_a8b0, crate::cell_refs::scene_effects::temp_ctor(e,
        this.cast(),
        quiet(start_time),
        quiet(strength),
        target,
        quiet(duration)); inline);
    e.mem.set_u32(this.addr(), DRB_VTABLE);
    e.set(this, DepthRadialBlur::fRampup, quiet(rampup));
    e.set(this, DepthRadialBlur::fStart, quiet(start));
    e.set(this, DepthRadialBlur::fRampdown, quiet(rampdown));
    e.set(this, DepthRadialBlur::fDownStart, quiet(down_start));
    let center_x = e.mem.u32(center.addr());
    let center_y = e.mem.u32(center.addr() + 4);
    e.set(this, DepthRadialBlur::CenterX, center_x);
    e.set(this, DepthRadialBlur::CenterY, center_y);
    e.set(this, DepthRadialBlur::fDistance, quiet(distance));
    e.set(this, DepthRadialBlur::fRange, quiet(range));
    e.set(this, DepthRadialBlur::Mode, mode);
    this
}

// Typed from 0052a8b0
pub fn temp_ctor(
    e: &mut Engine,
    this: Ptr<Temp>,
    start_time: f32,
    strength: f32,
    target: Ptr,
    duration: f32,
) -> Ptr<Temp> {
    typed_call!(crate::cell_refs::FAMILY, 0x0052_9540, crate::cell_refs::scene_effects::construct_modifier_base(e, this.cast(), quiet(strength), quiet(start_time), target); inline);
    e.mem.set_u32(this.addr(), TEMP_VTABLE);
    e.set(this, Temp::fDuration, quiet(duration));
    this
}

// Typed from 005479c0
pub fn paint_pixel(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    x: i32,
    y: i32,
    slot: Ptr,
    index: u32,
    value: u8,
) {
    e.with_stack(4, |e, texture_slot| {
        if e.mem.u32(slot.addr()) == 0 {
            let cell_world = world_space(e, this);
            let data_handler = e.global::<u32>(DATA_HANDLER_POINTER);
            let neighbour: Ptr<TESObjectCELL> = e
                .call(
                    DATA_HANDLER_FIND_CELL,
                    &args![data_handler, x, y, cell_world, 0u32],
                )
                .ptr();
            if neighbour.is_null() {
                return;
            }
            let list = extra_list(e, neighbour);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_c580,
                crate::extra_data::cell_data::canopy_shadow_mask(
                    e,
                    crate::word_as(list),
                    crate::word_as(texture_slot),
                    crate::word_as(slot)
                )
            );
            if e.mem.u32(texture_slot.addr()) == 0 {
                {
                    let parameters = args![neighbour, texture_slot, slot];
                    e.inline_helper().call(0x0054_7830, &parameters).bool()
                };
            }
        }
        let rect = e.mem.u32(slot.addr());
        if rect != 0 {
            if e.mem.u32(rect + 4) == 0 {
                let texture = e.mem.u32(texture_slot.addr());
                lock_texture_rect(e, texture, rect);
            }
            let bits = e.mem.u32(e.mem.u32(slot.addr()) + 4);
            let at = bits.wrapping_add(index);
            if e.mem.u8(at) == 0 {
                e.mem.set_u8(at, value);
            } else {
                e.mem.set_u8(at, 0xff);
            }
        }
    });
}

// Typed from 00547ad0
pub fn paint_canopy_shadow(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    x: f32,
    y: f32,
    z: f32,
    radius: u32,
    _unused_5: u32,
) {
    if e.global::<u8>(CANOPY_DISABLED_FLAG) != 0 || is_interior(e, this) {
        return;
    }
    let cell_world = world_space(e, this);
    let name: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0054_8210,
        crate::dispatch::forward::tesobjectcell_forward_to_member_string_get_text(
            e,
            crate::word_as(cell_world)
        )
    ))
    .ptr();
    if e.mem.u8(name.addr()) == 0 {
        return;
    }
    if (engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_2480,
        crate::game_update::tes_cells::tree_update_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_5610,
            crate::scene::tree_manager::canopy_shadow(e)
        );
    }

    e.with_stack(0x2c, |e, locals| {
        let texture_slot = locals;
        let rect_slot = locals.byte_add(4);
        let list = extra_list(e, this);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c580,
            crate::extra_data::cell_data::canopy_shadow_mask(
                e,
                crate::word_as(list),
                crate::word_as(texture_slot),
                crate::word_as(rect_slot)
            )
        );
        let mut radius = radius;
        if radius == 0 || radius > 0x400 {
            radius = 300;
        }
        if e.mem.u32(texture_slot.addr()) == 0 {
            {
                let parameters = args![this, texture_slot, rect_slot];
                e.inline_helper().call(0x0054_7830, &parameters).bool()
            };
        }
        e.with_stack(0x78, |e, coordinates| {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a510,
                crate::cell_refs::reference_lifecycle::coord_data_construct(
                    e,
                    crate::word_as(coordinates)
                )
            ));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(this)
                )
            ))
            .u32()
                == 0
            {
                return;
            }
            let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(this)
                )
            ))
            .u32();
            let covered = e.with_stack(12, |e, position| {
                e.mem.set_f32(position.addr(), x);
                e.mem.set_f32(position.addr() + 4, y);
                e.mem.set_f32(position.addr() + 8, z);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, crate::word_as(land), crate::word_as(coordinates), crate::word_as(position), crate::word_as(0u32)); registers land, coordinates, position, 0u32)
                .bool()
            });
            if !covered {
                return;
            }

            let divisor = e.global::<f64>(MASK_PIXEL_DIVISOR);
            let center_x_f = narrow(e.mem.f32(coordinates.addr()) as f64 / divisor);
            let center_y_f = narrow(e.mem.f32(coordinates.addr() + 4) as f64 / divisor);
            let radius = radius >> 6;
            if e.mem.u32(texture_slot.addr()) == 0 {
                return;
            }
            paint_canopy_mask(e, this, locals, center_x_f, center_y_f, radius);
        });
    });
}

// Typed from 00548230
pub fn tes_object_cell_add_reference(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    flag: u8,
) {
    if reference.is_null() || base_form(e, reference).is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0056_4e60,
        crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(reference))
    ) && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
    {
        let count = e.get(this, TESObjectCELL::sNumRefsWithVisibleDistant);
        e.set(
            this,
            TESObjectCELL::sNumRefsWithVisibleDistant,
            count.wrapping_add(1),
        );
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_16c0,
        crate::cell_refs::cell_members::is_persistent(e, crate::word_as(this))
    ) {
        lock_enter(e, this);
        push_reference(e, this, reference.addr());
        lock_leave(e, this);
        let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d390,
            crate::extra_data::packages::set_persistent_cell(
                e,
                crate::word_as(list),
                crate::word_as(this)
            )
        );
        let cell_world = world_space(e, this);
        if !cell_world.is_null() {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7d10, crate::cell_refs::world_terrain::add_to_persistent_ref_data(e, crate::word_as(cell_world), crate::word_as(reference)); registers cell_world, reference);
        }
        if !data_handler_flag(e) {
            e.vcall(this.addr(), CELL_SLOT_SET_LOADED, &args![1u32]);
        }
        return;
    }

    let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    ))
    .ptr::<()>();
    if !previous.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(previous),
                crate::word_as(reference)
            )
        );
    }
    lock_enter(e, this);
    push_reference(e, this, reference.addr());
    e.vcall(reference.addr(), REFERENCE_SLOT_ADD_TO_CELL, &args![this]);
    lock_leave(e, this);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_0ff0,
        crate::game_update::cells::cell_is_loaded(e, crate::word_as(this))
    ) {
        let cell_object = e.global::<u32>(STATE_6_OBJECT_POINTER);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0052_6f20,
            crate::dispatch::loaded_refs::collection_add(
                e,
                crate::word_as(cell_object),
                crate::word_as(reference)
            )
        );
    }
    if !e.get(this, TESObjectCELL::pLoadedData).is_null() {
        let actor = is_actor(e, reference);
        if (!actor || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)))
            && (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_56d0,
                crate::cell_refs::refr_animation::has_script_or_inventory(
                    e,
                    crate::word_as(reference)
                )
            ) != 0)
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_5560,
                crate::cell_refs::cell_object::fn_00545560(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference)
                )
            );
        }
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a250,
            crate::cell_refs::reference_streams::tes_object_refr_is_activating_children(
                e,
                crate::word_as(reference)
            )
        ))
        .bool()
        {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_55c0, crate::cell_refs::cell_state::tes_object_cell_add_activating_ref(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
        }
    }
    if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
        && e.vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
            .u32()
            != 0
    {
        let cast = cast_object(e, reference, RTTI_REFERENCE, RTTI_REFERENCE_CAST_TARGET);
        if cast.is_null() {
            e.vcall(reference.addr(), REFERENCE_SLOT_UNLOAD_3D, &args![]);
        }
    }
    if !data_handler_flag(e)
        && !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7b90,
            crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(reference))
        )
    {
        let node = e
            .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
            .u32();
        let tes = e.global::<u32>(TES_POINTER);
        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(this), 0u8); words tes, this, 0u32)
        {
            let mut deferred = false;
            if node != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0054_8880, crate::cell_refs::scene_effects::tes_object_cell_attach_reference_3d(e, this, reference, flag as u32); inline);
            } else {
                if !is_actor(e, reference) {
                    deferred = true;
                } else {
                    let player = e.global::<u32>(PLAYER_POINTER);
                    if !engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0094_df60,
                        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
                    ) && !engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_8720,
                        crate::cell_refs::methods::tesobjectcell_test_cell_state(
                            e,
                            crate::word_as(this)
                        )
                    ) {
                        deferred = true;
                    }
                }
                if deferred {
                    if is_actor(e, reference) {
                        let save = e.global::<u32>(SAVE_GAME_POINTER);
                        let first = engine_core::typed_call!(
                            crate::draw::FAMILY,
                            0x0047_c850,
                            crate::draw::shapes::answers_false(e, crate::word_as(save))
                        );
                        let run = !first
                            || engine_core::typed_call!(
                                crate::draw::FAMILY,
                                0x0047_c850,
                                crate::draw::shapes::answers_false(e, crate::word_as(save))
                            );
                        if run {
                            if engine_core::typed_call!(
                                crate::game_update::FAMILY,
                                0x0045_0ff0,
                                crate::game_update::cells::cell_is_loaded(e, crate::word_as(this))
                            ) || engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_23c0,
                                crate::cell_refs::methods::tes_test_limit_2(
                                    e,
                                    crate::word_as(this)
                                )
                            ) {
                                e.vcall(reference.addr(), REFERENCE_SLOT_STATE_6_OR_5, &args![]);
                            } else {
                                e.vcall(reference.addr(), REFERENCE_SLOT_OTHER_STATE, &args![]);
                            }
                        }
                    }
                    let priority = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8be0,
                        crate::cell_refs::tes_p2::tes_get_cell_priority(
                            e,
                            crate::word_as(tes),
                            this.cast(),
                            Ptr::NULL
                        )
                    );
                    let loader = e.global::<u32>(MODEL_LOADER_POINTER);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4850, crate::cell_refs::queue::queue_reference(e, crate::word_as(loader), crate::word_as(reference), crate::word_as(priority), 0u8); words loader, reference, priority, 0u32);
                }
            }
            if !deferred && is_actor(e, reference) {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_e870,
                    crate::ai::process_lists::add_to_temp_change_list(
                        e,
                        crate::word_as(CELL_PROCESS_LISTS),
                        crate::word_as(reference)
                    )
                );
            }
        } else {
            let key = e
                .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                .u32();
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0040_5430,
                crate::ai::combat_threat_map::remove_at(
                    e,
                    crate::word_as(QUEUED_ATTACH_MAP),
                    crate::word_as(key)
                )
            );
            if is_actor(e, reference) {
                let player = e.global::<u32>(PLAYER_POINTER);
                let save = e.global::<u32>(SAVE_GAME_POINTER);
                if !engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_df60,
                    crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
                ) && !engine_core::typed_call!(
                    crate::draw::FAMILY,
                    0x0047_c850,
                    crate::draw::shapes::answers_false(e, crate::word_as(save))
                ) {
                    if !engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008c_7aa0,
                        crate::ai::actor_update::thread_is_special(e)
                    ) {
                        e.vcall(reference.addr(), REFERENCE_SLOT_SET_3D, &args![0u32, 0u32]);
                    } else {
                        let queue = engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x0045_37b0,
                            crate::ai::actor_update::current_object(e)
                        );
                        engine_core::typed_call!(
                            crate::task_queue::FAMILY,
                            0x0087_b400,
                            crate::task_queue::interface::task_queue_interface_queue_set_3d_null(
                                e,
                                crate::word_as(queue),
                                crate::word_as(reference)
                            )
                        );
                    }
                }
            }
        }
    }
    engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_28c0, crate::refr_3d::queries::fn_005728c0(e, crate::word_as(reference), 0u8); words reference, 0u32);
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    ))
    .ptr::<()>();
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(parent))
    ) {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_8700,
            crate::cell_refs::records::tes_object_cell_i_form_flags_bit_28_set(
                e,
                crate::word_as(reference.cast::<()>())
            )
        ) && !list_contains(e, KIND_LIST_A, reference.addr())
        {
            push_front_value(e, KIND_LIST_A, reference.addr());
        }
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0088_5a30,
            crate::ai::actor_p2_speed::form_flag_20000000(e, crate::word_as(reference))
        ) && !list_contains(e, KIND_LIST_B, reference.addr())
        {
            push_front_value(e, KIND_LIST_B, reference.addr());
        }
    }
}

// Typed from 00548880
pub fn tes_object_cell_attach_reference_3d(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    _unused_2: u32,
) {
    let mut time_controllers = false;
    if reference.is_null()
        || engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
        )
        .addr()
            == 0
    {
        return;
    }
    let base = base_form(e, reference);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_9580,
        crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
    ) {
        let cell_world = e
            .call(REFERENCE_GET_WORLD_SPACE, &args![reference])
            .ptr::<()>();
        if !cell_world.is_null() {
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(cell_world)
                )
            );
            engine_core::typed_call!(crate::distant_terrain::FAMILY, 0x006f_cfa0, crate::distant_terrain::terrain_manager::hide_tree(e, crate::word_as(manager), crate::word_as(reference), 1u8); words manager, reference, 1u32);
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(cell_world)
                )
            );
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0092_9260, crate::game_update::cell_frame::terrain_set_flag(e, crate::word_as(manager), 1u8); words manager, 1u32);
        }
    }
    let base = base_form(e, reference);
    if !base.is_null() && form_type(e, base) == FORM_TYPE_23 {
        let tes = e.global::<u32>(TES_POINTER);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce40,
            crate::game_update::tes_settings::counter_up(e, crate::word_as(tes))
        );
        let water_object = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
        );
        if crate::forms::unplaced_a_005::read_word_24(e, water_object) != 0 {
            let water_object = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
            );
            let inner = crate::forms::unplaced_a_005::read_word_24(e, water_object);
            engine_core::typed_call!(crate::ai::FAMILY, 0x0093_7090, crate::ai::records::set_modifier_list_b_zero_values_allowed(e, crate::word_as(inner), 1u8); words inner, 1u32);
        }
        if is_interior(e, this)
            && !engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0045_18e0,
                crate::scene::frame::cell_has_water(e, crate::word_as(this))
            )
        {
            let name = e.vcall(this.addr(), CELL_SLOT_GET_NAME, &args![]).u32();
            let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let reference_id =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            e.call(
                DEBUG_PRINT,
                &args![WATERLESS_CELL_MESSAGE, reference_id, cell_id, name],
            );
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(WATER_WARNING_SETTING))
            );
            if e.mem.u8(text) == 0 {
                return;
            }
        }
    }

    let mut node = 0u32;
    'select: {
        if is_actor(e, reference) {
            node = cell_child_node(e, this, 0);
            break 'select;
        }
        if base_form(e, reference).addr() == e.global::<u32>(MARKER_FORM_230) {
            node = cell_child_node(e, this, 1);
            break 'select;
        }
        if base_form(e, reference).addr() == e.global::<u32>(ROOM_MARKER_FORM_238) {
            attach_room(e, this, reference);
            node = cell_child_node(e, this, 1);
            break 'select;
        }
        if base_form(e, reference).addr() == e.global::<u32>(PORTAL_MARKER_FORM_23C)
            && !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_77c0,
                crate::game_update::changes::form_temporary(e, crate::word_as(reference))
            )
        {
            attach_portal(e, this, reference);
            node = cell_child_node(e, this, 6);
            break 'select;
        }
        if base_form(e, reference).addr() == e.global::<u32>(OCCLUSION_MARKER_FORM_234) {
            node = cell_child_node(e, this, 5);
            attach_occlusion_plane(e, reference);
            break 'select;
        }
        if base_form(e, reference).addr() == e.global::<u32>(MARKER_FORM_240) {
            node = cell_child_node(e, this, 8);
            break 'select;
        }
        if (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4ed0,
            crate::cell_refs::methods::modelloader_query_reference_process_slot(
                e,
                crate::word_as(reference)
            )
        ) != 0)
        {
            let base = base_form(e, reference);
            if form_type(e, base) == FORM_TYPE_1E {
                node = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_95d0,
                    crate::cell_refs::methods::tesobjectcell_address_of_offset(
                        e,
                        crate::word_as(this)
                    )
                )
                .addr();
                let base = base_form(e, reference);
                if !{
                    let parameters = args![base];
                    e.inline_helper().call(0x0054_9630, &parameters).bool()
                } {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_52c0, crate::cell_refs::cell_state::map_emittance_references(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
                }
                break 'select;
            }
        }
        let active = (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4ed0,
            crate::cell_refs::methods::modelloader_query_reference_process_slot(
                e,
                crate::word_as(reference)
            )
        ) != 0);
        let attached_shape = active || {
            let list = reference_extra_list(e, reference);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_fbe0,
                crate::extra_data::rooms::primitive(e, crate::word_as(list))
            ) != 0
        };
        if attached_shape {
            let base = base_form(e, reference);
            node = if form_type(e, base) == FORM_TYPE_0E {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_95f0,
                    crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                        e,
                        crate::word_as(this)
                    )
                )
                .addr()
            } else {
                cell_child_node(e, this, 1)
            };
            break 'select;
        }
        let base = base_form(e, reference);
        let kind = form_type(e, base);
        if kind == FORM_TYPE_0D {
            node = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(this)
                )
            )
            .addr();
            break 'select;
        }
        if kind == FORM_TYPE_25 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_52c0, crate::cell_refs::cell_state::map_emittance_references(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
        } else if e
            .vcall(reference.addr(), REFERENCE_SLOT_224, &args![])
            .bool()
        {
            node = cell_child_node(e, this, 4);
        } else {
            let mut handled = false;
            let base = base_form(e, reference);
            if !base.is_null() && form_type(e, base) == FORM_TYPE_1E {
                let base = base_form(e, reference);
                if !{
                    let parameters = args![base];
                    e.inline_helper().call(0x0054_9630, &parameters).bool()
                } {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_52c0, crate::cell_refs::cell_state::map_emittance_references(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
                    handled = true;
                }
            }
            if !handled {
                let key = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_8a80,
                    crate::cell_refs::fields::modelloader_read_addon_node_name(e)
                );
                let node_3d = e
                    .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                    .u32();
                let extra = engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_bdd0,
                    crate::scene::extra::get_extra_data(
                        e,
                        crate::word_as(node_3d),
                        crate::word_as(key)
                    )
                )
                .addr();
                if extra != 0
                    && engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_9690,
                        crate::cell_refs::methods::tesobjectcell_test_mask_test(
                            e,
                            crate::word_as(Ptr::<()>::new(extra))
                        )
                    )
                {
                    let node_3d = e
                        .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
                        .u32();
                    if engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_5580,
                        crate::cell_refs::refr_animation::has_time_controllers(
                            e,
                            crate::word_as(node_3d)
                        )
                    ) {
                        time_controllers = true;
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_52c0, crate::cell_refs::cell_state::map_emittance_references(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
                    }
                }
            }
        }
        if node == 0
            && (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_4af0,
                crate::cell_refs::tes::fn_00454af0(e, crate::word_as(FEATURE_SETTING))
            ) != 0)
        {
            let list = reference_extra_list(e, reference);
            let target = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1e10,
                crate::extra_data::followers::multibound_ref(e, crate::word_as(list))
            );
            if target != 0 {
                let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                ))
                .ptr::<TESObjectCELL>();
                node = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_5960, crate::cell_refs::cell_state::register_loaded_marker(e, crate::word_as(parent), crate::word_as(target)); registers parent, target).u32();
            }
        }
        if node == 0 {
            node = cell_child_node(e, this, 3);
        }
    }

    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_94c0,
        crate::cell_refs::object_refr_p2::tes_object_refr_check_uses_external_emittance(
            e,
            crate::word_as(reference)
        )
    ) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_53b0,
            crate::cell_refs::reference_streams::tesobjectcell_invoke_form_type(
                e,
                crate::word_as(this),
                crate::word_as(reference)
            )
        );
    }
    let base = base_form(e, reference);
    if form_type(e, base) == FORM_TYPE_23 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_56b0,
            crate::cell_refs::cell_object::fn_005456b0(
                e,
                crate::word_as(this),
                crate::word_as(reference)
            )
        );
        let tes = e.global::<u32>(TES_POINTER);
        let water_system = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_46b0,
            crate::cell_refs::water::tes_water_system_add_placeable_water(
                e,
                crate::word_as(water_system),
                crate::word_as(reference)
            )
        );
    }
    if node == 0 {
        return;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    if reference.addr() == player {
        let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
        e.vcall(node, NODE_SLOT_ATTACH_CHILD, &args![root, 1u32]);
        let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(root))
        );
        let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
        let fade_node = e.vcall(root, NODE_SLOT_GET_FADE_NODE, &args![]).u32();
        if fade_node != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6ab0,
                crate::forms::operations::bgsdestructibleobjectform_update_offset(
                    e,
                    crate::word_as(fade_node)
                )
            );
        }
        let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
        e.vcall(node, NODE_SLOT_ATTACH_CHILD, &args![root, 1u32]);
        let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(root))
        );
        return;
    }

    if !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        typed_call!(crate::cell_refs::FAMILY, 0x0054_96b0, crate::cell_refs::scene_effects::tes_object_cell_perform_cell_node_attach(e, this, reference, Ptr::new(node)); inline);
    } else {
        {
            let parameters = args![reference, Ptr::<()>::new(node)];
            e.inline_helper().call(0x0054_abd0, &parameters);
        };
    }
    let node_3d = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
    )
    .addr();
    let fade_node = e.vcall(node_3d, NODE_SLOT_GET_FADE_NODE, &args![]).u32();
    if fade_node != 0 {
        let base = base_form(e, reference);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_9580,
            crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
        ) {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0049_ee60, crate::cell_refs::operations::bgsautowater_invoke(e, crate::word_as(fade_node), 1u8); words fade_node, 1u32);
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0056_4e60,
            crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(reference))
        ) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5b10,
                crate::interface::interface_cpp_p2::fn_00705b10(e, crate::word_as(fade_node), 6u32)
            );
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0056_4f00,
            crate::forms::fallout_shared::extra_flag_2(e, crate::word_as(reference))
        ) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5b10,
                crate::interface::interface_cpp_p2::fn_00705b10(
                    e,
                    crate::word_as(fade_node),
                    10u32
                )
            );
            let range = e.global::<f32>(FLOAT_MAX);
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00b4_dfd0,
                crate::culling::fade::set_range(e, crate::word_as(fade_node), range, range)
            );
        }
        let loading_menu = (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5e80,
            crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
        ) != 0);
        let loader = e.global::<u32>(GAME_LOADER_POINTER);
        if loading_menu
            || engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loader))
            )
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6ab0,
                crate::forms::operations::bgsdestructibleobjectform_update_offset(
                    e,
                    crate::word_as(fade_node)
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_bb30,
                crate::shader::shader_util::fade_alpha(
                    e,
                    crate::word_as(fade_node),
                    crate::word_as(1.0f32)
                )
            );
            let percent = e.global::<f32>(LOD_FADE_IN_START);
            e.set(this, TESObjectCELL::fLodFadeInPercent, percent);
            e.set(this, TESObjectCELL::bFadingToHighDetail, false);
            e.set(this, TESObjectCELL::bFadingToLowDetail, false);
            e.set(this, TESObjectCELL::bDisplayHighDetail, true);
        } else {
            let slot_holder = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_c670,
                crate::game_update::readers::world_root(e)
            );
            let data = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(slot_holder))
            );
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00b4_eb10,
                crate::culling::fade::check_radius(
                    e,
                    crate::word_as(fade_node),
                    crate::word_as(data),
                    time_controllers as u32
                )
            );
        }
        if e.get(this, TESObjectCELL::sNumLoadedRefsWithVisibleDistant) > 0
            && engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_95a0,
                crate::game_update::cell_frame::cell_distant_loaded(e, crate::word_as(this))
            )
            && engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0055_7d10,
                crate::game_update::cell_frame::cell_state_set(e, crate::word_as(this))
            )
        {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0055_7aa0,
                crate::game_update::cell_frame::cell_start_fade_in(e, crate::word_as(this))
            );
        }
    }
}

// Typed from 005496b0
pub fn tes_object_cell_perform_cell_node_attach(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    reference: Ptr,
    node: Ptr,
) {
    if reference.is_null()
        || engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
        )
        .addr()
            == 0
    {
        return;
    }
    lock_enter(e, this);
    let node_3d = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
    )
    .addr();
    if !node.is_null() {
        e.vcall(node.addr(), NODE_SLOT_ATTACH_CHILD, &args![node_3d, 1u32]);
    } else if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d))
    ) != 0
    {
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d))
        );
        e.vcall(parent, NODE_SLOT_DETACH_CHILD, &args![node_3d]);
    }
    if node.is_null()
        || (node.addr()
            != engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_97a0,
                crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(this))
            )
            .addr()
            && e.vcall(node.addr(), NODE_SLOT_14, &args![]).u32() == 0)
    {
        {
            let parameters = args![this, reference, 1, 0];
            e.inline_helper().call(0x0054_a070, &parameters);
        };
    }
    let node_3d = e
        .vcall(reference.addr(), REFERENCE_SLOT_GET_3D, &args![])
        .u32();
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00b5_d9f0, crate::cell_refs::lighting::update_object_lighting(e, crate::word_as(scene), crate::word_as(node_3d), 0u8); words scene, node_3d, 0u32);

    e.site(0x0054_9787, &[reference.addr()]);
    lock_leave(e, this);
}

// Typed from 0054ae30
pub fn tes_object_cell_perform_queued_child_attaches(e: &mut Engine) {
    let first = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(QUEUED_ATTACH_MAP))
    );

    e.with_stack(8, |e, cursor| {
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 {
            e.with_stack(12, |e, entry| {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_acf0, crate::cell_refs::lifecycle::tesobjectcell_initialize(e, crate::word_as(entry)));
                e.mem.set_u32(cursor.addr() + 4, 0);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_93a0, crate::cell_refs::reference_queries::tesobjectcell_update_offset(e, crate::word_as(QUEUED_ATTACH_MAP), crate::word_as(cursor), crate::word_as(cursor.byte_add(4)), crate::word_as(entry)));

                let node_3d = ni_pointer_value(e, entry);
                if node_3d != 0 {
                    let parent = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(node_3d)));
                    let queued = ni_pointer_value(e, entry.byte_add(4));
                    if parent != queued {
                        let node_3d = ni_pointer_value(e, entry);
                        let reference = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::scene::FAMILY, 0x0056_f930, crate::scene::helpers::reference_for_3d(e, crate::word_as(node_3d)))).ptr::<()>();
                        if !reference.is_null()
                            && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))))
                                .ptr::<()>()
                                .is_null()
                        {
                            let node = ni_pointer_value(e, entry.byte_add(4));
                            let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))))
                                .ptr::<TESObjectCELL>();
                            typed_call!(crate::cell_refs::FAMILY, 0x0054_96b0, crate::cell_refs::scene_effects::tes_object_cell_perform_cell_node_attach(e,
                                cell,
                                reference,
                                Ptr::new(node)); inline);
                        }
                    }
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x0062_08d0, crate::havok::camera_caster::camera_caster_release(e, crate::word_as(entry)));
            });
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(QUEUED_ATTACH_MAP))
    );
}

// Typed from 0054afb0
pub fn pick_cell_reference(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr) -> Ptr {
    let mut result = Ptr::NULL;
    if a.is_null() || b.is_null() || c.is_null() || a == b {
        return result;
    }
    e.with_stack(8, |e, list| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        let mut count = 0u32;
        let mut cursor = 0u32;
        let mut owner = 0u32;
        let cell = cast_object(e, a, RTTI_TES_FORM, RTTI_CELL);
        if !cell.is_null() {
            cursor = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_04f0,
                crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))
            )
            .addr();
            owner = cell.addr();
        } else {
            let cell_world = cast_object(e, a, RTTI_TES_FORM, RTTI_WORLD_SPACE);
            if !cell_world.is_null()
                && engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005f_36f0,
                    crate::ai::movement::word_at_34(e, crate::word_as(cell_world))
                ) != 0
            {
                let persistent = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005f_36f0,
                    crate::ai::movement::word_at_34(e, crate::word_as(cell_world))
                );
                cursor = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_04f0,
                    crate::ai::fields::playercharacter_member_address_at_ac(
                        e,
                        crate::word_as(persistent)
                    )
                )
                .addr();
                owner = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005f_36f0,
                    crate::ai::movement::word_at_34(e, crate::word_as(cell_world))
                );
            }
        }
        lock_enter(e, Ptr::new(owner));
        while cursor != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor))
        {
            let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
            let current = Ptr::new(e.mem.u32(item_address));
            let base = base_form(e, current);
            if form_type(e, base) == FORM_TYPE_1C
                && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, current))
                && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, current))
                && !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_7ba0,
                    crate::forms::fields::test_bit_23_at_8(e, crate::word_as(current))
                )
            {
                let base = base_form(e, current);
                let cast = cast_object(e, base, RTTI_FORM_FILTER_FROM, RTTI_FORM_FILTER_TO);
                if !cast.is_null()
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0051_94d0,
                        crate::forms::methods::address_of_offset(e, crate::word_as(cast))
                    )
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0051_9500,
                        crate::forms::file_records::test_member(
                            e,
                            crate::word_as(cast),
                            crate::word_as(b)
                        )
                    ))
                    .bool()
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_8e50,
                        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                            e,
                            crate::word_as(current)
                        )
                    ))
                    .u32()
                        == 0
                {
                    push_front_value(e, list.addr(), current.addr());
                    count += 1;
                }
            }
            cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
        }
        lock_leave(e, Ptr::new(owner));
        if count > 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let pick = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(count)
                )
            ))
            .u32();
            let mut index = 0u32;
            let mut cursor = list.addr();
            while cursor != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor))
            {
                if index == pick {
                    let item_address =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
                    result = Ptr::new(e.mem.u32(item_address));
                    break;
                }
                index += 1;
                cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
    result
}

// Typed from 0054b260
pub fn copy_owned_references(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    item: Ptr,
    destination: Ptr,
) {
    if destination.is_null() || item.is_null() {
        return;
    }
    let list = reference_extra_list(e, item);
    let merchant = e
        .call(EXTRA_LIST_GET_MERCHANT_CONTAINER, &args![list])
        .u32();
    lock_enter(e, this);
    let mut cursor = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    while cursor != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
        if e.mem.u32(item_address) == 0 {
            break;
        }
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
        let current = Ptr::new(e.mem.u32(item_address));
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, current))
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, current))
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(current))
            ) != 0
            && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_85e0, crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(e, crate::word_as(current), crate::word_as(item), false); words current, item, 0u32)
            && current.addr() != merchant
        {
            let base = base_form(e, current);
            let kind = form_type(e, base);
            match kind {
                0x73 => {
                    let list = reference_extra_list(e, current);
                    if list != 0 {
                        let list = reference_extra_list(e, current);
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(1u32)); words list, 1u32);
                    }
                    copy_to_destination(e, current, base, destination);
                }
                0x18 | 0x19 | 0x1a | 0x1d | 0x1e | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x32
                | 0x67 | 0x6c | 0x74 => {
                    copy_to_destination(e, current, base, destination);
                }
                0x1b => {
                    let list = reference_extra_list(e, current);
                    let changes = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8520,
                        crate::extra_data::access::container_changes(e, crate::word_as(list))
                    );
                    if changes != 0 {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x004d_26d0, crate::forms::actor_inventory::copy_container_objects(e, crate::word_as(changes), crate::word_as(destination), crate::word_as(current), crate::word_as(0u32)); registers changes, destination, current, 0u32);
                    }
                }
                _ => {}
            }
        }
        cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
    }
    lock_leave(e, this);
}

// Typed from 0054c8c0
pub fn tes_object_cell_assign_persistent_refs_to_cells_in_world(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    cell_world: Ptr,
) {
    if cell_world.is_null()
        || !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_16c0,
            crate::cell_refs::cell_members::is_persistent(e, crate::word_as(this))
        )
    {
        return;
    }
    lock_enter(e, this);
    let mut cursor = first_node(e, this);
    while cursor != 0 {
        let item = cell_node_item(e, cursor);
        if !item.is_null() {
            let position = reference_position(e, item);
            let x = e.mem.f32(position);
            let cell_x = (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
            ))
            .u32() as i32)
                >> 12;
            let position = reference_position(e, item);
            let y = e.mem.f32(position + 4);
            let cell_y = (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
            ))
            .u32() as i32)
                >> 12;
            let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_75a0,
                crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                    e,
                    crate::word_as(cell_world),
                    crate::word_as(cell_x),
                    crate::word_as(cell_y)
                )
            ))
            .ptr::<TESObjectCELL>();
            if cell.is_null() {
                let (item_name, item_id) = name_and_id(e, item);
                let cell_id = form_id(e, this.addr());
                let world_name = e
                    .vcall(cell_world.addr(), CELL_SLOT_GET_NAME, &args![])
                    .u32();
                e.call(
                    DEBUG_PRINT,
                    &args![
                        MESSAGE_CELL_NOT_FOUND,
                        cell_x,
                        cell_y,
                        world_name,
                        cell_id,
                        item_name,
                        item_id
                    ],
                );
            } else {
                typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, cell, item, 0); inline);
            }
        }
        cursor = cell_node_next(e, cursor);
    }
    lock_leave(e, this);
}

// Typed from 0054ca90
pub fn tes_object_cell_remove_reference(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr) {
    if reference.is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0056_4e60,
        crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(reference))
    ) {
        let count = e.get(this, TESObjectCELL::sNumRefsWithVisibleDistant);
        e.set(
            this,
            TESObjectCELL::sNumRefsWithVisibleDistant,
            count.wrapping_sub(1),
        );
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7d20,
        crate::cell_refs::refr_ownership::encounter_zone(e, crate::word_as(reference))
    ) == 0
        && !data_handler_flag(e)
    {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6c20,
            crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
                e,
                crate::word_as(this)
            )
        ) != 0
        {
            let zone = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6c20,
                crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
                    e,
                    crate::word_as(this)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7dd0,
                crate::cell_refs::refr_ownership::set_encounter_zone(
                    e,
                    crate::word_as(reference),
                    crate::word_as(zone)
                )
            );
        } else {
            let zone = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6a90,
                crate::cell_refs::fields::tesobjectcell_read_owner_excluded_form(e)
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7dd0,
                crate::cell_refs::refr_ownership::set_encounter_zone(
                    e,
                    crate::word_as(reference),
                    crate::word_as(zone)
                )
            );
        }
    }
    lock_enter(e, this);
    let list = first_node(e, this);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), reference.addr());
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
    lock_leave(e, this);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_0ff0,
        crate::game_update::cells::cell_is_loaded(e, crate::word_as(this))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_23c0,
        crate::cell_refs::methods::tes_test_limit_2(e, crate::word_as(this))
    ) {
        let cell_object = e.global::<u32>(STATE_6_OBJECT_POINTER);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0052_70b0,
            crate::dispatch::loaded_refs::collection_remove(
                e,
                crate::word_as(cell_object),
                crate::word_as(reference)
            )
        );
    }
    if !e.get(this, TESObjectCELL::pLoadedData).is_null() {
        let loader = e.global::<u32>(GAME_LOADER_POINTER);
        let loading = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_21b0,
            crate::extra_data::copy::thread_flag_4(e, crate::word_as(loader))
        );
        if loading
            || (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_56d0,
                crate::cell_refs::refr_animation::has_script_or_inventory(
                    e,
                    crate::word_as(reference)
                )
            ) != 0)
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_5590,
                crate::cell_refs::cell_object::fn_00545590(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference)
                )
            );
        }
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a250,
            crate::cell_refs::reference_streams::tes_object_refr_is_activating_children(
                e,
                crate::word_as(reference)
            )
        ))
        .bool()
        {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_5670, crate::cell_refs::cell_state::remove_activating_reference(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_5360, crate::cell_refs::cell_state::tes_object_cell_remove_emittance_ref(e, crate::word_as(this), crate::word_as(reference)); registers this, reference);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_54f0,
            crate::cell_refs::reference_streams::tesobjectcell_invoke_form_type_2(
                e,
                crate::word_as(this),
                crate::word_as(reference)
            )
        );
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_16c0,
        crate::cell_refs::cell_members::is_persistent(e, crate::word_as(this))
    ) {
        let list = reference_extra_list(e, reference);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d390,
            crate::extra_data::packages::set_persistent_cell(e, crate::word_as(list), 0u32)
        );
        let cell_world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if !cell_world.is_null() {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7e40, crate::cell_refs::world_terrain::remove_from_persistent_ref_data(e, crate::word_as(cell_world), crate::word_as(reference)); registers cell_world, reference);
        }
        return;
    }
    e.vcall(reference.addr(), REFERENCE_SLOT_ADD_TO_CELL, &args![0u32]);
    if base_form(e, reference).addr() == e.global::<u32>(OCCLUSION_MARKER_FORM_234) {
        let list = reference_extra_list(e, reference);
        let planes = e
            .call(EXTRA_LIST_GET_OCCLUSION_LINKED_REFS, &args![list])
            .u32();
        if planes != 0 {
            for i in 0..4u32 {
                let linked = e.mem.u32(planes + 4 * i);
                if linked != 0 {
                    let list = reference_extra_list(e, Ptr::new(linked));
                    let links = e
                        .call(EXTRA_LIST_GET_OCCLUSION_LINKED_REFS, &args![list])
                        .u32();
                    if links != 0 {
                        for j in 0..4u32 {
                            if e.mem.u32(links + 4 * j) == reference.addr() {
                                e.mem.set_u32(links + 4 * j, 0);
                            }
                        }
                    }
                }
            }
        }
    }
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(reference))
    ) && !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))
    ) && !(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
    ) != 0)
    {
        e.vcall(this.addr(), CELL_SLOT_SET_LOADED, &args![1u32]);
    }
}

// Typed from 0054cfd0
pub fn tes_object_cell_get_coc_placement_info(
    e: &mut Engine,
    this: Ptr<TESObjectCELL>,
    out_position: Ptr,
    out_rotation: Ptr,
) {
    let grid_y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c60,
        crate::game_update::frame::cell_grid_y(e, crate::word_as(this))
    ))
    .u32() as i32;
    let y = grid_y.wrapping_shl(12).wrapping_add(0x800);
    let grid_x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c30,
        crate::game_update::frame::cell_grid_x(e, crate::word_as(this))
    ))
    .u32() as i32;
    let x = grid_x.wrapping_shl(12).wrapping_add(0x800);
    e.with_stack(12, |e, vector| {
        let result = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, vector, x as f32, y as f32, 0.0f32)
        );
        crate::dispatch::copy_words(e, result, out_position.addr(), 3);
    });
    crate::dispatch::copy_words(e, DEFAULT_VECTOR, out_rotation.addr(), 3);
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(COC_SETTING))
    );
    if e.mem.u8(text) == 0 || is_interior(e, this) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_0340,
            crate::cell_refs::cell_file::load_all_temp_data(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_d090,
            crate::cell_refs::cell_walks::determine_coc_placement(
                e,
                crate::word_as(this),
                crate::word_as(out_position),
                crate::word_as(out_rotation)
            )
        );
    }
}

// Typed from 005768b0
pub fn visit_parent_cells(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    let cell = e.get(this, TESObjectREFR::pParentCell);
    if !cell.is_null()
        && !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_0ff0,
            crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
        )
        && !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_23c0,
            crate::cell_refs::methods::tes_test_limit_2(e, crate::word_as(cell))
        )
    {
        return;
    }
    let model = e.vcall(me, SLOT_GET_3D, &args![]).u32();
    if model != 0 {
        let tes = global_word(e, GLOBAL_TES);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3860, crate::game_update::tes_helpers::lock_step(e, crate::word_as(tes), 1u8); words tes, 1u32);
        init_havok_for_base_form(e, this);
        handle_loaded_model(e, this, model);
        let tes = global_word(e, GLOBAL_TES);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3860, crate::game_update::tes_helpers::lock_step(e, crate::word_as(tes), 0u8); words tes, 0u32);
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_c880, crate::cell_refs::refr_members::set_loaded_flags(e, crate::word_as(this), 1u32, 1u8); words this, 1u32, 1u32);
}

// Typed from 00576d50
pub fn set_node_direction(e: &mut Engine, _unused_0: Ptr, node: Ptr) {
    if node.is_null() {
        return;
    }
    let n = node.addr();

    let direction = e.mem.alloc(16);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(direction), 0.0f32, 1u8, 0u8); words direction, 0.0f32, 1u32, 0u32);
    e.vcall(n, 0xb8, &args![direction]);
    let transform = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    let copy = e.mem.alloc(52);
    for word in 0..13 {
        let value = e.mem.u32(transform + word * 4);
        e.mem.set_u32(copy + word * 4, value);
    }
    let havok_transform = e.mem.alloc(72);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(havok_transform))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_7070,
        crate::cell_refs::operations::tesobjectrefr_invoke_offset_3(
            e,
            crate::word_as(Ptr::<()>::new(havok_transform))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_df80,
        crate::cell_refs::refr_updates::ni2hk(
            e,
            crate::word_as(havok_transform),
            crate::word_as(copy)
        )
    );

    let collision = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b610,
        crate::dispatch::scene::collision_object(e, crate::word_as(node))
    )
    .addr();
    let body = body_of(e, collision);
    let shape = if body != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004a_e6a0,
            crate::scene::containers::proxy_list_count(e, crate::word_as(body))
        )
    } else {
        0
    };
    if shape != 0 {
        let mut first_kind = 0u32;
        let mut second_kind = 0u32;
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, 0x0126_82e8u32, crate::word_as(shape))
        ) {
            first_kind = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0062_0b80,
                crate::dispatch::scene::word_8(e, crate::word_as(shape))
            );
        } else if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, 0x0126_82dcu32, crate::word_as(shape))
        ) {
            second_kind = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0062_0b80,
                crate::dispatch::scene::word_8(e, crate::word_as(shape))
            );
        } else if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, 0x0126_82d0u32, crate::word_as(shape))
        ) {
            let inner = e
                .call(0x0057_7190, &engine_core::args![Ptr::<()>::new(shape)])
                .u32();
            if inner != 0
                && engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(e, 0x0126_82e8u32, crate::word_as(inner))
                )
            {
                first_kind = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0062_0b80,
                    crate::dispatch::scene::word_8(e, crate::word_as(inner))
                );
            } else if inner != 0
                && engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(e, 0x0126_82dcu32, crate::word_as(inner))
                )
            {
                second_kind = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0062_0b80,
                    crate::dispatch::scene::word_8(e, crate::word_as(inner))
                );
            }
        }
        if first_kind != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_4120, crate::havok::triangle_and_weapon_shapes::support_21_transform_strip_bounds_strip_transforms::transform_strip_bounds(e,crate::word_as(first_kind),crate::word_as(havok_transform)));
        }
        if second_kind != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_36a0, crate::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_state::the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices(e,crate::word_as(second_kind),crate::word_as(havok_transform)));
        }
    }
    e.mem.free(direction);
    e.mem.free(copy);
    e.mem.free(havok_transform);

    let children = e.vcall(n, SLOT_AS_NODE, &args![]).u32();
    if children != 0 {
        let count = child_count(e, children);
        for index in 0..count {
            let child = child_at(e, children, index);
            typed_call!(crate::cell_refs::FAMILY, 0x0057_6d50, crate::cell_refs::scene_effects::set_node_direction(e, _unused_0, Ptr::new(child)); inline);
        }
    }
}

// Typed from 00577450
pub fn tes_object_refr_trans_change_callback(e: &mut Engine, node: Ptr, flags: u32) {
    let node_owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
    let refr = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, crate::word_as(node_owner))
    );
    if refr == 0 {
        return;
    }
    let model = e.vcall(refr, SLOT_GET_3D, &args![]).u32();

    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_c3c0,
        crate::env::cast::should_ragdoll(e, crate::word_as(refr), crate::word_as(model))
    );
    let scratch = e.mem.alloc(0x100);
    if flags & 1 != 0 {
        position_changed(e, node, node_owner, refr, scratch);
    }
    if flags & 2 != 0 {
        rotation_changed(e, node_owner, refr, scratch);
    }
    let model = e.vcall(refr, SLOT_GET_3D, &args![]).u32();
    let lighting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00b5_d9f0, crate::cell_refs::lighting::update_object_lighting(e, crate::word_as(lighting), crate::word_as(model), 1u8); words lighting, model, 1u32);
    e.mem.free(scratch);
}

// Typed from 00577e20
pub fn tes_object_refr_add_addon_nodes(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut added = false;
    if is_node(e, node) {
        let mut index = 0;
        while index < child_count(e, node) {
            let child = child_at(e, node, index);
            let child_as_node = child_node(e, child);
            if child_as_node != 0 {
                let name_holder = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(child_as_node))
                );
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_af70,
                    crate::forms::methods::tesmodeltextureswap_get_bool(
                        e,
                        crate::word_as(name_holder)
                    )
                ) {
                    let name_holder = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(child_as_node))
                    );
                    let name = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b1b0,
                        crate::dispatch::forward::modelloader_forward(
                            e,
                            crate::word_as(name_holder)
                        )
                    );
                    if engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_8a19,
                        crate::crt::string::strncmp(
                            e,
                            crate::word_as(name),
                            crate::word_as(BASE_PREFIX),
                            4u32
                        )
                    ) == 0
                    {
                        e.vcall(child_as_node, 0xf0, &args![index]);
                    }
                }
            }
            index += 1;
        }
        let addon = addon_for_node(e, node);
        if addon != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(e, crate::word_as(addon + 0x30))
            ) != 0
            && !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8bf0,
                crate::cell_refs::loader_members::addon_flag_0(e, crate::word_as(addon))
            )
        {
            let created = e.vcall(addon, 0x178, &args![0u32]).u32();
            if created != 0 {
                let created_node = e.vcall(created, 0x10, &args![]).u32();
                if created_node != 0 {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_c7d0,
                        crate::cell_refs::refr_members::set_fade_node_reference(
                            e,
                            crate::word_as(created_node),
                            0u32
                        )
                    );
                }
                let tick = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7f50,
                    crate::forms::leveled_list::random_number(e)
                );
                let seed = narrow((tick % 1000) as f64 / e.global::<f64>(RANDOM_DIVISOR));
                typed_call!(crate::cell_refs::FAMILY, 0x0057_84f0, crate::cell_refs::scene_effects::randomize_addons(e, created, seed); inline);
                e.vcall(node, 0xdc, &args![created, 1u32]);
                added = true;
            }
        }
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let child_as_node = child_node(e, child);
        if child_as_node != 0 {
            added |= typed_call!(crate::cell_refs::FAMILY, 0x0057_7e20, crate::cell_refs::scene_effects::tes_object_refr_add_addon_nodes(e, child_as_node); inline);
        }
        index += 1;
    }
    if added {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_02f0, crate::animation::anim_object::node_set_flag(e, crate::word_as(node), 1u8); words node, 1u32);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0057_6660, crate::dispatch::forward::tesobjectrefr_forward_5(e, crate::word_as(node), 0u8); words node, 0u32);
    }
    added
}

// Typed from 00578060
pub fn tes_object_refr_add_master_particle_addon_nodes(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut done = false;
    if is_node(e, node) {
        let addon = addon_for_node(e, node);
        if addon != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8bf0,
                crate::cell_refs::loader_members::addon_flag_0(e, crate::word_as(addon))
            )
        {
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8); words node, 0u32);
            let value = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0059_e300,
                crate::scripts::conditions::fn_0059e300(e, crate::word_as(addon))
            );
            let target = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_a190,
                crate::cell_refs::tes_p2::fn_0045a190(e)
            );
            engine_core::typed_call!(
                crate::particles::FAMILY,
                0x00c5_05c0,
                crate::particles::manager::add_emitter(
                    e,
                    engine_core::Ptr::new(target),
                    value,
                    engine_core::Ptr::new(node)
                )
            );
            done = true;
        }
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
    ) {
        return done;
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let child_as_node = child_node(e, child);
        if child_as_node != 0 {
            done |= typed_call!(crate::cell_refs::FAMILY, 0x0057_8060, crate::cell_refs::scene_effects::tes_object_refr_add_master_particle_addon_nodes(e, child_as_node); inline);
        }
        index += 1;
    }
    done
}

// Typed from 00578170
pub fn tes_object_refr_remove_master_particle_addon_nodes(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut done = false;
    if is_node(e, node) {
        let addon = addon_for_node(e, node);
        if addon != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8bf0,
                crate::cell_refs::loader_members::addon_flag_0(e, crate::word_as(addon))
            )
        {
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 1u8); words node, 1u32);
            done = true;
        }
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let child_as_node = child_node(e, child);
        if child_as_node != 0 {
            done |= typed_call!(crate::cell_refs::FAMILY, 0x0057_8170, crate::cell_refs::scene_effects::tes_object_refr_remove_master_particle_addon_nodes(e, child_as_node); inline);
        }
        index += 1;
    }
    done
}

// Typed from 00578250
pub fn visit_valid_nodes(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut accepted = false;
    if engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_0ea0,
        crate::refr_3d::set_3d::fn_00570ea0(e, crate::word_as(node))
    ) {
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_8570,
            crate::audio::bsaudio::bs_audio_stop_moving_sounds(
                e,
                crate::word_as(manager),
                crate::word_as(node),
                0.0f32,
                0u32
            )
        );
        accepted = true;
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let child_as_node = child_node(e, child);
        if child_as_node != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0057_8250, crate::cell_refs::scene_effects::visit_valid_nodes(e, child_as_node); inline);
        }
        index += 1;
    }
    accepted
}

// Typed from 00578300
pub fn tes_object_refr_remove_addon_nodes(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut removed = false;
    if is_node(e, node) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_9ee0,
            crate::havok::display_streams::bhk_world_remove_objects(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        ; words node, 1u32, 1u32);
        let addon = addon_for_node(e, node);
        if addon != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(e, crate::word_as(addon + 0x30))
            ) != 0
            && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_3470,
                crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
            ) != 0
        {
            e.vcall(addon, 0x150, &args![0u32]);
            engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_2160,
                crate::refr_3d::queries::fn_00572160(e, crate::word_as(node))
            );
            removed = true;
        }
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let child_as_node = child_node(e, child);
        if child_as_node != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0057_8300, crate::cell_refs::scene_effects::tes_object_refr_remove_addon_nodes(e, child_as_node); inline);
        }
        index += 1;
    }
    removed
}

// Typed from 00578400
pub fn tes_object_refr_has_addon_nodes(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    if is_node(e, node)
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_3470,
            crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
        ) != 0
    {
        return true;
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let child_as_node = child_node(e, child);
        if child_as_node != 0
            && typed_call!(crate::cell_refs::FAMILY, 0x0057_8400, crate::cell_refs::scene_effects::tes_object_refr_has_addon_nodes(e, child_as_node); inline)
        {
            return true;
        }
        index += 1;
    }
    false
}

// Typed from 005784f0
pub fn randomize_addons(e: &mut Engine, node: u32, value: f32) {
    if node == 0 {
        return;
    }
    let mut entry = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(node))
    )
    .addr();
    while entry != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1b20,
            crate::havok::decal_caster::set_float_at_10(
                e,
                crate::word_as(entry),
                crate::word_as(value)
            )
        );
        entry = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(entry))
        );
    }
    let second = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(5u32))
    );
    entry = if second != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(second))
        )
        .addr()
    } else {
        0
    };
    while entry != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1b20,
            crate::havok::decal_caster::set_float_at_10(
                e,
                crate::word_as(entry),
                crate::word_as(value)
            )
        );
        entry = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(entry))
        );
    }
    let children = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            typed_call!(crate::cell_refs::FAMILY, 0x0057_84f0, crate::cell_refs::scene_effects::randomize_addons(e, child, value); inline);
            index += 1;
        }
    }
}

// Typed from 005785e0
pub fn tes_object_refr_is_an_owner(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    mut check_base: bool,
) -> bool {
    let mut result = false;
    let mut owner = 0;
    let mut owner_global = 0;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
    ) != 0
    {
        owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
        );

        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_79f0,
            crate::cell_refs::refr_ownership::ownership_rank(e, crate::word_as(this))
        );
        owner_global = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7960,
            crate::cell_refs::refr_ownership::ownership_global(e, crate::word_as(this))
        );
    }
    if owner != 0 && actor != 0 {
        let mut actor_form = e.vcall(actor, 0x1a4, &args![]).u32();
        if actor_form == 0 {
            actor_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        }
        let mut as_bound_object = 0;
        let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(actor_form)); registers actor_form).i32();
        if (0x2a..=0x2b).contains(&form_type) {
            as_bound_object = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(actor_form),
                    0u32,
                    0x0118_3108u32,
                    0x0118_46e8u32,
                    0u32
                )
            );
        }
        if owner == actor_form {
            result = true;
        } else {
            let mut npc_owner = 0;
            if owner != 0 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() == FORM_TYPE_NPC_LIKE {
                npc_owner = owner;
            }
            if npc_owner != 0
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_8770,
                    crate::cell_refs::fields::tesobjectrefr_test_bit_9_at_34(
                        e,
                        crate::word_as(Ptr::<()>::new(npc_owner))
                    )
                )
            {
                check_base = true;
            }
            if npc_owner == 0 || !check_base {
                if owner_global != 0 {
                    let value = engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(owner_global)); registers owner_global).f64();
                    if value == e.global::<f64>(OWNERSHIP_VALUE_LIMIT) {
                        result = false;
                    }
                } else {
                    result = false;
                }
            } else if as_bound_object != 0
                && engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008b_8e90,
                    crate::ai::movement::is_in_faction(
                        e,
                        crate::word_as(actor),
                        crate::word_as(npc_owner)
                    )
                )
            {
                result = true;
            }
        }
    } else if owner == 0 {
        result = true;
    }
    result
}

// Typed from 00578870
pub fn reference_location_name(e: &mut Engine, this: Ptr, result: Ptr) {
    let mut cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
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
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(cell + 0x18))
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(result),
                crate::word_as(name),
                crate::word_as(0u32)
            )
        ));
        return;
    }
    let place = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this)
        )
    ))
    .u32();
    if place != 0 {
        let [x, y, z] = {
            let position = e.vcall(this.addr(), SLOT_POSITION_PTR, &args![]).u32();
            [
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            ]
        };
        e.vcall(place, 0x138, &args![result, x, y, z]);
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(result),
                crate::word_as(EMPTY_STRING),
                crate::word_as(0u32)
            )
        ));
    }
}

// Typed from 00578a80
#[allow(clippy::too_many_arguments)]
pub fn play_dialogue_line(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    topic: u32,
    dialogue_arg: u32,
    ignore_3d: u8,
    variant: u8,
    read_lip_length: u8,
    _unused_7: u32,
    subtitle_flag: u8,
) -> Ptr {
    let me = this.addr();
    let handle = e.mem.alloc(12);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
    );
    let dialogue = e
        .call(
            0x0061_b320,
            &args![topic, me, dialogue_arg, 0u32, 0u32, 0u32],
        )
        .u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ad20,
        crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
            e,
            crate::word_as(this),
            crate::word_as(topic)
        )
    );

    if base_form_of(e, me) != 0 && base_form_type(e, me) == 0x16 {
        base_form_of(e, me);
    }
    if dialogue != 0 {
        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, dialogue));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_ace0,
            crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                e,
                crate::word_as(this),
                crate::word_as(info)
            )
        );
        if info != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f170,
                crate::forms::topic_info::run_result(
                    e,
                    crate::word_as(info),
                    crate::word_as(0u32),
                    crate::word_as(me)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f150,
                crate::forms::lifecycle::tes_topic_info_add_topic_list(e, crate::word_as(info))
            );
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c7b0,
            crate::interface::dialogue_item::dialogue_item_first_response(
                e,
                crate::word_as(dialogue)
            )
        );
        let response = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c820,
            crate::interface::dialogue_item::dialogue_item_get_current_response(
                e,
                crate::word_as(dialogue)
            )
        );
        if response != 0 {
            let holder = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(response))
            )
            .addr();
            if first_dword(e, holder) == 0 {
                if info != 0 {
                    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me));
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_90f0,
                        crate::cell_refs::components::tesobjectrefr_update_extra_get_say_to(
                            e,
                            crate::word_as(id),
                            0u32
                        )
                    );
                }
            } else {
                let holder = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(response))
                )
                .addr();
                let name = first_dword(e, holder);
                say_play_sound(
                    e,
                    me,
                    handle,
                    name,
                    ignore_3d != 0,
                    variant != 0,
                    read_lip_length != 0,
                );
            }
            let setting = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(
                    e,
                    crate::word_as(OBJECT_SUBTITLE_SETTING)
                )
            );
            let show = e.mem.u8(setting) != 0
                || (is_actor_ref(e, me)
                    && engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008c_1bc0,
                        crate::ai::actor_p7::always_show_subtitles(e, crate::word_as(me))
                    ));
            if show {
                let position = e.vcall(me, SLOT_POSITION_PTR, &args![]).u32();
                let [x, y, z] = position_words(e, position);
                let copy = e.mem.alloc(12);
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(copy),
                        crate::word_as(handle)
                    )
                );
                let [h0, h1, h2] = position_words(e, copy);
                let holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                let text = first_dword(e, holder);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5210, crate::interface::interface_cpp::interface_show_subtitle(e, crate::word_as(text), crate::word_as(h0), crate::word_as(h1), crate::word_as(h2), crate::word_as(x), crate::word_as(y), crate::word_as(z), crate::word_as(dialogue_arg), crate::word_as(u32::from(subtitle_flag))); words text, h0, h1, h2, x, y, z, dialogue_arg, u32::from(subtitle_flag));
                e.mem.free(copy);
            }
        }
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8900,
        crate::extra_data::access::sound_handle_copy(
            e,
            crate::word_as(out),
            crate::word_as(handle)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    e.mem.free(handle);
    out
}

// Typed from 00579690
pub fn owned_object_check(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let mut result = false;
    let lock = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(me))
    );
    if e.vcall(player, 0x22c, &args![0u32]).bool() {
        return false;
    }
    if base_form_type(e, me) == 0x1c {
        let door = base_form_of(e, me);
        let player = e.global::<u32>(GLOBAL_PLAYER);
        let lock_applies = door != 0
            && !typed_call!(crate::cell_refs::FAMILY, 0x0057_85e0, crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(e, Ptr::new(me), player, true); inline)
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(me))
            ) != 0;
        if lock_applies {
            if e.call(0x0051_8f00, &args![me, player, 0u32, 0u32]).bool() {
                return false;
            }
            if lock != 0
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_21a0,
                    crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
                )
            {
                result = true;
            } else {
                result = teleport_owner_test(e, me, false);
            }
        } else {
            result = teleport_owner_test(e, me, true);
        }

        if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
            && e.site(0x0057_9942, &[me, u32::from(result)]).is_some()
        {
            return result;
        }
    } else if base_form_type(e, me) == 0x27 {
        let furniture = base_form_of(e, me);
        let player = e.global::<u32>(GLOBAL_PLAYER);
        result = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_9420,
            crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(furniture))
        ) && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(me))
        ) != 0
            && !typed_call!(crate::cell_refs::FAMILY, 0x0057_85e0, crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(e, Ptr::new(me), player, true); inline);
    } else {
        let player = e.global::<u32>(GLOBAL_PLAYER);
        if base_form_type(e, me) == 0x2a
            && engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0049_97b0,
                crate::game_update::readers::is_walking(e, crate::word_as(player))
            )
            && !e.vcall(me, 0x22c, &args![0u32]).bool()
        {
            result = true;
        } else if base_form_type(e, me) == 0x2b
            && engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0049_97b0,
                crate::game_update::readers::is_walking(e, crate::word_as(player))
            )
        {
            let base = base_form_of(e, me);
            let cast = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base),
                    0u32,
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_BOUND_OBJECT_TARGET_A),
                    0u32
                )
            );
            if cast != 0
                && creature_activation_question(e, cast)
                && !e.vcall(me, 0x22c, &args![0u32]).bool()
            {
                result = true;
            }
        }
    }
    if !result
        && base_form_type(e, me) != 0x2b
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(me))
        ) != 0
    {
        let player = e.global::<u32>(GLOBAL_PLAYER);
        if !typed_call!(crate::cell_refs::FAMILY, 0x0057_85e0, crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(e, Ptr::new(me), player, true); inline)
        {
            result = true;
        }
    }
    result
}

// Typed from 00579ac0
pub fn play_door_sound(e: &mut Engine, this: Ptr, start: u8) {
    let me = this.addr();
    if base_form_of(e, me) == 0 {
        return;
    }
    if start != 0 {
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me))
            && !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_7ba0,
                crate::forms::fields::test_bit_23_at_8(e, crate::word_as(me))
            )
        {
            let form_type = base_form_type(e, me);
            let choice = sound_for_base_form(e, me, form_type);
            start_sound(e, me, &choice);
        }
    } else {
        if sound_carrying_type(base_form_type(e, me)) {
            fade_out_sound_extra(e, me);
        }
        if base_form_of(e, me) != 0 && base_form_type(e, me) == 0x15 {
            let base = base_form_of(e, me);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
            ) != 0
            {
                let loading = e.global::<u32>(GLOBAL_FLAG_OBJECT);
                if !engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loading))
                ) {
                    let handler = e.global::<u32>(GLOBAL_DATA_HANDLER);
                    if !(engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_26e0,
                        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
                    ) != 0)
                    {
                        engine_core::typed_call!(crate::audio::FAMILY, 0x0083_25b0, crate::audio::radio::fn_008325b0(e, crate::word_as(me), 0u8); words me, 0u32);
                    }
                }
            }
        }
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(me))
    )
    .addr()
        != 0
    {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_a3c0, crate::cell_refs::operations::tes_object_refr_update_addon_node_sounds(e, crate::word_as(this), crate::word_as(start)); words this, start);
    }
}

// Typed from 0057a2f0
pub fn accepts_sound_reference(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    if base_form_of(e, me) == 0 {
        return false;
    }
    sound_carrying_type(base_form_type(e, me))
}

// Typed from 0057a410
pub fn play_reference_sound(e: &mut Engine, this: Ptr, node: u32, flag: u8) {
    if node == 0 {
        return;
    }
    let mut flag = flag;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
    ) {
        flag = 1;
    }
    if is_node(e, node) {
        let record = addon_for_node(e, node);
        if record != 0
            && engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_1b60,
                crate::pathing::navmesh::info_mesh(e, crate::word_as(record))
            ) != 0
        {
            addon_node_sound(e, node, record, flag);
        }
    }
    let as_node = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
    if as_node != 0 {
        let mut index = 0;
        while index < child_count(e, as_node) {
            let child = child_at(e, as_node, index);
            if child != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0057_a410, crate::cell_refs::scene_effects::play_reference_sound(e, this, child, flag); inline);
            }
            index += 1;
        }
    }
}

// Typed from 0057a770
pub fn find_or_create_sound_record(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    let mut record = e
        .call(FIND_RECORD_BY_TYPE, &args![me, RECORD_TYPE_0X6D])
        .u32();
    if record == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x18u32)
        )
        .addr();
        let receiver = if memory != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_a960,
                crate::cell_refs::lifecycle::tesobjectrefr_construct_3(
                    e,
                    crate::word_as(Ptr::<()>::new(memory))
                )
            )
            .addr()
        } else {
            0
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(receiver),
                crate::word_as(me)
            )
        );
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x10u32)
        )
        .addr();
        record = if memory != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_a870,
                crate::cell_refs::lifecycle::tesobjectrefr_construct_2(
                    e,
                    crate::word_as(Ptr::<()>::new(memory)),
                    crate::word_as(receiver)
                )
            )
            .addr()
        } else {
            0
        };
        let list = extra_list_of(e, me);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_ff60,
            crate::cell_refs::extra_list::add_extra(
                e,
                crate::word_as(list),
                crate::word_as(record)
            )
        );
    }
    e.mem.u32(record + 0xc)
}

// Typed from 0057ab70
pub fn clear_reference_sounds(e: &mut Engine) {
    let cursor = e.mem.alloc(12);

    let first = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(OBJECT_REFERENCE_MAP))
    );
    e.mem.set_u32(cursor, first);
    while e.mem.u32(cursor) != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_7f20,
            crate::pathing::navmesh_info_map::map_step(
                e,
                crate::word_as(OBJECT_REFERENCE_MAP),
                crate::word_as(cursor),
                crate::word_as(cursor + 4),
                crate::word_as(cursor + 8)
            )
        );
        let reference = e.mem.u32(cursor + 4);
        let value = e.mem.u32(cursor + 8);
        if reference == 0 || value == 0 {
            continue;
        }
        let same_cell = model_of(e, reference) != 0 && {
            let cell = parent_cell_of(e, reference);
            let from_cell = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_97a0,
                crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(cell))
            )
            .addr();
            let model = model_of(e, reference);
            let from_model = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(model))
            );
            from_cell == from_model
        };
        if same_cell {
            continue;
        }
        let cell = parent_cell_of(e, reference);
        let target = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_5960, crate::cell_refs::cell_state::register_loaded_marker(e, crate::word_as(cell), crate::word_as(value)); registers cell, value).u32();
        if target == 0 {
            continue;
        }
        let model = model_of(e, reference);
        let owner = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(model))
        );
        let model = model_of(e, reference);
        e.vcall(owner, 0xe8, &args![model]);
        let model = model_of(e, reference);
        e.vcall(target, 0xdc, &args![model, 1u32]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9ae0,
            crate::cell_refs::reference_streams::tesobjectrefr_invoke_has_multi_bound_data(
                e,
                crate::word_as(reference),
                crate::word_as(value)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(OBJECT_REFERENCE_MAP))
    );
    e.mem.free(cursor);
}

// Typed from 0057ada0
pub fn copy_primitive_bounds(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let list = extra_list_of(e, me);
    let primitive = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    );
    if primitive == 0 {
        return;
    }
    let base_234 = e.global::<u32>(GLOBAL_BASE_FORM_234);
    let base_23c = e.global::<u32>(GLOBAL_BASE_FORM_23C);
    let base_238 = e.global::<u32>(GLOBAL_BASE_FORM_238);
    let base_230 = e.global::<u32>(GLOBAL_BASE_FORM_230);
    if base_form_of(e, me) == base_234 || base_form_of(e, me) == base_23c {
        let is_234 = base_form_of(e, me) == base_234;
        let list = extra_list_of(e, me);
        let target = if is_234 {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2120,
                crate::extra_data::followers::occlusion_plane(e, crate::word_as(list))
            )
        } else {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_0dd0,
                crate::extra_data::rooms::portal(e, crate::word_as(list))
            )
        };
        if target != 0 {
            primitive_to_target(e, primitive, target);
        }
    } else if base_form_of(e, me) == base_238 || base_form_of(e, me) == base_230 {
        let is_238 = base_form_of(e, me) == base_238;
        let target = if is_238 {
            let list = extra_list_of(e, me);
            let shape_owner = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_0ed0,
                crate::extra_data::rooms::room(e, crate::word_as(list))
            );
            if shape_owner == 0 {
                return;
            }
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(shape_owner))
            )
        } else {
            let list = extra_list_of(e, me);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2020,
                crate::extra_data::followers::multi_bound(e, crate::word_as(list))
            )
        };
        if target != 0 {
            let node = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(target))
            )
            .addr();
            if node != 0 {
                primitive_to_shape_node(e, me, primitive, target, node);
            }
        }
    }
    let zero = e.mem.alloc(12);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(zero), 0.0f32, 0u8, 0u8); words zero, 0.0f32, 0u32, 0u32);
    let helper = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(helper), crate::word_as(zero))
    );
    e.mem.free(zero);
}

// Typed from 0057b240
pub fn clamped_reference_count(e: &mut Engine, this: Ptr, entering: u8) {
    let me = this.addr();
    let refr = this.cast::<TESObjectREFR>();
    let loaded = e.get(refr, TESObjectREFR::pLoadedData);
    if loaded.is_null() {
        return;
    }
    let loaded = loaded.cast::<LoadedReferenceData>();
    let delta = if entering != 0 { 1 } else { -1 };
    let mut count = e.get(loaded, LoadedReferenceData::iUnderwaterCount) + delta;
    e.set(loaded, LoadedReferenceData::iUnderwaterCount, count);
    if count < 0 {
        count = 0;
        e.set(loaded, LoadedReferenceData::iUnderwaterCount, 0);
    }
    e.set(loaded, LoadedReferenceData::pCurrentWaterObject, Ptr::NULL);
    match count {
        0 => {
            let list = extra_list_of(e, me);
            let extra = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(0x7eu32)); words list, 0x7eu32).addr();
            let water = if extra != 0 {
                let inner = e.mem.u32(extra + 0x1c);
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, inner + 4))
            } else {
                0
            };
            let loaded = e
                .get(refr, TESObjectREFR::pLoadedData)
                .cast::<LoadedReferenceData>();
            e.set(
                loaded,
                LoadedReferenceData::pCurrentWaterObject,
                Ptr::new(water),
            );
            if !is_actor_ref(e, me) && base_form_type(e, me) != 0x1c {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4a10, crate::forms::tesform::set_flag_40_again(e, crate::word_as(me), false); words me, 0u32);
            }
        }
        1 => {
            let list = if parent_cell_of(e, me) != 0 {
                let cell = parent_cell_of(e, me);
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_5710,
                    crate::cell_refs::reference_streams::tesobjectcell_get_p_loaded_data(
                        e,
                        crate::word_as(cell)
                    )
                ))
                .u32()
            } else {
                0
            };
            let mut node = list;
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let water = e.mem.u32(slot);
                let base = base_form_of(e, water);
                let cast = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(base),
                        0u32,
                        crate::word_as(TYPE_TES_BOUND_OBJECT),
                        crate::word_as(TYPE_BOUND_OBJECT_TARGET_B),
                        0u32
                    )
                );
                if engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2440,
                    crate::game_update::tes_cells::is_cell_water(e, crate::word_as(cast))
                ) {
                    let loaded = e
                        .get(refr, TESObjectREFR::pLoadedData)
                        .cast::<LoadedReferenceData>();
                    e.set(
                        loaded,
                        LoadedReferenceData::pCurrentWaterObject,
                        Ptr::new(water),
                    );
                    break;
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            if !is_actor_ref(e, me) && base_form_type(e, me) != 0x1c {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4a10, crate::forms::tesform::set_flag_40_again(e, crate::word_as(me), true); words me, 1u32);
            }
        }
        _ => {}
    }
}

// Typed from 0057b520
pub fn tes_object_refr_remove_from_all_water(e: &mut Engine, this: Ptr, flag: u8) {
    let me = this.addr();
    let tes = global_word(e, GLOBAL_TES);
    let water = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(tes))
    );
    let list = extra_list_of(e, me);
    let extra = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(EXTRA_TYPE_WATER)); words list, EXTRA_TYPE_WATER).addr();
    if flag == 0 {
        if extra != 0 {
            let list = extra_list_of(e, me);
            let zones = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f1d0,
                crate::extra_data::more_setters::water_zone_map(e, crate::word_as(list))
            );
            if zones != 0 {
                let first = engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004b_9ba0,
                    crate::scene::maths::map_first(e, crate::word_as(zones))
                );

                e.with_stack(12, |e, slots| {
                    let at = slots.addr();
                    e.mem.set_u32(at, first);
                    while e.mem.u32(at) != 0 {
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_7f20, crate::pathing::navmesh_info_map::map_step(e, crate::word_as(zones), crate::word_as(at), crate::word_as(at + 4), crate::word_as(at + 8)));
                        let key = e.mem.u32(at + 4);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b700, crate::cell_refs::operations::tesobjectrefr_invoke_in_order_3(e, crate::word_as(Ptr::<()>::new(key)), crate::word_as(me)));
                        let height = e.mem.f32(key + 0x18);
                        let zone_id =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, key + 4));
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_5df0, crate::cell_refs::operations::tes_water_system_remove_tes_object_from_water_group(e, crate::word_as(water), crate::word_as(zone_id), crate::word_as(me), crate::word_as(height)));
                    }
                });
            }
        }
    } else {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
        );
        if cell != 0 {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
            );
            let target = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            );
            if target != 0 {
                let listener = crate::forms::unplaced_a_005::read_word_24(e, target);
                if listener != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x0062_0130,
                        crate::havok::zone_target::remove_target(
                            e,
                            crate::word_as(listener + 0x14),
                            crate::word_as(me)
                        )
                    );
                    engine_core::typed_call!(crate::havok::FAMILY, 0x0063_1370, crate::havok::unplaced_a_006::water_listener_prune_contacts(e, crate::word_as(listener), crate::word_as(me), crate::word_as(0u32), crate::word_as(1u32)); registers listener, me, 0u32, 1u32);
                }
            }
        }
    }
    if extra != 0 {
        let list = extra_list_of(e, me);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(list), crate::word_as(extra), true); words list, extra, 1u32);
    }

    let cell = e.mem.u32(me + 0x40);
    if cell != 0
        && engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(cell))
        )
    {
        let height = {
            let parameters = args![this];
            e.inline_helper().call(0x0057_b0a0, &parameters).f32()
        };
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_5df0,
            crate::cell_refs::operations::tes_water_system_remove_tes_object_from_water_group(
                e,
                crate::word_as(water),
                0u32,
                crate::word_as(me),
                crate::word_as(height)
            )
        );
    }
    let tes = global_word(e, GLOBAL_TES);
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(tes))
    ) != 0
    {
        let tes = global_word(e, GLOBAL_TES);
        let system = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_5fe0,
            crate::cell_refs::water::fn_004e5fe0(e, crate::word_as(system), crate::word_as(me))
        );
    }
    if e.vcall(me, SLOT_IS_ACTOR, &args![]).bool() {
        let controller = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(me))
        );
        if controller != 0 {
            let height = {
                let parameters = args![this];
                e.inline_helper().call(0x0057_b0a0, &parameters).f32()
            };
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b1d0,
                crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                    e,
                    crate::word_as(Ptr::<()>::new(controller)),
                    crate::word_as(height)
                )
            );
        }
    }

    let loaded = e.mem.u32(me + 0x64);
    if loaded != 0 {
        e.mem.set_u32(loaded + 4, 0);
        e.mem.set_u32(loaded, 0);
    }
}

// Typed from 0057b7c0
pub fn actor_process_check(e: &mut Engine, this: Ptr, topic: u32, flag: u8, _unused_3: u32) {
    let me = this.addr();
    let lock = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(OBJECT_LOCK_STATE))
    );
    let saved = e.mem.u32(lock);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(OBJECT_LOCK_STATE),
            0x7fff_ffffu32
        )
    );
    if e.vcall(me, SLOT_IS_ACTOR, &args![]).bool() {
        say_topic_as_actor(e, me, topic, flag);
    } else {
        say_topic_as_object(e, me, topic);
    }
    e.vcall(me, 0xd0, &args![1u32]);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(OBJECT_LOCK_STATE),
            crate::word_as(saved)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_e570,
        crate::ai::process_lists::sort_close_to_player(e, crate::word_as(OBJECT_PROCESS_LISTS))
    );
}

// Typed from 0057bd80
pub fn transformed_node_position(e: &mut Engine, this: Ptr, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut handled = false;
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(TYPE_BOUNDED_NODE),
            crate::word_as(node)
        )
    ) {
        rebuild_bound(e, node);
        handled = true;
    }
    let as_node = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
    if as_node != 0 {
        let mut index = 0u32;
        while index
            < engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_3470,
                crate::dispatch::scene::esize_of_children(e, crate::word_as(as_node))
            )
        {
            let child = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(as_node), crate::word_as(index))
            )
            .addr();
            if typed_call!(crate::cell_refs::FAMILY, 0x0057_bd80, crate::cell_refs::scene_effects::transformed_node_position(e, this, child); inline)
            {
                return true;
            }
            index += 1;
        }
    }
    handled
}

// Typed from 0057c180
pub fn tes_object_refr_create_loaded_data(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if e.mem.u32(me + 0x64) != 0 {
        return;
    }
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x1cu32)
    )
    .addr();
    let loaded = if memory != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c2a0,
            crate::cell_refs::lifecycle::tesobjectrefr_query_field_14(
                e,
                crate::word_as(Ptr::<()>::new(memory))
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(me + 0x64, loaded);

    e.mem.set_u32(loaded, 0);
    e.mem.set_u32(loaded + 4, 0);
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
    );
    let height = if cell != 0
        && engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(cell))
        ) {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_71e0,
            crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                e,
                crate::word_as(cell)
            )
        ))
        .f32()
    } else {
        e.global::<f32>(NO_WATER_HEIGHT)
    };

    e.mem.set_f32(loaded + 8, height);
    let radius = e.global::<f32>(NO_CACHED_RADIUS);
    e.mem.set_f32(loaded + 0xc, radius);
    e.mem.set_u32(loaded + 0x10, 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(loaded + 0x14),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(loaded + 0x18),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 0057c300
pub fn delete_loaded_data(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let loaded = e.mem.u32(me + 0x64);
    if loaded == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(loaded + 0x14),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(loaded + 0x18),
            engine_core::Ptr::new(0)
        )
    );
    let loaded = e.mem.u32(me + 0x64);
    if loaded != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c370,
            crate::cell_refs::components::tesobjectrefr_destruct(
                e,
                crate::word_as(Ptr::<()>::new(loaded)),
                1u32
            )
        );
    }
    e.mem.set_u32(me + 0x64, 0);
}

// Typed from 0057c6a0
pub fn next_matching_word(e: &mut Engine, this: Ptr, key: u32, cursor: u32) -> u32 {
    let mut cursor = cursor;
    if cursor == 0 {
        cursor = first_dword(e, this.addr());
    }

    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), cursor);
        loop {
            let current = e.mem.u32(slot.addr());
            if current == 0 {
                return 0;
            }
            let entry = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(slot.addr())
                )
            );
            if engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_0460,
                crate::scene::containers::pointer_equals(
                    e,
                    crate::word_as(key),
                    crate::word_as(entry)
                )
            ) {
                return current;
            }
        }
    })
}
pub(crate) fn jip_ash_pile_test(e: &mut Engine, site: u32, refr: u32) -> Option<bool> {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED == 0 {
        return None;
    }
    e.site(site, &[refr]).map(|answer| answer & 0xff != 0)
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0043_5e40,
            extra_friend_hits_remove_old_hits(Ptr<ExtraFriendHits>)
        ),
        entry!(0x0043_6780, copy_talking_object(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x0043_6cb0,
            construct_faction_changes(Ptr<ExtraFactionChanges>) -> Ptr<ExtraFactionChanges>
        ),
        entry!(
            0x0043_6e10,
            expel_from_faction(Ptr<ExtraFactionChanges>, Ptr)
        ),
        entry!(
            0x0043_6f20,
            update_faction_rank(Ptr<ExtraFactionChanges>, Ptr, u8)
        ),
        entry!(
            0x0043_6f80,
            set_or_add_faction_rank(Ptr<ExtraFactionChanges>, Ptr, u8)
        ),
        entry!(
            0x0043_70f0,
            merge_faction_changes(Ptr<ExtraFactionChanges>, Ptr)
        ),
        entry!(
            0x0043_7290,
            extra_radio_data_compare(Ptr<ExtraRadioData>, Ptr) -> bool
        ),
        entry!(
            0x0043_7300,
            extra_combat_style_compare(Ptr<ExtraCombatStyle>, Ptr) -> bool
        ),
        entry!(0x0043_73c0, extra_ammo_compare(Ptr<ExtraAmmo>, Ptr) -> bool),
        entry!(
            0x0043_7440,
            construct_daily_topic(Ptr<ExtraSayTopicInfoOnceADay>) -> Ptr<ExtraSayTopicInfoOnceADay>
        ),
        entry!(
            0x0043_75c0,
            destroy_daily_topic(Ptr<ExtraSayTopicInfoOnceADay>)
        ),
        entry!(
            0x0043_7850,
            update_water_zone_map(Ptr<ExtraWaterZoneMap>, u32, bool)
        ),
        entry!(
            0x0043_7d10,
            destroy_swim_breadcrumbs(Ptr<ExtraFollowerSwimBreadcrumbs>)
        ),
        entry!(
            0x0043_7e50,
            append_swim_breadcrumb(
                Ptr<ExtraFollowerSwimBreadcrumbs>,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        entry!(0x004a_4cc0, equal_float_lanes(Ptr, Ptr) -> bool),
        entry!(0x004a_53e0, bgs_primitive_plane_set_color(Ptr, Ptr)),
        entry!(0x004a_55a0, bgs_primitive_plane_set_radii(Ptr, Ptr)),
        entry!(0x004a_5f50, bgs_primitive_plane_make_occlusion_plane(Ptr) -> u32),
        entry!(0x004a_6150, bgs_primitive_plane_make_portal(Ptr) -> u32),
        entry!(0x004a_64e0, color_box_vertices(Ptr, Ptr)),
        entry!(0x004a_6640, build_box_geometry(Ptr, Ptr)),
        entry!(0x004a_6e30, box_multibound_shape(Ptr, Ptr) -> u32),
        entry!(0x004a_7240, bgs_primitive_sphere_is_inside(Ptr, Ptr) -> bool),
        entry!(0x004a_72d0, bgs_primitive_sphere_build(Ptr)),
        entry!(0x004a_7830, bgs_primitive_sphere_set_color(Ptr, Ptr)),
        entry!(0x004a_7aa0, bgs_primitive_sphere_make_multi_bound_shape(Ptr, u32) -> u32),
        entry!(0x0052_93f0, image_space_modifier_instance_stop(Ptr<Base>)),
        entry!(
            0x0052_9490,
            construct_default_modifier(Ptr<Form>) -> Ptr<Form>
        ),
        entry!(
            0x0052_9540,
            construct_modifier_base(Ptr<Base>, f32, f32, Ptr) -> Ptr<Base>
        ),
        entry!(
            0x0052_9700,
            form_ctor(Ptr<Form>, Ptr, f32, f32, Ptr) -> Ptr<Form>
        ),
        entry!(0x0052_99a0, form_trigger(Ptr, f32, Ptr) -> Ptr),
        entry!(0x0052_9ae0, form_trigger_if_not_active(Ptr, f32, Ptr) -> Ptr),
        entry!(0x0052_9c90, form_stop(Ptr)),
        entry!(
            0x0052_9df0,
            switch_modifier_form(Ptr<Form>, Ptr, f32, f32, Ptr) -> bool
        ),
        entry!(0x0052_9ec0, form_print_info(Ptr<Form>, Ptr)),
        entry!(
            0x0052_9fb0,
            construct_depth_of_field(Ptr<Dof>, f32, f32, u32, f32, f32, f32, Ptr, f32) -> Ptr<Dof>
        ),
        entry!(0x0052_a240, dof_print_info(Ptr<Dof>, Ptr)),
        entry!(
            0x0052_a290,
            construct_radial_blur(
                Ptr<RadialBlur>,
                f32,
                f32,
                Ptr,
                f32,
                f32,
                f32,
                f32,
                f32,
                Ptr,
            ) -> Ptr<RadialBlur>
        ),
        entry!(0x0052_a530, rb_print_info(Ptr<RadialBlur>, Ptr)),
        entry!(
            0x0052_a590,
            construct_depth_radial_blur(
                Ptr<DepthRadialBlur>,
                f32,
                f32,
                Ptr,
                f32,
                u32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                Ptr,
            ) -> Ptr<DepthRadialBlur>
        ),
        entry!(
            0x0052_a8b0,
            temp_ctor(Ptr<Temp>, f32, f32, Ptr, f32) -> Ptr<Temp>
        ),
        entry!(
            0x0054_79c0,
            paint_pixel(Ptr<TESObjectCELL>, i32, i32, Ptr, u32, u8)
        ),
        entry!(
            0x0054_7ad0,
            paint_canopy_shadow(Ptr<TESObjectCELL>, f32, f32, f32, u32, u32)
        ),
        entry!(
            0x0054_8230,
            tes_object_cell_add_reference(Ptr<TESObjectCELL>, Ptr, u8)
        ),
        entry!(
            0x0054_8880,
            tes_object_cell_attach_reference_3d(Ptr<TESObjectCELL>, Ptr, u32)
        ),
        entry!(
            0x0054_96b0,
            tes_object_cell_perform_cell_node_attach(Ptr<TESObjectCELL>, Ptr, Ptr)
        ),
        entry!(0x0054_ae30, tes_object_cell_perform_queued_child_attaches()),
        entry!(0x0054_afb0, pick_cell_reference(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x0054_b260,
            copy_owned_references(Ptr<TESObjectCELL>, Ptr, Ptr)
        ),
        entry!(
            0x0054_c8c0,
            tes_object_cell_assign_persistent_refs_to_cells_in_world(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_ca90,
            tes_object_cell_remove_reference(Ptr<TESObjectCELL>, Ptr)
        ),
        entry!(
            0x0054_cfd0,
            tes_object_cell_get_coc_placement_info(Ptr<TESObjectCELL>, Ptr, Ptr)
        ),
        entry!(0x0057_68b0, visit_parent_cells(Ptr<TESObjectREFR>)),
        entry!(0x0057_6d50, set_node_direction(Ptr, Ptr)),
        entry!(0x0057_7450, tes_object_refr_trans_change_callback(Ptr, u32)),
        entry!(0x0057_7e20, tes_object_refr_add_addon_nodes(u32) -> bool),
        entry!(0x0057_8060, tes_object_refr_add_master_particle_addon_nodes(u32) -> bool),
        entry!(0x0057_8170, tes_object_refr_remove_master_particle_addon_nodes(u32) -> bool),
        entry!(0x0057_8250, visit_valid_nodes(u32) -> bool),
        entry!(0x0057_8300, tes_object_refr_remove_addon_nodes(u32) -> bool),
        entry!(0x0057_8400, tes_object_refr_has_addon_nodes(u32) -> bool),
        entry!(0x0057_84f0, randomize_addons(u32, f32)),
        entry!(0x0057_85e0, tes_object_refr_is_an_owner(Ptr, u32, bool) -> bool),
        entry!(0x0057_8870, reference_location_name(Ptr, Ptr)),
        entry!(0x0057_8a80, play_dialogue_line(Ptr, Ptr, u32, u32, u8, u8, u8, u32, u8) -> Ptr),
        entry!(0x0057_9690, owned_object_check(Ptr) -> bool),
        entry!(0x0057_9ac0, play_door_sound(Ptr, u8)),
        entry!(0x0057_a2f0, accepts_sound_reference(Ptr) -> bool),
        entry!(0x0057_a410, play_reference_sound(Ptr, u32, u8)),
        entry!(0x0057_a770, find_or_create_sound_record(Ptr) -> u32),
        entry!(0x0057_ab70, clear_reference_sounds()),
        entry!(0x0057_ada0, copy_primitive_bounds(Ptr)),
        entry!(0x0057_b240, clamped_reference_count(Ptr, u8)),
        entry!(0x0057_b520, tes_object_refr_remove_from_all_water(Ptr, u8)),
        entry!(0x0057_b7c0, actor_process_check(Ptr, u32, u8, u32)),
        entry!(0x0057_bd80, transformed_node_position(Ptr, u32) -> bool),
        entry!(0x0057_c180, tes_object_refr_create_loaded_data(Ptr)),
        entry!(0x0057_c300, delete_loaded_data(Ptr)),
        entry!(0x0057_c6a0, next_matching_word(Ptr, u32, u32) -> u32),
    ]
}
