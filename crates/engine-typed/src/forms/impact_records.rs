//! Impact sets, destructible stages, weather and race records.

use super::inventory_stacks::float_to_int;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::types::{NiPoint3, NiTMap};
use engine_core::x87::x87_step;
use engine_core::x87::{fistp_chop, fistp_chop64};

pub(super) fn truncate_low_word(value: f64) -> u32 {
    let [lo, mid_low, mid_high, hi, ..] = fistp_chop64(value).to_le_bytes();
    u32::from_le_bytes([lo, mid_low, mid_high, hi])
}
const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}
layout! {



    pub struct VertexDistMapItem: 0x14 {

        0x00 m_pkNext: u32,

        0x04 m_key: u32,

        0x08 m_val_word_0: u32,

        0x0C m_val_word_1: u32,

        0x10 m_val_word_2: u32,
    }
}
layout! {


    pub struct BhkSerializable: 0x10 {

        0x0C pInfo: u32,
    }
}
layout! {
    /// `BGSDestructibleObjectForm` (Xbox PDB), 8 bytes: the component's
    /// vtable and its data.
    pub struct BGSDestructibleObjectForm: 0x08 {
        /// `pData` (Xbox PDB).
        0x04 pData: Ptr<DestructibleObjectData>,
    }
    /// `DestructibleObjectData` (Xbox PDB), 0x14 bytes on the PC as well.
    pub struct DestructibleObjectData: 0x14 {
        /// `iHealth` (Xbox PDB): the object's total health.
        0x00 iHealth: u32,
        /// `cNumStages` (Xbox PDB).
        0x04 cNumStages: u8,
        /// `cFlags` (Xbox PDB).
        0x05 cFlags: u8,
        /// `pStagesArray` (Xbox PDB): `DestructibleObjectStage**`.
        0x08 pStagesArray: Ptr,
        /// `iReplacementModelRefCount` (Xbox PDB).
        0x0C iReplacementModelRefCount: i32,
        /// `spPreloadedReplacementModels` (Xbox PDB): `NiPointer<QueuedFile>`.
        0x10 spPreloadedReplacementModels: Ptr,
    }
    /// `DestructibleObjectStage` (Xbox PDB), 0x18 bytes on the PC as well.
    pub struct DestructibleObjectStage: 0x18 {
        /// `cModelDamageStage` (Xbox PDB).
        0x00 cModelDamageStage: u8,
        /// `cHealthPercentage` (Xbox PDB): the stage applies once the
        /// object's health has fallen to this percentage.
        0x01 cHealthPercentage: u8,
        /// `cFlags` (Xbox PDB): see [`STAGE_FLAG_CAP_DAMAGE`] and the two
        /// after it.
        0x02 cFlags: u8,
        /// `iSelfDamagePerSecond` (Xbox PDB).
        0x04 iSelfDamagePerSecond: u32,
        /// `pExplosion` (Xbox PDB): `BGSExplosion*`.
        0x08 pExplosion: Ptr,
        /// `pDebris` (Xbox PDB): `BGSDebris*`.
        0x0C pDebris: Ptr,
        /// `iDebrisCount` (Xbox PDB).
        0x10 iDebrisCount: u32,
        /// `pReplacementModel` (Xbox PDB): `TESModelTextureSwap*`.
        0x14 pReplacementModel: Ptr,
    }
}
layout! {


    pub struct TESWeather: 0x374 {


        0x018 imageSpaceModifiers: u32,

        0x034 cloudTexture: u32,

        0x064 ucCloudLayerSpeed: u8,

        0x068 uiCloudColorData: u32,

        0x0c8 precipNIF: u32,

        0x0e0 ucWeatherData: u8,

        0x0f0 fFogData: f32,

        0x108 uiColorData: u32,

        0x1f8 soundList: u32,

        0x200 fHDRData: f32,

        0x238 pImageSpaceParameterMods: u32,

        0x368 iNumCloudLayers: i32,

        0x36c strName: u32,
    }
}
layout! {
    /// `OBJ_WEAP` (Xbox PDB): the weapon's DATA block, 0xCC bytes, embedded at
    /// +0xF4 of `TESObjectWEAP` on PC. Only the fields the translated code
    /// reads (offsets as the PDB, confirmed against the PC code).
    pub struct ObjWeap: 0xCC {
        /// `eType` (Xbox PDB): the weapon type, a signed `char`.
        0x00 eType: i8,
        /// `fSpeed` (Xbox PDB).
        0x04 fSpeed: f32,
        /// `cFlags` (Xbox PDB).
        0x0C cFlags: u8,
        /// `cHandGripAnim` (Xbox PDB).
        0x0D cHandGripAnim: u8,
        /// `cAmmoPerShot` (Xbox PDB).
        0x0E cAmmoPerShot: u8,
        /// `cReloadAnim` (Xbox PDB).
        0x0F cReloadAnim: u8,
        /// `fMinSpread` (Xbox PDB).
        0x10 fMinSpread: f32,
        /// `fSpread` (Xbox PDB).
        0x14 fSpread: f32,
        /// `pProjectile` (Xbox PDB): a form id until `InitItem` resolves it.
        0x24 pProjectile: Ptr,
        /// `cAttackAnim` (Xbox PDB).
        0x29 cAttackAnim: u8,
        /// `cNumProjectiles` (Xbox PDB).
        0x2A cNumProjectiles: u8,
        /// `iFlagsEx` (Xbox PDB); bit 1 (value 2) is set by `0051f590`.
        0x38 iFlagsEx: u32,
        /// `fAttackMult` (Xbox PDB).
        0x3C fAttackMult: f32,
        /// `eSkill` (Xbox PDB): an `ActorValue::Index`.
        0x68 eSkill: u32,
        /// `fLimbDamageMult` (Xbox PDB).
        0x74 fLimbDamageMult: f32,
        /// `eResistance` (Xbox PDB): an `ActorValue::Index`.
        0x78 eResistance: u32,
        /// `fSemiAutomaticFireDelayMin` (Xbox PDB).
        0x80 fSemiAutomaticFireDelayMin: f32,
        /// `fSemiAutomaticFireDelayMax` (Xbox PDB).
        0x84 fSemiAutomaticFireDelayMax: f32,
    }
    /// `OBJ_WEAP_CRITICAL` (Xbox PDB): 0x10 bytes, embedded at +0x1C0.
    pub struct ObjWeapCritical: 0x10 {
        /// `pEffect` (Xbox PDB): a form id until `InitItem` resolves it.
        0x0C pEffect: Ptr,
    }
    /// `OBJ_WEAP_VATS_SPECIAL` (Xbox PDB): 0x14 bytes, embedded at +0x370.
    pub struct ObjWeapVatsSpecial: 0x14 {
        /// `pVATSSpecialEffect` (Xbox PDB): a form id until `InitItem`
        /// resolves it.
        0x00 pVATSSpecialEffect: Ptr,
    }
    /// `TESObjectWEAP` (Xbox PDB) on PC: 0x388 bytes (0x398 on the Xbox).
    pub struct TesObjectWeap: 0x388 {
        /// `TESForm::iFormFlags` (Xbox PDB).
        0x08 iFormFlags: u32,
        /// `TESForm::iFormID` (Xbox PDB).
        0x0C iFormID: u32,
        /// `BGSAmmoForm::pFormAmmo` (Xbox PDB).
        0xA8 pFormAmmo: Ptr,
        /// `data` (Xbox PDB).
        0xF4 data: Inline<ObjWeap>,
        /// `criticalData` (Xbox PDB).
        0x1C0 criticalData: Inline<ObjWeapCritical>,
        /// `pScopeEffect` (Xbox PDB): a `TESEffectShader`.
        0x218 pScopeEffect: Ptr,
        /// `pAttackSound` (Xbox PDB): a `TESSound`.
        0x21C pAttackSound: Ptr,
        /// `pAttackSound2` (Xbox PDB).
        0x220 pAttackSound2: Ptr,
        /// `pAttackSound2D` (Xbox PDB).
        0x224 pAttackSound2D: Ptr,
        /// `pAttackLoop` (Xbox PDB).
        0x228 pAttackLoop: Ptr,
        /// `pAttackFailSound` (Xbox PDB).
        0x22C pAttackFailSound: Ptr,
        /// `pMeleeBlockSound` (Xbox PDB).
        0x230 pMeleeBlockSound: Ptr,
        /// `pIdleSound` (Xbox PDB).
        0x234 pIdleSound: Ptr,
        /// `pEquipSound` (Xbox PDB).
        0x238 pEquipSound: Ptr,
        /// `pUnEquipSound` (Xbox PDB).
        0x23C pUnEquipSound: Ptr,
        /// `pModSilencedSound` (Xbox PDB).
        0x240 pModSilencedSound: Ptr,
        /// `pModSilencedSound2` (Xbox PDB).
        0x244 pModSilencedSound2: Ptr,
        /// `pModSilencedSound2D` (Xbox PDB).
        0x248 pModSilencedSound2D: Ptr,
        /// `pImpactDataSet` (Xbox PDB): a `BGSImpactDataSet`.
        0x24C pImpactDataSet: Ptr,
        /// `p1stPersonObject` (Xbox PDB): a `TESObjectSTAT`.
        0x250 p1stPersonObject: Ptr,
        /// `p1stPersonMod1Object` (Xbox PDB).
        0x254 p1stPersonMod1Object: Ptr,
        /// `p1stPersonMod2Object` (Xbox PDB).
        0x258 p1stPersonMod2Object: Ptr,
        /// `p1stPersonMod3Object` (Xbox PDB).
        0x25C p1stPersonMod3Object: Ptr,
        /// `p1stPersonMod12Object` (Xbox PDB).
        0x260 p1stPersonMod12Object: Ptr,
        /// `p1stPersonMod23Object` (Xbox PDB).
        0x264 p1stPersonMod23Object: Ptr,
        /// `p1stPersonMod13Object` (Xbox PDB).
        0x268 p1stPersonMod13Object: Ptr,
        /// `p1stPersonMod123Object` (Xbox PDB).
        0x26C p1stPersonMod123Object: Ptr,
        /// `pModObjectOne` (Xbox PDB): a `TESObjectIMOD`.
        0x350 pModObjectOne: Ptr,
        /// `pModObjectTwo` (Xbox PDB).
        0x354 pModObjectTwo: Ptr,
        /// `pModObjectThree` (Xbox PDB).
        0x358 pModObjectThree: Ptr,
        /// `eSoundLevel` (Xbox PDB).
        0x364 eSoundLevel: u32,
        /// `specialVATSData` (Xbox PDB).
        0x370 specialVATSData: Inline<ObjWeapVatsSpecial>,
        /// `bIsLoopingReload` (Xbox PDB).
        0x384 bIsLoopingReload: u8,
    }
}
struct PathSwap {
    cursor: u32,
    written: u32,
}
const ACTOR_GET_BIPED_SLOT: u32 = 0x1ec;
const ACTOR_VALUE_GET_INT_BY_INDEX: u32 = 0x0066_ef20;
const ACTOR_VALUE_OWNER: u32 = 0xa4;
const AMMO_FORM: u32 = 0xA4;
const ANIMATIONS_FIND_GROUP: u32 = 0x0049_5740;
const ANIMATIONS_GET_SEQUENCE: u32 = 0x0049_6500;
const ANIM_GROUP_LOOKUP: u32 = 0x005f_2370;
const ARROW_NAME: u32 = 0x0102_031c;
const BIPED_MODEL_LIST: u32 = 0xE0;
const CASING_RANGE: u32 = 0x0101_e704;
const CAST_CLASS: u32 = 0x011f_a010;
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
const CLOUD_HORIZON_NAME: u32 = 0x0103_17f0;
const CLOUD_LOWER_NAME: u32 = 0x0103_17cc;
const CLOUD_UPPER_NAME: u32 = 0x0103_1810;
const COLOR_ELEMENT_CONSTRUCTOR: u32 = 0x004a_7800;
const COLOUR_CONSTRUCT: u32 = 0x0041_4430;
const CRITICAL_DATA: u32 = 0x1C0;
const DATA: u32 = 0xF4;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEBUG_OFFSET: u32 = 0x0101_7b78;
const DEFAULT_DIRECTION: u32 = 0x011a_946c;
const DEFAULT_SET: u32 = 0x011c_a830;
const DEFAULT_SET_ID: u32 = 0x276;
const DEFAULT_SET_NAME: u32 = 0x0103_3374;
const DESTRUCTIBLE_FORM: u32 = 0xB4;
const DESTRUCTIBLE_LOG_MESSAGE: u32 = 0x005b_5e40;
const DESTRUCTIBLE_OBJECTS: u32 = 0x011c_4104;
const DESTRUCTIBLE_ONE: u32 = 0x0101_2070;
const DYNAMIC_CAST: u32 = 0x0065_3270;
const EDITOR_MARKER_NAME: u32 = 0x0102_030c;
const EMBEDDED_WEAPON_NODE: u32 = 0x35C;
const ENCHANTABLE_FORM: u32 = 0x74;
const ENDIAN_OFFSETS: [u32; 44] = [
    0x04, 0x08, 0x10, 0x14, 0x18, 0x1C, 0x2C, 0x30, 0x34, 0x38, 0x3C, 0x40, 0x44, 0x48, 0x4C, 0x50,
    0x54, 0x58, 0x5C, 0x60, 0x64, 0x68, 0x6C, 0x70, 0x74, 0x78, 0x7C, 0x80, 0x84, 0x88, 0x8C, 0x90,
    0x94, 0x98, 0x9C, 0xA0, 0xA8, 0xC8, 0xB0, 0xB4, 0xB8, 0xBC, 0xC0, 0xC4,
];
const EQUIPMENT_LOG_MESSAGE: u32 = 0x005b5e40;
const EQUIPMENT_TYPE_TES_FORM: u32 = 0x0118_3028;
const EQUIPMENT_ZERO: u32 = 0x0101_2060;
const EQUIP_TYPE: u32 = 0xC4;
const FACEGEN_SWITCH: u32 = 0x011c_b99c;
const FADE_NODE_PREFIX: u32 = 0x0102_0300;
const FIND_NODE_BY_NAME: u32 = 0x004a_ae30;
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
const FIXED_STRING_SPINE: u32 = 0x011c_61b4;
const FIXED_STRING_SPINE1: u32 = 0x011c_61b8;
const FLOAT_MAX: u32 = 0x0101_6970;
const FOG_FAR_DEFAULT: u32 = 0x0103_17c8;
const FOG_POWER_DEFAULT: u32 = 0x0103_17c4;
const FORMAT: u32 = 0x0040_6d00;
const FORMULA_FLOAT_MAX: u32 = 0x0040_4010;
const FORM_GET_OBJECT_TYPE_NAME_SLOT: u32 = 0x130;
const FORM_NAME_BY_INDEX: u32 = 0x0118_a2d8;
const FORM_NAME_BY_TYPE: u32 = 0x0118_7004;
const FORM_NAME_SLOTS: [(u8, u32); 40] = [
    (0x03, 0x0118_8fbc),
    (0x06, 0x0118_8fb4),
    (0x07, 0x0118_8f9c),
    (0x08, 0x0118_8fac),
    (0x09, 0x0118_8fd8),
    (0x0a, 0x0118_8fdc),
    (0x0b, 0x0118_8fe0),
    (0x0c, 0x0118_8f98),
    (0x0d, 0x0118_8fb0),
    (0x0e, 0x0118_8ffc),
    (0x0f, 0x0118_8fd0),
    (0x10, 0x0118_8fc0),
    (0x11, 0x0118_8fa0),
    (0x31, 0x0118_8ff0),
    (0x35, 0x0118_8fcc),
    (0x36, 0x0118_8fc8),
    (0x37, 0x0118_8fb8),
    (0x39, 0x0118_8fa8),
    (0x3a, 0x0118_8fe4),
    (0x41, 0x0118_8fc4),
    (0x45, 0x0118_8fa4),
    (0x47, 0x0118_8fd4),
    (0x48, 0x0118_8fe8),
    (0x49, 0x0118_8fec),
    (0x53, 0x0118_8ff4),
    (0x54, 0x0118_8ff8),
    (0x66, 0x0118_9000),
    (0x68, 0x0118_9004),
    (0x6a, 0x0118_9008),
    (0x6b, 0x0118_900c),
    (0x6c, 0x0118_9010),
    (0x6d, 0x0118_9014),
    (0x6e, 0x0118_9018),
    (0x6f, 0x0118_901c),
    (0x70, 0x0118_9020),
    (0x71, 0x0118_9024),
    (0x72, 0x0118_9028),
    (0x73, 0x0118_902c),
    (0x74, 0x0118_9030),
    (0x75, 0x0118_9034),
];
const FORM_TYPE_WEATHER: u8 = 0x35;
const FULL_NAME: u32 = 0x30;
const GET_PROJECTILE: u32 = 0x00525a90;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HUNDRED: u32 = 0x0101_7a40;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const HUNDRED_FLOAT: u32 = 0x0101_6410;
const ICON: u32 = 0x5C;
const INIT_ITEM_REFERENCES: [(u32, u32, u32); 6] = [
    // Male and female voice types (`.?AVBGSVoiceType@@`).
    (0x4fc, 0x0118_6318, 0x0104_b818),
    (0x500, 0x0118_6318, 0x0104_b7c8),
    // Male and female default hair (`.?AVTESHair@@`).
    (0x94, 0x0118_63a0, 0x0104_b778),
    (0x98, 0x0118_63a0, 0x0104_b728),
    // Older and younger race (`.?AVTESRace@@`).
    (0x504, 0x0118_6370, 0x0104_b6e0),
    (0x508, 0x0118_6370, 0x0104_b698),
];
const INVALID_FORM_ID_MESSAGE: u32 = 0x0101_ff60;
const INVERSE_SQRT_TABLE: u32 = 0x011f_4aa8;
const ITEM_CLASS_KEY: u32 = 0x011f_4428;
const TEXT_CLASS_KEY: u32 = 0x011f_444c;
const SECOND_EXCLUDED_CLASS: u32 = 0x011f_9140;
const LOOKUP_CLASS_KEY: u32 = 0x0120_24e0;
const FIRST_EXCLUDED_CLASS: u32 = 0x0126_817c;
const ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2: u32 = 0x004b_da70;
const JAM_SETTING_TABLE: u32 = 0x0119_b26c;
const LANGUAGE_NAMES: u32 = 0x0118_8f84;
const LAST_SNAPPED_OBJECT: u32 = 0x011c_6320;
const LOCAL_BLOCK_SIZE: u32 = 0xC0;
const LOCAL_CONTROLLER_ANGLES: u32 = 0x70;
const LOCAL_DELTA: u32 = 0x00;
const LOCAL_EJECT_JITTER: u32 = 0x60;
const LOCAL_EJECT_VELOCITY: u32 = 0x10;
const LOCAL_POSITION: u32 = 0x20;
const LOCAL_ROTATION: u32 = 0x30;
const LOCAL_SPIN: u32 = 0xB0;
const LOCAL_SPIN_DIRECTION: u32 = 0x80;
const LOCAL_SPIN_LOCAL: u32 = 0x90;
const LOCAL_SPIN_ROTATED: u32 = 0xA0;
const LOG: u32 = 0x005b_5e40;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MAP_BASE_VTABLE: u32 = 0x0102_05d4;
const MARKER_CONTROLLER: u32 = 0x011c_6324;
const MARKER_CONTROLLER_CLASS: u32 = 0x011f_36ac;
const MARKER_ROOT: u32 = 0x011c_6328;
const MATRIX_MULTIPLY_VECTOR: u32 = 0x004b_4500;
const MESHES_PREFIX: u32 = 0x0101_6fac;
const MESSAGE_EQUIP_SOUND: u32 = 0x0102_c7d8;
const MESSAGE_FIRST_PERSON_MODEL: u32 = 0x0102_c6e8;
const MESSAGE_ICON: u32 = 0xD0;
const MESSAGE_IDLE_SOUND: u32 = 0x0102_c820;
const MESSAGE_IMPACT_DATA_SET: u32 = 0x0102_c740;
const MESSAGE_MISC_OBJECT: u32 = 0x0102_c6a0;
const MESSAGE_NAMED_OWNER: u32 = 0x0101_cc80;
const MESSAGE_NO_IMPACT_DATA: u32 = 0x0103_3390;
const MESSAGE_NO_NEW_DATA: u32 = 0x0103_33e0;
const MESSAGE_NO_OLD_DATA: u32 = 0x0103_3428;
const MESSAGE_OPEN_SOUND: u32 = 0x0102_c8f0;
const MESSAGE_OPEN_SOUND_2: u32 = 0x0102_c8a8;
const MESSAGE_OWNER_ID: u32 = 0x0101_cc30;
const MESSAGE_PROJECTILE: u32 = 0x0102_ca18;
const MESSAGE_SCOPE_EFFECT: u32 = 0x0102_c9d0;
const MESSAGE_SOUND: u32 = 0x0102_c868;
const MESSAGE_SPELL_ITEM: u32 = 0x0102_c988;
const MESSAGE_UNEQUIP_SOUND: u32 = 0x0102_c790;
const MESSAGE_UNKNOWN_OWNER: u32 = 0x0101_cbe8;
const MESSAGE_VATS_SPELL_ITEM: u32 = 0x0102_c938;
const MINUS_ONE: u32 = 0x0101_2054;
const MODEL: u32 = 0x3C;
const MODEL_GET_MODEL_SLOT: u32 = 0x14;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MORPHER_CONTROLLER_CLASS: u32 = 0x011f_3728;
const NAME_LENGTH: u32 = 0x0047_4cb0;
const NOTIFIED_OBJECT: u32 = 0x011e_0e80;
const NO_HEALTH: u32 = 0x0101_a6b0;
const NO_MOD_MODEL_FORM_ID: u32 = 0x0017_35d4;
const NODE_FILTER: u32 = 0x011f_2250;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_HUNDREDTH_DOUBLE: u32 = 0x0101_6408;
const PICKUP_PUTDOWN_SOUNDS: u32 = 0xE8;
const PLATFORM_NAMES: u32 = 0x0118_9038;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const PLAYER_GET_ANIMATIONS: u32 = 0x0095_0a60;
const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
const POINT3_EMPTY_CONSTRUCTOR: u32 = 0x0068_15c0;
const POINT3_SCALED: u32 = 0x004a_3760;
const PRINT_ERROR: u32 = 0x005b_5e40;
const PROCESS_GET_WEAPON_NODE_SLOT: u32 = 0x190;
const QUAD_BOX_INDICES: [u16; 72] = [
    0, 2, 1, 0, 3, 2, 0, 7, 3, 0, 4, 7, 1, 4, 0, 1, 5, 4, 2, 5, 1, 2, 6, 5, 3, 6, 2, 3, 7, 6, 4, 7,
    6, 4, 6, 5, 0, 1, 2, 0, 2, 3, 0, 3, 7, 0, 7, 4, 1, 0, 4, 1, 4, 5, 2, 1, 5, 2, 5, 6, 3, 2, 6, 3,
    6, 7, 4, 6, 7, 4, 5, 6,
];
const REFERENCE_GET_3D_SLOT: u32 = 0x1d0;
const REFERENCE_IS_ACTOR_SLOT: u32 = 0x100;
const REFERENCE_NODE_SLOT: u32 = 0x20c;
const RELOAD_JAM_SETTING_TABLE: u32 = 0x0119_b2bc;
const REPAIR_ITEM_LIST: u32 = 0xBC;
const RESOLVED_FIELDS: [(u32, u32, u32); 24] = [
    (0x21C, TYPE_TES_SOUND, MESSAGE_OPEN_SOUND),
    (0x220, TYPE_TES_SOUND, MESSAGE_OPEN_SOUND_2),
    (0x224, TYPE_TES_SOUND, MESSAGE_OPEN_SOUND),
    (0x228, TYPE_TES_SOUND, MESSAGE_SOUND),
    (0x22C, TYPE_TES_SOUND, MESSAGE_OPEN_SOUND),
    (0x230, TYPE_TES_SOUND, MESSAGE_OPEN_SOUND),
    (0x234, TYPE_TES_SOUND, MESSAGE_IDLE_SOUND),
    (0x238, TYPE_TES_SOUND, MESSAGE_EQUIP_SOUND),
    (0x23C, TYPE_TES_SOUND, MESSAGE_UNEQUIP_SOUND),
    (0x240, TYPE_TES_SOUND, MESSAGE_UNEQUIP_SOUND),
    (0x244, TYPE_TES_SOUND, MESSAGE_UNEQUIP_SOUND),
    (0x248, TYPE_TES_SOUND, MESSAGE_UNEQUIP_SOUND),
    (0x24C, TYPE_BGS_IMPACT_DATA_SET, MESSAGE_IMPACT_DATA_SET),
    (0x250, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x254, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x258, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x25C, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x260, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x268, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x264, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x26C, TYPE_TES_OBJECT_STAT, MESSAGE_FIRST_PERSON_MODEL),
    (0x350, TYPE_TES_OBJECT_IMOD, MESSAGE_MISC_OBJECT),
    (0x354, TYPE_TES_OBJECT_IMOD, MESSAGE_MISC_OBJECT),
    (0x358, TYPE_TES_OBJECT_IMOD, MESSAGE_MISC_OBJECT),
];
const SAVED_FORM_FIELDS: [(u32, [u8; 4]); 24] = [
    (0x24C, *b"INAM"),
    (0x250, *b"WNAM"),
    (0x254, *b"WNM1"),
    (0x258, *b"WNM2"),
    (0x25C, *b"WNM4"),
    (0x260, *b"WNM3"),
    (0x264, *b"WNM6"),
    (0x268, *b"WNM5"),
    (0x26C, *b"WNM7"),
    (0x350, *b"WMI1"),
    (0x354, *b"WMI2"),
    (0x358, *b"WMI3"),
    (0x21C, *b"SNAM"),
    (0x220, *b"SNAM"),
    (0x224, *b"XNAM"),
    (0x228, *b"NAM7"),
    (0x22C, *b"TNAM"),
    (0x230, *b"NAM6"),
    (0x234, *b"UNAM"),
    (0x238, *b"NAM9"),
    (0x23C, *b"NAM8"),
    (0x240, *b"WMS1"),
    (0x244, *b"WMS1"),
    (0x248, *b"WMS2"),
];
const SAVED_MOD_MODELS: [(u32, [u8; 4], [u8; 4]); 7] = [
    (WORLD_MODEL_MOD_1, *b"MWD1", *b"MWT1"),
    (WORLD_MODEL_MOD_2, *b"MWD2", *b"MWT2"),
    (WORLD_MODEL_MOD_3, *b"MWD4", *b"MWT4"),
    (WORLD_MODEL_MOD_12, *b"MWD3", *b"MWT3"),
    (WORLD_MODEL_MOD_13, *b"MWD5", *b"MWT5"),
    (WORLD_MODEL_MOD_23, *b"MWD6", *b"MWT6"),
    (WORLD_MODEL_MOD_123, *b"MWD7", *b"MWT7"),
];
const SCABBARD_NAME: u32 = 0x0101_fa04;
const SCOPE_MODEL: u32 = 0x1E8;
const SCRIPTABLE_FORM: u32 = 0x68;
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
const SETTING_FORCE_NPCS_USE_AMMO: u32 = 0x011c_94d0;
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
const SETTING_RUNNING_SPREAD_PENALTY: u32 = 0x011c_e830;
const SETTING_STANDING_SPREAD_PENALTY: u32 = 0x011c_f648;
const SETTING_UNAIMED_SPREAD_PENALTY: u32 = 0x011c_edd0;
const SETTING_WALKING_SPREAD_PENALTY: u32 = 0x011c_f654;
const SETTING_WEAP_STRENGTH_REQ_PENALTY: u32 = 0x011c_e534;
const SETTING_WOBBLE_TO_SKILL_CONVERSION: u32 = 0x011c_f7f8;
const SHELL_CASING_MODEL: u32 = 0x1D0;
const SHELL_CASING_NODE_NAME: u32 = 0x0102_cb00;
const SLOTS: u32 = 0x1c;
const SNAP_TOLERANCE: u32 = 0x0101_7d00;
const SQUARE_ROOT_OF_TWO: u32 = 0x0101_ff98;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const SWAP_MAPS: u32 = 12;
const SWAP_NAMES: u32 = 0x30;
const SWAP_NAMES_SIZE: u32 = 300;
const TEN_DOUBLE: u32 = 0x0102_0758;
const TEN_THOUSAND_DOUBLE: u32 = 0x0102_f078;
const TES_FORM_TYPE: u32 = 0x0118_3028;
const TES_SINGLETON: u32 = 0x011d_ea10;
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
const TINT_ALPHA: u32 = 0x0101_6248;
const TRIANGLE_INDICES: [u16; 6] = [0, 2, 1, 0, 1, 2];
const TRI_POINT_INDICES: [u16; 24] = [
    0, 2, 1, 0, 3, 2, 0, 4, 3, 0, 1, 4, 1, 2, 5, 2, 3, 5, 3, 4, 5, 4, 1, 5,
];
const TWO: u32 = 0x0101_62c0;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_ACTOR_VALUE_OWNER: u32 = 0x0119_9c1c;
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_BGS_IMPACT_DATA_SET: u32 = 0x0118_62dc;
const TYPE_BGS_PROJECTILE: u32 = 0x0118_6228;
const TYPE_IMAGE_SPACE_MODIFIER: u32 = 0x0118_62b8;
const TYPE_IMPACT_DATA: u32 = 0x0118_62fc;
const TYPE_IMPACT_DATA_SET: u32 = 0x0118_62dc;
const TYPE_MODIFIABLE_COUNT_FORM: u32 = 0x0118_6ab0;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_TES_EFFECT_SHADER: u32 = 0x0118_3918;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_IMOD: u32 = 0x0118_a754;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_TES_OBJECT_STAT: u32 = 0x0118_6568;
const TYPE_TES_RACE: u32 = 0x0118_6370;
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_TES_WEATHER: u32 = 0x0118_629c;
const VATS_ATTACK_NAME: u32 = 0x368;
const VATS_SPECIAL_DATA: u32 = 0x370;
const WEAPON_FIELD_11C: u32 = 0x11c;
const WEAPON_GET_ATTACK_ANIM_GROUP: u32 = 0x0051_e2a0;
const WEAPON_GET_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
const WEAPON_GET_NUM_PROJECTILES: u32 = 0x0052_5b20;
const WEAPON_TYPE_ANIMATION_TABLE: u32 = 0x0118_a838;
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
const WEATHER_CHUNK_SNAM: u32 = 0x4d41_4e53;
const WEATHER_LOG: u32 = 0x005b_5e40;
const WEATHER_TYPE_TES_FORM: u32 = 0x0118_3028;
const WORLD_MODEL: u32 = 0x200;
const WORLD_MODEL_MOD_1: u32 = 0x270;
const WORLD_MODEL_MOD_12: u32 = 0x2D0;
const WORLD_MODEL_MOD_123: u32 = 0x330;
const WORLD_MODEL_MOD_13: u32 = 0x2F0;
const WORLD_MODEL_MOD_2: u32 = 0x290;
const WORLD_MODEL_MOD_23: u32 = 0x310;
const WORLD_MODEL_MOD_3: u32 = 0x2B0;
const ZERO: u32 = 0x0101_2060;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn accepted_property(e: &mut Engine, property: u32) -> u32 {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_2c20,
        crate::cell_refs::reference_queries::bgsdecalmanager_get_worldspace(
            e,
            crate::word_as(property)
        )
    ))
    .u32()
        != 0
    {
        property
    } else {
        0
    }
}

fn actor_value_owner(actor: Ptr) -> Ptr {
    if actor.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(actor.addr().wrapping_add(ACTOR_VALUE_OWNER))
    }
}

fn actor_value_owner_unchecked(actor: Ptr) -> Ptr {
    Ptr::new(actor.addr().wrapping_add(ACTOR_VALUE_OWNER))
}

fn as_modifiable_count_form(e: &mut Engine, other: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_MODIFIABLE_COUNT_FORM),
            0u32
        )
    )
}

fn as_race(e: &mut Engine, other: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TYPE_TES_RACE),
            0u32
        )
    )
}

fn carry_over_transform(e: &mut Engine, reference: Ptr, old_transform: u32, new_nodes: u32) {
    let new_transform = e.mem.alloc(0x34);
    let element = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(new_nodes), 0u32)
    );
    let first = e.mem.u32(element);
    let source = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(first))
    );
    copy_bytes(e, source, new_transform, 0x34);
    let transposed = e.mem.alloc(0x24);
    typed_call!(crate::dispatch::FAMILY,0x0047_68c0,crate::dispatch::math::transpose(e,Ptr::new(new_transform),Ptr::new(transposed)); inline);
    let old_rotation = e.mem.alloc(0x24);
    copy_bytes(e, old_transform, old_rotation, 0x24);
    let orientation = e.mem.alloc(0x24);
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa00,
        crate::refr_3d::collision::tes_object_refr_get_orientation(
            e,
            crate::word_as(reference),
            crate::word_as(orientation)
        )
    );
    let product = e.mem.alloc(0x24);
    let combined = e.mem.alloc(0x24);
    let first_product = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(old_rotation),
            crate::word_as(product),
            crate::word_as(transposed)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(first_product),
            crate::word_as(combined),
            crate::word_as(orientation)
        )
    );
    let rotation: [u32; 9] =
        std::array::from_fn(|i| e.mem.u32(combined + 4 * u32::try_from(i).unwrap()));
    let [a, b, c, d, f, g, h, i, j] = rotation;
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa90,
        crate::refr_3d::collision::tes_object_refr_set_orientation(
            e, reference, a, b, c, d, f, g, h, i, j
        )
    );
    {
        let arg0 = reference;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_2020, crate::cell_refs::reference_lifecycle::tes_object_refr_update_3d_position(e, crate::word_as(arg0)); registers arg0)
    };

    let element = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(new_nodes), 0u32)
    );
    let first = e.mem.u32(element);
    let source = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(first))
    );
    copy_bytes(e, source, new_transform, 0x34);
    let difference = e.mem.alloc(12);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(old_transform + 0x24),
            crate::word_as(difference),
            crate::word_as(new_transform + 0x24)
        )
    );
    let position = e.vcall(reference.addr(), 0x1f4, &args![]).u32();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(e, crate::word_as(difference), crate::word_as(position))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(reference),
            crate::word_as(difference)
        )
    );
    {
        let arg0 = reference;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_2020, crate::cell_refs::reference_lifecycle::tes_object_refr_update_3d_position(e, crate::word_as(arg0)); registers arg0)
    };
    for block in [
        new_transform,
        transposed,
        old_rotation,
        orientation,
        product,
        combined,
        difference,
    ] {
        e.mem.free(block);
    }
}

fn children_of(e: &mut Engine, object: Ptr) -> u32 {
    e.vcall(object.addr(), 0xc, &[]).u32()
}

fn copy_bytes(e: &mut Engine, from: u32, to: u32, count: u32) {
    let bytes = e.mem.bytes(from, count);
    e.mem.write(to, &bytes);
}

fn create_explosion_near_bound(e: &mut Engine, reference: Ptr, holder: u32, explosion: Ptr) {
    let orientation = e.mem.alloc(0x24);
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa00,
        crate::refr_3d::collision::tes_object_refr_get_orientation(
            e,
            crate::word_as(reference),
            crate::word_as(orientation)
        )
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    let bound_source = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let bound = e.mem.alloc(16);
    copy_bytes(e, bound_source, bound, 16);
    let vector = e.mem.alloc(12);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
    let minus_one: f32 = e.global(MINUS_ONE);
    let x = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(minus_one), 1.0f32)
    );
    e.mem.set_f32(vector, x);
    let y = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(minus_one), 1.0f32)
    );
    e.mem.set_f32(vector + 4, y);
    let z = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(minus_one), 0.0f32)
    );
    e.mem.set_f32(vector + 8, z);
    let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    ))
    .f32();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(vector), crate::word_as(radius))
    );
    let position = e.mem.alloc(12);
    let bound_centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(bound_centre),
            crate::word_as(position),
            crate::word_as(vector)
        )
    );

    let mut words = vec![explosion.addr()];
    let word = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    let is_projectile_like = e.vcall(reference.addr(), 0x224, &args![]).bool();
    if is_projectile_like {
        let source = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            e.site(0x0047_667d, &[reference.addr()])
        } else {
            None
        };
        let extra = match source {
            Some(source) => source,
            None => engine_core::typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(reference))
            ),
        };
        words.extend_from_slice(&[extra, 0, word]);
    } else {
        words.extend_from_slice(&[reference.addr(), reference.addr(), word]);
    }
    for i in 0..3 {
        words.push(e.mem.u32(position + 4 * i));
    }
    for i in 0..9 {
        words.push(e.mem.u32(orientation + 4 * i));
    }
    let created = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_c9c0,
        crate::ai::explosion::fn_009ac9c0(
            e,
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3]),
            crate::word_as(words[4]),
            crate::word_as(words[5]),
            crate::word_as(words[6]),
            crate::word_as(words[7]),
            crate::word_as(words[8]),
            crate::word_as(words[9]),
            crate::word_as(words[10]),
            crate::word_as(words[11]),
            crate::word_as(words[12]),
            crate::word_as(words[13]),
            crate::word_as(words[14]),
            crate::word_as(words[15])
        )
    )
    .addr();
    if is_projectile_like
        && created != 0
        && engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(reference))
        ) != 0
    {
        let value = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(reference))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6c70,
            crate::forms::fields::bgsdestructibleobjectform_write_u32_at_e0(
                e,
                crate::word_as(Ptr::<()>::new(created)),
                crate::word_as(value)
            )
        );
    }
    for block in [orientation, bound, vector, position] {
        e.mem.free(block);
    }
}

fn delete_swap_map(e: &mut Engine, swap: u32, material: u32) {
    let map = e.mem.u32(swap + material * 4);
    if map != 0 {
        e.vcall(map, 0, &args![1u32]);
    }
    e.mem.set_u32(swap + material * 4, 0);
}

fn cast_value_owner(e: &mut Engine, object: Ptr, from: u32, to: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(from),
            crate::word_as(to),
            0u32
        )
    ))
    .ptr()
}

fn expel_from_node(e: &mut Engine, this: Ptr<TesObjectWeap>, actor: Ptr, node: u32, block: u32) {
    let player: u32 = e.global(PLAYER_CHARACTER);
    let mut near = true;
    let range: f32 = e.global(CASING_RANGE);
    let camera = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    );
    let [x, y, z] = vector_words(e, position);
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_61d0,
        crate::scene::unplaced_a_004::test_point_in_frustum(e, x, y, z, camera, range)
    ) == 0
    {
        near = false;
    }
    let camera = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let camera_position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(camera))
    );
    let node_position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(node_position),
            crate::word_as(block + LOCAL_DELTA),
            crate::word_as(camera_position)
        )
    );
    let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(block + LOCAL_DELTA)); registers block + LOCAL_DELTA).f64();
    if (setting_float(e, SETTING_GUN_SHELL_CAMERA_DISTANCE) as f64) < length {
        near = false;
    }
    if !near {
        return;
    }

    let model = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_00d0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_media_location_controllers(
            e,
            crate::word_as(this)
        )
    )
    .addr();
    let path = e.vcall(model, MODEL_GET_MODEL_SLOT, &[]).u32();
    let node_position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    );
    for (index, word) in vector_words(e, node_position).into_iter().enumerate() {
        e.mem.set_u32(
            block + LOCAL_POSITION + 4 * u32::try_from(index).unwrap(),
            word,
        );
    }
    let rotation = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    for index in 0..9 {
        let word = e.mem.u32(rotation + 4 * index);
        e.mem.set_u32(block + LOCAL_ROTATION + 4 * index, word);
    }

    let rotation = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f50,
        crate::cell_refs::reference_updates::multibound_matrix_get_axis(
            e,
            crate::word_as(rotation),
            crate::word_as(2u32),
            crate::word_as(block + LOCAL_EJECT_VELOCITY)
        )
    );
    let limit_a = setting_float(e, SETTING_GUN_SHELL_DIRECTION_RANDOMIZE);
    let limit_b = setting_float(e, SETTING_GUN_SHELL_DIRECTION_RANDOMIZE);
    let first = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(-limit_a),
            crate::word_as(limit_b)
        )
    );
    let second = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(-limit_a),
            crate::word_as(limit_b)
        )
    );
    let third = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(-limit_a),
            crate::word_as(limit_b)
        )
    );
    let random = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, block + LOCAL_EJECT_JITTER, third, second, first)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(
            e,
            crate::word_as(block + LOCAL_EJECT_VELOCITY),
            crate::word_as(random)
        )
    );
    let eject_speed = setting_float(e, SETTING_GUN_SHELL_EJECT_SPEED);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(
            e,
            crate::word_as(block + LOCAL_EJECT_VELOCITY),
            crate::word_as(eject_speed)
        )
    );
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
    ) != 0
    {
        let controller = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(block + LOCAL_CONTROLLER_ANGLES),
                crate::word_as(controller + 0x4F0)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(
                e,
                crate::word_as(block + LOCAL_EJECT_VELOCITY),
                crate::word_as(block + LOCAL_CONTROLLER_ANGLES)
            )
        );
    }

    for index in 0..3 {
        let word = e.mem.u32(DEFAULT_DIRECTION + 4 * index);
        e.mem
            .set_u32(block + LOCAL_SPIN_DIRECTION + 4 * index, word);
    }
    let spread_a = setting_float(e, SETTING_GUN_SHELL_ROTATE_RANDOMIZE);
    let spread_b = setting_float(e, SETTING_GUN_SHELL_ROTATE_RANDOMIZE);
    let random = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(-spread_a),
            crate::word_as(spread_b)
        )
    );

    let factor = to_float(1.0f64 + random as f64);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(
            e,
            crate::word_as(block + LOCAL_SPIN_DIRECTION),
            crate::word_as(factor)
        )
    );
    typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, Ptr::new(block + LOCAL_SPIN_DIRECTION)); inline);
    let direction_z = e.mem.f32(block + LOCAL_SPIN_DIRECTION + 8);
    let speed_z =
        to_float(setting_float(e, SETTING_GUN_SHELL_ROTATE_SPEED) as f64 * direction_z as f64);
    let direction_x = e.mem.f32(block + LOCAL_SPIN_DIRECTION);
    let speed_x =
        to_float(setting_float(e, SETTING_GUN_SHELL_ROTATE_SPEED) as f64 * direction_x as f64);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, block + LOCAL_SPIN_LOCAL, speed_x, 0.0f32, speed_z)
    );
    let rotation = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    let rotated = e
        .call(
            MATRIX_MULTIPLY_VECTOR,
            &args![
                rotation,
                block + LOCAL_SPIN_ROTATED,
                block + LOCAL_SPIN_LOCAL
            ],
        )
        .u32();
    for (index, word) in vector_words(e, rotated).into_iter().enumerate() {
        e.mem
            .set_u32(block + LOCAL_SPIN + 4 * u32::try_from(index).unwrap(), word);
    }

    let first_person_player = actor.addr() == player
        && !player_casing_path_skipped(e)
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        ) == 0
        && !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0052_5430,
            crate::game_update::readers::word_8_set(e, crate::word_as(NODE_FILTER))
        );
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x24u32)
    );
    let created = if object == 0 {
        0
    } else {
        let mut lifetime = setting_float(e, SETTING_GUN_SHELL_LIFETIME);
        if first_person_player {
            let two: f32 = e.global(TWO);
            lifetime = engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(lifetime), crate::word_as(two))
            );
        }
        let actor_word = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
        let arg0 = block + LOCAL_POSITION;
        let arg1 = block + LOCAL_ROTATION;
        let arg2 = block + LOCAL_EJECT_VELOCITY;
        let arg3 = block + LOCAL_SPIN;
        engine_core::typed_call!(crate::magic::FAMILY, 0x0068_2c40, crate::magic::effect_updates::construct_debris(e, crate::word_as(object), crate::word_as(actor_word), crate::word_as(lifetime), crate::word_as(path), crate::word_as(actor), crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(1.0f32), crate::word_as(0u32), crate::word_as(1u32)); registers object, actor_word, lifetime, path, actor, arg0, arg1, arg2, arg3, 1.0f32, 0u32, 1u32)
        .u32()
    };
    if first_person_player {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007e_6580, crate::interface::fields::write_u8_at_22(e, crate::word_as(created), 1u8); words created, 1u32);
    }
}

fn fill_colors(e: &mut Engine, colors: u32, color: u32, count: u32) {
    for i in 0..count {
        crate::dispatch::copy_words(e, color, colors + 16 * i, 4);
    }
}

fn finish_shape(e: &mut Engine, shape: u32, add_property: bool) -> u32 {
    if add_property {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x80u32)
        );
        let property = if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_fc90,
                crate::shader::unlit::construct(e, engine_core::ptr::Ptr::new(block))
            )
            .addr()
        };
        {
            let arg0 = shape;
            let arg1 = property;
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        };
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(shape), crate::word_as(0u32), crate::word_as(0u32)); words shape, 0u32, 0u32);
    }
    shape
}

fn for_each_pair(e: &mut Engine, map: u32, mut each: impl FnMut(&mut Engine, u32, u32)) {
    e.with_stack(0xc, |e, words| {
        let position = words.addr();
        let key = position + 4;
        let value = position + 8;
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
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
            let (k, v) = (e.mem.u32(key), e.mem.u32(value));
            each(e, k, v);
        }
    });
}

fn forget_marker_root(e: &mut Engine, node: Ptr) {
    let root: u32 = e.global(MARKER_ROOT);
    if root == node.addr() {
        e.set_global(MARKER_ROOT, 0u32);
        e.set_global(MARKER_CONTROLLER, 0u32);
    }
}

pub(crate) fn health_percentage(e: &mut Engine, health: f32, max: u32) -> u8 {
    let hundred: f64 = e.global(HUNDRED);
    let ratio = (x87_step(health as f64) * hundred / max as f64).single();
    let rounded = typed_call!(crate::forms::FAMILY, 0x0047_6b20, crate::forms::impact_records::round_health_up(e, ratio); inline);
    crate::word_as::<u8>(fistp_chop(rounded as f64))
}

fn kill_model_egt(e: &mut Engine, egt: Ptr, path: Ptr, model: u32) {
    meshes_path(e, path, model);
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_37d0,
        crate::facegen::model_files::egt_file(e, crate::word_as(egt), crate::word_as(path))
    );
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, egt));
    let cache = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    );
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_0780,
        crate::facegen::unplaced_a_009::model_map_kill_texture_by_name(
            e,
            crate::word_as(cache),
            crate::word_as(text)
        )
    );
}

fn last_template(e: &mut Engine, npc: u32) -> u32 {
    let mut form = npc;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_44c0,
        crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(npc))
    )
    .addr()
        != 0
    {
        form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_44c0,
            crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(npc))
        )
        .addr();
        while form != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_44c0,
                crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(form))
            )
            .addr()
                != 0
        {
            form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_44c0,
                crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(form))
            )
            .addr();
        }
    }
    form
}

fn load_colour_table(e: &mut Engine, file: Ptr, table: u32, rows: u32, buffer: u32) {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    ) == rows * 0x18
    {
        let arg0 = rows * 0x18;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(table), crate::word_as(arg0)); registers file, table, arg0);
    } else if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    ) == rows * 0x10
    {
        let arg0 = rows * 0x10;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(arg0)); registers file, buffer, arg0);
        for row in 0..rows {
            for column in 0..4u32 {
                let value = e.mem.u32(buffer + row * 0x10 + column * 4);
                e.mem.set_u32(table + row * 0x18 + column * 4, value);
            }
        }
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0)
    {
        for row in 0..rows {
            swap_words(e, table + row * 0x18, 6);
        }
    }
}

fn load_modifier(e: &mut Engine, this: u32, file: Ptr, index: u32, word: u32) {
    e.mem.set_u32(word, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_27f0,
        crate::forms::operations::tes_file_get_chunk_data(
            e,
            crate::word_as(file),
            crate::word_as(word)
        )
    );
    let id = e.mem.u32(word);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_1fb0,
        crate::forms::components::tesweather_set_stride(
            e,
            crate::word_as(Ptr::<()>::new(this + TESWeather::imageSpaceModifiers.off)),
            crate::word_as(index),
            crate::word_as(id)
        )
    );
}

fn load_stage_chunk(e: &mut Engine, file: Ptr, data: Ptr<DestructibleObjectData>) {
    let record = e.mem.alloc(0x14);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(record), crate::word_as(0u32), 0x14u32)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(record), crate::word_as(0x14u32)); registers file, record, 0x14u32);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0
    {
        {
            let parameters = args![Ptr::<()>::new(record)];
            e.inline_helper().call(0x0047_8130, &parameters);
        };
    }
    let index = e.mem.u8(record + 1);
    if (index as u32) < e.get(data, DestructibleObjectData::cNumStages) as u32 {
        let stage = stage_at(e, data, index as u32);
        let damage_stage = e.mem.u8(record + 2);
        e.set(
            stage,
            DestructibleObjectStage::cModelDamageStage,
            damage_stage,
        );
        let percentage = e.mem.u8(record);
        e.set(
            stage,
            DestructibleObjectStage::cHealthPercentage,
            percentage,
        );
        let stage_flags = e.mem.u8(record + 3);
        e.set(stage, DestructibleObjectStage::cFlags, stage_flags);
        let rate = e.mem.u32(record + 4);
        e.set(stage, DestructibleObjectStage::iSelfDamagePerSecond, rate);
        let explosion = e.mem.u32(record + 8);
        e.set(
            stage,
            DestructibleObjectStage::pExplosion,
            Ptr::new(explosion),
        );
        let debris = e.mem.u32(record + 0xc);
        e.set(stage, DestructibleObjectStage::pDebris, Ptr::new(debris));
        let count = e.mem.u32(record + 0x10);
        e.set(stage, DestructibleObjectStage::iDebrisCount, count);

        let mut buffers = vec![];
        loop {
            let chunk = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            );
            if chunk == 0 {
                break;
            }
            let stage = stage_at(e, data, index as u32);
            match chunk {
                CHUNK_DSTF => break,
                CHUNK_DMDL => {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_8570,
                        crate::forms::methods::bgsdestructibleobjectform_update_operator_new(
                            e,
                            crate::word_as(stage)
                        )
                    );
                    let size = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                    let buffer = e.mem.alloc(size);
                    buffers.push(buffer);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0u32)); registers file, buffer, 0u32);
                    let stage = stage_at(e, data, index as u32);
                    let model = e.get(stage, DestructibleObjectStage::pReplacementModel);
                    e.vcall(model.addr(), 0x18, &args![buffer]);
                }
                CHUNK_DMDT => {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_8570,
                        crate::forms::methods::bgsdestructibleobjectform_update_operator_new(
                            e,
                            crate::word_as(stage)
                        )
                    );
                    let stage = stage_at(e, data, index as u32);
                    let model = e.get(stage, DestructibleObjectStage::pReplacementModel);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_93e0,
                        crate::forms::components::tes_model_load_model_texture_chunk(
                            e,
                            crate::word_as(model),
                            crate::word_as(file)
                        )
                    );
                }
                CHUNK_DMDS => {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_8570,
                        crate::forms::methods::bgsdestructibleobjectform_update_operator_new(
                            e,
                            crate::word_as(stage)
                        )
                    );
                    let size = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                    let buffer = e.mem.alloc(size);
                    buffers.push(buffer);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(size)); registers file, buffer, size);
                    let version = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_3570, crate::magic::alchemy_item::form_version(e, crate::word_as(file)); registers file).u32() & 0xffff;
                    let stage = stage_at(e, data, index as u32);
                    let model = e.get(stage, DestructibleObjectStage::pReplacementModel);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_a7b0,
                        crate::forms::texture_swaps::unpack(
                            e,
                            crate::word_as(model),
                            crate::word_as(buffer),
                            crate::word_as(size),
                            crate::word_as(version)
                        )
                    );
                }
                _ => {}
            }
            if engine_core::typed_call!(crate::forms::FAMILY, 0x0047_26f0, crate::forms::components::tes_file_next_chunk(e, crate::word_as(file)); registers file).u8() == 0 {
                break;
            }
        }
        for buffer in buffers {
            e.mem.free(buffer);
        }
    }
    e.mem.free(record);
}

fn meshes_path(e: &mut Engine, path: Ptr, model: u32) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            0x104u32,
            crate::word_as(MESHES_PREFIX)
        )
    );
    let model_path = e.vcall(model, 0x14, &args![]).u32();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            0x104u32,
            crate::word_as(model_path)
        )
    );
}

fn model_has_path(e: &mut Engine, model: u32) -> bool {
    let path = e.vcall(model, MODEL_GET_MODEL_SLOT, &[]).u32();
    e.mem.u8(path) != 0
}

fn new_lines(e: &mut Engine, count: u32, vertices: u32, colors: u32, flags: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4u32)
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_46e0,
        crate::nimain::lines::construct(
            e,
            crate::word_as(block),
            count,
            vertices,
            colors,
            0,
            0,
            0,
            flags
        )
    )
    .addr()
}

fn new_no_lighting_property(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x80u32)
    );
    if block != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_fc90,
            crate::shader::unlit::construct(e, engine_core::ptr::Ptr::new(block))
        )
        .addr()
    } else {
        0
    }
}

fn new_tri_shape(
    e: &mut Engine,
    vertex_count: u32,
    vertices: u32,
    colors: u32,
    triangle_count: u32,
    triangles: u32,
) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4u32)
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4410, crate::nimain::tri_shape::construct_from_arrays(e, crate::word_as(block), crate::word_as(vertex_count), crate::word_as(vertices), crate::word_as(0u32), crate::word_as(colors), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(triangle_count), crate::word_as(triangles)); registers block, vertex_count, vertices, 0u32, colors, 0u32, 0u32, 0u32, triangle_count, triangles)
    .u32()
}

fn new_triangle_indices(e: &mut Engine, indices: &[u16]) -> u32 {
    let block = { let arg0 = 2 * u32::try_from(indices.len()).unwrap(); engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(arg0)); registers arg0) }.u32();
    for (i, &index) in indices.iter().enumerate() {
        e.mem.set_u16(block + 2 * u32::try_from(i).unwrap(), index);
    }
    block
}

fn parity_even(value: u8) -> bool {
    value.count_ones() % 2 == 0
}

fn part_differs(e: &mut Engine, part: u32, other: u32) -> bool {
    e.vcall(part, 0xc, &args![other]).u8() != 0
}

fn player(e: &Engine) -> Ptr {
    e.global(PLAYER_REFERENCE)
}

fn player_casing_path_skipped(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0052_51a3, &[]).is_some()
}

pub(crate) fn random(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    )
}

fn report_missing_reference(e: &mut Engine, this: Ptr<TesObjectWeap>, id: u32, message: u32) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e
        .vcall(this.addr(), FORM_GET_OBJECT_TYPE_NAME_SLOT, &[])
        .u32();
    e.call(EQUIPMENT_LOG_MESSAGE, &args![message, id, name, form_id]);
}

fn resolve_form_reference(
    e: &mut Engine,
    this: Ptr<TesObjectWeap>,
    id: u32,
    target_type: u32,
) -> (Ptr, u32) {
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(0xffff_ffffu32))
    );
    let id = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let cast = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(EQUIPMENT_TYPE_TES_FORM),
            crate::word_as(target_type),
            0u32
        )
    ))
    .ptr();
    (cast, id)
}

fn resolve_impact_data(e: &mut Engine, form: u32, id_at: u32, message: u32) -> u32 {
    let id = e.mem.u32(id_at);
    if id == 0 {
        return 0;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), id);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(local),
                crate::word_as(file)
            )
        );
        let id = e.mem.u32(local.addr());
        let found = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let data = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(found),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_IMPACT_DATA),
                0u32
            )
        );
        if data == 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let name = e.vcall(form, 0x130, &args![]).u32();
            let id = e.mem.u32(local.addr());
            e.call(LOG, &args![message, id, name, form_id]);
        }
        data
    })
}

fn resolve_stage_form(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    owner: Ptr,
    index: u32,
    offset: u32,
    target_type: u32,
    messages: [u32; 3],
) {
    let stage_word = |e: &Engine| {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        stage_at(e, data, index).addr() + offset
    };
    let id = e.mem.alloc(4);
    let word = stage_word(e);
    let stored = e.mem.u32(word);
    e.mem.set_u32(id, stored);
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(0xffff_ffffu32))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5d50,
        crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
    );
    let absolute = e.mem.u32(id);
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(absolute))
    );
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            0x0118_3028u32,
            crate::word_as(target_type),
            0u32
        )
    );
    let word = stage_word(e);
    e.mem.set_u32(word, cast);
    let word = stage_word(e);
    if e.mem.u32(word) == 0 {
        let absolute = e.mem.u32(id);
        if owner.is_null() {
            e.call(
                DESTRUCTIBLE_LOG_MESSAGE,
                &args![messages[0], index, absolute],
            );
        } else if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
            let name = e.vcall(owner.addr(), 0x130, &args![]).u32();
            e.call(
                DESTRUCTIBLE_LOG_MESSAGE,
                &args![messages[1], index, absolute, name],
            );
        } else {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            e.call(
                DESTRUCTIBLE_LOG_MESSAGE,
                &args![messages[2], index, absolute, form_id],
            );
        }
    }
    e.mem.free(id);
}

fn save_block_with_form_id(
    e: &mut Engine,
    this: Ptr<TesObjectWeap>,
    pointer_at: u32,
    (block, size): (u32, u32),
    chunk: [u8; 4],
    swap: impl Fn(&mut Engine),
) -> u32 {
    let weapon = this.addr();
    let saved = e.mem.u32(weapon + pointer_at);
    let id = if saved != 0 {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, saved))
    } else {
        0
    };
    e.mem.set_u32(weapon + pointer_at, id);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        swap(e);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(tag(&chunk)),
            crate::word_as(weapon + block),
            crate::word_as(size)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        swap(e);
    }
    saved
}

fn save_string_chunk(e: &mut Engine, string: u32, chunk: [u8; 4]) {
    let length = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(string))
    );
    if length != 0 {
        let length = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(string))
        );
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(tag(&chunk)),
                crate::word_as(text),
                crate::word_as(length + 1)
            )
        );
    }
}

fn separator_after(e: &Engine, found: u32, length: u32) -> Option<u8> {
    let c = e.mem.u8(found.wrapping_add(length));
    (c == b'\\' || c == b'/').then_some(c)
}

fn set_component(e: &mut Engine, component: u32, value: u32) {
    e.vcall(component, 0x18, &args![value]);
}

fn setting(e: &mut Engine, setting: u32) -> f32 {
    let pointer = super::components::component_setting_pointer(e, setting);
    e.mem.f32(pointer)
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let pointer = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(pointer)
}

fn setting_from_table(e: &mut Engine, table: u32, index: i32) -> f32 {
    let mut value = 0.0f32;
    if (0..10).contains(&index) {
        let setting_object = e
            .mem
            .u32(table.wrapping_add((index as u32).wrapping_mul(4)));
        value = x87_quiet(setting(e, setting_object));
    }
    value
}

fn snap_geometry(
    e: &mut Engine,
    map: u32,
    scratch: u32,
    first: Ptr,
    second: Ptr,
    threshold: f32,
    debug: bool,
) -> bool {
    if first.is_null() || second.is_null() || first == second {
        return false;
    }
    let first_points = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ec60,
        crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(first))
    );
    let first_vectors = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8030,
        crate::forms::operations::bgssceneinfo_query_offset(e, crate::word_as(first))
    );
    let first_count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6650,
        crate::forms::unplaced_members::member_fatigue(e, crate::word_as(first))
    ) as u32;
    if first_points == 0 || first_vectors == 0 || first_count == 0 {
        return false;
    }
    let second_points = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ec60,
        crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(second))
    );
    let second_vectors = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8030,
        crate::forms::operations::bgssceneinfo_query_offset(e, crate::word_as(second))
    );
    let second_count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6650,
        crate::forms::unplaced_members::member_fatigue(e, crate::word_as(second))
    ) as u32;
    if second_points == 0 || second_vectors == 0 || second_count == 0 {
        return false;
    }
    let first_world = {
        let parameters = args![first];
        e.inline_helper().call(0x004b_4910, &parameters).u32()
    };
    if first_world == 0 {
        return false;
    }
    let second_world = {
        let parameters = args![second];
        e.inline_helper().call(0x004b_4910, &parameters).u32()
    };
    if second_world == 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(first_world))
        );
        return false;
    }

    let (transform, inverse, product, matrix) =
        (scratch, scratch + 0x34, scratch + 0x58, scratch + 0x7c);
    let (difference, found, iterator, key, value) = (
        scratch + 0xa0,
        scratch + 0xac,
        scratch + 0xb8,
        scratch + 0xbc,
        scratch + 0xc0,
    );
    let (rotated, shifted_first, shifted_second) = (scratch + 0xcc, scratch + 0xd8, scratch + 0xe4);

    let second_transform = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(second))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4880,
        crate::dispatch::math::invert_non_uniform(
            e,
            crate::word_as(second_transform),
            crate::word_as(transform)
        )
    );
    let first_transform = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(first))
    );
    let second_transform = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(second))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_45b0,
        crate::scene::maths::inverse(e, crate::word_as(second_transform), crate::word_as(inverse))
    );
    let rotation = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(inverse),
            crate::word_as(product),
            crate::word_as(first_transform)
        )
    )
    .addr();
    crate::dispatch::copy_words(e, rotation, matrix, 9);

    let float_max: f32 = e.global(FLOAT_MAX);
    let tolerance: f32 = e.global(SNAP_TOLERANCE);
    for second_index in 0..second_count {
        let mut nearest = first_count;
        let mut nearest_distance = if threshold < 0.0 {
            float_max
        } else {
            threshold
        };
        for first_index in 0..first_count {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(second_world + 12 * second_index),
                    crate::word_as(difference),
                    crate::word_as(first_world + 12 * first_index)
                )
            );
            let distance = to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(difference)); registers difference).f64());
            if distance < nearest_distance {
                nearest = first_index;
                nearest_distance = distance;
            }
        }
        if nearest >= first_count {
            continue;
        }

        let distance_bits = nearest_distance.to_bits();
        let mut partner = second_count;
        let record = if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_9b20,
            crate::forms::impact_records::copy_key_values(
                e,
                crate::word_as(map),
                crate::word_as(nearest),
                crate::word_as(found)
            )
        ) {
            let kept_distance = e.mem.f32(found + 8);
            if engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0040_eb10,
                engine_core::typed::shared::approx_equal(
                    e,
                    nearest_distance,
                    kept_distance,
                    tolerance
                )
            ) {
                partner = e.mem.u32(found);
                true
            } else {
                nearest_distance < kept_distance
            }
        } else {
            true
        };
        if record {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_9a20,
                crate::forms::global_functions::fn_004b9a20(
                    e,
                    crate::word_as(map),
                    crate::word_as(nearest),
                    crate::word_as(second_index),
                    crate::word_as(partner),
                    crate::word_as(distance_bits)
                )
            );
        }
    }

    let mut changed = false;
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    e.mem.set_u32(iterator, position);
    while position != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_9bf0,
            crate::forms::global_functions::fn_004b9bf0(
                e,
                crate::word_as(map),
                crate::word_as(iterator),
                crate::word_as(key),
                crate::word_as(value)
            )
        );
        position = e.mem.u32(iterator);
        let first_index = e.mem.u32(key);
        let second_index = e.mem.u32(value);
        let partner = e.mem.u32(value + 4);
        let moved = typed_call!(crate::dispatch::FAMILY,0x004b_4500,crate::dispatch::math::rotate(e,Ptr::new(matrix),Ptr::new(rotated),Ptr::new(first_vectors+12*first_index)); inline);
        crate::dispatch::copy_words(e, moved.addr(), second_vectors + 12 * second_index, 3);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(second_vectors + 12 * second_index))
        );
        if partner < second_count {
            crate::dispatch::copy_words(
                e,
                second_vectors + 12 * second_index,
                second_vectors + 12 * partner,
                3,
            );
        }
        if debug {
            let offset: f32 = e.global(DEBUG_OFFSET);
            if e.global::<u32>(LAST_SNAPPED_OBJECT) != first.addr() {
                let scaled = e
                    .call(
                        POINT3_SCALED,
                        &args![shifted_first, offset, first_vectors + 12 * first_index],
                    )
                    .u32();
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(
                        e,
                        crate::word_as(first_points + 12 * first_index),
                        crate::word_as(scaled)
                    )
                );
            }
            let scaled = e
                .call(
                    POINT3_SCALED,
                    &args![shifted_second, offset, second_vectors + 12 * second_index],
                )
                .u32();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(
                    e,
                    crate::word_as(second_points + 12 * second_index),
                    crate::word_as(scaled)
                )
            );
            if partner < second_count {
                crate::dispatch::copy_words(
                    e,
                    second_points + 12 * second_index,
                    second_points + 12 * partner,
                    3,
                );
            }
        }
        changed = true;
    }
    if changed {
        if debug {
            let data = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(first)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::particles::FAMILY,
                0x00a6_7090,
                crate::particles::data::mark_as_changed(e, crate::word_as(data), 3u32)
            );
        }
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(second))
        )
        .addr();
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, crate::word_as(data), 3u32)
        );
    }
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(first_world))
    );
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(second_world))
    );
    e.set_global(LAST_SNAPPED_OBJECT, first.addr());
    changed
}

pub(crate) fn stage_at(
    e: &Engine,
    data: Ptr<DestructibleObjectData>,
    index: u32,
) -> Ptr<DestructibleObjectStage> {
    let stages = e.get(data, DestructibleObjectData::pStagesArray);
    Ptr::new(e.mem.u32(stages.addr().wrapping_add(index.wrapping_mul(4))))
}

fn store_point(e: &mut Engine, scratch: u32, dst: u32, x: f32, y: f32, z: f32) {
    let built = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, scratch, x, y, z)
    );
    crate::dispatch::copy_words(e, built, dst, 3);
}

fn swap_in_replacement_model(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    reference: Ptr,
    model: u32,
) {
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let nodes = e.mem.alloc(0x10);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9110,
        crate::forms::lifecycle::bgsdestructibleobjectform_construct_3(e, crate::word_as(nodes))
    );

    let old_transform = e.mem.alloc(0x34);
    typed_call!(crate::dispatch::FAMILY,0x0047_6a80,crate::dispatch::math::transform_new(e,Ptr::new(old_transform)); inline);
    let root = e.vcall(reference.addr(), 0x1d0, &args![]).ptr::<()>();
    typed_call!(crate::forms::FAMILY, 0x0047_7230, crate::forms::impact_records::collect_damage_nodes(e, this, root, Ptr::new(nodes)); inline);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nodes)) != 0 {
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(nodes), 0u32)
        );
        let first = e.mem.u32(element);
        let transform = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(first))
        );
        copy_bytes(e, transform, old_transform, 0x34);
    }
    let mut had_preloaded_model = false;
    let preloaded = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, data.addr() + 0x10)
    );
    if preloaded != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_b460,
            crate::dispatch::refs::increment(e, crate::word_as(data.addr() + 0xc))
        );
        had_preloaded_model = true;
    }
    let flag_b = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b200, crate::cell_refs::scene::loaded_reference_underwater(e, crate::word_as(reference)); registers reference).u8();
    let swap_flags: u32 = e.global(0x011d_df38);
    let flag_c = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(swap_flags),
            crate::word_as(0u32)
        )
    ; words swap_flags, 0u32))
    .u8();
    e.vcall(reference.addr(), 0x1cc, &args![0u32, 1u32]);
    if flag_b != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b240, crate::cell_refs::scene_effects::clamped_reference_count(e, crate::word_as(reference), crate::word_as(1u32)); registers reference, 1u32);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(swap_flags),
            crate::word_as(flag_c as u32)
        )
    ; words swap_flags, flag_c as u32);
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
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
        0x0042_e150,
        crate::extra_data::more_setters::set_model_swap(
            e,
            crate::word_as(list),
            crate::word_as(model),
            crate::word_as(form)
        )
    );
    e.vcall(reference.addr(), 0x48, &args![0x8000_0000u32]);
    let swap_object: u32 = e.global(0x011d_ea10);
    let word = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1ef0, crate::cell_refs::scene::load_reference(e, crate::word_as(swap_object), crate::word_as(reference), crate::word_as(word), 0u32, 0u8); words swap_object, reference, word, 0u32, 0u32);

    if e.vcall(reference.addr(), 0x1d0, &args![]).u32() != 0 {
        let new_root = e.vcall(reference.addr(), 0x1d0, &args![]).u32();
        let container = if new_root != 0 {
            e.vcall(new_root, 0xc, &args![]).u32()
        } else {
            0
        };
        let collision = if container != 0 {
            e.vcall(container, 0x10, &args![]).u32()
        } else {
            0
        };
        if collision != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6ab0,
                crate::forms::operations::bgsdestructibleobjectform_update_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(collision))
                )
            );
        }
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nodes)) != 0 {
            let new_nodes = e.mem.alloc(0x10);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_9110,
                crate::forms::lifecycle::bgsdestructibleobjectform_construct_3(
                    e,
                    crate::word_as(new_nodes)
                )
            );
            typed_call!(crate::forms::FAMILY, 0x0047_7230, crate::forms::impact_records::collect_damage_nodes(e, this, Ptr::new(new_root), Ptr::new(new_nodes)); inline);
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, new_nodes)) != 0 {
                carry_over_transform(e, reference, old_transform, new_nodes);
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_9140,
                crate::forms::lifecycle::bgsdestructibleobjectform_destruct(
                    e,
                    crate::word_as(new_nodes)
                )
            );
            e.mem.free(new_nodes);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_a270,
            crate::havok::display_streams::bhk_world_activate(
                e,
                crate::word_as(new_root),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        ; words new_root, 1u32, 1u32, 0u32);
    }
    if had_preloaded_model {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_78a0,
            crate::forms::methods::bgsdestructibleobjectform_invoke_queued_file_assign(
                e,
                crate::word_as(this)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9140,
        crate::forms::lifecycle::bgsdestructibleobjectform_destruct(e, crate::word_as(nodes))
    );
    e.mem.free(nodes);
    e.mem.free(old_transform);
}

fn swap_one_name(
    e: &mut Engine,
    state: &mut PathSwap,
    out: Ptr,
    size: u32,
    table: u32,
    count: u32,
    replacement: u32,
) -> bool {
    for index in 0..count {
        let name = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        let mut separator = 0u8;
        let mut found = {
            let parameters = args![Ptr::<()>::new(state.cursor), Ptr::<()>::new(name)];
            e.inline_helper().call(0x004b_75a0, &parameters).u32()
        };
        while found != 0 {
            let length = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(name))
            );
            if let Some(c) = separator_after(e, found, length) {
                separator = c;
                break;
            }
            found = {
                let parameters = args![
                    Ptr::<()>::new(found.wrapping_add(length)),
                    Ptr::<()>::new(name)
                ];
                e.inline_helper().call(0x004b_75a0, &parameters).u32()
            };
        }
        if found == 0 {
            continue;
        }
        let prefix = found.wrapping_sub(state.cursor);
        if prefix != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004b_7580,
                crate::dispatch::forward::globalfunc_forward_crt_memcpy_s(
                    e,
                    crate::word_as(Ptr::<()>::new(out.addr().wrapping_add(state.written))),
                    crate::word_as(size.wrapping_sub(state.written)),
                    crate::word_as(Ptr::<()>::new(state.cursor)),
                    crate::word_as(prefix)
                )
            );
            state.written = state.written.wrapping_add(prefix);
            e.mem.set_u8(out.addr().wrapping_add(state.written), 0);
        }
        let new_name = e.mem.u32(table.wrapping_add(replacement.wrapping_mul(4)));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(out),
                crate::word_as(size),
                crate::word_as(new_name)
            )
        );
        let new_length = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(new_name))
        );
        state.written = state.written.wrapping_add(new_length);
        e.mem
            .set_u8(out.addr().wrapping_add(state.written), separator);
        state.written = state.written.wrapping_add(1);
        e.mem.set_u8(out.addr().wrapping_add(state.written), 0);
        let old_length = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(name))
        );
        state.cursor = found.wrapping_add(old_length).wrapping_add(1);
        return true;
    }
    false
}

fn swap_one_texture(e: &mut Engine, lighting: u32, texture: u32, slot: u32, set: u32) -> bool {
    e.with_stack(0x10c, |e, block| {
        let fixed = block;
        let smart: Ptr = Ptr::new(block.addr() + 4);
        let buffer: Ptr = Ptr::new(block.addr() + 8);
        let name = e.vcall(texture, 0x9c, &[]).u32();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_af40, crate::forms::lifecycle::tesmodeltextureswap_initialize(e, crate::word_as(fixed), crate::word_as(name)));
        e.mem.set_u8(buffer.addr(), 0);
        let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(fixed)));
        let changed = typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, Ptr::new(text), buffer, 0x104); inline);
        let mut replaced = false;
        if changed && e.mem.i8(buffer.addr()) != 0 {
            engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(smart), engine_core::Ptr::new(0)));
            let tes: u32 = e.global(TES_SINGLETON);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(buffer), crate::word_as(smart), 0u8, 0u8); words tes, buffer, smart, 0u32, 0u32);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, smart)) != 0 {
                let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, smart));
                e.vcall(lighting, 0xf0, &args![slot, set, image]);
                replaced = true;
            }
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(smart)));
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed)));
        replaced
    })
}

fn swap_parameter_blocks(e: &mut Engine, base: u32) {
    if !(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        return;
    }
    let mut index = 0u32;
    while index < 2 {
        let block = base
            .wrapping_add(index.wrapping_mul(0x98))
            .wrapping_add(0x238);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b8_ad00,
            crate::shader::image_manager::endian(e, crate::word_as(block))
        );
        index += 1;
    }
}

fn swap_sound(e: &mut Engine, node: u32) {
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let sound = e.mem.u32(item);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2230,
            crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(sound))
        );
    }
}

fn swap_words(e: &mut Engine, first: u32, count: u32) {
    for index in 0..count {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(first + index * 4),
                0u32
            )
        );
    }
}

fn vector_words(e: &Engine, pointer: u32) -> [u32; 3] {
    [
        e.mem.u32(pointer),
        e.mem.u32(pointer + 4),
        e.mem.u32(pointer + 8),
    ]
}

fn walker_skips(e: &mut Engine, object: Ptr, context: Ptr) -> bool {
    let flags = e.mem.u32(context.addr() + 0x18);
    if flags & 1 != 0
        && engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(FIRST_EXCLUDED_CLASS),
                crate::word_as(object)
            )
        )
    {
        return true;
    }
    if flags & 2 != 0 {
        let inner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(SECOND_EXCLUDED_CLASS),
                crate::word_as(inner)
            )
        ) {
            return true;
        }
    }
    if flags & 2 != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object)) != 0 {
        let inner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
        if super::components::component_name_of(e, Ptr::new(inner)) != 0 {
            let inner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
            let name = super::components::component_name_of(e, Ptr::new(inner));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(ARROW_NAME)
                )
            ))
            .u32()
                == 0
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn weapon_data(this: Ptr<TesObjectWeap>) -> Ptr<ObjWeap> {
    this.at(TesObjectWeap::data)
}

fn weapon_type(e: &mut Engine, weapon: Ptr) -> i32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(weapon))
    )
}

fn x87_compare(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 > operand {
        0x00
    } else if st0 < operand {
        0x01
    } else {
        0x40
    }
}

// Typed from 00475400
pub fn bgs_destructible_object_form_get_destruction_form(e: &mut Engine, form: Ptr) -> Ptr {
    if form.is_null() {
        return Ptr::NULL;
    }
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    let base = form.addr();

    let at = |base: u32, offset: i32| -> u32 {
        if base == 0 {
            0
        } else {
            base.wrapping_add(offset as u32)
        }
    };
    let component = match form_type {
        0x15 | 0x16 | 0x17 | 0x1c | 0x27 => at(base, 0x68),
        0x18 => at(base, 0x14c),
        0x19 => at(base, 0x9c),
        0x1a => at(base, 0x144),
        0x1b => at(base, 0x7c),
        0x1d | 0x1e => at(base, 0x94),
        0x1f | 0x2e | 0x32 | 0x67 => at(base, 0x84),
        0x22 => at(at(base, -0x14), 0xc),
        0x25 => at(base, 0x54),
        0x26 => at(at(base, -0xc), 0x74),
        0x28 => at(base, 0xb4),
        0x29 => at(base, 0x88),
        0x2a | 0x2b => at(base, 0x104),
        0x2f => at(base, 0xa4),
        0x33 => at(base, 0x58),
        _ => 0,
    };
    Ptr::new(component)
}

// Typed from 00475ab0
pub fn total_actor_health(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    reference: Ptr,
) -> u32 {
    if e.vcall(reference.addr(), 0x100, &args![]).bool() {
        let interface = reference.addr() + 0xa4;
        let value = e.vcall(interface, 4, &args![0x10u32]).f64();
        truncate_low_word(value)
    } else {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        e.get(data, DestructibleObjectData::iHealth)
    }
}

// Typed from 00475b20
pub fn apply_stage_damage(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    reference: Ptr,
    damage: f32,
    _unused_3: u32,
) {
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let zero: f64 = e.global(ZERO);
    if data.is_null() || reference.is_null() || damage as f64 <= zero {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
    {
        return;
    }
    if e.vcall(reference.addr(), 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let max_health = typed_call!(crate::forms::FAMILY, 0x0047_5ab0, crate::forms::impact_records::total_actor_health(e, this, reference); inline);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let mut health = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b6b0,
        crate::extra_data::setters::object_health(e, crate::word_as(list))
    );
    let no_health: f64 = e.global(NO_HEALTH);
    if health as f64 == no_health {
        health = max_health as f32;
    }
    if health as f64 == zero {
        return;
    }
    let old_percentage = health_percentage(e, health, max_health);
    let mut new_health = to_float(health as f64 - damage as f64);
    if e.vcall(reference.addr(), 0x100, &args![]).bool() {
        let value = e.vcall(reference.addr() + 0xa4, 8, &args![0x10u32]).i32();
        new_health = value as f32;
    }
    if new_health as f64 <= zero {
        new_health = 0.0;
    }
    let mut new_percentage = health_percentage(e, new_health, max_health);
    if new_percentage == 0 && new_health as f64 > zero {
        new_percentage = 1;
    }

    let holder = e.mem.alloc(4);
    let root = e.vcall(reference.addr(), 0x1d0, &args![]).u32();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(root))
    );

    let mut crossed_end = 0u32;
    let mut earlier_end = 0u32;
    let mut crossed_model = 0u32;
    let mut crossed_damage_stage = 0u32;
    let mut earlier_damage_stage = 0u32;
    let mut crossed_rate = 0u32;
    let mut remaining_rate = 0u32;
    let hundred: f64 = e.global(HUNDRED);

    let mut index = 0u32;
    while index < e.get(data, DestructibleObjectData::cNumStages) as u32 {
        let stage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6a40,
            crate::forms::components::bgsdestructibleobjectform_get_p_data(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        ))
        .ptr();
        let stage_percentage = e.get(stage, DestructibleObjectStage::cHealthPercentage);
        if stage_percentage < old_percentage && stage_percentage >= new_percentage {
            let model_stage = e.get(stage, DestructibleObjectStage::cModelDamageStage);
            if model_stage != 0 {
                crossed_damage_stage = model_stage as u32;
            }
            let replacement = e.get(stage, DestructibleObjectStage::pReplacementModel);
            if !replacement.is_null() {
                crossed_model = replacement.addr();
            }
            crossed_rate = e.get(stage, DestructibleObjectStage::iSelfDamagePerSecond);
            crossed_end = index + 1;
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_5a90,
                crate::forms::records::stage_disable_object_set(e, crate::word_as(stage))
            ) {
                if e.vcall(reference.addr(), 0x224, &args![]).bool() {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x009b_c8f0,
                        crate::ai::projectile::fn_009bc8f0(e, crate::word_as(reference))
                    );
                } else {
                    engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_a500, crate::scripts::tesscript::script_add_pending_disabled_reference(e, crate::word_as(reference), 0u8); words reference, 0u32);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4530, crate::forms::tesform::set_delete(e, crate::word_as(reference), 1u8); words reference, 1u32);
                }
            }
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6a20,
                crate::forms::records::stage_destroy_object_set(e, crate::word_as(stage))
            ) {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4650, crate::forms::tesform::set_flag_800000(e, crate::word_as(reference), true); words reference, 1u32);
            }
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6a00,
                crate::forms::records::stage_cap_damage_set(e, crate::word_as(stage))
            ) {
                let product = stage_percentage as u32 * max_health;
                new_health = (x87_step(product as f64) / hundred).single();
                new_percentage = stage_percentage;
                break;
            }
        } else if old_percentage <= stage_percentage && new_percentage < stage_percentage {
            earlier_end = index + 1;
            let model_stage = e.get(stage, DestructibleObjectStage::cModelDamageStage);
            if model_stage != 0 {
                earlier_damage_stage = model_stage as u32;
            }
            remaining_rate = e.get(stage, DestructibleObjectStage::iSelfDamagePerSecond);
        }
        index += 1;
    }

    if new_health as f64 <= zero {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4650, crate::forms::tesform::set_flag_800000(e, crate::word_as(reference), true); words reference, 1u32);
    }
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
        0x0041_b6e0,
        crate::extra_data::setters::set_object_health(
            e,
            crate::word_as(list),
            crate::word_as(new_health)
        )
    );
    e.vcall(reference.addr(), 0x48, &args![0x8000_0000u32]);

    if crossed_end > earlier_end {
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)) {
            if crossed_model != 0 {
                swap_in_replacement_model(e, this, reference, crossed_model);
            } else if crossed_damage_stage > earlier_damage_stage {
                let node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_fcd0,
                    crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
                ))
                .ptr::<()>();
                typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e,
                    node,
                    crate::word_as::<u8>(crossed_damage_stage)); inline);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_a3c0, crate::cell_refs::operations::tes_object_refr_update_addon_node_sounds(e, crate::word_as(reference), 0u8); words reference, 0u32);
            }
        }
        if crossed_rate != 0 && new_health as f64 > zero {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(DESTRUCTIBLE_OBJECTS),
                    crate::word_as(reference),
                    crate::word_as(crossed_rate)
                )
            );
            remaining_rate = crossed_rate;
        } else {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0040_5430,
                crate::ai::combat_threat_map::remove_at(
                    e,
                    crate::word_as(DESTRUCTIBLE_OBJECTS),
                    crate::word_as(reference)
                )
            );
        }
    }

    let mut crossed = earlier_end;
    while crossed < crossed_end {
        let stage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6a40,
            crate::forms::components::bgsdestructibleobjectform_get_p_data(
                e,
                crate::word_as(this),
                crate::word_as(crossed)
            )
        ))
        .ptr();
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        e.call(0x005a_c750, &args![reference, list, 0x0020_0000u32]);
        let selector_word = if crossed_damage_stage != 0 {
            crossed_damage_stage
        } else if earlier_damage_stage != 0 {
            earlier_damage_stage
        } else {
            0
        };
        let selector = crate::word_as::<u8>(selector_word);
        let debris = e.get(stage, DestructibleObjectStage::pDebris);
        let count = e.get(stage, DestructibleObjectStage::iDebrisCount);
        if !debris.is_null() && count != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
                .into_ret()
                .ptr::<()>();
            let spawned = typed_call!(crate::forms::FAMILY, 0x0047_6dd0, crate::forms::impact_records::bgs_destructible_object_form_spawn_debris_at_debris_nodes(e, this, node, debris, selector, reference, count); inline);
            if spawned == 0 {
                let position = e.vcall(reference.addr(), 0x1f4, &args![]).u32();
                let copy = e.mem.alloc(12);
                copy_bytes(e, position, copy, 12);
                let scale = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7400,
                    crate::cell_refs::refr_ownership::scale(e, crate::word_as(reference))
                );
                let word = engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_a6f0,
                    crate::forms::run_004fa1a0::fn_004fa6f0(
                        e,
                        crate::word_as(debris),
                        crate::word_as(word),
                        crate::word_as(copy),
                        crate::word_as(count),
                        crate::word_as(scale)
                    )
                );
                e.mem.free(copy);
            }
        }
        let explosion = e.get(stage, DestructibleObjectStage::pExplosion);
        if !explosion.is_null() {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
                .into_ret()
                .ptr::<()>();
            let created = typed_call!(crate::forms::FAMILY, 0x0047_6cb0, crate::forms::impact_records::create_stage_explosions(e, this, node, explosion, selector, reference); inline);
            if created == 0 {
                create_explosion_near_bound(e, reference, holder, explosion);
            }
        }
        crossed += 1;
    }

    if new_health as f64 == zero {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_78a0,
            crate::forms::methods::bgsdestructibleobjectform_invoke_queued_file_assign(
                e,
                crate::word_as(this)
            )
        );
    }

    let threat_key = e.mem.alloc(4);
    let minus_one: f32 = e.global(MINUS_ONE);
    let mut result = minus_one;
    if remaining_rate != 0 {
        let setting_a = setting_float(e, 0x011c_e720);
        let setting_b = setting_float(e, 0x011c_f1b0);
        result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_7a50,
            crate::forms::impact_records::time_to_matching_stage(
                e,
                crate::word_as(this),
                crate::word_as(u32::from(new_percentage)),
                crate::word_as(setting_b),
                crate::word_as(setting_a),
                crate::word_as(threat_key)
            )
        ; words this, u32::from(new_percentage), setting_b, setting_a, threat_key))
        .f32();
        let limit = setting_float(e, 0x011c_eabc);
        if (limit as f64) < result as f64 {
            result = minus_one;
        }
    }
    if result as f64 == no_health {
        let setting_a = setting_float(e, 0x011c_e720);
        let setting_b = setting_float(e, 0x011c_f1b0);
        let candidate = e
            .call(
                0x0047_7970,
                &args![
                    this,
                    u32::from(new_percentage),
                    setting_b,
                    setting_a,
                    threat_key
                ],
            )
            .f32();
        if candidate as f64 != no_health {
            let difference = (x87_step(new_health as f64) - candidate as f64).value();
            let margin = setting_float(e, 0x011c_e1b8);
            if margin as f64 > difference {
                result = setting_float(e, 0x011c_ef20);
            }
        }
    }
    let threat_source: u32 = e.global(0x011f_1958);
    let threat_map = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(threat_source))
    );
    if result as f64 != no_health {
        let key = e.mem.u32(threat_key);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_54a0,
            crate::ai::combat_threat_map::add_threat_from_object(
                e,
                crate::word_as(threat_map),
                crate::word_as(reference),
                crate::word_as(key),
                crate::word_as(result)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_51e0,
            crate::ai::combat_threat_map::remove_threat(
                e,
                crate::word_as(threat_map),
                crate::word_as(reference)
            )
        );
    }
    e.mem.free(threat_key);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(holder))
    );
    e.mem.free(holder);
}

// Typed from 00476b20
pub fn round_health_up(e: &mut Engine, value: f32) -> f32 {
    let truncated = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4090, crate::magic::effect_processing::effectitem_query(e, crate::word_as(value)); registers value).f32();
    let zero: f64 = e.global(ZERO);

    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    let below_or_unordered = !((x87_step(truncated as f64) - value as f64).value() >= zero);
    let result = if below_or_unordered {
        let one: f64 = e.global(DESTRUCTIBLE_ONE);
        (x87_step(truncated as f64) + one).value()
    } else {
        truncated as f64
    };
    to_float(result)
}

// Typed from 00476cb0
pub fn create_stage_explosions(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    node: Ptr,
    explosion: Ptr,
    selector: u8,
    reference: Ptr,
) -> i32 {
    if node.is_null() {
        return 0;
    }
    let mut created = 0i32;
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, 0x0120_2e7cu32, crate::word_as(node))
    ) && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_55a0,
        crate::scene::bsrangenode::bs_range_node_set_current(
            e,
            crate::word_as(node),
            crate::word_as(selector)
        )
    ))
    .bool()
    {
        let transform = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let translation = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        let word = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        let mut words = vec![explosion.addr(), reference.addr(), reference.addr(), word];
        for i in 0..3 {
            words.push(e.mem.u32(translation + 4 * i));
        }
        for i in 0..9 {
            words.push(e.mem.u32(transform + 4 * i));
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_c9c0,
            crate::ai::explosion::fn_009ac9c0(
                e,
                crate::word_as(words[0]),
                crate::word_as(words[1]),
                crate::word_as(words[2]),
                crate::word_as(words[3]),
                crate::word_as(words[4]),
                crate::word_as(words[5]),
                crate::word_as(words[6]),
                crate::word_as(words[7]),
                crate::word_as(words[8]),
                crate::word_as(words[9]),
                crate::word_as(words[10]),
                crate::word_as(words[11]),
                crate::word_as(words[12]),
                crate::word_as(words[13]),
                crate::word_as(words[14]),
                crate::word_as(words[15])
            )
        );
        created += 1;
    }
    let children = e.vcall(node.addr(), 0xc, &args![]).u32();
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index)))).ptr::<()>();
            created =
                created.wrapping_add(typed_call!(crate::forms::FAMILY, 0x0047_6cb0, crate::forms::impact_records::create_stage_explosions(e, this, child, explosion, selector, reference); inline));
            index += 1;
        }
    }
    created
}

// Typed from 00476dd0
pub fn bgs_destructible_object_form_spawn_debris_at_debris_nodes(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    node: Ptr,
    debris: Ptr,
    selector: u8,
    reference: Ptr,
    count: u32,
) -> i32 {
    if node.is_null() {
        return 0;
    }
    let mut spawned = 0i32;
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, 0x0120_2e84u32, crate::word_as(node))
    ) && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_55a0,
        crate::scene::bsrangenode::bs_range_node_set_current(
            e,
            crate::word_as(node),
            crate::word_as(selector)
        )
    ))
    .bool()
    {
        let scale = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(reference))
        );
        let translation = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        let word = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_a6f0,
            crate::forms::run_004fa1a0::fn_004fa6f0(
                e,
                crate::word_as(debris),
                crate::word_as(word),
                crate::word_as(translation),
                crate::word_as(count),
                crate::word_as(scale)
            )
        );
        spawned += 1;
    }
    let children = e.vcall(node.addr(), 0xc, &args![]).u32();
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index)))).ptr::<()>();
            spawned =
                spawned.wrapping_add(typed_call!(crate::forms::FAMILY, 0x0047_6dd0, crate::forms::impact_records::bgs_destructible_object_form_spawn_debris_at_debris_nodes(e, this, child, debris, selector, reference, count); inline));
            index += 1;
        }
    }
    spawned
}

// Typed from 00476ec0
pub fn bgs_destructible_object_form_update_damage_stage_nodes(
    e: &mut Engine,
    node: Ptr,
    stage: u8,
) {
    if node.is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, 0x0120_2e8cu32, crate::word_as(node))
    ) {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00c4_55a0,
            crate::scene::bsrangenode::bs_range_node_set_current(
                e,
                crate::word_as(node),
                crate::word_as(stage)
            )
        );
    }
    let children = e.vcall(node.addr(), 0xc, &args![]).u32();
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index)))).ptr::<()>();
            typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e, child, stage); inline);
            index += 1;
        }
    }
}

// Typed from 00477090
pub fn repair_stage_health(e: &mut Engine, this: Ptr<BGSDestructibleObjectForm>, reference: Ptr) {
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let health = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b6b0,
        crate::extra_data::setters::object_health(e, crate::word_as(list))
    );
    let no_health: f64 = e.global(NO_HEALTH);
    if health as f64 == no_health {
        return;
    }
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let max = e.get(data, DestructibleObjectData::iHealth);
    let percentage = health_percentage(e, health, max);
    let mut previous_rate = 0u32;
    let mut previous_percentage = 100u8;
    let mut model = 0u32;
    let mut index = 0u32;
    while index < e.get(data, DestructibleObjectData::cNumStages) as u32 {
        let stage = stage_at(e, data, index);
        if e.get(stage, DestructibleObjectStage::cHealthPercentage) < percentage {
            if previous_rate == 0 {
                break;
            }
            let replacement = e.get(stage, DestructibleObjectStage::pReplacementModel);
            if !replacement.is_null() {
                model = replacement.addr();
            }
        }
        previous_rate = e.get(stage, DestructibleObjectStage::iSelfDamagePerSecond);
        previous_percentage = e.get(stage, DestructibleObjectStage::cHealthPercentage);
        index += 1;
    }
    if previous_percentage < percentage {
        let hundred: f64 = e.global(HUNDRED);
        let new_health = (x87_step(previous_percentage as f64) / hundred * max as f64).single();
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
            0x0041_b6e0,
            crate::extra_data::setters::set_object_health(
                e,
                crate::word_as(list),
                crate::word_as(new_health)
            )
        );
        if model != 0 {
            e.vcall(reference.addr(), 0x1cc, &args![0u32, 1u32]);
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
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
                0x0042_e150,
                crate::extra_data::more_setters::set_model_swap(
                    e,
                    crate::word_as(list),
                    crate::word_as(model),
                    crate::word_as(form)
                )
            );
        }
        {
            let parameters = args![this, reference, false];
            e.inline_helper().call(0x0047_6f50, &parameters).bool()
        };
    }
}

// Typed from 00477230
pub fn collect_damage_nodes(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    node: Ptr,
    array: Ptr,
) {
    if node.is_null() {
        return;
    }
    let children = e.vcall(node.addr(), 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let lookup = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(children))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(lookup))
    ) != 0
    {
        let filter = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_72e0,
            crate::forms::fields::bgsdestructibleobjectform_read_global_u32(e)
        );
        let lookup = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(children))
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_3830,
            crate::ai::methods::combatstate_get_2(
                e,
                crate::word_as(lookup),
                crate::word_as(filter)
            )
        ) {
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, children);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(array),
                    crate::word_as(slot)
                )
            );
            e.mem.free(slot);
        }
    }
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
        let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index)))).ptr::<()>();
        typed_call!(crate::forms::FAMILY, 0x0047_7230, crate::forms::impact_records::collect_damage_nodes(e, this, child, array); inline);
        index += 1;
    }
}

// Typed from 004772f0
pub fn damage_related_references(e: &mut Engine) {
    let scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, engine_core::Ptr::new(0x011f_6394))
    ))
    .f32();
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(DESTRUCTIBLE_OBJECTS))
    );

    let locals = e.mem.alloc(12);
    while position != 0 {
        e.mem.set_u32(locals, position);
        e.mem.set_u32(locals + 4, 0);
        e.mem.set_u32(locals + 8, 0);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_7f20,
            crate::pathing::navmesh_info_map::map_step(
                e,
                crate::word_as(DESTRUCTIBLE_OBJECTS),
                crate::word_as(locals),
                crate::word_as(locals + 4),
                crate::word_as(locals + 8)
            )
        );
        position = e.mem.u32(locals);
        let reference = e.mem.u32(locals + 4);
        let rate = e.mem.u32(locals + 8);
        if reference != 0
            && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
            && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
        {
            let damage = to_float(rate as f64 * scale as f64);
            let mode_pointer = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_3ea4))
            );
            if e.mem.u32(mode_pointer) == 1 {
                if e.vcall(reference, 0x100, &args![]).bool() {
                    e.vcall(reference, 0x338, &args![damage, 0.0f32, 0u32]);
                } else {
                    e.vcall(reference, 0x144, &args![damage, 1u32]);
                }
            } else {
                let queue = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0045_37b0,
                    crate::ai::actor_update::current_object(e)
                );
                engine_core::typed_call!(crate::task_queue::FAMILY, 0x0087_af50, crate::task_queue::interface::fn_0087af50(e, crate::word_as(queue), crate::word_as(reference), crate::word_as(damage), 1u8); words queue, reference, damage, 1u32);
            }
        }
    }
    e.mem.free(locals);
}

// Typed from 00477560
pub fn bgs_destructible_object_form_hide_small_debris(e: &mut Engine, node: Ptr) -> bool {
    let mut result = false;
    if node.is_null() {
        return result;
    }
    let mut hide = false;
    let collision = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b610,
        crate::dispatch::scene::collision_object(e, crate::word_as(node))
    )
    .addr();
    if collision != 0 {
        let shape = engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        );
        if shape != 0 {
            let out = e.mem.alloc(8);
            let value = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(shape), crate::word_as(out))
            )
            .addr();
            if engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(value))
            ) == 0x13
            {
                hide = true;
            }
            e.mem.free(out);
        }
    }
    if hide {
        result = true;
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 1u8); words node, 1u32);
    } else {
        let children = e.vcall(node.addr(), 0xc, &args![]).u32();
        if children != 0 {
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32();
            for index in 0..count {
                let child = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(
                        e,
                        crate::word_as(children),
                        crate::word_as(index)
                    )
                ))
                .ptr::<()>();
                if typed_call!(crate::forms::FAMILY, 0x0047_7560, crate::forms::impact_records::bgs_destructible_object_form_hide_small_debris(e, child); inline)
                {
                    result = true;
                }
            }
        }
    }
    result
}

// Typed from 00477a50
pub fn time_to_matching_stage(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    percentage: u8,
    radius_limit: f32,
    other_limit: f32,
    out: Ptr,
) -> f32 {
    let hundred: f64 = e.global(HUNDRED);
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let total_health = e.get(data, DestructibleObjectData::iHealth);
    let mut total = 0.0f32;
    let mut threshold = ((x87_step(total_health as f64) * percentage as f64) / hundred).single();
    let mut previous_rate = 0u32;
    let mut index = 0u32;
    loop {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
            break;
        }
        let stage = stage_at(e, data, index);
        let stage_percentage = e.get(stage, DestructibleObjectStage::cHealthPercentage);
        if stage_percentage < percentage {
            if previous_rate == 0 {
                break;
            }
            let health = e.get(data, DestructibleObjectData::iHealth);
            let here = ((x87_step(health as f64) * stage_percentage as f64) / hundred).single();
            total = (((x87_step(threshold as f64) - here as f64) / previous_rate as f64)
                + total as f64)
                .single();
            threshold = here;
            let explosion = e.get(stage, DestructibleObjectStage::pExplosion);
            if !explosion.is_null() {
                let radius = {
                    let parameters = args![explosion];
                    e.inline_helper().call(0x0047_7900, &parameters).f32()
                } as f64;
                if radius_limit as f64 <= radius {
                    let other = engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_78f0,
                        crate::pathing::navmesh_search::center_radius(e, crate::word_as(explosion))
                    ) as f64;
                    if other_limit as f64 <= other {
                        if !out.is_null() {
                            e.mem.set_u32(out.addr(), explosion.addr());
                        }
                        return total;
                    }
                }
            }
        }
        previous_rate = e.get(stage, DestructibleObjectStage::iSelfDamagePerSecond);
        index += 1;
    }
    e.global(MINUS_ONE)
}

// Typed from 00477f20
pub fn bgs_destructible_object_form_save(e: &mut Engine, this: Ptr<BGSDestructibleObjectForm>) {
    if e.get(this, BGSDestructibleObjectForm::pData).is_null() {
        return;
    }
    let header = e.mem.alloc(8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_81b0,
        crate::forms::lifecycle::bgsdestructibleobjectform_initialize_field_4(
            e,
            crate::word_as(Ptr::<()>::new(header))
        )
    );
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let health = e.get(data, DestructibleObjectData::iHealth);
    e.mem.set_u32(header, health);
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let count = e.get(data, DestructibleObjectData::cNumStages);
    e.mem.set_u8(header + 4, count);
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let flags = e.get(data, DestructibleObjectData::cFlags);
    e.mem.set_u8(header + 5, flags);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(header))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_DEST),
            crate::word_as(header),
            8u32
        )
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(header))
        );
    }
    e.mem.free(header);

    let record = e.mem.alloc(0x14);
    let mut index = 0u32;
    loop {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
            break;
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(record),
                crate::word_as(0u32),
                0x14u32
            )
        );
        e.mem.set_u8(record + 1, crate::word_as::<u8>(index));
        let current = |e: &Engine| {
            let data = e.get(this, BGSDestructibleObjectForm::pData);
            stage_at(e, data, index)
        };
        let stage = current(e);
        let percentage = e.get(stage, DestructibleObjectStage::cHealthPercentage);
        e.mem.set_u8(record, percentage);
        let stage = current(e);
        let rate = e.get(stage, DestructibleObjectStage::iSelfDamagePerSecond);
        e.mem.set_u32(record + 4, rate);
        let stage = current(e);
        let damage_stage = e.get(stage, DestructibleObjectStage::cModelDamageStage);
        e.mem.set_u8(record + 2, damage_stage);
        let stage = current(e);
        let stage_flags = e.get(stage, DestructibleObjectStage::cFlags);
        e.mem.set_u8(record + 3, stage_flags);
        let stage = current(e);
        let debris_count = e.get(stage, DestructibleObjectStage::iDebrisCount);
        e.mem.set_u32(record + 0x10, debris_count);
        let stage = current(e);
        let explosion = e.get(stage, DestructibleObjectStage::pExplosion);
        if !explosion.is_null() {
            let stage = current(e);
            let explosion = e.get(stage, DestructibleObjectStage::pExplosion);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, explosion));
            e.mem.set_u32(record + 8, id);
        }
        let stage = current(e);
        let debris = e.get(stage, DestructibleObjectStage::pDebris);
        if !debris.is_null() {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, debris));
            e.mem.set_u32(record + 0xc, id);
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            {
                let parameters = args![Ptr::<()>::new(record)];
                e.inline_helper().call(0x0047_8130, &parameters);
            };
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_DSTD),
                crate::word_as(record),
                0x14u32
            )
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            {
                let parameters = args![Ptr::<()>::new(record)];
                e.inline_helper().call(0x0047_8130, &parameters);
            };
        }
        let stage = current(e);
        let model = e.get(stage, DestructibleObjectStage::pReplacementModel);
        if !model.is_null() {
            {
                let arg0 = model;
                let arg1 = CHUNK_DMDL;
                let arg2 = CHUNK_DMDT;
                let arg3 = CHUNK_DMDS;
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_a520, crate::forms::file_records::tes_model_texture_swap_save(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers arg0, arg1, arg2, arg3)
            };
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56d0,
            crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_DSTF))
        );
        index += 1;
    }
    e.mem.free(record);
}

// Typed from 004781e0
pub fn bgs_destructible_object_form_load_chunk(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    file: Ptr,
) {
    if file.is_null() || this.is_null() {
        return;
    }
    let chunk = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_8600,
        crate::forms::operations::bgsdestructibleobjectform_update_operator_new(
            e,
            crate::word_as(this)
        )
    );
    let data: Ptr<DestructibleObjectData> = Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this)
    ));
    if chunk == CHUNK_DSTD {
        load_stage_chunk(e, file, data);
    } else if chunk == CHUNK_DEST {
        let header = e.mem.alloc(8);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_81b0,
            crate::forms::lifecycle::bgsdestructibleobjectform_initialize_field_4(
                e,
                crate::word_as(Ptr::<()>::new(header))
            )
        );
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
        );
        if size == 8 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(header), crate::word_as(0u32)); registers file, header, 0u32);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            ) != 0
            {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_3210,
                    crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(header))
                );
            }
            let health = e.mem.u32(header);
            e.set(data, DestructibleObjectData::iHealth, health);
            let count = e.mem.u8(header + 4);
            e.set(data, DestructibleObjectData::cNumStages, count);
            let flags = e.mem.u8(header + 5);
            e.set(data, DestructibleObjectData::cFlags, flags);
            if count != 0 {
                let stages = typed_call!(crate::forms::FAMILY, 0x0047_8e90, crate::forms::impact_records::allocate_stages(e, this, count); inline);
                e.set(data, DestructibleObjectData::pStagesArray, stages);
            }
        } else {
            let form = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(this),
                    0u32,
                    0x0118_32acu32,
                    0x0118_3028u32,
                    0u32
                )
            );
            let name = e.vcall(form, 0x130, &args![]).u32();
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            e.call(DESTRUCTIBLE_LOG_MESSAGE, &args![0x0101_a6c8u32, id, name]);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_8690,
                crate::forms::operations::bgsdestructibleobjectform_destruct(
                    e,
                    crate::word_as(this)
                )
            );
        }
        e.mem.free(header);
    }
}

// Typed from 004786e0
pub fn copy_destructible_data(e: &mut Engine, this: Ptr<BGSDestructibleObjectForm>, other: Ptr) {
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            0x0118_3040u32,
            0x0118_32acu32,
            0u32
        )
    );
    if cast == 0 {
        return;
    }
    let source: Ptr<DestructibleObjectData> = Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, cast)
    ));
    if source.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_8690,
            crate::forms::operations::bgsdestructibleobjectform_destruct(e, crate::word_as(this))
        );
        return;
    }
    if e.get(this, BGSDestructibleObjectForm::pData).is_null() {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x14u32)
        )
        .addr();
        let data = if block != 0 {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_51d0,
                crate::forms::lifecycle::bgsdestructibleobjectform_construct(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            ))
            .ptr()
        } else {
            Ptr::NULL
        };
        e.set(this, BGSDestructibleObjectForm::pData, data);
    } else {
        let mut index = 0u32;
        loop {
            let data = e.get(this, BGSDestructibleObjectForm::pData);
            if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
                break;
            }
            let stage = stage_at(e, data, index);
            if !stage.is_null() {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_52e0,
                    crate::forms::destroy::run_scalar_deleting_destructor_3(
                        e,
                        crate::word_as(stage),
                        1u32
                    )
                );
            }
            index += 1;
        }
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        let stages = e.get(data, DestructibleObjectData::pStagesArray);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(stages))
        );
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        e.set(data, DestructibleObjectData::pStagesArray, Ptr::NULL);
    }
    let data = e.get(this, BGSDestructibleObjectForm::pData);
    let flags = e.get(source, DestructibleObjectData::cFlags);
    e.set(data, DestructibleObjectData::cFlags, flags);
    let health = e.get(source, DestructibleObjectData::iHealth);
    e.set(data, DestructibleObjectData::iHealth, health);
    let count = e.get(source, DestructibleObjectData::cNumStages);
    e.set(data, DestructibleObjectData::cNumStages, count);
    if count != 0 {
        let stages = typed_call!(crate::forms::FAMILY, 0x0047_8e90, crate::forms::impact_records::allocate_stages(e, this, count); inline);
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        e.set(data, DestructibleObjectData::pStagesArray, stages);
        let mut index = 0u32;
        loop {
            let data = e.get(this, BGSDestructibleObjectForm::pData);
            if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
                break;
            }
            let from = stage_at(e, source, index);
            let to = stage_at(e, data, index);
            typed_call!(crate::forms::FAMILY, 0x0047_8fd0, crate::forms::impact_records::copy_replacement_stage(e, to, from); inline);
            index += 1;
        }
    }
}

// Typed from 00478900
pub fn compare_replacement_models(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    other: Ptr,
) -> bool {
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            0x0118_3040u32,
            0x0118_32acu32,
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    let theirs: Ptr<DestructibleObjectData> = Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, cast)
    ));
    let ours = e.get(this, BGSDestructibleObjectForm::pData);
    if theirs.is_null() || ours.is_null() {
        return !(theirs.is_null() && ours.is_null());
    }
    if e.get(ours, DestructibleObjectData::iHealth)
        != e.get(theirs, DestructibleObjectData::iHealth)
        || e.get(ours, DestructibleObjectData::cFlags)
            != e.get(theirs, DestructibleObjectData::cFlags)
        || e.get(ours, DestructibleObjectData::cNumStages)
            != e.get(theirs, DestructibleObjectData::cNumStages)
    {
        return true;
    }
    let mut index = 0u32;
    loop {
        let ours = e.get(this, BGSDestructibleObjectForm::pData);
        if index >= e.get(ours, DestructibleObjectData::cNumStages) as u32 {
            return false;
        }
        let a = stage_at(e, ours, index);
        let b = stage_at(e, theirs, index);
        if e.get(a, DestructibleObjectStage::cHealthPercentage)
            != e.get(b, DestructibleObjectStage::cHealthPercentage)
            || e.get(a, DestructibleObjectStage::iSelfDamagePerSecond)
                != e.get(b, DestructibleObjectStage::iSelfDamagePerSecond)
            || e.get(a, DestructibleObjectStage::cModelDamageStage)
                != e.get(b, DestructibleObjectStage::cModelDamageStage)
            || e.get(a, DestructibleObjectStage::cFlags)
                != e.get(b, DestructibleObjectStage::cFlags)
            || e.get(a, DestructibleObjectStage::pExplosion)
                != e.get(b, DestructibleObjectStage::pExplosion)
            || e.get(a, DestructibleObjectStage::pDebris)
                != e.get(b, DestructibleObjectStage::pDebris)
        {
            return true;
        }

        let model_a = e.get(a, DestructibleObjectStage::pReplacementModel);
        let model_b = e.get(b, DestructibleObjectStage::pReplacementModel);
        if model_a.is_null() != model_b.is_null() {
            return true;
        }
        if !model_a.is_null() && e.vcall(model_a.addr(), 0xc, &args![model_b]).u8() != 0 {
            return true;
        }
        index += 1;
    }
}

// Typed from 00478be0
pub fn bgs_destructible_object_form_init_item(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    owner: Ptr,
) {
    if e.get(this, BGSDestructibleObjectForm::pData).is_null() {
        return;
    }
    let mut index = 0u32;
    loop {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
            break;
        }
        let stage = stage_at(e, data, index);
        if !e.get(stage, DestructibleObjectStage::pExplosion).is_null() {
            resolve_stage_form(
                e,
                this,
                owner,
                index,
                8,
                0x0118_620c,
                [0x0101_a800, 0x0101_a898, 0x0101_a848],
            );
        }
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        let stage = stage_at(e, data, index);
        if !e.get(stage, DestructibleObjectStage::pDebris).is_null() {
            resolve_stage_form(
                e,
                this,
                owner,
                index,
                0xc,
                0x0118_61f4,
                [0x0101_a720, 0x0101_a7b8, 0x0101_a768],
            );
        }
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        let stage = stage_at(e, data, index);
        let model = e.get(stage, DestructibleObjectStage::pReplacementModel);
        if !model.is_null() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_aa80,
                crate::forms::texture_swaps::resolve(
                    e,
                    crate::word_as(model),
                    crate::word_as(owner)
                )
            );
        }
        index += 1;
    }
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() as i32;
    if (0x2a..=0x2b).contains(&form_type) {
        let health = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0b00,
            crate::forms::actor_base::get_health(e, crate::word_as(owner))
        );
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        e.set(data, DestructibleObjectData::iHealth, health);
    }
}

// Typed from 00478e90
pub fn allocate_stages(e: &mut Engine, _this: Ptr<BGSDestructibleObjectForm>, count: u8) -> Ptr {
    if count == 0 {
        return Ptr::NULL;
    }
    let array = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count as u32 * 4))
    )
    .addr();
    for index in 0..count as u32 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x18u32)
        )
        .addr();
        let stage = if block != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_8f70,
                crate::forms::lifecycle::bgsdestructibleobjectform_construct_2(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(array + index * 4, stage);
    }
    Ptr::new(array)
}

// Typed from 00478fd0
pub fn copy_replacement_stage(
    e: &mut Engine,
    this: Ptr<DestructibleObjectStage>,
    from: Ptr<DestructibleObjectStage>,
) {
    if from.is_null() {
        return;
    }
    let percentage = e.get(from, DestructibleObjectStage::cHealthPercentage);
    e.set(this, DestructibleObjectStage::cHealthPercentage, percentage);
    let rate = e.get(from, DestructibleObjectStage::iSelfDamagePerSecond);
    e.set(this, DestructibleObjectStage::iSelfDamagePerSecond, rate);
    let damage_stage = e.get(from, DestructibleObjectStage::cModelDamageStage);
    e.set(
        this,
        DestructibleObjectStage::cModelDamageStage,
        damage_stage,
    );
    let flags = e.get(from, DestructibleObjectStage::cFlags);
    e.set(this, DestructibleObjectStage::cFlags, flags);
    let explosion = e.get(from, DestructibleObjectStage::pExplosion);
    e.set(this, DestructibleObjectStage::pExplosion, explosion);
    let debris = e.get(from, DestructibleObjectStage::pDebris);
    e.set(this, DestructibleObjectStage::pDebris, debris);
    let count = e.get(from, DestructibleObjectStage::iDebrisCount);
    e.set(this, DestructibleObjectStage::iDebrisCount, count);
    let old_model = e.get(this, DestructibleObjectStage::pReplacementModel);
    if !old_model.is_null() {
        e.vcall(old_model.addr(), 0x10, &args![1u32]);
        e.set(this, DestructibleObjectStage::pReplacementModel, Ptr::NULL);
    }
    let source_model = e.get(from, DestructibleObjectStage::pReplacementModel);
    if !source_model.is_null() {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x20u32)
        )
        .addr();
        let model = if block != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_a3d0,
                crate::forms::component_parts::texture_swap_construct(e, crate::word_as(block))
            )
        } else {
            0
        };
        e.set(
            this,
            DestructibleObjectStage::pReplacementModel,
            Ptr::new(model),
        );
        let model = e.get(this, DestructibleObjectStage::pReplacementModel);
        e.vcall(model.addr(), 0x8, &args![source_model]);
    }
}

// Typed from 004b1680
pub fn form_type_index(_e: &mut Engine, form_type: u8) -> i32 {
    match form_type {
        4 => 36,
        5 => 38,
        7 => 52,
        8 => 56,
        9 => 55,
        11 => 54,
        12 => 53,
        13 => 24,
        14 => 67,
        16 => 70,
        18 => 25,
        19 => 17,
        20 => 16,
        21 => 0,
        22 => 34,
        23 => 44,
        24 => 1,
        25 => 2,
        27 => 3,
        28 => 4,
        29 => 5,
        30 => 6,
        31 => 7,
        32 => 8,
        33 => 72,
        34 => 43,
        35 => 45,
        36 => 9,
        37 => 10,
        38 => 22,
        39 => 23,
        40 => 11,
        41 => 21,
        42 => 12,
        43 => 13,
        44 => 14,
        45 => 15,
        46 => 20,
        47 => 18,
        48 => 31,
        49 => 57,
        50 => 66,
        51 => 33,
        52 => 19,
        53 => 58,
        54 => 59,
        71 => 49,
        73 => 50,
        74 => 26,
        75 => 27,
        76 => 28,
        77 => 29,
        78 => 30,
        79 => 32,
        81 => 35,
        82 => 37,
        85 => 39,
        86 => 40,
        87 => 41,
        88 => 42,
        91 => 46,
        93 => 51,
        94 => 47,
        95 => 48,
        97 => 64,
        102 => 71,
        103 => 73,
        104 => 74,
        106 => 75,
        107 => 76,
        108 => 77,
        109 => 78,
        110 => 79,
        111 => 80,
        112 => 81,
        113 => 82,
        114 => 83,
        115 => 84,
        116 => 85,
        117 => 86,
        _ => -1,
    }
}

// Typed from 004b1b60
pub fn form_type_name(e: &mut Engine, form_type: u8) -> u32 {
    let index = typed_call!(crate::forms::FAMILY, 0x004b_1680, crate::forms::impact_records::form_type_index(e, form_type); inline);
    if index >= 0 {
        return e.global(FORM_NAME_BY_INDEX + 4 * index as u32);
    }
    if let Some(&(_, slot)) = FORM_NAME_SLOTS.iter().find(|&&(t, _)| t == form_type) {
        return e.global(slot);
    }
    let mut form_type = form_type as u32;
    if form_type >= 0x79 {
        let name: u32 = e.global(FORM_NAME_BY_TYPE + 12 * form_type);
        e.call(LOG_MESSAGE, &args![INVALID_FORM_ID_MESSAGE, name]);
        form_type = 0;
    }
    e.global(FORM_NAME_BY_TYPE + 12 * form_type)
}

// Typed from 004b2800
pub fn pick_children(
    e: &mut Engine,
    object: Ptr,
    origin: Ptr,
    direction: Ptr,
    distance: f32,
    node: Ptr,
) -> bool {
    let mut hit = false;
    if object.is_null() || node.is_null() {
        return false;
    }
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4060,
        crate::dispatch::lifecycle::get_field_11(e, crate::word_as(object))
    ) != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
        )
    {
        return false;
    }
    if !{
        let parameters = args![node];
        e.inline_helper().call(0x004b_2960, &parameters).bool()
    } {
        return false;
    }

    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let locals = e.mem.alloc(0x1c);
    let centre_to_origin = locals + 0x10;
    crate::dispatch::copy_words(e, bound, locals, 4);
    let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, locals));
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(centre),
            crate::word_as(centre_to_origin),
            crate::word_as(origin)
        )
    );
    let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(centre_to_origin)); registers centre_to_origin).f64();
    let radius = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(locals))
    );
    e.mem.free(locals);
    if (x87_step(radius) + distance as f64).value() > length {
        let children = e.vcall(node.addr(), 0xc, &[]).u32();
        if children != 0 {
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).i32();
            for i in 0..count {
                let child = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(i))
                )
                .addr();
                if typed_call!(crate::forms::FAMILY, 0x004b_2800, crate::forms::impact_records::pick_children(e, object, origin, direction, distance, Ptr::new(child)); inline)
                {
                    hit = true;
                }
            }
        } else {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5fc0,
                crate::interface::interface_ranges::fn_00705fc0(
                    e,
                    crate::word_as(object),
                    crate::word_as(node)
                )
            );
            if engine_core::typed_call!(
                crate::collision::FAMILY,
                0x00e9_8e20,
                crate::collision::pick_results::pick_objects(
                    e,
                    crate::word_as(object),
                    crate::word_as(origin),
                    crate::word_as(direction),
                    true,
                );
                words object, origin, direction, 1u32
            ) {
                hit = true;
            }
        }
    }
    hit
}

// Typed from 004b29b0
pub fn make_tri_point(e: &mut Engine, radius: f32, color: Ptr, add_property: bool) -> u32 {
    let vertices = super::file_records::component_new_array(e, 12, 6, POINT3_EMPTY_CONSTRUCTOR);
    let scratch = e.mem.alloc(12);
    let square_root_of_two: f64 = e.global(SQUARE_ROOT_OF_TWO);
    let apex = (x87_step(radius as f64) * square_root_of_two).single();
    store_point(e, scratch, vertices, 0.0, 0.0, apex);
    store_point(e, scratch, vertices + 12, -radius, radius, 0.0);
    store_point(e, scratch, vertices + 24, radius, radius, 0.0);
    store_point(e, scratch, vertices + 36, radius, -radius, 0.0);
    store_point(e, scratch, vertices + 48, -radius, -radius, 0.0);
    let apex_below = (-x87_step(radius as f64) * square_root_of_two).single();
    store_point(e, scratch, vertices + 60, 0.0, 0.0, apex_below);
    e.mem.free(scratch);
    let colors = super::file_records::component_new_array(e, 16, 6, COLOR_ELEMENT_CONSTRUCTOR);
    fill_colors(e, colors, color.addr(), 6);
    let triangles = new_triangle_indices(e, &TRI_POINT_INDICES);
    let shape = new_tri_shape(e, 6, vertices, colors, 8, triangles);
    finish_shape(e, shape, add_property)
}

// Typed from 004b2eb0
#[allow(clippy::too_many_arguments)]
pub fn make_quad_box(
    e: &mut Engine,
    corner_0: Ptr,
    corner_1: Ptr,
    corner_2: Ptr,
    corner_3: Ptr,
    corner_4: Ptr,
    corner_5: Ptr,
    corner_6: Ptr,
    corner_7: Ptr,
    color: Ptr,
    add_property: bool,
) -> u32 {
    let vertices = super::file_records::component_new_array(e, 12, 8, POINT3_EMPTY_CONSTRUCTOR);
    let corners = [
        corner_0, corner_1, corner_2, corner_3, corner_4, corner_5, corner_6, corner_7,
    ];
    for (i, corner) in corners.iter().enumerate() {
        crate::dispatch::copy_words(
            e,
            corner.addr(),
            vertices + 12 * u32::try_from(i).unwrap(),
            3,
        );
    }
    let colors = super::file_records::component_new_array(e, 16, 8, COLOR_ELEMENT_CONSTRUCTOR);
    fill_colors(e, colors, color.addr(), 8);
    let triangles = new_triangle_indices(e, &QUAD_BOX_INDICES);
    let shape = new_tri_shape(e, 8, vertices, colors, 0x18, triangles);
    finish_shape(e, shape, add_property)
}

// Typed from 004b3570
#[allow(clippy::too_many_arguments)]
pub fn make_triangle(
    e: &mut Engine,
    x0: f32,
    y0: f32,
    z0: f32,
    x1: f32,
    y1: f32,
    z1: f32,
    x2: f32,
    y2: f32,
    z2: f32,
    color: Ptr,
    add_property: bool,
) -> u32 {
    let vertices = super::file_records::component_new_array(e, 12, 3, POINT3_EMPTY_CONSTRUCTOR);
    for (i, value) in [x0, y0, z0, x1, y1, z1, x2, y2, z2].iter().enumerate() {
        e.mem
            .set_f32(vertices + 4 * u32::try_from(i).unwrap(), *value);
    }
    let colors = super::file_records::component_new_array(e, 16, 3, COLOR_ELEMENT_CONSTRUCTOR);
    fill_colors(e, colors, color.addr(), 3);
    let triangles = new_triangle_indices(e, &TRIANGLE_INDICES);
    let shape = new_tri_shape(e, 3, vertices, colors, 2, triangles);
    finish_shape(e, shape, add_property)
}

// Typed from 004b3800
pub fn compute_cross_product(
    e: &mut Engine,
    this: Ptr<NiPoint3>,
    out: Ptr,
    other: Ptr<NiPoint3>,
) -> Ptr {
    let points: &Engine = e;

    let product = |i: u32, j: u32| {
        x87_mul(
            x87_load32(points.mem.u32(this.addr().wrapping_add(4 * i))),
            x87_m32(points.mem.u32(other.addr().wrapping_add(4 * j))),
        )
    };
    let component =
        |i: u32, j: u32| f32::from_bits(x87_store32(x87_sub(product(i, j), product(j, i))));
    let z = component(0, 1);
    let y = component(2, 0);
    let x = component(1, 2);
    typed_call!(leaf::FAMILY, 0x0041_6870, leaf::point3_new(e, out, x, y, z));
    out
}

// Typed from 004b3890
pub fn build_segment(
    e: &mut Engine,
    start: Ptr,
    start_color: Ptr,
    end: Ptr,
    end_color: Ptr,
    add_property: bool,
) -> u32 {
    let vertices = super::file_records::component_new_array(e, 12, 2, POINT3_EMPTY_CONSTRUCTOR);
    crate::dispatch::copy_words(e, start.addr(), vertices, 3);
    crate::dispatch::copy_words(e, end.addr(), vertices + 12, 3);
    let colors = super::file_records::component_new_array(e, 16, 2, COLOR_ELEMENT_CONSTRUCTOR);
    crate::dispatch::copy_words(e, start_color.addr(), colors, 4);
    crate::dispatch::copy_words(e, end_color.addr(), colors + 16, 4);
    let flags = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 2u32)
    )
    .addr();
    e.mem.set_u8(flags, 1);
    e.mem.set_u8(flags + 1, 0);
    let lines = new_lines(e, 2, vertices, colors, flags);
    finish_shape(e, lines, add_property)
}

// Typed from 004b3b90
pub fn make_rectangle(e: &mut Engine, radius: f32, color: Ptr, add_property: bool) -> u32 {
    let vertices = super::file_records::component_new_array(e, 12, 4, POINT3_EMPTY_CONSTRUCTOR);
    let colors = super::file_records::component_new_array(e, 16, 4, COLOR_ELEMENT_CONSTRUCTOR);
    let flags = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 4u32)
    )
    .addr();
    let scratch = e.mem.alloc(12);
    store_point(e, scratch, vertices, -radius, -radius, 0.0);
    store_point(e, scratch, vertices + 12, -radius, radius, 0.0);
    store_point(e, scratch, vertices + 24, radius, radius, 0.0);
    store_point(e, scratch, vertices + 36, radius, -radius, 0.0);
    e.mem.free(scratch);
    for i in 0..4 {
        crate::dispatch::copy_words(e, color.addr(), colors + 16 * i, 4);
        e.mem.set_u8(flags + i, 1);
    }
    let lines = new_lines(e, 4, vertices, colors, flags);
    finish_shape(e, lines, add_property)
}

// Typed from 004b3e60
pub fn snap_nodes(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    threshold: f32,
    _unused_3: u32,
    debug: bool,
) -> bool {
    let map = e.mem.alloc(0x10);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_9950,
        crate::forms::operations::globalfunc_construct(e, crate::word_as(map), 0x25u32)
    );

    let scratch = e.mem.alloc(0x100);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, scratch + 0x7c)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6a80,
        crate::dispatch::math::transform_new(e, crate::word_as(scratch))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, scratch + 0xf0)
    );
    let changed = snap_geometry(e, map, scratch, first, second, threshold, debug);
    e.mem.free(scratch);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_9cd0,
        crate::forms::operations::globalfunc_destruct_3(e, crate::word_as(map))
    );
    e.mem.free(map);
    changed
}

// Typed from 004b5260
pub fn find_first_collision_object(e: &mut Engine, object: Ptr) -> u32 {
    if object.is_null() {
        return 0;
    }
    let own = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b610,
        crate::dispatch::scene::collision_object(e, crate::word_as(object))
    )
    .addr();
    if own != 0 {
        return own;
    }
    let children = children_of(e, object);
    if children == 0 {
        return 0;
    }
    let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32();
    for i in 0..count {
        let child = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(i))
        )
        .addr();
        let found = typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, Ptr::new(child)); inline);
        if found != 0 {
            return found;
        }
    }
    0
}

// Typed from 004b52f0
pub fn greatest_value_index(e: &mut Engine, object: Ptr) -> u32 {
    if object.is_null() {
        return 0;
    }
    let mut best = 0u32;
    let children = children_of(e, object);
    if children != 0 {
        let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32();
        for i in 0..count {
            let child = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(i))
            )
            .addr();
            let found = typed_call!(crate::forms::FAMILY, 0x004b_52f0, crate::forms::impact_records::greatest_value_index(e, Ptr::new(child)); inline);
            if found != 0 {
                if best != 0 {
                    let best_value = e
                        .call(0x004b_5400, &engine_core::args![Ptr::<()>::new(best)])
                        .f32();
                    let found_value = e
                        .call(0x004b_5400, &engine_core::args![Ptr::<()>::new(found)])
                        .f32();

                    if found_value.partial_cmp(&best_value) != Some(std::cmp::Ordering::Greater) {
                        continue;
                    }
                }
                best = found;
            }
        }
    }
    let collision = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b610,
        crate::dispatch::scene::collision_object(e, crate::word_as(object))
    )
    .addr();
    let own = if collision != 0 {
        engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        )
    } else {
        0
    };
    if best != 0 {
        if own == 0 {
            return best;
        }
        let own_value = e
            .call(0x004b_5400, &engine_core::args![Ptr::<()>::new(own)])
            .f32();
        let best_value = e
            .call(0x004b_5400, &engine_core::args![Ptr::<()>::new(best)])
            .f32();
        if best_value > own_value {
            return best;
        }
    }
    own
}

// Typed from 004b5b20
pub fn remove_scabard(e: &mut Engine, node: Ptr) -> bool {
    if node.is_null() {
        return false;
    }
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32() {
        let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))).addr();
        if child != 0 {
            let name = super::components::component_name_of(e, Ptr::new(child));
            if name != 0 {
                if e.call(STRING_COMPARE, &args![name, SCABBARD_NAME]).u32() == 0 {
                    e.vcall(node.addr(), 0xf0, &args![index]);
                    return true;
                }
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_7ec0, crate::crt::string::strnicmp(e, crate::word_as(name), crate::word_as(FADE_NODE_PREFIX), 9u32)))
                    .u32()
                    == 0
                {
                    let below = children_of(e, Ptr::new(child));
                    return typed_call!(crate::forms::FAMILY, 0x004b_5b20, crate::forms::impact_records::remove_scabard(e, Ptr::new(below)); inline);
                }
            }
        }
        index += 1;
    }
    false
}

// Typed from 004b5bf0
pub fn has_morpher_controller(e: &mut Engine, object: Ptr) -> bool {
    if object.is_null() {
        return false;
    }
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(object),
            crate::word_as(MORPHER_CONTROLLER_CLASS)
        )
    )
    .addr()
        != 0
    {
        return true;
    }
    let children = children_of(e, object);
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
            if typed_call!(crate::forms::FAMILY, 0x004b_5bf0, crate::forms::impact_records::has_morpher_controller(e, Ptr::new(child)); inline) {
                return true;
            }
            index += 1;
        }
    }
    false
}

// Typed from 004b5c80
pub fn find_class_on_object(e: &mut Engine, object: Ptr) -> bool {
    if object.is_null() {
        return false;
    }
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(LOOKUP_CLASS_KEY),
            crate::word_as(object)
        )
    ) {
        return true;
    }
    let children = children_of(e, object);
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
            if typed_call!(crate::forms::FAMILY, 0x004b_5c80, crate::forms::impact_records::find_class_on_object(e, Ptr::new(child)); inline) {
                return true;
            }
            index += 1;
        }
    }
    false
}

// Typed from 004b5d10
pub fn remove_editor_markers(e: &mut Engine, node: Ptr) -> bool {
    let mut found = false;
    if node.is_null() {
        return found;
    }
    if e.global::<u32>(MARKER_ROOT) == 0 {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a80,
            crate::cell_refs::fields::modelloader_read_addon_node_name(e)
        );
        let extra = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(name))
        )
        .addr();
        if extra != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_5fa0,
                crate::forms::methods::globalfunc_test_extra_data_test(
                    e,
                    crate::word_as(Ptr::<()>::new(extra))
                )
            )
        {
            e.set_global(MARKER_ROOT, node.addr());
            let controller = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_c570,
                crate::scene::passes::get_controller(
                    e,
                    crate::word_as(node),
                    crate::word_as(MARKER_CONTROLLER_CLASS)
                )
            )
            .addr();
            if controller != 0 {
                let value = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_7bd0,
                    crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(controller))
                );
                e.set_global(MARKER_CONTROLLER, value);
            }
        }
    }
    if e.global::<u32>(MARKER_ROOT) == 0 {
        return found;
    }
    if super::components::component_name_of(e, node) != 0 {
        let name = super::components::component_name_of(e, node);
        if e.call(STRING_COMPARE, &args![name, EDITOR_MARKER_NAME])
            .u32()
            == 0
        {
            if e.global::<u32>(MARKER_CONTROLLER) != 0 {
                for marker in 0..4 {
                    let value = match marker {
                        0 => engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5f60,
                            crate::forms::fields::globalfunc_read_marker_word_a(e)
                        ),
                        1 => engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5f70,
                            crate::forms::fields::globalfunc_read_marker_word_b(e)
                        ),
                        2 => engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5f80,
                            crate::forms::fields::globalfunc_read_marker_word_c(e)
                        ),
                        3 => engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5f90,
                            crate::forms::fields::globalfunc_read_marker_word_d(e)
                        ),
                        _ => unreachable!(),
                    };
                    let controller: u32 = e.global(MARKER_CONTROLLER);
                    e.vcall(controller, 0x90, &args![value, 0u32]);
                }
            }
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            ) != 0
            {
                let parent = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
                );
                e.vcall(parent, 0xe8, &args![node]);
            }
            forget_marker_root(e, node);
            return true;
        }
    }
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32() {
        let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))).addr();
        if child != 0 {
            let below = children_of(e, Ptr::new(child));
            if below != 0 {
                found = typed_call!(crate::forms::FAMILY, 0x004b_5d10, crate::forms::impact_records::remove_editor_markers(e, Ptr::new(below)); inline);
                if found {
                    forget_marker_root(e, node);
                    return found;
                }
            }
        }
        index += 1;
    }
    forget_marker_root(e, node);
    found
}

// Typed from 004b6360
pub fn tint_scenegraph(e: &mut Engine, node: Ptr, colour: Ptr, effect_data: Ptr) {
    e.with_stack(4, |e, holder| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(holder), crate::word_as(effect_data)));
        let mut effect_data = effect_data;
        if effect_data.is_null() {
            let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x74u32));
            let object = if memory != 0 {
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_68b0, crate::shader::group_storage::construct(e, crate::word_as(memory))).addr()
            } else {
                0
            };
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(holder), crate::word_as(object)));
            effect_data = Ptr::new(typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, holder)
            ));
            for offset in [0x2cu32, 0x3c, 0x0c, 0x1c] {
                let x = e.mem.f32(colour.addr());
                let y = e.mem.f32(colour.addr().wrapping_add(4));
                let z = e.mem.f32(colour.addr().wrapping_add(8));
                let alpha: f32 = e.global(TINT_ALPHA);
                e.with_stack(16, |e, temporary| {
                    let made = e
                        .call(COLOUR_CONSTRUCT, &args![temporary, x, y, z, alpha])
                        .u32();
                    let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                    for word in 0..4 {
                        let value = e.mem.u32(made + 4 * word);
                        e.mem.set_u32(target + offset + 4 * word, value);
                    }
                });
            }
            for (offset, value) in [(0x5cu32, 9u32), (0x60, 10), (0x64, 1), (0x68, 4)] {
                let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                e.mem.set_u32(target + offset, value);
            }
        }
        let property = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(3u32)));
        let lighting = e
            .call(DYNAMIC_CAST, &args![CAST_CLASS, property])
            .u32();
        if lighting != 0 {
            let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_75c0, crate::shader::lighting_textures::set_effect_data(e, crate::word_as(lighting), crate::word_as(data)));
        }
        let children = children_of(e, node);
        if children != 0 {
            let mut index = 0u32;
            while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
                if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr() != 0 {
                    let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
                    typed_call!(crate::forms::FAMILY, 0x004b_6360, crate::forms::impact_records::tint_scenegraph(e, Ptr::new(child), colour, effect_data); inline);
                }
                index += 1;
            }
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(holder)));
    });
}

// Typed from 004b6630
pub fn un_tint_scenegraph(e: &mut Engine, node: Ptr) {
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(3u32))
    );
    let lighting = { let arg0 = CAST_CLASS; let arg1 = property; engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }.u32();
    if lighting != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_75c0,
            crate::shader::lighting_textures::set_effect_data(e, crate::word_as(lighting), 0)
        );
    }
    let children = children_of(e, node);
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr() != 0 {
                let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
                typed_call!(crate::forms::FAMILY, 0x004b_6630, crate::forms::impact_records::un_tint_scenegraph(e, Ptr::new(child)); inline);
            }
            index += 1;
        }
    }
}

// Typed from 004b68a0
pub fn count_until_object(e: &mut Engine, object: Ptr, context: Ptr) {
    if walker_skips(e, object, context) {
        return;
    }
    if object.addr() == e.mem.u32(context.addr() + 0x10) {
        let count = e.mem.u32(context.addr() + 0xc);
        e.mem.set_u32(context.addr() + 0x14, count);
    }
    let count = e.mem.u32(context.addr() + 0xc);
    e.mem.set_u32(context.addr() + 0xc, count.wrapping_add(1));
}

// Typed from 004b6a00
pub fn object_at_index(e: &mut Engine, object: Ptr, context: Ptr) {
    if walker_skips(e, object, context) {
        return;
    }
    if e.mem.u32(context.addr() + 0xc) == e.mem.u32(context.addr() + 0x14) {
        e.mem.set_u32(context.addr() + 0x10, object.addr());
    }
    let count = e.mem.u32(context.addr() + 0xc);
    e.mem.set_u32(context.addr() + 0xc, count.wrapping_add(1));
}

// Typed from 004b6ce0
pub fn notify_first_match(e: &mut Engine, object: Ptr) {
    if object.addr() == 0 {
        return;
    }
    if e.vcall(object.addr(), 0x1c, &[]).u32() != 0 {
        let property = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        );
        if property != 0 {
            let accepted = accepted_property(e, property);
            if accepted != 0 {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(accepted))
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_34f0,
                    crate::dispatch::refs::nothing_2(
                        e,
                        crate::word_as(NOTIFIED_OBJECT),
                        crate::word_as(accepted)
                    )
                );
            }
        }
        return;
    }
    let children = children_of(e, object);
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
            typed_call!(crate::forms::FAMILY, 0x004b_6ce0, crate::forms::impact_records::notify_first_match(e, Ptr::new(child)); inline);
            index += 1;
        }
    }
}

// Typed from 004b6e90
pub fn add_no_lighting_property_recurse(e: &mut Engine, object: Ptr) {
    if e.vcall(object.addr(), 0x18, &[]).u32() != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        ) == 0
    {
        let property = new_no_lighting_property(e);
        {
            let arg0 = object;
            let arg1 = property;
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        };
    }
    let children = children_of(e, object);
    if children != 0 {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
            if child != 0 {
                typed_call!(crate::forms::FAMILY, 0x004b_6e90, crate::forms::impact_records::add_no_lighting_property_recurse(e, Ptr::new(child)); inline);
            }
            index += 1;
        }
    }
}

// Typed from 004b6f90
pub fn prepare_object_with_no_lighting_recurse(e: &mut Engine, object: Ptr) {
    if e.vcall(object.addr(), 0x18, &[]).u32() != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        ) == 0
    {
        let property = new_no_lighting_property(e);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(property), crate::word_as(0x30u32), crate::word_as(1u32)); registers property, 0x30u32, 1u32);
        {
            let arg0 = object;
            let arg1 = property;
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        };
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(object))
        );
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(object), crate::word_as(0u32), crate::word_as(0u32)); words object, 0u32, 0u32);
        return;
    }
    let children = children_of(e, object);
    if children != 0 && {
        let parameters = args![Ptr::<()>::new(children)];
        e.inline_helper().call(0x004b_2960, &parameters).bool()
    } {
        let mut index = 0u32;
        while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32() {
            let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))).addr();
            if child != 0 {
                typed_call!(crate::forms::FAMILY, 0x004b_6f90, crate::forms::impact_records::prepare_object_with_no_lighting_recurse(e, Ptr::new(child)); inline);
            }
            index += 1;
        }
    }
}

// Typed from 004b70f0
pub fn set_item_values(e: &mut Engine, object: Ptr, value: f32) {
    if object.addr() == 0 {
        return;
    }
    let mut item = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(object))
    )
    .addr();
    while item != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1b20,
            crate::havok::decal_caster::set_float_at_10(
                e,
                crate::word_as(item),
                crate::word_as(value)
            )
        );
        item = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(item))
        );
    }
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(object)); registers object).u32() {
        let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(object), crate::word_as(index))).addr();
        if child != 0
            && engine_core::typed_call!(crate::draw_f::FAMILY, 0x0043_b300, crate::draw_f::helpers::is_kind_of(e, crate::word_as(ITEM_CLASS_KEY), crate::word_as(child)))
        {
            typed_call!(crate::forms::FAMILY, 0x004b_70f0, crate::forms::impact_records::set_item_values(e, Ptr::new(child), value); inline);
        }
        index += 1;
    }
}

// Typed from 004b7240
pub fn swap_platform_language_texture_path(e: &mut Engine, path: Ptr, out: Ptr, size: u32) -> bool {
    if path.addr() == 0 || out.addr() == 0 || size == 0 {
        return false;
    }
    let mut swapped = false;
    e.mem.set_u8(out.addr(), 0);
    let platform = u32::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_71a0,
        crate::dispatch::forward::globalfunc_forward(e)
    ));
    let language = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_7220,
        crate::dispatch::forward::get_current_tex_language(e)
    );
    let mut state = PathSwap {
        cursor: path.addr(),
        written: 0,
    };
    if swap_one_name(e, &mut state, out, size, PLATFORM_NAMES, 4, platform) {
        swapped = true;
    }
    if swap_one_name(e, &mut state, out, size, LANGUAGE_NAMES, 5, language) {
        swapped = true;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(out),
            crate::word_as(size),
            crate::word_as(state.cursor)
        )
    );
    swapped
}

// Typed from 004b7660
pub fn swap_platform_language_textures(e: &mut Engine, root: Ptr) -> bool {
    let mut replaced = false;
    if root.addr() == 0 {
        return false;
    }
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(root), crate::word_as(3u32))
    );
    let in_range = property != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(property))
        ))
        .i32()
            >= 8
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(property))
        ))
        .i32()
            <= 0xc;
    let lighting = if in_range { property } else { 0 };
    if lighting != 0 {
        let sets = e.vcall(lighting, 0xe8, &[]).u32() & 0xffff;
        for set in 0..sets {
            for slot in 0..6u32 {
                let texture = e.vcall(lighting, 0xf4, &args![slot, set]).u32();
                if texture != 0
                    && engine_core::typed_call!(
                        crate::draw_f::FAMILY,
                        0x0043_b300,
                        crate::draw_f::helpers::is_kind_of(
                            e,
                            crate::word_as(TEXT_CLASS_KEY),
                            crate::word_as(texture)
                        )
                    )
                    && swap_one_texture(e, lighting, texture, slot, set)
                {
                    replaced = true;
                }
            }
        }
    }
    let children = children_of(e, root);
    if children != 0 {
        let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(children)); registers children).u32();
        for index in 0..count {
            let child = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
            )
            .addr();
            if typed_call!(crate::forms::FAMILY, 0x004b_7660, crate::forms::impact_records::swap_platform_language_textures(e, Ptr::new(child)); inline)
            {
                replaced = true;
            }
        }
    }
    replaced
}

// Typed from 004b7920
pub fn fixed_strings_init_sdm(e: &mut Engine) {
    for (global, string) in FIXED_STRINGS {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 4u32)
        )
        .addr();
        let made = if block != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(string)
                )
            )
            .addr()
        } else {
            0
        };
        e.set_global(global, made);
    }
}

// Typed from 004b8cf0
pub fn release_fixed_strings(e: &mut Engine) {
    for (global, _) in FIXED_STRINGS {
        if global == FIXED_STRING_SPINE || global == FIXED_STRING_SPINE1 {
            continue;
        }
        let object: u32 = e.global(global);
        if object != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_9900,
                crate::forms::destroy::globalfunc_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(object)),
                    1u32
                )
            );
        }
    }
}

// Typed from 004b99b0
pub fn initialize_buckets(e: &mut Engine, this: Ptr<NiTMap>, hash_size: u32) -> Ptr<NiTMap> {
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.set(this, NiTMap::m_uiHashSize, hash_size);
    e.set(this, NiTMap::m_uiCount, 0);
    let bytes = hash_size << 2;
    let table = { let arg0 = bytes; engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(arg0)); registers arg0) }.u32();
    e.set(this, NiTMap::m_ppkHashTable, table);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 004b9b20
pub fn copy_key_values(e: &mut Engine, this: Ptr<NiTMap>, key: u32, out: Ptr) -> bool {
    let bucket = e.vcall(this.addr(), 4, &args![key]).u32();
    let table = e.get(this, NiTMap::m_ppkHashTable);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let it = Ptr::<VertexDistMapItem>::new(item);
        let item_key = e.get(it, VertexDistMapItem::m_key);
        if e.vcall(this.addr(), 8, &args![key, item_key]).bool() {
            let words = [
                e.get(it, VertexDistMapItem::m_val_word_0),
                e.get(it, VertexDistMapItem::m_val_word_1),
                e.get(it, VertexDistMapItem::m_val_word_2),
            ];
            for (i, word) in words.into_iter().enumerate() {
                e.mem
                    .set_u32(out.addr().wrapping_add(4 * u32::try_from(i).unwrap()), word);
            }
            return true;
        }
        item = e.get(it, VertexDistMapItem::m_pkNext);
    }
    false
}

// Typed from 0051e420
pub fn tes_object_weap_init_item(e: &mut Engine, this: Ptr<TesObjectWeap>) {
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let weapon = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4da0,
        crate::forms::bgsbipedmodellist::bgs_biped_model_list_init_item(
            e,
            Ptr::new(weapon + BIPED_MODEL_LIST),
            Ptr::new(weapon)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(weapon + SCRIPTABLE_FORM),
            crate::word_as(weapon)
        )
    );
    {
        let arg0 = weapon + ENCHANTABLE_FORM;
        let arg1 = weapon;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_3210, crate::forms::record_streams::tesenchantableform_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4bc0,
        crate::forms::bgsammoform::bgs_ammo_form_init_item(
            e,
            Ptr::new(weapon + AMMO_FORM),
            Ptr::new(weapon)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_8be0,
        crate::forms::impact_records::bgs_destructible_object_form_init_item(
            e,
            Ptr::new(weapon + DESTRUCTIBLE_FORM),
            Ptr::new(weapon)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        super::texture_swaps::resolve(e, Ptr::new(weapon + MODEL), Ptr::new(weapon))
    );
    {
        let arg0 = weapon + REPAIR_ITEM_LIST;
        let arg1 = weapon;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_b8e0, crate::forms::file_records::bgs_repair_item_list_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b6a0,
        crate::forms::bgspickupputdownsounds::bgs_pickup_putdown_sounds_init_item(
            e,
            crate::word_as(weapon + PICKUP_PUTDOWN_SOUNDS),
            crate::word_as(weapon)
        )
    );

    let id = e.call(GET_PROJECTILE, &args![this, 0u32]).u32();
    if id != 0 {
        let (form, id) = resolve_form_reference(e, this, id, TYPE_BGS_PROJECTILE);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_f4b0,
            crate::forms::operations::tesobjectweap_set_data(
                e,
                crate::word_as(this),
                crate::word_as(form)
            )
        );
        if e.call(GET_PROJECTILE, &args![this, 0u32]).u32() == 0 {
            report_missing_reference(e, this, id, MESSAGE_PROJECTILE);
        }
    }

    let id = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0051_f550,
        crate::ai::fields::middle_high_process_get_head_node(e, crate::word_as(this))
    )
    .addr();
    if id != 0 {
        let (form, id) = resolve_form_reference(e, this, id, TYPE_TES_EFFECT_SHADER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_f570,
            crate::forms::unplaced_a_005::weapons::set_word_218(
                e,
                crate::word_as(this),
                crate::word_as(form)
            )
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0051_f550,
            crate::ai::fields::middle_high_process_get_head_node(e, crate::word_as(this))
        )
        .addr()
            == 0
        {
            report_missing_reference(e, this, id, MESSAGE_SCOPE_EFFECT);
        }
    }
    let id = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_f4d0,
        crate::forms::unplaced_a_005::weapons::word_at_1cc(e, crate::word_as(this))
    );
    if id != 0 {
        let (form, id) = resolve_form_reference(e, this, id, TYPE_SPELL_ITEM);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_f4f0,
            crate::forms::methods::tesobjectweap_set_critical_data(
                e,
                crate::word_as(this),
                crate::word_as(form)
            )
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_f4d0,
            crate::forms::unplaced_a_005::weapons::word_at_1cc(e, crate::word_as(this))
        ) == 0
        {
            report_missing_reference(e, this, id, MESSAGE_SPELL_ITEM);
        }
    }
    let id = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0051_f510,
        crate::ai::fields::high_process_get_dialog_target(e, crate::word_as(this))
    )
    .addr();
    if id != 0 {
        let (form, id) = resolve_form_reference(e, this, id, TYPE_SPELL_ITEM);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0051_f530,
            crate::ai::fields::highprocess_write_u32_at_370(
                e,
                crate::word_as(this),
                crate::word_as(form)
            )
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0051_f510,
            crate::ai::fields::high_process_get_dialog_target(e, crate::word_as(this))
        )
        .addr()
            == 0
        {
            report_missing_reference(e, this, id, MESSAGE_VATS_SPELL_ITEM);
        }
    }

    for (offset, target_type, message) in RESOLVED_FIELDS {
        let id = e.mem.u32(weapon + offset);
        if id != 0 {
            let (form, id) = resolve_form_reference(e, this, id, target_type);
            e.mem.set_u32(weapon + offset, form.addr());
            if form.is_null() {
                report_missing_reference(e, this, id, message);
            }
        }
    }

    let zero: f64 = e.global(EQUIPMENT_ZERO);
    let data = weapon_data(this);
    if e.get(data, ObjWeap::fSpeed) as f64 <= zero {
        e.set(data, ObjWeap::fSpeed, 1.0f32);
    }
    if e.get(data, ObjWeap::fAttackMult) as f64 <= zero {
        e.set(data, ObjWeap::fAttackMult, 1.0f32);
    }
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_FORCE_NPCS_USE_AMMO))
    );
    if e.mem.u8(setting) != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0051_f590, crate::forms::operations::tesobjectweap_clear_data(e, crate::word_as(this), true); words this, true);
    }
    e.set(this, TesObjectWeap::bIsLoopingReload, 0);
    if e.get(data, ObjWeap::cReloadAnim) >= 0x13 {
        e.set(this, TesObjectWeap::bIsLoopingReload, 1);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00520ff0
pub fn obj_weap_endian(e: &mut Engine, this: Ptr<ObjWeap>) {
    for offset in ENDIAN_OFFSETS {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 00521730
pub fn tes_object_weap_save(e: &mut Engine, this: Ptr<TesObjectWeap>) {
    let weapon = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(weapon + FULL_NAME))
    );
    {
        let arg0 = weapon + MODEL;
        let arg1 = tag(b"MODL");
        let arg2 = tag(b"MODT");
        let arg3 = tag(b"MODS");
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_a520, crate::forms::file_records::tes_model_texture_swap_save(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers arg0, arg1, arg2, arg3)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9240,
        crate::forms::methods::tes_model_save_flags(
            e,
            crate::word_as(weapon + MODEL),
            crate::word_as(tag(b"MODD"))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(weapon + ICON),
            crate::word_as(tag(b"ICON"))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(weapon + MESSAGE_ICON),
            crate::word_as(tag(b"MICO"))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(weapon + SCRIPTABLE_FORM))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_bd70,
        crate::forms::methods::tes_enchantable_form_save(
            e,
            crate::word_as(weapon + ENCHANTABLE_FORM)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4af0,
        crate::forms::bgsammoform::bgs_ammo_form_save(e, crate::word_as(weapon + AMMO_FORM))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7f20,
        crate::forms::impact_records::bgs_destructible_object_form_save(
            e,
            crate::word_as(weapon + DESTRUCTIBLE_FORM)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b8a0,
        crate::forms::methods::bgs_repair_item_list_save(
            e,
            crate::word_as(weapon + REPAIR_ITEM_LIST)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9350,
        crate::forms::bgs_equip_type::save(e, crate::word_as(weapon + EQUIP_TYPE))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4d60,
        crate::forms::bgsbipedmodellist::bgs_biped_model_list_save(
            e,
            crate::word_as(weapon + BIPED_MODEL_LIST)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b560,
        crate::forms::methods::bgs_pickup_putdown_sounds_save(
            e,
            crate::word_as(weapon + PICKUP_PUTDOWN_SOUNDS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(weapon + SHELL_CASING_MODEL),
            crate::word_as(tag(b"MOD2")),
            crate::word_as(tag(b"MO2T"))
        )
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d010,
        crate::cell_refs::fields::bipedanim_test_bit_2_at_100(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_91d0,
            crate::forms::components::tes_model_save(
                e,
                crate::word_as(weapon + SCOPE_MODEL),
                crate::word_as(tag(b"MOD3")),
                crate::word_as(tag(b"MO3T"))
            )
        );
        let scope_effect = e.get(this, TesObjectWeap::pScopeEffect);
        if !scope_effect.is_null() {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, scope_effect));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(tag(b"EFSD")),
                    crate::word_as(id)
                )
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(weapon + WORLD_MODEL),
            crate::word_as(tag(b"MOD4")),
            crate::word_as(tag(b"MO4T"))
        )
    );
    for (model, model_chunk, texture_chunk) in SAVED_MOD_MODELS {
        {
            let arg0 = weapon + model;
            let arg1 = tag(&model_chunk);
            let arg2 = tag(&texture_chunk);
            let arg3 = tag(b"MODS");
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_a520, crate::forms::file_records::tes_model_texture_swap_save(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers arg0, arg1, arg2, arg3)
        };
    }
    save_string_chunk(e, weapon + EMBEDDED_WEAPON_NODE, *b"NNAM");
    save_string_chunk(e, weapon + VATS_ATTACK_NAME, *b"VANM");
    for (offset, chunk) in SAVED_FORM_FIELDS {
        let field = e.mem.u32(weapon + offset);
        if field != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, field));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(tag(&chunk)),
                    crate::word_as(id)
                )
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e00,
        crate::forms::tesform::save_data(e, crate::word_as(this))
    );

    let data = weapon + DATA;
    let projectile = save_block_with_form_id(
        e,
        this,
        0x118,
        (DATA, 0xCC),
        *b"DNAM",
        |e| typed_call!(crate::forms::FAMILY, 0x0052_0ff0, crate::forms::impact_records::obj_weap_endian(e, Ptr::new(data)); inline),
    );
    let critical = weapon + CRITICAL_DATA;
    let critical_effect =
        save_block_with_form_id(e, this, 0x1CC, (CRITICAL_DATA, 0x10), *b"CRDT", |e| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_5aa0,
                crate::cell_refs::tesland::fn_00535aa0(e, crate::word_as(critical))
            );
        });
    let vats = weapon + VATS_SPECIAL_DATA;
    let vats_effect =
        save_block_with_form_id(e, this, 0x370, (VATS_SPECIAL_DATA, 0x14), *b"VATS", |e| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_ff10,
                crate::forms::schedule::swap_three_words(e, crate::word_as(vats))
            );
        });
    let sound_level = e.get(this, TesObjectWeap::eSoundLevel);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(tag(b"VNAM")),
            crate::word_as(sound_level)
        )
    );
    e.mem.set_u32(weapon + 0x118, projectile);
    e.mem.set_u32(weapon + 0x1CC, critical_effect);
    e.mem.set_u32(weapon + 0x370, vats_effect);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00522d80
pub fn world_model_path(e: &mut Engine, this: Ptr<TesObjectWeap>) -> Ptr {
    let weapon = this.addr();
    if model_has_path(e, weapon + WORLD_MODEL) {
        return Ptr::new(weapon + WORLD_MODEL);
    }
    if weapon == 0 {
        Ptr::NULL
    } else {
        Ptr::new(weapon + MODEL)
    }
}

// Typed from 00522df0
pub fn select_model_for_mods(
    e: &mut Engine,
    this: Ptr<TesObjectWeap>,
    mods: u8,
    force_mods: bool,
) -> Ptr {
    let weapon = this.addr();
    let main_model = if weapon == 0 {
        Ptr::NULL
    } else {
        Ptr::new(weapon + MODEL)
    };
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(this))
    ))
    .u32()
        == 0
        && !force_mods
    {
        if model_has_path(e, weapon + WORLD_MODEL) {
            return Ptr::new(weapon + WORLD_MODEL);
        }
        return main_model;
    }
    let candidate = match (mods & 1 != 0, mods & 2 != 0, mods & 4 != 0) {
        (true, true, true) => WORLD_MODEL_MOD_123,
        (true, true, false) => WORLD_MODEL_MOD_12,
        (true, false, true) => WORLD_MODEL_MOD_13,
        (true, false, false) => WORLD_MODEL_MOD_1,
        (false, true, true) => WORLD_MODEL_MOD_23,
        (false, true, false) => WORLD_MODEL_MOD_2,
        (false, false, true) => WORLD_MODEL_MOD_3,
        (false, false, false) => 0,
    };
    let model = if candidate != 0 && model_has_path(e, weapon + candidate) {
        Ptr::new(weapon + candidate)
    } else {
        Ptr::NULL
    };
    if model.is_null()
        || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == NO_MOD_MODEL_FORM_ID
    {
        main_model
    } else {
        model
    }
}

// Typed from 00524ac0
pub fn nimatrix3_make_x_rotation(e: &mut Engine, this: Ptr, angle: f32) {
    let (sine, cosine) = e.with_stack(8, |e, slots| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69a0,
            crate::extra_data::records::sincos(
                e,
                crate::word_as(angle),
                crate::word_as(slots.addr() + 4),
                slots.addr()
            )
        );
        (e.mem.f32(slots.addr() + 4), e.mem.f32(slots.addr()))
    });
    let matrix = this.addr();
    for (index, value) in [1.0, 0.0, 0.0, 0.0, cosine, sine, 0.0, -sine, cosine]
        .into_iter()
        .enumerate()
    {
        e.mem
            .set_f32(matrix + 4 * u32::try_from(index).unwrap(), value);
    }
}

// Typed from 00524db0
pub fn tes_object_weap_expel_shell_casing(e: &mut Engine, this: Ptr<TesObjectWeap>, actor: Ptr) {
    if actor.is_null() || !e.vcall(actor.addr(), REFERENCE_IS_ACTOR_SLOT, &[]).bool() {
        return;
    }
    let model = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_00d0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_media_location_controllers(
            e,
            crate::word_as(this)
        )
    )
    .addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0
    {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    ) != 0
    {
        return;
    }
    let player: u32 = e.global(PLAYER_CHARACTER);
    let root = if actor.addr() == player {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_0be0,
            crate::ai::operations::player_character_get_current_3d(e, crate::word_as(player))
        )
    } else {
        e.vcall(actor.addr(), REFERENCE_GET_3D_SLOT, &[]).u32()
    };
    let node = e
        .call(FIND_NODE_BY_NAME, &args![root, SHELL_CASING_NODE_NAME])
        .u32();
    if node == 0 {
        return;
    }
    e.with_stack(LOCAL_BLOCK_SIZE, |e, block| {
        expel_from_node(e, this, actor, node, block.addr());
    });
}

// Typed from 00525340
pub fn normalize_direction(e: &mut Engine, vector: Ptr) {
    let base = vector.addr();
    let (x, y, z) = (e.mem.f32(base), e.mem.f32(base + 4), e.mem.f32(base + 8));

    let squared = (x87_step(x as f64) * x as f64
        + x87_step(y as f64) * y as f64
        + x87_step(z as f64) * z as f64)
        .single();
    let scale = if squared.to_bits() == 0 {
        0.0f32
    } else {
        let bits = squared.to_bits();
        let mut exponent: i16 = crate::word_as((bits >> 23).wrapping_sub(0x7f));
        let mut mantissa = bits & 0x7f_ffff;
        if exponent & 1 != 0 {
            mantissa |= 0x80_0000;
        }
        exponent >>= 1;
        let table: u32 = e.global(INVERSE_SQRT_TABLE);
        let entry = e.mem.u32(table + (mantissa >> 16) * 4);
        let root =
            f32::from_bits(crate::word_as::<u32>((i32::from(exponent) + 0x7f) << 23) | entry);
        to_float(1.0f64 / root as f64)
    };
    e.mem.set_f32(base, to_float(x as f64 * scale as f64));
    e.mem.set_f32(base + 4, to_float(y as f64 * scale as f64));
    e.mem.set_f32(base + 8, to_float(z as f64 * scale as f64));
}

// Typed from 005257a0
pub fn select_fire_node(
    e: &mut Engine,
    this: Ptr<TesObjectWeap>,
    result: Ptr,
    reference: Ptr,
) -> Ptr {
    let is_actor = e
        .vcall(reference.addr(), REFERENCE_IS_ACTOR_SLOT, &[])
        .bool();
    let actor = if is_actor { reference } else { Ptr::NULL };
    let process = if actor.is_null() {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
    };
    let player: u32 = e.global(PLAYER_CHARACTER);
    let is_player = actor.addr() == player;
    let position = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(reference))
    )
    .addr();
    let mut point = [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ];
    if !actor.is_null() {
        let height = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0088_53a0,
            crate::ai::actor_update::height(e, crate::word_as(actor))
        );
        let raised = to_float(height as f64 + f32::from_bits(point[2]) as f64);
        point[2] = raised.to_bits();
    }
    let mut done = false;
    if !actor.is_null() && process != 0 {
        let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(this))
        ))
        .u32();
        if (10..=13).contains(&weapon_type) {
            let biped = if is_player {
                let flag = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004e_af60,
                    crate::game_update::readers::third_person(e, crate::word_as(player))
                );
                engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), crate::word_as(flag)); words player, flag)
            } else {
                e.vcall(actor.addr(), ACTOR_GET_BIPED_SLOT, &[]).u32()
            };
            let weapon_node = e
                .vcall(process, PROCESS_GET_WEAPON_NODE_SLOT, &args![biped])
                .u32();
            if weapon_node != 0 {
                let translation = engine_core::typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(weapon_node))
                );
                point = [
                    e.mem.u32(translation),
                    e.mem.u32(translation + 4),
                    e.mem.u32(translation + 8),
                ];
            }
            done = true;
        }
    }
    if !done {
        let node = if process != 0 {
            e.vcall(reference.addr(), REFERENCE_NODE_SLOT, &[]).u32()
        } else {
            let root = if is_player {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0be0,
                    crate::ai::operations::player_character_get_current_3d(
                        e,
                        crate::word_as(player)
                    )
                )
            } else {
                e.vcall(reference.addr(), REFERENCE_GET_3D_SLOT, &[]).u32()
            };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_5700,
                crate::forms::components::tes_object_weap_get_fire_node(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(root))
                )
            )
            .addr()
        };
        if node != 0 {
            let translation = engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            );
            point = [
                e.mem.u32(translation),
                e.mem.u32(translation + 4),
                e.mem.u32(translation + 8),
            ];
        }
    }
    for (index, word) in point.into_iter().enumerate() {
        e.mem
            .set_u32(result.addr() + 4 * u32::try_from(index).unwrap(), word);
    }
    result
}

// Typed from 00580990
pub fn tes_weather_load(e: &mut Engine, this: Ptr<TESWeather>, file: Ptr) -> bool {
    let form_type = crate::word_as::<u8>(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ));
    if form_type != FORM_TYPE_WEATHER {
        return false;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), false); words this, 0u32);
    e.with_stack(0xb0, |e, locals| {
        let word = locals.addr();
        let buffer = locals.addr() + 0x10;
        loop {
            let chunk = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            );
            if chunk == 0 {
                break;
            }
            match chunk {
                CHUNK_ANAM => {
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_e3d0,crate::forms::record_loaders::load_texture(e,crate::word_as(base + 0x4c),crate::word_as(file)));
                }
                CHUNK_IAD_0..=0x4441_4906 => {
                    load_modifier(e, base, file, chunk - CHUNK_IAD_0, word);
                }
                WEATHER_CHUNK_MNAM => load_modifier(e, base, file, 1, word),
                WEATHER_CHUNK_NAM0 => load_colour_table(e, file, base + 0x108, 10, buffer),
                WEATHER_CHUNK_DATA => {
                    if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    ) == 0xf
                    {
                        let arg0 = base + 0xe0;
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(0xfu32)); registers file, arg0, 0xfu32);
                    } else if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    ) == 0xc
                    {
                        let arg0 = base + 0xe0;
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(0xcu32)); registers file, arg0, 0xcu32);
                        engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x0040_3d30,
                            crate::crt::mem::memset_wrapper(
                                e,
                                crate::word_as(base + 0xec),
                                crate::word_as(0xffu32),
                                3u32
                            )
                        );
                    }
                }
                WEATHER_CHUNK_EDID => {
                    let size = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                    e.with_stack(size, |e, name| {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(name), crate::word_as(0x200u32)); registers file, name, 0x200u32);
                        e.vcall(base, 0x134, &args![name]);
                    });
                }
                WEATHER_CHUNK_OBND => {
                    e.vcall(base, 0xe0, &args![file]);
                }
                WEATHER_CHUNK_MODL => {
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_92d0,crate::forms::models::load_model(e,crate::word_as(base + 0xc8),crate::word_as(file)));
                }
                CHUNK_BNAM => {
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_e3d0,crate::forms::record_loaders::load_texture(e,crate::word_as(base + 0x58),crate::word_as(file)));
                }
                WEATHER_CHUNK_CNAM => {
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_e3d0,crate::forms::record_loaders::load_texture(e,crate::word_as(base + 0x40),crate::word_as(file)));
                }
                WEATHER_CHUNK_DNAM => {
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_e3d0,crate::forms::record_loaders::load_texture(e,crate::word_as(base + 0x34),crate::word_as(file)));
                }
                WEATHER_CHUNK_ENAM => {
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_e3d0,crate::forms::record_loaders::load_texture(e,crate::word_as(base + 0x64),crate::word_as(file)));
                }
                WEATHER_CHUNK_FNAM => {
                    let mut count = 6u32;
                    if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
                    ) != 0x18
                    {
                        count -= 2;
                    }
                    let arg0 = base + 0xf0;
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(0x18u32)); registers file, arg0, 0x18u32);
                    if (engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    ) != 0)
                    {
                        swap_words(e, base + 0xf0, count);
                    }
                }
                WEATHER_CHUNK_HNAM => {
                    let arg0 = base + 0x200;
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(0x38u32)); registers file, arg0, 0x38u32);
                    if (engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    ) != 0)
                    {
                        swap_words(e, base + 0x200, 0xe);
                    }
                }
                CHUNK_INAM => {
                    let arg0 = base + 0x238;
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(0x130u32)); registers file, arg0, 0x130u32);
                    if (engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    ) != 0)
                    {
                        for set in 0..2u32 {
                            engine_core::typed_call!(crate::shader::FAMILY, 0x00b8_ad00, crate::shader::image_manager::endian(e, crate::word_as(base + 0x238 + set * 0x98)));
                        }
                    }
                }
                CHUNK_LNAM => {
                    let arg0 = base + 0x368;
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(4u32)); registers file, arg0, 4u32);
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
                            crate::crt::FAMILY,
                            0x0040_1080,
                            crate::crt::game_wrappers::swap_word_in_place(
                                e,
                                crate::word_as(base + 0x368),
                                0u32
                            )
                        );
                    }
                }
                WEATHER_CHUNK_ONAM => {
                    let arg0 = base + 0x64;
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(4u32)); registers file, arg0, 4u32);
                }
                WEATHER_CHUNK_PNAM => load_colour_table(e, file, base + 0x68, 4, buffer),
                WEATHER_CHUNK_SNAM => {
                    let block = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, 8u32)
                    )
                    .addr();
                    let sound = if block == 0 {
                        0
                    } else {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0058_13b0,
                            crate::forms::lifecycle::tesweather_load(
                                e,
                                crate::word_as(Ptr::<()>::new(block))
                            )
                        )
                        .addr()
                    };
                    e.mem.set_u32(word, sound);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(sound), crate::word_as(8u32)); registers file, sound, 8u32);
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
                                crate::word_as(sound)
                            )
                        );
                    }
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_5d50,
                        crate::forms::tesform::add_compile_index(
                            e,
                            crate::word_as(sound),
                            crate::word_as(file)
                        )
                    );
                    engine_core::typed_call!(crate::ai::FAMILY, 0x0090_5820, crate::ai::actor_state::highprocess_update_operator_new(e, crate::word_as(base + 0x1f8), crate::word_as(word)));
                }
                _ => {}
            }
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
            ) {
                break;
            }
        }
    });
    true
}

// Typed from 005813d0
pub fn tes_weather_save(e: &mut Engine, this: Ptr<TESWeather>) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2040,
        crate::forms::image_modifier::save_weather_modifiers(e, Ptr::new(base.wrapping_add(0x18)))
    );
    let tags = [
        WEATHER_CHUNK_DNAM,
        WEATHER_CHUNK_CNAM,
        CHUNK_ANAM,
        CHUNK_BNAM,
        WEATHER_CHUNK_ENAM,
        0x4d41_4e47,
        0x4d41_4e4a,
        0x4d41_4e4b,
    ];
    e.with_stack(0x20, |e, table| {
        for (i, tag) in tags.iter().enumerate() {
            e.mem
                .set_u32(table.addr() + 4 * u32::try_from(i).unwrap(), *tag);
        }
        let mut layer = 0i32;
        while layer < e.mem.i32(base.wrapping_add(0x368)) {
            let tag = e
                .mem
                .u32(table.addr().wrapping_add((layer as u32).wrapping_mul(4)));
            let texture = base
                .wrapping_add((layer as u32).wrapping_mul(0xc))
                .wrapping_add(0x34);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e370,
                crate::forms::methods::tes_texture_save(
                    e,
                    crate::word_as(texture),
                    crate::word_as(tag)
                )
            );
            layer += 1;
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(base.wrapping_add(0xc8)),
            crate::word_as(WEATHER_CHUNK_MODL),
            0x5444_4f4du32
        )
    );
    let layers = e.mem.u32(base.wrapping_add(0x368));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(CHUNK_LNAM),
            crate::word_as(layers)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(WEATHER_CHUNK_ONAM),
            crate::word_as(base.wrapping_add(0x64)),
            4u32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(WEATHER_CHUNK_PNAM),
            crate::word_as(base.wrapping_add(0x68)),
            0x18u32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(WEATHER_CHUNK_NAM0),
            crate::word_as(base.wrapping_add(0x108)),
            0x3cu32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(WEATHER_CHUNK_FNAM),
            crate::word_as(base.wrapping_add(0xf0)),
            6u32
        )
    );
    swap_parameter_blocks(e, base);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_INAM),
            crate::word_as(base.wrapping_add(0x238)),
            0x130u32
        )
    );
    swap_parameter_blocks(e, base);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(WEATHER_CHUNK_DATA),
            crate::word_as(base.wrapping_add(0xe0)),
            0xfu32
        )
    );
    let mut node = base.wrapping_add(0x1f8);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        swap_sound(e, node);
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let sound = e.mem.u32(item);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(WEATHER_CHUNK_SNAM),
                crate::word_as(sound),
                8u32
            )
        );
        swap_sound(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00581630
pub fn copy_weather_layers(e: &mut Engine, this: Ptr<TESWeather>, form: u32) {
    let base = this.addr();
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(WEATHER_TYPE_TES_FORM),
            crate::word_as(TYPE_TES_WEATHER),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let layers = e.mem.u32(source.wrapping_add(0x368));
    e.mem.set_u32(base.wrapping_add(0x368), layers);
    let mut layer = 0i32;
    while layer < e.mem.i32(base.wrapping_add(0x368)) {
        let offset = (layer as u32).wrapping_mul(0xc).wrapping_add(0x34);
        e.vcall(
            base.wrapping_add(offset),
            8,
            &args![source.wrapping_add(offset)],
        );
        layer += 1;
    }
    e.vcall(
        base.wrapping_add(0xc8),
        8,
        &args![source.wrapping_add(0xc8)],
    );
    for (offset, size) in [
        (0x64u32, 4u32),
        (0x68, 0x60),
        (0xe0, 0xf),
        (0x108, 0xf0),
        (0xf0, 0x18),
        (0x238, 0x130),
    ] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(base.wrapping_add(offset)),
                crate::word_as(source.wrapping_add(offset)),
                crate::word_as(size)
            )
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base.wrapping_add(0x1f8)))
    );
    let mut node = source.wrapping_add(0x1f8);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let record = if memory != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let second = e.mem.u32(e.mem.u32(item).wrapping_add(4));
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let first = e.mem.u32(e.mem.u32(item));
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x004b_0680,
                crate::animation::anim_note_receiver::construct_type(
                    e,
                    crate::word_as(memory),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            )
            .addr()
        } else {
            0
        };
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), record);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(base.wrapping_add(0x1f8)),
                    crate::word_as(slot)
                )
            );
        });
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00581880
pub fn compare_weather(e: &mut Engine, this: Ptr<TESWeather>, form: u32) -> bool {
    let base = this.addr();
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(WEATHER_TYPE_TES_FORM),
            crate::word_as(TYPE_TES_WEATHER),
            0u32
        )
    );
    if source == 0 {
        return true;
    }
    let mut theirs = source.wrapping_add(0x1f8);
    let mut mine = base.wrapping_add(0x1f8);
    let their_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(theirs))
    ))
    .u32();
    if their_count
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(mine))
        ))
        .u32()
    {
        return true;
    }
    while theirs != 0 && mine != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
        let my_sound = e.mem.u32(item);
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        let their_sound = e.mem.u32(item);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(
                e,
                crate::word_as(their_sound),
                crate::word_as(my_sound),
                8u32
            )
        ))
        .u32()
            != 0
        {
            return true;
        }
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
        mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine));
    }
    if e.mem.u32(base.wrapping_add(0x368)) != e.mem.u32(source.wrapping_add(0x368)) {
        return true;
    }
    let mut layer = 0i32;
    while layer < e.mem.i32(base.wrapping_add(0x368)) {
        let offset = (layer as u32).wrapping_mul(0xc).wrapping_add(0x34);
        if e.vcall(
            base.wrapping_add(offset),
            0xc,
            &args![source.wrapping_add(offset)],
        )
        .bool()
        {
            return true;
        }
        layer += 1;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    ) != 0)
    {
        return true;
    }
    if e.vcall(
        base.wrapping_add(0xc8),
        0xc,
        &args![source.wrapping_add(0xc8)],
    )
    .bool()
    {
        return true;
    }
    for (offset, size) in [
        (0xe0u32, 0xfu32),
        (0x108, 0xf0),
        (0xf0, 0x18),
        (0x64, 4),
        (0x68, 0x60),
        (0x238, 0x130),
    ] {
        let differs = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(
                e,
                crate::word_as(base.wrapping_add(offset)),
                crate::word_as(source.wrapping_add(offset)),
                crate::word_as(size)
            )
        ))
        .u32();
        if differs != 0 {
            return true;
        }
    }
    false
}

// Typed from 00581c00
pub fn tes_weather_make_default(e: &mut Engine, this: Ptr<TESWeather>) {
    let base = this.addr();
    e.set(this, TESWeather::iNumCloudLayers, 3);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(base + 0x34),
            crate::word_as(CLOUD_UPPER_NAME)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(base + 0x40),
            crate::word_as(CLOUD_HORIZON_NAME)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(base + 0x4c),
            crate::word_as(CLOUD_LOWER_NAME)
        )
    );
    e.mem.set_u8(base + 0x64, 0x33);
    for (offset, value) in [
        (0x68u32, 0x005b_4b46u32),
        (0x6c, 0x009b_9b9b),
        (0x70, 0x006c_5953),
        (0x74, 0x001c_140f),
    ] {
        e.mem.set_u32(base + offset, value);
    }
    for (offset, value) in [
        (0xe0u32, 0x33u8),
        (0xe3, 0xff),
        (0xe4, 0xff),
        (0xe5, 0xff),
        (0xe6, 0),
        (0xe7, 0xff),
        (0xe8, 0),
        (0xe9, 0xff),
        (0xea, 0x32),
        (0xeb, 0),
    ] {
        e.mem.set_u8(base + offset, value);
    }

    let far = x87_quiet_bits(e.global::<u32>(FOG_FAR_DEFAULT));
    e.mem.set_u32(base + 0xf8, far);
    let far = x87_quiet_bits(e.global::<u32>(FOG_FAR_DEFAULT));
    e.mem.set_u32(base + 0xf0, far);
    let power = x87_quiet_bits(e.global::<u32>(FOG_POWER_DEFAULT));
    e.mem.set_u32(base + 0xfc, power);
    let power = x87_quiet_bits(e.global::<u32>(FOG_POWER_DEFAULT));
    e.mem.set_u32(base + 0xf4, power);
    e.mem.set_u32(base + 0x104, x87_store32(1.0));
    e.mem.set_u32(base + 0x100, x87_store32(1.0));
    for (offset, value) in [
        (0x1b0u32, 0x0084_6c66u32),
        (0x108, 0x0084_6c66),
        (0x1b4, 0x0071_533e),
        (0x10c, 0x0071_533e),
        (0x1c0, 0x0071_533e),
        (0x118, 0x0071_533e),
        (0x1b8, 0x0084_6d66),
        (0x110, 0x0084_6d66),
        (0x1bc, 0x0010_0a05),
        (0x114, 0x0010_0a05),
        (0x1c4, 0x0010_0a05),
        (0x11c, 0x0010_0a05),
        (0x1c8, 0x005f_6db6),
        (0x120, 0x005f_6db6),
        (0x1cc, 0x00d1_9a83),
        (0x124, 0x00d1_9a83),
        (0x1d8, 0x00d1_9a83),
        (0x130, 0x00d1_9a83),
        (0x1d0, 0x0057_82a8),
        (0x128, 0x0057_82a8),
        (0x1d4, 0x0026_1b0f),
        (0x12c, 0x0026_1b0f),
        (0x1dc, 0x0026_1b0f),
        (0x134, 0x0026_1b0f),
        (0x150, 0x0025_2212),
        (0x154, 0x0085_7065),
        (0x160, 0x0085_7065),
        (0x158, 0x0035_221a),
        (0x15c, 0x0028_1c15),
        (0x164, 0x0028_1c15),
        (0x168, 0x0079_a5ff),
        (0x16c, 0x00ca_edff),
        (0x178, 0x00ca_edff),
        (0x170, 0x0049_9ae2),
        (0x174, 0x0076_4d34),
        (0x17c, 0x0076_4d34),
        (0x180, 0x0077_9ff2),
        (0x184, 0x00be_d9de),
        (0x190, 0x00be_d9de),
        (0x188, 0x009d_bdff),
        (0x18c, 0),
        (0x194, 0),
    ] {
        e.mem.set_u32(base + offset, value);
    }
}

// Typed from 005820a0
pub fn resolve_weather(e: &mut Engine, this: Ptr, owner: Ptr) {
    e.with_stack(4, |e, id_at| {
        for index in 0..6u32 {
            let slot = this.addr() + index * 4 + 4;
            if e.mem.u32(slot) == 0 {
                continue;
            }
            e.mem.set_u32(id_at.addr(), e.mem.u32(slot));
            if !owner.is_null() {
                let file = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4e60,
                    crate::forms::tesform::get_file(
                        e,
                        crate::word_as(owner),
                        crate::word_as(u32::MAX)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5d50,
                    crate::forms::tesform::add_compile_index(
                        e,
                        crate::word_as(id_at),
                        crate::word_as(file)
                    )
                );
            }
            let id = e.mem.u32(id_at.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let modifier = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(WEATHER_TYPE_TES_FORM),
                    crate::word_as(TYPE_IMAGE_SPACE_MODIFIER),
                    0u32
                )
            );
            e.mem.set_u32(slot, modifier);
            if e.mem.u32(slot) != 0 {
                continue;
            }
            let id = e.mem.u32(id_at.addr());
            if owner.is_null() {
                e.call(WEATHER_LOG, &args![MESSAGE_UNKNOWN_OWNER, id]);
            } else if e.call(NAME_LENGTH, &args![owner]).u32() != 0 {
                let name = e.vcall(owner.addr(), 0x130, &args![]).u32();
                e.call(WEATHER_LOG, &args![MESSAGE_NAMED_OWNER, id, name]);
            } else {
                let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
                e.call(WEATHER_LOG, &args![MESSAGE_OWNER_ID, id, owner_id]);
            }
        }
    });
}

// Typed from 005821b0
pub fn tes_image_space_modifiable_count_form_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    let source = as_modifiable_count_form(e, other);
    if source == 0 {
        return;
    }
    let mut index = 0u32;
    while index < 6 {
        let modifier = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_22a0,
            crate::forms::components::copy_component_get_stride(
                e,
                crate::word_as(source),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_1fb0,
            crate::forms::components::tesweather_set_stride(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(modifier)
            )
        );
        index += 1;
    }
}

// Typed from 00582220
pub fn tes_image_space_modifiable_count_form_compare_component(
    e: &mut Engine,
    this: Ptr,
    other: u32,
) -> bool {
    let source = as_modifiable_count_form(e, other);
    if source == 0 {
        return true;
    }
    let mut index = 0u32;
    while index < 6 {
        let mine = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_22a0,
            crate::forms::components::copy_component_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        if mine
            != engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_22a0,
                crate::forms::components::copy_component_get_stride(
                    e,
                    crate::word_as(source),
                    crate::word_as(index)
                )
            )
        {
            return true;
        }
        index += 1;
    }
    false
}

// Typed from 0058ea10
pub fn retain_default_impact_set(e: &mut Engine) {
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(DEFAULT_SET_ID))
    );
    let set = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_IMPACT_DATA_SET),
            0u32
        )
    );
    e.set_global(DEFAULT_SET, set);
    if e.global::<u32>(DEFAULT_SET) != 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let set = if block != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_e810,
            crate::forms::lifecycle::bgsimpactdataset_construct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    } else {
        0
    };
    e.set_global(DEFAULT_SET, set);
    let set = e.global::<u32>(DEFAULT_SET);
    e.vcall(set, 0x128, &args![DEFAULT_SET_ID, 1u32]);
    let set = e.global::<u32>(DEFAULT_SET);
    e.vcall(set, 0x134, &args![DEFAULT_SET_NAME]);
    let set = e.global::<u32>(DEFAULT_SET);
    let data_handler = e.global::<u32>(DATA_HANDLER);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_03b0, crate::forms::plugin_loading::add_form_to_data_handler(e, crate::word_as(data_handler), crate::word_as(set)); registers data_handler, set);
}

// Typed from 0058ec00
pub fn validate_impact_type(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ) != 0x5f
    {
        return false;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_DATA => {
                let arg0 = base + SLOTS;
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(0x30u32)); registers file, arg0, 0x30u32);
                if (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                ) != 0)
                {
                    for material in 0..12u32 {
                        engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1080,
                            crate::crt::game_wrappers::swap_word_in_place(
                                e,
                                crate::word_as(base + SLOTS + material * 4),
                                0u32
                            )
                        );
                    }
                }
            }
            CHUNK_EDID => {
                let size = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                e.with_stack(size, |e, name| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(name), crate::word_as(0x200u32)); registers file, name, 0x200u32);
                    e.vcall(base, 0x134, &args![name]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            _ => {}
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    true
}

// Typed from 0058edd0
pub fn resolve_impact_slots(e: &mut Engine, this: Ptr) {
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    e.with_stack(4, |e, id_at| {
        for material in 0..12u32 {
            let slot = this.addr() + SLOTS + material * 4;
            let id = e.mem.u32(slot);
            e.mem.set_u32(id_at.addr(), id);
            if id == 0 {
                continue;
            }
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(id_at),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(id_at.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let data = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TYPE_TES_FORM),
                    crate::word_as(TYPE_IMPACT_DATA),
                    0u32
                )
            );
            e.mem.set_u32(slot, data);
            if e.mem.u32(slot) != 0 {
                continue;
            }
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(this.addr(), 0x130, &args![]).u32();
            let id = e.mem.u32(id_at.addr());
            e.call(LOG, &args![MESSAGE_NO_IMPACT_DATA, id, name, form_id]);
        }
    });
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0058ef10
pub fn queue_impact_resources(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let set: Ptr = Ptr::new(this.addr().wrapping_sub(0x18));
    for material in 0..12u32 {
        let data = e.call(0x0058_e9d0, &args![set, material]).u32();
        if data == 0 {
            continue;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(data + 0x18))
        ) != 0
        {
            let model = if data != 0 { data + 0x18 } else { 0 };
            let loader = e.global::<u32>(MODEL_LOADER);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_3d30,
                crate::cell_refs::reference_queries::model_loader_queue_model(
                    e,
                    crate::word_as(loader),
                    crate::word_as(model),
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(1u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ; words loader, model, first, second, 1u32, 1u32, 0u32, 0u32);
        }
        let texture_set = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(data))
        );
        if texture_set != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0059_30e0,
                crate::forms::actor_forms::bgs_texture_set_queue_texture_set(
                    e,
                    crate::word_as(texture_set),
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 0058f080
pub fn impact_swap_save(e: &mut Engine, this: Ptr) {
    for material in 0..SWAP_MAPS {
        let map = e.mem.u32(this.addr() + material * 4);
        if map == 0 {
            continue;
        }

        e.with_stack(0x10, |e, words| {
            let record = words.addr();
            let position = record + 0xc;
            let first = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(map))
            );
            e.mem.set_u32(position, first);
            while e.mem.u32(position) != 0 {
                e.mem.set_u32(record, material);
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(map),
                        crate::word_as(position),
                        crate::word_as(record + 4),
                        crate::word_as(record + 8)
                    )
                );
                for at in [record + 4, record + 8] {
                    let data = e.mem.u32(at);
                    if data != 0 {
                        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, data));
                        e.mem.set_u32(at, id);
                    }
                }
                if (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1500,
                    crate::forms::fields::read_byte_order_flag(e)
                ) != 0)
                {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005a_6b10,
                        crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                            e,
                            crate::word_as(record)
                        )
                    );
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5990,
                    crate::forms::tesform::add_chunk_data(
                        e,
                        crate::word_as(CHUNK_IMPS),
                        crate::word_as(record),
                        0xcu32
                    )
                );
                if (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1500,
                    crate::forms::fields::read_byte_order_flag(e)
                ) != 0)
                {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005a_6b10,
                        crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                            e,
                            crate::word_as(record)
                        )
                    );
                }
            }
        });
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(CHUNK_IMPF),
            crate::word_as(this.addr() + SWAP_NAMES),
            crate::word_as(SWAP_NAMES_SIZE)
        )
    );
}

// Typed from 0058f180
pub fn read_impact_swaps(e: &mut Engine, this: Ptr, file: Ptr) {
    let chunk = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    );
    if chunk == CHUNK_IMPF {
        let arg0 = this.addr() + SWAP_NAMES;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(arg0), crate::word_as(SWAP_NAMES_SIZE)); registers file, arg0, SWAP_NAMES_SIZE);
    } else if chunk == CHUNK_IMPS {
        let record = e.with_stack(0xc, |e, record| {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(record),
                    crate::word_as(0u32),
                    0xcu32
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(record), crate::word_as(0xcu32)); registers file, record, 0xcu32);
            if (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            ) != 0)
            {
                engine_core::typed_call!(crate::forms::FAMILY, 0x005a_6b10, crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(e, crate::word_as(record)));
            }
            [0, 4, 8].map(|o| e.mem.u32(record.addr() + o))
        });
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_f740,
            crate::forms::components::bgsimpactdataset_update_allocate(
                e,
                crate::word_as(this),
                crate::word_as(record[0]),
                crate::word_as(record[1]),
                crate::word_as(record[2])
            )
        );
    }
}

// Typed from 0058f210
pub fn impact_swap_init_item(e: &mut Engine, this: Ptr, form: u32) {
    for material in 0..SWAP_MAPS {
        let map = e.mem.u32(this.addr() + material * 4);
        if map == 0 {
            continue;
        }
        let count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, map)
        );
        let (size, overflow) = count.overflowing_mul(12);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(
                e,
                crate::word_as(if overflow { u32::MAX } else { size })
            )
        )
        .addr();
        e.with_stack(4, |e, position| {
            let first = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(map))
            );
            e.mem.set_u32(position.addr(), first);
            let mut index = 0u32;
            while e.mem.u32(position.addr()) != 0 {
                let entry = block.wrapping_add(index.wrapping_mul(12));
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(map),
                        crate::word_as(position),
                        crate::word_as(entry + 4),
                        crate::word_as(entry + 8)
                    )
                );
                index = index.wrapping_add(1);
            }
        });
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
        );
        for index in 0..count {
            let entry = block.wrapping_add(index.wrapping_mul(12));
            let old = resolve_impact_data(e, form, entry + 4, MESSAGE_NO_OLD_DATA);
            let new = resolve_impact_data(e, form, entry + 8, MESSAGE_NO_NEW_DATA);
            if old != 0 || new != 0 {
                let map = e.mem.u32(this.addr() + material * 4);
                engine_core::typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_9a80,
                    crate::distant_terrain::tree_block::set_map_value(
                        e,
                        crate::word_as(map),
                        crate::word_as(old),
                        crate::word_as(new)
                    )
                );
            }
        }
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(block))
        );
        let map = e.mem.u32(this.addr() + material * 4);
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, map)
        ) == 0
        {
            delete_swap_map(e, this.addr(), material);
        }
    }
}

// Typed from 0058f4c0
pub fn copy_impact_swaps(e: &mut Engine, this: Ptr, source: u32) {
    for material in 0..SWAP_MAPS {
        delete_swap_map(e, this.addr(), material);
    }
    for material in 0..SWAP_MAPS {
        let map = e.mem.u32(source + material * 4);
        if map == 0 {
            continue;
        }
        for_each_pair(e, map, |e, old, new| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_f740,
                crate::forms::components::bgsimpactdataset_update_allocate(
                    e,
                    crate::word_as(this),
                    crate::word_as(material),
                    crate::word_as(old),
                    crate::word_as(new)
                )
            );
        });
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + SWAP_NAMES),
            crate::word_as(source + SWAP_NAMES),
            crate::word_as(SWAP_NAMES_SIZE)
        )
    );
}

// Typed from 0058f5c0
pub fn impact_swap_compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if other == 0 {
        return true;
    }
    for material in 0..SWAP_MAPS {
        let own = e.mem.u32(this.addr() + material * 4);
        let theirs = e.mem.u32(other + material * 4);
        if own == 0 || theirs == 0 {
            if own != 0 || theirs != 0 {
                return true;
            }
            continue;
        }
        let own_count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, own)
        );
        if own_count
            != engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, theirs)
            )
        {
            return true;
        }
        let differs = e.with_stack(0xc, |e, words| {
            let position = words.addr();
            let first = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(own))
            );
            e.mem.set_u32(position, first);
            while e.mem.u32(position) != 0 {
                e.mem.set_u32(position + 4, 0);
                e.mem.set_u32(position + 8, 0);
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_7f20,
                    crate::pathing::navmesh_info_map::map_step(
                        e,
                        crate::word_as(own),
                        crate::word_as(position),
                        crate::word_as(position + 4),
                        crate::word_as(position + 8)
                    )
                );
                let old = e.mem.u32(position + 4);
                if {
                    let parameters = args![Ptr::<()>::new(other), material, old];
                    e.inline_helper().call(0x0058_f6f0, &parameters).u32()
                } != e.mem.u32(position + 8)
                {
                    return true;
                }
            }
            false
        });
        if differs {
            return true;
        }
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + SWAP_NAMES),
            crate::word_as(other + SWAP_NAMES),
            crate::word_as(SWAP_NAMES_SIZE)
        )
    ))
    .u32()
        != 0
}

// Typed from 006128c0
pub fn tes_race_init_item(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    for (offset, target, message) in INIT_ITEM_REFERENCES {
        if e.mem.u32(base + offset) == 0 {
            continue;
        }
        let id = e.mem.u32(base + offset);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), id);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(slot.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let cast = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    0x0118_3028u32,
                    crate::word_as(target),
                    0u32
                )
            );
            e.mem.set_u32(base + offset, cast);
            if e.mem.u32(base + offset) == 0 {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                let name = e.vcall(base, 0x130, &args![]).u32();
                e.call(PRINT_ERROR, &args![message, id, name, form_id]);
            }
        });
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_d400,
        crate::forms::spell_lists::resolve(e, crate::word_as(base + 0x2c), crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bc30,
        crate::forms::reactions::resolve(e, Ptr::new(base + 0x40), this)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00612c90
pub fn copy_race(e: &mut Engine, this: Ptr, other: u32) {
    let source = as_race(e, other);
    if source == 0 {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    for offset in [0x504u32, 0x508] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(base + offset, word);
    }
    for sex in 0..2u32 {
        let voice = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_4780,
            crate::forms::components::tesnpc_get_step(
                e,
                crate::word_as(source),
                crate::word_as(sex)
            )
        )
        .addr();
        e.mem.set_u32(base + 0x4fc + 4 * sex, voice);
    }
    for sex in 0..2i32 {
        let hair = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3870,
            crate::forms::components::tesrace_get_stride(
                e,
                crate::word_as(Ptr::<()>::new(source)),
                crate::word_as(sex)
            )
        );
        e.mem.set_u32(base + 0x94 + 4 * sex as u32, hair);
    }
    for sex in 0..2i32 {
        let byte = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3100,
            crate::forms::components::tesrace_get_step(
                e,
                crate::word_as(Ptr::<()>::new(source)),
                crate::word_as(sex)
            )
        );
        e.mem.set_u8(base + 0x9c + sex as u32, byte);
    }
    let value = {
        let parameters = args![Ptr::<()>::new(source)];
        e.inline_helper().call(0x0061_3120, &parameters).f32()
    };
    e.mem.set_u32(base + 0xa0, x87_store32(f64::from(value)));
    let value = {
        let parameters = args![Ptr::<()>::new(source)];
        e.inline_helper().call(0x0061_3160, &parameters).f32()
    };
    e.mem.set_u32(base + 0xa4, x87_store32(f64::from(value)));
    let attributes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_adc0,
        crate::forms::bgs_explosion::data_block(e, crate::word_as(source))
    )
    .addr();
    e.vcall(base + 0x74, 8, &args![attributes]);
    let attributes = e
        .call(0x0061_30e0, &engine_core::args![Ptr::<()>::new(source)])
        .u32();
    e.vcall(base + 0x80, 8, &args![attributes]);
    for index in 0..7i32 {
        let at: Ptr = e
            .call(
                0x0061_30c0,
                &engine_core::args![Ptr::<()>::new(source), index],
            )
            .ptr();
        let byte = e.mem.u8(at.addr());
        e.mem.set_u8(base + 0x50 + 2 * index as u32, byte);
        let at: Ptr = e
            .call(
                0x0061_30c0,
                &engine_core::args![Ptr::<()>::new(source), index],
            )
            .ptr();
        let byte = e.mem.u8(at.addr() + 1);
        e.mem.set_u8(base + 0x51 + 2 * index as u32, byte);
    }
    for sex in 0..2u32 {
        let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_4210, crate::forms::actor_inventory::race_height(e, crate::word_as(source), crate::word_as(sex)); registers source, sex).f64();
        e.mem.set_u32(base + 0x60 + 4 * sex, x87_store32(value));
        let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_42d0, crate::forms::actor_inventory::race_weight(e, crate::word_as(source), crate::word_as(sex)); registers source, sex).f64();
        e.mem.set_u32(base + 0x68 + 4 * sex, x87_store32(value));
    }
    let word = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004f_d380,
        crate::cell_refs::records::tes_world_space_get_parent_world_simple(
            e,
            crate::word_as(source)
        )
    )
    .addr();
    e.mem.set_u32(base + 0x70, word);
    for sex in 0..2i32 {
        for part in 0..8i32 {
            let model = {
                let parameters = args![Ptr::<()>::new(source), sex, part];
                e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
            };
            let name = e.vcall(model.addr(), 0x14, &[]).u32();
            typed_call!(crate::forms::FAMILY, 0x0061_39b0, crate::forms::impact_records::set_head_part_name(e, this, sex, part, name); inline);
            let texture = {
                let parameters = args![Ptr::<()>::new(source), sex, part];
                e.inline_helper().call(0x0061_3b20, &parameters).ptr::<()>()
            };
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
            );
            {
                let parameters = args![this, sex, part, text];
                e.inline_helper().call(0x0061_3b60, &parameters);
            };
        }
    }
    for sex in 0..2i32 {
        for part in 0..3i32 {
            let texture = {
                let parameters = args![Ptr::<()>::new(source), sex, part];
                e.inline_helper().call(0x0061_3bb0, &parameters).u32()
            };
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
            );
            {
                let parameters = args![this, sex, part, text];
                e.inline_helper().call(0x0061_3c00, &parameters);
            };
        }
        for part in 0..3i32 {
            let model = {
                let parameters = args![Ptr::<()>::new(source), sex, part];
                e.inline_helper().call(0x0061_3a20, &parameters).ptr::<()>()
            };
            let name = e.vcall(model.addr(), 0x14, &[]).u32();
            typed_call!(crate::forms::FAMILY, 0x0061_3a60, crate::forms::impact_records::set_body_part_name(e, this, sex, part, name); inline);
        }
        let body: Ptr = e
            .call(
                0x0061_31a0,
                &engine_core::args![Ptr::<()>::new(source), sex],
            )
            .ptr();
        let name = e.vcall(body.addr(), 0x14, &[]).u32();
        typed_call!(crate::forms::FAMILY, 0x0061_3ad0, crate::forms::impact_records::set_race_model_name(e, this, sex, name); inline);
    }
    for hair in [true, false] {
        let mut node = race_feature_list(e, source, hair);
        if hair {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3850,
                crate::forms::lifecycle::tesrace_invoke_hair_list(e, this)
            );
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3950,
                crate::forms::lifecycle::tesrace_invoke_eye_list(e, this)
            );
        }
        while node != 0 {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(at) == 0 {
                break;
            }
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let list = race_feature_list(e, this.addr(), hair);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(list),
                    crate::word_as(at)
                )
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    for sex in 0..2u32 {
        let to = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9fb0,
            crate::scripts::methods::tesscriptfunctions_get_offset_4(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        );
        let from = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9fb0,
            crate::scripts::methods::tesscriptfunctions_get_offset_4(
                e,
                crate::word_as(source),
                crate::word_as(sex)
            )
        );
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_29a0, crate::facegen::coords::copy_coordinates(e, crate::word_as(from), crate::word_as(to), 0u8, 0u8); words from, to, 0u32, 0u32);
    }
    let word = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7350, crate::forms::fields::tesnpc_read_u16_at_4f8(e, crate::word_as(source)); registers source).u16();
    e.mem.set_u16(base + 0x4f8, word);
}

// Typed from 006131c0
pub fn compare_races(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let source = as_race(e, other);
    if source == 0 {
        return true;
    }
    let base = this.addr();
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5270, crate::forms::tesform::compare_all_components(e, crate::word_as(this), crate::word_as(source)); registers this, source).u8() != 0 {
        return true;
    }
    let data = e
        .call(0x0061_3790, &engine_core::args![Ptr::<()>::new(source)])
        .u32();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(base + 0x50),
            crate::word_as(data),
            0x24u32
        )
    ))
    .u32()
        != 0
    {
        return true;
    }
    for offset in [0x504u32, 0x508] {
        if e.mem.u32(base + offset) != e.mem.u32(source + offset) {
            return true;
        }
    }
    for sex in 0..2u32 {
        let mine = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_4780,
            crate::forms::components::tesnpc_get_step(e, crate::word_as(this), crate::word_as(sex))
        )
        .addr();
        if mine
            != engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_4780,
                crate::forms::components::tesnpc_get_step(
                    e,
                    crate::word_as(source),
                    crate::word_as(sex)
                )
            )
            .addr()
        {
            return true;
        }
    }
    for sex in 0..2i32 {
        let mine = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3870,
            crate::forms::components::tesrace_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        );
        if mine
            != engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3870,
                crate::forms::components::tesrace_get_stride(
                    e,
                    crate::word_as(Ptr::<()>::new(source)),
                    crate::word_as(sex)
                )
            )
        {
            return true;
        }
    }
    for sex in 0..2i32 {
        let mine = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3100,
            crate::forms::components::tesrace_get_step(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        ) as i8;
        if mine
            != engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3100,
                crate::forms::components::tesrace_get_step(
                    e,
                    crate::word_as(Ptr::<()>::new(source)),
                    crate::word_as(sex)
                )
            ) as i8
        {
            return true;
        }
    }
    let mine = f64::from({
        let parameters = args![this];
        e.inline_helper().call(0x0061_3120, &parameters).f32()
    });
    if mine
        != f64::from({
            let parameters = args![Ptr::<()>::new(source)];
            e.inline_helper().call(0x0061_3120, &parameters).f32()
        })
    {
        return true;
    }
    let mine = f64::from({
        let parameters = args![this];
        e.inline_helper().call(0x0061_3160, &parameters).f32()
    });
    if mine
        != f64::from({
            let parameters = args![Ptr::<()>::new(source)];
            e.inline_helper().call(0x0061_3160, &parameters).f32()
        })
    {
        return true;
    }
    let attributes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_adc0,
        crate::forms::bgs_explosion::data_block(e, crate::word_as(source))
    )
    .addr();
    if part_differs(e, base + 0x74, attributes) {
        return true;
    }
    let attributes = e
        .call(0x0061_30e0, &engine_core::args![Ptr::<()>::new(source)])
        .u32();
    if part_differs(e, base + 0x80, attributes) {
        return true;
    }
    for sex in 0..2u32 {
        for part in 0..8u32 {
            let theirs = {
                let parameters = args![Ptr::<()>::new(source), sex as i32, part as i32];
                e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
            }
            .addr();
            if part_differs(e, base + 0xb0 + sex * 0xc0 + part * 0x18, theirs) {
                return true;
            }
            let theirs = {
                let parameters = args![Ptr::<()>::new(source), sex as i32, part as i32];
                e.inline_helper().call(0x0061_3b20, &parameters).ptr::<()>()
            }
            .addr();
            if part_differs(e, base + 0x230 + sex * 0x60 + part * 0xc, theirs) {
                return true;
            }
        }
    }
    for sex in 0..2u32 {
        for part in 0..3u32 {
            let offset = 0x2f0 + sex * 0x24 + part * 0xc;
            if part_differs(e, base + offset, source + offset) {
                return true;
            }
            let offset = 0x338 + sex * 0x48 + part * 0x18;
            if part_differs(e, base + offset, source + offset) {
                return true;
            }
        }
        let offset = 0x3c8 + sex * 0x18;
        if part_differs(e, base + offset, source + offset) {
            return true;
        }
    }
    for hair in [true, false] {
        let mut node = race_feature_list(e, source, hair);
        let list = race_feature_list(e, this.addr(), hair);
        let mine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32();
        if mine
            != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(node))
            ))
            .u32()
        {
            return true;
        }
        while node != 0 {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(at) == 0 {
                break;
            }
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form = e.mem.u32(at);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let contains = if hair {
                e.inline_helper().call(0x0061_37b0, &args![this, id])
            } else {
                e.inline_helper().call(0x0061_38b0, &args![this, id])
            };
            if contains.u32() == 0 {
                return true;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    for sex in 0..2u32 {
        let mine = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9fb0,
            crate::scripts::methods::tesscriptfunctions_get_offset_4(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        );
        let theirs = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9fb0,
            crate::scripts::methods::tesscriptfunctions_get_offset_4(
                e,
                crate::word_as(source),
                crate::word_as(sex)
            )
        );
        if engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2900, crate::facegen::coords::coordinates_differ(e, crate::word_as(theirs), crate::word_as(mine)); registers theirs, mine).u8() != 0 {
            let random = crate::word_as::<u16>(engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7f50, crate::forms::leveled_list::random_number(e)));
            e.mem.set_u16(base + 0x4f8, random);
            return true;
        }
    }
    let mine = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7350, crate::forms::fields::tesnpc_read_u16_at_4f8(e, crate::word_as(this)); registers this).u16();
    mine != engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7350, crate::forms::fields::tesnpc_read_u16_at_4f8(e, crate::word_as(source)); registers source).u16()
}

// Typed from 006139b0
pub fn set_head_part_name(e: &mut Engine, this: Ptr, sex: i32, part: i32, name: u32) {
    if !(0..8).contains(&part) || !(0..2).contains(&sex) {
        return;
    }
    let model = this
        .addr()
        .wrapping_add((sex as u32).wrapping_mul(0xc0))
        .wrapping_add(0xb0)
        .wrapping_add((part as u32).wrapping_mul(0x18));
    set_component(e, model, name);
}

// Typed from 00613a60
pub fn set_body_part_name(e: &mut Engine, this: Ptr, sex: i32, part: i32, name: u32) {
    if !(0..3).contains(&part) || !(0..2).contains(&sex) {
        return;
    }
    let model = this
        .addr()
        .wrapping_add((sex as u32).wrapping_mul(0x48))
        .wrapping_add(0x338)
        .wrapping_add((part as u32).wrapping_mul(0x18));
    set_component(e, model, name);
}

// Typed from 00613ad0
pub fn set_race_model_name(e: &mut Engine, this: Ptr, sex: i32, name: u32) {
    if !(0..2).contains(&sex) {
        return;
    }
    let model = this
        .addr()
        .wrapping_add((sex as u32).wrapping_mul(0x18))
        .wrapping_add(0x3c8);
    set_component(e, model, name);
}

// Typed from 00613c50
#[allow(clippy::too_many_arguments)]
pub fn build_face_nodes(
    e: &mut Engine,
    this: Ptr,
    biped_out: u32,
    skinned_out: u32,
    npc: u32,
    apply: u8,
    byte_arg: u8,
    sex: u32,
) -> bool {
    e.with_stack(4, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), 0x37u32, 1u8, 0x0104_b860u32, 0x623u32); words scope, 0x37u32, 1u32, 0x0104_b860u32, 0x623u32);
        e.mem.set_u32(biped_out, 0);
        e.mem.set_u32(skinned_out, 0);
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x1c0u32));
        let race_object = if block != 0 {
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0064_9680,
                crate::facegen::unplaced_a_009::anim_data_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        for (out, name, flag) in [
            (biped_out, 0x0102_0408u32, 1u32),
            (skinned_out, 0x0102_03f0u32, 0u32),
        ] {
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xf0u32));
            let node = if block != 0 {
                engine_core::typed_call!(crate::facegen::FAMILY, 0x0066_28c0, crate::facegen::ninode::construct(e, crate::word_as(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(out, node);
            e.with_stack(4, |e, fixed| {
                let text = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(fixed), crate::word_as(name))).addr();
                let node = e.mem.u32(out);
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(text)); registers node, text);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed)));
            });
            let node = e.mem.u32(out);
            e.vcall(node, 0x104, &args![race_object]);
            let node = e.mem.u32(out);
            e.vcall(node, 0x114, &args![flag]);
            let node = e.mem.u32(out);
            e.vcall(node, 0x11c, &args![flag]);
        }
        e.with_stack(0xf0, |e, face| {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d590, crate::scripts::lifecycle::tesscriptfunctions_construct_2(e, crate::word_as(face)));
            typed_call!(crate::forms::FAMILY, 0x0061_41f0, crate::forms::impact_records::tes_race_get_face_gen_data(e, this, npc, face.addr(), sex, 0); inline);
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_4720,
                crate::facegen::unplaced_a_009::build_head_geometry(
                    e,
                    crate::word_as(biped_out),
                    crate::word_as(skinned_out),
                    crate::word_as(face),
                    byte_arg
                );
                words biped_out, skinned_out, face, u32::from(byte_arg)
            );
            if apply != 0 {
                let node = e.mem.u32(biped_out);
                engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_5fa0,
                    crate::facegen::unplaced_a_009::update_head_geometry(
                        e,
                        crate::word_as(node),
                        crate::word_as(face)
                    )
                );
                let node = e.mem.u32(skinned_out);
                engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_5fa0,
                    crate::facegen::unplaced_a_009::update_head_geometry(
                        e,
                        crate::word_as(node),
                        crate::word_as(face)
                    )
                );
            }
            if npc != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, npc)) == 7 {
                let node = e.mem.u32(biped_out);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0061_3fb0, crate::forms::fields::tesrace_write_u8_at_e1(e, crate::word_as(Ptr::<()>::new(node)), crate::word_as(1u8)); words Ptr::<()>::new(node), 1u8);
                let node = e.mem.u32(skinned_out);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0061_3fb0, crate::forms::fields::tesrace_write_u8_at_e1(e, crate::word_as(Ptr::<()>::new(node)), crate::word_as(1u8)); words Ptr::<()>::new(node), 1u8);
            }
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d6f0, crate::scripts::operations::tesscriptfunctions_destruct(e, crate::word_as(face)));
        });
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
    true
}

// Typed from 00613fd0
pub fn tes_race_kill_egt_data(e: &mut Engine, this: Ptr) {
    e.with_stack(8, |e, egt| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(egt))
        );
        e.with_stack(0x108, |e, path| {
            for part in 0..8 {
                let male = {
                    let parameters = args![this, 0, part];
                    e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
                }
                .addr();
                if male != 0 {
                    let model_path = e.vcall(male, 0x14, &args![]).u32();
                    if e.mem.i8(model_path) != 0 {
                        kill_model_egt(e, egt, path, male);
                    }
                }
                let female = {
                    let parameters = args![this, 1, part];
                    e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
                }
                .addr();
                if female != 0 {
                    let model_path = e.vcall(female, 0x14, &args![]).u32();
                    if e.mem.i8(model_path) != 0 && e.vcall(female, 0xc, &args![male]).bool() {
                        kill_model_egt(e, egt, path, female);
                    }
                }
            }
        });
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(egt))
        );
    });
}

// Typed from 006141f0
pub fn tes_race_get_face_gen_data(
    e: &mut Engine,
    this: Ptr,
    npc: u32,
    data: u32,
    sex: u32,
    skip: u8,
) {
    let race = this.addr();
    let mut players_own = false;
    let mut sex = sex;
    if npc != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_3ad0,
            crate::forms::methods::tesnpc_get_face_coord(
                e,
                crate::word_as(npc),
                crate::word_as(data)
            )
        );
        sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        ))
        .u32();
        let player = e.global::<u32>(PLAYER);
        if npc == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) {
            e.mem.set_u8(data + 0xd5, 1);
            let player = e.global::<u32>(PLAYER);
            if (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_47a0,
                crate::forms::fields::tesnpc_read_u8_at_7c5(e, crate::word_as(player))
            ) != 0)
            {
                players_own = true;
            }
        }
    } else {
        let mut coord = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9fb0,
            crate::scripts::methods::tesscriptfunctions_get_offset_4(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        );
        if coord == 0 {
            coord = engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_21e0,
                crate::facegen::coords::face_coordinates(e)
            );
        }
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_29a0, crate::facegen::coords::copy_coordinates(e, crate::word_as(coord), crate::word_as(data), 0u8, 0u8); words coord, data, 0u32, 0u32);
    }
    if npc != 0 {
        let own_hair = !players_own
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_3b50,
                crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(npc))
            )
            .addr()
                != 0
            && {
                let hair = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0060_3b50,
                    crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(npc))
                )
                .addr();
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_dfa0,
                    crate::forms::entry_conditions::tes_actor_base_test_actor(
                        e,
                        crate::word_as(hair),
                        crate::word_as(npc)
                    )
                ))
                .bool()
            };
        let hair = if own_hair {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_3b50,
                crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(npc))
            )
            .addr()
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3870,
                crate::forms::components::tesrace_get_stride(
                    e,
                    crate::word_as(this),
                    crate::word_as(sex)
                )
            )
        };
        e.mem.set_u32(data + 0x80, hair);
        let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_2130, crate::forms::records::get_tesnpc_f_hair_length(e, crate::word_as(npc)); registers npc).f64();
        e.mem.set_u32(data + 0x88, x87_store32(length));
        let value = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69d0,
            crate::extra_data::records::word_1d8(e, crate::word_as(npc))
        );
        e.mem.set_u32(data + 0x84, value);
        let value = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0060_2150,
            crate::ai::actor_frame::process_animation(e, crate::word_as(npc))
        );
        e.mem.set_u32(data + 0x8c, value);
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        ))
        .u32();
        e.mem.set_u32(data + 0x90, value);
    } else {
        let hair = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3870,
            crate::forms::components::tesrace_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        );
        e.mem.set_u32(data + 0x80, hair);
        let value = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3100,
            crate::forms::components::tesrace_get_step(
                e,
                crate::word_as(this),
                crate::word_as(sex)
            )
        ) as i8;
        e.mem.set_i32(data + 0x84, i32::from(value));
    }
    for part in 0..8u32 {
        e.with_stack(4, |e, slot| {
            let model = {
                let parameters = args![this, sex as i32, part as i32];
                e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
            }
            .addr();
            e.mem.set_u32(slot.addr(), model);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(data + 0x94),
                    crate::word_as(slot)
                )
            );
        });
        e.with_stack(4, |e, slot| {
            let texture = {
                let parameters = args![this, sex as i32, part as i32];
                e.inline_helper().call(0x0061_3b20, &parameters).ptr::<()>()
            }
            .addr();
            e.mem.set_u32(slot.addr(), texture);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(data + 0xa4),
                    crate::word_as(slot)
                )
            );
        });
        e.with_stack(4, |e, slot| {
            let value = { let arg0 = part; engine_core::typed_call!(crate::forms::FAMILY, 0x0060_5d40, crate::forms::record_values::tesnpc_get_record(e, crate::word_as(arg0)); registers arg0) }.u32();
            e.mem.set_u32(slot.addr(), value);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(data + 0xb4),
                    crate::word_as(slot)
                )
            );
        });
        if npc != 0 {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(FACEGEN_SWITCH))
            );
            if e.mem.u8(text) != 0 && skip == 0 {
                e.with_stack(4, |e, holder| {
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(holder),
                            engine_core::Ptr::new(0)
                        )
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0060_44e0,
                        crate::forms::entry_conditions::ni_pointer_invoke_get_bool_setting_value(
                            e,
                            crate::word_as(npc),
                            crate::word_as(part),
                            crate::word_as(holder)
                        )
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0060_ba10,
                        crate::forms::operations::tesnpc_query_m_us_size(
                            e,
                            crate::word_as(data + 0xc4),
                            crate::word_as(holder)
                        )
                    );
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_cec0,
                        crate::dispatch::refs::release_held(e, crate::word_as(holder))
                    );
                });
            }
        }
    }
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(FACEGEN_SWITCH))
    );
    let first = e.mem.u8(text);
    e.mem.set_u8(data + 0xd4, first);
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_4630,
        crate::forms::fields::tesrace_read_global_u32(e)
    );
    e.mem.set_u32(data + 0xe0, value);
    if npc != 0 && !players_own {
        let mut node = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_2170, crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(npc)); registers npc).u32();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item_data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(item_data);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
                crate::forms::unplaced_a_005::prepend(e, data + 0xe4, slot);
            });
            let mut extra = engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4700, crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(item)); registers item).u32();
            while extra != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, extra))
            {
                let extra_data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, extra));
                let part = e.mem.u32(extra_data);
                extra = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, extra));
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), part);
                    crate::forms::unplaced_a_005::prepend(e, data + 0xe4, slot);
                });
            }
        }
    }
    let model = {
        let parameters = args![this, sex as i32, 6];
        e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
    }
    .addr();
    e.mem.set_u32(data + 0xd8, model);
    let model = {
        let parameters = args![this, sex as i32, 7];
        e.inline_helper().call(0x0061_3970, &parameters).ptr::<()>()
    }
    .addr();
    e.mem.set_u32(data + 0xdc, model);
    if e.mem.u32(data + 0x8c) == 0 {
        let list = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3650,
            crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(race))
        )
        .addr();
        if list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let first = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let eyes = e.mem.u32(first);
            e.mem.set_u32(data + 0x8c, eyes);
        } else {
            let loaded = e.global::<u32>(0x011c_3f2c);
            let mut node = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(
                    e,
                    crate::word_as(loaded)
                )
            )
            .addr();
            while node != 0 {
                let node_data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let eyes = e.mem.u32(node_data);
                if eyes != 0 {
                    let texture = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_8da0,
                        crate::cell_refs::methods::mapmarkerdata_get_offset(
                            e,
                            crate::word_as(eyes + 0x24)
                        )
                    );
                    if e.call(0x0040_4dc0, &args![texture, 0x0104_b8a0u32]).u32() == 0 {
                        e.mem.set_u32(data + 0x8c, eyes);
                        break;
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    }
}

// Typed from 006147e0
pub fn tes_race_get_body_mod_texture_name(e: &mut Engine, this: Ptr, npc: u32, name: Ptr) {
    let template = last_template(e, npc);
    e.with_stack(0x10, |e, sex_name| {
        let text = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        ))
        .u32()
            == 1
        {
            0x0104_a0ecu32
        } else {
            0x0104_a0f4
        };
        e.call(0x00ec_623a, &args![sex_name, text]);
        let race_id =
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) & 0x00ff_ffff;
        let template_id =
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, template)) & 0x00ff_ffff;
        if e.vcall(npc + 0x30, 0x2c, &args![]).bool() {
            e.call(
                FORMAT,
                &args![
                    name,
                    0x104u32,
                    0x0104_b8d8u32,
                    race_id,
                    template_id,
                    sex_name
                ],
            );
        } else {
            e.call(
                FORMAT,
                &args![name, 0x104u32, 0x0104_b8c8u32, template_id, sex_name],
            );
        }
    });
}

// Typed from 00644990
pub fn dodge_score(e: &mut Engine, style: Ptr, skill: i32, fatigue: f32, attacking: bool) -> f32 {
    let skill_double = skill as f64;
    let speed_mult = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_6d90, crate::pathing::pathfind_request_fields::crouch_height(e, crate::word_as(style)); registers style).f64();
    let speed_term = (x87_step(speed_mult) * skill_double).value();
    let speed_base = engine_core::typed_call!(crate::ai::FAMILY, 0x0099_e040, crate::ai::fields::combatstate_read_f32_at_bc(e, crate::word_as(style)); registers style).f64();
    let speed = (x87_step(speed_base) + speed_term).single();
    let one_minus_fatigue = (x87_step(1.0) - fatigue as f64).value();
    let fatigue_mult = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(style)); registers style).f64();
    let fatigue_term = (x87_step(fatigue_mult) * one_minus_fatigue).value();
    let fatigue_base = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_ee50, crate::forms::component_parts::float_at_b8(e, crate::word_as(style)); registers style).f64();
    let fatigue_part = (x87_step(fatigue_base) + fatigue_term).single();
    let dodge_chance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_4a30,
        crate::forms::fields::combatformulas_read_i8_at_58(e, crate::word_as(style))
    ))
    .u8() as i8;
    let mut score = ((x87_step(dodge_chance as f64) + speed as f64) + fatigue_part as f64).single();
    let situation_mult = if attacking {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_4a50,
            crate::forms::fields::combatformulas_read_f32_at_c4(e, crate::word_as(style))
        )
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_1260,
            crate::ai::fields::combatstate_read_f32_at_c8(e, crate::word_as(style))
        )
    };
    score = (x87_step(score as f64) * x87_quiet(situation_mult) as f64).single();
    score
}

// Typed from 00644ce0
#[allow(clippy::too_many_arguments)]
pub fn combat_formulas_calc_weapon_damage(
    e: &mut Engine,
    owner: Ptr,
    weapon: Ptr,
    health_ratio: f32,
    scale: f32,
    _ammo_word: u32,
    flag_1c: bool,
    item_change: Ptr,
    owner_is_actor: bool,
) -> f32 {
    let (skill, quality) = if weapon.is_null() {
        (0x2d_u32, 1.0f32)
    } else {
        let skill = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_85e0,
            crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
        );

        let quality = e.vcall(weapon.addr().wrapping_add(0x9c), 0x10, &[]).u16();
        (skill, quality as f32)
    };
    let damage_mult = setting(e, SETTING_DAMAGE_WEAPON_MULT);
    let weapon_damage = (x87_step(damage_mult as f64) * quality as f64).single();

    let mut attack_bonus = 0.0f32;
    if !item_change.is_null() {
        attack_bonus = e.with_stack(4, |e, slot| {
            e.mem.set_f32(slot.addr(), 0.0);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_d8d0,
                crate::forms::component_queries::item_change_has_mod_effect_active(
                    e,
                    crate::word_as(item_change),
                    crate::word_as(1u32),
                    crate::word_as(slot)
                )
            ; words item_change, 1u32, slot);
            e.mem.f32(slot.addr())
        });
    }
    let bonus_index = if weapon.is_null() {
        Some(0x38_u32)
    } else {
        match weapon_type(e, weapon).wrapping_add(1) as u32 {
            0 | 1 => Some(0x38),
            2 | 3 | 14 => Some(0x11),
            _ => None,
        }
    };
    if let Some(index) = bonus_index {
        if !owner.is_null() {
            let value = e.vcall(owner.addr(), 0xc, &args![index]).f64();
            attack_bonus = (x87_step(value) + attack_bonus as f64).single();
        }
    }

    let mut arm_factor = 1.0f32;
    if !owner.is_null()
        && (weapon.is_null()
            || engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            ))
    {
        let kind = if weapon.is_null() {
            0
        } else {
            weapon_type(e, weapon)
        };
        let arms = {
            let parameters = args![owner, kind];
            e.inline_helper().call(0x0064_6880, &parameters).f32()
        };
        let mult = setting(e, SETTING_DAMAGE_ARM_CONDITION_MULT);
        let base = setting(e, SETTING_DAMAGE_ARM_CONDITION_BASE);
        arm_factor = (x87_step(base as f64) + x87_step(mult as f64) * arms as f64).single();
    }

    let skill_value = if owner.is_null() {
        e.global::<f32>(HUNDRED_FLOAT)
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ef50,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                e,
                crate::word_as(owner),
                crate::word_as(skill)
            )
        ))
        .f32()
    };
    let mut skill_factor = arm_factor;
    if !weapon.is_null() && weapon_type(e, weapon) != 0 {
        let skill_base_pointer =
            super::components::component_setting_pointer(e, SETTING_DAMAGE_SKILL_BASE);
        let skill_mult_pointer =
            super::components::component_setting_pointer(e, SETTING_DAMAGE_SKILL_MULT);
        let hundredth: f64 = e.global(ONE_HUNDREDTH_DOUBLE);
        let skill_mult = e.mem.f32(skill_mult_pointer);
        let skill_base = e.mem.f32(skill_base_pointer);
        skill_factor =
            (x87_step(skill_value as f64) * hundredth * skill_mult as f64 * arm_factor as f64
                + skill_base as f64)
                .single();
    }
    let scaled = (x87_step(skill_factor as f64) * scale as f64).single();

    let mut ammo_bonus = 0.0f32;
    if !flag_1c && !weapon.is_null() {
        let holder = if owner_is_actor { owner } else { Ptr::NULL };
        let first: Ptr = e
            .call(0x0052_5ae0, &engine_core::args![weapon, holder])
            .ptr();
        if !first.is_null() {
            let second: Ptr = e
                .call(0x0052_5ae0, &engine_core::args![weapon, holder])
                .ptr();
            let second_value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(second))
            );
            if second_value != 0 {
                let actor = if owner_is_actor {
                    cast_value_owner(e, owner, TYPE_ACTOR_VALUE_OWNER, TYPE_ACTOR)
                } else {
                    Ptr::NULL
                };
                let mod_active = if item_change.is_null() {
                    0
                } else {
                    e.call(
                        ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2,
                        &args![item_change, 0xcu32],
                    )
                    .u8()
                };
                let third: Ptr = e
                    .call(0x0052_5ae0, &engine_core::args![weapon, holder])
                    .ptr();
                let third_value = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(third))
                );
                let factor = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0064_79e0,
                    crate::forms::entry_conditions::query_value_of(e, crate::word_as(third_value))
                ))
                .f64();
                let projectiles = e
                    .call(
                        WEAPON_GET_NUM_PROJECTILES,
                        &args![weapon, mod_active as u32, 0u32, actor],
                    )
                    .u8();
                ammo_bonus = (x87_step(projectiles as f64) * factor).single();
            }
        }
    }

    let condition_mult = e.call(0x0064_6d00, &args![health_ratio]).f32();
    let mut perk_mult = 1.0f32;
    let attacker = cast_value_owner(e, owner, TYPE_ACTOR_VALUE_OWNER, TYPE_ACTOR);
    if !attacker.is_null()
        && (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::force_next_update(e, crate::word_as(attacker))
        ) != 0)
    {
        let player_owner = actor_value_owner_unchecked(player(e));
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ef50,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                e,
                crate::word_as(player_owner),
                8u32
            )
        ))
        .f32();
        let five_hundredths: f64 = e.global(FIVE_HUNDREDTHS_DOUBLE);
        perk_mult = (x87_step(value as f64) * five_hundredths + 1.0).single();
    }
    let mut weapon_mult = 1.0f32;
    if !weapon.is_null()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        )
    {
        let unknown = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0052_5430,
            crate::game_update::readers::word_8_set(e, 0x011f_2250u32)
        );
        if !unknown || attacker != player(e) {
            weapon_mult = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, engine_core::Ptr::new(0x011f_6394))
            ))
            .f32();
        }
    }

    ((((x87_step(weapon_damage as f64) + ammo_bonus as f64) * scaled as f64 + attack_bonus as f64)
        * condition_mult as f64)
        * weapon_mult as f64
        * perk_mult as f64)
        .single()
}

// Typed from 00645d00
pub fn combat_formulas_get_weapon_rate_of_fire(
    e: &mut Engine,
    owner: Ptr,
    weapon: Ptr,
    item_change: Ptr,
) -> f32 {
    let holder: Ptr = if owner.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(owner.addr().wrapping_sub(ACTOR_VALUE_OWNER))
    };
    let rate = if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0064_50c0,
        crate::game_update::readers::is_melee(e, crate::word_as(weapon))
    ) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4620,
            crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(
                e,
                crate::word_as(weapon)
            )
        )
    } else {
        let reference = cast_value_owner(e, owner, TYPE_ACTOR_VALUE_OWNER, TYPE_TES_OBJECT_REFR);
        typed_call!(crate::forms::FAMILY, 0x0064_5dc0, crate::forms::impact_records::combat_formulas_get_weapon_shots_per_second(e, reference, weapon, true, item_change); inline)
    };
    let mod_active = if item_change.is_null() {
        0
    } else {
        e.call(
            ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2,
            &args![item_change, 0xcu32],
        )
        .u8()
    };
    let projectiles = e
        .call(
            WEAPON_GET_NUM_PROJECTILES,
            &args![weapon, mod_active as u32, 0u32, holder],
        )
        .u8();
    (x87_step(projectiles as f64) * rate as f64).single()
}

// Typed from 00645dc0
pub fn combat_formulas_get_weapon_shots_per_second(
    e: &mut Engine,
    _unused_0: Ptr,
    weapon: Ptr,
    use_animations: bool,
    item_change: Ptr,
) -> f32 {
    let mut shots_per_second = 0.0f32;
    let mut reload_time = 0.0f32;
    let mut mod_flag_2 = 0u8;
    let mut mod_flag_8 = 0u8;
    let current_player = player(e);
    let animations: Ptr = e
        .call(PLAYER_GET_ANIMATIONS, &args![current_player, 0u32])
        .ptr();
    if !item_change.is_null() {
        mod_flag_2 = e
            .call(
                ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2,
                &args![item_change, 2u32],
            )
            .u8();
        mod_flag_8 = e
            .call(
                ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE_OV2,
                &args![item_change, 8u32],
            )
            .u8();
    }
    if !animations.is_null() && use_animations {
        let mut group = e
            .call(
                WEAPON_GET_ATTACK_ANIM_GROUP,
                &args![weapon, mod_flag_2 as u32],
            )
            .u32();
        if group == 0xff {
            group = 0xb1;
        }
        let weapon_kind = weapon_type(e, weapon);
        let table_entry = e
            .mem
            .u32(WEAPON_TYPE_ANIMATION_TABLE.wrapping_add((weapon_kind as u32).wrapping_mul(4)));
        let lookup = e
            .call(ANIM_GROUP_LOOKUP, &args![0u32, table_entry, group, 0u32])
            .u16();
        let found = e
            .call(
                ANIMATIONS_FIND_GROUP,
                &args![animations, lookup as u32, 0u32],
            )
            .u16();
        let found_id = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2440, crate::animation::anim_group::type_of(e, crate::word_as(found as u32)); words found as u32);
        if found_id == group {
            let sequence: Ptr = e
                .call(ANIMATIONS_GET_SEQUENCE, &args![animations, found as u32])
                .ptr();
            if !sequence.is_null() {
                let action_time = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_3780, crate::animation::anim_group::time_at(e, crate::word_as(sequence), 1u32); registers sequence, 1u32).f64();
                let speed = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4620, crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(e, crate::word_as(weapon)); registers weapon).f64();
                reload_time = (x87_step(speed) * action_time).single();
            }
        }
    }
    let is_melee_like = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4b40,
        crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
    );
    if is_melee_like || animations.is_null() {
        let rate = engine_core::typed_call!(crate::magic::FAMILY, 0x0082_1640, crate::magic::fields::magicshaderhiteffect_read_f32_at_134(e, crate::word_as(weapon)); registers weapon).f64();
        let attack_speed = {
            let parameters = args![weapon, mod_flag_8 != 0];
            e.inline_helper().call(0x0064_6020, &parameters).f32()
        };
        shots_per_second = (x87_step(attack_speed as f64) * rate).single();
    } else if !animations.is_null() {
        let mut group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_f5f0,
            crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
        );
        if group == 0xff {
            group = 0x20;
        }
        let weapon_kind = weapon_type(e, weapon);
        let table_entry = e
            .mem
            .u32(WEAPON_TYPE_ANIMATION_TABLE.wrapping_add((weapon_kind as u32).wrapping_mul(4)));
        let lookup = e
            .call(ANIM_GROUP_LOOKUP, &args![0u32, table_entry, group, 0u32])
            .u16();
        let found = e
            .call(
                ANIMATIONS_FIND_GROUP,
                &args![animations, lookup as u32, 0u32],
            )
            .u16();
        let found_id = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2440, crate::animation::anim_group::type_of(e, crate::word_as(found as u32)); words found as u32);
        if found_id == group {
            let sequence: Ptr = e
                .call(ANIMATIONS_GET_SEQUENCE, &args![animations, found as u32])
                .ptr();
            let action_time = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_3780, crate::animation::anim_group::time_at(e, crate::word_as(sequence), 3u32); registers sequence, 3u32).f64();
            shots_per_second = (x87_step(1.0) / action_time).single();
        }
    }
    if use_animations {
        let zero: f64 = e.global(ZERO_DOUBLE);
        if x87_compare(reload_time as f64, zero) & 0x41 == 0
            && x87_compare(shots_per_second as f64, zero) & 0x41 == 0
        {
            let clip = if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
            ) {
                1
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_e160,
                    crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                        e,
                        crate::word_as(weapon),
                        crate::word_as(mod_flag_2 as u32)
                    )
                )
            };
            let per_clip = (x87_step(reload_time as f64) / clip as f64).single();
            let combined = ((x87_step(1.0) / shots_per_second as f64) + per_clip as f64).single();
            shots_per_second = (x87_step(1.0) / combined as f64).single();
        }
    }
    let speed = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4620, crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(e, crate::word_as(weapon)); registers weapon).f64();
    let scaled = (x87_step(speed) * shots_per_second as f64).value();
    let attack_speed = {
        let parameters = args![weapon, mod_flag_8 != 0];
        e.inline_helper().call(0x0064_6020, &parameters).f32()
    };
    (x87_step(attack_speed as f64) * scaled).single()
}

// Typed from 00646060
pub fn combat_rating(
    e: &mut Engine,
    holder: Ptr,
    weapon: Ptr,
    health_ratio: f32,
    ammo: Ptr,
    inventory_entry: Ptr,
    ammo_override: Ptr,
) -> f32 {
    if !weapon.is_null()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_6230,
            crate::forms::fields::combatformulas_test_bit_6_at_12c(e, crate::word_as(weapon))
        )
    {
        return 0.0;
    }
    let health_copy = x87_quiet(health_ratio);
    let is_actor_form = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(holder)); registers holder).u32() == 0x2b
        || engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(holder)); registers holder).u32() == 0x2a;

    let figure_holder = if is_actor_form {
        if holder.is_null() {
            Ptr::NULL
        } else {
            Ptr::new(holder.addr().wrapping_add(0x100))
        }
    } else {
        actor_value_owner(holder)
    };
    let mut figure = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_5380,
        crate::forms::unplaced_a_009::calculate_weapon_dps(
            e,
            figure_holder.addr(),
            weapon.addr(),
            health_copy,
            0u8,
            inventory_entry.addr(),
            0u8,
            0u8,
            -1,
            0.0f32,
            0.0f32,
            0u8,
            0u8,
            ammo_override.addr()
        )
    );
    let mut ammo = ammo;
    if ammo.is_null() {
        ammo = if is_actor_form {
            e.vcall(holder.addr(), 0x188, &[]).ptr()
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_7f80,
                crate::ai::actor_ammo::combat_style(e, crate::word_as(holder))
            ))
            .ptr()
        };
    }
    let weapon_class = if weapon.is_null() {
        6
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_2c80,
            crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(
                e,
                crate::word_as(weapon)
            )
        ))
        .u32()
    };
    let ten: f64 = e.global(TEN_DOUBLE);
    if weapon_class == 3 {
        figure = (x87_step(figure as f64) / ten).single();
    } else if weapon_class == 4 {
        figure = 0.0;
    }
    if !ammo.is_null() {
        let ammo_class = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_05d0,
            crate::pathing::search::byte_at_40(e, crate::word_as(ammo))
        ) as i8;
        let ten_thousand: f64 = e.global(TEN_THOUSAND_DOUBLE);
        if (ammo_class == 1
            && !weapon.is_null()
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_0c30,
                crate::forms::component_queries::inventorychanges_get_weapon_type(
                    e,
                    crate::word_as(weapon)
                )
            ))
            .bool())
            || (ammo_class == 2
                && (weapon.is_null()
                    || !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0c30,
                        crate::forms::component_queries::inventorychanges_get_weapon_type(
                            e,
                            crate::word_as(weapon)
                        )
                    ))
                    .bool()))
        {
            figure = (x87_step(figure as f64) / ten_thousand).single();
        }
    }
    figure
}

// Typed from 00646400
pub fn knockdown_test(e: &mut Engine, target: Ptr, amount: i32) -> bool {
    let zero: f64 = e.global(ZERO_DOUBLE);
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let health = e.vcall(target.addr(), 0xc, &args![0x10u32]).f32();
    if x87_compare(health as f64, zero) & 0x41 != 0 {
        return false;
    }
    let remaining = (x87_step(health as f64) - amount as f64).single();
    if x87_compare(remaining as f64, zero) & 0x41 != 0 {
        return false;
    }
    let amount_double = amount as f64;
    let maximum = e.vcall(target.addr(), 0x4, &args![0x10u32]).f64();
    let fraction = (x87_step(amount_double) / maximum).single();
    let percent_of_maximum = (x87_step(fraction as f64) * hundred).single();
    let base_threshold = setting(e, SETTING_KNOCKDOWN_BASE_HEALTH_THRESHOLD);
    if !parity_even(x87_compare(base_threshold as f64, percent_of_maximum as f64) & 0x05) {
        return true;
    }
    let fraction = (x87_step(amount_double) / health as f64).single();
    let percent_of_health = (x87_step(fraction as f64) * hundred).single();
    let current_threshold = setting(e, SETTING_KNOCKDOWN_CURRENT_HEALTH_THRESHOLD);
    if parity_even(x87_compare(current_threshold as f64, percent_of_health as f64) & 0x05) {
        return false;
    }
    let agility = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_ef50,
        crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
            e,
            crate::word_as(target),
            0xau32
        )
    );
    let ten: f64 = e.global(TEN_DOUBLE);
    let agility_scaled = (x87_step(agility) * ten).single();
    let agil_base_pointer =
        super::components::component_setting_pointer(e, SETTING_KNOCKDOWN_AGIL_BASE);
    let agil_mult_pointer =
        super::components::component_setting_pointer(e, SETTING_KNOCKDOWN_AGIL_MULT);
    let agil_mult = e.mem.f32(agil_mult_pointer);
    let agil_base = e.mem.f32(agil_base_pointer);
    let resistance =
        (x87_step(agil_mult as f64) * agility_scaled as f64 + agil_base as f64).single();
    let damage_base_pointer =
        super::components::component_setting_pointer(e, SETTING_KNOCKDOWN_DAMAGE_BASE);
    let damage_mult_pointer =
        super::components::component_setting_pointer(e, SETTING_KNOCKDOWN_DAMAGE_MULT);
    let damage_mult = e.mem.f32(damage_mult_pointer);
    let damage_base = e.mem.f32(damage_base_pointer);
    let force = (x87_step(amount_double) * damage_mult as f64 + damage_base as f64).single();
    let mut chance = (x87_step(force as f64) / resistance as f64).single();
    let chance_limit = setting(e, SETTING_KNOCKDOWN_CHANCE);
    if !parity_even(x87_compare(chance_limit as f64, chance as f64) & 0x41) {
        chance = setting(e, SETTING_KNOCKDOWN_CHANCE);
    }
    let thousand: f64 = e.global(THOUSAND_DOUBLE);
    chance = (x87_step(chance as f64) * thousand).single();
    let roll = random(e) % 1000;
    let threshold = float_to_int(e, chance as f64);
    (roll as i32) < threshold
}

// Typed from 006465f0
pub fn combat_formulas_get_random_between(e: &mut Engine, first: f32, second: f32) -> f32 {
    let low = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(
            e,
            crate::word_as(x87_quiet(first)),
            crate::word_as(x87_quiet(second))
        )
    );
    let high = e
        .call(
            FORMULA_FLOAT_MAX,
            &args![x87_quiet(first), x87_quiet(second)],
        )
        .f32();
    if !parity_even(x87_compare(high as f64, low as f64) & 0x44) {
        low
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))
        )
    }
}

// Typed from 00646660
pub fn blend_gravity(e: &mut Engine, first: f32, second: f32) -> f32 {
    let second_copy = x87_quiet(second);
    let base_pointer = super::components::component_setting_pointer(e, SETTING_ARROW_GRAVITY_BASE);
    let mult_pointer = super::components::component_setting_pointer(e, SETTING_ARROW_GRAVITY_MULT);
    let mult = e.mem.f32(mult_pointer);
    let base = e.mem.f32(base_pointer);
    let gravity = (x87_step(base as f64) - x87_step(second_copy as f64) * mult as f64).single();
    let strong = (x87_step(first as f64) * gravity as f64).value();
    let one_minus_first = (x87_step(1.0) - first as f64).value();
    let weak = setting(e, SETTING_ARROW_WEAK_GRAVITY);
    let mut result = (x87_step(weak as f64) * one_minus_first + strong).single();
    let zero: f64 = e.global(ZERO_DOUBLE);
    if !parity_even(x87_compare(result as f64, zero) & 0x05) {
        result = 0.0;
    }
    result
}

// Typed from 00646910
#[allow(clippy::too_many_arguments)]
pub fn stance_spread(
    e: &mut Engine,
    actor: Ptr,
    weapon: Ptr,
    _unused_2: u32,
    aimed: bool,
    flag_18: bool,
    walking: bool,
    running: bool,
) -> f32 {
    let mut perk_factor = 1.0f32;
    let mut spread = 0.0f32;
    let current_player = player(e);
    if actor == current_player {
        perk_factor = e.with_stack(4, |e, slot| {
            e.mem.set_f32(slot.addr(), 1.0);
            engine_core::typed_call!(crate::forms::FAMILY, 0x005e_58f0, crate::forms::bgs_entry_point::handle_entry_point_words(e,&args![0x36u32, current_player, weapon, slot]); words 0x36u32, current_player, weapon, slot);
            e.mem.f32(slot.addr())
        });
        let one: f64 = e.global(ONE_DOUBLE);
        if !parity_even(x87_compare(perk_factor as f64, one) & 0x05) {
            perk_factor = 1.0;
        }
    }
    if !flag_18 {
        let standing = setting(e, SETTING_STANDING_SPREAD_PENALTY);
        spread = (x87_step(spread as f64) + standing as f64).single();
    }
    if walking {
        let walking_penalty = setting(e, SETTING_WALKING_SPREAD_PENALTY);
        spread = (x87_step(walking_penalty as f64) / perk_factor as f64 + spread as f64).single();
    } else if running {
        let running_penalty = setting(e, SETTING_RUNNING_SPREAD_PENALTY);
        spread = (x87_step(running_penalty as f64) / perk_factor as f64 + spread as f64).single();
    }
    if !aimed {
        let unaimed = setting(e, SETTING_UNAIMED_SPREAD_PENALTY);
        spread = (x87_step(spread as f64) + unaimed as f64).single();
    }
    let owner = actor_value_owner(actor);
    let first_arm = {
        let parameters = args![owner, 0x1b, false];
        e.inline_helper().call(0x0064_6800, &parameters).f32()
    };
    let owner = actor_value_owner(actor);
    let second_arm = {
        let parameters = args![owner, 0x1c, false];
        e.inline_helper().call(0x0064_6800, &parameters).f32()
    };
    let owner = actor_value_owner(actor);

    {
        let parameters = args![owner, 0x19, false];
        e.inline_helper().call(0x0064_6800, &parameters).f32()
    };
    let zero: f64 = e.global(ZERO_DOUBLE);
    let is_zero = |value: f32| !parity_even(x87_compare(value as f64, zero) & 0x44);
    let owner_pointer = actor.addr().wrapping_add(ACTOR_VALUE_OWNER);
    let owner_state = e.vcall(owner_pointer, 0x8, &args![0x48u32]).u32();
    if owner_state == 0 {
        if is_zero(first_arm) && is_zero(second_arm) {
            let two_handed = {
                let parameters = args![weapon];
                e.inline_helper().call(0x0064_6cb0, &parameters).bool()
            };
            let penalty = if two_handed {
                setting(e, SETTING_CRIPPLED_ARMS_2H_SPREAD_PENALTY)
            } else {
                setting(e, SETTING_CRIPPLED_ARMS_1H_SPREAD_PENALTY)
            };
            spread = (x87_step(spread as f64) + penalty as f64).single();
        } else if is_zero(first_arm) || is_zero(second_arm) {
            if e.inline_helper().call(0x0064_6cb0, &args![weapon]).bool() {
                let penalty = setting(e, SETTING_CRIPPLED_ARM_2H_SPREAD_PENALTY);
                spread = (x87_step(spread as f64) + penalty as f64).single();
            } else if is_zero(second_arm) {
                let penalty = setting(e, SETTING_CRIPPLED_ARM_1H_SPREAD_PENALTY);
                spread = (x87_step(spread as f64) + penalty as f64).single();
            }
        }
    }
    let skill_five = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_ef50,
        crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
            e,
            crate::word_as(Ptr::<()>::new(owner_pointer)),
            5u32
        )
    );
    let strength = truncate_low_word(skill_five);
    let perk_value = e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), 0.0);
        engine_core::typed_call!(crate::forms::FAMILY, 0x005e_58f0, crate::forms::bgs_entry_point::handle_entry_point_words(e,&args![0x35u32, actor, weapon, slot]); words 0x35u32, actor, weapon, slot);
        e.mem.f32(slot.addr())
    });
    let perk_term = truncate_low_word(perk_value as f64);
    let weapon_value = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0066_3b60,
        crate::facegen::ninode::grouping(e, crate::word_as(weapon))
    );
    let strength_penalty = typed_call!(crate::forms::FAMILY, 0x0064_7810, crate::forms::impact_records::strength_penalty(e, weapon_value, strength, perk_term); inline);
    spread = (x87_step(spread as f64) + strength_penalty as f64).single();
    let skill = if weapon.is_null() {
        0x2d
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_85e0,
            crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
        )
    };
    let skill_level = e
        .call(
            ACTOR_VALUE_GET_INT_BY_INDEX,
            &args![Ptr::<()>::new(owner_pointer), skill],
        )
        .i32();
    let skill_float = skill_level as f32;
    let skill_truncated = truncate_low_word(skill_float as f64);
    let weapon_skill_requirement = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_8160,
        crate::ai::records::middle_high_process_get_desired_target(e, crate::word_as(weapon))
    )
    .addr();
    let skill_penalty = typed_call!(crate::forms::FAMILY, 0x0064_7870, crate::forms::impact_records::skill_penalty(e, weapon_skill_requirement, skill_truncated, 0); inline);
    spread = (x87_step(spread as f64) + skill_penalty as f64).single();
    let wobble = setting(e, SETTING_WOBBLE_TO_SKILL_CONVERSION);
    let hundredth: f64 = e.global(ONE_HUNDREDTH_DOUBLE);
    let skill_scale =
        (x87_step(1.0) - x87_step(skill_float as f64) * wobble as f64 * hundredth).single();
    spread = (x87_step(spread as f64) * skill_scale as f64).single();
    let minimum = setting(e, SETTING_MIN_GUN_SPREAD_VALUE);
    if x87_compare(minimum as f64, spread as f64) & 0x41 == 0 {
        spread = setting(e, SETTING_MIN_GUN_SPREAD_VALUE);
    }
    spread
}

// Typed from 00646d40
pub fn condition_multiplier(e: &mut Engine, condition: f32) -> f32 {
    let threshold: f64 = e.global(HALF_DOUBLE);
    if x87_compare(condition as f64, threshold) & 0x41 != 0 {
        let one: f64 = e.global(ONE_DOUBLE);
        (x87_step(1.0) - (x87_step(threshold) - condition as f64) * one).single()
    } else {
        1.0
    }
}

// Typed from 00646d80
pub fn owner_value_fraction(e: &mut Engine, owner: Ptr, weapon: Ptr) -> f32 {
    if !weapon.is_null() {
        weapon_type(e, weapon);
    }
    let mut divisor = 1.0f32;
    if !weapon.is_null()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
    {
        divisor = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_1640,
            crate::magic::fields::magicshaderhiteffect_read_f32_at_134(e, crate::word_as(weapon))
        );
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    if !parity_even(x87_compare(divisor as f64, zero) & 0x44) {
        divisor = 1.0;
    }
    let value = if owner.is_null() {
        0.0
    } else {
        e.vcall(owner.addr(), 0xc, &args![0xeu32]).f32()
    };
    let mut result = (x87_step(value as f64) / divisor as f64).single();
    if !weapon.is_null() {
        let factor = engine_core::typed_call!(crate::ai::FAMILY, 0x008d_1eb0, crate::ai::character::equipped_weight(e, crate::word_as(weapon)); registers weapon).f64();
        if x87_compare(factor, zero) & 0x01 == 0 {
            let factor = engine_core::typed_call!(crate::ai::FAMILY, 0x008d_1eb0, crate::ai::character::equipped_weight(e, crate::word_as(weapon)); registers weapon).f64();
            result = (x87_step(factor) * result as f64).single();
        }
    }
    result
}

// Typed from 00647730
pub fn adjusted_form_byte(e: &mut Engine, this: Ptr, add_mod: bool) -> u8 {
    let base = e.mem.u8(this.addr() + WEAPON_FIELD_11C);
    if add_mod {
        let mod_value = e
            .call(WEAPON_GET_MOD_EFFECT_VALUE, &args![this, 13u32, 0u32])
            .f64();
        crate::word_as::<u8>(fistp_chop(mod_value)).wrapping_add(base)
    } else {
        base
    }
}

// Typed from 006477b0
pub fn combat_formulas_get_weapon_condition_jam_mult(e: &mut Engine, index: i32) -> f32 {
    setting_from_table(e, JAM_SETTING_TABLE, index)
}

// Typed from 006477e0
pub fn jam_multipliers(e: &mut Engine, index: i32) -> f32 {
    setting_from_table(e, RELOAD_JAM_SETTING_TABLE, index)
}

// Typed from 00647810
pub fn strength_penalty(e: &mut Engine, required: u32, strength: u32, bonus: u32) -> f32 {
    let missing = if strength > required {
        0
    } else {
        required.wrapping_sub(strength).wrapping_sub(bonus) as i32
    };
    let clamped = e.with_stack(4, |e, slot| {
        e.mem.set_i32(slot.addr(), missing);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7ba0,
            crate::forms::actor_forms::initialize_3(
                e,
                crate::word_as(slot),
                crate::word_as(0u32),
                crate::word_as(10u32)
            )
        );
        e.mem.i32(slot.addr())
    });
    let penalty = setting(e, SETTING_WEAP_STRENGTH_REQ_PENALTY);
    (x87_step(penalty as f64) * clamped as f64).single()
}

// Typed from 00647870
pub fn skill_penalty(e: &mut Engine, required: u32, skill: u32, bonus: u32) -> f32 {
    let mut steps: u32 = 0;
    if skill <= required {
        let shortfall = required.wrapping_sub(skill).wrapping_sub(bonus);
        let shortfall_float = to_float(shortfall as f64);
        let ten: f64 = e.global(TEN_DOUBLE);
        let tenths = (x87_step(shortfall_float as f64) / ten).single();
        let rounded = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6b20,
            crate::forms::impact_records::round_health_up(e, crate::word_as(x87_quiet(tenths)))
        );
        steps = truncate_low_word(rounded as f64);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), steps);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_7bd0,
                crate::forms::actor_forms::initialize_4(
                    e,
                    crate::word_as(slot),
                    crate::word_as(0u32),
                    crate::word_as(10u32)
                )
            );
            steps = e.mem.u32(slot.addr());
        });
    }
    let penalty = setting(e, SETTING_WEAP_STRENGTH_REQ_PENALTY);
    (x87_step(penalty as f64) * steps as f64).single()
}

// Typed from 00647920
pub fn combat_formulas_calc_explosion_power(_e: &mut Engine, first: f32, second: f32) -> f32 {
    let mut power = 0.0f32;
    if !parity_even(x87_compare(second as f64, first as f64) & 0x41) {
        power = (x87_step(second as f64) / first as f64).single();
        power = (x87_step(power as f64) * power as f64).single();
        power = (x87_step(1.0) - power as f64).single();
    }
    power
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0047_5400, bgs_destructible_object_form_get_destruction_form(Ptr) -> Ptr),
        entry!(
            0x0047_5ab0,
            total_actor_health(Ptr<BGSDestructibleObjectForm>, Ptr) -> u32
        ),
        entry!(
            0x0047_5b20,
            apply_stage_damage(Ptr<BGSDestructibleObjectForm>, Ptr, f32, u32)
        ),
        entry!(0x0047_6b20, round_health_up(f32) -> f32),
        entry!(
            0x0047_6cb0,
            create_stage_explosions(Ptr<BGSDestructibleObjectForm>, Ptr, Ptr, u8, Ptr) -> i32
        ),
        entry!(
            0x0047_6dd0,
            bgs_destructible_object_form_spawn_debris_at_debris_nodes(
                Ptr<BGSDestructibleObjectForm>,
                Ptr,
                Ptr,
                u8,
                Ptr,
                u32,
            ) -> i32
        ),
        entry!(
            0x0047_6ec0,
            bgs_destructible_object_form_update_damage_stage_nodes(Ptr, u8)
        ),
        entry!(
            0x0047_7090,
            repair_stage_health(Ptr<BGSDestructibleObjectForm>, Ptr)
        ),
        entry!(
            0x0047_7230,
            collect_damage_nodes(Ptr<BGSDestructibleObjectForm>, Ptr, Ptr)
        ),
        entry!(0x0047_72f0, damage_related_references()),
        entry!(0x0047_7560, bgs_destructible_object_form_hide_small_debris(Ptr) -> bool),
        entry!(
            0x0047_7a50,
            time_to_matching_stage(Ptr<BGSDestructibleObjectForm>, u8, f32, f32, Ptr) -> f32
        ),
        entry!(
            0x0047_7f20,
            bgs_destructible_object_form_save(Ptr<BGSDestructibleObjectForm>)
        ),
        entry!(
            0x0047_81e0,
            bgs_destructible_object_form_load_chunk(Ptr<BGSDestructibleObjectForm>, Ptr)
        ),
        entry!(
            0x0047_86e0,
            copy_destructible_data(Ptr<BGSDestructibleObjectForm>, Ptr)
        ),
        entry!(
            0x0047_8900,
            compare_replacement_models(Ptr<BGSDestructibleObjectForm>, Ptr) -> bool
        ),
        entry!(
            0x0047_8be0,
            bgs_destructible_object_form_init_item(Ptr<BGSDestructibleObjectForm>, Ptr)
        ),
        entry!(
            0x0047_8e90,
            allocate_stages(Ptr<BGSDestructibleObjectForm>, u8) -> Ptr
        ),
        entry!(
            0x0047_8fd0,
            copy_replacement_stage(Ptr<DestructibleObjectStage>, Ptr<DestructibleObjectStage>)
        ),
        entry!(0x004b_1680, form_type_index(u8) -> i32),
        entry!(0x004b_1b60, form_type_name(u8) -> u32),
        entry!(0x004b_2800, pick_children(Ptr, Ptr, Ptr, f32, Ptr) -> bool),
        entry!(0x004b_29b0, make_tri_point(f32, Ptr, bool) -> u32),
        entry!(0x004b_2eb0, make_quad_box(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool) -> u32),
        entry!(0x004b_3570, make_triangle(f32, f32, f32, f32, f32, f32, f32, f32, f32, Ptr, bool) -> u32),
        entry!(
            0x004b_3800,
            compute_cross_product(Ptr<NiPoint3>, Ptr, Ptr<NiPoint3>) -> Ptr
        ),
        entry!(0x004b_3890, build_segment(Ptr, Ptr, Ptr, Ptr, bool) -> u32),
        entry!(0x004b_3b90, make_rectangle(f32, Ptr, bool) -> u32),
        entry!(0x004b_3e60, snap_nodes(Ptr, Ptr, f32, u32, bool) -> bool),
        entry!(0x004b_5260, find_first_collision_object(Ptr) -> u32),
        entry!(0x004b_52f0, greatest_value_index(Ptr) -> u32),
        entry!(0x004b_5b20, remove_scabard(Ptr) -> bool),
        entry!(0x004b_5bf0, has_morpher_controller(Ptr) -> bool),
        entry!(0x004b_5c80, find_class_on_object(Ptr) -> bool),
        entry!(0x004b_5d10, remove_editor_markers(Ptr) -> bool),
        entry!(0x004b_6360, tint_scenegraph(Ptr, Ptr, Ptr)),
        entry!(0x004b_6630, un_tint_scenegraph(Ptr)),
        entry!(0x004b_68a0, count_until_object(Ptr, Ptr)),
        entry!(0x004b_6a00, object_at_index(Ptr, Ptr)),
        entry!(0x004b_6ce0, notify_first_match(Ptr)),
        entry!(0x004b_6e90, add_no_lighting_property_recurse(Ptr)),
        entry!(0x004b_6f90, prepare_object_with_no_lighting_recurse(Ptr)),
        entry!(0x004b_70f0, set_item_values(Ptr, f32)),
        entry!(0x004b_7240, swap_platform_language_texture_path(Ptr, Ptr, u32) -> bool),
        entry!(0x004b_7660, swap_platform_language_textures(Ptr) -> bool),
        entry!(0x004b_7920, fixed_strings_init_sdm()),
        entry!(0x004b_8cf0, release_fixed_strings()),
        entry!(
            0x004b_99b0,
            initialize_buckets(Ptr<NiTMap>, u32) -> Ptr<NiTMap>
        ),
        entry!(0x004b_9b20, copy_key_values(Ptr<NiTMap>, u32, Ptr) -> bool),
        entry!(0x0051_e420, tes_object_weap_init_item(Ptr<TesObjectWeap>)),
        entry!(0x0052_0ff0, obj_weap_endian(Ptr<ObjWeap>)),
        entry!(0x0052_1730, tes_object_weap_save(Ptr<TesObjectWeap>)),
        entry!(0x0052_2d80, world_model_path(Ptr<TesObjectWeap>) -> Ptr),
        entry!(
            0x0052_2df0,
            select_model_for_mods(Ptr<TesObjectWeap>, u8, bool) -> Ptr
        ),
        entry!(0x0052_4ac0, nimatrix3_make_x_rotation(Ptr, f32)),
        entry!(
            0x0052_4db0,
            tes_object_weap_expel_shell_casing(Ptr<TesObjectWeap>, Ptr)
        ),
        entry!(0x0052_5340, normalize_direction(Ptr)),
        entry!(
            0x0052_57a0,
            select_fire_node(Ptr<TesObjectWeap>, Ptr, Ptr) -> Ptr
        ),
        entry!(0x0058_0990, tes_weather_load(Ptr<TESWeather>, Ptr) -> bool),
        entry!(0x0058_13d0, tes_weather_save(Ptr<TESWeather>)),
        entry!(0x0058_1630, copy_weather_layers(Ptr<TESWeather>, u32)),
        entry!(0x0058_1880, compare_weather(Ptr<TESWeather>, u32) -> bool),
        entry!(0x0058_1c00, tes_weather_make_default(Ptr<TESWeather>)),
        entry!(0x0058_20a0, resolve_weather(Ptr, Ptr)),
        entry!(
            0x0058_21b0,
            tes_image_space_modifiable_count_form_copy_component(Ptr, u32)
        ),
        entry!(0x0058_2220, tes_image_space_modifiable_count_form_compare_component(Ptr, u32) -> bool),
        entry!(0x0058_ea10, retain_default_impact_set()),
        entry!(0x0058_ec00, validate_impact_type(Ptr, Ptr) -> bool),
        entry!(0x0058_edd0, resolve_impact_slots(Ptr)),
        entry!(0x0058_ef10, queue_impact_resources(Ptr, u32, u32)),
        entry!(0x0058_f080, impact_swap_save(Ptr)),
        entry!(0x0058_f180, read_impact_swaps(Ptr, Ptr)),
        entry!(0x0058_f210, impact_swap_init_item(Ptr, u32)),
        entry!(0x0058_f4c0, copy_impact_swaps(Ptr, u32)),
        entry!(0x0058_f5c0, impact_swap_compare(Ptr, u32) -> bool),
        entry!(0x0061_28c0, tes_race_init_item(Ptr)),
        entry!(0x0061_2c90, copy_race(Ptr, u32)),
        entry!(0x0061_31c0, compare_races(Ptr, u32) -> bool),
        entry!(0x0061_39b0, set_head_part_name(Ptr, i32, i32, u32)),
        entry!(0x0061_3a60, set_body_part_name(Ptr, i32, i32, u32)),
        entry!(0x0061_3ad0, set_race_model_name(Ptr, i32, u32)),
        entry!(0x0061_3c50, build_face_nodes(Ptr, u32, u32, u32, u8, u8, u32) -> bool),
        entry!(0x0061_3fd0, tes_race_kill_egt_data(Ptr)),
        entry!(
            0x0061_41f0,
            tes_race_get_face_gen_data(Ptr, u32, u32, u32, u8)
        ),
        entry!(
            0x0061_47e0,
            tes_race_get_body_mod_texture_name(Ptr, u32, Ptr)
        ),
        entry!(0x0064_4990, dodge_score(Ptr, i32, f32, bool) -> f32),
        entry!(0x0064_4ce0, combat_formulas_calc_weapon_damage(Ptr, Ptr, f32, f32, u32, bool, Ptr, bool) -> f32),
        entry!(0x0064_5d00, combat_formulas_get_weapon_rate_of_fire(Ptr, Ptr, Ptr) -> f32),
        entry!(0x0064_5dc0, combat_formulas_get_weapon_shots_per_second(Ptr, Ptr, bool, Ptr) -> f32),
        entry!(0x0064_6060, combat_rating(Ptr, Ptr, f32, Ptr, Ptr, Ptr) -> f32),
        entry!(0x0064_6400, knockdown_test(Ptr, i32) -> bool),
        entry!(0x0064_65f0, combat_formulas_get_random_between(f32, f32) -> f32),
        entry!(0x0064_6660, blend_gravity(f32, f32) -> f32),
        entry!(0x0064_6910, stance_spread(Ptr, Ptr, u32, bool, bool, bool, bool) -> f32),
        entry!(0x0064_6d40, condition_multiplier(f32) -> f32),
        entry!(0x0064_6d80, owner_value_fraction(Ptr, Ptr) -> f32),
        entry!(0x0064_7730, adjusted_form_byte(Ptr, bool) -> u8),
        entry!(0x0064_77b0, combat_formulas_get_weapon_condition_jam_mult(i32) -> f32),
        entry!(0x0064_77e0, jam_multipliers(i32) -> f32),
        entry!(0x0064_7810, strength_penalty(u32, u32, u32) -> f32),
        entry!(0x0064_7870, skill_penalty(u32, u32, u32) -> f32),
        entry!(0x0064_7920, combat_formulas_calc_explosion_power(f32, f32) -> f32),
    ]
}

fn race_feature_list(e: &mut Engine, form: u32, hair: bool) -> u32 {
    if hair {
        engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, form)
        )
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3650,
            crate::forms::fields::tesammo_member_address_at_a8(e, Ptr::new(form))
        )
        .addr()
    }
}
