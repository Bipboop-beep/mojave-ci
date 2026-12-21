//! Decal geometry, animated effects and spell values.

use super::active_effect::ActiveEffect;
use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, NiPlane, NiPoint3};
use engine_core::x87::x87_step;
layout! {



    pub struct BSTempEffectSimpleDecal: 0x144 {

        0x18 bFinished: bool,

        0x19 bFinalize: bool,

        0x1A bOcclusionQuery: bool,

        0x1C pOcclusionQuery: Ptr,

        0x20 spQueryTexture: Ptr,

        0x24 iCurrentOcclusionResult: u32,

        0x28 sp3D: Ptr,

        0x2C bPermanent: bool,

        0x2D bValidDecal: bool,

        0x2E bForceFade: bool,

        0x30 pTextureSet: Ptr,

        0x34 pOrigin: Inline<NiPoint3>,

        0x40 pVector: Inline<NiPoint3>,

        0x4C pDecalCenter: Inline<NiPoint3>,

        0x58 pDecalNormal: Inline<NiPoint3>,


        0x64 pClippingPlanes: Inline<NiPlane>,

        0xC4 iDecalVertexCount: i32,

        0xC8 iDecalTriangleCount: i32,

        0xCC pTempVertexArray: Ptr,

        0xD0 pFinalVertexArray: Ptr,

        0xD4 pTempNormalArray: Ptr,

        0xD8 pFinalNormalArray: Ptr,

        0xDC pTempTexcoordArray: Ptr,

        0xE0 pFinalTexcoordArray: Ptr,

        0xE4 pTempColorArray: Ptr,

        0xE8 pFinalColorArray: Ptr,

        0xEC pTempIndexArray: Ptr,

        0xF0 pFinalIndexArray: Ptr,

        0xF4 pOldToNewIndexArray: Ptr,

        0xF8 pNewIndexMap: Inline<BSSimpleArray>,

        0x108 pParentNode: Ptr,

        0x10C spTargetNode: Ptr,

        0x114 fRotation: f32,

        0x118 fWidth: f32,

        0x11C fHeight: f32,

        0x120 fDepth: f32,

        0x124 cSubTexture: u8,

        0x125 bUseParallaxOcclusion: bool,

        0x128 fParallaxOcclusionScale: f32,

        0x12C ucParallaxOcclusionMaxPasses: u8,

        0x12D bUseAlphaTesting: bool,

        0x12E bUseAlphaBlending: bool,

        0x130 fSpecular: f32,

        0x134 fVertexColor: f32,

        0x138 fVertexColorGreen: f32,

        0x13C fVertexColorBlue: f32,

        0x140 bModelSpace: bool,

        0x141 bTwoSided: bool,
    }
}
layout! {


    pub struct MagicShaderHitEffect: 0x6c {

        0x1c pTarget: u32,

        0x20 fAge: u32,

        0x24 bFinished: u8,

        0x28 bWeaponEnchantment: u8,

        0x2c pWornObject: u32,

        0x30 pEffectData: u32,

        0x34 fAlphaTimer: u32,


        0x48 spParticleNode: u32,

        0x4c b3rdPerson: u8,

        0x60 fAddonAlpha: u32,

        0x64 fAddonScale: u32,

        0x68 spTexEffectData: u32,
    }
}
layout! {


    pub struct ValueModifierEffect: 0x4c {

        0x48 eWhichActorValue: u32,
    }
}

layout! {


    pub struct MagicModelHitEffect: 0x3c {

        0x1C pTarget: u32,

        0x20 fAge: u32,

        0x24 bFinished: u8,

        0x28 bOwnPath: u8,

        0x29 b3rdPerson: u8,

        0x2C pFilename: u32,

        0x30 spObject: u32,

        0x34 spTarget: u32,

        0x38 LoadedDataSubBuffer: u32,
    }
}
type Decal = BSTempEffectSimpleDecal;
pub mod info {
    pub const ORIGIN: u32 = 0x00;
    pub const VECTOR: u32 = 0x0c;
    pub const TARGET_NODE: u32 = 0x28;
    pub const TEXTURE_SET: u32 = 0x30;
    pub const WIDTH: u32 = 0x38;
    pub const HEIGHT: u32 = 0x3c;
    pub const DEPTH: u32 = 0x40;
    pub const ROTATION: u32 = 0x44;
    pub const CELL: u32 = 0x48;
    pub const PARALLAX_SCALE: u32 = 0x4c;
    pub const SPECULAR: u32 = 0x54;
    pub const ANGLE_DEGREES: u32 = 0x58;
    pub const VERTEX_COLOR: u32 = 0x60;
    pub const SUB_TEXTURE: u32 = 0x70;
    pub const PERMANENT: u32 = 0x71;
    pub const PARALLAX_OCCLUSION: u32 = 0x73;
    pub const ALPHA_TESTING: u32 = 0x74;
    pub const ALPHA_BLENDING: u32 = 0x75;
    pub const PARALLAX_MAX_PASSES: u32 = 0x76;
    pub const MODEL_SPACE: u32 = 0x77;
    pub const FORCE_FADE: u32 = 0x78;
    pub const TWO_SIDED: u32 = 0x79;
}
const ADDON_SCALE: u32 = 0x0101_3ea4;
const ADD_ON_OBJECTS: u32 = 0x50;
const ALPHA_LIMIT: u32 = 0x0106_d508;
const ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_TIMER: u32 = 0x0101_6410;

const BAD_T_MESSAGE: u32 = 0x0106_9f88;

const CLIP_ANGLE_FLOOR: u32 = 0x0103_1148;
const CLIP_ANGLE_LIMIT: u32 = 0x0119_c29c;
const CLIP_PARAMETER_TOLERANCE: u32 = 0x0106_9ff0;

const COLLECT: u32 = 0x0068_a8f0;
const COLOR4_CONSTRUCT: u32 = 0x0041_4430;
const COLOR_ELEMENT_CONSTRUCTOR: u32 = 0x004a_7800;
const CONTROLLER_MANAGER: u32 = 0x0065_3270;
const DEBRIS_LIST: u32 = 0x011d_6a74;
const DEBRIS_MODEL_LOADER: u32 = 0x011c_3b3c;
const DEBUG_BOX_LIFETIME: u32 = 0x0101_8f5c;
const DEBUG_BOX_NAME: u32 = 0x0101_e450;
const DEBUG_BOX_PATH: u32 = 0x0106_a00c;
const DEBUG_BOX_SHAPE_NAME: u32 = 0x0106_9ff8;
const DEBUG_DECAL_BOX: u32 = 0x011c_58e0;
const DEBUG_HOLDER_CONSTRUCT: u32 = 0x0045_8ef0;
const DEBUG_PLANE_TOLERANCE: u32 = 0x0101_7d00;
const DECAL_DEBUG_FLAGS: u32 = 0x011c_57f4;
const DECAL_LIMIT_MESSAGE: u32 = 0x0106_9f18;
const DECAL_LIST: u32 = 0x011d_6a30;
const DECAL_NODE_CONSTRUCT: u32 = 0x004e_e120;
const DECAL_NODE_RTTI: u32 = 0x011c_7d34;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DIAGNOSTICS_SETTING: u32 = 0x011c_5904;
const DIFFICULTY_ADJUST: u32 = 0x0088_08a0;

const EFFECT_SETTING_ASSOCIATED_FORM: u32 = 0x005f_5f80;
const EFFECT_SETTING_IS_EFFECT_LOADED: u32 = 0x0040_8a00;
const EFFECT_SETTING_IS_EFFECT_QUEUED: u32 = 0x0040_8a20;
const EMPTY_CONSTRUCTOR: u32 = 0x0068_15c0;
const FADE_SETTING: u32 = 0x011c_fbfc;
const FIRE_SHADER_84A51: u32 = 0x0008_4a51;
const FIRE_SHADER_852FE: u32 = 0x0008_52fe;
const FIRE_SOUND_NAME: u32 = 0x0107_b810;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_FROM: u32 = 0x0043_8170;
const FLOAT_NEARLY_EQUAL: u32 = 0x0040_eb10;
const FORMAT: u32 = 0x0040_6d00;
const FOUR_FLOAT: u32 = 0x0101_e570;
const FRAME_CLONE: u32 = 0xc4;
const FRAME_CLONING: u32 = 0x84;
const FRAME_FILL: u32 = 0x24;
const FRAME_FIRST_FLAG: u32 = 0x00;
const FRAME_MODEL: u32 = 0x80;
const FRAME_NAME: u32 = 0x20;
const FRAME_NODE: u32 = 0x08;
const FRAME_NODE_2: u32 = 0x0c;
const FRAME_PARTICLE: u32 = 0x28;
const FRAME_PATH_1: u32 = 0x100;
const FRAME_PATH_2: u32 = 0x210;
const FRAME_PATH_3: u32 = 0x320;
const FRAME_RADIUS: u32 = 0x04;
const FRAME_SECOND_FLAG: u32 = 0x01;
const FRAME_SIZE: u32 = 0x430;
const FRAME_SOUND: u32 = 0x10;
const FRAME_TEXTURE_A: u32 = 0x2c;
const FRAME_TEXTURE_B: u32 = 0x30;
const FRAME_WEIGHTED: u32 = 0x40;
const GEOMETRY_RTTI: u32 = 0x011f_4a20;
const GET_SEQUENCE: u32 = 0x0047_a520;
const HALF: u32 = 0x0101_1588;
const HEALTH: u32 = 0x10;
const HIT_EFFECT_IDLE: u32 = 0x0103_bdb8;

const LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00bb_4520;
const LISTED_DECAL_COUNT: u32 = 0x011d_6a20;
const LOOKUP_ARGUMENT: u32 = 0x011f_36ac;
const LOWER_ALPHA: u32 = 0x0106_682c;
const MAGIC_SHADER_HIT_EFFECT_VTABLE: u32 = 0x0107_b70c;
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const MATRIX: u32 = 0x004a_0c90;
const MATRIX_MAKE_Z_ROTATION: u32 = 0x004a_0c90;
const MATRIX_TRANSFORM_POINT: u32 = 0x004b_4500;
const MAX_DECAL_COUNT: u32 = 0x0119_c298;
const MAX_DECAL_SETTING: u32 = 0x011c_57fc;
const MEMBER_LIST_AT_4: u32 = 0x0071_7e50;
const MEMORY_ALLOCATE: u32 = 0x00aa_1070;
const MINIMUM_LIFETIME: u32 = 0x0101_ffa0;
const MINIMUM_LIFETIME_FLOAT: u32 = 0x0101_e2bc;
const MINUS_ONE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_PLAYER: u32 = 0x011d_ea3c;
const MODEL_THOUSAND: u32 = 0x0101_7b70;
const MODEL_TIMER: u32 = 0x011f_6394;
const MODEL_ZERO: u32 = 0x0101_2060;
const MODIFICATION_ONE: u32 = 0x0101_2070;
const MODIFICATION_PLAYER: u32 = 0x011d_ea3c;
const MODIFICATION_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const MODIFICATION_ZERO: u32 = 0x0101_2060;

const NODE_ARGUMENT: u32 = 0x011a_9448;
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;

const NO_DECAL_MESSAGE: u32 = 0x0106_9efc;
const NO_LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00b6_fc90;
const NO_NORMALS_MESSAGE: u32 = 0x0106_9f58;
const TARGET_LEVEL_CAP: u32 = 0x011d_1a14;
const ONE: u32 = 0x0101_2070;
const ORIGIN_X: u32 = 0x011c_3c08;
const PARTICLE_CACHE_OWNER: u32 = 0x011d_ea10;
const PARTICLE_MODEL_LOADER: u32 = 0x011c_3b3c;
const PARTICLE_NODE: u32 = 0x48;
const PARTICLE_NODE_NAME: u32 = 0x0107_b7f8;
const PARTICLE_PROCESS_LISTS: u32 = 0x011e_0e80;
const PARTICLE_PROPERTY_ARRAY: u32 = 0x38;
const PATH_BUFFER_SIZE: u32 = 0x104;
const PATH_FORMAT: u32 = 0x0101_dcc4;
const PI_FLOAT: u32 = 0x0102_b3c8;
const PLANE_CONSTRUCT: u32 = 0x00a6_9970;
const PLANE_ELEMENT_CONSTRUCTOR: u32 = 0x00a6_9940;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_GET_BIPED: u32 = 0x0095_0b00;
const POINT3_EQUALS: u32 = 0x0043_90c0;
const POINT3_SCALE: u32 = 0x0045_bb20;
const PRINT: u32 = 0x005b_5e40;
const PRINT_LINE: u32 = 0x005b_5e40;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const RADIATION: u32 = 0x36;
const BOUND_OBJECT_RTTI: u32 = 0x0118_3108;
const WEAPON_FORM_RTTI: u32 = 0x0118_3998;
const REFERENCE_RTTI: u32 = 0x0118_41cc;
const ACTOR_RTTI: u32 = 0x0118_46d4;
const ACTIVATOR_RTTI: u32 = 0x0118_6584;
const ACTIVE_EFFECT_RTTI: u32 = 0x011a_0d1c;
const ATTACHMENT_EFFECT_RTTI: u32 = 0x011a_10ac;
const RTTI_CAST_FOR_10000: u32 = 0x0118_3998;
const RTTI_CAST_FOR_20000: u32 = 0x0118_3a34;
const RTTI_CAST_FOR_40000_FIRST: u32 = 0x0118_3a1c;
const RTTI_CAST_FOR_40000_SECOND: u32 = 0x0118_3a00;
const RTTI_SOURCE_TYPE: u32 = 0x0118_3028;
const SCRAP_DEALLOCATE: u32 = 0x00aa_5610;
const SEND_EVENT: u32 = 0x0087_a8b0;
const CATEGORY_BASE: u32 = 0x011d_158c;
const FALLOFF_SECOND_FACTOR: u32 = 0x011d_164c;
const TARGET_LEVEL_MULTIPLIER: u32 = 0x011d_1704;
const FALLOFF_MULTIPLIER: u32 = 0x011d_1764;
const FALLOFF_FLOOR: u32 = 0x011d_1938;
const CATEGORY_FIRST_LIMIT: u32 = 0x011d_19c0;
const FALLOFF_FIRST_FACTOR: u32 = 0x011d_1b68;
const CATEGORY_FOURTH_LIMIT: u32 = 0x011d_1b80;
const CATEGORY_MULTIPLIER: u32 = 0x011d_1b98;
const CATEGORY_SECOND_LIMIT: u32 = 0x011d_1cc4;
const CATEGORY_THIRD_LIMIT: u32 = 0x011d_1d0c;
const SETTING_BYTE_GETTER: u32 = 0x0040_8d60;

const SHADER_VTABLE: u32 = 0x0107_b84c;
const SIGN: u32 = 0x8000_0000;
const SKELETON_TEXT: u32 = 0x0101_3458;
const SLOT_ACTOR_360: u32 = 0x360;
const SLOT_ACTOR_39C: u32 = 0x39c;
const SLOT_ACTOR_3B4: u32 = 0x3b4;
const SLOT_GET_ACTOR_VALUE: u32 = 0x60;
const SLOT_MODEL_PATH: u32 = 0x14;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
const SPECIAL_ANIMS_SEPARATOR_TEXT: u32 = 0x0101_3444;
const SPECIAL_ANIMS_TEXT: u32 = 0x0101_3448;
const START_PARTICLE_SHADER: u32 = 0x0050_77c0;
const START_TEXTURE_SHADER: u32 = 0x0050_7b40;
const STOP_TEXTURE_SHADER: u32 = 0x0050_7c90;

const STRING_CONSTRUCTOR: u32 = 0x0043_8170;
const TES: u32 = 0x011d_ea10;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURES: u32 = 0x0101_7f88;
const TEXTURE_EFFECT_DATA: u32 = 0x0050_7830;
const TEXT_FOOD: u32 = 0x0107_c708;
const TEXT_NO_ACTOR_VALUE: u32 = 0x0107_c718;
const TEXT_STIMPAK: u32 = 0x0107_c6f4;
const TEX_EFFECT_DATA: u32 = 0x68;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const TRANSFORM_MULTIPLY: u32 = 0x0062_c250;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const TWELVE_FLOAT: u32 = 0x0101_8f7c;
const TWO: u32 = 0x0101_1590;
const TWO_SIDED_PROPERTY_CONSTRUCT: u32 = 0x0049_ec80;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const UPDATE_STEP: u32 = 0x0107_b7f0;
const VALID_DECAL_COUNT: u32 = 0x011c_57ec;
const VTABLE: u32 = 0x0106_9ddc;
const VTABLE_DEBRIS: u32 = 0x0106_986c;
const WEIGHTED_RANDOM_PICK: u32 = 0x0082_2650;
const ZERO: u32 = 0x0101_2060;
const ZERO_POINT: u32 = 0x011f_426c;

#[allow(clippy::too_many_arguments)]
fn add_crossing_point(
    e: &mut Engine,
    plane: Ptr,
    inside: u32,
    outside: u32,
    tolerant: bool,
    inputs: (Ptr, Ptr),
    outputs: (Ptr, Ptr, Ptr),
    slot: u32,
) {
    let (vertices_in, normals_in) = inputs;
    let (indices_out, vertices_out, normals_out) = outputs;
    let mut frame = Frame::new(e, 0x100);
    let inside_point = frame.take(12);
    crate::dispatch::copy_words(e, vertices_in.addr() + 12 * inside, inside_point, 3);
    let outside_point = frame.take(12);
    crate::dispatch::copy_words(e, vertices_in.addr() + 12 * outside, outside_point, 3);
    let difference = frame.take(12);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(inside_point),
            crate::word_as(difference),
            crate::word_as(outside_point)
        )
    );
    let normal_holder = frame.take(12);
    let normal_source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, plane));
    crate::dispatch::copy_words(e, normal_source, normal_holder, 3);
    let along_inside = typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, normal_holder, inside_point)
    )
    .into_ret()
    .f64();
    let constant = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(plane))
    );
    let numerator = -constant + along_inside;
    let along_difference = typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, normal_holder, difference)
    )
    .into_ret()
    .f64();
    let mut t = crate::native::to_float(numerator / along_difference);
    if tolerant {
        let tolerance: f64 = e.global(CLIP_PARAMETER_TOLERANCE);
        let one: f64 = e.global(ONE);
        if t as f64 > one && t as f64 <= tolerance {
            t = 1.0;
        }
    }
    let zero: f64 = e.global(ZERO);
    let one: f64 = e.global(ONE);
    if (t as f64) < zero {
        e.call(PRINT_LINE, &args![BAD_T_MESSAGE, t as f64]);
        t = 0.0;
    } else if t as f64 > one {
        e.call(PRINT_LINE, &args![BAD_T_MESSAGE, t as f64]);
        t = 1.0;
    }
    e.mem.set_u32(indices_out.addr() + 4 * slot, 0xffff_ffff);

    let outside_scaled = frame.take(12);
    let first = e
        .call(POINT3_SCALE, &args![outside_point, outside_scaled, t])
        .u32();
    let remainder = crate::native::to_float(1.0f64 - t as f64);
    let inside_scaled = frame.take(12);
    let second = e
        .call(POINT3_SCALE, &args![inside_point, inside_scaled, remainder])
        .u32();
    let position = frame.take(12);
    let sum = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(second),
            crate::word_as(position),
            crate::word_as(first)
        )
    )
    .addr();
    crate::dispatch::copy_words(e, sum, vertices_out.addr() + 12 * slot, 3);

    let inside_normal = frame.take(12);
    crate::dispatch::copy_words(e, normals_in.addr() + 12 * inside, inside_normal, 3);
    let outside_normal = frame.take(12);
    crate::dispatch::copy_words(e, normals_in.addr() + 12 * outside, outside_normal, 3);
    let inside_weighted = frame.take(12);
    let first = e
        .call(POINT3_SCALE, &args![inside_normal, inside_weighted, t])
        .u32();
    let remainder = crate::native::to_float(1.0f64 - t as f64);
    let outside_weighted = frame.take(12);
    let second = e
        .call(
            POINT3_SCALE,
            &args![outside_normal, outside_weighted, remainder],
        )
        .u32();
    let normal = frame.take(12);
    let sum = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(second),
            crate::word_as(normal),
            crate::word_as(first)
        )
    )
    .addr();
    crate::dispatch::copy_words(e, sum, normals_out.addr() + 12 * slot, 3);
    frame.release(e);
}

fn add_model_references(e: &mut Engine, pointer: u32, count: i32) {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
        let model = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b410,
            crate::cell_refs::reference_updates::model_mod_manual_ref_count(
                e,
                crate::word_as(model),
                crate::word_as(count)
            )
        );
    }
}

fn alchemy_stats(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    lost: u32,
    amount_of: fn(&mut Engine, Ptr<ActiveEffect>) -> u32,
) {
    let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    let is_alchemy = e.vcall(item, 0x18, &[]).u32() == 7;
    let alchemy = if is_alchemy {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(item),
                0u32,
                crate::word_as(TYPE_MAGIC_ITEM),
                crate::word_as(TYPE_ALCHEMY_ITEM),
                0u32
            )
        )
    } else {
        0
    };
    for (flag, stat) in [(2u32, 0x12u32), (4, 0x10)] {
        if alchemy != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_29d0,
                crate::forms::unplaced_a_001::alchemy_item_has_flag(e, Ptr::new(alchemy), flag)
            ) != 0
        {
            let amount = amount_of(e, this);
            let value = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(amount), crate::word_as(lost)); registers amount, lost).f64();
            let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .u32();
            engine_core::typed_call!(crate::forms::FAMILY, 0x004d5e10, crate::forms::record_values::misc_stat_manager_mod_val(e, crate::word_as(stat), crate::word_as(whole)); registers stat, whole);
        }
    }
}

fn associated_item_missing(e: &mut Engine, setting: u32) -> bool {
    setting != 0
        && engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_64b0,
            crate::magic::effect_item_list::archetype_flagged(e, crate::word_as(setting))
        )
        && !engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_8880,
            crate::magic::effect_setting::is_associated_item_loaded(e, crate::word_as(setting))
        )
}

fn caster_actor(e: &mut Engine, this: Ptr<ActiveEffect>) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        return 0;
    }
    let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5410,
        crate::magic::magic_caster::magic_caster_get_caster_as_actor(e, crate::word_as(caster))
    )
    .addr()
}

fn construct_empty(e: &mut Engine, object: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, object));
}

fn create_texture_image(e: &mut Engine, buffer: u32, name: u32, texture: u32) {
    e.call(
        FORMAT,
        &args![buffer, 0x104u32, PATH_FORMAT, TEXTURES, name],
    );
    let tes = e.mem.u32(TES);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(buffer), crate::word_as(texture), 0u8, 0u8); words tes, buffer, texture, 0u32, 0u32);
}

fn debris_node(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x18)
    )
}

fn cast_object(e: &mut Engine, form: u32, target: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(RTTI_SOURCE_TYPE),
            crate::word_as(target),
            0u32
        )
    )
}

fn effect_list(this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(0xc)
    }
}

fn effect_model_missing(e: &mut Engine, setting: u32) -> bool {
    setting != 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(
                e,
                crate::word_as(setting.wrapping_add(0x18))
            )
        ) != 0
        && !e
            .call(EFFECT_SETTING_IS_EFFECT_LOADED, &args![setting])
            .bool()
}

fn find_model(e: &mut Engine, path: u32, pointer: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_72a0, crate::cell_refs::model_requests::model_loader_find_model(e, crate::word_as(loader), crate::word_as(path), crate::word_as(pointer)); registers loader, path, pointer);
}

fn finish_associated_form(e: &mut Engine, setting: u32, associated: u32, count: i32) {
    if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0001_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_10000);
        if form != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(
                    e,
                    crate::word_as(form.wrapping_add(0x3c))
                )
            ) != 0
        {
            e.with_stack(4, |e, pointer| {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(pointer),
                        engine_core::Ptr::new(0)
                    )
                );
                let model = form.wrapping_add(0x3c);
                let path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
                find_model(e, path, pointer.addr());
                add_model_references(e, pointer.addr(), count);
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c110,
                    crate::magic::operations::invoke_2(e, crate::word_as(pointer))
                );
            });
        }
    } else if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0002_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_20000);
        if form != 0 {
            e.with_stack(4, |e, pointer| {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(pointer),
                        engine_core::Ptr::new(0)
                    )
                );
                let biped = form.wrapping_add(0x70);
                let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_11e0,
                    crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                        e,
                        crate::word_as(biped),
                        crate::word_as(0u32)
                    )
                ))
                .u32();
                find_model(e, first, pointer.addr());
                add_model_references(e, pointer.addr(), count);
                let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_11e0,
                    crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                        e,
                        crate::word_as(biped),
                        crate::word_as(1u32)
                    )
                ))
                .u32();
                find_model(e, second, pointer.addr());
                add_model_references(e, pointer.addr(), count);
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c110,
                    crate::magic::operations::invoke_2(e, crate::word_as(pointer))
                );
            });
        }
    } else if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0004_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_40000_FIRST);
        if form != 0 {
            let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_af90,
                crate::forms::actor_inventory::tesnpc_build_default_model_list(
                    e,
                    crate::word_as(form),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            ; words form, 1u32, 1u32))
            .u32();
            let mut node = list;
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let path = e.mem.u32(slot);
                e.with_stack(4, |e, pointer| {
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(pointer),
                            engine_core::Ptr::new(0)
                        )
                    );
                    find_model(e, path, pointer.addr());
                    add_model_references(e, pointer.addr(), count);
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_c110,
                        crate::magic::operations::invoke_2(e, crate::word_as(pointer))
                    );
                });
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            if list != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
                );
            }
        }
        let form = cast_object(e, associated, RTTI_CAST_FOR_40000_SECOND);
        if form != 0 {
            finish_model_with_animations(e, form, count);
        }
    }
}

fn finish_model_with_animations(e: &mut Engine, form: u32, count: i32) {
    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                engine_core::Ptr::new(0)
            )
        );
        let model_field = form.wrapping_add(0xdc);
        let path = e.vcall(model_field, SLOT_MODEL_PATH, &args![]).u32();
        find_model(e, path, pointer.addr());
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
            let mut i = 0i32;
            while i < count {
                let model = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0092_c870,
                    crate::cell_refs::queue::add_ref(e, crate::word_as(model))
                );
                i += 1;
            }
            let model = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            let model_path = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model));
            let names = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(
                    e,
                    crate::word_as(form.wrapping_add(0x114))
                )
            );
            e.with_stack(PATH_BUFFER_SIZE, |e, buffer| {
                let buffer = buffer.addr();
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(PATH_BUFFER_SIZE),
                        crate::word_as(model_path)
                    )
                );
                let mut folder_end = e
                    .call(
                        0x0040_ab30,
                        &engine_core::args![Ptr::<()>::new(buffer), 0x5cu32],
                    )
                    .u32();
                let mut node = names;
                while folder_end != 0 && node != 0 {
                    e.mem.set_u8(folder_end.wrapping_add(1), 0);
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let name = e.mem.u32(slot);
                    if name != 0 {
                        engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d50,
                            crate::crt::game_wrappers::strcat_s(
                                e,
                                crate::word_as(buffer),
                                crate::word_as(PATH_BUFFER_SIZE),
                                crate::word_as(name)
                            )
                        );
                        reference_model(e, buffer, count);
                    }
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                }
                let last_slash = (engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6e30,
                    crate::crt::unplaced_b_g5::strrchr(
                        e,
                        crate::word_as(model_path),
                        crate::word_as(0x5cu32)
                    )
                ))
                .addr();
                if last_slash != 0
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_7ec0,
                        crate::crt::string::strnicmp(
                            e,
                            crate::word_as(last_slash.wrapping_add(1)),
                            crate::word_as(SKELETON_TEXT),
                            8u32
                        )
                    ))
                    .u32()
                        == 0
                {
                    let loader = e.global::<u32>(MODEL_LOADER);
                    let files = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_7330,
                        crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                            e,
                            crate::word_as(loader),
                            crate::word_as(model_path),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    ; words loader, model_path, 0u32, 0u32, 0u32))
                    .u32();
                    let mut node = files;
                    while node != 0 {
                        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        let file = e.mem.u32(slot);
                        if file != 0 {
                            let mut i = 0i32;
                            while i < count {
                                load_animation_file(e, file);
                                i += 1;
                            }
                        }
                        engine_core::typed_call!(
                            crate::draw_f::FAMILY,
                            0x0040_1030,
                            crate::draw_f::memory::operator_delete(e, crate::word_as(file))
                        );
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    }
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0047_0470,
                        crate::scene::containers::list_clear(e, crate::word_as(files))
                    );
                    if files != 0 {
                        engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x0047_02f0,
                            crate::scene::containers::list_delete(e, crate::word_as(files), 1u32)
                        );
                    }
                }
                let animation = form.wrapping_add(0xc4);
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_fd90,
                    crate::forms::methods::tes_animation_has_kf_files(e, crate::word_as(animation))
                ) {
                    e.mem.set_u8(folder_end.wrapping_add(1), 0);
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(PATH_BUFFER_SIZE),
                            crate::word_as(SPECIAL_ANIMS_TEXT)
                        )
                    );
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(PATH_BUFFER_SIZE),
                            crate::word_as(SPECIAL_ANIMS_SEPARATOR_TEXT)
                        )
                    );
                    folder_end = e
                        .call(
                            0x0040_ab30,
                            &engine_core::args![Ptr::<()>::new(buffer), 0x5cu32],
                        )
                        .u32();
                    let mut node = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(animation))
                    );
                    while node != 0 {
                        e.mem.set_u8(folder_end.wrapping_add(1), 0);
                        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        let name = e.mem.u32(slot);
                        if name != 0 {
                            engine_core::typed_call!(
                                crate::crt::FAMILY,
                                0x0040_6d50,
                                crate::crt::game_wrappers::strcat_s(
                                    e,
                                    crate::word_as(buffer),
                                    crate::word_as(PATH_BUFFER_SIZE),
                                    crate::word_as(name)
                                )
                            );
                            let mut i = 0i32;
                            while i < count {
                                load_animation_file(e, buffer);
                                i += 1;
                            }
                        }
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    }
                }
            });
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_c110,
            crate::magic::operations::invoke_2(e, crate::word_as(pointer))
        );
    });
}

fn hit_effect_sequence(e: &mut Engine, manager: u32) -> u32 {
    e.with_stack(4, |e, string| {
        let name = e
            .call(STRING_CONSTRUCTOR, &args![string, HIT_EFFECT_IDLE])
            .u32();
        let sequence = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(name)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
        );
        sequence
    })
}

fn kill_when_spent(e: &mut Engine, this: Ptr<ActiveEffect>, target: u32, limit: u32) {
    let health = e
        .vcall(target.wrapping_add(0xa4), 0xc, &args![HEALTH])
        .f64();
    if health <= e.global::<f64>(limit) {
        let killer = caster_actor(e, this);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0089_d900,
            crate::ai::actor_p3::actor_kill(
                e,
                crate::word_as(target),
                crate::word_as(killer),
                crate::word_as(0.0f32.to_bits())
            )
        );
    }
}

fn load_animation_file(e: &mut Engine, path: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_71c0, crate::cell_refs::model_requests::model_loader_load_kf(e, crate::word_as(loader), crate::word_as(path)); registers loader, path);
}

fn load_model(e: &mut Engine, loader: u32, name: u32) {
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7080, crate::cell_refs::model_requests::model_loader_load_file(e, crate::word_as(loader), crate::word_as(name), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); registers loader, name, 0u32, 1u32, 0u32, 0u32, 0u32);
}

fn load_model_file(e: &mut Engine, path: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7080, crate::cell_refs::model_requests::model_loader_load_file(e, crate::word_as(loader), crate::word_as(path), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); registers loader, path, 0u32, 1u32, 0u32, 0u32, 0u32);
}

fn load_model_with_path(e: &mut Engine, model: u32) {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) != 0
    {
        let path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
        load_model_file(e, path);
    }
}

fn magnitude_bits(e: &Engine, this: Ptr<ActiveEffect>) -> u32 {
    e.get(this, ActiveEffect::fMagnitude).to_bits()
}

fn new_object(e: &mut Engine, size: u32, constructor: u32, extra: &[u32]) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    );
    if memory == 0 {
        return 0;
    }
    if constructor == NO_LIGHTING_PROPERTY_CONSTRUCT {
        return engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_fc90,
            crate::shader::unlit::construct(e, engine_core::ptr::Ptr::new(memory))
        )
        .addr();
    }
    let mut words = vec![memory];
    words.extend_from_slice(extra);
    e.call(constructor, &words).u32()
}

fn next_walked(e: &mut Engine, node: u32) -> u32 {
    let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    if next != 0 {
        next.wrapping_sub(4)
    } else {
        0
    }
}

fn ni_pointer_assign(e: &mut Engine, slot: u32, value: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(value))
    );
}

pub(crate) fn ni_pointer_get(e: &mut Engine, slot: u32) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
        .into_ret()
        .ptr()
}

fn node_setting(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    let item = e.mem.u32(slot);
    if item == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(item))
        )
    }
}

fn player_health_lost(e: &mut Engine) -> u32 {
    let owner = e.global::<u32>(MODIFICATION_PLAYER).wrapping_add(0xa4);
    let permanent = e.vcall(owner, 0x20, &args![HEALTH]).f64();
    let owner = e.global::<u32>(MODIFICATION_PLAYER).wrapping_add(0xa4);
    let current = e.vcall(owner, 0xc, &args![HEALTH]).f64();
    x87_store32(x87_sub(permanent, current))
}

fn preload_associated_form(e: &mut Engine, setting: u32, associated: u32) {
    if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0001_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_10000);
        if form != 0 {
            load_model_with_path(e, form.wrapping_add(0x3c));
        }
    } else if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0002_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_20000);
        if form != 0 {
            let biped = form.wrapping_add(0x70);
            let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_11e0,
                crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                    e,
                    crate::word_as(biped),
                    crate::word_as(0u32)
                )
            ))
            .u32();
            load_model_file(e, first);
            let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_11e0,
                crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                    e,
                    crate::word_as(biped),
                    crate::word_as(1u32)
                )
            ))
            .u32();
            load_model_file(e, second);
        }
    } else if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0004_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_40000_FIRST);
        if form != 0 {
            let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_af90,
                crate::forms::actor_inventory::tesnpc_build_default_model_list(
                    e,
                    crate::word_as(form),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            ; words form, 1u32, 1u32))
            .u32();
            let mut node = list;
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let path = e.mem.u32(slot);
                load_model_file(e, path);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            if list != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
                );
            }
        }
        let form = cast_object(e, associated, RTTI_CAST_FOR_40000_SECOND);
        if form != 0 {
            preload_model_with_animations(e, form);
        }
    }
}

fn preload_model_with_animations(e: &mut Engine, form: u32) {
    let model = form.wrapping_add(0xdc);
    let path_buffer = e.mem.alloc(PATH_BUFFER_SIZE);
    let first_path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
    load_model_file(e, first_path);
    let model_path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(form.wrapping_add(0x114)))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path_buffer),
            crate::word_as(PATH_BUFFER_SIZE),
            crate::word_as(model_path)
        )
    );
    let mut folder_end = e
        .call(
            0x0040_ab30,
            &engine_core::args![Ptr::<()>::new(path_buffer), 0x5cu32],
        )
        .u32();
    let mut node = list;
    while folder_end != 0 && node != 0 {
        e.mem.set_u8(folder_end.wrapping_add(1), 0);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let name = e.mem.u32(slot);
        if name != 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path_buffer),
                    crate::word_as(PATH_BUFFER_SIZE),
                    crate::word_as(name)
                )
            );
            load_model_file(e, path_buffer);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let last_slash = (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(model_path), crate::word_as(0x5cu32))
    ))
    .addr();
    if last_slash != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ec0,
            crate::crt::string::strnicmp(
                e,
                crate::word_as(last_slash.wrapping_add(1)),
                crate::word_as(SKELETON_TEXT),
                8u32
            )
        ))
        .u32()
            == 0
    {
        let loader = e.global::<u32>(MODEL_LOADER);
        let files = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7330,
            crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                e,
                crate::word_as(loader),
                crate::word_as(model_path),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words loader, model_path, 0u32, 0u32, 0u32))
        .u32();
        let mut node = files;
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let file = e.mem.u32(slot);
            if file != 0 {
                load_animation_file(e, file);
            }
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(file))
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(files))
        );
        if files != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(files), 1u32)
            );
        }
    }
    let animation = form.wrapping_add(0xc4);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fd90,
        crate::forms::methods::tes_animation_has_kf_files(e, crate::word_as(animation))
    ) {
        e.mem.set_u8(folder_end.wrapping_add(1), 0);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path_buffer),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(SPECIAL_ANIMS_TEXT)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path_buffer),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(SPECIAL_ANIMS_SEPARATOR_TEXT)
            )
        );
        folder_end = e
            .call(
                0x0040_ab30,
                &engine_core::args![Ptr::<()>::new(path_buffer), 0x5cu32],
            )
            .u32();
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(animation))
        );
        while node != 0 {
            e.mem.set_u8(folder_end.wrapping_add(1), 0);
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let name = e.mem.u32(slot);
            if name != 0 {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path_buffer),
                        crate::word_as(PATH_BUFFER_SIZE),
                        crate::word_as(name)
                    )
                );
                load_animation_file(e, path_buffer);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    e.mem.free(path_buffer);
}

fn radiation_step(e: &mut Engine, this: Ptr<ActiveEffect>, target: u32, slot: u32) {
    if which(e, this) != RADIATION || !setting_flag(e, this, 4) {
        return;
    }
    if target != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        let amount = x87_store32(engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5460, crate::animation::transform::scale_of(e, crate::word_as(this)); registers this).f64());
        e.vcall(process, slot, &args![amount]);
    }
    if target == e.global::<u32>(MODIFICATION_PLAYER) {
        let player = e.global::<u32>(MODIFICATION_PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_8730,
            crate::ai::actor_steps::radiation_step(e, crate::word_as(player))
        );
    }
}

fn reference_model(e: &mut Engine, path: u32, count: i32) {
    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                engine_core::Ptr::new(0)
            )
        );
        find_model(e, path, pointer.addr());
        add_model_references(e, pointer.addr(), count);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_c110,
            crate::magic::operations::invoke_2(e, crate::word_as(pointer))
        );
    });
}

fn release_animation_file(e: &mut Engine, path: u32, unload: u8) {
    let loader = e.global::<u32>(MODEL_LOADER);
    let arg0 = u32::from(unload);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5370, crate::cell_refs::model_requests::release_keyframe(e, crate::word_as(loader), crate::word_as(path), crate::word_as(arg0)); registers loader, path, arg0);
}

fn release_model_file(e: &mut Engine, path: u32, unload: u8) {
    let loader = e.global::<u32>(MODEL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_5300,
        crate::cell_refs::reference_updates::model_loader_release_model(
            e,
            crate::word_as(loader),
            crate::word_as(path),
            crate::word_as(u32::from(unload)),
            crate::word_as(1u32)
        )
    ; words loader, path, u32::from(unload), 1u32);
}

fn remove_texture_image(e: &mut Engine, buffer: u32, name: u32) {
    e.call(
        FORMAT,
        &args![buffer, 0x104u32, PATH_FORMAT, TEXTURES, name],
    );
    let tes = e.mem.u32(TES);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_6800,
        crate::cell_refs::tes::tes_remove_texture_image(
            e,
            crate::word_as(tes),
            crate::word_as(buffer),
            0u32
        )
    );
}

fn set_magnitude_bits(e: &mut Engine, this: Ptr<ActiveEffect>, bits: u32) {
    e.set(this, ActiveEffect::fMagnitude, f32::from_bits(bits));
}

fn setting_address(e: &mut Engine, formula_setting: u32) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(formula_setting))
    )
}

fn setting_flag(e: &mut Engine, this: Ptr<ActiveEffect>, flag: u32) -> bool {
    let effect = e.get(this, ActiveEffect::pEffect);
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(flag)
        )
    )
}

fn stop_texture_shader(e: &mut Engine, this: Ptr<MagicShaderHitEffect>, target: u32) {
    let data = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(TEX_EFFECT_DATA))
    );
    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7c90,
        crate::forms::effect_shader::stop_texture_shader(
            e,
            crate::word_as(shader),
            crate::word_as(target),
            crate::word_as(data)
        )
    );
}

fn store_plane(e: &mut Engine, scratch: u32, destination: u32, normal: [f32; 3], constant: f32) {
    let point = scratch;
    let plane = scratch + 0x10;
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, point, normal[0], normal[1], normal[2])
    );
    let result = e
        .call(PLANE_CONSTRUCT, &args![plane, point, constant])
        .u32();
    crate::dispatch::copy_words(e, result, destination, 4);
}

fn target_actor(e: &mut Engine, this: Ptr<ActiveEffect>) -> u32 {
    if crate::forms::unplaced_a_005::read_word_24(e, this) == 0 {
        return 0;
    }
    let target = crate::forms::unplaced_a_005::read_word_24(e, this);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2b40,
        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
    )
}

fn unload_associated_form(e: &mut Engine, setting: u32, associated: u32, unload: u8) {
    if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0001_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_10000);
        if form != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(
                    e,
                    crate::word_as(form.wrapping_add(0x3c))
                )
            ) != 0
        {
            let path = e
                .vcall(form.wrapping_add(0x3c), SLOT_MODEL_PATH, &args![])
                .u32();
            release_model_file(e, path, unload);
        }
    } else if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0002_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_20000);
        if form != 0 {
            let biped = form.wrapping_add(0x70);
            let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_11e0,
                crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                    e,
                    crate::word_as(biped),
                    crate::word_as(0u32)
                )
            ))
            .u32();
            release_model_file(e, first, unload);
            let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_11e0,
                crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                    e,
                    crate::word_as(biped),
                    crate::word_as(1u32)
                )
            ))
            .u32();
            release_model_file(e, second, unload);
        }
    } else if associated != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(setting),
                0x0004_0000u32
            )
        )
    {
        let form = cast_object(e, associated, RTTI_CAST_FOR_40000_FIRST);
        if form != 0 {
            let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_af90,
                crate::forms::actor_inventory::tesnpc_build_default_model_list(
                    e,
                    crate::word_as(form),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            ; words form, 1u32, 1u32))
            .u32();
            let mut node = list;
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let path = e.mem.u32(slot);
                release_model_file(e, path, unload);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            if list != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
                );
            }
        }
        let form = cast_object(e, associated, RTTI_CAST_FOR_40000_SECOND);
        if form != 0 {
            unload_model_with_animations(e, form, unload);
        }
    }
}

fn unload_model_with_animations(e: &mut Engine, form: u32, unload: u8) {
    let model = form.wrapping_add(0xdc);
    e.with_stack(PATH_BUFFER_SIZE, |e, buffer| {
        let path_buffer = buffer.addr();
        let first_path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
        release_model_file(e, first_path, unload);
        let model_path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(form.wrapping_add(0x114)))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path_buffer),
                crate::word_as(PATH_BUFFER_SIZE),
                crate::word_as(model_path)
            )
        );
        let mut folder_end = e
            .call(0x0040_ab30, &engine_core::args![buffer, 0x5cu32])
            .u32();
        let mut node = list;
        while folder_end != 0 && node != 0 {
            e.mem.set_u8(folder_end.wrapping_add(1), 0);
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let name = e.mem.u32(slot);
            if name != 0 {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path_buffer),
                        crate::word_as(PATH_BUFFER_SIZE),
                        crate::word_as(name)
                    )
                );
                release_model_file(e, path_buffer, unload);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let last_slash = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(
                e,
                crate::word_as(model_path),
                crate::word_as(0x5cu32)
            )
        ))
        .addr();
        if last_slash != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7ec0,
                crate::crt::string::strnicmp(
                    e,
                    crate::word_as(last_slash.wrapping_add(1)),
                    crate::word_as(SKELETON_TEXT),
                    8u32
                )
            ))
            .u32()
                == 0
        {
            let loader = e.global::<u32>(MODEL_LOADER);
            let files = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_7330,
                crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                    e,
                    crate::word_as(loader),
                    crate::word_as(model_path),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ; words loader, model_path, 0u32, 0u32, 0u32))
            .u32();
            let mut node = files;
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let file = e.mem.u32(slot);
                if file != 0 {
                    release_animation_file(e, file, unload);
                }
                engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(file))
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(files))
            );
            if files != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(files), 1u32)
                );
            }
        }
        let animation = form.wrapping_add(0xc4);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_fd90,
            crate::forms::methods::tes_animation_has_kf_files(e, crate::word_as(animation))
        ) {
            e.mem.set_u8(folder_end.wrapping_add(1), 0);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path_buffer),
                    crate::word_as(PATH_BUFFER_SIZE),
                    crate::word_as(SPECIAL_ANIMS_TEXT)
                )
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path_buffer),
                    crate::word_as(PATH_BUFFER_SIZE),
                    crate::word_as(SPECIAL_ANIMS_SEPARATOR_TEXT)
                )
            );
            folder_end = e
                .call(0x0040_ab30, &engine_core::args![buffer, 0x5cu32])
                .u32();
            let mut node = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(animation))
            );
            while node != 0 {
                e.mem.set_u8(folder_end.wrapping_add(1), 0);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let name = e.mem.u32(slot);
                if name != 0 {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(path_buffer),
                            crate::word_as(PATH_BUFFER_SIZE),
                            crate::word_as(name)
                        )
                    );
                    release_animation_file(e, path_buffer, unload);
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    });
}

fn walk_addon_models(e: &mut Engine, shader: u32, mut model: impl FnMut(&mut Engine, u32, u32)) {
    if shader == 0
        || engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_29b0,
            crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(shader))
        )
        .addr()
            == 0
    {
        return;
    }
    let source = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_29b0,
        crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(shader))
    )
    .addr();
    let mut node = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(source))
    );
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let name = e.mem.u32(e.mem.u32(entry).wrapping_add(4));
        let loader = e.mem.u32(MODEL_LOADER);
        model(e, loader, name);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

fn which(e: &Engine, this: Ptr<ActiveEffect>) -> u32 {
    e.get(
        this.cast::<ValueModifierEffect>(),
        ValueModifierEffect::eWhichActorValue,
    )
}

// Typed from 0040a300
pub fn magic_item_get_av_effect(e: &mut Engine, this: Ptr, minimum_level: i32) -> u32 {
    let mut best = 0u32;
    let mut walked = effect_list(this);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        return 0;
    }
    let mut best_cost: i32 = -1;
    let mut best_level = minimum_level;
    while walked != 0 {
        let node = walked.wrapping_add(4);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        let cost = engine_core::typed_call!(crate::magic::FAMILY, 0x00403f80, crate::magic::effect_processing::effect_item_get_cost(e, crate::word_as(item), crate::word_as(0u32)); registers item, 0u32).f64();
        let cost = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, cost)
        ))
        .i32();
        let level = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item))
            .into_ret()
            .i32();
        if !engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_5e40,
            crate::magic::effect_item_list::item_setting_flagged(e, crate::word_as(item))
        ) && (level > best_level || (level == best_level && cost > best_cost))
        {
            best = item;
            best_cost = cost;
            best_level = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item))
                .into_ret()
                .i32();
        }
        walked = next_walked(e, node);
    }
    if best == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(best))
        )
    }
}

// Typed from 0040a420
pub fn magic_item_preload(e: &mut Engine, this: Ptr, force: u8) {
    let effect = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_a300,
        crate::magic::effect_updates::magic_item_get_av_effect(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let (ready, loaded) = if force != 0
        || engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_b470,
            crate::magic::effect_updates::magic_item_is_loaded(e, crate::word_as(this))
        ) {
        (true, true)
    } else if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_b6b0,
        crate::magic::effect_updates::magic_item_is_loading(e, crate::word_as(this))
    ) {
        (true, false)
    } else {
        (false, false)
    };
    if !ready {
        let loader = e.global::<u32>(MODEL_LOADER);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4f10, crate::cell_refs::model_requests::queue_paired_task(e, crate::word_as(loader), crate::word_as(this), crate::word_as(effect), crate::word_as(0u32)); registers loader, this, effect, 0u32);
        return;
    }
    if effect != 0 {
        if loaded {
            load_model_with_path(e, effect.wrapping_add(0x18));
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_88c0,
            crate::magic::effect_setting::add_effect_load(e, crate::word_as(effect))
        );
    }
    let mut walked = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(0xc)
    };
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        return;
    }
    while walked != 0 {
        let node = walked.wrapping_add(4);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect_item = e.mem.u32(slot);
        let setting = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(effect_item))
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_64b0,
            crate::magic::effect_item_list::archetype_flagged(e, crate::word_as(setting))
        ) {
            if loaded {
                let associated = e
                    .call(EFFECT_SETTING_ASSOCIATED_FORM, &args![setting])
                    .u32();
                preload_associated_form(e, setting, associated);
            }
            if !engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_8880,
                crate::magic::effect_setting::is_associated_item_loaded(e, crate::word_as(setting))
            ) && !engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_88a0,
                crate::magic::effect_setting::is_associated_item_queued(e, crate::word_as(setting))
            ) && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_3e60,
                crate::dispatch::forward::effectitem_forward(
                    e,
                    crate::word_as(setting),
                    0x0004_0000u32
                )
            ) {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_ab50,
                    crate::magic::lifecycle::magicitem_initialize_globals_preloaded_count(e)
                );
            }
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_86e0,
                crate::magic::effect_setting::add_associated_item_load(e, crate::word_as(setting))
            );
        }
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        walked = if next != 0 { next.wrapping_sub(4) } else { 0 };
    }
}

// Typed from 0040ab70
pub fn magic_item_finished_loading(e: &mut Engine, this: Ptr) {
    let effect = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_a300,
        crate::magic::effect_updates::magic_item_get_av_effect(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    if !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_b6b0,
        crate::magic::effect_updates::magic_item_is_loading(e, crate::word_as(this))
    ) {
        typed_call!(crate::magic::FAMILY, 0x0040_a420, crate::magic::effect_updates::magic_item_preload(e, this, 1); inline);
        typed_call!(crate::magic::FAMILY, 0x0040_b800, crate::magic::effect_updates::magic_item_unload(e, this, 1); inline);
        return;
    }
    if effect != 0 {
        let count = if e
            .call(EFFECT_SETTING_IS_EFFECT_QUEUED, &args![effect])
            .bool()
        {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_89c0,
                crate::magic::effect_setting::settle_effect_count(e, crate::word_as(effect))
            )
        } else {
            0
        };
        let model = effect.wrapping_add(0x18);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(model))
        ) != 0
        {
            e.with_stack(4, |e, pointer| {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(pointer),
                        engine_core::Ptr::new(0)
                    )
                );
                let path = e.vcall(model, SLOT_MODEL_PATH, &args![]).u32();
                find_model(e, path, pointer.addr());
                add_model_references(e, pointer.addr(), count);
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c110,
                    crate::magic::operations::invoke_2(e, crate::word_as(pointer))
                );
            });
        }
    }
    let mut walked = effect_list(this);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        return;
    }
    while walked != 0 {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, walked.wrapping_add(4))
        );
        let effect_item = e.mem.u32(slot);
        let setting = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(effect_item))
        );
        let associated = e
            .call(EFFECT_SETTING_ASSOCIATED_FORM, &args![setting])
            .u32();
        let count = if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_88a0,
            crate::magic::effect_setting::is_associated_item_queued(e, crate::word_as(setting))
        ) {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_87e0,
                crate::magic::effect_setting::settle_associated_item_count(
                    e,
                    crate::word_as(setting)
                )
            )
        } else {
            0
        };
        if count != 0 {
            finish_associated_form(e, setting, associated, count);
        }
        walked = next_walked(e, walked.wrapping_add(4));
    }
}

// Typed from 0040b470
pub fn magic_item_is_loaded(e: &mut Engine, this: Ptr) -> bool {
    let effect = typed_call!(crate::magic::FAMILY, 0x0040_a300, crate::magic::effect_updates::magic_item_get_av_effect(e, this, 0); inline);
    if effect_model_missing(e, effect) {
        return false;
    }
    let mut walked = effect_list(this);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        return true;
    }
    while walked != 0 {
        let node = walked.wrapping_add(4);
        let setting = node_setting(e, node);
        if associated_item_missing(e, setting) {
            return false;
        }
        walked = next_walked(e, node);
    }
    true
}

// Typed from 0040b580
pub fn magic_item_is_loading_or_loaded(e: &mut Engine, this: Ptr) -> bool {
    let effect = typed_call!(crate::magic::FAMILY, 0x0040_a300, crate::magic::effect_updates::magic_item_get_av_effect(e, this, 0); inline);
    if effect_model_missing(e, effect)
        && !e
            .call(EFFECT_SETTING_IS_EFFECT_QUEUED, &args![effect])
            .bool()
    {
        return false;
    }
    let mut walked = effect_list(this);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        return true;
    }
    while walked != 0 {
        let node = walked.wrapping_add(4);
        let setting = node_setting(e, node);
        if associated_item_missing(e, setting)
            && !engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_88a0,
                crate::magic::effect_setting::is_associated_item_queued(e, crate::word_as(setting))
            )
        {
            return false;
        }
        walked = next_walked(e, node);
    }
    true
}

// Typed from 0040b6b0
pub fn magic_item_is_loading(e: &mut Engine, this: Ptr) -> bool {
    let effect = typed_call!(crate::magic::FAMILY, 0x0040_a300, crate::magic::effect_updates::magic_item_get_av_effect(e, this, 0); inline);
    let mut all_loaded = true;
    if effect_model_missing(e, effect) {
        all_loaded = false;
        if !e
            .call(EFFECT_SETTING_IS_EFFECT_QUEUED, &args![effect])
            .bool()
        {
            return false;
        }
    }
    let mut walked = effect_list(this);
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        while walked != 0 {
            let node = walked.wrapping_add(4);
            let setting = node_setting(e, node);
            if associated_item_missing(e, setting) {
                all_loaded = false;
                if !engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_88a0,
                    crate::magic::effect_setting::is_associated_item_queued(
                        e,
                        crate::word_as(setting)
                    )
                ) {
                    return false;
                }
            }
            walked = next_walked(e, node);
        }
    }
    !all_loaded
}

// Typed from 0040b800
pub fn magic_item_unload(e: &mut Engine, this: Ptr, unload: u8) {
    if !typed_call!(crate::magic::FAMILY, 0x0040_b580, crate::magic::effect_updates::magic_item_is_loading_or_loaded(e, this); inline)
    {
        return;
    }
    let effect = typed_call!(crate::magic::FAMILY, 0x0040_a300, crate::magic::effect_updates::magic_item_get_av_effect(e, this, 0); inline);
    let loading = typed_call!(crate::magic::FAMILY, 0x0040_b6b0, crate::magic::effect_updates::magic_item_is_loading(e, this); inline);
    if effect != 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(
                e,
                crate::word_as(effect.wrapping_add(0x18))
            )
        ) != 0
    {
        if !loading {
            let path = e
                .vcall(effect.wrapping_add(0x18), SLOT_MODEL_PATH, &args![])
                .u32();
            release_model_file(e, path, unload);
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_8910,
            crate::magic::effect_setting::remove_effect_load(e, crate::word_as(effect))
        );
    }
    let mut walked = effect_list(this);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, walked.wrapping_add(4))
    ) {
        return;
    }
    while walked != 0 {
        let node = walked.wrapping_add(4);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect_item = e.mem.u32(slot);
        let setting = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(effect_item))
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_64b0,
            crate::magic::effect_item_list::archetype_flagged(e, crate::word_as(setting))
        ) {
            if !loading {
                let associated = e
                    .call(EFFECT_SETTING_ASSOCIATED_FORM, &args![setting])
                    .u32();
                unload_associated_form(e, setting, associated, unload);
            }
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_8730,
                crate::magic::effect_setting::remove_associated_item_load(
                    e,
                    crate::word_as(setting)
                )
            );
            if !engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_8880,
                crate::magic::effect_setting::is_associated_item_loaded(e, crate::word_as(setting))
            ) && !engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_88a0,
                crate::magic::effect_setting::is_associated_item_queued(e, crate::word_as(setting))
            ) && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_3e60,
                crate::dispatch::forward::effectitem_forward(
                    e,
                    crate::word_as(setting),
                    0x0004_0000u32
                )
            ) {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_bed0,
                    crate::magic::lifecycle::magicitem_initialize_globals_preloaded_count_2(e)
                );
            }
        }
        walked = next_walked(e, node);
    }
}

// Typed from 0040c030
pub fn magic_item_magic_item_init_item(e: &mut Engine, this: Ptr, form: u32) {
    let mut walked = effect_list(this);
    e.mem.set_u32(this.addr().wrapping_add(0x18), 0);
    while walked != 0 {
        let node = walked.wrapping_add(4);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_3db0,
                crate::magic::methods::effect_item_init_item(
                    e,
                    crate::word_as(item),
                    crate::word_as(form)
                )
            );
            if engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_4710,
                crate::magic::operations::effect_item_is_hostile(e, crate::word_as(item))
            ) {
                let count = e.mem.u32(this.addr().wrapping_add(0x18));
                e.mem
                    .set_u32(this.addr().wrapping_add(0x18), count.wrapping_add(1));
            }
        }
        walked = next_walked(e, node);
    }
}

// Typed from 006491d0
pub fn effect_category(e: &mut Engine, value: f32) -> u32 {
    let base = setting_address(e, CATEGORY_BASE);
    let mult = setting_address(e, CATEGORY_MULTIPLIER);
    let scaled = x87_mul(x87_load32(e.mem.u32(mult)), x87_m32(value.to_bits()));
    let scaled = x87_store32(x87_add(scaled, x87_m32(e.mem.u32(base))));
    let thresholds = [
        CATEGORY_FIRST_LIMIT,
        CATEGORY_SECOND_LIMIT,
        CATEGORY_THIRD_LIMIT,
        CATEGORY_FOURTH_LIMIT,
    ];
    for (category, threshold) in (0u32..).zip(thresholds) {
        let limit = setting_address(e, threshold);

        if x87_load32(e.mem.u32(limit)) > x87_load32(scaled) {
            return category;
        }
    }
    4
}

// Typed from 00649390
#[allow(clippy::too_many_arguments)]
pub fn falloff_between_limits(
    e: &mut Engine,
    scale: f32,
    value: f32,
    limit_a: f32,
    limit_b: f32,
    skip_setting_a: u8,
    weight: f32,
    use_setting_b: u8,
) -> f64 {
    let value_x = x87_load32(value.to_bits());

    if x87_load32(limit_a.to_bits()) > value_x {
        return 0.0;
    }

    if x87_load32(limit_b.to_bits()) < value_x {
        return 0.0;
    }
    let twelve = x87_store32(x87_load32(e.mem.u32(TWELVE_FLOAT)));

    let limit = if x87_load32(twelve) < value_x {
        limit_b
    } else {
        limit_a
    };
    let numerator = x87_sub(x87_load32(twelve), x87_m32(value.to_bits()));
    let denominator = x87_sub(x87_load32(twelve), x87_m32(limit.to_bits()));
    let ratio = x87_store32(x87_div(numerator, denominator));
    let four = x87_quiet_bits(e.mem.u32(FOUR_FLOAT));
    let curve = {
        let parameters = args![f32::from_bits(x87_quiet_bits(ratio)), f32::from_bits(four)];
        e.inline_helper().call(0x0064_94b0, &parameters).f64()
    };
    let falloff = x87_store32(x87_sub(1.0, curve));
    let floor = setting_address(e, FALLOFF_FLOOR);
    let term = x87_sub(1.0, x87_load32(e.mem.u32(floor)));
    let term = x87_mul(term, x87_m32(weight.to_bits()));
    let floor = setting_address(e, FALLOFF_FLOOR);
    let weighted = x87_store32(x87_add(x87_load32(e.mem.u32(floor)), term));
    let factor_a = if skip_setting_a == 0 {
        let a = setting_address(e, FALLOFF_FIRST_FACTOR);
        x87_store32(x87_load32(e.mem.u32(a)))
    } else {
        1.0f32.to_bits()
    };
    let factor_b = if use_setting_b != 0 {
        let b = setting_address(e, FALLOFF_SECOND_FACTOR);
        x87_store32(x87_load32(e.mem.u32(b)))
    } else {
        1.0f32.to_bits()
    };
    let mult = setting_address(e, FALLOFF_MULTIPLIER);
    let result = x87_mul(x87_load32(e.mem.u32(mult)), x87_m32(scale.to_bits()));
    let result = x87_mul(result, x87_m32(falloff));
    let result = x87_mul(result, x87_m32(weighted));
    let result = x87_mul(result, x87_m32(factor_b));
    let result = x87_mul(result, x87_m32(factor_a));
    x87_load32(x87_store32(result))
}

// Typed from 006494d0
pub fn magic_formulas_check_target_level_magnitude(
    e: &mut Engine,
    level: i32,
    magnitude: f32,
) -> bool {
    let mult = setting_address(e, TARGET_LEVEL_MULTIPLIER);
    let scaled = x87_store32(x87_mul(
        x87_load32(magnitude.to_bits()),
        x87_m32(e.mem.u32(mult)),
    ));
    let cap = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043d4d0, crate::multibound::getters::setting_value(e, crate::word_as(TARGET_LEVEL_CAP)); registers TARGET_LEVEL_CAP).u32();
    let cap = e.mem.u32(cap) as i32;

    if x87_load32(scaled) >= f64::from(cap) {
        return true;
    }
    x87_load32(scaled) >= f64::from(level)
}

// Typed from 00682c40
#[allow(clippy::too_many_arguments)]
pub fn construct_debris(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    lifetime: f32,
    filename: u32,
    attached_object: u32,
    debris_translation: u32,
    debris_rotation: u32,
    debris_velocity: u32,
    secondary_velocity: u32,
    scale_factor: f32,
    from_cache: u32,
    use_debris_counter: u32,
) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_27b0,
        crate::magic::methods::bs_temp_effect_construct(
            e,
            crate::word_as(base),
            crate::word_as(cell),
            crate::word_as(x87_quiet_bits(lifetime.to_bits()))
        )
    );
    e.mem.set_u32(base, VTABLE_DEBRIS);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x18),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x18),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base + 0x1c, filename);
    e.mem
        .set_u8(base + 0x20, crate::crt::low_byte(use_debris_counter));
    e.mem.set_u8(base + 0x21, 0);
    typed_call!(crate::magic::FAMILY, 0x0068_2d10, crate::magic::effect_updates::place_debris_node(e,
        this,
        attached_object,
        debris_translation,
        debris_rotation,
        debris_velocity,
        secondary_velocity,
        x87_quiet_bits(scale_factor.to_bits()),
        from_cache & 0xff); inline);
    this
}

// Typed from 00682d10
#[allow(clippy::too_many_arguments)]
pub fn place_debris_node(
    e: &mut Engine,
    this: Ptr,
    attached_object: u32,
    debris_translation: u32,
    debris_rotation: u32,
    debris_velocity: u32,
    secondary_velocity: u32,
    scale_factor: u32,
    from_cache: u32,
) {
    let base = this.addr();
    engine_core::typed_call!(crate::interface::FAMILY, 0x007e_6580, crate::interface::fields::write_u8_at_22(e, crate::word_as(base), 0u8); words base, 0u32);
    let loader = e.global::<u32>(DEBRIS_MODEL_LOADER);
    let path = e.mem.u32(base + 0x1c);
    let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(path),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, path, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    if crate::crt::low_byte(from_cache) != 0 {
        let cache = e.global::<u32>(0x011d_ea10);
        if cache != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_aba0,
                crate::cell_refs::tes_p2::tes_get_unused_cached_particle_object(
                    e,
                    crate::word_as(cache),
                    crate::word_as(model),
                    crate::word_as(base + 0x18)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0x18),
                    engine_core::Ptr::new(0)
                )
            );
        }
    } else {
        e.with_stack(0x1c, |e, cloning| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d050,
                crate::cell_refs::operations::bipedanim_query_argument(
                    e,
                    crate::word_as(cloning),
                    crate::word_as(1.0f32.to_bits())
                )
            );
            let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(model), crate::word_as(cloning)); registers model, cloning).u32();
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0x18),
                    crate::word_as(clone)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d270,
                crate::cell_refs::operations::ni_cloning_process_destructor(
                    e,
                    crate::word_as(cloning)
                )
            );
        });
    }
    if debris_node(e, this) == 0
        || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base)) == 0
    {
        return;
    }
    let holder = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
    let target = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_97a0,
        crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(holder))
    )
    .addr();
    if target != 0 {
        let node = debris_node(e, this);
        e.vcall(target, 0xdc, &args![node, 1u32]);
    }
    let node = debris_node(e, this);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(node),
            crate::word_as(debris_translation)
        )
    );
    let node = debris_node(e, this);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(debris_rotation)); registers node, debris_rotation);
    let node = debris_node(e, this);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(
            e,
            crate::word_as(node),
            crate::word_as(x87_quiet_bits(scale_factor))
        )
    );
    let node = debris_node(e, this);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_5360,
        crate::shader::manager::set_object_type_recurse(e, crate::word_as(node), 5)
    );
    {
        let parameters = args![this, attached_object];
        e.inline_helper().call(0x0068_3190, &parameters);
    };
    let node = debris_node(e, this);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    e.with_stack(0xc, |e, point| {
        let factor = x87_quiet_bits(e.global::<u32>(0x011c_3c08));
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(factor), 1u8, 0u8); words point, factor, 1u32, 0u32);
        let node = debris_node(e, this);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point)));
    });
    let node = debris_node(e, this);
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b8d0,
        crate::env::velocity::change_linear(
            e,
            crate::word_as(node),
            crate::word_as(debris_velocity),
            true
        )
    );
    let node = debris_node(e, this);
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_ba80,
        crate::env::velocity::change_angular(
            e,
            crate::word_as(node),
            crate::word_as(secondary_velocity),
            true
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_3fd0,
        crate::ai::process_lists::add_temp_effect(
            e,
            engine_core::Ptr::new(0x011e_0e80),
            crate::word_as(base)
        )
    );
    if e.mem.u8(base + 0x20) != 0 {
        {
            let parameters = args![base];
            e.inline_helper().call(0x0068_3310, &parameters);
        };
        {
            let parameters = args![];
            e.inline_helper().call(0x0068_33b0, &parameters);
        };
    }
}

// Typed from 006830a0
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn bs_temp_effect_debris_update(e: &mut Engine, this: Ptr, elapsed: f32) -> u8 {
    let base = this.addr();
    let mut alive = crate::crt::low_byte(engine_core::typed_call!(crate::magic::FAMILY, 0x006828a0, crate::magic::effect_processing::bs_temp_effect_update(e, crate::word_as(base), crate::word_as(x87_quiet_bits(elapsed.to_bits()))); registers base, x87_quiet_bits(elapsed.to_bits()))
        .u32());
    if e.mem.u8(base + 0x21) != 0 {
        alive = 0;
    }
    if alive == 0 {
        return alive;
    }
    let now = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0048_8d50,
        crate::facegen::keyframe::get_time(e, crate::word_as(base))
    );
    let start = f64::from(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1b00,
        crate::havok::decal_caster::float_at_10(e, crate::word_as(base))
    ));
    let remaining = x87_store32(x87_sub(now, start));
    let value = x87_load32(remaining);
    let lower = e.global::<f64>(0x0101_2060);

    if !(value >= lower) {
        return alive;
    }
    let threshold = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(FADE_SETTING))
    );
    let limit = x87_m32(e.mem.u32(threshold));

    if !(limit >= value) {
        return alive;
    }
    let holder = e.vcall(base, 0x98, &args![]).u32();
    let node = if holder != 0 {
        e.vcall(holder, 0xc, &args![]).u32()
    } else {
        0
    };
    if node != 0 {
        let threshold = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FADE_SETTING))
        );
        let alpha = x87_store32(x87_div(
            x87_load32(remaining),
            x87_m32(e.mem.u32(threshold)),
        ));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_bb30,
            crate::shader::shader_util::fade_alpha(
                e,
                crate::word_as(node),
                crate::word_as(x87_quiet_bits(alpha))
            )
        );
    }
    alive
}

// Typed from 00683330
pub fn remove_debris(e: &mut Engine, debris: u32) {
    if debris == 0 {
        return;
    }
    if crate::crt::low_byte(engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_b080, crate::pathing::vertex_map::map_is_empty(e, crate::word_as(DEBRIS_LIST)); registers DEBRIS_LIST)
        .u32())
        != 0
    {
        return;
    }
    let list: Ptr = Ptr::new(DEBRIS_LIST);
    e.with_stack(4, |e, node| {
        let mut done = false;
        let first = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, DEBRIS_LIST));
        e.mem.set_u32(node.addr(), first);
        while e.mem.u32(node.addr()) != 0 && !done {
            let current = e.mem.u32(node.addr());
            let item = engine_core::typed_call!(crate::multibound::FAMILY, 0x006317a0, crate::multibound::getters::item_address(e, crate::word_as(DEBRIS_LIST), crate::word_as(current)); registers DEBRIS_LIST, current).u32();
            if e.mem.u32(item) == debris {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_3550,
                    crate::magic::operations::bstempeffectdebris_update_offset(
                        e,
                        crate::word_as(list),
                        crate::word_as(node)
                    )
                );
                done = true;
            } else {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_3520,
                    crate::magic::methods::bstempeffectdebris_get_step(
                        e,
                        crate::word_as(list),
                        crate::word_as(node)
                    )
                );
            }
        }
    });
}

// Typed from 006890b0
#[allow(clippy::too_many_arguments)]
pub fn create_particle(
    e: &mut Engine,
    cell: u32,
    lifetime: f32,
    filename: u32,
    direction_x: u32,
    direction_y: u32,
    direction_z: u32,
    position_x: u32,
    position_y: u32,
    position_z: u32,
    scale: f32,
    flags: u32,
    follow: u32,
) -> u32 {
    if cell == 0 {
        return 0;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x74u32)
    );
    let effect = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_8fc0,
            crate::magic::methods::bstempeffectparticle_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(cell),
                crate::word_as(lifetime),
                crate::word_as(filename),
                crate::word_as(follow)
            )
        )
        .addr()
    };

    e.with_stack(0x90, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x90 - offset;
        let angle = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_4240, crate::cell_refs::operations::query_elapsed_time_owner(e); registers ).f64();
        let angle = x87_store32(angle);
        let spin = local(0x58);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(spin), crate::word_as(x87_quiet_bits(angle))));
        let facing = engine_core::typed_call!(crate::geometry::FAMILY, 0x00c4_b8a0, crate::geometry::utilities::rotation_transposed(e, crate::word_as(local(0x8c)), crate::word_as(direction_x), crate::word_as(direction_y), crate::word_as(direction_z))).addr();
        let rotation = local(0x34);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_f8d0, crate::dispatch::math::multiply(e, crate::word_as(facing), crate::word_as(rotation), crate::word_as(spin)));
        let node = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_6fc0, crate::multibound::getters::cell_child(e, crate::word_as(cell), 4u32));
        let r: Vec<u32> = (0..9).map(|i| e.mem.u32(rotation + 4 * i)).collect();
        typed_call!(crate::magic::FAMILY, 0x0068_9310, crate::magic::effect_updates::bs_temp_effect_particle_init(e,
            Ptr::new(effect),
            node,
            r[0],
            r[1],
            r[2],
            r[3],
            r[4],
            r[5],
            r[6],
            r[7],
            r[8],
            position_x,
            position_y,
            position_z,
            f32::from_bits(x87_quiet_bits(scale.to_bits())),
            flags); inline);
    });
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_3fd0,
        crate::ai::process_lists::add_temp_effect(
            e,
            crate::word_as(PARTICLE_PROCESS_LISTS),
            crate::word_as(effect)
        )
    );
    effect
}

// Typed from 00689310
#[allow(clippy::too_many_arguments)]
pub fn bs_temp_effect_particle_init(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
    rotation_0: u32,
    rotation_1: u32,
    rotation_2: u32,
    rotation_3: u32,
    rotation_4: u32,
    rotation_5: u32,
    rotation_6: u32,
    rotation_7: u32,
    rotation_8: u32,
    position_x: u32,
    position_y: u32,
    position_z: u32,
    scale: f32,
    flags: u32,
) {
    let base = this.addr();

    e.with_stack(0x150, |e, frame| {
        let argument = |offset: u32| frame.addr() + 0x110 + offset - 8;
        let local = |offset: u32| frame.addr() + 0x110 - offset;
        let words = [
            parent,
            rotation_0,
            rotation_1,
            rotation_2,
            rotation_3,
            rotation_4,
            rotation_5,
            rotation_6,
            rotation_7,
            rotation_8,
            position_x,
            position_y,
            position_z,
            scale.to_bits(),
            flags,
        ];
        for (i, word) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(argument(8 + 4 * i), *word);
        }
        let rotation = argument(0xc);
        let position = argument(0x30);
        let filename = e.mem.u32(base + 0x1c);
        let loader = e.global::<u32>(PARTICLE_MODEL_LOADER);
        let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7080, crate::cell_refs::model_requests::model_loader_load_file(e, crate::word_as(loader), crate::word_as(filename), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32)); words loader, filename, 0u32, 1u32, 0u32, 0u32, 1u32)).u32();
        let loaded = local(0x10);
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(loaded), crate::word_as(model)));
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded)) == 0 {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(loaded)));
            return;
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0x18), engine_core::Ptr::new(0)));
        let mut cached = 0;
        let cache = e.global::<u32>(PARTICLE_CACHE_OWNER);
        if flags & 1 != 0 && cache != 0 {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded));
            cached = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_aba0, crate::cell_refs::tes_p2::tes_get_unused_cached_particle_object(e, crate::word_as(cache), crate::word_as(object), crate::word_as(base + 0x18)));
        }
        if cached == 0 {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded));
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object)) <= 2 {
                engine_core::typed_call!(crate::ai::FAMILY, 0x006e_5cc0, crate::ai::movement::ni_pointer_assign(e, crate::word_as(base + 0x18), crate::word_as(loaded)));
            } else if flags & 2 != 0 {
                let cloning = local(0x34);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_d050, crate::cell_refs::operations::bipedanim_query_argument(e, crate::word_as(cloning), crate::word_as(x87_store32(1.0))));
                let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded));
                let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(object), crate::word_as(cloning)); registers object, cloning).u32();
                engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0x18), crate::word_as(clone)));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_d270, crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(cloning)));
            }
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18)) == 0 {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(loaded)));
            return;
        }
        if flags & 4 != 0 {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
            let longest = typed_call!(crate::magic::FAMILY, 0x0068_9840, crate::magic::effect_updates::longest_animation(e, this, object); inline);
            let mut lifetime = x87_store32(f64::from(longest));
            let minus_one: f64 = e.global(MINUS_ONE);

            if x87_load32(lifetime) != minus_one {
                let minimum: f64 = e.global(MINIMUM_LIFETIME);

                if x87_load32(lifetime) < minimum {
                    lifetime = x87_quiet_bits(e.global::<u32>(MINIMUM_LIFETIME_FLOAT));
                }
                e.mem.set_u32(base + 8, x87_quiet_bits(lifetime));
            }
        }
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
        let node = e.vcall(object, 0xc, &[]).u32();
        if node != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_8060, crate::cell_refs::scene_effects::tes_object_refr_add_master_particle_addon_nodes(e, crate::word_as(node)); registers node);
        }
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(object), crate::word_as(position)));
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(object), crate::word_as(rotation)); registers object, rotation);
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0490, crate::animation::bone::set_scale(e, crate::word_as(object), crate::word_as(x87_quiet_bits(scale.to_bits()))));
        if engine_core::typed_call!(crate::ai::FAMILY, 0x008c_7aa0, crate::ai::actor_update::thread_is_special(e)) {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
            let queue = engine_core::typed_call!(crate::ai::FAMILY, 0x0045_37b0, crate::ai::actor_update::current_object(e));
            engine_core::typed_call!(crate::task_queue::FAMILY, 0x0087_ac00, crate::task_queue::interface::task_queue_interface_queue_node_attach(e, crate::word_as(queue), crate::word_as(object), crate::word_as(parent), 1u8, 1u8); words queue, object, parent, 1u32, 1u32);
        } else {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
            e.vcall(parent, 0xdc, &args![object, 1u32]);
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(object)));
        }
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
        typed_call!(crate::magic::FAMILY, 0x0068_aa50, crate::magic::effect_updates::turn_emitters(e, this, object); inline);
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x18));
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(object)); registers object);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x20)) != 0 {
            let transform = local(0xa0);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0047_6a80, crate::dispatch::math::transform_new(e, crate::word_as(transform)));
            e.mem
                .set_u32(transform + 0x30, x87_quiet_bits(scale.to_bits()));
            for i in 0..9 {
                let word = e.mem.u32(rotation + 4 * i);
                e.mem.set_u32(transform + 4 * i, word);
            }
            for i in 0..3 {
                let word = e.mem.u32(position + 4 * i);
                e.mem.set_u32(transform + 0x24 + 4 * i, word);
            }
            let follow = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x20));
            let world = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(follow)));
            let follow_world = local(0xd4);
            for i in 0..13 {
                let word = e.mem.u32(world + 4 * i);
                e.mem.set_u32(follow_world + 4 * i, word);
            }
            let inverse = local(0x6c);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0047_6a80, crate::dispatch::math::transform_new(e, crate::word_as(inverse)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x004b_4880, crate::dispatch::math::invert_non_uniform(e, crate::word_as(follow_world), crate::word_as(inverse)));
            let product = e
                .call(
                    TRANSFORM_MULTIPLY,
                    &args![inverse, local(0x108), transform],
                )
                .u32();
            for i in 0..13 {
                let word = e.mem.u32(product + 4 * i);
                e.mem.set_u32(base + 0x24 + 4 * i, word);
            }
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(loaded)));
    });
}

// Typed from 00689840
pub fn longest_animation(e: &mut Engine, this: Ptr, object: u32) -> f32 {
    let mut longest = x87_quiet_bits(e.global::<u32>(MINUS_ONE_FLOAT));
    let mut controller = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(object))
    )
    .addr();
    while controller != 0 {
        let end = engine_core::typed_call!(crate::ai::FAMILY, 0x004a_7bd0, crate::ai::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(controller)); registers controller).f64();
        let start = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_c860, crate::forms::actor_base_data::karma(e, crate::word_as(controller)); registers controller).f64();
        let range = x87_store32(x87_sub(end, start));
        let larger = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(longest)), crate::word_as(x87_quiet_bits(range))); registers x87_quiet_bits(longest), x87_quiet_bits(range))
            .f64();
        longest = x87_store32(larger);
        controller = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(controller))
        );
    }
    let node = e.vcall(object, 0xc, &[]).u32();
    if node != 0 {
        let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_3470,
            crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
        ))
        .i32();
        let mut i = 0i32;
        while i < count {
            let child = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(i))
            )
            .addr();
            if child != 0 {
                let range = typed_call!(
                    crate::magic::FAMILY,
                    0x0068_9840,
                    crate::magic::effect_updates::longest_animation(e, this, child)
                );
                let larger = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(longest)), crate::word_as(x87_store32(f64::from(range)))); registers x87_quiet_bits(longest), x87_store32(f64::from(range)))
                    .f64();
                longest = x87_store32(larger);
            }
            i += 1;
        }
    }
    f32::from_bits(x87_quiet_bits(longest))
}

// Typed from 0068aa50
pub fn turn_emitters(e: &mut Engine, this: Ptr, node: u32) {
    e.with_stack(0x98, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x98 - offset;
        let array = local(0x1c);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0068_abb0, crate::magic::operations::ni_t_array_construct(e, crate::word_as(array), crate::word_as(10u32), crate::word_as(1u32)); words array, 10u32, 1u32);
        let count = local(0x20);
        e.mem.set_u32(count, 0);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0068_a8f0, crate::magic::temp_effects::fn_0068a8f0(e, crate::word_as(this), crate::word_as(node), crate::word_as(array), crate::word_as(count)));
        let mut i = 0u32;
        while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(array)); registers array).u32() {
            let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, array, i));
            let item = e.mem.u32(slot);
            if item != 0 {
                let inverse = local(0x4c);
                let parent = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(item)));
                let world = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(parent)));
                engine_core::typed_call!(crate::scene::FAMILY, 0x004b_45b0, crate::scene::maths::inverse(e, crate::word_as(world), crate::word_as(inverse)));
                let turn = local(0x70);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, turn));
                let pi = x87_quiet_bits(e.global::<u32>(PI_FLOAT));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_f850, crate::cell_refs::model_requests::ni_matrix3_make_y_rotation(e, crate::word_as(turn), crate::word_as(pi)); registers turn, pi);
                let product = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_f8d0, crate::dispatch::math::multiply(e, crate::word_as(inverse), crate::word_as(local(0x94)), crate::word_as(turn))).addr();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(item), crate::word_as(product)); registers item, product);
            }
            i = i.wrapping_add(1);
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0068_ab60, crate::dispatch::forward::forward_12(e, crate::word_as(array)));
    });
}

// Typed from 0068acc0
pub fn bstempeffectsimpledecal_get_3d(e: &mut Engine, this: Ptr<Decal>) -> Ptr {
    ni_pointer_get(e, this.addr() + Decal::sp3D.off)
}

// Typed from 0068ad20
pub fn copy_decal_parameters(
    e: &mut Engine,
    this: Ptr<Decal>,
    parent_node: Ptr,
    lifetime: f32,
    info_pointer: Ptr,
) -> Ptr<Decal> {
    let t = this.addr();
    let info_address = info_pointer.addr();
    let cell = e.mem.u32(info_address + info::CELL);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_27b0,
        crate::magic::methods::bs_temp_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(cell),
            crate::word_as(lifetime)
        )
    );
    e.mem.set_u32(t, VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(t + Decal::spQueryTexture.off),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(t + Decal::sp3D.off),
            engine_core::Ptr::new(0)
        )
    );
    construct_empty(e, t + Decal::pOrigin.off);
    construct_empty(e, t + Decal::pVector.off);
    construct_empty(e, t + Decal::pDecalCenter.off);
    construct_empty(e, t + Decal::pDecalNormal.off);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(t + Decal::pClippingPlanes.off),
            0x10u32,
            crate::word_as(6i32),
            crate::word_as(PLANE_ELEMENT_CONSTRUCTOR)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_eb00,
        crate::magic::lifecycle::bstempeffectsimpledecal_construct(
            e,
            crate::word_as(Ptr::<()>::new(t + Decal::pNewIndexMap.off))
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(t + Decal::spTargetNode.off),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, t + Decal::fVertexColor.off, 0.0f32, 0.0f32, 0.0f32)
    );
    e.set(this, Decal::bFinished, false);
    e.set(this, Decal::bValidDecal, false);
    e.set(this, Decal::bFinalize, false);
    e.set(this, Decal::bOcclusionQuery, false);
    let texture_set = e.mem.u32(info_address + info::TEXTURE_SET);
    e.set(this, Decal::pTextureSet, Ptr::new(texture_set));
    if e.global::<i32>(MAX_DECAL_COUNT) == -1 {
        let setting = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043d4d0, crate::multibound::getters::setting_value(e, crate::word_as(MAX_DECAL_SETTING)); registers MAX_DECAL_SETTING)
            .u32();
        let value = e.mem.u32(setting);
        e.set_global(MAX_DECAL_COUNT, value);
    }
    e.set(this, Decal::pParentNode, parent_node);
    let target = Ptr::new(e.mem.u32(info_address + info::TARGET_NODE));
    ni_pointer_assign(e, t + Decal::spTargetNode.off, target);
    ni_pointer_assign(e, t + Decal::sp3D.off, Ptr::NULL);
    let permanent = e.mem.u8(info_address + info::PERMANENT);
    e.mem.set_u8(t + Decal::bPermanent.off, permanent);
    let force_fade = e.mem.u8(info_address + info::FORCE_FADE);
    e.mem.set_u8(t + Decal::bForceFade.off, force_fade);
    e.set(this, Decal::iDecalVertexCount, 0);
    e.set(this, Decal::iDecalTriangleCount, 0);
    crate::dispatch::copy_words(e, info_address + info::ORIGIN, t + Decal::pOrigin.off, 3);
    crate::dispatch::copy_words(e, info_address + info::VECTOR, t + Decal::pVector.off, 3);
    let width = e.mem.f32(info_address + info::WIDTH);
    e.set(this, Decal::fWidth, width);
    let height = e.mem.f32(info_address + info::HEIGHT);
    e.set(this, Decal::fHeight, height);
    let depth = e.mem.f32(info_address + info::DEPTH);
    e.set(this, Decal::fDepth, depth);
    let rotation = e.mem.f32(info_address + info::ROTATION);
    e.set(this, Decal::fRotation, rotation);
    let sub_texture = e.mem.u8(info_address + info::SUB_TEXTURE);
    e.set(this, Decal::cSubTexture, sub_texture);
    e.set(this, Decal::pOcclusionQuery, Ptr::NULL);
    ni_pointer_assign(e, t + Decal::spQueryTexture.off, Ptr::NULL);
    let angle = e.mem.f32(info_address + info::ANGLE_DEGREES);
    let degrees_to_radians: f64 = e.global(DEGREES_TO_RADIANS);
    let radians = crate::native::to_float(angle as f64 * degrees_to_radians);
    let limit = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4470, crate::cell_refs::operations::teswater_query_2(e, crate::word_as(radians)); registers radians).f64());
    e.set_global(CLIP_ANGLE_LIMIT, limit);
    let floor: f64 = e.global(CLIP_ANGLE_FLOOR);
    let limit = crate::native::to_float(
        typed_call!(crate::magic::FAMILY, 0x0068_b050, crate::magic::effect_updates::larger_value(e, floor, limit); inline),
    );
    e.set_global(CLIP_ANGLE_LIMIT, limit);
    let parallax = e.mem.u8(info_address + info::PARALLAX_OCCLUSION);
    e.mem.set_u8(t + Decal::bUseParallaxOcclusion.off, parallax);
    let parallax_scale = e.mem.f32(info_address + info::PARALLAX_SCALE);
    e.set(this, Decal::fParallaxOcclusionScale, parallax_scale);
    let passes = e.mem.u8(info_address + info::PARALLAX_MAX_PASSES);
    e.set(this, Decal::ucParallaxOcclusionMaxPasses, passes);
    let testing = e.mem.u8(info_address + info::ALPHA_TESTING);
    e.mem.set_u8(t + Decal::bUseAlphaTesting.off, testing);
    let blending = e.mem.u8(info_address + info::ALPHA_BLENDING);
    e.mem.set_u8(t + Decal::bUseAlphaBlending.off, blending);
    let specular = e.mem.f32(info_address + info::SPECULAR);
    e.set(this, Decal::fSpecular, specular);
    crate::dispatch::copy_words(
        e,
        info_address + info::VERTEX_COLOR,
        t + Decal::fVertexColor.off,
        3,
    );
    let model_space = e.mem.u8(info_address + info::MODEL_SPACE);
    e.mem.set_u8(t + Decal::bModelSpace.off, model_space);
    let two_sided = e.mem.u8(info_address + info::TWO_SIDED);
    e.mem.set_u8(t + Decal::bTwoSided.off, two_sided);
    this
}

// Typed from 0068b050
pub fn larger_value(_e: &mut Engine, a: f64, b: f32) -> f64 {
    if (b as f64) < a {
        a
    } else {
        b as f64
    }
}

// Typed from 0068b080
pub fn bstempeffectsimpledecal_destructor(e: &mut Engine, this: Ptr<Decal>) {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    ni_pointer_assign(e, t + Decal::spTargetNode.off, Ptr::NULL);
    e.set(this, Decal::pParentNode, Ptr::NULL);
    if !e.get(this, Decal::bPermanent) && !ni_pointer_get(e, t + Decal::sp3D.off).is_null() {
        let geometry = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_b0e0,
            crate::scene_node::lists::remove_geometry_from_property_lights(
                e,
                crate::word_as(geometry)
            )
        );
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(shape))
        ))
        .ptr::<()>()
        .is_null()
        {
            let shape = ni_pointer_get(e, t + Decal::sp3D.off);
            let parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(shape))
            );
            let shape = ni_pointer_get(e, t + Decal::sp3D.off);

            e.vcall(parent, 0xe8, &args![shape]);
        }
        ni_pointer_assign(e, t + Decal::sp3D.off, Ptr::NULL);
    }
    typed_call!(crate::magic::FAMILY, 0x0068_b220, crate::magic::effect_updates::bstempeffectsimpledecal_clean_up_memory(e, this); inline);
    if e.get(this, Decal::bValidDecal) {
        let count = e.global::<u32>(VALID_DECAL_COUNT).wrapping_sub(1);
        e.set_global(VALID_DECAL_COUNT, count);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(t + Decal::spTargetNode.off))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_eb30,
        crate::magic::lifecycle::bstempeffectsimpledecal_destruct(
            e,
            crate::word_as(Ptr::<()>::new(t + Decal::pNewIndexMap.off))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(t + Decal::sp3D.off))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(t + Decal::spQueryTexture.off))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2860,
        crate::magic::lifecycle::bs_temp_effect_destructor(e, crate::word_as(this))
    );
}

// Typed from 0068b1e0
pub fn bstempeffectsimpledecal_initialize(e: &mut Engine, this: Ptr<Decal>) {
    let target = ni_pointer_get(e, this.addr() + Decal::spTargetNode.off);
    if typed_call!(crate::magic::FAMILY, 0x0068_b4c0, crate::magic::effect_updates::bstempeffectsimpledecal_process_geometry(e, this, target); inline)
    {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_2810,
            crate::magic::records::bs_temp_effect_initialize(e, crate::word_as(this))
        );
    }
}

// Typed from 0068b220
pub fn bstempeffectsimpledecal_clean_up_memory(e: &mut Engine, this: Ptr<Decal>) {
    let t = this.addr();
    if !e.get(this, Decal::bValidDecal) {
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
        for field in [
            Decal::pTempVertexArray,
            Decal::pTempNormalArray,
            Decal::pTempTexcoordArray,
            Decal::pTempColorArray,
            Decal::pTempIndexArray,
        ] {
            let array = e.get(this, field);
            if !array.is_null() {
                e.call(SCRAP_DEALLOCATE, &args![heap, array]);
            }
        }
        let map = e.get(this, Decal::pOldToNewIndexArray);
        if !map.is_null() {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, crate::word_as(map))
            );
        }
        e.set(this, Decal::pTempVertexArray, Ptr::NULL);
        e.set(this, Decal::pTempNormalArray, Ptr::NULL);
        e.set(this, Decal::pTempTexcoordArray, Ptr::NULL);
        e.set(this, Decal::pTempColorArray, Ptr::NULL);
        e.set(this, Decal::pTempIndexArray, Ptr::NULL);
        e.set(this, Decal::pOldToNewIndexArray, Ptr::NULL);
    }
    let map = t + Decal::pNewIndexMap.off;
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, map)) {
        let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, map, i));
        let vertex = e.mem.u32(slot);
        if vertex != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(vertex), 1u32)
            );
        }
        let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, map, i));
        e.mem.set_u32(slot, 0);
        i += 1;
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(map), 1u8); words map, 1u32);
}

// Typed from 0068b4c0
pub fn bstempeffectsimpledecal_process_geometry(
    e: &mut Engine,
    this: Ptr<Decal>,
    geometry: Ptr,
) -> bool {
    let t = this.addr();
    let mut frame = Frame::new(e, 0x300);
    let axis_u = frame.take(12);
    let axis_v = frame.take(12);
    construct_empty(e, axis_u);
    construct_empty(e, axis_v);
    let usable = !geometry.is_null()
        && engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(GEOMETRY_RTTI),
                crate::word_as(geometry)
            )
        );
    if !usable {
        e.set(this, Decal::bFinished, true);
        frame.release(e);
        return false;
    }
    let origin = frame.take(12);
    crate::dispatch::copy_words(e, t + Decal::pOrigin.off, origin, 3);
    let vector = frame.take(12);
    crate::dispatch::copy_words(e, t + Decal::pVector.off, vector, 3);
    let center = frame.take(12);
    let normal = frame.take(12);
    let matrix = frame.take(36);
    construct_empty(e, center);
    construct_empty(e, normal);
    construct_empty(e, matrix);
    let model_space = e.get(this, Decal::bModelSpace);
    let rotation = if model_space {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(geometry))
        )
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(geometry))
        )
    };
    crate::dispatch::copy_words(e, rotation, matrix, 9);
    let inverse = frame.take(36);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_45b0,
        crate::scene::maths::inverse(e, crate::word_as(matrix), crate::word_as(inverse))
    );
    let rotated = frame.take(12);
    let result = e
        .call(MATRIX_TRANSFORM_POINT, &args![inverse, rotated, vector])
        .u32();
    crate::dispatch::copy_words(e, result, normal, 3);
    let local_origin = frame.take(12);
    construct_empty(e, local_origin);
    if model_space {
        crate::dispatch::copy_words(e, origin, local_origin, 3);
    } else {
        let translate = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(geometry))
        );
        let moved = frame.take(12);
        let result = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(origin),
                crate::word_as(moved),
                crate::word_as(translate)
            )
        )
        .addr();
        crate::dispatch::copy_words(e, result, local_origin, 3);
        let scale = engine_core::typed_call!(crate::ai::FAMILY, 0x008d_01e0, crate::ai::run_008cfbc0::speed(e, crate::word_as(geometry)); registers geometry).f64();
        let inverse_scale = (x87_step(1.0) / scale).single();
        let scaled = frame.take(12);
        let result = e
            .call(POINT3_SCALE, &args![local_origin, scaled, inverse_scale])
            .u32();
        crate::dispatch::copy_words(e, result, local_origin, 3);
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_82f0, crate::nimain::matrix3::transform_vertices(e, crate::word_as(inverse), crate::word_as(ZERO_POINT), crate::word_as(1i32), crate::word_as(local_origin), crate::word_as(center)); registers inverse, ZERO_POINT, 1i32, local_origin, center);
    for field in [Decal::fWidth, Decal::fHeight, Decal::fDepth] {
        let scale = engine_core::typed_call!(crate::ai::FAMILY, 0x008d_01e0, crate::ai::run_008cfbc0::speed(e, crate::word_as(geometry)); registers geometry).f64();
        let value = e.get(this, field);
        e.set(
            this,
            field,
            ((x87_step(1.0) / scale) * value as f64).single(),
        );
    }
    crate::dispatch::copy_words(e, center, t + Decal::pDecalCenter.off, 3);
    crate::dispatch::copy_words(e, normal, t + Decal::pDecalNormal.off, 3);

    let rotation_matrix = frame.take(36);
    let (nx, ny, nz) = (
        e.mem.u32(normal),
        e.mem.u32(normal + 4),
        e.mem.u32(normal + 8),
    );
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b600,
        crate::geometry::utilities::rotation(
            e,
            crate::word_as(rotation_matrix),
            crate::word_as(nx),
            crate::word_as(ny),
            crate::word_as(nz)
        )
    );
    let turn = frame.take(36);
    construct_empty(e, turn);
    let angle = e.get(this, Decal::fRotation);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(turn),
            crate::word_as(angle)
        )
    );
    let product = frame.take(36);
    let result = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(turn),
            crate::word_as(product),
            crate::word_as(rotation_matrix)
        )
    )
    .addr();
    crate::dispatch::copy_words(e, result, rotation_matrix, 9);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6930,
        crate::dispatch::math::row(
            e,
            crate::word_as(rotation_matrix),
            0u32,
            crate::word_as(axis_u)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6930,
        crate::dispatch::math::row(
            e,
            crate::word_as(rotation_matrix),
            1u32,
            crate::word_as(axis_v)
        )
    );

    let half: f64 = e.global(HALF);
    let center_address = t + Decal::pDecalCenter.off;
    let plane_scratch = frame.take(0x20);
    let width = e.get(this, Decal::fWidth);
    let height = e.get(this, Decal::fHeight);
    let depth = e.get(this, Decal::fDepth);
    let (ux, uy, uz) = (
        e.mem.f32(axis_u),
        e.mem.f32(axis_u + 4),
        e.mem.f32(axis_u + 8),
    );
    let (vx, vy, vz) = (
        e.mem.f32(axis_v),
        e.mem.f32(axis_v + 4),
        e.mem.f32(axis_v + 8),
    );
    let planes = t + Decal::pClippingPlanes.off;

    let along_u = crate::native::to_float(
        typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, center_address, axis_u)
        )
        .into_ret()
        .f64(),
    );
    let left = (-(x87_step(width as f64) * half - along_u as f64)).single();
    store_plane(e, plane_scratch, planes, [ux, uy, uz], left);
    let right = (-(x87_step(width as f64) * half + along_u as f64)).single();
    store_plane(e, plane_scratch, planes + 0x10, [-ux, -uy, -uz], right);

    let along_v = crate::native::to_float(
        typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, center_address, axis_v)
        )
        .into_ret()
        .f64(),
    );
    let bottom = (-(x87_step(height as f64) * half - along_v as f64)).single();
    store_plane(e, plane_scratch, planes + 0x20, [vx, vy, vz], bottom);
    let top = (-(x87_step(height as f64) * half + along_v as f64)).single();
    store_plane(e, plane_scratch, planes + 0x30, [-vx, -vy, -vz], top);

    let normal_address = t + Decal::pDecalNormal.off;
    let along_normal = crate::native::to_float(
        typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, center_address, normal_address)
        )
        .into_ret()
        .f64(),
    );
    let (dx, dy, dz) = (
        e.mem.f32(normal_address),
        e.mem.f32(normal_address + 4),
        e.mem.f32(normal_address + 8),
    );
    let front = crate::native::to_float(-(depth as f64 + along_normal as f64));
    store_plane(e, plane_scratch, planes + 0x40, [-dx, -dy, -dz], front);
    let back = crate::native::to_float(-(depth as f64 - along_normal as f64));
    store_plane(e, plane_scratch, planes + 0x50, [dx, dy, dz], back);

    typed_call!(crate::magic::FAMILY, 0x0068_d230, crate::magic::effect_updates::bstempeffectsimpledecal_clip_mesh(e, this, geometry); inline);

    if e.get(this, Decal::iDecalTriangleCount) == 0 {
        e.set(this, Decal::bFinished, true);
        let setting = e
            .call(SETTING_BYTE_GETTER, &args![DIAGNOSTICS_SETTING])
            .u32();
        if e.mem.u8(setting) != 0 {
            let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
            let name_holder = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(target))
            );
            let name = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(name_holder))
            );
            e.call(PRINT_LINE, &args![NO_DECAL_MESSAGE, name]);
        }
        frame.release(e);
        return false;
    }

    let inverse_width = crate::native::to_float(1.0 / width as f64);
    let inverse_height = crate::native::to_float(1.0 / height as f64);
    let offset = frame.take(12);
    let texcoord = frame.take(8);
    let mut i = 0i32;
    while i < e.get(this, Decal::iDecalVertexCount) {
        let vertices = e.get(this, Decal::pTempVertexArray).addr();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(vertices + 12 * i as u32),
                crate::word_as(offset),
                crate::word_as(center_address)
            )
        );
        let dot_u = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, offset, axis_u)
        )
        .into_ret()
        .f64();
        let mut u = (x87_step(dot_u) * inverse_width as f64 + half).single();
        let dot_v = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, offset, axis_v)
        )
        .into_ret()
        .f64();
        let sub_texture = e.get(this, Decal::cSubTexture);
        let two: f64 = e.global(TWO);
        u = (x87_step(u as f64) / two).single();
        let mut v = crate::native::to_float(
            (x87_step(dot_v) * inverse_height as f64 + half).single() as f64 / two,
        );
        match sub_texture {
            0 => {}
            1 => u = (x87_step(u as f64) + half).single(),
            2 => v = (x87_step(v as f64) + half).single(),
            3 => {
                u = (x87_step(u as f64) + half).single();
                v = (x87_step(v as f64) + half).single();
            }
            _ => {
                u = u + u;
                v = v + v;
            }
        }
        let texcoords = e.get(this, Decal::pTempTexcoordArray).addr();
        let result = if e.get(this, Decal::bPermanent) {
            let mirrored = crate::native::to_float(1.0f64 - u as f64);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(texcoord),
                    crate::word_as(mirrored),
                    crate::word_as(v)
                )
            )
            .addr()
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(texcoord),
                    crate::word_as(u),
                    crate::word_as(v)
                )
            )
            .addr()
        };
        crate::dispatch::copy_words(e, result, texcoords + 8 * i as u32, 2);
        i += 1;
    }

    typed_call!(crate::magic::FAMILY, 0x0068_e760, crate::magic::effect_updates::bstempeffectsimpledecal_resize_data_arrays(e, this); inline);
    let data = typed_call!(crate::magic::FAMILY, 0x0068_ca90, crate::magic::effect_updates::bstempeffectsimpledecal_create_tri_data(e, this); inline);
    let shape = typed_call!(crate::magic::FAMILY, 0x0068_ca10, crate::magic::effect_updates::bstempeffectsimpledecal_create_tri_shape(e, data); inline);
    ni_pointer_assign(e, t + Decal::sp3D.off, shape);
    if !ni_pointer_get(e, t + Decal::sp3D.off).is_null() {
        e.set(this, Decal::pFinalVertexArray, Ptr::NULL);
        e.set(this, Decal::pFinalNormalArray, Ptr::NULL);
        e.set(this, Decal::pFinalTexcoordArray, Ptr::NULL);
        e.set(this, Decal::pFinalColorArray, Ptr::NULL);
        e.set(this, Decal::pFinalIndexArray, Ptr::NULL);
    }
    e.set(this, Decal::bFinalize, true);
    frame.release(e);
    true
}

// Typed from 0068be90
pub fn bstempeffectsimpledecal_finalize_geometry(e: &mut Engine, this: Ptr<Decal>) -> bool {
    let t = this.addr();
    let forced_no_lighting = false;
    if ni_pointer_get(e, t + Decal::sp3D.off).is_null() {
        e.set(this, Decal::bFinished, true);
        return false;
    }

    let material = new_object(e, 0x4c, MATERIAL_PROPERTY_CONSTRUCT, &[]);
    let specular = engine_core::x87::x87_quiet(e.get(this, Decal::fSpecular));
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_4700,
        crate::facegen::unplaced_a_009::set_alpha_property_value(
            e,
            crate::word_as(material),
            specular
        )
    );
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(shape), crate::word_as(material)); registers shape, material);

    let alpha = new_object(e, 0x1c, ALPHA_PROPERTY_CONSTRUCT, &[]);
    let blending = e.get(this, Decal::bUseAlphaBlending) as u32;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(alpha), crate::word_as(blending)); words alpha, blending);
    let testing = e.get(this, Decal::bUseAlphaTesting) as u32;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_93c0, crate::dispatch::forward::ni_alpha_property_set_flag_9(e, crate::word_as(alpha), crate::word_as(testing)); words alpha, testing);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_93e0, crate::cell_refs::operations::ni_alpha_property_set_field_10(e, crate::word_as(alpha), crate::word_as(4u32)); words alpha, 4u32);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0094_db80, crate::ai::fields::playercharacter_write_u8_at_1a(e, crate::word_as(alpha), crate::word_as(0x80u32)); words alpha, 0x80u32);
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(shape), crate::word_as(alpha)); registers shape, alpha);

    if e.get(this, Decal::bTwoSided) {
        let two_sided = new_object(e, 0x24, TWO_SIDED_PROPERTY_CONSTRUCT, &[]);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ee30, crate::dispatch::forward::bgsautowater_forward_5(e, crate::word_as(two_sided), crate::word_as(3u32)); words two_sided, 3u32);
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(shape), crate::word_as(two_sided)); registers shape, two_sided);
    }

    let lighting = new_object(e, 0x108, LIGHTING_PROPERTY_CONSTRUCT, &[]);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_8060,
        crate::ai::lifecycle::low_process_set_number_of_items_activated(
            e,
            crate::word_as(lighting),
            crate::word_as(0x1du32)
        )
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(lighting), crate::word_as(5u32), crate::word_as(1u32)); registers lighting, 5u32, 1u32);
    let texture_set = e.get(this, Decal::pTextureSet);
    let shader_texture_set = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_2cf0,
        crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
            e,
            crate::word_as(texture_set)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6ad0,
        crate::shader::lighting_textures::load_texture_set(
            e,
            crate::word_as(lighting),
            0,
            crate::word_as(shader_texture_set)
        )
    );
    let supported = e.vcall(lighting, 0xf4, &args![1u32, 0u32]).u32();
    if supported != 0 && !forced_no_lighting {
        if e.vcall(lighting, 0xf4, &args![3u32, 0u32]).u32() != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(lighting), crate::word_as(0xbu32), crate::word_as(1u32)); registers lighting, 0xbu32, 1u32);
            if e.get(this, Decal::bUseParallaxOcclusion) {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(lighting), crate::word_as(0x1cu32), crate::word_as(1u32)); registers lighting, 0x1cu32, 1u32);
                let scale = e.get(this, Decal::fParallaxOcclusionScale);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009b_d580,
                    crate::ai::projectile::fn_009bd580(
                        e,
                        crate::word_as(lighting),
                        crate::word_as(scale)
                    )
                );
                let passes = e.get(this, Decal::ucParallaxOcclusionMaxPasses) as f32;
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_c8b0,
                    crate::magic::fields::bstempeffectsimpledecal_write_f32_at_e8(
                        e,
                        crate::word_as(Ptr::<()>::new(lighting)),
                        crate::word_as(passes)
                    )
                );
            }
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(lighting), crate::word_as(0x1bu32), crate::word_as(1u32)); registers lighting, 0x1bu32, 1u32);
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let first = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d100,
            crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(target))
        );
        let second = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(first))
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_c870,
            crate::magic::operations::bstempeffectsimpledecal_test(
                e,
                crate::word_as(Ptr::<()>::new(second))
            )
        ) {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(lighting), crate::word_as(0x35u32), crate::word_as(1u32)); registers lighting, 0x35u32, 1u32);
        }
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(shape), crate::word_as(lighting)); registers shape, lighting);
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(shape), crate::word_as(0u32), crate::word_as(0u32)); words shape, 0u32, 0u32);
    } else {
        let no_lighting = new_object(e, 0x80, NO_LIGHTING_PROPERTY_CONSTRUCT, &[]);
        let texture_set = e.get(this, Decal::pTextureSet);
        if !forced_no_lighting
            && !texture_set.is_null()
            && e.global::<u32>(DECAL_DEBUG_FLAGS) & 0x20 == 0
        {
            e.with_stack(4, |e, texture| {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(texture),
                        engine_core::Ptr::new(0)
                    )
                );

                let base = texture_set.addr() + 0x30;
                e.vcall(base, 0x90, &args![0u32, texture]);
                let loaded = ni_pointer_get(e, texture.addr());
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8230,
                    crate::cell_refs::lifecycle::extradataobjects_update_ni_pointer_assign(
                        e,
                        crate::word_as(no_lighting),
                        crate::word_as(loaded)
                    )
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(texture))
                );
            });
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(no_lighting), crate::word_as(0x1bu32), crate::word_as(1u32)); registers no_lighting, 0x1bu32, 1u32);
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let first = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d100,
            crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(target))
        );
        let second = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(first))
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_c870,
            crate::magic::operations::bstempeffectsimpledecal_test(
                e,
                crate::word_as(Ptr::<()>::new(second))
            )
        ) {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(no_lighting), crate::word_as(0x35u32), crate::word_as(1u32)); registers no_lighting, 0x35u32, 1u32);
        }
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(shape), crate::word_as(no_lighting)); registers shape, no_lighting);
        if e.global::<u32>(DECAL_DEBUG_FLAGS) & 0x20 != 0 {
            let shape = ni_pointer_get(e, t + Decal::sp3D.off);
            let colors = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8050,
                crate::forms::operations::bgssceneinfo_get_offset(e, crate::word_as(shape))
            );
            let color = e.mem.alloc(16);
            let mut i = 0i32;
            while i < engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0045_6650,
                crate::forms::unplaced_members::member_fatigue(e, crate::word_as(shape))
            ) as i32
            {
                let yellow = e
                    .call(
                        COLOR4_CONSTRUCT,
                        &args![color, 1.0f32, 1.0f32, 0.0f32, 1.0f32],
                    )
                    .u32();
                crate::dispatch::copy_words(e, yellow, colors + 16 * i as u32, 4);
                i += 1;
            }
            e.mem.free(color);
        }
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(shape), crate::word_as(0u32), crate::word_as(0u32)); words shape, 0u32, 0u32);
    }

    let name = if e.get(this, Decal::bPermanent) {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_c8d0,
            crate::magic::fields::bstempeffectsimpledecal_read_permanent_name_word(e)
        )
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_8460,
            crate::magic::fields::bstempeffectgeometrydecal_read_transient_name_word(e)
        )
    };
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(shape), crate::word_as(name)); registers shape, name);
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_bc10,
        crate::env::collision::remove_havok(e, crate::word_as(shape))
    );
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_5360,
        crate::shader::manager::set_object_type_recurse(e, crate::word_as(shape), 5)
    );

    if !e.get(this, Decal::bPermanent) {
        if e.get(this, Decal::bForceFade) {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_3fd0,
                crate::ai::process_lists::add_temp_effect(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this)
                )
            );
        } else {
            e.with_stack(4, |e, holder| {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(holder),
                        crate::word_as(this)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_a9b0,
                    crate::forms::fallout_shared::append_item(
                        e,
                        crate::word_as(DECAL_LIST),
                        crate::word_as(holder)
                    )
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(holder))
                );
            });
            let count = e.global::<i32>(LISTED_DECAL_COUNT).wrapping_add(1);
            e.set_global(LISTED_DECAL_COUNT, count);
            if count > e.global::<i32>(MAX_DECAL_COUNT) {
                let list = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, DECAL_LIST));
                let oldest = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3fd0,
                    crate::ai::process_lists::add_temp_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(oldest)
                    )
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004e_e8a0,
                    crate::dispatch::decal_node::remove_head(e, crate::word_as(DECAL_LIST))
                );
                let count = e.global::<i32>(LISTED_DECAL_COUNT).wrapping_sub(1);
                e.set_global(LISTED_DECAL_COUNT, count);
                let setting = e
                    .call(SETTING_BYTE_GETTER, &args![DIAGNOSTICS_SETTING])
                    .u32();
                if e.mem.u8(setting) != 0 {
                    let limit = e.global::<i32>(MAX_DECAL_COUNT);
                    e.call(PRINT_LINE, &args![DECAL_LIMIT_MESSAGE, limit]);
                }
            }
        }
    }

    let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
    let parent = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(target))
    );
    if parent == 0 {
        e.set(this, Decal::bFinished, true);
        return false;
    }
    let mut found = 0u32;
    let mut i = 0u32;
    while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(parent)); registers parent).u32() {
        let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(parent), crate::word_as(i))).addr();
        if child != 0
            && engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_bad0, crate::multibound::getters::is_exactly(e, crate::word_as(DECAL_NODE_RTTI), crate::word_as(child)))
        {
            found = child;
            break;
        }
        i += 1;
    }
    let decal_node = if found == 0 {
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let target_parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(target))
        );
        new_object(e, 0xb4, DECAL_NODE_CONSTRUCT, &[target_parent, 0u32])
    } else {
        found
    };
    e.set(this, Decal::pParentNode, Ptr::new(decal_node));
    let decal_node = e.get(this, Decal::pParentNode).addr();

    e.vcall(decal_node, 0x104, &args![this, 1u32]);

    let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
    let translate = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(target))
    )
    .addr();
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(shape), crate::word_as(translate))
    );
    let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
    let rotate = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(target))
    );
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(shape), crate::word_as(rotate)); registers shape, rotate);
    let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
    let scale = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_dae0,
        crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(target))
    );
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(shape), crate::word_as(scale))
    );
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(shape))
    );

    e.with_stack(12, |e, point| {
        let origin_x = e.global::<f32>(ORIGIN_X);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(origin_x), 0u8, 0u8); words point, origin_x, 0u32, 0u32);
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(shape), crate::word_as(point)));
    });
    let object = e.vcall(t, 0x98, &args![]).u32();
    let scene_node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00b5_d9f0, crate::cell_refs::lighting::update_object_lighting(e, crate::word_as(scene_node), crate::word_as(object), 0u8); words scene_node, object, 0u32);

    e.with_stack(4, |e, holder| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(this))
        );
        let node = e.get(this, Decal::pParentNode).addr();
        let member = e.mem.u32(node + 0xac);
        engine_core::typed_call!(crate::havok::FAMILY, 0x0063_1540, crate::havok::unplaced_a_006::ni_pointer_list_push_front(e, crate::word_as(member), crate::word_as(holder)); registers member, holder);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
    });
    typed_call!(crate::magic::FAMILY, 0x0068_b220, crate::magic::effect_updates::bstempeffectsimpledecal_clean_up_memory(e, this); inline);
    e.set(this, Decal::bFinalize, false);
    e.set(this, Decal::bValidDecal, true);
    e.set(this, Decal::bFinished, true);
    true
}

// Typed from 0068c8e0
pub fn bstempeffectsimpledecal_update(e: &mut Engine, this: Ptr<Decal>, delta: f32) -> bool {
    let t = this.addr();
    let alive = engine_core::typed_call!(crate::magic::FAMILY, 0x006828a0, crate::magic::effect_processing::bs_temp_effect_update(e, crate::word_as(this), crate::word_as(delta)); registers this, delta).bool();
    if alive {
        return alive;
    }
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    if shape.is_null() {
        return alive;
    }
    let age = f64::from(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1b00,
        crate::havok::decal_caster::float_at_10(e, crate::word_as(this))
    ));
    let lifetime = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0048_8d50,
        crate::facegen::keyframe::get_time(e, crate::word_as(this))
    );
    let overshoot = (x87_step(age) - lifetime).single();
    let zero: f64 = e.global(ZERO);
    let one: f64 = e.global(ONE);
    if overshoot as f64 >= zero && overshoot as f64 <= one {
        let alpha = ((x87_step(1.0f64) - overshoot as f64) / one).single();
        let property_type = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_f350,
            crate::cell_refs::fields::bipedanim_return_constant_2(e)
        );
        let shape = ni_pointer_get(e, t + Decal::sp3D.off);
        let property = e
            .call(NODE_GET_PROPERTY, &args![shape, property_type])
            .u32();
        if property != 0 {
            let current = engine_core::typed_call!(crate::forms::FAMILY, 0x0059_8040, crate::forms::media::level_float(e, crate::word_as(property)); registers property).f64();
            if alpha as f64 != current {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_c9f0,
                    crate::magic::lifecycle::bstempeffectsimpledecal_update_mark_changed(
                        e,
                        crate::word_as(Ptr::<()>::new(property)),
                        crate::word_as(alpha)
                    )
                );
            }
        }
        return true;
    }
    let shape = ni_pointer_get(e, t + Decal::sp3D.off);
    let parent = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(shape))
    );
    if parent != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e560,
            crate::dispatch::decal_node::detach_with_holder(
                e,
                crate::word_as(parent),
                crate::word_as(this)
            )
        );
    }
    alive
}

// Typed from 0068ca10
pub fn bstempeffectsimpledecal_create_tri_shape(e: &mut Engine, data: Ptr) -> Ptr {
    Ptr::new(new_object(e, 0xc4, TRI_SHAPE_CONSTRUCT, &[data.addr()]))
}

// Typed from 0068ca90
pub fn bstempeffectsimpledecal_create_tri_data(e: &mut Engine, this: Ptr<Decal>) -> Ptr {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x58u32)
    );
    if memory == 0 {
        return Ptr::NULL;
    }
    let vertex_count = crate::crt::low_half(e.get(this, Decal::iDecalVertexCount) as u32) as u32;
    let vertices = e.get(this, Decal::pFinalVertexArray);
    let normals = e.get(this, Decal::pFinalNormalArray);
    let colors = e.get(this, Decal::pFinalColorArray);
    let texcoords = e.get(this, Decal::pFinalTexcoordArray);
    let triangle_count =
        crate::crt::low_half(e.get(this, Decal::iDecalTriangleCount) as u32) as u32;
    let indices = e.get(this, Decal::pFinalIndexArray);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b630, crate::nimain::tri_shape_data::construct_with_arrays(e, crate::word_as(memory), crate::word_as(vertex_count), crate::word_as(vertices), crate::word_as(normals), crate::word_as(colors), crate::word_as(texcoords), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(triangle_count), crate::word_as(indices)); registers memory, vertex_count, vertices, normals, colors, texcoords, 1u32, 0u32, triangle_count, indices)
    .ptr()
}

// Typed from 0068d230
pub fn bstempeffectsimpledecal_clip_mesh(e: &mut Engine, this: Ptr<Decal>, geometry: Ptr) {
    let t = this.addr();
    let vertices = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ec60,
        crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(geometry))
    );
    let normals = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8030,
        crate::forms::operations::bgssceneinfo_query_offset(e, crate::word_as(geometry))
    );
    let strip_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .addr();
    if vertices != 0 && normals == 0 {
        let holder = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(geometry))
        );
        let name = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
        );
        e.call(PRINT_LINE, &args![NO_NORMALS_MESSAGE, name]);
        return;
    }
    if strip_data == 0 {
        return;
    }
    let mut frame = Frame::new(e, 0x300);
    let polygon_vertices = frame.take(0x6c);
    let polygon_normals = frame.take(0x6c);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(polygon_vertices),
            12u32,
            crate::word_as(9i32),
            crate::word_as(EMPTY_CONSTRUCTOR)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(polygon_normals),
            12u32,
            crate::word_as(9i32),
            crate::word_as(EMPTY_CONSTRUCTOR)
        )
    );

    let polygon_indices = frame.take(0x24);
    let edge_first = frame.take(12);
    let edge_second = frame.take(12);
    let cross = frame.take(12);
    let count = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1ff0,
        crate::cell_refs::methods::bgsdecalmanager_query_object_of_node(
            e,
            crate::word_as(geometry)
        )
    ) as i32;
    let strip = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00a7_5f10,
        crate::draw::shapes::strip_lists(e, crate::word_as(strip_data))
    );
    let mut i = 0i32;
    while i < count {
        let first = e.mem.u16(strip + 2 * i as u32) as u32;
        let second = e.mem.u16(strip + 2 * i as u32 + 2) as u32;
        let third = e.mem.u16(strip + 2 * i as u32 + 4) as u32;
        if first != second && first != third && second != third {
            let (a, b, c) = if i % 2 == 0 {
                (first, second, third)
            } else {
                (second, first, third)
            };
            let point_a = vertices + a * 12;
            let point_b = vertices + b * 12;
            let point_c = vertices + c * 12;
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(point_b),
                    crate::word_as(edge_first),
                    crate::word_as(point_a)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(point_c),
                    crate::word_as(edge_second),
                    crate::word_as(point_a)
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3800, crate::forms::impact_records::compute_cross_product(e, crate::word_as(edge_first), crate::word_as(cross), crate::word_as(edge_second)); registers edge_first, cross, edge_second);
            let facing = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, t + Decal::pDecalNormal.off, cross)
            )
            .into_ret()
            .f64();
            let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(cross)); registers cross).f64();
            let limit = e.global::<f32>(CLIP_ANGLE_LIMIT);
            if length * (limit as f64) < facing {
                e.mem.set_u32(polygon_indices, a);
                e.mem.set_u32(polygon_indices + 4, b);
                e.mem.set_u32(polygon_indices + 8, c);
                crate::dispatch::copy_words(e, point_a, polygon_vertices, 3);
                crate::dispatch::copy_words(e, point_b, polygon_vertices + 12, 3);
                crate::dispatch::copy_words(e, point_c, polygon_vertices + 24, 3);
                crate::dispatch::copy_words(e, normals + a * 12, polygon_normals, 3);
                crate::dispatch::copy_words(e, normals + b * 12, polygon_normals + 12, 3);
                crate::dispatch::copy_words(e, normals + c * 12, polygon_normals + 24, 3);
                let clipped = typed_call!(crate::magic::FAMILY, 0x0068_d660, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon(e,
                    this,
                    3,
                    Ptr::new(polygon_indices),
                    Ptr::new(polygon_vertices),
                    Ptr::new(polygon_normals),
                    Ptr::new(polygon_indices),
                    Ptr::new(polygon_vertices),
                    Ptr::new(polygon_normals)); inline);
                if clipped != 0
                    && !{
                        let parameters = args![
                            this,
                            clipped,
                            Ptr::<()>::new(polygon_indices),
                            Ptr::<()>::new(polygon_vertices),
                            Ptr::<()>::new(polygon_normals)
                        ];
                        e.inline_helper().call(0x0068_cb60, &parameters).bool()
                    }
                {
                    break;
                }
            }
        }
        i += 1;
    }
    frame.release(e);
}

// Typed from 0068d660
#[allow(clippy::too_many_arguments)]
pub fn bstempeffectsimpledecal_clip_polygon(
    e: &mut Engine,
    this: Ptr<Decal>,
    count: i32,
    indices_in: Ptr,
    vertices_in: Ptr,
    normals_in: Ptr,
    indices_out: Ptr,
    vertices_out: Ptr,
    normals_out: Ptr,
) -> i32 {
    let planes = this.addr() + Decal::pClippingPlanes.off;
    let mut frame = Frame::new(e, 0x200);
    let temp_vertices = frame.take(0x6c);
    let temp_normals = frame.take(0x6c);
    let temp_indices = frame.take(0x24);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(temp_vertices),
            12u32,
            crate::word_as(9i32),
            crate::word_as(EMPTY_CONSTRUCTOR)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(temp_normals),
            12u32,
            crate::word_as(9i32),
            crate::word_as(EMPTY_CONSTRUCTOR)
        )
    );
    let (ti, tv, tn) = (
        Ptr::new(temp_indices),
        Ptr::new(temp_vertices),
        Ptr::new(temp_normals),
    );
    let mut result = typed_call!(crate::magic::FAMILY, 0x0068_d820, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(e,
        Ptr::new(planes),
        count,
        indices_in,
        vertices_in,
        normals_in,
        ti,
        tv,
        tn); inline);
    if result != 0 {
        result = typed_call!(crate::magic::FAMILY, 0x0068_d820, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(e,
            Ptr::new(planes + 0x10),
            result,
            ti,
            tv,
            tn,
            indices_out,
            vertices_out,
            normals_out); inline);
        if result != 0 {
            result = typed_call!(crate::magic::FAMILY, 0x0068_d820, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(e,
                Ptr::new(planes + 0x20),
                result,
                indices_out,
                vertices_out,
                normals_out,
                ti,
                tv,
                tn); inline);
            if result != 0 {
                result = typed_call!(crate::magic::FAMILY, 0x0068_d820, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(e,
                    Ptr::new(planes + 0x30),
                    result,
                    ti,
                    tv,
                    tn,
                    indices_out,
                    vertices_out,
                    normals_out); inline);
                if result != 0 {
                    result = typed_call!(crate::magic::FAMILY, 0x0068_d820, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(e,
                        Ptr::new(planes + 0x50),
                        result,
                        indices_out,
                        vertices_out,
                        normals_out,
                        ti,
                        tv,
                        tn); inline);
                    if result != 0 {
                        result = typed_call!(crate::magic::FAMILY, 0x0068_d820, crate::magic::effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(e,
                            Ptr::new(planes + 0x40),
                            result,
                            ti,
                            tv,
                            tn,
                            indices_out,
                            vertices_out,
                            normals_out); inline);
                    }
                }
            }
        }
    }
    frame.release(e);
    result
}

// Typed from 0068d820
#[allow(clippy::too_many_arguments)]
pub fn bstempeffectsimpledecal_clip_polygon_against_plane(
    e: &mut Engine,
    plane: Ptr,
    count: i32,
    indices_in: Ptr,
    vertices_in: Ptr,
    normals_in: Ptr,
    indices_out: Ptr,
    vertices_out: Ptr,
    normals_out: Ptr,
) -> i32 {
    let mut behind = vec![false; count.max(0) as usize];
    let mut behind_count = 0;
    for (i, flag) in (0u32..).zip(behind.iter_mut()) {
        let side = typed_call!(
            leaf::FAMILY,
            0x0049_da80,
            leaf::plane_side(e, plane, vertices_in.addr() + 12 * i)
        )
        .into_ret()
        .i32();
        if side == 2 {
            *flag = true;
            behind_count += 1;
        }
    }
    if behind_count == count {
        return 0;
    }
    let mut written = 0u32;
    for i in 0..count {
        let previous = if i != 0 { i - 1 } else { count - 1 };
        let current_behind = behind[i as usize];
        let previous_behind = behind[previous as usize];
        if current_behind {
            if !previous_behind {
                let tolerant = true;
                add_crossing_point(
                    e,
                    plane,
                    previous as u32,
                    i as u32,
                    tolerant,
                    (vertices_in, normals_in),
                    (indices_out, vertices_out, normals_out),
                    written,
                );
                written += 1;
            }
        } else {
            if previous_behind {
                add_crossing_point(
                    e,
                    plane,
                    i as u32,
                    previous as u32,
                    false,
                    (vertices_in, normals_in),
                    (indices_out, vertices_out, normals_out),
                    written,
                );
                written += 1;
            }
            let index = e.mem.u32(indices_in.addr() + 4 * i as u32);
            e.mem.set_u32(indices_out.addr() + 4 * written, index);
            crate::dispatch::copy_words(
                e,
                vertices_in.addr() + 12 * i as u32,
                vertices_out.addr() + 12 * written,
                3,
            );
            crate::dispatch::copy_words(
                e,
                normals_in.addr() + 12 * i as u32,
                normals_out.addr() + 12 * written,
                3,
            );
            written += 1;
        }
    }
    written as i32
}

// Typed from 0068de30
pub fn poll_occlusion_query(e: &mut Engine, this: Ptr<Decal>) -> bool {
    let query = e.get(this, Decal::pOcclusionQuery);
    let result = this.addr() + Decal::iCurrentOcclusionResult.off;
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_edf0,
        crate::multibound::portals::query_status(
            e,
            crate::word_as(query),
            crate::word_as(result),
            crate::word_as(0u32)
        )
    ) == 0
    {
        return false;
    }
    let query = e.get(this, Decal::pOcclusionQuery);
    if !query.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4410,
            crate::cell_refs::destroy::scalar_deleting_destructor_9(e, crate::word_as(query), 1u32)
        );
    }
    e.set(this, Decal::pOcclusionQuery, Ptr::NULL);
    true
}

// Typed from 0068dea0
pub fn bstempeffectsimpledecal_create_debug_box(
    e: &mut Engine,
    this: Ptr<Decal>,
    color: Ptr,
    flag: bool,
) {
    let t = this.addr();
    if ni_pointer_get(e, DEBUG_DECAL_BOX).is_null() {
        e.with_stack(0x5d4, |e, stream| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_cfd0,
                crate::cell_refs::methods::ni_stream_construct(e, crate::word_as(stream))
            );
            let loaded = engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c3_a8a0,
                crate::nimain::bs_stream::load(
                    e,
                    crate::word_as(stream),
                    crate::word_as(DEBUG_BOX_PATH),
                    0
                )
            ) != 0;
            if loaded {
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_b1e0,
                    crate::cell_refs::methods::modelloader_address_of_offset(
                        e,
                        crate::word_as(stream)
                    )
                ) == 1
                {
                    let root = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_b200,
                        crate::cell_refs::components::modelloader_get_offset(
                            e,
                            crate::word_as(stream),
                            0u32
                        )
                    )
                    .addr();
                    ni_pointer_assign(e, DEBUG_DECAL_BOX, Ptr::new(root));
                }
                e.with_stack(4, |e, name| {
                    let text = e
                        .call(FIXED_STRING_CONSTRUCT, &args![name, DEBUG_BOX_NAME])
                        .u32();
                    let debug_box = ni_pointer_get(e, DEBUG_DECAL_BOX);
                    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(debug_box), crate::word_as(text)); registers debug_box, text);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_81b0,
                        crate::cell_refs::operations::fixed_string_destruct(
                            e,
                            crate::word_as(name)
                        )
                    );
                });
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_d090,
                crate::cell_refs::operations::bs_stream_destructor(e, crate::word_as(stream))
            );
        });
    }
    if ni_pointer_get(e, DEBUG_DECAL_BOX).is_null() {
        return;
    }
    let mut frame = Frame::new(e, 0x400);
    let copy = frame.take(4);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(copy), engine_core::Ptr::new(0))
    );
    let debug_box = ni_pointer_get(e, DEBUG_DECAL_BOX);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d510, crate::nimain::object::create_deep_copy(e, crate::word_as(debug_box), crate::word_as(copy)); registers debug_box, copy);
    let root = ni_pointer_get(e, copy).addr();
    let name = frame.take(4);
    let text = e
        .call(FIXED_STRING_CONSTRUCT, &args![name, DEBUG_BOX_SHAPE_NAME])
        .u32();

    let shape = e.vcall(root, 0x9c, &args![text]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_bc10,
        crate::env::collision::remove_havok(e, crate::word_as(root))
    );
    let vertices = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ec60,
        crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(shape))
    );
    let colors = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8050,
        crate::forms::operations::bgssceneinfo_get_offset(e, crate::word_as(shape))
    );
    let width = e.get(this, Decal::fWidth);
    let height = e.get(this, Decal::fHeight);
    let depth = e.get(this, Decal::fDepth);
    let mut i = 0u32;
    while (i as i32)
        < engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6650,
            crate::forms::unplaced_members::member_fatigue(e, crate::word_as(shape))
        ) as i32
    {
        let x = e.mem.f32(vertices + 12 * i);
        e.mem.set_f32(
            vertices + 12 * i,
            crate::native::to_float(x as f64 * width as f64),
        );
        let y = e.mem.f32(vertices + 12 * i + 4);
        e.mem.set_f32(
            vertices + 12 * i + 4,
            crate::native::to_float(y as f64 * height as f64),
        );
        let z = e.mem.f32(vertices + 12 * i + 8);
        e.mem.set_f32(
            vertices + 12 * i + 8,
            ((x87_step(depth as f64) + depth as f64) * z as f64).single(),
        );
        crate::dispatch::copy_words(e, color.addr(), colors + 16 * i, 4);
        i += 1;
    }
    let tolerance = e.global::<f32>(DEBUG_PLANE_TOLERANCE);
    let normal = t + Decal::pDecalNormal.off;
    for component in 0..3u32 {
        let value = e.mem.f32(normal + 4 * component);
        if engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0040_eb10,
            engine_core::typed::shared::approx_equal(
                e,
                crate::word_as(value),
                crate::word_as(0.0f32),
                crate::word_as(tolerance)
            )
        ) {
            e.mem.set_f32(normal + 4 * component, 0.0);
        }
    }
    let direction = frame.take(12);
    crate::dispatch::copy_words(e, normal, direction, 3);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(direction),
            crate::word_as(ZERO_POINT)
        )
    ) {
        crate::dispatch::copy_words(e, t + Decal::pVector.off, direction, 3);
        let matrix = frame.take(36);
        construct_empty(e, matrix);
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let rotation = if e.get(this, Decal::bModelSpace) {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(target))
            )
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(target))
            )
        };
        crate::dispatch::copy_words(e, rotation, matrix, 9);
        let inverse = frame.take(36);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(e, crate::word_as(matrix), crate::word_as(inverse))
        );
        let rotated = frame.take(12);
        let result = e
            .call(MATRIX_TRANSFORM_POINT, &args![inverse, rotated, direction])
            .u32();
        crate::dispatch::copy_words(e, result, direction, 3);
    }
    let rotation = frame.take(36);
    let (dx, dy, dz) = (
        e.mem.u32(direction),
        e.mem.u32(direction + 4),
        e.mem.u32(direction + 8),
    );
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b8a0,
        crate::geometry::utilities::rotation_transposed(
            e,
            crate::word_as(rotation),
            crate::word_as(dx),
            crate::word_as(dy),
            crate::word_as(dz)
        )
    );
    let turn = frame.take(36);
    construct_empty(e, turn);
    let angle = e.get(this, Decal::fRotation);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(turn),
            crate::word_as(-angle)
        )
    );
    if e.get(this, Decal::bModelSpace) {
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let translate = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(target))
        )
        .addr();
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(root),
                crate::word_as(translate)
            )
        );
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let rotate = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(target))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(root), crate::word_as(rotate)); registers root, rotate);
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let scale = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_dae0,
            crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(target))
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(root), crate::word_as(scale))
        );
        let turned = frame.take(36);
        let result = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(rotation),
                crate::word_as(turned),
                crate::word_as(turn)
            )
        )
        .addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(shape), crate::word_as(result)); registers shape, result);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(shape),
                crate::word_as(t + Decal::pDecalCenter.off)
            )
        );
    } else {
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let world = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(target))
        );
        let first = frame.take(36);
        let step = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(world),
                crate::word_as(first),
                crate::word_as(rotation)
            )
        )
        .addr();
        let second = frame.take(36);
        let result = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(step),
                crate::word_as(second),
                crate::word_as(turn)
            )
        )
        .addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(shape), crate::word_as(result)); registers shape, result);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(shape),
                crate::word_as(t + Decal::pOrigin.off)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_e740,
        crate::dispatch::forward::bstempeffectsimpledecal_forward_to_member_property_list_clear(
            e,
            crate::word_as(Ptr::<()>::new(root))
        )
    );

    let alpha = new_object(e, 0x1c, ALPHA_PROPERTY_CONSTRUCT, &[]);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(alpha), 1u8); words alpha, 1u32);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(root), crate::word_as(alpha)); registers root, alpha);
    let no_lighting = new_object(e, 0x80, NO_LIGHTING_PROPERTY_CONSTRUCT, &[]);
    if flag {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(no_lighting), crate::word_as(0x30u32), crate::word_as(1u32)); registers no_lighting, 0x30u32, 1u32);
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00439410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(shape), crate::word_as(no_lighting)); registers shape, no_lighting);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(shape), crate::word_as(0u32), crate::word_as(0u32)); words shape, 0u32, 0u32);
    let lifetime = e.global::<f32>(DEBUG_BOX_LIFETIME);
    if e.get(this, Decal::bModelSpace) {
        let holder = new_object(e, 0xb0, DEBUG_HOLDER_CONSTRUCT, &[lifetime.to_bits()]);
        e.vcall(holder, 0xdc, &args![root, 1u32]);
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(target))
        );
        e.vcall(parent, 0xdc, &args![holder, 1u32]);
    } else {
        let tes = e.global::<u32>(TES_SINGLETON);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(root),
                crate::word_as(lifetime)
            )
        );
    }
    let parent = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(root))
    );
    e.vcall(parent, 0xbc, &args![]);
    let point = frame.take(12);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), 0.0f32, 0u8, 0u8); words point, 0.0f32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(root), crate::word_as(point))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(copy))
    );
    frame.release(e);
}

// Typed from 0068e760
pub fn bstempeffectsimpledecal_resize_data_arrays(e: &mut Engine, this: Ptr<Decal>) {
    let manager = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
    let vertex_count = e.get(this, Decal::iDecalVertexCount) as u32;
    for (temporary, permanent, element_size, constructor) in [
        (
            Decal::pTempVertexArray,
            Decal::pFinalVertexArray,
            12u32,
            EMPTY_CONSTRUCTOR,
        ),
        (
            Decal::pTempNormalArray,
            Decal::pFinalNormalArray,
            12,
            EMPTY_CONSTRUCTOR,
        ),
        (
            Decal::pTempTexcoordArray,
            Decal::pFinalTexcoordArray,
            8,
            EMPTY_CONSTRUCTOR,
        ),
        (
            Decal::pTempColorArray,
            Decal::pFinalColorArray,
            16,
            COLOR_ELEMENT_CONSTRUCTOR,
        ),
    ] {
        let bytes = vertex_count.saturating_mul(element_size);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .addr();
        let block = if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(element_size),
                    crate::word_as(vertex_count),
                    crate::word_as(constructor)
                )
            );
            block
        };
        e.set(this, permanent, Ptr::new(block));
        let source = e.get(this, temporary);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(block),
                crate::word_as(source),
                crate::word_as(vertex_count.wrapping_mul(element_size))
            )
        );
        e.call(SCRAP_DEALLOCATE, &args![heap, source]);
        e.set(this, temporary, Ptr::NULL);
    }
    let triangle_count = e.get(this, Decal::iDecalTriangleCount) as u32;
    let indices = e
        .call(MEMORY_ALLOCATE, &args![triangle_count.wrapping_mul(6)])
        .ptr();
    e.set(this, Decal::pFinalIndexArray, indices);
    let source = e.get(this, Decal::pTempIndexArray);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(indices),
            crate::word_as(source),
            crate::word_as(triangle_count.wrapping_mul(6))
        )
    );
    e.call(SCRAP_DEALLOCATE, &args![heap, source]);
    e.set(this, Decal::pTempIndexArray, Ptr::NULL);
}

// Typed from 0081c950
pub fn magic_model_hit_effect_init(e: &mut Engine, this: Ptr<MagicModelHitEffect>) -> bool {
    let base = this.addr();
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
    ) != 0
    {
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        let age = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_9130,
            crate::pathing::search::second_float(e, crate::word_as(effect))
        );
        e.set(this, MagicModelHitEffect::fAge, x87_store32(age));
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        let object = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_f1d0,
            crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
        );
        let has = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_3e60, crate::dispatch::forward::effectitem_forward(e, crate::word_as(object), 0x400u32); registers object, 0x400u32).u8() != 0;
        e.set(this, MagicModelHitEffect::bFinished, u8::from(!has));
    }
    let target = e.get(this, MagicModelHitEffect::pTarget);
    if target == 0 || e.vcall(target, 0x1d0, &args![]).u32() == 0 {
        return false;
    }
    let player = e.mem.u32(MODEL_PLAYER);
    if e.get(this, MagicModelHitEffect::pTarget) == player {
        let third_person = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        );
        e.set(this, MagicModelHitEffect::b3rdPerson, third_person);
    }
    let name = e.get(this, MagicModelHitEffect::pFilename);
    if name == 0 || e.mem.i8(name) == 0 {
        return false;
    }
    let loader = e.mem.u32(MODEL_MODEL_LOADER);
    let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(name),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, name, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    if model != 0 {
        let root = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(model))
        )
        .addr();
        let manager = e
            .call(CONTROLLER_MANAGER, &args![LOOKUP_ARGUMENT, root])
            .u32();
        if manager != 0 && hit_effect_sequence(e, manager) == 0 {
            return false;
        }
    }
    let name = e.get(this, MagicModelHitEffect::pFilename);
    let clone = engine_core::typed_call!(crate::magic::FAMILY, 0x0081e460, crate::magic::effect_processing::magic_projectile_clone3_d_ov2(e, crate::word_as(name)); registers name).u32();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x30),
            crate::word_as(clone)
        )
    );
    let loader = e.mem.u32(MODEL_MODEL_LOADER);
    let name = e.get(this, MagicModelHitEffect::pFilename);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_5300,
        crate::cell_refs::reference_updates::model_loader_release_model(
            e,
            crate::word_as(loader),
            crate::word_as(name),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    ; words loader, name, 0u32, 1u32);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x30)) == 0 {
        return false;
    }
    let target = e.get(this, MagicModelHitEffect::pTarget);
    if e.vcall(target, 0x1d0, &args![]).u32() == 0 {
        return false;
    }
    e.vcall(base, 0xcc, &args![]);
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x30));
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b500,
        crate::geometry::utilities::selective_update(e, crate::word_as(object))
    );
    let milliseconds = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(MODEL_TIMER))
    );
    let thousand = f64::from_bits(e.mem.u64(MODEL_THOUSAND));
    let seconds = x87_store32(x87_div(f64::from(milliseconds), thousand));
    e.with_stack(0xc, |e, block| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(block), crate::word_as(x87_quiet_bits(seconds)), 1u8, 0u8); words block, x87_quiet_bits(seconds), 1u32, 0u32);
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x30));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(object), crate::word_as(block)));
    });
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x30));
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(object))
    )
    .addr();
    let manager = e
        .call(CONTROLLER_MANAGER, &args![LOOKUP_ARGUMENT, root])
        .u32();
    if manager == 0 {
        return false;
    }
    let sequence = hit_effect_sequence(e, manager);
    if sequence == 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), 0.0f32)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 0u8, 1.0f32, 0.0f32, 0u32); words manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0047_aa40, crate::game_update::cell_frame::manager_set_active(e, crate::word_as(manager), 1u8); words manager, 1u32);
    let age = x87_load32(e.get(this, MagicModelHitEffect::fAge));
    let zero = f64::from_bits(e.mem.u64(MODEL_ZERO));

    if age > zero {
        let age = x87_quiet_bits(e.get(this, MagicModelHitEffect::fAge));
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_28b0, crate::animation::sequence_update::set_phase(e, crate::word_as(sequence), crate::word_as(age), 0u8); words sequence, age, 0u32);
    }
    true
}

// Typed from 0081f350
pub fn magic_shader_hit_effect_magic_shader_hit_effect(
    e: &mut Engine,
    this: Ptr<MagicShaderHitEffect>,
    first: u32,
    effect: u32,
) -> Ptr<MagicShaderHitEffect> {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_b700,
        crate::magic::methods::magic_hit_effect_constructor(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(base, MAGIC_SHADER_HIT_EFFECT_VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2530,
        crate::magic::lifecycle::magicshaderhiteffect_construct(
            e,
            crate::word_as(Ptr::<()>::new(base.wrapping_add(PARTICLE_PROPERTY_ARRAY)))
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(PARTICLE_NODE)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2580,
        crate::magic::lifecycle::magicshaderhiteffect_construct_2(
            e,
            crate::word_as(Ptr::<()>::new(base.wrapping_add(ADD_ON_OBJECTS)))
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(TEX_EFFECT_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, MagicShaderHitEffect::pEffectData, 0);
    let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect));
    let setting = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_a300,
        crate::magic::effect_updates::magic_item_get_av_effect(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    );
    let shader = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7820,
        crate::magic::effect_setting::effect_shader(e, crate::word_as(setting))
    );
    e.set(this, MagicShaderHitEffect::pEffectData, shader);
    e.set(this, MagicShaderHitEffect::fAlphaTimer, 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(TEX_EFFECT_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(PARTICLE_NODE)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, MagicShaderHitEffect::bWeaponEnchantment, 0);
    e.set(this, MagicShaderHitEffect::pWornObject, 0);
    e.set(this, MagicShaderHitEffect::fAddonAlpha, 1.0f32.to_bits());
    e.set(this, MagicShaderHitEffect::fAddonScale, 1.0f32.to_bits());
    let player = e.mem.u32(PLAYER);
    if e.get(this, MagicShaderHitEffect::pTarget) == player {
        let has_node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32)
            != 0;
        let third_person = has_node
            && {
                let player = e.mem.u32(PLAYER);
                let node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
                !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0045_6610,
                    crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
                )
            };
        e.set(
            this,
            MagicShaderHitEffect::b3rdPerson,
            u8::from(third_person),
        );
    } else {
        e.set(this, MagicShaderHitEffect::b3rdPerson, 0);
    }
    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
    walk_addon_models(e, shader, |e, loader, name| {
        load_model(e, loader, name);
    });
    this
}

// Typed from 0081f770
pub fn magic_shader_hit_effect_destructor(e: &mut Engine, this: Ptr<MagicShaderHitEffect>) {
    let base = this.addr();
    let particles = base.wrapping_add(PARTICLE_PROPERTY_ARRAY);
    let objects = base.wrapping_add(ADD_ON_OBJECTS);
    let particle_node = base.wrapping_add(PARTICLE_NODE);
    let tex_effect_data = base.wrapping_add(TEX_EFFECT_DATA);
    e.mem.set_u32(base, MAGIC_SHADER_HIT_EFFECT_VTABLE);
    let id_is_zero = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == 0;
    let not_player = e.get(this, MagicShaderHitEffect::pTarget) != e.mem.u32(PLAYER);
    if id_is_zero && not_player {
        e.set(this, MagicShaderHitEffect::pTarget, 0);
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, tex_effect_data)
    ) != 0
    {
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        if target == e.mem.u32(PLAYER) {
            for third_person in [1u32, 0] {
                let player = e.mem.u32(PLAYER);
                let node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(third_person)); words player, third_person);
                if node != 0 {
                    stop_texture_shader(e, this, node);
                }
            }
        } else if target != 0 {
            let node = e.vcall(target, 0x1d0, &args![]).u32();
            if node != 0 {
                stop_texture_shader(e, this, node);
            }
        }
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_aa80,
        crate::forms::fallout_shared::word_differs(e, crate::word_as(particle_node), 0u32)
    ) {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(
                    e,
                    crate::word_as(particles),
                    crate::word_as(index)
                )
            );
            let property = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node));
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0050_7810,
                crate::dispatch::forward::tes_effect_shader_stop_particle_shader(
                    e,
                    crate::word_as(shader),
                    crate::word_as(node),
                    crate::word_as(property)
                )
            );
            index += 1;
        }
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, objects)) != 0 {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, objects)) {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(objects), crate::word_as(index))
            );
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
            ) != 0
            {
                let parent = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
                );
                e.vcall(parent, 0xe8, &args![object]);
            }
            index += 1;
        }
    }
    engine_core::typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, crate::word_as(Ptr::<()>::new(particles)), crate::word_as(1u8)); words Ptr::<()>::new(particles), 1u8);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_aa80,
        crate::forms::fallout_shared::word_differs(e, crate::word_as(particle_node), 0u32)
    ) {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node));
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_9d00,
            crate::scene::passes::attach_parent(e, crate::word_as(node), engine_core::Ptr::new(0))
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(particle_node),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(tex_effect_data),
            engine_core::Ptr::new(0)
        )
    );
    if e.get(this, MagicShaderHitEffect::pEffectData) != 0 {
        if e.get(this, MagicShaderHitEffect::pTarget) != 0 {
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            let fire = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, shader))
                == FIRE_SHADER_852FE
                || {
                    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, shader))
                        == FIRE_SHADER_84A51
                };
            if fire {
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                let node = e.vcall(target, 0x1d0, &args![]).u32();
                let audio = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_8570,
                    crate::audio::bsaudio::bs_audio_stop_moving_sounds(
                        e,
                        crate::word_as(audio),
                        crate::word_as(node),
                        crate::word_as(1.0f32.to_bits()),
                        0u32
                    )
                );
            }
        }
        e.with_stack(0x104, |e, buffer| {
            let buffer = buffer.addr();
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            let fill = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_6390,
                crate::forms::fields::tes_effect_shader_member_address_at_158(
                    e,
                    crate::word_as(shader)
                )
            );
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(fill))
            ) != 0
            {
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let fill = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_6390,
                    crate::forms::fields::tes_effect_shader_member_address_at_158(
                        e,
                        crate::word_as(shader)
                    )
                );
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(fill))
                );
                remove_texture_image(e, buffer, name);
            }
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            let texture = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_6370,
                crate::forms::fields::teseffectshader_member_address_at_14c(
                    e,
                    crate::word_as(shader)
                )
            );
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(e, crate::word_as(texture))
            ) != 0
            {
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let texture = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_6370,
                    crate::forms::fields::teseffectshader_member_address_at_14c(
                        e,
                        crate::word_as(shader)
                    )
                );
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
                );
                remove_texture_image(e, buffer, name);
            }
        });
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        walk_addon_models(e, shader, |e, loader, name| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_a5e0,
                crate::cell_refs::tes_p2::fn_0045a5e0(
                    e,
                    crate::word_as(loader),
                    crate::word_as(name)
                )
            );
        });
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(tex_effect_data))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_25b0,
        crate::magic::operations::bs_simple_array_ni_av_object_destructor(
            e,
            crate::word_as(Ptr::<()>::new(objects))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(particle_node))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2560,
        crate::magic::operations::bs_simple_array_particle_shader_property_destructor(
            e,
            crate::word_as(Ptr::<()>::new(particles))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_b7b0,
        crate::magic::operations::magic_hit_effect_destructor(e, crate::word_as(this))
    );
}

// Typed from 0081fc70
pub fn magic_shader_hit_effect_init(e: &mut Engine, this: Ptr<MagicShaderHitEffect>) -> bool {
    let base = this.addr();
    let particles = base.wrapping_add(PARTICLE_PROPERTY_ARRAY);
    let objects = base.wrapping_add(ADD_ON_OBJECTS);
    let particle_node = base.wrapping_add(PARTICLE_NODE);
    let tex_effect_data = base.wrapping_add(TEX_EFFECT_DATA);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
    ) != 0
    {
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        let age = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_9130,
            crate::pathing::search::second_float(e, crate::word_as(effect))
        ))
        .st0;
        e.set(this, MagicShaderHitEffect::fAge, x87_store32(age));
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        let item = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_f1d0,
            crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
        );
        let flagged = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(e, crate::word_as(item), 0x400u32)
        );
        e.set(this, MagicShaderHitEffect::bFinished, u8::from(!flagged));
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_4b80,
            crate::magic::active_effect::fn_00804b80(e, crate::word_as(effect), 0x10u32)
        ) {
            let timer = x87_quiet_bits(e.mem.u32(ALPHA_TIMER));
            e.set(this, MagicShaderHitEffect::fAlphaTimer, timer);
        }
    }
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let at = |offset: u32| frame + offset;
        e.mem.set_u8(at(FRAME_SECOND_FLAG), 0);
        e.mem.set_u8(at(FRAME_FIRST_FLAG), 0);
        e.mem.set_u32(at(FRAME_RADIUS), 0.0f32.to_bits());
        let mut restart = 0u8;
        let player = e.mem.u32(PLAYER);
        if e.get(this, MagicShaderHitEffect::pTarget) == player
            && engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32) != 0
        {
            let player = e.mem.u32(PLAYER);
            let node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
            let third_person = u8::from(!engine_core::typed_call!(crate::forms::FAMILY, 0x0045_6610, crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))));
            let age = x87_load32(e.get(this, MagicShaderHitEffect::fAge));
            let zero: f64 = e.global(ZERO);

            let changed = third_person != e.get(this, MagicShaderHitEffect::b3rdPerson);
            restart = u8::from(age > zero && changed);
            e.set(this, MagicShaderHitEffect::b3rdPerson, third_person);
        }
        e.mem.set_u32(at(FRAME_NODE), 0);
        e.mem.set_u32(at(FRAME_NODE_2), 0);
        typed_call!(crate::magic::FAMILY, 0x0082_0c10, crate::magic::effect_updates::set_player_attachment(e,
            this,
            at(FRAME_FIRST_FLAG),
            at(FRAME_SECOND_FLAG),
            at(FRAME_RADIUS),
            at(FRAME_NODE),
            at(FRAME_NODE_2)); inline);
        if e.mem.u32(at(FRAME_NODE)) == 0
            || e.mem.u32(at(FRAME_NODE_2)) == 0
            || e.get(this, MagicShaderHitEffect::pEffectData) == 0
        {
            return false;
        }
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        let fire = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, shader))
            == FIRE_SHADER_852FE
            || {
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, shader))
                    == FIRE_SHADER_84A51
            };
        if fire {
            let sound = at(FRAME_SOUND);
            let audio = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3a70, crate::game_update::readers::audio(e));
            engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_7550, crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(e, crate::word_as(audio), crate::word_as(sound), crate::word_as(FIRE_SOUND_NAME), 0x12u32));
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            let position = e.vcall(target, 0x1f4, &args![]).u32();
            let x = x87_quiet_bits(e.mem.u32(position));
            let y = x87_quiet_bits(e.mem.u32(position.wrapping_add(4)));
            let z = x87_quiet_bits(e.mem.u32(position.wrapping_add(8)));
            e.call(SOUND_SET_POSITION, &args![sound, x, y, z]);
            e.call(SOUND_SET_VOLUME, &args![sound, 1.0f32.to_bits()]);
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(sound),crate::word_as(1u32)));
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            let node = e.vcall(target, 0x1d0, &args![]).u32();
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8f20, crate::bs_audio::handle::set_object_to_follow(e,crate::word_as(sound),crate::word_as(node)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(sound)));
        }
        let mut attach = true;
        if e.get(this, MagicShaderHitEffect::bWeaponEnchantment) != 0 {
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            if e.vcall(target, 0x100, &args![]).bool()
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
            {
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                let acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
                if e.vcall(acquired, 0x1b0, &args![]).bool() {
                    attach = false;
                }
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                let acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
                if !e.vcall(acquired, 0x454, &args![]).bool() {
                    let player = e.mem.u32(PLAYER);
                    if engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0bf0, crate::magic::fields::magicshaderhiteffect_read_u32_at_6a4(e, crate::word_as(player))) != base {
                        attach = false;
                    }
                }
            }
        }
        let start = attach && {
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            !engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7040, crate::forms::methods::teseffectshader_test_data(e, crate::word_as(shader), 8u32))
        };
        if start {
            if engine_core::typed_call!(crate::scene::FAMILY, 0x0082_2510, crate::scene::frame::word_equals(e, crate::word_as(particle_node), 0u32)) != 0 {
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xacu32));
                let node = if block != 0 {
                    engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e, crate::word_as(block), 0u32)).addr()
                } else {
                    0
                };
                engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(particle_node), crate::word_as(node)));
                let name_slot = at(FRAME_NAME);
                let name = e
                    .call(
                        FIXED_STRING_FROM,
                        &args![name_slot, PARTICLE_NODE_NAME],
                    )
                    .u32();
                let node =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node));
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(name)); registers node, name);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name_slot)));
                let node =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(NODE_ARGUMENT)); registers node, NODE_ARGUMENT);
            }
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) == 0 {
                let fill = at(FRAME_FILL);
                engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(fill), engine_core::Ptr::new(0)));
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_6390, crate::forms::fields::tes_effect_shader_member_address_at_158(e, crate::word_as(shader)));
                if engine_core::typed_call!(crate::forms::FAMILY, 0x0048_cee0, crate::forms::component_parts::string_part_length(e, crate::word_as(texture))) != 0 {
                    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                    let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_6390, crate::forms::fields::tes_effect_shader_member_address_at_158(e, crate::word_as(shader)));
                    let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture)));
                    create_texture_image(e, at(FRAME_PATH_1), name, fill);
                    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                    let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x008d_01e0, crate::ai::run_008cfbc0::speed(e, crate::word_as(shader)))).st0;
                    let first = x87_store32(first);
                    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                    let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_4930, crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(shader)))).st0;
                    let second = x87_store32(second);
                    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(second), crate::word_as(first)))).st0;
                    let total = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, value))).i32();
                    let step = i32::from_ne_bytes(typed_call!(crate::shader::FAMILY, 0x00ba_52d0, crate::shader::effect_passes::element_count(e)).to_ne_bytes());
                    let mut index = 0i32;
                    while index.wrapping_mul(step) < total {
                        let alpha = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAlphaTimer));
                        let texture =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, fill));
                        let node_2 = e.mem.u32(at(FRAME_NODE_2));
                        let node = typed_call!(
                            leaf::FAMILY,
                            0x0055_9450,
                            leaf::word_at_0(e, particle_node)
                        );
                        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                        let property = e
                            .call(
                                START_PARTICLE_SHADER,
                                &args![shader, node, node_2, texture, alpha],
                            )
                            .u32();
                        let pointer = at(FRAME_PARTICLE);
                        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(pointer), crate::word_as(property)));
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_61b0, crate::pathing::ni_pointer_map::array_add(e, crate::word_as(particles), crate::word_as(pointer)));
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer)));
                        index = index.wrapping_add(1);
                    }
                }
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(fill)));
            }
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) {
                let slot = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7ad0, crate::pathing::search::element(e, crate::word_as(particles), crate::word_as(index)));
                let property = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                if e.mem.u8(at(FRAME_SECOND_FLAG)) != 0 {
                    let radius = x87_quiet_bits(e.mem.u32(at(FRAME_RADIUS)));
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0b70, crate::magic::methods::magicshaderhiteffect_initialize_step(e, crate::word_as(property), crate::word_as(radius)));
                }
                if e.get(this, MagicShaderHitEffect::bWeaponEnchantment) != 0 {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0bd0, crate::magic::fields::magicshaderhiteffect_write_u8_at_6c(e, crate::word_as(property), 0u8); words property, 0u32);
                }
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                if target != 0 {
                    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target));
                    let cast = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_43fb, crate::crt::rtti::rt_dyn_cast(e, crate::word_as(form), 0u32, crate::word_as(BOUND_OBJECT_RTTI), crate::word_as(ACTIVATOR_RTTI), 0u32));
                    if e.mem.u8(at(FRAME_FIRST_FLAG)) != 0 || cast != 0 {
                        if e.get(this, MagicShaderHitEffect::pTarget) == e.mem.u32(PLAYER)
                            && e.get(this, MagicShaderHitEffect::b3rdPerson) == 0
                        {
                            engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0bb0, crate::magic::fields::magicshaderhiteffect_write_u32_at_64_2(e, crate::word_as(property)));
                        } else {
                            engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0b90, crate::magic::fields::magicshaderhiteffect_write_u32_at_64_1(e, crate::word_as(property)));
                        }
                    }
                }
                let node_2 = e.mem.u32(at(FRAME_NODE_2));
                engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_8560, crate::shader::particle_data::collect_targets(e, crate::word_as(property), crate::word_as(node_2)));
                if restart != 0 {
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_6e00, crate::shader::particle_data::init(e, crate::word_as(property), crate::word_as(0.0f32.to_bits())));
                    let step: f64 = e.global(UPDATE_STEP);
                    let timer = x87_load32(e.get(this, MagicShaderHitEffect::fAlphaTimer));
                    let earlier = x87_store32(x87_sub(timer, step));
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_7b60, crate::shader::particle_data::update(e, crate::word_as(property), crate::word_as(earlier), crate::word_as(0u32), crate::word_as(1u32)); words property, earlier, 0u32, 1u32);
                    let timer = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAlphaTimer));
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_7b60, crate::shader::particle_data::update(e, crate::word_as(property), crate::word_as(timer), crate::word_as(0u32), crate::word_as(1u32)); words property, timer, 0u32, 1u32);
                }
                index += 1;
            }
            e.vcall(base, 0xcc, &args![]);
        } else if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) != 0
            && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node)) != 0
        {
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) {
                let slot = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7ad0, crate::pathing::search::element(e, crate::word_as(particles), crate::word_as(index)));
                let property = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                let node =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node));
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0050_7810, crate::dispatch::forward::tes_effect_shader_stop_particle_shader(e, crate::word_as(shader), crate::word_as(node), crate::word_as(property)));
                index += 1;
            }
            engine_core::typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, crate::word_as(Ptr::<()>::new(particles)), crate::word_as(1u8)); words Ptr::<()>::new(particles), 1u8);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node)) != 0 {
                let node =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, particle_node));
                engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9d00, crate::scene::passes::attach_parent(e, crate::word_as(node), engine_core::Ptr::new(0)));
            }
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(particle_node), engine_core::Ptr::new(0)));
        }
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        if !engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7040, crate::forms::methods::teseffectshader_test_data(e, crate::word_as(shader), 1u32)) {
            if engine_core::typed_call!(crate::scene::FAMILY, 0x0082_2510, crate::scene::frame::word_equals(e, crate::word_as(tex_effect_data), 0u32)) != 0 {
                let texture_a = at(FRAME_TEXTURE_A);
                engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture_a), engine_core::Ptr::new(0)));
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_6370, crate::forms::fields::teseffectshader_member_address_at_14c(e, crate::word_as(shader)));
                if engine_core::typed_call!(crate::forms::FAMILY, 0x0048_cee0, crate::forms::component_parts::string_part_length(e, crate::word_as(texture))) != 0 {
                    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                    let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_6370, crate::forms::fields::teseffectshader_member_address_at_14c(e, crate::word_as(shader)));
                    let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture)));
                    create_texture_image(e, at(FRAME_PATH_2), name, texture_a);
                }
                let texture_b = at(FRAME_TEXTURE_B);
                engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture_b), engine_core::Ptr::new(0)));
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_63b0, crate::forms::fields::teseffectshader_member_address_at_164(e, crate::word_as(shader)));
                if engine_core::typed_call!(crate::forms::FAMILY, 0x0048_cee0, crate::forms::component_parts::string_part_length(e, crate::word_as(texture))) != 0 {
                    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                    let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_63b0, crate::forms::fields::teseffectshader_member_address_at_164(e, crate::word_as(shader)));
                    let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture)));
                    create_texture_image(e, at(FRAME_PATH_3), name, texture_b);
                }
                let second = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture_b));
                let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture_a));
                let node = e.mem.u32(at(FRAME_NODE));
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let data = e
                    .call(
                        TEXTURE_EFFECT_DATA,
                        &args![shader, node, first, second],
                    )
                    .u32();
                engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(tex_effect_data), crate::word_as(data)));
                if typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, tex_effect_data)
                ) != 0
                {
                    let data = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, tex_effect_data)
                    );
                    let target = e.get(this, MagicShaderHitEffect::pTarget);
                    if typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, data.wrapping_add(0x6c))
                    ) != 0
                        && target != 0
                        && e.vcall(target, 0x100, &args![]).bool()
                    {
                        let target = e.get(this, MagicShaderHitEffect::pTarget);
                        let alpha = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x008c_4850, crate::ai::actor_magic::alpha_mult(e, crate::word_as(target)))).st0;
                        let limit: f64 = e.global(ALPHA_LIMIT);

                        if alpha > limit {
                            let lower = x87_quiet_bits(e.mem.u32(LOWER_ALPHA));
                            let target = e.get(this, MagicShaderHitEffect::pTarget);
                            engine_core::typed_call!(crate::ai::FAMILY, 0x008c_4890, crate::ai::actor_magic::set_alpha_mult(e, crate::word_as(target), crate::word_as(lower)));
                            let target = e.get(this, MagicShaderHitEffect::pTarget);
                            engine_core::typed_call!(crate::ai::FAMILY, 0x008c_4640, crate::ai::actor_magic::update_alpha(e, crate::word_as(target)));
                        }
                    }
                }
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture_b)));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture_a)));
            }
            let data = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, tex_effect_data)
            );
            let node = e.mem.u32(at(FRAME_NODE));
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7b40, crate::forms::effect_shader::start_texture_shader(e, crate::word_as(shader), crate::word_as(node), crate::word_as(data)));
        }
        let first_property = |e: &mut Engine| {
            let slot = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7ad0, crate::pathing::search::element(e, crate::word_as(particles), 0u32));
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
        };
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        if restart == 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, objects)) == 0
            && shader != 0
            && engine_core::typed_call!(crate::ai::FAMILY, 0x005a_29b0, crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(shader))).addr() != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) != 0
            && first_property(e) != 0
        {
            let property = first_property(e);
            let list = engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0b50, crate::magic::fields::magicshaderhiteffect_member_address_at_11c(e, crate::word_as(property)));
            if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(list)); registers list).u32() != 0 {
                let weighted = at(FRAME_WEIGHTED);
                engine_core::typed_call!(crate::magic::FAMILY, 0x0082_2440, crate::magic::operations::magicshaderhiteffect_construct(e, crate::word_as(weighted)));
                let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                let source = engine_core::typed_call!(crate::ai::FAMILY, 0x005a_29b0, crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(shader))).addr();
                let mut node = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_9140, crate::magic::enchantment_item::plus_1c(e, crate::word_as(source)));
                while node != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                {
                    let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let name = e.mem.u32(e.mem.u32(entry).wrapping_add(4));
                    let loader = e.mem.u32(MODEL_LOADER);
                    load_model(e, loader, name);
                    let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let kind = e.mem.u8(e.mem.u32(entry)) as i8 as i32;
                    let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let name = e.mem.u32(e.mem.u32(entry).wrapping_add(4));
                    engine_core::typed_call!(crate::ai::FAMILY, 0x009b_7990, crate::ai::combat_groups::hitdata_update_offset(e, crate::word_as(weighted), crate::word_as(name), crate::word_as(kind)));
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                }
                let property = first_property(e);
                let mut index = 0u32;
                loop {
                    let list = engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0b50, crate::magic::fields::magicshaderhiteffect_member_address_at_11c(e, crate::word_as(property)));
                    if index >= engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(list)); registers list).u32() {
                        break;
                    }
                    let list = engine_core::typed_call!(crate::magic::FAMILY, 0x0082_0b50, crate::magic::fields::magicshaderhiteffect_member_address_at_11c(e, crate::word_as(property)));
                    let element = typed_call!(
                        leaf::FAMILY,
                        0x0087_7a30,
                        leaf::array_element(e, list, index)
                    );
                    let object =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element));
                    if e.vcall(object, 0xc, &args![]).u32() != 0 {
                        let model = at(FRAME_MODEL);
                        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(model), engine_core::Ptr::new(0)));
                        let pick = e
                            .call(WEIGHTED_RANDOM_PICK, &args![weighted])
                            .u32();
                        let loader = e.mem.u32(MODEL_LOADER);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_72a0, crate::cell_refs::model_requests::model_loader_find_model(e, crate::word_as(loader), crate::word_as(pick), crate::word_as(model)); registers loader, pick, model);
                        let found =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model));
                        if found != 0 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(found))).addr() != 0 {
                            let cloning = at(FRAME_CLONING);
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_d050, crate::cell_refs::operations::bipedanim_query_argument(e, crate::word_as(cloning), crate::word_as(1.0f32.to_bits())));
                            let found =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model));
                            let root = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(found))).addr();
                            let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(root), crate::word_as(cloning)); registers root, cloning).u32();
                            if engine_core::typed_call!(crate::ai::FAMILY, 0x008c_7aa0, crate::ai::actor_update::thread_is_special(e)) {
                                let parent = e.vcall(object, 0xc, &args![]).u32();
                                let queue = engine_core::typed_call!(crate::ai::FAMILY, 0x0045_37b0, crate::ai::actor_update::current_object(e));
                                engine_core::typed_call!(crate::task_queue::FAMILY, 0x0087_ac00, crate::task_queue::interface::task_queue_interface_queue_node_attach(e, crate::word_as(queue), crate::word_as(clone), crate::word_as(parent), 1u8, 0u8); words queue, clone, parent, 1u32, 0u32);
                            } else {
                                let parent = e.vcall(object, 0xc, &args![]).u32();
                                e.vcall(parent, 0xdc, &args![clone, 1u32]);
                            }
                            e.set(this, MagicShaderHitEffect::fAddonAlpha, 0.0f32.to_bits());
                            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
                            let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7470, crate::cell_refs::refr_ownership::base_scale(e, crate::word_as(shader)))).st0;
                            let value = x87_store32(value);
                            let factor = x87_quiet_bits(e.mem.u32(ADDON_SCALE));
                            let scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(factor), crate::word_as(value)))).st0;
                            e.set(this, MagicShaderHitEffect::fAddonScale, x87_store32(scale));
                            let scale =
                                x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAddonScale));
                            engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0490, crate::animation::bone::set_scale(e, crate::word_as(clone), crate::word_as(scale)));
                            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(clone)); registers clone);
                            let pointer = at(FRAME_CLONE);
                            engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(pointer), crate::word_as(clone)));
                            engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_61b0, crate::pathing::ni_pointer_map::array_add(e, crate::word_as(objects), crate::word_as(pointer)));
                            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer)));
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_d270, crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(cloning)));
                        }
                        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_c110, crate::magic::operations::invoke_2(e, crate::word_as(model)));
                    }
                    index += 1;
                }
                engine_core::typed_call!(crate::magic::FAMILY, 0x0082_24b0, crate::magic::operations::magicshaderhiteffect_destruct(e, crate::word_as(weighted)));
            }
        }
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, particles)) != 0
            || typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, tex_effect_data)
            ) != 0
    })
}

// Typed from 00820c10
pub fn set_player_attachment(
    e: &mut Engine,
    this: Ptr<MagicShaderHitEffect>,
    first_flag: u32,
    second_flag: u32,
    radius: u32,
    node_out: u32,
    node_out_2: u32,
) {
    let base = this.addr();
    let first_constant = 0u8;
    let second_constant = 0u8;
    let mut node = 0u32;
    let target = e.get(this, MagicShaderHitEffect::pTarget);
    let actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(target),
            0u32,
            crate::word_as(REFERENCE_RTTI),
            crate::word_as(ACTOR_RTTI),
            0u32
        )
    );
    let mut biped = 0u32;
    if actor != 0 {
        if actor != e.mem.u32(PLAYER) {
            biped = e.vcall(actor, 0x1e8, &args![]).u32();
        } else {
            let player = e.mem.u32(PLAYER);
            let uses_this = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_0f80,
                crate::animation::anim_object::player_pointer_at_69c(e, crate::word_as(player))
            )
            .addr()
                != 0
                && {
                    let player = e.mem.u32(PLAYER);
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0082_0bf0,
                        crate::magic::fields::magicshaderhiteffect_read_u32_at_6a4(
                            e,
                            crate::word_as(player)
                        )
                    ) == base
                };

            if !uses_this {
                let not_third_person =
                    u32::from(e.get(this, MagicShaderHitEffect::b3rdPerson) == 0);
                let player = e.mem.u32(PLAYER);
                biped = e
                    .call(PLAYER_GET_BIPED, &args![player, not_third_person])
                    .u32();
            }
        }
    }
    if e.get(this, MagicShaderHitEffect::bWeaponEnchantment) != 0 || first_constant != 0 {
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        if target != 0 && e.vcall(target, 0x100, &args![]).bool() {
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            let acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            if acquired != 0 {
                e.vcall(acquired, 0x148, &args![]);
            }
        }
    } else if second_constant != 0 {
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(this))
        );
        let process = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(effect),
                0u32,
                crate::word_as(ACTIVE_EFFECT_RTTI),
                crate::word_as(ATTACHMENT_EFFECT_RTTI),
                0u32
            )
        );
        if process != 0 {
            let location = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0067_33e0,
                crate::multibound::getters::word_at_48(e, crate::word_as(process))
            );
            if location != 0 {
                let worn = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, location));
                e.set(this, MagicShaderHitEffect::pWornObject, worn);
            }
        }
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        if target != 0
            && e.vcall(target, 0x100, &args![]).bool()
            && e.get(this, MagicShaderHitEffect::pWornObject) != 0
            && biped != 0
        {
            let worn = e.get(this, MagicShaderHitEffect::pWornObject);
            let slot = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_af30,
                crate::cell_refs::reference_updates::bipedanim_get_slot_count(
                    e,
                    crate::word_as(biped),
                    crate::word_as(worn)
                )
            ))
            .u32();
            if slot != 0 {
                node = e.mem.u32(slot.wrapping_add(8));
            }
        }
    } else {
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        if target != 0 {
            node = e.vcall(target, 0x1d0, &args![]).u32();
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            if e.vcall(target, 0x100, &args![]).bool() {
                if e.get(this, MagicShaderHitEffect::pTarget) == e.mem.u32(PLAYER) {
                    let not_third_person =
                        u32::from(e.get(this, MagicShaderHitEffect::b3rdPerson) == 0);
                    let player = e.mem.u32(PLAYER);
                    node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(not_third_person)); words player, not_third_person);
                }
                e.mem.set_u8(first_flag, 1);
            } else {
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target));
                let cast = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        0u32,
                        crate::word_as(BOUND_OBJECT_RTTI),
                        crate::word_as(WEAPON_FORM_RTTI),
                        0u32
                    )
                );
                if cast != 0 && node != 0 {
                    e.mem.set_u8(second_flag, 1);
                    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
                    let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x0084_d030,
                        crate::scripts::run::float_at_c(e, crate::word_as(bound))
                    ))
                    .st0;
                    let zero: f64 = e.global(ZERO);

                    if size <= zero {
                        e.with_stack(0xc, |e, origin| {
                            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(origin), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words origin, 0.0f32.to_bits(), 0u32, 0u32);
                            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(origin)));
                        });
                    }
                    let camera = engine_core::typed_call!(
                        crate::draw::FAMILY,
                        0x0045_bb80,
                        crate::draw::packet::world_translate(e, crate::word_as(node))
                    );
                    let distance = e.with_stack(0xc, |e, offset| {
                        let bound =
                            typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
                        let centre =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x0043_9ef0,
                            crate::pathing::point::subtract(
                                e,
                                crate::word_as(centre),
                                crate::word_as(offset),
                                crate::word_as(camera)
                            )
                        );
                        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x0045_7990,
                            crate::pathing::point::length(e, crate::word_as(offset))
                        ))
                        .st0
                    });
                    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
                    let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x0084_d030,
                        crate::scripts::run::float_at_c(e, crate::word_as(bound))
                    ))
                    .st0;
                    e.mem.set_u32(radius, x87_store32(x87_add(size, distance)));
                }
            }
        }
    }
    e.mem.set_u32(node_out, node);
    e.mem.set_u32(node_out_2, node);
}

// Typed from 00822600
pub fn construct_shader_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SHADER_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0082bd20
pub fn value_modifier_effect_finalize(e: &mut Engine, this: Ptr<ActiveEffect>) {
    let target = target_actor(e, this);
    let value = e.vcall(this.addr(), 0x60, &[]).u32();
    let effect = e.get(this, ActiveEffect::pEffect);
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_69e0,
        crate::interface::components::levelupmenu_query_flag_test(
            e,
            crate::word_as(setting),
            crate::word_as(value)
        )
    ) != 0)
    {
        let negated = x87_quiet_bits(magnitude_bits(e, this)) ^ SIGN;
        set_magnitude_bits(e, this, negated);
        if target != 0 && e.vcall(this.addr(), 0x60, &[]).u32() == HEALTH {
            let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) != 0 {
                let killer = caster_actor(e, this);
                let magnitude = x87_quiet_bits(magnitude_bits(e, this));
                let adjusted = e
                    .call(DIFFICULTY_ADJUST, &args![target, magnitude, killer])
                    .f64();
                set_magnitude_bits(e, this, x87_store32(adjusted));
            }
        }
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4160,
        crate::magic::active_effect::active_effect_finalize(e, crate::word_as(this))
    );
}

// Typed from 0082c000
pub fn value_modifier_effect_start(e: &mut Engine, this: Ptr<ActiveEffect>) {
    let target = target_actor(e, this);
    let now = if setting_flag(e, this, 2) {
        true
    } else {
        let effect = e.get(this, ActiveEffect::pEffect);
        !(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
        ))
        .u32()
            != 0
            || engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_4b60,
                crate::magic::active_effect::fn_00804b60(e, crate::word_as(this))
            )
            || engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
            ) == 4
            || engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
            ) == 1)
    };
    let player = e.global::<u32>(MODIFICATION_PLAYER);
    if now {
        let magnitude = x87_quiet_bits(magnitude_bits(e, this));
        let limited = typed_call!(crate::magic::FAMILY, 0x0082_ce70, crate::magic::effect_updates::value_modifier_effect_check_adjust_no_negative_magnitude(e,
            this,
            f32::from_bits(magnitude)); inline);
        set_magnitude_bits(e, this, x87_store32(limited));
        if which(e, this) == HEALTH && target == e.global::<u32>(MODIFICATION_PLAYER) {
            let lost = player_health_lost(e);
            alchemy_stats(e, this, lost, |e, this| {
                x87_quiet_bits(magnitude_bits(e, this))
            });
        }
        if which(e, this) == 7
            && x87_m32(magnitude_bits(e, this)) < e.global::<f64>(MODIFICATION_ZERO)
        {
            let limit = MODIFICATION_ONE;
            kill_when_spent(e, this, target, limit);
        }
        let magnitude = x87_quiet_bits(magnitude_bits(e, this));
        e.vcall(this.addr(), 0x64, &args![target, magnitude, 0xffff_ffffu32]);
    } else if target == player {
        let effect = e.get(this, ActiveEffect::pEffect);
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
        ) > 0
            && which(e, this) == HEALTH
        {
            let lost = player_health_lost(e);
            alchemy_stats(e, this, lost, |e, this| {
                let effect = e.get(this, ActiveEffect::pEffect);
                let duration = engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_44d0,
                    crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
                );
                x87_store32(x87_mul(
                    f64::from(duration),
                    x87_m32(magnitude_bits(e, this)),
                ))
            });
        }
    }
    radiation_step(e, this, target, 0x754);
    {
        let parameters = args![this];
        e.inline_helper().call(0x0082_be10, &parameters);
    };
}

// Typed from 0082c490
pub fn value_modifier_effect_continue(e: &mut Engine, this: Ptr<ActiveEffect>) {
    let target = target_actor(e, this);
    if target != e.global::<u32>(MODIFICATION_PLAYER) {
        return;
    }
    let effect = e.get(this, ActiveEffect::pEffect);
    if effect == 0
        || engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
        ) <= 0
    {
        return;
    }
    if which(e, this) != HEALTH {
        return;
    }
    let lost = player_health_lost(e);
    alchemy_stats(e, this, x87_quiet_bits(lost), |e, this| {
        let effect = e.get(this, ActiveEffect::pEffect);
        let duration = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
        );
        let amount = x87_store32(x87_mul(
            f64::from(duration),
            x87_m32(magnitude_bits(e, this)),
        ));
        x87_quiet_bits(amount)
    });
}

// Typed from 0082c660
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn value_modifier_effect_update(e: &mut Engine, this: Ptr<ActiveEffect>, seconds: f32) {
    if setting_flag(e, this, 2) {
        return;
    }
    let target = target_actor(e, this);
    if !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4b60,
        crate::magic::active_effect::fn_00804b60(e, crate::word_as(this))
    ) {
        let duration = x87_m32(e.get(this, ActiveEffect::fDuration).to_bits());

        if !(duration > e.global::<f64>(MODIFICATION_ZERO)) {
            let kind = e.get(this, ActiveEffect::eSpellType);
            if kind != 4 && e.get(this, ActiveEffect::eSpellType) != 1 {
                return;
            }
        }
    }
    let amount = x87_store32(x87_mul(
        x87_m32(magnitude_bits(e, this)),
        x87_m32(seconds.to_bits()),
    ));
    e.vcall(this.addr(), 0x64, &args![target, amount, 0xffff_ffffu32]);
    if which(e, this) == HEALTH && target == e.global::<u32>(MODIFICATION_PLAYER) {
        let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        if item != 0 && e.vcall(item.wrapping_add(0xc), 0x4, &[]).bool() {
            e.call(PRINT, &args![TEXT_FOOD]);
        } else if e.vcall(item, 0x18, &[]).u32() == 7 {
            e.call(PRINT, &args![TEXT_STIMPAK]);
        }
    }
    if which(e, this) == 7 && x87_m32(magnitude_bits(e, this)) < e.global::<f64>(MODIFICATION_ZERO)
    {
        kill_when_spent(e, this, target, MODIFICATION_ONE);
    }
}

// Typed from 0082c810
pub fn value_modifier_effect_finish(e: &mut Engine, this: Ptr<ActiveEffect>) {
    let target = target_actor(e, this);
    if setting_flag(e, this, 2) {
        let zero = e.global::<f64>(MODIFICATION_ZERO);
        if target != 0 && x87_m32(magnitude_bits(e, this)) > zero {
            let negated = x87_quiet_bits(magnitude_bits(e, this)) ^ SIGN;
            let kept = typed_call!(crate::magic::FAMILY, 0x0082_ce70, crate::magic::effect_updates::value_modifier_effect_check_adjust_no_negative_magnitude(e,
                this,
                f32::from_bits(negated)); inline);
            let mut restored = x87_store32(x87_add(kept, x87_m32(magnitude_bits(e, this))));
            if e.vcall(this.addr(), 0x60, &[]).u32() == HEALTH {
                let health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8ad0,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(
                        e,
                        crate::word_as(target)
                    )
                ))
                .f64();
                let ending = x87_add(health, x87_m32(restored));
                let limit = x87_add(x87_m32(magnitude_bits(e, this)), 1.0);

                if limit >= ending {
                    restored = x87_store32(x87_add(
                        x87_m32(restored),
                        e.global::<f64>(MODIFICATION_ONE),
                    ));
                }
            }

            if x87_m32(restored) != zero {
                let killer = caster_actor(e, this);
                let value = which(e, this);
                e.vcall(target, 0x3ac, &args![value, restored, killer]);
            }
        }
        let negated = x87_quiet_bits(magnitude_bits(e, this)) ^ SIGN;
        e.vcall(this.addr(), 0x64, &args![target, negated, 0xffff_ffffu32]);
        if target != 0
            && e.vcall(target, 0x22c, &args![0u32]).bool()
            && (which(e, this) == HEALTH || which(e, this) == 7)
        {
            let value = e
                .vcall(target.wrapping_add(0xa4), 0x8, &args![HEALTH])
                .i32();
            let value = x87_store32(f64::from(value));
            if x87_m32(value) > zero {
                let negated = x87_quiet_bits(value) ^ SIGN;
                e.vcall(target, 0x3ac, &args![HEALTH, negated, 0u32]);
            }
        }
    }
    radiation_step(e, this, target, 0x758);
}

// Typed from 0082ca50
pub fn value_modifier_effect_modify_actor_value(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    target: u32,
    amount: f32,
    value_index: i32,
) {
    if target == 0 {
        return;
    }
    let index = if value_index == -1 {
        which(e, this)
    } else {
        value_index as u32
    };
    let zero = e.global::<f64>(MODIFICATION_ZERO);
    let amount_bits = amount.to_bits();
    if index == 0xffff_ffff {
        if x87_m32(amount_bits) != zero {
            e.call(PRINT, &args![TEXT_NO_ACTOR_VALUE]);
        }
        return;
    }
    let plain = e.get(this, ActiveEffect::eSpellType) == 4
        && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_f210,
            crate::interface::stats_menu::fn_007df210(e, crate::word_as(this))
        ))
        .bool();
    if e.vcall(target, 0x360, &[]).bool() && plain && setting_flag(e, this, 2) {
        let amount = x87_quiet_bits(amount_bits);
        e.vcall(target, 0x3a4, &args![index, amount, 0u32]);
        return;
    }
    let mut killer = caster_actor(e, this);
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let keep = if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4710,
            crate::magic::operations::effect_item_is_hostile(e, crate::word_as(item))
        )
    } else {
        false
    };
    if !keep {
        killer = 0;
    }
    if setting_flag(e, this, 2) {
        let amount = x87_quiet_bits(amount_bits);
        e.vcall(target, 0x39c, &args![index, amount, killer]);
        return;
    }
    if killer != 0
        && x87_m32(amount_bits) < zero
        && index == HEALTH
        && e.vcall(killer, 0x360, &[]).bool()
        && target != killer
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
        && !engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f3d0,
            crate::ai::actor_core_values::get_essential(e, crate::word_as(target))
        )
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        let damage = x87_quiet_bits(amount_bits) ^ SIGN;
        let player = e.global::<u32>(MODIFICATION_PLAYER);
        e.vcall(process, 0x72c, &args![player, damage]);
    }
    let amount = x87_quiet_bits(amount_bits);
    e.vcall(target, 0x3ac, &args![index, amount, killer]);
    if x87_m32(amount_bits) < zero && index == HEALTH {
        let damage = -x87_load32(amount_bits);
        let source = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        e.call(SEND_EVENT, &args![source, 0x116cu32, target, damage]);
    }
}

// Typed from 0082cd10
pub fn value_modifier_effect_finish_init_load_game(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    word: u32,
) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5760,
        crate::magic::active_effect::active_effect_finish_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    let game = e.global::<u32>(MODIFICATION_SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
    ) < 0x5f
    {
        return;
    }
    let game = e.global::<u32>(MODIFICATION_SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
    ) >= 0x62
    {
        return;
    }
    let target = target_actor(e, this);
    if target == 0 || !e.vcall(target, SLOT_ACTOR_360, &args![]).bool() {
        return;
    }
    if !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4b60,
        crate::magic::active_effect::fn_00804b60(e, crate::word_as(this))
    ) || !setting_flag(e, this, 2)
    {
        return;
    }
    let caster = caster_actor(e, this);
    let magnitude = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5460, crate::animation::transform::scale_of(e, crate::word_as(this)); registers this).f64();
    let negated = x87_store32(-magnitude);
    let actor_value = e.vcall(this.addr(), SLOT_GET_ACTOR_VALUE, &args![]).u32();
    e.vcall(target, SLOT_ACTOR_3B4, &args![actor_value, negated]);
    let magnitude = x87_store32(engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5460, crate::animation::transform::scale_of(e, crate::word_as(this)); registers this).f64());
    let actor_value = e.vcall(this.addr(), SLOT_GET_ACTOR_VALUE, &args![]).u32();
    e.vcall(
        target,
        SLOT_ACTOR_39C,
        &args![actor_value, magnitude, caster],
    );
}

// Typed from 0082ce70
pub fn value_modifier_effect_check_adjust_no_negative_magnitude(
    e: &mut Engine,
    this: Ptr<ActiveEffect>,
    amount: f32,
) -> f64 {
    let mut kept = x87_quiet_bits(amount.to_bits());
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f210,
        crate::interface::stats_menu::fn_007df210(e, crate::word_as(this))
    ))
    .bool()
    {
        return x87_load32(kept);
    }
    let in_class = {
        let value = e.vcall(this.addr(), 0x60, &[]).u32();
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_1260, crate::scripts::quest_commands::change_attribute(e, crate::word_as(value)); registers value).bool() || {
            let value = e.vcall(this.addr(), 0x60, &[]).u32();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_fd90,
                crate::forms::actorvalue::fn_0066fd90(e, crate::word_as(value))
            ) || {
                let value = e.vcall(this.addr(), 0x60, &[]).u32();
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_f060,
                    crate::forms::ai_form::is_skill(e, crate::word_as(value))
                )
            }
        }
    };

    if in_class && x87_m32(amount.to_bits()) <= e.global::<f64>(MODIFICATION_ZERO) {
        let target = target_actor(e, this);
        let value = e.vcall(this.addr(), 0x60, &[]).u32();
        let current = e.vcall(target.wrapping_add(0xa4), 0xc, &args![value]).f64();
        let ending = x87_store32(x87_add(current, x87_m32(kept)));
        if x87_m32(ending) < e.global::<f64>(MODIFICATION_ZERO) {
            kept = x87_store32(x87_add(-x87_load32(ending), x87_m32(kept)));
        }
    }
    x87_load32(kept)
}
struct Frame {
    base: u32,
    size: u32,
    used: u32,
}
impl Frame {
    fn new(e: &mut Engine, size: u32) -> Frame {
        Frame {
            base: e.mem.alloc(size),
            size,
            used: 0,
        }
    }

    fn take(&mut self, bytes: u32) -> u32 {
        let address = self.base + self.used;
        self.used += bytes.div_ceil(4) * 4;
        assert!(self.used <= self.size, "frame too small");
        address
    }

    fn release(self, e: &mut Engine) {
        e.mem.free(self.base);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_a300, magic_item_get_av_effect(Ptr, i32) -> u32),
        entry!(0x0040_a420, magic_item_preload(Ptr, u8)),
        entry!(0x0040_ab70, magic_item_finished_loading(Ptr)),
        entry!(0x0040_b470, magic_item_is_loaded(Ptr) -> bool),
        entry!(0x0040_b580, magic_item_is_loading_or_loaded(Ptr) -> bool),
        entry!(0x0040_b6b0, magic_item_is_loading(Ptr) -> bool),
        entry!(0x0040_b800, magic_item_unload(Ptr, u8)),
        entry!(0x0040_c030, magic_item_magic_item_init_item(Ptr, u32)),
        entry!(0x0064_91d0, effect_category(f32) -> u32),
        entry!(0x0064_9390, falloff_between_limits(f32, f32, f32, f32, u8, f32, u8) -> f64),
        entry!(0x0064_94d0, magic_formulas_check_target_level_magnitude(i32, f32) -> bool),
        entry!(0x0068_2c40, construct_debris(Ptr, u32, f32, u32, u32, u32, u32, u32, u32, f32, u32, u32) -> Ptr),
        entry!(
            0x0068_2d10,
            place_debris_node(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0068_30a0, bs_temp_effect_debris_update(Ptr, f32) -> u8),
        entry!(0x0068_3330, remove_debris(u32)),
        entry!(0x0068_90b0, create_particle(u32, f32, u32, u32, u32, u32, u32, u32, u32, f32, u32, u32) -> u32),
        entry!(
            0x0068_9310,
            bs_temp_effect_particle_init(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32, u32
            )
        ),
        entry!(0x0068_9840, longest_animation(Ptr, u32) -> f32),
        entry!(0x0068_aa50, turn_emitters(Ptr, u32)),
        entry!(
            0x0068_acc0,
            bstempeffectsimpledecal_get_3d(Ptr<Decal>) -> Ptr
        ),
        entry!(
            0x0068_ad20,
            copy_decal_parameters(Ptr<Decal>, Ptr, f32, Ptr) -> Ptr<Decal>
        ),
        entry!(0x0068_b050, larger_value(f64, f32) -> f64),
        entry!(0x0068_b080, bstempeffectsimpledecal_destructor(Ptr<Decal>)),
        entry!(0x0068_b1e0, bstempeffectsimpledecal_initialize(Ptr<Decal>)),
        entry!(
            0x0068_b220,
            bstempeffectsimpledecal_clean_up_memory(Ptr<Decal>)
        ),
        entry!(
            0x0068_b4c0,
            bstempeffectsimpledecal_process_geometry(Ptr<Decal>, Ptr) -> bool
        ),
        entry!(
            0x0068_be90,
            bstempeffectsimpledecal_finalize_geometry(Ptr<Decal>) -> bool
        ),
        entry!(
            0x0068_c8e0,
            bstempeffectsimpledecal_update(Ptr<Decal>, f32) -> bool
        ),
        entry!(0x0068_ca10, bstempeffectsimpledecal_create_tri_shape(Ptr) -> Ptr),
        entry!(
            0x0068_ca90,
            bstempeffectsimpledecal_create_tri_data(Ptr<Decal>) -> Ptr
        ),
        entry!(
            0x0068_d230,
            bstempeffectsimpledecal_clip_mesh(Ptr<Decal>, Ptr)
        ),
        entry!(
            0x0068_d660,
            bstempeffectsimpledecal_clip_polygon(
                Ptr<Decal>,
                i32,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
            ) -> i32
        ),
        entry!(0x0068_d820, bstempeffectsimpledecal_clip_polygon_against_plane(Ptr, i32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(0x0068_de30, poll_occlusion_query(Ptr<Decal>) -> bool),
        entry!(
            0x0068_dea0,
            bstempeffectsimpledecal_create_debug_box(Ptr<Decal>, Ptr, bool)
        ),
        entry!(
            0x0068_e760,
            bstempeffectsimpledecal_resize_data_arrays(Ptr<Decal>)
        ),
        entry!(
            0x0081_c950,
            magic_model_hit_effect_init(Ptr<MagicModelHitEffect>) -> bool
        ),
        entry!(
            0x0081_f350,
            magic_shader_hit_effect_magic_shader_hit_effect(
                Ptr<MagicShaderHitEffect>,
                u32,
                u32,
            )
                -> Ptr<MagicShaderHitEffect>
        ),
        entry!(
            0x0081_f770,
            magic_shader_hit_effect_destructor(Ptr<MagicShaderHitEffect>)
        ),
        entry!(
            0x0081_fc70,
            magic_shader_hit_effect_init(Ptr<MagicShaderHitEffect>) -> bool
        ),
        entry!(
            0x0082_0c10,
            set_player_attachment(Ptr<MagicShaderHitEffect>, u32, u32, u32, u32, u32)
        ),
        entry!(0x0082_2600, construct_shader_array(Ptr) -> Ptr),
        entry!(
            0x0082_bd20,
            value_modifier_effect_finalize(Ptr<ActiveEffect>)
        ),
        entry!(0x0082_c000, value_modifier_effect_start(Ptr<ActiveEffect>)),
        entry!(
            0x0082_c490,
            value_modifier_effect_continue(Ptr<ActiveEffect>)
        ),
        entry!(
            0x0082_c660,
            value_modifier_effect_update(Ptr<ActiveEffect>, f32)
        ),
        entry!(0x0082_c810, value_modifier_effect_finish(Ptr<ActiveEffect>)),
        entry!(
            0x0082_ca50,
            value_modifier_effect_modify_actor_value(Ptr<ActiveEffect>, u32, f32, i32)
        ),
        entry!(
            0x0082_cd10,
            value_modifier_effect_finish_init_load_game(Ptr<ActiveEffect>, u32)
        ),
        entry!(
            0x0082_ce70,
            value_modifier_effect_check_adjust_no_negative_magnitude(Ptr<ActiveEffect>, f32) -> f64
        ),
    ]
}
