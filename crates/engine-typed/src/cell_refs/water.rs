use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESWaterSystem` (Xbox PDB), 0xA0 bytes on the Xbox (the PC size was
    /// not checked); the fields below sit at the same offsets on the PC.
    pub struct TESWaterSystem: 0xa0 {
        /// `iAccumulationCount` (Xbox PDB): the running stage number
        /// `UpdatePlaceableWater` hands to each pass it sets up.
        0x00 iAccumulationCount: i32,
        /// `iGlobalGetWaterGeometryCount` (Xbox PDB): `fn_004e8030` counts its
        /// calls here.
        0x04 iGlobalGetWaterGeometryCount: i32,
        /// `spWaterHeightMapTexture` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x08 spWaterHeightMapTexture: u32,
        /// `spWaterNormalMapTexture` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x10 spWaterNormalMapTexture: u32,
        /// `spRainHeightMapTexture` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x14 spRainHeightMapTexture: u32,
        /// `spRefractionDepthStencilBuffer` (Xbox PDB):
        /// `NiPointer<NiDepthStencilBuffer>`.
        0x18 spRefractionDepthStencilBuffer: u32,
        /// `spWaterNoiseTexture` (Xbox PDB): `NiPointer<NiTexture>`.
        0x1c spWaterNoiseTexture: u32,
        /// `PlaceableWaterGroupList` (Xbox PDB):
        /// `NiTPointerList<PlaceableWaterGroup *>`.
        0x3c PlaceableWaterGroupList: Inline<NiTPointerList>,
        /// `pLODWaterGroup` (Xbox PDB).
        0x48 pLODWaterGroup: Ptr<PlaceableWaterGroup>,
        /// `ReflectionRefMap` (Xbox PDB).
        0x4c ReflectionRefMap: Inline<NiTPointerMap>,
        /// `DepthRefMap` (Xbox PDB).
        0x5c DepthRefMap: Inline<NiTPointerMap>,
        /// `WaterTypeUpdateMap` (Xbox PDB):
        /// `NiTPointerMap<TESWaterForm *, bool>`.
        0x6c WaterTypeUpdateMap: Inline<NiTPointerMap>,
        /// `WadingWaterMap` (Xbox PDB):
        /// `NiTPointerMap<TESObjectREFR *, WadingWaterData *>`.
        0x7c WadingWaterMap: Inline<NiTPointerMap>,
        /// `WaterSound` (Xbox PDB).
        0x8c WaterSound: Inline<BSSoundHandle>,
        /// `fTimeSinceLastRipplePlaced` (Xbox PDB).
        0x98 fTimeSinceLastRipplePlaced: f32,
        /// `bCull3rdPerson` (Xbox PDB).
        0x9c bCull3rdPerson: bool,
    }
}

layout! {
    /// `NiTPointerMap<K, V>` (Xbox PDB), 0x10 bytes for every `K`, `V` (not
    /// yet in `crate::types`).
    pub struct NiTPointerMap: 0x10 {
    }
}

layout! {
    /// `NiTPointerList<T>` / `NiTPointerListSingleThread<T>` (Xbox PDB),
    /// 0xC bytes for every `T`: head, tail, count (not yet in
    /// `crate::types`).
    pub struct NiTPointerList: 0x0c {
    }
}

layout! {
    /// `BSSoundHandle` (Xbox PDB), 0xC bytes.
    pub struct BSSoundHandle: 0x0c {
        /// `iSoundID` (Xbox PDB); -1 is an invalid handle.
        0x00 iSoundID: u32,
    }
}

layout! {
    /// `PlaceableWaterGroup` (Xbox PDB), 0xB0 bytes on the Xbox; the fields
    /// below sit at the same offsets on the PC.
    pub struct PlaceableWaterGroup: 0xb0 {
        /// `pWaterType` (Xbox PDB): `TESWaterForm*`.
        0x00 pWaterType: Ptr,
        /// `ReflectWaterPlane` (Xbox PDB).
        0x04 ReflectWaterPlane: Inline<NiPlane>,
        /// `RefractWaterPlane` (Xbox PDB).
        0x14 RefractWaterPlane: Inline<NiPlane>,
        /// `PlaceableWaterList` (Xbox PDB): the water references of the group.
        0x24 PlaceableWaterList: Inline<NiTPointerList>,
        /// `ObjectInWaterList` (Xbox PDB).
        0x30 ObjectInWaterList: Inline<NiTPointerList>,
        /// `ActorsInWaterList` (Xbox PDB).
        0x3c ActorsInWaterList: Inline<NiTPointerList>,
        /// `spGroupReflectionMap` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x54 spGroupReflectionMap: u32,
        /// `spWadingWaterGeometry` (Xbox PDB): `NiPointer<NiAVObject>`.
        0x58 spWadingWaterGeometry: u32,
        /// `bGroupAtWorldSpaceWaterHeight` (Xbox PDB).
        0x5c bGroupAtWorldSpaceWaterHeight: bool,
        /// `bRenderGroup` (Xbox PDB).
        0x5d bRenderGroup: bool,
        /// `bRenderDepth` (Xbox PDB).
        0x5e bRenderDepth: bool,
        /// `bRenderGroupReflections` (Xbox PDB).
        0x5f bRenderGroupReflections: bool,
        /// `bRenderSilhouetteReflections` (Xbox PDB).
        0x60 bRenderSilhouetteReflections: bool,
        /// `StaticReflectiveObjects` (Xbox PDB).
        0x64 StaticReflectiveObjects: Inline<NiTPointerList>,
        /// `DynamicReflectiveObjects` (Xbox PDB).
        0x70 DynamicReflectiveObjects: Inline<NiTPointerList>,
        /// `StaticDepthObjects` (Xbox PDB).
        0x7c StaticDepthObjects: Inline<NiTPointerList>,
        /// `DynamicDepthObjects` (Xbox PDB).
        0x88 DynamicDepthObjects: Inline<NiTPointerList>,
        /// `spGroupReflectionSorter` (Xbox PDB): `NiPointer<BSShaderAccumulator>`.
        0x94 spGroupReflectionSorter: u32,
        /// `spDepthSorter` (Xbox PDB): `NiPointer<BSShaderAccumulator>`.
        0x98 spDepthSorter: u32,
        /// `iReflectionThreadStage` (Xbox PDB).
        0x9c iReflectionThreadStage: i32,
        /// `iDepthThreadStage` (Xbox PDB).
        0xa0 iDepthThreadStage: i32,
        /// `spReflectionCamera` (Xbox PDB): `NiPointer<NiCamera>`.
        0xa4 spReflectionCamera: u32,
        /// `spDepthCamera` (Xbox PDB): `NiPointer<NiCamera>`.
        0xa8 spDepthCamera: u32,
        /// `iStencilBitMask` (Xbox PDB); the code reads it as a 32-bit word
        /// and as a 16-bit word.
        0xac iStencilBitMask: u32,
    }
}

layout! {
    /// `NiPlane` (Xbox PDB): the normal and the constant (at +0xC).
    pub struct NiPlane: 0x10 {
        /// `m_fConstant` (Xbox PDB).
        0x0c m_fConstant: f32,
    }
}

layout! {
    /// `WaterShaderProperty` (Xbox PDB, 0x158 bytes there): the fields the
    /// water update code touches at their PC offsets. Fields from `bFullReflections`
    /// on are 8 lower on the PC than the Xbox PDB says. The members named
    /// `value_...` take a value from a `TESWaterForm` getter; the Xbox PDB
    /// has `NiColorA` members around these offsets and the mapping was not
    /// checked.
    pub struct WaterShaderProperty: 0x150 {
        /// `pRenderPassList` (Xbox PDB, `BSShaderProperty`).
        0x3c pRenderPassList: Ptr,
        /// `bDisplacement` (Xbox PDB; Xbox +0x68).
        0x60 bDisplacement: bool,
        /// `bFullReflections` (Xbox PDB; Xbox +0x6a).
        0x62 bFullReflections: bool,
        /// `bDepth` (Xbox PDB; Xbox +0x6b).
        0x63 bDepth: bool,
        /// `fBlendRadius` (Xbox PDB; Xbox +0x74).
        0x6c fBlendRadius: f32,
        /// `fBlendNormalsAmount` (Xbox PDB; Xbox +0x78).
        0x70 fBlendNormalsAmount: f32,
        /// `fFogFar` (Xbox PDB; Xbox +0x7c).
        0x74 fFogFar: f32,
        /// `fFogRange` (Xbox PDB; Xbox +0x80).
        0x78 fFogRange: f32,
        /// `bUpdateConstants` (Xbox PDB; Xbox +0x87).
        0x7f bUpdateConstants: bool,
        /// `bReflections` (Xbox PDB; Xbox +0x88).
        0x80 bReflections: bool,
        /// `bRefractions` (Xbox PDB; Xbox +0x89).
        0x81 bRefractions: bool,
        /// `bObjectTexCoords` (Xbox PDB; Xbox +0x8a).
        0x82 bObjectTexCoords: bool,
        /// `iStencilMask` (Xbox PDB; Xbox +0x8c).
        0x84 iStencilMask: u32,
        /// `pShallowColor` (Xbox PDB; Xbox +0x90).
        0x88 pShallowColor: Inline<NiColorA>,
        /// `pDeepColor` (Xbox PDB; Xbox +0xa0).
        0x98 pDeepColor: Inline<NiColorA>,
        /// `pReflectionColor` (Xbox PDB; Xbox +0xb0).
        0xa8 pReflectionColor: Inline<NiColorA>,
        0xb8 value_00b8: f32,
        0xbc value_00bc: f32,
        0xc0 value_00c0: f32,
        0xc4 value_00c4: f32,
        0xd0 value_00d0: f32,
        0xd4 value_00d4: f32,
        0xd8 value_00d8: f32,
        0xdc value_00dc: f32,
        0x100 value_0100: f32,
        0x104 value_0104: f32,
        /// `fFresnelAmount` (Xbox PDB; Xbox +0x120).
        0x118 fFresnelAmount: f32,
        /// `fNoiseScale` (Xbox PDB; Xbox +0x124).
        0x11c fNoiseScale: f32,
        /// `fFogAmount` (Xbox PDB; Xbox +0x128).
        0x120 fFogAmount: f32,
        /// `fUVScale` (Xbox PDB; Xbox +0x12c).
        0x124 fUVScale: f32,
        /// `spNoiseHeightMap` (Xbox PDB; Xbox +0x13c): `NiPointer<NiTexture>`.
        0x134 spNoiseHeightMap: u32,
        /// `spNoiseNormalMap` (Xbox PDB; Xbox +0x140).
        0x138 spNoiseNormalMap: u32,
        /// `spReflectionMap` (Xbox PDB; Xbox +0x144).
        0x13c spReflectionMap: u32,
        /// `spRefractionMap` (Xbox PDB; Xbox +0x148).
        0x140 spRefractionMap: u32,
        /// `spDepthMap` (Xbox PDB; Xbox +0x14c).
        0x144 spDepthMap: u32,
        /// `spDisplacementNormalMap` (Xbox PDB; Xbox +0x150):
        /// `NiPointer<NiTexture>`.
        0x148 spDisplacementNormalMap: u32,
    }
}

layout! {
    /// `NiColorA` (Xbox PDB): four floats.
    pub struct NiColorA: 0x10 {
    }
}

layout! {
    /// `TESWaterForm` (Xbox PDB): the fields the water update code touches
    /// at their PC offsets (`spNoiseNormalMap` and later fields are 0x10 lower
    /// than the Xbox PDB says; the `WaterShaderData` member starts at +0x84).
    pub struct TESWaterForm: 0x194 {
        /// `spNoiseNormalMap` (Xbox PDB; Xbox +0x40):
        /// `NiPointer<BSRenderedTexture>`.
        0x30 spNoiseNormalMap: u32,
        /// `fTexScroll0` (Xbox PDB; Xbox +0x44), red.
        0x34 fTexScroll0R: f32,
        /// `fTexScroll0` green.
        0x38 fTexScroll0G: f32,
        /// `fTexScroll1` (Xbox PDB; Xbox +0x54), red.
        0x44 fTexScroll1R: f32,
        /// `fTexScroll1` green.
        0x48 fTexScroll1G: f32,
        /// `fTexScroll2` (Xbox PDB; Xbox +0x64), red.
        0x54 fTexScroll2R: f32,
        /// `fTexScroll2` green.
        0x58 fTexScroll2G: f32,
        /// `Data.fFresnelAmount` (`WaterShaderData` +0x18).
        0x9c fFresnelAmount: f32,
        /// `Data.fNoiseWindDirection0` (`WaterShaderData` +0x64).
        0xe8 fNoiseWindDirection0: f32,
        /// `Data.fNoiseWindDirection2` (`WaterShaderData` +0x6c).
        0xf0 fNoiseWindDirection2: f32,
        /// `Data.fNoiseWindSpeed1` (`WaterShaderData` +0x74).
        0xf8 fNoiseWindSpeed1: f32,
        /// `Data.fFogAmount` (`WaterShaderData` +0x84).
        0x108 fFogAmount: f32,
        /// `Data.fUnderwaterFogDistNear` (`WaterShaderData` +0x90).
        0x114 fUnderwaterFogDistNear: f32,
        /// `Data.fLightRadius` (`WaterShaderData` +0xa4).
        0x128 fLightRadius: f32,
        /// `Data.fLightBrightness` (`WaterShaderData` +0xa8).
        0x12c fLightBrightness: f32,
        /// `Data.fHeightUVScale0` (`WaterShaderData` +0xac).
        0x130 fHeightUVScale0: f32,
        /// `bResetNoiseTexture` (Xbox PDB; Xbox +0x1a0).
        0x190 bResetNoiseTexture: u8,
    }
}

layout! {
    /// `WadingWaterData` (Xbox PDB), 0x1c bytes: what the wading-water
    /// update keeps per water reference. The two `NiPoint2` members and the
    /// `NiPoint3` are listed as floats.
    pub struct WadingWaterData: 0x1c {
        /// `fDisplaceOffset` (Xbox PDB, `NiPoint2`): x.
        0x00 fDisplaceOffsetX: f32,
        /// `fDisplaceOffset` y.
        0x04 fDisplaceOffsetY: f32,
        /// `fLastDisplaceOffset` (Xbox PDB, `NiPoint2`): x.
        0x08 fLastDisplaceOffsetX: f32,
        /// `fLastDisplaceOffset` y.
        0x0c fLastDisplaceOffsetY: f32,
        /// `fLastPosition` (Xbox PDB, `NiPoint3`): x.
        0x10 fLastPositionX: f32,
        /// `fLastPosition` y.
        0x14 fLastPositionY: f32,
        /// `fLastPosition` z.
        0x18 fLastPositionZ: f32,
    }
}

/// `NiTPointerListBase::GetNextPos(this, position)`: the node's `next`.
const LIST_NEXT_POSITION: u32 = 0x007b_52d0;
/// `NiTPointerListBase::GetAt(this, position)`: the address of the node's
/// item (node + 8).
const LIST_ITEM_SLOT: u32 = 0x0063_17a0;
/// Whether a `NiTPointerList` is empty (its count at +8 is zero).
const LIST_IS_EMPTY: u32 = 0x0076_b610;
/// `NiTPointerListBase::RemoveAll` (the engine map's name for the body).
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
/// `NiTMapBase::RemoveAll`.
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `NiPointer<T>::operator=(T*)`: `this` is the slot, the argument the new
/// pointer (releases the old object, references the new one).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `NiPointer<T>::operator=(const NiPointer&)` (the engine map names the
/// instance `NiPointer<PathingDebugGeometryData>::operator_`): `this` is the
/// slot, the argument the address of the slot to copy from.
const NI_POINTER_ASSIGN_FROM: u32 = 0x006e_5cc0;
/// `SettingT<INISettingCollection>::GetValue`: the address of the setting's
/// value (setting + 4).
const SETTING_VALUE: u32 = 0x0040_8d60;
/// `TES::pInteriorCell` read through the `TES` object (`TES + 0x34`).
const TES_GET_INTERIOR_CELL: u32 = 0x005f_36f0;
/// `TESObjectREFR::pParentCell` (+0x40 on the PC).
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
/// `ExtraDataList` of a reference (`TESObjectREFR + 0x44`).
const REFERENCE_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
/// `ExtraDataList::GetReflectedRefs` (Xbox PDB name).
const EXTRA_DATA_LIST_GET_REFLECTED_REFS: u32 = 0x0041_f140;
/// `true` when the cell's byte at +0x26 is 6 (`00450fd0` reads the byte).
const CELL_BYTE_IS_SIX: u32 = 0x0045_0ff0;
/// `TESObjectREFR` virtual at +0x1d0 (the Xbox PDB's `Get3D` is at +0x1cc):
/// the reference's 3D node (`NiAVObject*`), null when it has none.
const REFERENCE_GET_3D: u32 = 0x1d0;
/// `true` when `NiAVObject::m_uFlags & 1` (the node is culled).
const NODE_IS_CULLED: u32 = 0x0045_6610;
/// `NiAVObject::m_kWorld.m_Translate` (`this + 0x8c`).
const NODE_WORLD_TRANSLATE: u32 = 0x0045_bb80;
/// `NiAVObject::m_kWorld.m_Rotate` (`this + 0x68`, a 3x3 matrix).
const NODE_WORLD_ROTATE: u32 = 0x0046_1130;
/// `NiAVObject::GetProperty(this, type)` (Xbox PDB name).
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;
/// `[this + 0xc0]` of a water reference's 3D object, and the type id
/// (`+0x68`) of that object.
const NODE_OWNER: u32 = 0x0040_30b0;
/// The owner type id the shader-property updates apply to.
const WATER_OWNER_TYPE: u32 = 0x0d;
/// `NiPoint4::NiPoint4(this, x, y, z, w)` (returns `this`).
const NI_POINT4_CONSTRUCT: u32 = 0x0041_4430;
/// The same with the mask `0x40000000`.
const FORM_FLAG_TEST_40000000: u32 = 0x0045_2440;

/// `TESWaterSystem` and water-group helpers of this unit. Those after
/// `004e4730` are translated below; the earlier call sites reach
/// `REFERENCE_IS_IN_RANGE`, `RELEASE_GROUP`, `FINISH_GROUP` and
/// `ADD_PLACEABLE_WATER_OV2` by address (see the module notes).
/// `this`, reference: the reference's 3D object used for its water shader
/// property, or null.
const WATER_REFERENCE_3D: u32 = 0x004e_8030;
/// `this`, reference, viewer: the range test `UpdatePlaceableWater` and
/// `UpdateLODWater` apply to a reference and the viewer node.
const REFERENCE_IS_IN_RANGE: u32 = 0x004e_62e0;
/// `this`, group, 0, 0: called for a group that is not rendered (and by the
/// LOD update while water is skipped).
const RELEASE_GROUP: u32 = 0x004e_58a0;
/// `this`, group: called for a rendered group once its passes were
/// scheduled.
const FINISH_GROUP: u32 = 0x004e_56c0;
/// `this`, group: called before `FINISH_GROUP` for a rendered group with
/// reflections when the player is in an interior.
const FINISH_GROUP_INTERIOR: u32 = 0x004e_b220;
/// `this`, viewer, group, flag: called for a group with reflections (the
/// flag is 0 for high detail or in an interior, else 1).
const SETUP_GROUP_REFLECTIONS: u32 = 0x004e_9d40;
/// `this`, viewer, group: called for a group that wants depth.
const SETUP_GROUP_DEPTH: u32 = 0x004e_bef0;
/// `this`, viewer: called when the world / sky reflections are on.
const SETUP_WORLD_REFLECTIONS: u32 = 0x004e_aa00;
const SETUP_SKY_REFLECTIONS: u32 = 0x004e_af80;
/// `this`: called when the world / sky reflections are on, after the groups
/// were scheduled.
const FINISH_WORLD_REFLECTIONS: u32 = 0x004e_b540;
const FINISH_SKY_REFLECTIONS: u32 = 0x004e_bbe0;
/// `this`, camera, group, first, stencil mask: called for every group whose
/// depth is rendered.
const RENDER_GROUP_DEPTH: u32 = 0x004e_cb60;
/// `this`, group, stencil mask: what follows a group's depth render.
const AFTER_GROUP_DEPTH: u32 = 0x004e_c800;
/// Returns the byte at `0x011c7a59`; the water code skips its passes while it
/// is set.
const WATER_SKIPPED_FLAG: u32 = 0x004e_2180;

/// Renderer calls the passes make.
/// The `NiRenderer*` (`[0x011f9508]`) and its virtuals the depth pass uses.
const RENDERER: u32 = 0x004a_0e90;
const RENDERER_GET_CLEAR_COLOR: u32 = 0xb4;
const RENDERER_SET_CLEAR_COLOR: u32 = 0xac;
/// The `BSTextureManager*` (`[0x011f91a8]`) and
/// `BSTextureManager::ReturnRenderedTexture(this, texture)` (Xbox PDB name).
const TEXTURE_MANAGER: u32 = 0x004a_0ea0;
const RETURN_RENDERED_TEXTURE: u32 = 0x00b6_da10;
/// `BSRenderedTexture::StopOffscreen` (engine map name): `this` is the
/// texture; its result goes to `00b6b8d0(mode, result)`.
const RENDERED_TEXTURE_STOP: u32 = 0x00b6_b260;
const RENDER_TARGET_SET: u32 = 0x00b6_b8d0;
/// No arguments: runs after a group's depth effect.
const RENDER_TARGET_RESET: u32 = 0x00b6_b790;
/// `BSBatchRenderer::EndPass` (Xbox PDB name; static).
const BATCH_RENDERER_END_PASS: u32 = 0x00b9_88e0;
/// `cdecl(2, 0xff, stencil mask, 0)`.
const SET_STENCIL_STATE: u32 = 0x00b9_8180;
/// `ImageSpaceShaderParam` (0x8c bytes on the stack): constructor,
/// `InitConstantMap(this, 0, 1)`, `SetPixelConstant(this, index, x, y, z, w)`
/// and destructor.
const SHADER_PARAM_SIZE: u32 = 0x8c;
const SHADER_PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;
const SHADER_PARAM_INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;
const SHADER_PARAM_SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;
const SHADER_PARAM_DESTRUCT: u32 = 0x00b8_a8e0;
/// `ImageSpaceManager::RenderEffect(this, effect, renderer, texture, param, 0)`.
const IMAGE_SPACE_RENDER_EFFECT: u32 = 0x00b8_c730;
/// `this`, 0x21, renderer, texture, noise map, 0, 1.
const IMAGE_SPACE_RENDER_NOISE: u32 = 0x00b9_75f0;
/// `this` (texture manager), renderer, 0x13, 0, 0, 0: creates the rendered
/// texture the water noise map is drawn into.
const CREATE_RENDERED_TEXTURE: u32 = 0x00b6_e110;
/// `this` (the flush object): runs when its `+0x2b8` byte is clear.
const FLUSH_OBJECT_FLUSH: u32 = 0x00b9_b7f0;
/// `this`, name, slot, 1, 0 (`TES::CreateTextureImage`, Xbox PDB name).
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
/// `TESWaterSystem::AddPlaceableWater_ov2` (Xbox PDB name): `this`,
/// reference, position, rotation matrix.
const ADD_PLACEABLE_WATER_OV2: u32 = 0x004e_4730;

/// `TESWaterForm` helpers.
/// Whether the form's `NoiseTexture` (`TESTexture` at +0x64, Xbox +0x74) has
/// a name (`0048cee0` on its string).
const WATER_FORM_HAS_NOISE_TEXTURE: u32 = 0x0058_0080;
/// The name of the form's noise texture (`00408da0` on `this + 0x64`).
const WATER_FORM_NOISE_NAME: u32 = 0x0058_00a0;
/// `this`, slot: `*slot = this->spNoiseTexture` (the form's `NiPointer` at
/// +0x17c, Xbox +0x18c), through `NI_POINTER_ASSIGN_FROM`.
const WATER_FORM_COPY_NOISE_TEXTURE: u32 = 0x0058_00e0;
/// `NiPointer<T>::NiPointer(this, pointer)` (stores the pointer and
/// references it) and `NiPointer<T>::~NiPointer`, for a temporary of 4 bytes.
const POINTER_TEMP_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_TEMP_DESTRUCT: u32 = 0x0045_cec0;
/// `NiTMapBase<TESWaterForm *, bool>::GetAt(this, key, bool *result)` and
/// `SetAt(this, key, value)` (the map is `WaterTypeUpdateMap`).
const WATER_TYPE_MAP_FIND: u32 = 0x0057_c850;
const WATER_TYPE_MAP_SET: u32 = 0x0084_d310;
/// `max(a, b)` of two floats (cdecl): `b < a ? a : b`.
const FLOAT_MAX: u32 = 0x0040_4010;
/// `cdecl(byte)`: the float at `0x011f940c + 4 * (byte != 0)`.
const FLOAT_TABLE_ENTRY: u32 = 0x0045_2e70;
/// `PlaneConstant`: the `float` at `this + 0xc` (ST0).
const PLANE_CONSTANT: u32 = 0x0084_d030;
/// `sprintf_s(buffer, size, format, ...)` and the message logger
/// `(format, ...)`.
const FORMATTED_PRINT: u32 = 0x0040_6d00;
const LOG_MESSAGE: u32 = 0x005b_5e40;
/// `NiPlane::NiPlane_ov3(this, normal, point)` (Xbox PDB name): a plane
/// through `point` with the given `normal` (the constant is their dot
/// product). Returns `this`.
const NI_PLANE_CONSTRUCT: u32 = 0x00a6_9990;
/// `NiMatrix3 * NiPoint3` (`this` is the matrix; then the output point and
/// the input point). Returns the output.
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
/// Scales an `NiPoint3` (`this`) to length one, or to zero when its length
/// is at most `1e-6`.
const POINT3_UNITIZE: u32 = 0x004a_0c10;
/// `cdecl(a, b, tolerance)`: whether every component of the `NiPoint3` at
/// `a` is within `tolerance` of the one at `b`.
const POINTS_NEAR: u32 = 0x0049_e2f0;
/// `cdecl(a, b, tolerance)`: `|a - b| <= tolerance` on floats.
const FLOATS_NEAR: u32 = 0x0049_e390;
/// Returns `this` (used on a `NiPlane` to take the address of its normal).
const ADDRESS_OF_THIS: u32 = 0x0068_15c0;
/// `float` `SettingT::GetValue`: the address of the value (`setting + 4`).
const SETTING_FLOAT_VALUE: u32 = 0x0040_3e20;
/// Integer `SettingT::GetValue`: the address of the value (`setting + 4`).
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
/// `TES::GetWorldSpace(this)` (Xbox PDB name): the current `TESWorldSpace*`.
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `TES::GetCurrentCell(this)` (Xbox PDB name).
const TES_GET_CURRENT_CELL: u32 = 0x0045_7070;
/// `TES::AddTempDebugObject(this, node, seconds)` (Xbox PDB name).
const TES_ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
/// `this`, position (`NiPoint3*`), out height (`float*`): reads the land
/// height at the position; false when there is none.
const TES_GET_LAND_HEIGHT: u32 = 0x0045_72e0;
/// `TESWorldSpace` byte at `+0x4c`, bit `0x10`.
const WORLD_SPACE_FLAG_10: u32 = 0x0058_62c0;
/// `TESWorldSpace` water height (`float` at `+0x7c`).
const WORLD_SPACE_WATER_HEIGHT: u32 = 0x0045_cd80;
/// The water form of a world space (`[this + 0x78]`, or the default form at
/// `0x011ca53c`; a world space with a parent asks the parent first).
const WORLD_SPACE_WATER_TYPE: u32 = 0x0058_60c0;
/// `TESWorldSpace::GetCellFromWorldCoord(this, position)` (Xbox PDB name).
const WORLD_SPACE_GET_CELL: u32 = 0x0058_7550;
/// `TESWaterForm::GetPlaceableLODWater(this)` (Xbox PDB name).
const GET_PLACEABLE_LOD_WATER: u32 = 0x0058_0330;
/// `TESObjectCELL::GetWaterHeight(this)` (Xbox PDB name; the result is `float`).
const CELL_GET_WATER_HEIGHT: u32 = 0x0054_71e0;
/// `TESObjectCELL::GetWaterType(this)` (Xbox PDB name).
const CELL_GET_WATER_TYPE: u32 = 0x0054_7770;
/// Sets the cell's water height (`float` at `+0x50`) from the argument.
const CELL_SET_WATER_HEIGHT: u32 = 0x0054_7440;
/// Whether the cell contains the `NiPoint3*` argument (an interior never does).
const CELL_CONTAINS_POINT: u32 = 0x0055_0200;
/// Cell byte `+0x24`, bit 1: interior.
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
/// Cell byte `+0x24`, bit 2: the cell has water.
const CELL_HAS_WATER: u32 = 0x0045_18e0;
/// The water type's sound (`+0x7c` of the water type).
const WATER_TYPE_SOUND: u32 = 0x0040_7840;
/// `NiObjectNET::GetName` (`this + 8`, the address of the name slot) and
/// `NiFixedString` to `const char*`.
const NODE_NAME_SLOT: u32 = 0x0041_3f40;
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
/// `cdecl(flags)`: maps the sound's flag word to a flag word of the sound
/// system (`0x10`, `0x2000000`, `0x4000000` or zero).
const SOUND_FLAGS_TO_AUDIO_FLAGS: u32 = 0x005e_39b0;
/// `TESObjectREFR::SetObjectReference(this, form)` (Xbox PDB name).
const REFERENCE_SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
/// `TESObjectREFR::SetLocationOnReference(this, position)` (Xbox PDB name).
const REFERENCE_SET_LOCATION: u32 = 0x0057_5830;
/// `TESObjectREFR::TESObjectREFR(this)` (Xbox PDB name); the object is 0x68
/// bytes.
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
/// `TESForm::SetTemporary(this)` (Xbox PDB name).
const FORM_SET_TEMPORARY: u32 = 0x0048_4490;
/// Reference `+0x64` member has a positive count (`[member + 4] > 0`).
const REFERENCE_HAS_PENDING_NODES: u32 = 0x0057_b200;
/// `this`, 0: removes one of those (called until the test above is false).
const REFERENCE_REMOVE_PENDING_NODE: u32 = 0x0057_b240;
/// `ExtraDataList::QWaterZoneMap(this)` (Xbox PDB name): the map of the
/// extra data entry `0x7e`, or null.
const EXTRA_DATA_LIST_WATER_ZONE_MAP: u32 = 0x0042_f1d0;
/// Map iteration: `this` is the map; first occupied item or null.
const ZONE_MAP_FIRST: u32 = 0x004b_9ba0;
/// `this` (map), `&position`, `&key`, `&value`: reads the item at the
/// position into the key and value, and advances the position.
const ZONE_MAP_GET_NEXT: u32 = 0x006b_7f20;
/// `NiTMapBase<TESObjectREFR *, WadingWaterData *>::GetAt(this, key, &value)`.
const WADING_MAP_GET: u32 = 0x0085_3130;
/// `NiTMapBase::RemoveAt(this, key)` (the engine map names the body after a
/// combat map instance).
const WADING_MAP_REMOVE: u32 = 0x0040_5430;
/// `NiTPointerListBase::AddHead(this, &item)`.
const LIST_ADD_HEAD: u32 = 0x0076_b660;
/// `NiTPointerListBase::AddTail(this, &item)` (no name in the engine map).
const LIST_ADD_TAIL: u32 = 0x004e_d8c0;
/// `NiTPointerListBase::InsertBefore(this, position, &item)`.
const LIST_INSERT_BEFORE: u32 = 0x007b_5330;
/// `this`, `&position`: removes the node at the position and moves the
/// position to the next node.
const LIST_REMOVE_POSITION: u32 = 0x0049_f590;
/// `this`, `&position`: the address of the item at the position, moving the
/// position to the next node.
const LIST_NEXT_ITEM: u32 = 0x0057_cbe0;
/// `PlaceableWaterGroup::PlaceableWaterGroup(this)` (Xbox PDB name).
const GROUP_CONSTRUCT: u32 = 0x004e_d5f0;
/// `cdecl(size)` and `cdecl(pointer)`: the game's `operator new` /
/// `operator delete`.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `cdecl(size)` allocations of the scene-graph classes (`NiAlloc`-style) and
/// of arrays of `short`s.
const NI_ALLOC: u32 = 0x00aa_13e0;
const NI_ALLOC_ARRAY: u32 = 0x00aa_1070;
/// `_vector_constructor_iterator_(array, element size, count, constructor)`
/// (cdecl).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// The scope guard `00404eb0(this, 0x1d, 1, file name, line)` /
/// `00404ee0(this)` the scene-graph allocations are bracketed by.
const ALLOCATION_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const ALLOCATION_SCOPE_DESTRUCT: u32 = 0x0040_4ee0;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout Shared\TESWater.cpp"`.
const TESWATER_SOURCE_PATH: u32 = 0x0102_301c;
/// `NiUpdateData::NiUpdateData(this, time, updateControllers, parallel)`.
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// `NiAVObject` virtuals: `NiNode::AttachChild(child, firstAvailable)` at
/// `+0xdc` (Xbox PDB), `DetachChild` at `+0xe8`, `UpdateWorldData` at
/// `+0xb8`.
const NODE_ATTACH_CHILD: u32 = 0xdc;
const NODE_DETACH_CHILD: u32 = 0xe8;
const NODE_UPDATE_WORLD_DATA: u32 = 0xb8;
/// `NiAVObject::m_kLocal.m_Translate = *position` (`this + 0x58`).
const NODE_SET_LOCAL_TRANSLATE: u32 = 0x0044_0460;
/// `this`, `&NiUpdateData`: updates the node (calls its virtual `+0xa4` with
/// the data and 0).
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `NiAVObject::RemoveProperty_ov2(this, type)`, `AttachProperty(this,
/// property)` and `UpdateProperties(this)` (Xbox PDB names).
const NODE_REMOVE_PROPERTY: u32 = 0x00a5_b230;
const NODE_ATTACH_PROPERTY: u32 = 0x0043_9410;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// Return the property type numbers (`3` and `4`).
const WATER_PROPERTY_TYPE: u32 = 0x0043_8220;
const AUTO_WATER_PROPERTY_TYPE: u32 = 0x005d_9660;
/// `NiAVObject` flag bit 1 (+0x30) setter: `this`, value.
const NODE_SET_CULLED: u32 = 0x0045_0f90;
/// `BSShaderManager::PrepareObject(node, 0, 0)` (Xbox PDB name; cdecl).
const SHADER_MANAGER_PREPARE_OBJECT: u32 = 0x00b5_7e30;
/// `WaterShaderProperty::WaterShaderProperty(this)` (Xbox PDB name; 0x150
/// bytes on the PC).
const WATER_SHADER_PROPERTY_CONSTRUCT: u32 = 0x00b6_abb0;
/// The 0x24-byte property the LOD water gets next to its water shader
/// property (constructor, then a call with 3).
const AUTO_WATER_PROPERTY_CONSTRUCT: u32 = 0x0049_ec80;
const AUTO_WATER_PROPERTY_SET: u32 = 0x0049_ee30;
/// `BSFadeNode::BSFadeNode(this)` (Xbox PDB name; 0xe4 bytes).
const FADE_NODE_CONSTRUCT: u32 = 0x00b4_e150;
/// `NiTriShapeData::NiTriShapeData(this, vertexCount, vertices, normals,
/// colors, uvs, textureSets, consistency, 2, triangles)` (Xbox PDB name;
/// 0x58 bytes).
const TRI_SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b630;
/// `NiPoint2::NiPoint2(this, x, y)` and `NiColorA::NiColorA(this, r, g, b,
/// a)` (both return `this`).
const NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const NI_COLOR_CONSTRUCT: u32 = 0x0041_4430;
/// The default constructor `_vector_constructor_iterator_` runs on
/// `NiColorA` elements.
const NI_COLOR_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
/// The `float` setting `fAlpha:Water`: constructor `(this, name, default)`,
/// the exit-time destructor and the setter `(this, value)`.
const FLOAT_SETTING_CONSTRUCT: u32 = 0x0044_f440;
const WATER_ALPHA_SETTING_DESTRUCT: u32 = 0x00fc_a030;
const FLOAT_SETTING_SET: u32 = 0x004e_d780;
/// `float` value of a float setting (`this` is the setting).
const FLOAT_SETTING_GET: u32 = 0x0045_0410;
/// The CRT `atexit(function)`.
const ATEXIT: u32 = 0x00ec_658f;
/// `PlayerCharacter::GetWaterCell(this, radius)` (Xbox PDB name).
const PLAYER_GET_WATER_CELL: u32 = 0x0093_bba0;
/// The position of the player (`NiPoint3`, `this + 0x30`).
const PLAYER_POSITION: u32 = 0x0043_6aa0;
/// `PlayerCharacter` virtual `GetLocationOnReference` (Xbox PDB `+0x1f0`).
const REFERENCE_GET_LOCATION_VIRTUAL: u32 = 0x1f4;
/// `fabsf`: `cdecl(float)`, result in `ST0`.
const FLOAT_ABS: u32 = 0x0040_8840;
/// `NiPoint2::Length(this)`.
const POINT2_LENGTH: u32 = 0x0058_9850;
/// `NiPoint2::operator*(this, out, scalar)` (returns `out`).
const POINT2_SCALE: u32 = 0x004a_4f40;
/// `MakeTriPoint(size, &color, 1)` (Xbox PDB name; cdecl): a debug marker
/// node. `004b3890(&from, &fromColor, &to, &toColor, 1)` (cdecl) builds a
/// debug line.
const MAKE_TRI_POINT: u32 = 0x004b_29b0;
const MAKE_DEBUG_LINE: u32 = 0x004b_3890;
/// `BSAudio::QInstance` (Xbox PDB name): the `BSAudio*` global; then
/// `BSAudio::GetSoundHandleByNumericID(this, &out, sound, id)`.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_GET_SOUND_HANDLE: u32 = 0x00ad_73b0;
/// `BSSoundHandle` methods (Xbox PDB names): `IsValid`, `Release`, `Stop`,
/// `Play(this, 1)`, `IsPlaying` and `SetPosition(this, x, y, z)`; and the
/// copy assignment (`this`, `&source`) and the empty destructor.
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_IS_PLAYING: u32 = 0x00ad_8930;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
/// `ImageSpaceEffectWaterFFT::FreeUpTextureMemory(this)` (Xbox PDB name).
const WATER_FFT_FREE_TEXTURE_MEMORY: u32 = 0x00ba_1250;
/// A virtual no-op (one byte, `RET`) `fn_004e6620` calls on the object
/// `fn_004e6a60` returns.
const WATER_OBJECT_EMPTY_CALL: u32 = 0x00a2_9680;
/// `IsKindOf`: `cdecl(rtti, object)`; false for a null object.
const IS_KIND_OF: u32 = 0x0045_bad0;
/// The `NiRTTI` the shader property of a water reference is tested with,
/// and the one of the `BSFaceGenNiNode` check.
const WATER_SHADER_PROPERTY_RTTI: u32 = 0x011f_a018;
/// `[this] + 8`: the address of the first item of an `NiTPointerList` (the
/// engine map has no name).
const LIST_FIRST_ITEM_SLOT: u32 = 0x0073_ac90;
/// A `WaterShaderProperty` method (`this`, the new property); the engine map
/// has no name.
const WATER_PROPERTY_METHOD_00B6AB20: u32 = 0x00b6_ab20;
/// `BSRenderedTexture::GetTexture(this, index)` (Xbox PDB name).
const RENDERED_TEXTURE_GET_TEXTURE: u32 = 0x004b_c320;
/// `NiPoint3::operator-(this, out, other)`: `out = this - other` (returns
/// `out`; it builds the result with `NiPoint3::NiPoint3`).
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
/// `NiPoint3::Length(this)` (ST0).
const POINT3_LENGTH: u32 = 0x0045_7990;
/// Appends the eight-byte element `*element` (an `NiPoint2`) to the array
/// at `this` (`this`, `&element`; the engine map has no name).
const POINT2_ARRAY_APPEND: u32 = 0x006d_b840;
/// `cdecl(a, b, c, d, value)`: `(b - a) * ((value - c) / (d - c)) + a`, the
/// linear map of `value` from the range `c..d` onto `a..b` (ST0).
const LINEAR_MAP: u32 = 0x004b_3ab0;
/// `TESWaterSystem::InitializeGreyTexture(this)` (Xbox PDB name; next
/// session): returns the rendered texture the wading height map starts as.
const INITIALIZE_GREY_TEXTURE: u32 = 0x004e_d290;
/// `NiTMapBase<TESObjectREFR *, ...>::SetAt(this, key, value)` (the engine
/// map names the body after a combat-threat map instance).
const MAP_SET_AT: u32 = 0x0084_4700;
/// `TESObjectREFR`-derived actor virtual at +0x22c, called with 0 (a
/// `bool` result): the wading-water code skips the actors it answers true
/// for.
const ACTOR_SKIP_VIRTUAL: u32 = 0x22c;
/// `cdecl(value)`: the float wrapper (`0x00406cc0`) around the CRT function
/// at `0x00ec6940`, which rounds down.
const FLOAT_FLOOR: u32 = 0x0040_6cc0;
/// `cdecl(index)`: the word at `0x011f91c8 + 4 * index`.
const RENDER_TABLE_ENTRY: u32 = 0x0045_0b80;
/// `cdecl(index)`: `[0x011f91c0]` for 0, `[0x011f91bc]` otherwise.
const RENDER_SETTING_ENTRY: u32 = 0x004d_c060;
/// Returns the word at `0x011f4748` (`cdecl`, no arguments): the object the
/// camera data are handed to.
const RENDER_GLOBAL_OBJECT: u32 = 0x0043_c4b0;
/// `(this, camera data)`: asks `004a0e10` about the string at `0x0101e2c8`,
/// then calls the object's virtual at +0x190 with the argument.
const RENDER_OBJECT_SET_CAMERA_DATA: u32 = 0x004a_0dd0;
/// `NiCamera::NiCamera(this)` (the camera object is 0x114 bytes).
const CAMERA_CONSTRUCT: u32 = 0x00a7_12f0;
/// `NiCamera::~NiCamera(this)`.
const CAMERA_DESTRUCT: u32 = 0x00a6_fae0;
/// `NiCamera::SetViewFrustum(this, &frustum)` (Xbox PDB name).
const CAMERA_SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
/// `NiCamera::LookAtWorldPoint(this, &point, &up)` (Xbox PDB name).
const CAMERA_LOOK_AT_WORLD_POINT: u32 = 0x00a7_01b0;
/// `this + 0x100` of the camera (the view frustum) and `this + 0xdc` (the
/// world-to-camera data `NiCullingProcess` takes).
const CAMERA_FRUSTUM_ADDRESS: u32 = 0x004a_0d10;
const CAMERA_PLANES_ADDRESS: u32 = 0x0045_bbe0;
/// `NiFrustum::NiFrustum(this, ortho)` (Xbox PDB name; 0x1c bytes).
const FRUSTUM_CONSTRUCT: u32 = 0x00a7_1b70;
/// `BSCullingProcess::BSCullingProcess(this, 0)` and
/// `BSCullingProcess::~BSCullingProcess(this)` (Xbox PDB name); the object
/// is at most 0xcc bytes on the stack.
const CULLING_PROCESS_CONSTRUCT: u32 = 0x004a_0eb0;
const CULLING_PROCESS_DESTRUCT: u32 = 0x004a_0f60;
const CULLING_PROCESS_SIZE: u32 = 0xd0;
/// Stores its argument (a camera) at `this + 0xc` (the engine map's name,
/// `NonActorMagicCaster::SetCurrentSpell`, belongs to a folded copy).
const CULLING_PROCESS_SET_CAMERA: u32 = 0x0041_fd00;
/// `(this, camera planes)`: `nicullingprocess.cpp`; ends by setting the
/// word at +0x8c to `0x3f`.
const CULLING_PROCESS_SET_PLANES: u32 = 0x00a6_94a0;
/// `BSShaderAccumulator::BSShaderAccumulator(this, 99, 1, 0x2f7)` (Xbox PDB
/// name; 0x280 bytes).
const ACCUMULATOR_CONSTRUCT: u32 = 0x00b6_60d0;
/// Stores its argument at `this + 0x194` and `this + 0x19c` of the
/// accumulator.
const ACCUMULATOR_SET_WORD_194: u32 = 0x004a_1020;
const ACCUMULATOR_SET_WORD_19C: u32 = 0x004a_1040;
/// Stores its byte argument at `this + 0x84` of the accumulator
/// (`bAccumulate`, Xbox PDB).
const ACCUMULATOR_SET_ACCUMULATE: u32 = 0x004b_c4a0;
/// The accumulator's virtual at +0x8c, called with the camera.
const ACCUMULATOR_SET_CAMERA_VIRTUAL: u32 = 0x8c;
/// `BSUtilities::ReflectCameraAboutArbitraryPlane(camera, &plane,
/// reflected camera)` (Xbox PDB name; cdecl).
const REFLECT_CAMERA_ABOUT_PLANE: u32 = 0x00c4_bf40;
/// `MTRenderingSystem::AddAccumTask(this, camera, 0, 0, static objects,
/// dynamic objects, accumulator, 4, stage, 0)` (Xbox PDB name),
/// `MTRenderingSystem::SetThreadStage(this, 0, stage)` (Xbox PDB name) and
/// the engine map's unnamed `(this, 1, stage)` between them.
const MT_ADD_ACCUM_TASK: u32 = 0x00ba_3390;
const MT_SET_THREAD_STAGE: u32 = 0x00ba_30f0;
const MT_SET_THREAD_STAGE_ONE: u32 = 0x00ba_3130;
/// The `NiPointer` member at +4 (read through `00559450`), here of the sky
/// (`TES + 0x68`, `pSky`, Xbox PDB).
const SKY_OBJECT_POINTER: u32 = 0x007f_a950;
/// `this + 0x20` (the address of three floats).
const COLOR_FACTOR_ADDRESS: u32 = 0x0089_1170;
/// `NiPointer` read at `0x011deb7c`.
const POINTER_STATIC_011DEB7C: u32 = 0x0045_c670;
/// `TESWorldSpace::GetTerrainManager(this)` (Xbox PDB name).
const WORLD_SPACE_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
/// Whether the current world space has a terrain manager that answers
/// `00759d80` (byte result).
const TERRAIN_READY: u32 = 0x006f_d150;
/// Terrain helpers the reflection passes call around their object lists:
/// they call `006fb5d0()`, `006fb640()`, `006fd1d0(1)` and `006fd1d0(0)`
/// (no engine-map names).
const TERRAIN_STEP_FIRST: u32 = 0x006f_d1a0;
const TERRAIN_STEP_SECOND: u32 = 0x006f_d1b0;
const TERRAIN_TOGGLE_ONE: u32 = 0x006f_d1c0;
const TERRAIN_TOGGLE_ZERO: u32 = 0x006f_d1e0;
/// `(this = TES, x, y)`: the address of the grid cell slot (`0` when out of
/// range).
const TES_GRID_CELL_SLOT: u32 = 0x0045_7050;
/// `(this = cell, index)`: child `index` of the cell's 3D node of kind 2.
const CELL_NODE_CHILD: u32 = 0x0045_c9a0;
/// `bool` test on the reference (`564e60`, folded; flag `0x8000` of the
/// form or of its base form's `564e40` test): the reflection passes skip the
/// references it answers true for outside interiors.
const REFERENCE_IS_EXCLUDED: u32 = 0x0056_4e60;
/// `(camera, accumulator, 0)` (cdecl): draws the accumulated scene into the
/// current target.
const RENDER_ACCUMULATED_SCENE: u32 = 0x00b6_c0d0;
/// `(7 words, cdecl)`: a render state call; the water code passes `(1, 0
/// x 6)` and `(0 x 7)`.
const RENDER_STATE_SET: u32 = 0x00b9_8280;
/// `ImageSpaceManager::RenderEffect`-like call: `this`, 0x20, renderer,
/// texture, texture, 0, 1 (the engine map names only the unit).
const IMAGE_SPACE_RENDER_DISPLACEMENT: u32 = 0x00b9_7550;
/// `BSBatchRenderer::RenderPassImmediately(pass, count, 0, 0, 0)` (Xbox PDB
/// name; cdecl) and the property method that returns a geometry's render
/// pass (`this` is the property, then the geometry).
const RENDER_PASS_IMMEDIATELY: u32 = 0x00b9_94f0;
const PROPERTY_RENDER_PASS: u32 = 0x00b6_9f30;
/// `TESWaterSystem` method of the next session; `this`, a plane as four words
/// (normal, then minus the constant), 0.
const REFLECTION_PLANE_SETUP: u32 = 0x004e_cef0;

/// Settings the third session reads.
/// `bUseWaterDisplacements:Water`, `bUseBulletWaterDisplacements:Water`,
/// `fWadingWaterQuadSize:Water`, `bForceHighDetailLandReflections:Water`
/// and `bReflectExplosions:Water`.
const SETTING_USE_WATER_DISPLACEMENTS: u32 = 0x011c_7ac4;
const SETTING_USE_BULLET_WATER_DISPLACEMENTS: u32 = 0x011c_7c80;
const SETTING_WADING_WATER_QUAD_SIZE: u32 = 0x011c_7b54;
const SETTING_FORCE_HIGH_DETAIL_LAND_REFLECTIONS: u32 = 0x011c_7cc0;
const SETTING_REFLECT_EXPLOSIONS: u32 = 0x011c_7ae8;
/// The unsigned setting the `TES` grid loops count to (a cell grid width);
/// its initializer was not found.
const SETTING_GRID_SIZE: u32 = 0x011c_63cc;

/// Globals.
/// `NiPointer<NiCamera>` and `NiPointer<BSShaderAccumulator>` statics of the
/// world and sky reflections (`PlaceableWaterGroup::spWorldReflectionCamera`,
/// `spWorldReflectionSorter`, `spSkyReflectionCamera`, `spSkyReflectionSorter`
/// in the Xbox PDB, matched by use) and the four object lists
/// (`StaticWorldReflectiveObjects`, `DynamicWorldReflectiveObjects`,
/// `StaticSkyReflectiveObjects`, `DynamicSkyReflectiveObjects`, matched by
/// the order `004e19c0` clears them in).
const WORLD_REFLECTION_CAMERA: u32 = 0x011c_7b44;
const WORLD_REFLECTION_SORTER: u32 = 0x011c_7cb8;
const SKY_REFLECTION_CAMERA: u32 = 0x011c_7cbc;
const SKY_REFLECTION_SORTER: u32 = 0x011c_7be8;
const STATIC_WORLD_REFLECTIVE_OBJECTS: u32 = 0x011c_7ce4;
const DYNAMIC_WORLD_REFLECTIVE_OBJECTS: u32 = 0x011c_7b80;
const STATIC_SKY_REFLECTIVE_OBJECTS: u32 = 0x011c_7bcc;
const DYNAMIC_SKY_REFLECTIVE_OBJECTS: u32 = 0x011c_7c30;
/// `PlaceableWaterGroup::ExplosionsList` (Xbox PDB static; matched by use:
/// the explosion code adds to it and `bReflectExplosions` gates the read).
const EXPLOSIONS_LIST: u32 = 0x011c_7b8c;
/// The two `NiPoint2` arrays the displacement passes fill (and
/// `fn_004e8ec0` clears after its image-space pass).
const DISPLACEMENT_POINTS_A: u32 = 0x011a_da00;
const DISPLACEMENT_POINTS_B: u32 = 0x011a_da10;
/// Bytes: `0x011fffec` is set when the wading height map is created,
/// `0x011fffed` while the displacement image-space pass runs, `0x01200000` is
/// cleared when the wading geometry is released, `0x011ad832` makes
/// `fn_004e8ec0` render the wading geometry, `0x011ff375` is set while it
/// does.
const WADING_MAP_CREATED_FLAG: u32 = 0x011f_ffec;
const DISPLACEMENT_PASS_FLAG: u32 = 0x011f_ffed;
const DISPLACEMENT_ACTIVE_FLAG: u32 = 0x0120_0000;
const DISPLACEMENT_RENDER_FLAG: u32 = 0x011a_d832;
const WADING_RENDER_ACTIVE_FLAG: u32 = 0x011f_f375;
/// The floats `fn_004e8ec0` publishes for the displacement shader: four
/// constants (copied from the exe's `0.4`, `0.6`, `0.97` and `0.01`) and the
/// two offsets.
const DISPLACEMENT_CONSTANTS: u32 = 0x0120_0014;
const DISPLACEMENT_SHIFT_X: u32 = 0x0120_0024;
const DISPLACEMENT_SHIFT_Y: u32 = 0x0120_0028;
const DISPLACEMENT_CONSTANT_SOURCES: [u32; 4] =
    [0x0102_31a8, 0x0101_8180, 0x0102_31a4, 0x0101_3ea4];
/// `0.0` / `0.1` constants: the camera's near plane of the wading camera
/// (float), `4.0` and `50.0` (doubles), `-FLT_MAX`'s positive twin as float
/// and double.
const WADING_NEAR_PLANE: u32 = 0x0101_e2bc;
const FOUR: u32 = 0x0101_db80;
const FIFTY: u32 = 0x0101_e2c0;
const HIGHEST_FLOAT: u32 = 0x0101_6970;
const HIGHEST_FLOAT_AS_DOUBLE: u32 = 0x0102_31b0;
/// The four floats the displacement mapping uses: `-0.5`, `0.5`, `-512.0`,
/// `512.0` (read in that order by the game).
const MAP_LOW: u32 = 0x0102_295c;
const MAP_HIGH: u32 = 0x0101_6248;
const MAP_SOURCE_LOW: u32 = 0x0102_319c;
const MAP_SOURCE_HIGH: u32 = 0x0102_31a0;
/// The `NiPoint3` `(0, 0, 1)` the wading camera looks up with.
const UP_VECTOR: u32 = 0x011a_9478;

/// `NiCamera`... `TESWater.cpp` lines the allocation scopes use.
const REFLECTION_SCOPE_LINE_GROUP: u32 = 0xefb;
const REFLECTION_SCOPE_LINE_WORLD: u32 = 0xfe3;
const REFLECTION_SCOPE_LINE_SKY: u32 = 0x1054;
const REFLECTION_SCOPE_LINE_FINISH: u32 = 0x1082;

/// The camera's local translate (`this + 0x58`, an address) and the rotation
/// accessors: `00439f50(this = matrix, column, &out)` copies a column of a
/// `NiMatrix3`, `0045bba0(this = camera, &out)` copies column 0 of the
/// camera's rotation.
const NODE_LOCAL_TRANSLATE_ADDRESS: u32 = 0x0043_c490;
/// The 16-bit flag word `fn_004e9ce0` edits.
const BIT_FLAGS_011F941C: u32 = 0x011f_941c;
/// Returns the byte of `bUseWaterShader:Water` (no engine-map name).
const WATER_SHADER_ENABLED: u32 = 0x004e_2160;
/// `(this = actor, &location, cell, 1.0)`: whether the actor passes the
/// water test at that location (`actor.cpp`, no name), and `(this = actor)`:
/// `(0x008846e0(this) & 0xf) != 0`.
const ACTOR_IN_WATER_TEST: u32 = 0x0088_5520;
const ACTOR_STATE_TEST: u32 = 0x0049_38e0;

// ---------------------------------------------------------------------------
// Callees and globals of the functions from `004eb540` on (fourth session).

/// `TESWater.cpp` lines of the allocation scopes the finish and setup
/// functions open.
const SCOPE_LINE_FINISH_WORLD: u32 = 0x10b8;
const SCOPE_LINE_FINISH_SKY: u32 = 0x1114;
const SCOPE_LINE_SETUP_DEPTH: u32 = 0x114f;
const SCOPE_LINE_FINISH_DEPTH: u32 = 0x1209;

/// `bUseWaterReflectionBlur:Water`, `iWaterBlurAmount:Water` and
/// `fRefractionWaterPlaneBias:Water` (the `SettingT<INISettingCollection>`
/// statics, named by the string their static initializers register).
const SETTING_USE_WATER_REFLECTION_BLUR: u32 = 0x011c_7c48;
const SETTING_WATER_BLUR_AMOUNT: u32 = 0x011c_7c1c;
const SETTING_REFRACTION_WATER_PLANE_BIAS: u32 = 0x011c_7c10;
/// The `float` the blur pass publishes for the image-space shaders:
/// `iWaterBlurAmount + 1`.
const WATER_BLUR_FACTOR: u32 = 0x0120_03c4;
/// The image-space manager's effect `0x10 + iWaterBlurAmount` is the blur
/// the world reflection is drawn through; its texture slot 2 takes the
/// blur's rendered texture.
const BLUR_EFFECT_BASE_INDEX: u32 = 0x10;
const BLUR_EFFECT_TEXTURE_SLOT: u32 = 2;
/// `ImageSpaceTexture::SetTexture(this, texture)` and
/// `ImageSpaceTexture::~ImageSpaceTexture` (Xbox PDB names): the 0x10-byte
/// holder `fn_004ebb70` constructs.
const IMAGE_SPACE_TEXTURE_SET: u32 = 0x00ba_37a0;
const IMAGE_SPACE_TEXTURE_DESTRUCT: u32 = 0x00ba_3a00;
/// `ImageSpaceEffect::SetTexture(this, slot, texture holder, 0)` (Xbox PDB
/// name).
const IMAGE_SPACE_EFFECT_SET_TEXTURE: u32 = 0x00ba_3cb0;
const IMAGE_SPACE_EFFECT_PARAM_SIZE: u32 = 0x24;
/// `TES + 0x64` (`pWaterSystem` by use: `fn_004ed3e0` gives the group to the
/// system it returns).
const TES_GET_WATER_SYSTEM: u32 = 0x0070_ec90;
const LIST_DESTRUCT: u32 = 0x004a_1a30;
const D3DX_MATRIX_INVERSE: u32 = 0x00ee_6dda;
const D3DX_MATRIX_TRANSPOSE: u32 = 0x00ee_6dd4;
const D3DX_PLANE_NORMALIZE: u32 = 0x00ee_6dce;
const D3DX_PLANE_TRANSFORM: u32 = 0x00ee_6dc8;
/// The renderer device's virtual at `+0x68`, called as `(state, value, 0,
/// 0)` (`00b98070` and `00b98380` call it with the states `0x34` and
/// `0xa8`).
const DEVICE_SET_STATE_VIRTUAL: u32 = 0x68;
/// The state the depth pass resets once it has drawn.
const DEPTH_PASS_RESET_STATE: u32 = 0x98;
/// `cdecl(value, count)`: sets state `0x34` of the device when its counter
/// is clear, then adds `count` to the counter; the same for state `0xa8`.
const COUNTED_STATE_34: u32 = 0x00b9_8070;
const COUNTED_STATE_A8: u32 = 0x00b9_8380;
/// `cdecl(0, 0, 0, 1)` and `cdecl(0, 1)`: render-state calls of the depth
/// pass (`bsrenderstate_xenon.cpp`; no engine-map names).
const RENDER_STATE_980C0: u32 = 0x00b9_80c0;
const RENDER_STATE_98230: u32 = 0x00b9_8230;
/// Four floats (the group's reflect plane) and two floats (a `NiPoint2`)
/// the depth pass publishes for the shaders.
const DEPTH_PLANE_SHADER_CONSTANT: u32 = 0x011f_9604;
const DEPTH_RANGE_SHADER_CONSTANT: u32 = 0x011f_9614;
/// Camera accessors the depth cameras are copied from the viewer with (no
/// engine-map names): `(this, &matrix)` copies nine words to `this + 0x34`;
/// `(this, scale)` stores the scale at `this + 0x64`; `NODE_SCALE_SOURCE`
/// is the `float` at `+0x98` of the viewer; the `float` at `+0xfc` is read
/// from the viewer and stored into the camera (a camera member next to the
/// frustum).
const NODE_SET_LOCAL_ROTATE: u32 = 0x0043_fa80;
const NODE_SET_LOCAL_SCALE: u32 = 0x0044_0490;
const NODE_SCALE_SOURCE: u32 = 0x008d_01e0;
const CAMERA_FLOAT_FC_READ: u32 = 0x0064_47f0;
const CAMERA_FLOAT_FC_WRITE: u32 = 0x0050_7700;
/// The `float`s at `+0xa8` and `+0xa4` of a water form (no engine-map
/// names: folded getters), which `fn_004ec800` publishes as a `NiPoint2`
/// (the one at `+0xa4` first).
const WATER_FORM_FLOAT_A8: u32 = 0x009b_88a0;
const WATER_FORM_FLOAT_A4: u32 = 0x0081_2870;
/// The reference value of the depth pass's stencil state.
const DEPTH_STENCIL_REFERENCE: u32 = 0xff;

// ---------------------------------------------------------------------------
// Globals.

/// The `TES*` (`TES + 0x34` is `pInteriorCell`).
const TES_POINTER: u32 = 0x011d_ea10;
/// `PlaceableWaterGroup::bRenderWorldReflections` and
/// `bRenderSkyReflections` (Xbox PDB statics; match by use), and
/// `iWorldReflectionThreadStage` / `iSkyReflectionThreadStage`.
const RENDER_WORLD_REFLECTIONS: u32 = 0x011c_7a66;
const RENDER_SKY_REFLECTIONS: u32 = 0x011c_7a67;
const WORLD_REFLECTION_THREAD_STAGE: u32 = 0x011c_7a6c;
const SKY_REFLECTION_THREAD_STAGE: u32 = 0x011c_7a70;
/// `TESWaterSystem::iActiveWaterGroups` (Xbox PDB static; matches by use).
const ACTIVE_WATER_GROUPS: u32 = 0x011c_7a68;
/// The stencil mask of the group whose depth was rendered last.
const LAST_DEPTH_STENCIL_MASK: u32 = 0x011c_7a74;
/// `PlaceableWaterGroup::spWorldReflectionMap` and `spSkyReflectionMap`
/// (`NiPointer<BSRenderedTexture>` statics; match by use).
const WORLD_REFLECTION_MAP: u32 = 0x011c_7ad4;
const SKY_REFLECTION_MAP: u32 = 0x011c_7c2c;
/// `PlaceableWaterGroup::spDepthMap` and `spWadingWaterHeightMap`
/// (`NiPointer<BSRenderedTexture>` statics; match by use).
const DEPTH_MAP: u32 = 0x011c_7b68;
const WADING_WATER_HEIGHT_MAP: u32 = 0x011c_7b64;
/// Four floats: the clear colour the depth pass sets.
const DEPTH_CLEAR_COLOR: u32 = 0x011a_9bd0;
/// A float `UpdateWaterShaderProperties_ov2` stores (`00885d70` of the form).
const WATER_SHADER_FLOAT: u32 = 0x011f_f108;
/// The 24 words `fn_004e3d60` publishes for the shader: from
/// `0x011ffe48`, the scroll rows and the blend factors (see there).
const SHADER_NOISE_BASE: u32 = 0x011f_fe48;
/// The width and height words of the noise map's rendered texture.
const NOISE_WIDTH: u32 = 0x011a_d81c;
const NOISE_HEIGHT: u32 = 0x011a_d820;

/// INI settings (`SettingT<INISettingCollection>` statics), by the name the
/// game's static initializer registers them under.
/// `bAutoWaterSilhouetteReflections:Water`.
const SETTING_AUTO_SILHOUETTE_REFLECTIONS: u32 = 0x011c_7a90;
/// `bForceLowDetailReflections:Water`.
const SETTING_FORCE_LOW_DETAIL_REFLECTIONS: u32 = 0x011c_7aa8;
/// `bUseWaterReflections:Water`.
const SETTING_USE_WATER_REFLECTIONS: u32 = 0x011c_7b6c;
/// `bUsePerWorldSpaceWaterNoise:Water`.
const SETTING_USE_PER_WORLD_SPACE_NOISE: u32 = 0x011c_7b98;
/// `bUseWaterDepth:Water`.
const SETTING_USE_WATER_DEPTH: u32 = 0x011c_7bbc;
/// `bForceHighDetailReflections:Water`.
const SETTING_FORCE_HIGH_DETAIL_REFLECTIONS: u32 = 0x011c_7c00;
/// `bUseWaterRefractions:Water`.
const SETTING_USE_WATER_REFRACTIONS: u32 = 0x011c_7c60;

/// Globals of the functions from `004e4730` on.
/// `PlayerCharacter*` (`thePlayer`); the sound update and the group lookups
/// use it.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// `TESWaterSystem::bWaterEnabled` (Xbox PDB static; matches by use):
/// `EnableWaterSystem` sets it, `fn_004e6620` clears it.
const WATER_ENABLED: u32 = 0x0118_9624;
/// The byte `EnableWaterSystem` sets to 1 and `fn_004e6620` clears (not
/// matched to a name).
const WATER_REQUEST_FLAG: u32 = 0x011a_d86e;
/// `TESWaterSystem::iLODWaterObjects` (Xbox PDB static; matches by use).
const LOD_WATER_OBJECTS: u32 = 0x011c_7a4c;
/// `TESWaterSystem::bDisplayWaterSoundPlacement` (Xbox PDB static; matches
/// by use): draw debug markers for the water sound update.
const DISPLAY_WATER_SOUND_PLACEMENT: u32 = 0x011c_7a64;
/// The byte the water sound update keeps: 1 while it started the sound.
const WATER_SOUND_STARTED: u32 = 0x011c_7cfc;
/// `INISettingCollection` settings: `bUseWater:Water`,
/// `fWaterGroupHeightRange:Water`, `uNearWaterRadius:Water`,
/// `uNearWaterPoints:Water`, `fNearWaterIndoorTolerance:Water`,
/// `fNearWaterOutdoorTolerance:Water` and `fAlpha:Water`.
const SETTING_USE_WATER: u32 = 0x011c_7adc;
const SETTING_WATER_GROUP_HEIGHT_RANGE: u32 = 0x011c_7a7c;
const SETTING_WATER_ALPHA: u32 = 0x011c_7d00;
/// The `NiPoint3 (0, 0, 1)` `CreateQuadData` builds once, and its guard
/// bits (1: the point, 2: the alpha setting).
const QUAD_NORMAL: u32 = 0x011c_7d0c;
const QUAD_STATICS_BUILT: u32 = 0x011c_7d18;
/// The `NiMatrix3` identity (nine floats).
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// A `NiPoint2` of two zero floats (`004e6a80` starts its sum from it).
const ZERO_POINT2: u32 = 0x011f_4980;
/// `0.01` (`float`): the tolerance of the plane comparisons.
const PLANE_TOLERANCE: u32 = 0x0101_3ea4;
/// A `float` global `004e6580` compares the member at `+0xdc` with (1.0 on
/// this exe).
const FLOAT_THRESHOLD_011AD834: u32 = 0x011a_d834;
/// `0.1` (`double`), `2.0`, `1.0`, `0.0`, `-1.0` and `10.0` (`double`s), the
/// `float` `10.0`, `-FLT_MAX` and the length limit `1e-6` (`double`).
const ZERO_POINT_ONE: u32 = 0x0101_ffa0;
const TWO: u32 = 0x0101_1590;
const ONE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_2060;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const TEN: u32 = 0x0102_0758;
const TEN_FLOAT: u32 = 0x0101_7b78;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
/// `"WATER: Adjusting water object ('%s') height from %f to closeby water
/// group at height : %f"`.
const ADJUSTING_HEIGHT_MESSAGE: u32 = 0x0102_3130;
/// `"fAlpha:Water"`.
const ALPHA_SETTING_NAME: u32 = 0x0102_318c;

/// `0.017453292` (`double`): degrees to radians.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// `255.0` (`double`).
const BYTE_RANGE: u32 = 0x0101_e568;
/// `100.0` (`double`).
const ONE_HUNDRED: u32 = 0x0101_7a40;
/// `-1.0` (`float`).
const MINUS_ONE: u32 = 0x0101_2054;
/// `"%s"`.
const FORMAT_STRING: u32 = 0x0101_9f08;
/// `"WATER: Can not render water group at height %f using water type %s.
/// You are using too many water groups : %d"`.
const TOO_MANY_GROUPS_MESSAGE: u32 = 0x0102_3060;
/// `"WATER: LOD Water objects still trying to update in an interior when
/// they should not be."`
const LOD_IN_INTERIOR_MESSAGE: u32 = 0x0102_30d0;

/// `TESWaterForm` virtual at +0x130 (the Xbox PDB's `GetObjectTypeName`):
/// the name the log message shows.
const WATER_FORM_GET_NAME: u32 = 0x130;
/// `TESObjectREFR` base form virtual at +0x140: its water form (null when it
/// has none).
const BASE_FORM_GET_WATER_FORM: u32 = 0x140;
/// `TESObjectREFR` virtual at +0x100 (the Xbox PDB's `IsActor` sits at the
/// same offset): true for the references the groups keep in
/// `ActorsInWaterList`.
const REFERENCE_IS_ACTOR_VIRTUAL: u32 = 0x100;
/// `TESObjectREFR` virtual at +0x160: a test `AddPlaceableWater_ov2` skips
/// the height adjustment on. The PC table is shifted by 4 against the Xbox
/// PDB somewhere before `Get3D` (+0x1d0 on the PC, +0x1cc there), so this is
/// the Xbox `GetQuestObject` (+0x15c) or `SetActorCause` (+0x160); not
/// confirmed.
const REFERENCE_SKIP_ADJUST_VIRTUAL: u32 = 0x160;
/// `TESObjectREFR::Set3D(node, 1)` (+0x1cc on the PC, +0x1c8 in the Xbox PDB).
const REFERENCE_SET_3D_VIRTUAL: u32 = 0x1cc;
/// The 3D object's virtual at +0x18 `UpdateWaterShaderProperties_ov2` tests.
const NODE_PROPERTIES_VIRTUAL: u32 = 0x18;
/// The property's virtual at +0xa4 (a count, taken as a 16-bit value).
const PROPERTY_PASS_COUNT_VIRTUAL: u32 = 0xa4;
/// The rendered texture's virtuals at +0x94 / +0x98 (width, height).
const TEXTURE_WIDTH_VIRTUAL: u32 = 0x94;
const TEXTURE_HEIGHT_VIRTUAL: u32 = 0x98;

// ---------------------------------------------------------------------------
// Helpers.

/// The address of `field` of `object`.
fn address_of<S, T>(object: Ptr<S>, field: Field<S, T>) -> u32 {
    object.addr() + field.off
}

/// The object a `NiPointer` slot (or the head of a list) holds.
fn pointer_in_slot(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// Stores `value` in a `NiPointer` slot.
fn assign_slot(e: &mut Engine, slot: u32, value: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(value))
    );
}

/// An INI setting read as a `bool` (the byte at the setting's value).
fn setting_flag(e: &mut Engine, setting: u32) -> bool {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(value) != 0
}

/// Whether the current cell is an interior (`TES::pInteriorCell` through
/// `005f36f0`; see the module notes).
fn in_interior(e: &mut Engine) -> bool {
    let tes = e.global::<u32>(TES_POINTER);
    typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32()
        != 0
}

/// `byte [0x011c7a59]`: the flag `004e2180` returns.
fn water_skipped(e: &mut Engine) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2180,
        crate::forms::fields::read_water_underwater(e)
    ))
    .bool()
}

/// Calls `visit` for every item of an `NiTPointerList`, the way every loop
/// of the unit does: the next position is fetched before the item is
/// visited, so the visitor may remove the item.
fn for_each_list_item(e: &mut Engine, list: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    let mut position = pointer_in_slot(e, list);
    while position != 0 {
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let item = e.mem.u32(slot);
        visit(e, item);
        position = next;
    }
}

/// `NiAVObject::GetProperty(node, 3)`: the node's water shader property.
fn water_shader_property(e: &mut Engine, node: u32) -> Ptr<WaterShaderProperty> {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(3u32))
    )
    .into_ret()
    .ptr()
}

/// A `float` getter called with `ECX = this` (the result is in ST0).
fn float_getter(e: &mut Engine, getter: u32, this: u32) -> f32 {
    e.call(getter, &args![this]).f32()
}

/// Clears the reflection, refraction and depth texture slots of a water
/// shader property whose feature is off or whose INI setting forbids it,
/// then the normal-map slot.
fn clear_disabled_texture_slots(e: &mut Engine, property: Ptr<WaterShaderProperty>) {
    let reflections = e.get(property, WaterShaderProperty::bReflections);
    if !(reflections && setting_flag(e, SETTING_USE_WATER_REFLECTIONS)) {
        assign_slot(
            e,
            address_of(property, WaterShaderProperty::spReflectionMap),
            0,
        );
    }
    let refractions = e.get(property, WaterShaderProperty::bRefractions);
    if !(refractions && setting_flag(e, SETTING_USE_WATER_REFRACTIONS)) {
        assign_slot(
            e,
            address_of(property, WaterShaderProperty::spRefractionMap),
            0,
        );
    }
    let depth = e.get(property, WaterShaderProperty::bDepth);
    if !(depth && setting_flag(e, SETTING_USE_WATER_DEPTH)) {
        assign_slot(e, address_of(property, WaterShaderProperty::spDepthMap), 0);
    }
    assign_slot(
        e,
        address_of(property, WaterShaderProperty::spNoiseNormalMap),
        0,
    );
}

/// Gives the rendered texture in `slot` back to the texture manager, when
/// there is one (the slot itself is not cleared). Returns whether there was
/// one.
fn return_rendered_texture(e: &mut Engine, slot: u32) -> bool {
    if pointer_in_slot(e, slot) == 0 {
        return false;
    }
    let texture = pointer_in_slot(e, slot);
    let manager = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0ea0,
        crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_da10,
        crate::shader::texture_pool::give_back(e, crate::word_as(manager), crate::word_as(texture))
    );
    true
}

/// Copies a 16-byte `NiPoint4`/`NiColorA` word for word.
fn copy_four_words(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// Stores a packed colour (red in the low byte) as a `NiColorA` with alpha
/// 1.0 at `destination`.
fn store_packed_color(e: &mut Engine, destination: u32, packed: u32) {
    let range: f64 = e.global(BYTE_RANGE);
    let red = ((packed & 0xff) as f64 / range) as f32;
    let green = (((packed >> 8) & 0xff) as f64 / range) as f32;
    let blue = (((packed >> 16) & 0xff) as f64 / range) as f32;
    e.with_stack(0x10, |e, color| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                crate::word_as(red),
                crate::word_as(green),
                crate::word_as(blue),
                crate::word_as(1.0f32)
            )
        );
        copy_four_words(e, color.addr(), destination);
    });
}

// Typed from 004e21b0
// ---------------------------------------------------------------------------
// Translated functions.

/// `TESWaterSystem::UpdatePlaceableWater` (Xbox PDB): decides which water
/// groups render this frame (a group renders while one of its water
/// references is near the `viewer` node, or when `force_update` is set),
/// sets up their reflection and depth passes, renders the depth maps and
/// updates the shader properties of the rendered groups. When no group
/// renders it gives the shared textures back.
///
/// `viewer` is an `NiAVObject` (the player's 3D); only its world position is
/// read.
pub fn tes_water_system_update_placeable_water(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: Ptr,
    force_update: bool,
) {
    let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    let mut any_group_switched_on = false;
    e.set_global(ACTIVE_WATER_GROUPS, 0u32);

    // Which groups render: every group starts off and is switched on by a
    // water reference of its own that is in range.
    for_each_list_item(e, group_list, |e, item| {
        let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
        e.set(group, PlaceableWaterGroup::bRenderGroup, false);
        e.set(group, PlaceableWaterGroup::bRenderGroupReflections, false);
        e.set(group, PlaceableWaterGroup::bRenderDepth, false);
        e.set(
            group,
            PlaceableWaterGroup::bRenderSilhouetteReflections,
            false,
        );
        let members = group.at(PlaceableWaterGroup::PlaceableWaterList).addr();
        for_each_list_item(e, members, |e, reference| {
            if update_group_member(e, this, viewer, force_update, group, reference) {
                any_group_switched_on = true;
            }
        });
        settle_group_after_members(e, this, group);
    });

    let world_reflections = e.global::<u8>(RENDER_WORLD_REFLECTIONS) != 0;
    let sky_reflections = e.global::<u8>(RENDER_SKY_REFLECTIONS) != 0;
    if !any_group_switched_on && !world_reflections && !sky_reflections {
        // Nothing renders: give the shared textures back.
        return_rendered_texture(e, DEPTH_MAP);
        return_rendered_texture(e, WADING_WATER_HEIGHT_MAP);
        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            let water_type = e.get(group, PlaceableWaterGroup::pWaterType);
            if !water_type.is_null() {
                let slot = address_of(
                    water_type.cast::<TESWaterForm>(),
                    TESWaterForm::spNoiseNormalMap,
                );
                if return_rendered_texture(e, slot) {
                    assign_slot(e, slot, 0);
                }
            }
        });
        assign_slot(e, DEPTH_MAP, 0);
        assign_slot(e, WADING_WATER_HEIGHT_MAP, 0);
        return;
    }

    let interior = in_interior(e);
    if !interior {
        if e.global::<u8>(RENDER_WORLD_REFLECTIONS) != 0 {
            let stage = e.get(this, TESWaterSystem::iAccumulationCount);
            e.set_global(WORLD_REFLECTION_THREAD_STAGE, stage);
            e.set(
                this,
                TESWaterSystem::iAccumulationCount,
                stage.wrapping_add(1),
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_aa00,
                crate::cell_refs::water::fn_004eaa00(
                    e,
                    crate::word_as(this),
                    crate::word_as(viewer)
                )
            );
        }
        if e.global::<u8>(RENDER_SKY_REFLECTIONS) != 0 {
            let stage = e.get(this, TESWaterSystem::iAccumulationCount);
            e.set_global(SKY_REFLECTION_THREAD_STAGE, stage);
            e.set(
                this,
                TESWaterSystem::iAccumulationCount,
                stage.wrapping_add(1),
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_af80,
                crate::cell_refs::water::fn_004eaf80(
                    e,
                    crate::word_as(this),
                    crate::word_as(viewer)
                )
            );
        }
    }

    // Set up the passes of every rendered group.
    for_each_list_item(e, group_list, |e, item| {
        let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
        if !e.get(group, PlaceableWaterGroup::bRenderGroup) || water_skipped(e) {
            return;
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(
                e,
                crate::word_as(address_of(this, TESWaterSystem::ReflectionRefMap))
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(
                e,
                crate::word_as(address_of(this, TESWaterSystem::DepthRefMap))
            )
        );
        e.call(
            LIST_REMOVE_ALL,
            &args![address_of(group, PlaceableWaterGroup::StaticDepthObjects)],
        );
        e.call(
            LIST_REMOVE_ALL,
            &args![address_of(group, PlaceableWaterGroup::DynamicDepthObjects)],
        );
        let stage = e.get(this, TESWaterSystem::iAccumulationCount);
        if stage.wrapping_add(1) < 0x10 {
            if setting_flag(e, SETTING_USE_WATER_REFLECTIONS)
                && e.get(group, PlaceableWaterGroup::bRenderGroupReflections)
            {
                let stage = e.get(this, TESWaterSystem::iAccumulationCount);
                e.set(group, PlaceableWaterGroup::iReflectionThreadStage, stage);
                e.set(
                    this,
                    TESWaterSystem::iAccumulationCount,
                    stage.wrapping_add(1),
                );
                let high_detail =
                    setting_flag(e, SETTING_FORCE_HIGH_DETAIL_REFLECTIONS) || in_interior(e);
                let low_detail: u32 = if high_detail { 0 } else { 1 };
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_9d40,
                    crate::cell_refs::water::fn_004e9d40(
                        e,
                        crate::word_as(this),
                        crate::word_as(viewer),
                        crate::word_as(group),
                        crate::word_as(low_detail)
                    )
                );
            }
            if e.get(group, PlaceableWaterGroup::bRenderDepth)
                && setting_flag(e, SETTING_USE_WATER_DEPTH)
            {
                let stage = e.get(this, TESWaterSystem::iAccumulationCount);
                e.set(group, PlaceableWaterGroup::iDepthThreadStage, stage);
                e.set(
                    this,
                    TESWaterSystem::iAccumulationCount,
                    stage.wrapping_add(1),
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_bef0,
                    crate::cell_refs::water::fn_004ebef0(
                        e,
                        crate::word_as(this),
                        crate::word_as(viewer),
                        crate::word_as(group)
                    )
                );
            }
        } else {
            // Too many groups for the 16 stages: log it and switch the group off.
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, group_list));
            let water_type = e.get(group, PlaceableWaterGroup::pWaterType);
            let name = e.vcall(water_type.addr(), WATER_FORM_GET_NAME, &[]).u32();
            let height = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(
                    e,
                    crate::word_as(address_of(group, PlaceableWaterGroup::ReflectWaterPlane))
                )
            )
            .into_ret()
            .f32();
            e.with_stack(0x100, |e, text| {
                e.call(
                    FORMATTED_PRINT,
                    &args![
                        text,
                        0x100u32,
                        TOO_MANY_GROUPS_MESSAGE,
                        height as f64,
                        name,
                        count
                    ],
                );
                e.call(LOG_MESSAGE, &args![FORMAT_STRING, text]);
            });
            e.set(group, PlaceableWaterGroup::bRenderGroup, false);
        }
    });

    if !in_interior(e) {
        if e.global::<u8>(RENDER_WORLD_REFLECTIONS) != 0 && !water_skipped(e) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_b540,
                crate::cell_refs::water::fn_004eb540(e, crate::word_as(this))
            );
        }
        if e.global::<u8>(RENDER_SKY_REFLECTIONS) != 0 && !water_skipped(e) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_bbe0,
                crate::cell_refs::water::fn_004ebbe0(e, crate::word_as(this))
            );
        }
        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            if e.get(group, PlaceableWaterGroup::bRenderGroup) && !water_skipped(e) {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_56c0,
                    crate::cell_refs::water::fn_004e56c0(
                        e,
                        crate::word_as(this),
                        crate::word_as(group)
                    )
                );
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_58a0,
                    crate::cell_refs::water::fn_004e58a0(
                        e,
                        crate::word_as(this),
                        crate::word_as(group),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
        });
    } else {
        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            if e.get(group, PlaceableWaterGroup::bRenderGroup) && !water_skipped(e) {
                if setting_flag(e, SETTING_USE_WATER_REFLECTIONS)
                    && e.get(group, PlaceableWaterGroup::bRenderGroupReflections)
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_b220,
                        crate::cell_refs::water::fn_004eb220(
                            e,
                            crate::word_as(this),
                            crate::word_as(group)
                        )
                    );
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_56c0,
                    crate::cell_refs::water::fn_004e56c0(
                        e,
                        crate::word_as(this),
                        crate::word_as(group)
                    )
                );
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_58a0,
                    crate::cell_refs::water::fn_004e58a0(
                        e,
                        crate::word_as(this),
                        crate::word_as(group),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
        });
    }

    // Render the depth maps: the clear colour is set to the depth colour for
    // the duration and restored afterwards.
    render_depth_maps(e, this, viewer);

    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(
            e,
            crate::word_as(address_of(this, TESWaterSystem::WaterTypeUpdateMap))
        )
    );
    for_each_list_item(e, group_list, |e, item| {
        let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
        if e.get(group, PlaceableWaterGroup::bRenderGroup) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_3520,
                crate::cell_refs::water::tes_water_system_update_water_shader_properties(
                    e,
                    crate::word_as(this),
                    crate::word_as(group)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_3d60,
                crate::cell_refs::water::fn_004e3d60(
                    e,
                    crate::word_as(this),
                    crate::word_as(group)
                )
            );
        }
    });
}

/// What `UpdatePlaceableWater` does for one water reference of a group
/// (`reference` can be a null item): switches the group on when the
/// reference is in range, records what the group has to render (reflections,
/// depth, silhouette reflections) and drops the reference's shader textures
/// the settings do not allow. Returns whether this call switched the group
/// on.
fn update_group_member(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: Ptr,
    force_update: bool,
    group: Ptr<PlaceableWaterGroup>,
    reference: u32,
) -> bool {
    let mut switched_on = false;
    let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if reference != 0 && e.vcall(reference, REFERENCE_GET_3D, &[]).u32() != 0 {
        let parent_cell_matches = {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            cell != 0 && {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            }
        };
        let relevant = parent_cell_matches
            || (typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_32c0,
                crate::cell_refs::components::teswater_test_form_flag_8000000(
                    e,
                    crate::word_as(base_form)
                )
            )
            .into_ret()
            .bool()
                && !in_interior(e));
        if relevant {
            let node = e.vcall(reference, REFERENCE_GET_3D, &[]).u32();
            let culled = typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
            )
            .into_ret()
            .bool();
            let in_range = !culled
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_62e0,
                    crate::cell_refs::components::teswater_query_node_first_child(
                        e,
                        crate::word_as(this),
                        crate::word_as(reference),
                        crate::word_as(viewer)
                    )
                )
                .into_ret()
                .bool();
            if in_range || force_update {
                if !e.get(group, PlaceableWaterGroup::bRenderGroup) {
                    let active = e.global::<u32>(ACTIVE_WATER_GROUPS);
                    e.set_global(ACTIVE_WATER_GROUPS, active.wrapping_add(1));
                    e.set(group, PlaceableWaterGroup::bRenderGroup, true);
                    switched_on = true;
                    if !water_skipped(e) {
                        if in_interior(e) {
                            e.set(group, PlaceableWaterGroup::bRenderGroupReflections, true);
                        } else if e.get(group, PlaceableWaterGroup::bGroupAtWorldSpaceWaterHeight) {
                            e.set_global(RENDER_WORLD_REFLECTIONS, 1u8);
                        } else {
                            e.set_global(RENDER_SKY_REFLECTIONS, 1u8);
                        }
                    }
                }
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_32e0,
                    crate::cell_refs::components::teswater_test_form_flag_10000000(
                        e,
                        crate::word_as(base_form)
                    )
                )
                .into_ret()
                .bool()
                    && typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_3280,
                        crate::cell_refs::components::teswater_test_form_flag_0200(
                            e,
                            crate::word_as(base_form)
                        )
                    )
                    .into_ret()
                    .bool()
                {
                    let actors = address_of(group, PlaceableWaterGroup::ActorsInWaterList);
                    let objects = address_of(group, PlaceableWaterGroup::ObjectInWaterList);
                    let needs_depth = !typed_call!(
                        crate::scene::FAMILY,
                        0x0076_b610,
                        crate::scene::helpers::word_8_is_zero(e, crate::word_as(actors))
                    )
                    .into_ret()
                    .bool()
                        || !typed_call!(
                            crate::scene::FAMILY,
                            0x0076_b610,
                            crate::scene::helpers::word_8_is_zero(e, crate::word_as(objects))
                        )
                        .into_ret()
                        .bool()
                        || needs_depth_for_reference(e, reference, base_form);
                    if needs_depth {
                        e.set(group, PlaceableWaterGroup::bRenderDepth, true);
                    }
                }
                if !in_interior(e)
                    && setting_flag(e, SETTING_AUTO_SILHOUETTE_REFLECTIONS)
                    && (typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_2440,
                        crate::game_update::tes_cells::is_cell_water(e, crate::word_as(base_form))
                    )
                    .into_ret()
                    .bool()
                        || setting_flag(e, SETTING_FORCE_LOW_DETAIL_REFLECTIONS)
                        || typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004e_3300,
                            crate::cell_refs::components::teswater_test_form_flag_40000(
                                e,
                                crate::word_as(base_form)
                            )
                        )
                        .into_ret()
                        .bool())
                {
                    e.set(
                        group,
                        PlaceableWaterGroup::bRenderSilhouetteReflections,
                        true,
                    );
                }
            }
        }
    }

    // The reference's own shader property: a reference whose group is not
    // rendering loses all its textures; one that renders keeps those the
    // settings allow.
    let rendering = e.get(group, PlaceableWaterGroup::bRenderGroup);
    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    if node != 0 {
        let owner = typed_call!(
            crate::magic::FAMILY,
            0x0040_30b0,
            crate::magic::alchemy_item::addiction_item(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        if owner != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner))
                == WATER_OWNER_TYPE
        {
            let property = water_shader_property(e, node);
            if reference != 0 && !rendering {
                assign_slot(
                    e,
                    address_of(property, WaterShaderProperty::spReflectionMap),
                    0,
                );
                assign_slot(
                    e,
                    address_of(property, WaterShaderProperty::spRefractionMap),
                    0,
                );
                assign_slot(
                    e,
                    address_of(property, WaterShaderProperty::spNoiseNormalMap),
                    0,
                );
                assign_slot(e, address_of(property, WaterShaderProperty::spDepthMap), 0);
            } else {
                clear_disabled_texture_slots(e, property);
            }
        }
    }
    switched_on
}

/// The part of the depth decision that looks at the reference itself, when
/// nothing is in the water: the reflected references of its extra data, then
/// the base form flags.
fn needs_depth_for_reference(e: &mut Engine, reference: u32, base_form: u32) -> bool {
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let reflected = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f140,
        crate::extra_data::rooms::reflected_refs(e, crate::word_as(extra))
    )
    .into_ret()
    .u32();
    if reflected != 0 {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        let reflected = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f140,
            crate::extra_data::rooms::reflected_refs(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, reflected)
        ) {
            return true;
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_32a0,
        crate::cell_refs::components::teswater_test_form_flag_0800(e, crate::word_as(base_form))
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_2440,
        crate::game_update::tes_cells::is_cell_water(e, crate::word_as(base_form))
    )
    .into_ret()
    .bool()
    {
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3260,
            crate::cell_refs::fields::teswater_return_constant_1(e)
        );
        return !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, object));
    }
    false
}

/// What `UpdatePlaceableWater` does for a group once all its references were
/// looked at: a group that does not render hands back its wading-water
/// textures and is released; one that does render keeps only the textures
/// the settings allow, and gives the shared depth map back when depth is off.
fn settle_group_after_members(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
) {
    let wading_geometry = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
    if !e.get(group, PlaceableWaterGroup::bRenderGroup) {
        if pointer_in_slot(e, wading_geometry) != 0 {
            let geometry = pointer_in_slot(e, wading_geometry);
            let property = water_shader_property(e, geometry);
            assign_slot(
                e,
                address_of(property, WaterShaderProperty::spReflectionMap),
                0,
            );
            assign_slot(
                e,
                address_of(property, WaterShaderProperty::spRefractionMap),
                0,
            );
            assign_slot(e, address_of(property, WaterShaderProperty::spDepthMap), 0);
            assign_slot(
                e,
                address_of(property, WaterShaderProperty::spNoiseNormalMap),
                0,
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_58a0,
            crate::cell_refs::water::fn_004e58a0(
                e,
                crate::word_as(this),
                crate::word_as(group),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if pointer_in_slot(e, wading_geometry) != 0 {
        let geometry = pointer_in_slot(e, wading_geometry);
        let property = water_shader_property(e, geometry);
        clear_disabled_texture_slots(e, property);
    }
    if !setting_flag(e, SETTING_USE_WATER_REFLECTIONS) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_58a0,
            crate::cell_refs::water::fn_004e58a0(
                e,
                crate::word_as(this),
                crate::word_as(group),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    if !setting_flag(e, SETTING_USE_WATER_DEPTH) {
        return_rendered_texture(e, DEPTH_MAP);
        assign_slot(e, DEPTH_MAP, 0);
    }
}

/// The depth-map part of `UpdatePlaceableWater`: with the clear colour set
/// to the depth colour and the viewer's position sent to `004e20c0`, every
/// rendered group that wants depth is rendered into the shared depth map and
/// put through the image-space depth effect; the clear colour is restored
/// at the end.
fn render_depth_maps(e: &mut Engine, this: Ptr<TESWaterSystem>, viewer: Ptr) {
    let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    let mut first_group = true;
    e.with_stack(0x40, |e, scratch| {
        let saved_clear_color = scratch.addr();
        let depth_color = saved_clear_color + 0x10;
        let position_point = saved_clear_color + 0x20;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(saved_clear_color),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32)
            )
        );
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        e.vcall(
            renderer,
            RENDERER_GET_CLEAR_COLOR,
            &args![saved_clear_color],
        );
        for i in 0..4 {
            let word = e.mem.u32(DEPTH_CLEAR_COLOR + 4 * i);
            e.mem.set_u32(depth_color + 4 * i, word);
        }
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        e.vcall(renderer, RENDERER_SET_CLEAR_COLOR, &args![depth_color]);
        let translate = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(viewer))
        )
        .into_ret()
        .u32();
        let x = e.mem.u32(translate);
        let y = e.mem.u32(translate + 4);
        let z = e.mem.u32(translate + 8);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(position_point),
                crate::word_as(f32::from_bits(x)),
                crate::word_as(f32::from_bits(y)),
                crate::word_as(f32::from_bits(z)),
                crate::word_as(0.0f32)
            )
        );
        let words: Vec<u32> = (0..4).map(|i| e.mem.u32(position_point + 4 * i)).collect();
        typed_call!(
            leaf::FAMILY,
            0x004e_20c0,
            leaf::store_colour(e, 0x1eu32, words[0], words[1], words[2], words[3])
        );

        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            if !(e.get(group, PlaceableWaterGroup::bRenderGroup)
                && setting_flag(e, SETTING_USE_WATER_DEPTH)
                && e.get(group, PlaceableWaterGroup::bRenderDepth)
                && !water_skipped(e))
            {
                return;
            }
            let texture = pointer_in_slot(e, DEPTH_MAP);
            let stopped = typed_call!(
                crate::scene::FAMILY,
                0x00b6_b260,
                crate::scene::frame::render_target_group(e, crate::word_as(texture))
            )
            .into_ret()
            .u32();
            let mode: u32 = if first_group { 7 } else { 0 };
            typed_call!(
                crate::shader::FAMILY,
                0x00b6_b8d0,
                crate::shader::render_targets::begin_default(
                    e,
                    crate::word_as(mode),
                    crate::word_as(stopped)
                )
            );
            let camera = pointer_in_slot(e, address_of(group, PlaceableWaterGroup::spDepthCamera));
            let stencil = e.get(group, PlaceableWaterGroup::iStencilBitMask);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_cb60,
                crate::cell_refs::water::fn_004ecb60(
                    e,
                    crate::word_as(this),
                    crate::word_as(camera),
                    crate::word_as(group),
                    crate::word_as(first_group as u32),
                    crate::word_as(stencil & 0xffff)
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b9_88e0,
                crate::shader::batch::end_pass(e)
            );
            e.set_global(LAST_DEPTH_STENCIL_MASK, stencil);
            e.with_stack(SHADER_PARAM_SIZE, |e, param| {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b8_a9e0,
                    crate::shader::effect_parameters::construct(e, crate::word_as(param))
                );
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b8_ab10,
                    crate::shader::effect_parameters::init_map(
                        e,
                        crate::word_as(param),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b8_a790,
                    crate::shader::effect_parameters::set_pixel(
                        e,
                        crate::word_as(param),
                        crate::word_as(0u32),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(1.0f32)
                    )
                );
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b9_8180,
                    crate::shader::state::set_stencil_function(
                        e,
                        crate::word_as(2u32),
                        crate::word_as(0xffu32),
                        crate::word_as(stencil),
                        crate::word_as(0u32)
                    )
                );
                let texture = pointer_in_slot(e, DEPTH_MAP);
                let renderer = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_0e90,
                    crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
                );
                let manager = typed_call!(
                    crate::game_update::FAMILY,
                    0x004e_3270,
                    crate::game_update::image_space::image_space_manager(e)
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b8_c730,
                    crate::shader::image_manager::render_effect(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0x28u32),
                        crate::word_as(renderer),
                        crate::word_as(texture),
                        crate::word_as(param),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_c800,
                    crate::cell_refs::water::fn_004ec800(
                        e,
                        crate::word_as(this),
                        crate::word_as(group),
                        crate::word_as(stencil & 0xffff)
                    )
                );
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_b790,
                    crate::shader::render_targets::leave_mode(e)
                );
                first_group = false;
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b8_a8e0,
                    crate::shader::effect_parameters::delete(e, crate::word_as(param))
                );
            });
        });

        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        e.vcall(
            renderer,
            RENDERER_SET_CLEAR_COLOR,
            &args![saved_clear_color],
        );
    });
}

// Typed from 004e3320
/// `TESWaterSystem::UpdateLODWater` (Xbox PDB): the same decision as
/// `UpdatePlaceableWater` for the single LOD water group. Logs a message
/// when it runs in an interior (LOD water must not). A water reference in
/// range (or any, with `force_update`) switches the group on and points its
/// shader property at the shared world or sky reflection map; one that is
/// not loses its reflection map; when no reference is left the rendered
/// group's shader properties are updated.
pub fn tes_water_system_update_lod_water(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: Ptr,
    force_update: bool,
) {
    if e.get(this, TESWaterSystem::pLODWaterGroup).is_null() {
        return;
    }
    if in_interior(e) {
        e.call(LOG_MESSAGE, &args![LOD_IN_INTERIOR_MESSAGE]);
        return;
    }
    let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
    e.set(lod_group, PlaceableWaterGroup::bRenderGroup, false);
    let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
    let members = lod_group.at(PlaceableWaterGroup::PlaceableWaterList).addr();
    for_each_list_item(e, members, |e, reference| {
        let mut active = false;
        if e.vcall(reference, REFERENCE_GET_3D, &[]).u32() != 0 {
            let node = e.vcall(reference, REFERENCE_GET_3D, &[]).u32();
            let culled = typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
            )
            .into_ret()
            .bool();
            active = !culled
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_62e0,
                    crate::cell_refs::components::teswater_query_node_first_child(
                        e,
                        crate::word_as(this),
                        crate::word_as(reference),
                        crate::word_as(viewer)
                    )
                )
                .into_ret()
                .bool();
        }
        if active || force_update {
            let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
            e.set(lod_group, PlaceableWaterGroup::bRenderGroup, true);
            let node = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_8030,
                crate::cell_refs::components::teswater_update_node_first_child(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            if node != 0 {
                let property = water_shader_property(e, node);
                if !water_skipped(e) {
                    let reflection_map = address_of(property, WaterShaderProperty::spReflectionMap);
                    if e.get(property, WaterShaderProperty::bFullReflections) {
                        e.set_global(RENDER_WORLD_REFLECTIONS, 1u8);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x006e_5cc0,
                            crate::ai::movement::ni_pointer_assign(
                                e,
                                crate::word_as(reflection_map),
                                crate::word_as(WORLD_REFLECTION_MAP)
                            )
                        );
                    } else {
                        e.set_global(RENDER_SKY_REFLECTIONS, 1u8);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x006e_5cc0,
                            crate::ai::movement::ni_pointer_assign(
                                e,
                                crate::word_as(reflection_map),
                                crate::word_as(SKY_REFLECTION_MAP)
                            )
                        );
                    }
                } else {
                    let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_58a0,
                        crate::cell_refs::water::fn_004e58a0(
                            e,
                            crate::word_as(this),
                            crate::word_as(lod_group),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
        } else if e.vcall(reference, REFERENCE_GET_3D, &[]).u32() != 0 {
            let node = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_8030,
                crate::cell_refs::components::teswater_update_node_first_child(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            if node != 0 {
                let property = water_shader_property(e, node);
                assign_slot(
                    e,
                    address_of(property, WaterShaderProperty::spReflectionMap),
                    0,
                );
            }
        }
    });
    let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
    if e.get(lod_group, PlaceableWaterGroup::bRenderGroup) {
        let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3520,
            crate::cell_refs::water::tes_water_system_update_water_shader_properties(
                e,
                crate::word_as(this),
                crate::word_as(lod_group)
            )
        );
    }
}

// Typed from 004e3520
/// `TESWaterSystem::UpdateWaterShaderProperties` (Xbox PDB): updates the
/// shader property of every water reference of `group`.
pub fn tes_water_system_update_water_shader_properties(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
) {
    let members = group.at(PlaceableWaterGroup::PlaceableWaterList).addr();
    for_each_list_item(e, members, |e, reference| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3590,
            crate::cell_refs::water::tes_water_system_update_water_shader_properties_ov2(
                e,
                crate::word_as(this),
                crate::word_as(group),
                crate::word_as(reference)
            )
        );
    });
}

// Typed from 004e3590
/// `TESWaterSystem::UpdateWaterShaderProperties_ov2` (Xbox PDB): copies the
/// water form of one water `reference` into its shader property. The
/// property is only touched when the reference's 3D object has the water
/// owner type and the property has `bUpdateConstants` set: colours (shallow,
/// deep, reflection), the form's amounts, the fog values (the underwater
/// ones when the player is underwater), the settings-controlled flags
/// (reflections, refractions, depth) and the depth falloff. When a flag
/// changed, the render-pass lists of the property and of the group's
/// wading-water property are reset.
pub fn tes_water_system_update_water_shader_properties_ov2(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    reference: u32,
) {
    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    if node == 0 || e.vcall(node, NODE_PROPERTIES_VIRTUAL, &[]).u32() == 0 {
        return;
    }
    let owner = typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if owner == 0
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner)) != WATER_OWNER_TYPE
    {
        return;
    }
    let property = water_shader_property(e, node);
    let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let water_form = e.vcall(base_form, BASE_FORM_GET_WATER_FORM, &[]).u32();
    if property.is_null()
        || water_form == 0
        || !e.get(property, WaterShaderProperty::bUpdateConstants)
    {
        return;
    }

    let packed = typed_call!(
        crate::scene::FAMILY,
        0x004f_9bf0,
        crate::scene::helpers::word_at_ac(e, crate::word_as(water_form))
    )
    .into_ret()
    .u32();
    store_packed_color(
        e,
        address_of(property, WaterShaderProperty::pShallowColor),
        packed,
    );
    let packed = typed_call!(
        crate::ai::FAMILY,
        0x009e_e040,
        crate::ai::operations::dialogue_package_get_actor_started_conversation(
            e,
            crate::word_as(water_form)
        )
    )
    .addr();
    store_packed_color(
        e,
        address_of(property, WaterShaderProperty::pDeepColor),
        packed,
    );
    let packed = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(water_form)
        )
    )
    .addr();
    store_packed_color(
        e,
        address_of(property, WaterShaderProperty::pReflectionColor),
        packed,
    );

    let value = float_getter(e, 0x0064_4930, water_form);
    e.set(property, WaterShaderProperty::value_00b8, value);
    let value = float_getter(e, 0x008d_01e0, water_form);
    e.set(property, WaterShaderProperty::value_00bc, value);
    let value = float_getter(e, 0x0058_0100, water_form);
    e.set(property, WaterShaderProperty::value_00c0, value);
    let value = float_getter(e, 0x004a_0d90, water_form);
    e.set(property, WaterShaderProperty::value_00c4, value);
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3cc0,
        crate::cell_refs::records::get_tes_water_form_f_fresnel_amount(
            e,
            crate::word_as(Ptr::<()>::new(water_form))
        )
    )
    .into_ret()
    .f32();
    e.set(property, WaterShaderProperty::fFresnelAmount, value);
    let value = float_getter(e, 0x004a_0db0, water_form);
    e.set(property, WaterShaderProperty::value_0100, value);
    let value = float_getter(e, 0x0064_6f50, water_form);
    e.set(property, WaterShaderProperty::value_0104, value);
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3d20,
        crate::cell_refs::records::get_tes_water_form_f_light_radius(
            e,
            crate::word_as(Ptr::<()>::new(water_form))
        )
    )
    .into_ret()
    .f32();
    e.set(property, WaterShaderProperty::value_00d0, value);
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3d40,
        crate::cell_refs::records::get_tes_water_form_f_light_brightness(
            e,
            crate::word_as(Ptr::<()>::new(water_form))
        )
    )
    .into_ret()
    .f32();
    e.set(property, WaterShaderProperty::value_00d4, value);
    let value = float_getter(e, 0x009a_5480, water_form);
    e.set(property, WaterShaderProperty::fNoiseScale, value);
    let value = float_getter(e, 0x0088_5d70, water_form);
    e.set_global(WATER_SHADER_FLOAT, value);

    if water_skipped(e)
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3c40,
            crate::cell_refs::fields::teswater_read_water_flag(e)
        ) != 0
    {
        let fog_far = float_getter(e, 0x0050_7b20, water_form);
        e.set(property, WaterShaderProperty::fFogFar, fog_far);
        let far = float_getter(e, 0x0050_7b20, water_form);
        let near = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3d00,
            crate::cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(
                e,
                crate::word_as(Ptr::<()>::new(water_form))
            )
        )
        .into_ret()
        .f32();
        e.set(
            property,
            WaterShaderProperty::fFogRange,
            (far as f64 - near as f64) as f32,
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3c70,
            crate::cell_refs::components::teswater_test_form_flag_80000000(
                e,
                crate::word_as(base_form)
            )
        )
        .into_ret()
        .bool()
        {
            let value = float_getter(e, 0x0050_8070, water_form);
            e.set(property, WaterShaderProperty::fFogAmount, value);
        }
    } else {
        let fog_far = float_getter(e, 0x009b_88a0, water_form);
        e.set(property, WaterShaderProperty::fFogFar, fog_far);
        let far = float_getter(e, 0x009b_88a0, water_form);
        let near = float_getter(e, 0x0081_2870, water_form);
        e.set(
            property,
            WaterShaderProperty::fFogRange,
            (far as f64 - near as f64) as f32,
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3c70,
            crate::cell_refs::components::teswater_test_form_flag_80000000(
                e,
                crate::word_as(base_form)
            )
        )
        .into_ret()
        .bool()
        {
            let value = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_3ce0,
                crate::cell_refs::records::get_tes_water_form_f_fog_amount(
                    e,
                    crate::word_as(Ptr::<()>::new(water_form))
                )
            )
            .into_ret()
            .f32();
            e.set(property, WaterShaderProperty::fFogAmount, value);
        } else {
            e.set(property, WaterShaderProperty::fFogAmount, 0.0f32);
        }
    }
    let value = float_getter(e, 0x0094_42a0, water_form);
    e.set(property, WaterShaderProperty::fUVScale, value);

    let old_reflections = e
        .mem
        .u8(property.addr() + WaterShaderProperty::bReflections.off);
    let old_refractions = e
        .mem
        .u8(property.addr() + WaterShaderProperty::bRefractions.off);
    let old_depth = e.mem.u8(property.addr() + WaterShaderProperty::bDepth.off);
    let reflections = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3c50,
        crate::cell_refs::components::teswater_test(e, crate::word_as(base_form))
    )
    .into_ret()
    .bool()
        && setting_flag(e, SETTING_USE_WATER_REFLECTIONS);
    e.set(property, WaterShaderProperty::bReflections, reflections);
    let refractions = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3280,
        crate::cell_refs::components::teswater_test_form_flag_0200(e, crate::word_as(base_form))
    )
    .into_ret()
    .bool()
        && setting_flag(e, SETTING_USE_WATER_REFRACTIONS);
    e.set(property, WaterShaderProperty::bRefractions, refractions);
    let depth = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_32e0,
        crate::cell_refs::components::teswater_test_form_flag_10000000(
            e,
            crate::word_as(base_form)
        )
    )
    .into_ret()
    .bool()
        && setting_flag(e, SETTING_USE_WATER_DEPTH);
    e.set(property, WaterShaderProperty::bDepth, depth);
    if u8::from(reflections) != old_reflections
        || u8::from(refractions) != old_refractions
        || u8::from(depth) != old_depth
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3c00,
            crate::cell_refs::methods::teswater_invoke_p_render_pass_list(
                e,
                crate::word_as(property)
            )
        );
        let wading = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
        if pointer_in_slot(e, wading) != 0 {
            let geometry = pointer_in_slot(e, wading);
            let wading_property = water_shader_property(e, geometry);
            let passes = e.vcall(
                wading_property.addr(),
                PROPERTY_PASS_COUNT_VIRTUAL,
                &args![0u32],
            );
            if passes.u16() != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_3c00,
                    crate::cell_refs::methods::teswater_invoke_p_render_pass_list(
                        e,
                        crate::word_as(wading_property)
                    )
                );
            }
        }
    }
    let flag = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3ca0,
        crate::cell_refs::components::teswater_test_form_flag_20000000(
            e,
            crate::word_as(base_form)
        )
    )
    .into_ret()
    .bool();
    e.set(property, WaterShaderProperty::bObjectTexCoords, flag);

    let start = float_getter(e, 0x0064_4950, water_form) as f64;
    let end = float_getter(e, 0x0064_4970, water_form);
    if start == end as f64 {
        let minus_one: f32 = e.global(MINUS_ONE);
        e.set(property, WaterShaderProperty::value_00d8, minus_one);
        e.set(property, WaterShaderProperty::value_00dc, 0.0f32);
    } else {
        let value = float_getter(e, 0x0064_4950, water_form);
        e.set(property, WaterShaderProperty::value_00d8, value);
        let value = float_getter(e, 0x0064_4970, water_form);
        e.set(property, WaterShaderProperty::value_00dc, value);
    }
}

// Typed from 004e3d60
/// Per-frame water form update for the references of `group`: for every
/// reference whose base form has a valid water form, makes sure the water
/// shader property has its noise map (the system's shared one, or the form's
/// own, loading it when needed), creates the form's rendered noise texture
/// once, shares it with the property, scrolls the form's three texture
/// scroll rows by the wind and wraps them into 0..1, publishes the rows and
/// the blend factors for the shader and renders the noise map when the
/// water type has not been updated yet this frame.
pub fn fn_004e3d60(e: &mut Engine, this: Ptr<TESWaterSystem>, group: Ptr<PlaceableWaterGroup>) {
    let members = group.at(PlaceableWaterGroup::PlaceableWaterList).addr();
    for_each_list_item(e, members, |e, reference| {
        update_water_form_for_reference(e, this, reference);
    });
}

/// One iteration of `fn_004e3d60`.
fn update_water_form_for_reference(e: &mut Engine, this: Ptr<TESWaterSystem>, reference: u32) {
    let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let water_form_address = e.vcall(base_form, BASE_FORM_GET_WATER_FORM, &[]).u32();
    if water_form_address == 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0058_0080,
            crate::dispatch::forward::teswaterform_forward_to_member_texture_name_length(
                e,
                crate::word_as(water_form_address)
            )
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let water_form: Ptr<TESWaterForm> = Ptr::new(water_form_address);

    let flush_object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4680,
        crate::cell_refs::fields::teswater_read_flush_object(e)
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4690,
        crate::cell_refs::fields::teswater_read_u8_at_2b8(e, crate::word_as(flush_object))
    )
    .into_ret()
    .u8()
        == 0
    {
        let flush_object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4680,
            crate::cell_refs::fields::teswater_read_flush_object(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00b9_b7f0,
            crate::shader::noise_passes::active(e, crate::word_as(flush_object))
        );
    }

    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    if node == 0 {
        return;
    }
    let owner = typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if owner == 0
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner)) != WATER_OWNER_TYPE
    {
        return;
    }
    let property = water_shader_property(e, node);
    let noise_height_map = address_of(property, WaterShaderProperty::spNoiseHeightMap);

    // The property's noise map: the system's shared one, or the form's own.
    if setting_flag(e, SETTING_USE_PER_WORLD_SPACE_NOISE) {
        if pointer_in_slot(e, noise_height_map) == 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_45a0,
                crate::cell_refs::water::fn_004e45a0(
                    e,
                    crate::word_as(this),
                    crate::word_as(noise_height_map)
                )
            );
        }
    } else if pointer_in_slot(e, noise_height_map) == 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4640,
            crate::cell_refs::records::get_tes_water_form_b_reset_noise_texture(
                e,
                crate::word_as(water_form)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        e.with_stack(8, |e, texture| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(texture),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0058_00e0,
                crate::dispatch::forward::ni_pointer_forward_to_member_pointer_copy(
                    e,
                    crate::word_as(water_form),
                    crate::word_as(texture)
                )
            );
            if pointer_in_slot(e, texture.addr()) != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0058_00e0,
                    crate::dispatch::forward::ni_pointer_forward_to_member_pointer_copy(
                        e,
                        crate::word_as(water_form),
                        crate::word_as(noise_height_map)
                    )
                );
            } else {
                let name = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0058_00a0,
                    crate::dispatch::forward::teswaterform_forward_to_member_string_text_or_empty(
                        e,
                        crate::word_as(water_form)
                    )
                )
                .into_ret()
                .u32();
                let tes = e.global::<u32>(TES_POINTER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_68c0,
                    crate::cell_refs::tes::tes_create_texture_image(
                        e,
                        crate::word_as(tes),
                        crate::word_as(name),
                        crate::word_as(noise_height_map),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_4660,
                crate::cell_refs::records::set_tes_water_form_b_reset_noise_texture(
                    e,
                    crate::word_as(water_form),
                    crate::word_as(0u8)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(texture))
            );
        });
    }

    // The form's rendered noise texture, created once from the property's.
    let form_noise_map = address_of(water_form, TESWaterForm::spNoiseNormalMap);
    if pointer_in_slot(e, noise_height_map) != 0 && pointer_in_slot(e, form_noise_map) == 0 {
        let noise = pointer_in_slot(e, noise_height_map);
        let width = e.vcall(noise, TEXTURE_WIDTH_VIRTUAL, &[]).u32();
        e.set_global(NOISE_WIDTH, width);
        let noise = pointer_in_slot(e, noise_height_map);
        let height = e.vcall(noise, TEXTURE_HEIGHT_VIRTUAL, &[]).u32();
        e.set_global(NOISE_HEIGHT, height);
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        let manager = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        let created = typed_call!(
            crate::shader::FAMILY,
            0x00b6_e110,
            crate::shader::texture_lists::by_kind(
                e,
                crate::word_as(manager),
                crate::word_as(renderer),
                crate::word_as(0x13u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        assign_slot(e, form_noise_map, created);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(address_of(property, WaterShaderProperty::spNoiseNormalMap)),
            crate::word_as(form_noise_map)
        )
    );

    // Only the first reference of a water form in an update scrolls and
    // renders its noise.
    let update_map = address_of(this, TESWaterSystem::WaterTypeUpdateMap);
    // JIP LN's G106 (a fix row, `0x4E4000` nop4 and `WriteRelCall(0x4E400E,
    // UpdateWaterTexturesHook)`): the handler's answer takes the place of the map's find; its low
    // byte is "already updated". Words: the map and the water form.
    let jip_answer = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x004e_400e, &[update_map, water_form.addr()])
    } else {
        None
    };
    let already_updated = match jip_answer {
        Some(answer) => answer & 0xff != 0,
        None => e.with_stack(1, |e, flag| {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_c850,
                crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(
                    e,
                    crate::word_as(update_map),
                    crate::word_as(water_form),
                    crate::word_as(flag)
                )
            )
            .into_ret()
            .bool()
        }),
    };
    if already_updated {
        return;
    }
    if pointer_in_slot(e, noise_height_map) != 0 {
        scroll_and_render_noise(e, water_form, property);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0084_d310,
        crate::save::global_data::fn_0084d310(
            e,
            crate::word_as(update_map),
            crate::word_as(water_form),
            crate::word_as(1u32)
        )
    );
}

/// A `float` getter of a water form that the texture scroll multiplies by
/// the time step (`this` is the form).
type ScrollCoefficient = fn(&mut Engine, Ptr<TESWaterForm>) -> f32;

/// The scrolling and noise render of `fn_004e3d60`, for the first reference
/// of a water form in an update: scrolls the form's three texture rows by
/// their wind, wraps them into 0..1, publishes them (and the height scales
/// and amplitudes) for the shader and renders the noise map.
fn scroll_and_render_noise(
    e: &mut Engine,
    water_form: Ptr<TESWaterForm>,
    property: Ptr<WaterShaderProperty>,
) {
    let noise_scale = e.get(property, WaterShaderProperty::fNoiseScale);
    e.set_global(SHADER_NOISE_BASE, noise_scale);
    let time_step = typed_call!(
        crate::game_update::FAMILY,
        0x0045_2e70,
        crate::game_update::tes_cells::wind_value(e, crate::word_as(1u32))
    )
    .into_ret()
    .f32();
    let direction0 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_45e0,
        crate::cell_refs::records::get_tes_water_form_f_noise_wind_direction0(
            e,
            crate::word_as(water_form)
        )
    )
    .into_ret()
    .f32();
    let direction1 = float_getter(e, 0x0096_6a20, water_form.addr());
    let direction2 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4600,
        crate::cell_refs::records::get_tes_water_form_f_noise_wind_direction2(
            e,
            crate::word_as(water_form)
        )
    )
    .into_ret()
    .f32();
    let to_radians: f64 = e.global(DEGREES_TO_RADIANS);

    // Each row moves by (speed * time step) times the sine (x) and cosine
    // (y) of its wind direction.
    let speed0: ScrollCoefficient = |e, form| float_getter(e, 0x0064_47d0, form.addr());
    let speed1: ScrollCoefficient = |e, form| float_getter(e, 0x004e_4620, form.addr());
    let speed2: ScrollCoefficient = |e, form| float_getter(e, 0x0064_47f0, form.addr());
    let rows: [(Field<TESWaterForm, f32>, f32, u32, ScrollCoefficient); 6] = [
        (TESWaterForm::fTexScroll0R, direction0, 0x004e_44b0, speed0),
        (TESWaterForm::fTexScroll0G, direction0, 0x004e_4470, speed0),
        (TESWaterForm::fTexScroll1R, direction1, 0x004e_44b0, speed1),
        (TESWaterForm::fTexScroll1G, direction1, 0x004e_4470, speed1),
        (TESWaterForm::fTexScroll2R, direction2, 0x004e_44b0, speed2),
        (TESWaterForm::fTexScroll2G, direction2, 0x004e_4470, speed2),
    ];
    for (field, direction, trig, speed) in rows {
        let angle = (x87_step(direction as f64) * to_radians).single();
        let trig_value = e.call(trig, &args![angle]).f32() as f64;
        let speed_value = speed(e, water_form) as f64;
        let old = e.get(water_form, field);
        let new = ((x87_step(speed_value) * time_step as f64) * trig_value + old as f64).single();
        e.set(water_form, field, new);
    }
    for field in [
        TESWaterForm::fTexScroll0R,
        TESWaterForm::fTexScroll0G,
        TESWaterForm::fTexScroll1R,
        TESWaterForm::fTexScroll1G,
        TESWaterForm::fTexScroll2R,
        TESWaterForm::fTexScroll2G,
    ] {
        e.inline_helper().call(
            0x004e_44f0,
            &engine_core::args![
                Ptr::<()>::new(address_of(water_form, field)),
                0.0f32,
                1.0f32
            ],
        );
    }

    // The three scroll rows (four words each from +0x34, +0x44, +0x54 of the
    // form), published after the noise scale.
    for (row, source) in [0x34u32, 0x44, 0x54].into_iter().enumerate() {
        for i in 0..4 {
            let word = e.mem.u32(water_form.addr() + source + 4 * i);
            e.mem
                .set_u32(SHADER_NOISE_BASE + 4 + 16 * row as u32 + 4 * i, word);
        }
    }

    // Three height scales, then three amplitudes.
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_45c0,
        crate::cell_refs::records::get_tes_water_form_f_height_uv_scale0(
            e,
            crate::word_as(water_form)
        )
    )
    .into_ret()
    .f32();
    publish_height_scale(e, scale, SHADER_NOISE_BASE + 0x34);
    let scale = float_getter(e, 0x0082_1640, water_form.addr());
    publish_height_scale(e, scale, SHADER_NOISE_BASE + 0x38);
    let scale = float_getter(e, 0x0082_1660, water_form.addr());
    publish_height_scale(e, scale, SHADER_NOISE_BASE + 0x3c);
    let amplitude = float_getter(e, 0x0056_7470, water_form.addr());
    e.set_global(SHADER_NOISE_BASE + 0x44, amplitude);
    let amplitude = float_getter(e, 0x0082_1680, water_form.addr());
    e.set_global(SHADER_NOISE_BASE + 0x48, amplitude);
    let amplitude = float_getter(e, 0x0081_33b0, water_form.addr());
    e.set_global(SHADER_NOISE_BASE + 0x4c, amplitude);

    let form_noise_map = pointer_in_slot(e, address_of(water_form, TESWaterForm::spNoiseNormalMap));
    let height_map = pointer_in_slot(
        e,
        address_of(property, WaterShaderProperty::spNoiseHeightMap),
    );
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_75f0,
        crate::shader::image_manager::render_indexed_pair(
            e,
            crate::word_as(manager),
            crate::word_as(0x21u32),
            crate::word_as(renderer),
            crate::word_as(height_map),
            crate::word_as(form_noise_map),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
}

/// A height scale for the shader: the value divided by 100, rounded up
/// (`fn_004e4430`) and combined with 1.0 by `00404010`.
fn publish_height_scale(e: &mut Engine, value: f32, destination: u32) {
    let hundred: f64 = e.global(ONE_HUNDRED);
    let scaled = (value as f64 / hundred) as f32;
    let rounded = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4430,
        crate::cell_refs::operations::teswater_query(e, crate::word_as(scaled))
    )
    .into_ret()
    .f32();
    let combined = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(1.0f32), crate::word_as(rounded))
    )
    .into_ret()
    .f32();
    e.set_global(destination, combined);
}

// Typed from 004e45a0
/// Points the `NiPointer` slot `destination` at the system's shared noise
/// texture (`spWaterNoiseTexture`, +0x1c).
pub fn fn_004e45a0(e: &mut Engine, this: Ptr<TESWaterSystem>, destination: u32) {
    let source = address_of(this, TESWaterSystem::spWaterNoiseTexture);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(destination),
            crate::word_as(source)
        )
    );
}

// Typed from 004e46b0
/// `TESWaterSystem::AddPlaceableWater` (Xbox PDB): reads the reference's 3D
/// node's world position and rotation matrix and passes them (copied to
/// locals) to `AddPlaceableWater_ov2` (`004e4730`) with the reference.
pub fn tes_water_system_add_placeable_water(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    reference: u32,
) {
    let node = e.vcall(reference, REFERENCE_GET_3D, &[]).u32();
    let translate = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let position: Vec<u32> = (0..3).map(|i| e.mem.u32(translate + 4 * i)).collect();
    let node = e.vcall(reference, REFERENCE_GET_3D, &[]).u32();
    let rotate = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let matrix: Vec<u32> = (0..9).map(|i| e.mem.u32(rotate + 4 * i)).collect();
    e.with_stack(0x30, |e, locals| {
        for (i, word) in position.iter().chain(matrix.iter()).enumerate() {
            e.mem.set_u32(locals.addr() + 4 * i as u32, *word);
        }
        let matrix_copy = locals.addr() + 0x0c;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4730,
            crate::cell_refs::water::tes_water_system_add_placeable_water_ov2(
                e,
                crate::word_as(this),
                crate::word_as(reference),
                crate::word_as(locals),
                crate::word_as(matrix_copy)
            )
        );
    });
}

// ---------------------------------------------------------------------------
// Helpers of the functions from `004e4730` on.

/// Copies `count` words.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// `TESObjectREFR::Get3D` (the virtual at +0x1d0): the 3D object of a
/// reference, null when it has none.
fn reference_node(e: &mut Engine, reference: u32) -> u32 {
    e.vcall(reference, REFERENCE_GET_3D, &[]).u32()
}

/// Whether the reference belongs in `ActorsInWaterList` (the virtual at
/// +0x100).
fn reference_is_actor(e: &mut Engine, reference: u32) -> bool {
    e.vcall(reference, REFERENCE_IS_ACTOR_VIRTUAL, &[]).bool()
}

/// A float INI setting read through `00403e20`.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}

/// An integer INI setting read through `0043d4d0`.
fn setting_int(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u32(value)
}

/// `NiTPointerListBase::AddHead(list, &item)`: the game passes the address
/// of a local holding the item.
fn list_add_head(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0076_b660,
            crate::main_unit::methods::ni_t_pointer_list_base_add_head(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

/// `AddTail(list, &item)`.
fn list_add_tail(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

/// `InsertBefore(list, position, &item)`.
fn list_insert_before(e: &mut Engine, list: u32, position: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        typed_call!(
            crate::main_unit::FAMILY,
            0x007b_5330,
            crate::main_unit::methods::ni_t_pointer_list_base_insert_before(
                e,
                crate::word_as(list),
                crate::word_as(position),
                crate::word_as(slot)
            )
        );
    });
}

/// `RemoveAt(list, &position)`: the game passes the address of a local
/// holding the position, and the call moves it to the next node.
fn list_remove_position(e: &mut Engine, list: u32, position: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), position);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_f590,
            crate::cell_refs::methods::bgsautowater_update_step_2(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

/// The address of the normal of a `NiPlane` (`006815c0` returns `this`).
fn plane_normal(e: &mut Engine, plane: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, plane))
}

/// `NiPlane::m_fConstant` through `0084d030`.
fn plane_constant(e: &mut Engine, plane: u32) -> f32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(plane))
    )
    .into_ret()
    .f32()
}

/// Whether the normal of the plane at `group_plane` equals the one of
/// `plane` within the `0.01` tolerance (`0049e2f0`). The game reads the
/// tolerance first, then the normal of the new plane, then the group's.
fn normals_match(e: &mut Engine, group_plane: u32, plane: u32) -> bool {
    let tolerance = e.global::<f32>(PLANE_TOLERANCE);
    let new_normal = plane_normal(e, plane);
    let group_normal = plane_normal(e, group_plane);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_e2f0,
        crate::dispatch::math::points_close(
            e,
            crate::word_as(group_normal),
            crate::word_as(new_normal),
            crate::word_as(tolerance)
        )
    )
    .into_ret()
    .bool()
}

/// Whether the constants (heights) of the two planes differ by at most
/// `tolerance` (`0049e390`, new plane first).
fn constants_close(e: &mut Engine, group_plane: u32, plane: u32, tolerance: f32) -> bool {
    let new_constant = plane_constant(e, plane);
    let group_constant = plane_constant(e, group_plane);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_e390,
        crate::dispatch::math::floats_close(
            e,
            crate::word_as(group_constant),
            crate::word_as(new_constant),
            crate::word_as(tolerance)
        )
    )
    .into_ret()
    .bool()
}

/// `vector = matrix * vector`, then the vector is unitized (the game copies
/// the product from a temporary and calls `004a0c10`).
fn rotate_and_unitize(e: &mut Engine, matrix: u32, scratch: u32, vector: u32) {
    let product = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4500,
        crate::dispatch::math::rotate(
            e,
            crate::word_as(matrix),
            crate::word_as(scratch),
            crate::word_as(vector)
        )
    )
    .addr();
    copy_words(e, product, vector, 3);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(vector))
    );
}

/// Sets the four texture slots (`+0x13c`, `+0x140`, `+0x138`, `+0x144`) of a
/// water shader property to null, in the order the game does.
fn clear_all_texture_slots(e: &mut Engine, property: Ptr<WaterShaderProperty>) {
    assign_slot(
        e,
        address_of(property, WaterShaderProperty::spReflectionMap),
        0,
    );
    assign_slot(
        e,
        address_of(property, WaterShaderProperty::spRefractionMap),
        0,
    );
    assign_slot(
        e,
        address_of(property, WaterShaderProperty::spNoiseNormalMap),
        0,
    );
    assign_slot(e, address_of(property, WaterShaderProperty::spDepthMap), 0);
}

/// Points the reflection slot of a water shader property at the group's own
/// reflection map in an interior, else at the shared world or sky map
/// (the choice `FINISH_GROUP` makes).
fn assign_group_reflection_map(
    e: &mut Engine,
    property: Ptr<WaterShaderProperty>,
    group: Ptr<PlaceableWaterGroup>,
) {
    let slot = address_of(property, WaterShaderProperty::spReflectionMap);
    if in_interior(e) {
        let own_map = address_of(group, PlaceableWaterGroup::spGroupReflectionMap);
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                crate::word_as(slot),
                crate::word_as(own_map)
            )
        );
    } else if e.get(group, PlaceableWaterGroup::bGroupAtWorldSpaceWaterHeight) {
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                crate::word_as(slot),
                crate::word_as(WORLD_REFLECTION_MAP)
            )
        );
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                crate::word_as(slot),
                crate::word_as(SKY_REFLECTION_MAP)
            )
        );
    }
}

/// The list the group keeps `object` in: `ActorsInWaterList` for actors,
/// `ObjectInWaterList` for everything else.
fn object_list_of_group(e: &mut Engine, object: u32, group: u32) -> u32 {
    if reference_is_actor(e, object) {
        group + 0x3c
    } else {
        group + 0x30
    }
}

/// Finds `object` in the group's object or actor list the way
/// `RemoveTESObjectFromWaterGroup_ov2` does (the list is chosen again at every
/// step). Returns the position of the node, or 0.
fn find_object_in_group(e: &mut Engine, object: u32, group: u32) -> u32 {
    let list = object_list_of_group(e, object, group);
    let mut position = pointer_in_slot(e, list);
    let mut found_position = 0;
    let mut found = false;
    while position != 0 && !found {
        let list = object_list_of_group(e, object, group);
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let list = object_list_of_group(e, object, group);
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        if e.mem.u32(slot) == object {
            found = true;
            found_position = position;
        }
        position = next;
    }
    found_position
}

// Typed from 004e4730
// ---------------------------------------------------------------------------
// Translated functions, second session (`004e4730` on).

/// `TESWaterSystem::AddPlaceableWater_ov2` (Xbox PDB): registers the water
/// `reference` placed at `position` with the rotation `rotation` (an
/// `NiMatrix3`). Does nothing (false) while `bUseWater` is off. The plane of
/// the water is the position with the rotated up vector; a group whose plane
/// has the same normal and a height within `fWaterGroupHeightRange` and the
/// same water type takes the reference (a reference that is not the
/// `+0x160` kind and whose height differs by more than `0.01` is moved to the
/// group's height, with a log message). Otherwise a new group is created and
/// put in the group list in front of the first group that is lower. Then the
/// water system is enabled and the stencil bits are reassigned.
pub fn tes_water_system_add_placeable_water_ov2(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    reference: u32,
    position: u32,
    rotation: u32,
) -> bool {
    if !setting_flag(e, SETTING_USE_WATER) {
        return false;
    }
    e.with_stack(0x70, |e, frame| {
        let frame = frame.addr();
        let up = frame;
        let down = frame + 0x0c;
        let scratch = frame + 0x18;
        let plane_up = frame + 0x24;
        let plane_down = frame + 0x34;
        let moved_position = frame + 0x44;
        let update_data = frame + 0x50;

        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, up, 0.0f32, 0.0f32, 1.0f32)
        );
        let minus_one: f32 = e.global(MINUS_ONE);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, down, 0.0f32, 0.0f32, minus_one)
        );
        rotate_and_unitize(e, rotation, scratch, up);
        rotate_and_unitize(e, rotation, scratch, down);
        typed_call!(crate::culling::FAMILY, 0x00a6_9990, crate::culling::update::plane_through(e, crate::word_as(plane_up), crate::word_as(up), crate::word_as(position)));
        typed_call!(crate::culling::FAMILY, 0x00a6_9990, crate::culling::update::plane_through(e, crate::word_as(plane_down), crate::word_as(down), crate::word_as(position)));
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));

        let list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
        let mut joined_a_group = false;
        let mut insert_before = 0;
        let mut cursor = pointer_in_slot(e, list);
        while cursor != 0 {
            let next = typed_call!(crate::multibound::FAMILY, 0x007b_52d0, crate::multibound::getters::next_position(e, crate::word_as(list), crate::word_as(cursor))).into_ret().u32();
            let slot = typed_call!(crate::multibound::FAMILY, 0x0063_17a0, crate::multibound::getters::item_address(e, crate::word_as(list), crate::word_as(cursor))).into_ret().u32();
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(e.mem.u32(slot));
            let group_plane = address_of(group, PlaceableWaterGroup::ReflectWaterPlane);
            let same_plane = normals_match(e, group_plane, plane_up) && {
                let tolerance = setting_float(e, SETTING_WATER_GROUP_HEIGHT_RANGE);
                constants_close(e, group_plane, plane_up, tolerance)
            };
            if same_plane {
                let water_type = e.vcall(base_form, BASE_FORM_GET_WATER_FORM, &[]).u32();
                if water_type == e.get(group, PlaceableWaterGroup::pWaterType).addr() {
                    if !e
                        .vcall(reference, REFERENCE_SKIP_ADJUST_VIRTUAL, &[])
                        .bool()
                        && {
                            let tolerance = e.global::<f32>(PLANE_TOLERANCE);
                            !constants_close(e, group_plane, plane_up, tolerance)
                        }
                    {
                        // Move the reference to the height of the group.
                        let node = reference_node(e, reference);
                        let translate = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(node))).into_ret().u32();
                        copy_words(e, translate, moved_position, 3);
                        let group_height = plane_constant(e, group_plane);
                        e.mem.set_f32(moved_position + 8, group_height);
                        let node = reference_node(e, reference);
                        typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(moved_position)));
                        typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(reference), crate::word_as(moved_position)));
                        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update_data), crate::word_as(0.0f32), crate::word_as(0u32), crate::word_as(0u32)));
                        let node = reference_node(e, reference);
                        e.vcall(node, NODE_UPDATE_WORLD_DATA, &args![update_data]);
                        if typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))).into_ret().u32() != 0 {
                            let cell = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))).into_ret().u32();
                            typed_call!(crate::cell_refs::FAMILY, 0x0054_7440, crate::cell_refs::components::tesobjectcell_update_world_space_water_height(e, crate::word_as(cell), crate::word_as(group_height)));
                        }
                        let old_height = plane_constant(e, plane_up);
                        let node = reference_node(e, reference);
                        let name = typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(node))).into_ret().u32();
                        let name = typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))).into_ret().u32();
                        e.call(
                            LOG_MESSAGE,
                            &args![
                                ADJUSTING_HEIGHT_MESSAGE,
                                name,
                                old_height as f64,
                                group_height as f64
                            ],
                        );
                    }
                    joined_a_group = true;
                    typed_call!(crate::cell_refs::FAMILY, 0x004e_3590, crate::cell_refs::water::tes_water_system_update_water_shader_properties_ov2(e, crate::word_as(this), crate::word_as(group), crate::word_as(reference)));
                    list_add_head(
                        e,
                        address_of(group, PlaceableWaterGroup::PlaceableWaterList),
                        reference,
                    );
                }
                // (The decompiler's `goto` leaves the loop body here.)
            } else {
                // A group lower than the new plane: the new group goes in
                // front of it.
                let new_constant = plane_constant(e, plane_up);
                let group_constant = plane_constant(e, group_plane);
                if group_constant < new_constant {
                    insert_before = cursor;
                    break;
                }
            }
            cursor = next;
        }

        if !joined_a_group {
            let memory = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0xb0u32))).into_ret().u32();
            let group: Ptr<PlaceableWaterGroup> = if memory == 0 {
                Ptr::new(0)
            } else {
                typed_call!(crate::cell_refs::FAMILY, 0x004e_d5f0, crate::cell_refs::reference_lifecycle::placeable_water_group_placeable_water_group(e, crate::word_as(memory))).into_ret().ptr()
            };
            copy_words(
                e,
                plane_up,
                address_of(group, PlaceableWaterGroup::ReflectWaterPlane),
                4,
            );
            copy_words(
                e,
                plane_down,
                address_of(group, PlaceableWaterGroup::RefractWaterPlane),
                4,
            );
            let water_type = e.vcall(base_form, BASE_FORM_GET_WATER_FORM, &[]).u32();
            e.set(group, PlaceableWaterGroup::pWaterType, Ptr::new(water_type));
            typed_call!(crate::cell_refs::FAMILY, 0x004e_3590, crate::cell_refs::water::tes_water_system_update_water_shader_properties_ov2(e, crate::word_as(this), crate::word_as(group), crate::word_as(reference)));
            list_add_head(
                e,
                address_of(group, PlaceableWaterGroup::PlaceableWaterList),
                reference,
            );
            if insert_before == 0 {
                list_add_tail(e, list, group.addr());
            } else {
                list_insert_before(e, list, insert_before, group.addr());
            }
            if !in_interior(e) {
                let tes = e.global::<u32>(TES_POINTER);
                if typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(tes))).into_ret().u32() != 0 {
                    let tolerance = e.global::<f32>(PLANE_TOLERANCE);
                    let group_height = plane_constant(
                        e,
                        address_of(group, PlaceableWaterGroup::ReflectWaterPlane),
                    );
                    let world_space = typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(tes))).into_ret().u32();
                    let world_height = typed_call!(crate::game_update::FAMILY, 0x0045_cd80, crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(world_space))).into_ret().f32();
                    if typed_call!(crate::dispatch::FAMILY, 0x0049_e390, crate::dispatch::math::floats_close(e, crate::word_as(world_height), crate::word_as(group_height), crate::word_as(tolerance))).into_ret().bool()
                    {
                        e.set(
                            group,
                            PlaceableWaterGroup::bGroupAtWorldSpaceWaterHeight,
                            true,
                        );
                    }
                }
            }
        }
        typed_call!(crate::cell_refs::FAMILY, 0x004e_65d0, crate::cell_refs::components::tes_water_system_enable_water_system(e, crate::word_as(this)));
        typed_call!(crate::cell_refs::FAMILY, 0x004e_5640, crate::cell_refs::water::tes_water_system_reset_stencil_bit_refs(e, crate::word_as(this)));
        true
    })
}

// Typed from 004e4c80
/// Creates the placeable LOD water for a world space (no Xbox PDB name):
/// a temporary `TESObjectREFR` whose object is the world space's
/// placeable-LOD-water form, a `WaterShaderProperty` (flag bytes `+0x61`,
/// and `+0x62` when `full_reflections` is set) and a 0x24-byte property
/// attached to `geometry`, and a `BSFadeNode` the geometry hangs from (below
/// `inner_parent` when there is one). The LOD group (`pLODWaterGroup`) is
/// created from the world space's water height when it does not exist yet.
/// Returns the reference, or null when this world space (or the current one)
/// has no water (the world space byte `+0x4c` bit `0x10`).
///
/// `parent` receives the fade node as a child at the end.
pub fn fn_004e4c80(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    geometry: u32,
    world_space: u32,
    parent: u32,
    inner_parent: u32,
    full_reflections: bool,
) -> u32 {
    let tes = e.global::<u32>(TES_POINTER);
    let current_world_space = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_62c0,
        crate::cell_refs::records::tes_world_space_c_flags_bit_4_set(
            e,
            crate::word_as(current_world_space)
        )
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_62c0,
        crate::cell_refs::records::tes_world_space_c_flags_bit_4_set(
            e,
            crate::word_as(world_space)
        )
    )
    .into_ret()
    .bool()
    {
        return 0;
    }

    // The temporary reference.
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x68u32))
    )
    .into_ret()
    .u32();
    let reference = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_a2f0,
            crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                e,
                crate::word_as(memory)
            )
        )
        .addr()
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(reference))
    );

    // The water shader property.
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x150u32))
    )
    .into_ret()
    .u32();
    let property = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_abb0,
            crate::shader::water_init::construct(e, crate::word_as(memory))
        )
        .addr()
    };
    e.mem.set_u8(property + 0x61, 1);
    if full_reflections {
        e.mem.set_u8(property + 0x62, 1);
    }
    let property_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8220,
        crate::cell_refs::fields::extradataobjects_return_constant(e)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b230,
        crate::nimain::av_object::remove_property_discard(
            e,
            crate::word_as(geometry),
            crate::word_as(property_type)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(geometry),
            crate::word_as(property)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(geometry))
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_7e30,
        crate::shader::manager::prepare_object(
            e,
            crate::word_as(geometry),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );

    // The second property.
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x24u32))
    )
    .into_ret()
    .u32();
    let second_property = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_ec80,
            crate::cell_refs::operations::bgsautowater_construct(e, crate::word_as(memory))
        )
        .addr()
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_ee30,
        crate::dispatch::forward::bgsautowater_forward_5(
            e,
            crate::word_as(second_property),
            crate::word_as(3u32)
        )
    );
    let property_type = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_9660,
        crate::scripts::fields::tesscriptfunctions_return_constant(e)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b230,
        crate::nimain::av_object::remove_property_discard(
            e,
            crate::word_as(geometry),
            crate::word_as(property_type)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(geometry),
            crate::word_as(second_property)
        )
    );

    // The reference's object is the world space's LOD water form.
    let owner = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_60c0,
        crate::cell_refs::world_terrain::inherited_distant_water(e, crate::word_as(world_space))
    )
    .addr();
    let water_form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_0330,
        crate::forms::water_form::placeable_lod_water(e, crate::word_as(owner))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(reference),
            crate::word_as(water_form)
        )
    );

    // The fade node and the hierarchy.
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0xe4u32))
    )
    .into_ret()
    .u32();
    let fade_node = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::culling::FAMILY,
            0x00b4_e150,
            crate::culling::fade::construct(e, crate::word_as(memory))
        )
        .addr()
    };
    let mut innermost = fade_node;
    if inner_parent == 0 {
        e.vcall(fade_node, NODE_ATTACH_CHILD, &args![geometry, 1u32]);
    } else {
        innermost = inner_parent;
        e.vcall(fade_node, NODE_ATTACH_CHILD, &args![inner_parent, 1u32]);
        e.vcall(innermost, NODE_ATTACH_CHILD, &args![geometry, 1u32]);
    }
    e.vcall(reference, REFERENCE_SET_3D_VIRTUAL, &args![fade_node, 1u32]);

    e.with_stack(0x90, |e, frame| {
        let frame = frame.addr();
        let update_data = frame;
        let water_point = frame + 0x0c;
        let matrix = frame + 0x18;
        let up = frame + 0x3c;
        let scratch = frame + 0x48;
        let plane = frame + 0x54;
        let reference_slot = frame + 0x64;
        e.mem.set_u32(reference_slot, reference);

        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update_data), crate::word_as(0.0f32), crate::word_as(0u32), crate::word_as(0u32)));
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(geometry), crate::word_as(update_data)));
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(fade_node), crate::word_as(update_data)));
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(innermost), crate::word_as(update_data)));
        let height = typed_call!(crate::game_update::FAMILY, 0x0045_cd80, crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(world_space))).into_ret().f32();
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, water_point, 0.0f32, 0.0f32, height)
        );
        copy_words(e, IDENTITY_MATRIX, matrix, 9);

        let lod_group = e.get(this, TESWaterSystem::pLODWaterGroup);
        if lod_group.is_null() {
            let memory = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0xb0u32))).into_ret().u32();
            let group: Ptr<PlaceableWaterGroup> = if memory == 0 {
                Ptr::new(0)
            } else {
                typed_call!(crate::cell_refs::FAMILY, 0x004e_d5f0, crate::cell_refs::reference_lifecycle::placeable_water_group_placeable_water_group(e, crate::word_as(memory))).into_ret().ptr()
            };
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, up, 0.0f32, 0.0f32, 1.0f32)
            );
            rotate_and_unitize(e, matrix, scratch, up);
            typed_call!(crate::culling::FAMILY, 0x00a6_9990, crate::culling::update::plane_through(e, crate::word_as(plane), crate::word_as(up), crate::word_as(water_point)));
            copy_words(
                e,
                plane,
                address_of(group, PlaceableWaterGroup::ReflectWaterPlane),
                4,
            );
            let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let water_type = e.vcall(base_form, BASE_FORM_GET_WATER_FORM, &[]).u32();
            e.set(group, PlaceableWaterGroup::pWaterType, Ptr::new(water_type));
            list_add_head(
                e,
                address_of(group, PlaceableWaterGroup::PlaceableWaterList),
                reference,
            );
            if !setting_flag(e, SETTING_FORCE_HIGH_DETAIL_REFLECTIONS) {
                e.set(
                    group,
                    PlaceableWaterGroup::bRenderSilhouetteReflections,
                    true,
                );
            }
            e.set(this, TESWaterSystem::pLODWaterGroup, group);
        } else {
            list_add_head(
                e,
                address_of(lod_group, PlaceableWaterGroup::PlaceableWaterList),
                reference,
            );
            let count = e.global::<i32>(LOD_WATER_OBJECTS);
            e.set_global(LOD_WATER_OBJECTS, count.wrapping_add(1));
        }
    });
    e.vcall(parent, NODE_ATTACH_CHILD, &args![fade_node, 1u32]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_65d0,
        crate::cell_refs::components::tes_water_system_enable_water_system(e, crate::word_as(this))
    );
    reference
}

// Typed from 004e5140
/// Takes a LOD water `reference` away (no Xbox PDB name): its 3D object is
/// detached from `parent` (the virtual at +0xe8), and when the reference is in
/// the LOD group's list it leaves the list, `iLODWaterObjects` goes down,
/// its shader property loses the reflection map, and when the list is empty
/// the LOD group is destroyed; when no water group is left the water system
/// is disabled.
///
/// The second argument is not read.
pub fn fn_004e5140(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    reference: u32,
    _unused_1: u32,
    parent: u32,
) {
    let node = reference_node(e, reference);
    e.vcall(parent, NODE_DETACH_CHILD, &args![node]);
    if e.get(this, TESWaterSystem::pLODWaterGroup).is_null() {
        return;
    }
    // The game reads `pLODWaterGroup` again at every use.
    fn lod_list(e: &mut Engine, this: Ptr<TESWaterSystem>) -> u32 {
        e.get(this, TESWaterSystem::pLODWaterGroup).addr() + 0x24
    }
    let list = lod_list(e, this);
    let mut cursor = pointer_in_slot(e, list);
    while cursor != 0 {
        let list = lod_list(e, this);
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(list),
                crate::word_as(cursor)
            )
        )
        .into_ret()
        .u32();
        let list = lod_list(e, this);
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(list),
                crate::word_as(cursor)
            )
        )
        .into_ret()
        .u32();
        let item = e.mem.u32(slot);
        if item == reference {
            let list = lod_list(e, this);
            list_remove_position(e, list, cursor);
            let count = e.global::<i32>(LOD_WATER_OBJECTS);
            e.set_global(LOD_WATER_OBJECTS, count.wrapping_sub(1));
            let node = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_8030,
                crate::cell_refs::components::teswater_update_node_first_child(
                    e,
                    crate::word_as(this),
                    crate::word_as(item)
                )
            )
            .into_ret()
            .u32();
            if node != 0 {
                let property = water_shader_property(e, node);
                assign_slot(
                    e,
                    address_of(property, WaterShaderProperty::spReflectionMap),
                    0,
                );
            }
            let list = lod_list(e, this);
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) == 0 {
                let group = e.get(this, TESWaterSystem::pLODWaterGroup);
                if !group.is_null() {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_52c0,
                        crate::cell_refs::destroy::teswater_scalar_deleting_destructor(
                            e,
                            crate::word_as(group.addr()),
                            crate::word_as(1u32)
                        )
                    );
                }
                e.set(this, TESWaterSystem::pLODWaterGroup, Ptr::new(0));
            }
            let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
            if typed_call!(
                crate::scene::FAMILY,
                0x0076_b610,
                crate::scene::helpers::word_8_is_zero(e, crate::word_as(groups))
            )
            .into_ret()
            .bool()
                && e.get(this, TESWaterSystem::pLODWaterGroup).is_null()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_6620,
                    crate::cell_refs::water::fn_004e6620(
                        e,
                        crate::word_as(this),
                        crate::word_as(true),
                        crate::word_as(false)
                    )
                )
                .into_ret()
                .bool();
            }
        }
        cursor = next;
    }
}

// Typed from 004e5370
/// `TESWaterSystem::RemovePlaceableWater` (Xbox PDB): takes `reference`,
/// placed at `position` with rotation `rotation`, out of the water group
/// whose plane (same normal and height within `0.01`) it was added to. Its
/// shader property loses its four texture slots; an empty group is removed
/// from the system and destroyed; when no group is left the water system
/// is disabled, and the stencil bits are reassigned. Returns whether the
/// reference was found. Does nothing (false) while water is not enabled
/// (`bWaterEnabled`) or `bUseWater` is off.
///
/// The game also copies the three words at `0x011f426c` to a local it
/// overwrites before use; that dead store is not translated.
pub fn tes_water_system_remove_placeable_water(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    reference: u32,
    position: u32,
    rotation: u32,
) -> bool {
    if e.global::<u8>(WATER_ENABLED) == 0 || !setting_flag(e, SETTING_USE_WATER) {
        return false;
    }
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let up = frame;
        let scratch = frame + 0x0c;
        let plane = frame + 0x18;
        let point = frame + 0x28;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, up, 0.0f32, 0.0f32, 1.0f32)
        );
        rotate_and_unitize(e, rotation, scratch, up);
        copy_words(e, position, point, 3);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9990,
            crate::culling::update::plane_through(
                e,
                crate::word_as(plane),
                crate::word_as(up),
                crate::word_as(point)
            )
        );

        let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
        let mut group_cursor = pointer_in_slot(e, groups);
        while group_cursor != 0 {
            let next_group = typed_call!(
                crate::multibound::FAMILY,
                0x007b_52d0,
                crate::multibound::getters::next_position(
                    e,
                    crate::word_as(groups),
                    crate::word_as(group_cursor)
                )
            )
            .into_ret()
            .u32();
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x0063_17a0,
                crate::multibound::getters::item_address(
                    e,
                    crate::word_as(groups),
                    crate::word_as(group_cursor)
                )
            )
            .into_ret()
            .u32();
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(e.mem.u32(slot));
            let group_plane = address_of(group, PlaceableWaterGroup::ReflectWaterPlane);
            let same_plane = normals_match(e, group_plane, plane) && {
                let tolerance = e.global::<f32>(PLANE_TOLERANCE);
                constants_close(e, group_plane, plane, tolerance)
            };
            if same_plane {
                let members = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
                let mut cursor = pointer_in_slot(e, members);
                while cursor != 0 {
                    let next = typed_call!(
                        crate::multibound::FAMILY,
                        0x007b_52d0,
                        crate::multibound::getters::next_position(
                            e,
                            crate::word_as(members),
                            crate::word_as(cursor)
                        )
                    )
                    .into_ret()
                    .u32();
                    let slot = typed_call!(
                        crate::multibound::FAMILY,
                        0x0063_17a0,
                        crate::multibound::getters::item_address(
                            e,
                            crate::word_as(members),
                            crate::word_as(cursor)
                        )
                    )
                    .into_ret()
                    .u32();
                    let item = e.mem.u32(slot);
                    if item == reference {
                        list_remove_position(e, members, cursor);
                        let node = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004e_8030,
                            crate::cell_refs::components::teswater_update_node_first_child(
                                e,
                                crate::word_as(this),
                                crate::word_as(item)
                            )
                        )
                        .into_ret()
                        .u32();
                        if node != 0 {
                            let property = water_shader_property(e, node);
                            clear_all_texture_slots(e, property);
                        }
                        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, members)) == 0
                        {
                            list_remove_position(e, groups, group_cursor);
                            if !group.is_null() {
                                typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x004e_52c0,
                                    crate::cell_refs::destroy::teswater_scalar_deleting_destructor(
                                        e,
                                        crate::word_as(group.addr()),
                                        crate::word_as(1u32)
                                    )
                                );
                            }
                        }
                        if typed_call!(
                            crate::scene::FAMILY,
                            0x0076_b610,
                            crate::scene::helpers::word_8_is_zero(e, crate::word_as(groups))
                        )
                        .into_ret()
                        .bool()
                        {
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004e_6620,
                                crate::cell_refs::water::fn_004e6620(
                                    e,
                                    crate::word_as(this),
                                    crate::word_as(true),
                                    crate::word_as(false)
                                )
                            )
                            .into_ret()
                            .bool();
                        }
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004e_5640,
                            crate::cell_refs::water::tes_water_system_reset_stencil_bit_refs(
                                e,
                                crate::word_as(this)
                            )
                        );
                        return true;
                    }
                    cursor = next;
                }
            }
            group_cursor = next_group;
        }
        false
    })
}

// Typed from 004e5640
/// `TESWaterSystem::ResetStencilBitRefs` (Xbox PDB): gives the groups, in
/// list order, the stencil masks `1 << 1`, `1 << 2`, ... (`iStencilBitMask`).
pub fn tes_water_system_reset_stencil_bit_refs(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    let mut bit = 1u32;
    for_each_list_item(e, groups, |e, item| {
        let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
        e.set(
            group,
            PlaceableWaterGroup::iStencilBitMask,
            1u32 << (bit & 31),
        );
        bit += 1;
    });
}

// Typed from 004e56c0
/// Finishes a rendered group (no Xbox PDB name): the reflection slot of the
/// shader property of every water reference of the group (and of the
/// wading-water geometry) is pointed at the group's reflection map. In an
/// interior that is the group's own map (`+0x54`), outdoors the shared world
/// map when the group is at the world space water height, else the shared sky
/// map. A reference is used when its cell is of kind 6 (byte `+0x26`) or
/// when its base form has the `0x08000000` flag and the player is not in an
/// interior, and only when its water shader property is of the water
/// shader property class.
pub fn fn_004e56c0(e: &mut Engine, this: Ptr<TESWaterSystem>, group: Ptr<PlaceableWaterGroup>) {
    let members = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
    let mut cursor = pointer_in_slot(e, members);
    while cursor != 0 {
        let reference = e.with_stack(4, |e, position| {
            e.mem.set_u32(position.addr(), cursor);
            let item = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(members),
                    crate::word_as(position)
                )
            )
            .into_ret()
            .u32();
            cursor = e.mem.u32(position.addr());
            e.mem.u32(item)
        });
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if reference == 0 {
            continue;
        }
        let in_cell_of_kind_6 = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
        .into_ret()
        .u32()
            != 0
            && {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            };
        if !in_cell_of_kind_6
            && !(base_form != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_32c0,
                    crate::cell_refs::components::teswater_test_form_flag_8000000(
                        e,
                        crate::word_as(base_form)
                    )
                )
                .into_ret()
                .bool()
                && !in_interior(e))
        {
            continue;
        }
        let node = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_8030,
            crate::cell_refs::components::teswater_update_node_first_child(
                e,
                crate::word_as(this),
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        if node == 0 {
            continue;
        }
        let property = water_shader_property(e, node);
        let is_water_property = typed_call!(
            crate::multibound::FAMILY,
            0x0045_bad0,
            crate::multibound::getters::is_exactly(
                e,
                crate::word_as(WATER_SHADER_PROPERTY_RTTI),
                crate::word_as(property)
            )
        )
        .into_ret()
        .bool();
        if is_water_property && !property.is_null() {
            assign_group_reflection_map(e, property, group);
        }
    }
    let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
    if pointer_in_slot(e, geometry_slot) != 0 {
        let geometry = pointer_in_slot(e, geometry_slot);
        let property = water_shader_property(e, geometry);
        assign_group_reflection_map(e, property, group);
    }
}

// Typed from 004e58a0
/// Releases a group's reflection (no Xbox PDB name): gives the group's own
/// reflection map (`+0x54`) back to the texture manager, clears the
/// reflection slot of the shader property of every water reference of the
/// group whose 3D object has the water owner type, and of the wading-water
/// geometry. Does nothing for a null group.
///
/// The two words after the group are not read; callers pass zeros.
pub fn fn_004e58a0(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    _unused_1: u32,
    _unused_2: u32,
) {
    if group.is_null() {
        return;
    }
    let own_map = address_of(group, PlaceableWaterGroup::spGroupReflectionMap);
    if return_rendered_texture(e, own_map) {
        assign_slot(e, own_map, 0);
    }
    let members = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
    for_each_list_item(e, members, |e, reference| {
        if reference == 0 || reference_node(e, reference) == 0 {
            return;
        }
        let node = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_8030,
            crate::cell_refs::components::teswater_update_node_first_child(
                e,
                crate::word_as(this),
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        if node == 0 {
            return;
        }
        let owner = typed_call!(
            crate::magic::FAMILY,
            0x0040_30b0,
            crate::magic::alchemy_item::addiction_item(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        if owner != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner))
                == WATER_OWNER_TYPE
        {
            let property = water_shader_property(e, node);
            assign_slot(
                e,
                address_of(property, WaterShaderProperty::spReflectionMap),
                0,
            );
        }
    });
    let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
    if pointer_in_slot(e, geometry_slot) != 0 {
        let geometry = pointer_in_slot(e, geometry_slot);
        let property = water_shader_property(e, geometry);
        assign_slot(
            e,
            address_of(property, WaterShaderProperty::spReflectionMap),
            0,
        );
    }
}

// Typed from 004e59f0
/// Finds the water group of a position (no Xbox PDB name). With a water
/// `reference` the plane is the reference's: its 3D object's rotated up
/// vector through its world position, and the water type is the one of its
/// base form (null result when it has no 3D object). Without one the plane
/// is horizontal at `height`, and the water type is the one of the cell of
/// `object` (`TESObjectCELL::GetWaterType`). Returns the first group with the
/// same normal and a height within `0.01` and the same water type (when there
/// is a reference, it must also be in the group's list), or null.
pub fn fn_004e59f0(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    reference: u32,
    object: u32,
    height: f32,
) -> u32 {
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let up = frame;
        let scratch = frame + 0x0c;
        let point = frame + 0x18;
        let plane = frame + 0x24;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, up, 0.0f32, 0.0f32, 1.0f32)
        );
        let water_type = if reference == 0 {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, scratch, 0.0f32, 0.0f32, height)
            );
            copy_words(e, made, point, 3);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_7770,
                crate::cell_refs::components::tes_object_cell_get_water_type(
                    e,
                    crate::word_as(cell)
                )
            )
            .addr()
        } else {
            if reference_node(e, reference) == 0 {
                return 0;
            }
            let node = reference_node(e, reference);
            let rotate = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            rotate_and_unitize(e, rotate, scratch, up);
            let node = reference_node(e, reference);
            let translate = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            copy_words(e, translate, point, 3);
            let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            e.vcall(base_form, BASE_FORM_GET_WATER_FORM, &[]).u32()
        };
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9990,
            crate::culling::update::plane_through(
                e,
                crate::word_as(plane),
                crate::word_as(up),
                crate::word_as(point)
            )
        );

        let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
        let mut cursor = pointer_in_slot(e, groups);
        while cursor != 0 {
            let next = typed_call!(
                crate::multibound::FAMILY,
                0x007b_52d0,
                crate::multibound::getters::next_position(
                    e,
                    crate::word_as(groups),
                    crate::word_as(cursor)
                )
            )
            .into_ret()
            .u32();
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x0063_17a0,
                crate::multibound::getters::item_address(
                    e,
                    crate::word_as(groups),
                    crate::word_as(cursor)
                )
            )
            .into_ret()
            .u32();
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(e.mem.u32(slot));
            let group_plane = address_of(group, PlaceableWaterGroup::ReflectWaterPlane);
            let same_plane = normals_match(e, group_plane, plane) && {
                let tolerance = e.global::<f32>(PLANE_TOLERANCE);
                constants_close(e, group_plane, plane, tolerance)
            };
            if same_plane && e.get(group, PlaceableWaterGroup::pWaterType).addr() == water_type {
                if reference == 0 {
                    return group.addr();
                }
                let members = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
                let mut member_cursor = pointer_in_slot(e, members);
                while member_cursor != 0 {
                    let next_member = typed_call!(
                        crate::multibound::FAMILY,
                        0x007b_52d0,
                        crate::multibound::getters::next_position(
                            e,
                            crate::word_as(members),
                            crate::word_as(member_cursor)
                        )
                    )
                    .into_ret()
                    .u32();
                    let slot = typed_call!(
                        crate::multibound::FAMILY,
                        0x0063_17a0,
                        crate::multibound::getters::item_address(
                            e,
                            crate::word_as(members),
                            crate::word_as(member_cursor)
                        )
                    )
                    .into_ret()
                    .u32();
                    let member = e.mem.u32(slot);
                    if reference == 0 || member == reference {
                        return group.addr();
                    }
                    member_cursor = next_member;
                }
            }
            cursor = next;
        }
        0
    })
}

// Typed from 004e5e50
/// `TESWaterSystem::RemoveTESObjectFromWaterGroup_ov2` (Xbox PDB): takes
/// `object` out of the group's actor list (when it is an actor) or object
/// list. For an actor the wading-water map entry of the object is removed
/// too.
pub fn tes_water_system_remove_tes_object_from_water_group_ov2(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    object: u32,
    group: u32,
) {
    let found_position = find_object_in_group(e, object, group);
    if found_position == 0 {
        return;
    }
    if reference_is_actor(e, object) {
        list_remove_position(e, group + 0x3c, found_position);
        let wading_map = address_of(this, TESWaterSystem::WadingWaterMap);
        let found = e.with_stack(4, |e, value| {
            e.mem.set_u32(value.addr(), 0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(wading_map),
                    crate::word_as(object),
                    crate::word_as(value)
                )
            )
            .into_ret()
            .bool()
        });
        if found {
            typed_call!(
                crate::ai::FAMILY,
                0x0040_5430,
                crate::ai::combat_threat_map::remove_at(
                    e,
                    crate::word_as(wading_map),
                    crate::word_as(object)
                )
            );
        }
    } else {
        list_remove_position(e, group + 0x30, found_position);
    }
}

// Typed from 004e5fe0
/// Takes `object` out of every water group that none of the water zone
/// references of its extra data belongs to (no Xbox PDB name). The zone map
/// is the `ExtraDataList::QWaterZoneMap` of the object; without one (or with
/// no zone reference in the group's list) the object is removed from the
/// group as `RemoveTESObjectFromWaterGroup_ov2` does, after the pending
/// nodes of the object (`0057b200` / `0057b240`) are removed.
///
/// When a zone reference is in a group's list the game does not advance to the
/// next group (the position variable is only updated on the removal path) and
/// runs the same iteration for ever; that hang is reported as a panic.
pub fn fn_004e5fe0(e: &mut Engine, this: Ptr<TESWaterSystem>, object: u32) {
    let extra = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    let zone_map = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f1d0,
        crate::extra_data::more_setters::water_zone_map(e, crate::word_as(extra))
    )
    .into_ret()
    .u32();
    let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    let mut cursor = pointer_in_slot(e, groups);
    while cursor != 0 {
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(groups),
                crate::word_as(cursor)
            )
        )
        .into_ret()
        .u32();
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(groups),
                crate::word_as(cursor)
            )
        )
        .into_ret()
        .u32();
        let group = e.mem.u32(slot);
        let mut not_in_zone = true;
        if zone_map != 0 {
            let mut iterator = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(zone_map))
            )
            .into_ret()
            .u32();
            while iterator != 0 {
                let key = e.with_stack(0x0c, |e, frame| {
                    let frame = frame.addr();
                    e.mem.set_u32(frame, iterator);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_7f20,
                        crate::pathing::navmesh_info_map::map_step(
                            e,
                            crate::word_as(zone_map),
                            crate::word_as(frame),
                            crate::word_as(frame + 4),
                            crate::word_as(frame + 8)
                        )
                    );
                    iterator = e.mem.u32(frame);
                    e.mem.u32(frame + 4)
                });
                let zone_reference =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, key + 4));
                let members = group + 0x24;
                let mut member_cursor = pointer_in_slot(e, members);
                while member_cursor != 0 {
                    let next_member = typed_call!(
                        crate::multibound::FAMILY,
                        0x007b_52d0,
                        crate::multibound::getters::next_position(
                            e,
                            crate::word_as(members),
                            crate::word_as(member_cursor)
                        )
                    )
                    .into_ret()
                    .u32();
                    let slot = typed_call!(
                        crate::multibound::FAMILY,
                        0x0063_17a0,
                        crate::multibound::getters::item_address(
                            e,
                            crate::word_as(members),
                            crate::word_as(member_cursor)
                        )
                    )
                    .into_ret()
                    .u32();
                    if e.mem.u32(slot) == zone_reference {
                        not_in_zone = false;
                        break;
                    }
                    member_cursor = next_member;
                }
                if !not_in_zone {
                    break;
                }
            }
        }
        if !not_in_zone {
            panic!(
                "FalloutNV.exe 004e5fe0 loops for ever here: it does not advance to the next water group after a zone match"
            );
        }
        // Remove the object from the group.
        let found_position = find_object_in_group(e, object, group);
        if found_position != 0 {
            while typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b200,
                crate::cell_refs::scene::loaded_reference_underwater(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_b240,
                    crate::cell_refs::scene_effects::clamped_reference_count(
                        e,
                        crate::word_as(object),
                        crate::word_as(0u32)
                    )
                );
            }
            if reference_is_actor(e, object) {
                list_remove_position(e, group + 0x3c, found_position);
                let wading_map = address_of(this, TESWaterSystem::WadingWaterMap);
                let found = e.with_stack(4, |e, value| {
                    e.mem.set_u32(value.addr(), 0);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0085_3130,
                        crate::dispatch::refs::map_lookup(
                            e,
                            crate::word_as(wading_map),
                            crate::word_as(object),
                            crate::word_as(value)
                        )
                    )
                    .into_ret()
                    .bool()
                });
                if found {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0040_5430,
                        crate::ai::combat_threat_map::remove_at(
                            e,
                            crate::word_as(wading_map),
                            crate::word_as(object)
                        )
                    );
                }
            } else {
                list_remove_position(e, group + 0x30, found_position);
            }
        }
        cursor = next;
    }
}

// Typed from 004e6370
/// Shows, hides or toggles the 3D objects of the water references (no Xbox
/// PDB name). For every reference of every group, restricted to those whose
/// base form has the `0x08000000` flag when `only_flagged` is set, the
/// node's culled flag (`00450f90`) becomes `!show`, or, with `toggle`, the
/// opposite of what it is.
pub fn fn_004e6370(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    show: bool,
    only_flagged: bool,
    toggle: bool,
) {
    let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    for_each_list_item(e, groups, |e, group| {
        let members = group + 0x24;
        for_each_list_item(e, members, |e, reference| {
            if only_flagged {
                let base_form =
                    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                if !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_32c0,
                    crate::cell_refs::components::teswater_test_form_flag_8000000(
                        e,
                        crate::word_as(base_form)
                    )
                )
                .into_ret()
                .bool()
                {
                    return;
                }
            }
            if toggle {
                let node = reference_node(e, reference);
                let culled = typed_call!(
                    crate::forms::FAMILY,
                    0x0045_6610,
                    crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
                )
                .into_ret()
                .bool();
                let node = reference_node(e, reference);
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(node),
                        crate::word_as(!culled)
                    )
                );
            } else {
                let node = reference_node(e, reference);
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(node),
                        crate::word_as(!show)
                    )
                );
            }
        });
    });
}

// Typed from 004e6580
/// Whether the float at `+0xdc` is at least the global `0x011ad834` and the
/// float at `+0xd8` is at most `0.1` (same object as `fn_004e6540`). False
/// when either value is not a number.
pub fn fn_004e6580(e: &mut Engine, this: u32) -> bool {
    let threshold = e.global::<f32>(FLOAT_THRESHOLD_011AD834);
    let value = e.mem.f32(this + 0xdc);
    #[allow(clippy::neg_cmp_op_on_partial_ord)] // false for NaN, as the x87 test is
    let below = !(threshold <= value);
    if below {
        return false;
    }
    let value = e.mem.f32(this + 0xd8);
    let limit = e.global::<f64>(ZERO_POINT_ONE);
    (value as f64) <= limit
}

// Typed from 004e6620
/// Disables the water system (no Xbox PDB name): clears `bWaterEnabled` and
/// the byte at `0x011ad86e`. With `release` set it also clears the texture
/// slots of every water shader property (the wading-water geometry of each
/// group and the references with the water owner type), gives the water
/// height, normal, rain height and depth maps and the wading-water height map
/// back to the texture manager, empties their slots, releases the objects
/// `fn_004e69d0`, `fn_004e6a70` and `fn_004e6a60` return and the water sound,
/// whatever of them exists. `iActiveWaterGroups` becomes 0. Unless
/// `keep_visibility` is set the water references are hidden (`004e6370(0, 0,
/// 0)`). Always returns true.
pub fn fn_004e6620(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    release: bool,
    keep_visibility: bool,
) -> bool {
    e.set_global(WATER_ENABLED, 0u8);
    e.set_global(WATER_REQUEST_FLAG, 0u8);
    if release {
        let groups = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
        for_each_list_item(e, groups, |e, group| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(group);
            let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
            if pointer_in_slot(e, geometry_slot) != 0 {
                let geometry = pointer_in_slot(e, geometry_slot);
                let property = water_shader_property(e, geometry);
                clear_all_texture_slots(e, property);
            }
            let members = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
            for_each_list_item(e, members, |e, reference| {
                if reference == 0 {
                    return;
                }
                let node = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_8030,
                    crate::cell_refs::components::teswater_update_node_first_child(
                        e,
                        crate::word_as(this),
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                if node == 0 {
                    return;
                }
                let owner = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_30b0,
                    crate::magic::alchemy_item::addiction_item(e, crate::word_as(node))
                )
                .into_ret()
                .u32();
                if owner != 0
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner))
                        == WATER_OWNER_TYPE
                {
                    let property = water_shader_property(e, node);
                    clear_all_texture_slots(e, property);
                }
            });
        });
        return_rendered_texture(e, address_of(this, TESWaterSystem::spWaterHeightMapTexture));
        return_rendered_texture(e, address_of(this, TESWaterSystem::spWaterNormalMapTexture));
        return_rendered_texture(e, address_of(this, TESWaterSystem::spRainHeightMapTexture));
        return_rendered_texture(e, DEPTH_MAP);
        for slot in [
            address_of(this, TESWaterSystem::spWaterHeightMapTexture),
            address_of(this, TESWaterSystem::spWaterNormalMapTexture),
            address_of(this, TESWaterSystem::spRainHeightMapTexture),
            address_of(this, TESWaterSystem::spRefractionDepthStencilBuffer),
            DEPTH_MAP,
        ] {
            assign_slot(e, slot, 0);
        }
        return_rendered_texture(e, WADING_WATER_HEIGHT_MAP);
        assign_slot(e, WADING_WATER_HEIGHT_MAP, 0);

        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_69d0,
            crate::cell_refs::fields::teswater_read_water_render_object(e)
        ) != 0
        {
            let object = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_69d0,
                crate::cell_refs::fields::teswater_read_water_render_object(e)
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6a00,
                crate::cell_refs::components::ni_pointer_invoke_offset_2(
                    e,
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            );
            let object = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_69d0,
                crate::cell_refs::fields::teswater_read_water_render_object(e)
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_69e0,
                crate::cell_refs::components::ni_pointer_invoke_offset(
                    e,
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            );
            let object = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_69d0,
                crate::cell_refs::fields::teswater_read_water_render_object(e)
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6a20,
                crate::cell_refs::components::ni_pointer_invoke_offset_3(
                    e,
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            );
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_6a70,
            crate::cell_refs::fields::teswater_read_water_fft_effect(e)
        ) != 0
        {
            let effect = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6a70,
                crate::cell_refs::fields::teswater_read_water_fft_effect(e)
            );
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_1250,
                crate::shader::water_fft::free_texture_memory(e, crate::word_as(effect))
            );
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_6a60,
            crate::cell_refs::fields::teswater_read_water_object(e)
        ) != 0
        {
            let object = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6a60,
                crate::cell_refs::fields::teswater_read_water_object(e)
            );
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words object);
        }
        let sound = address_of(this, TESWaterSystem::WaterSound);
        if typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8d10,
                crate::bs_audio::handle::release(e, crate::word_as(sound))
            );
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_69d0,
            crate::cell_refs::fields::teswater_read_water_render_object(e)
        ) != 0
        {
            let object = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_69d0,
                crate::cell_refs::fields::teswater_read_water_render_object(e)
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6a40,
                crate::cell_refs::components::ni_pointer_invoke_offset_4(
                    e,
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            );
        }
    }
    e.set_global(ACTIVE_WATER_GROUPS, 0u32);
    if !keep_visibility {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_6370,
            crate::cell_refs::water::fn_004e6370(
                e,
                crate::word_as(this),
                crate::word_as(false),
                crate::word_as(false),
                crate::word_as(false)
            )
        );
    }
    true
}

// Typed from 004e6a80
/// `TESWaterSystem::UpdateWaterSounds` (Xbox PDB): keeps the sound of the
/// water near the player. The water cell is the player's
/// (`PlayerCharacter::GetWaterCell` within `uNearWaterRadius`), or the
/// current cell without a player; without water the running sound is
/// stopped. `fraction` (0 to 1) is how much water there is around the
/// player: in an interior it falls from 1 to 0 as the player's distance to
/// the water height grows to `fNearWaterIndoorTolerance`. Outdoors a
/// `uNearWaterPoints` by `uNearWaterPoints` grid of side `2 *
/// uNearWaterRadius` around the player is sampled; the samples whose cell
/// water is higher than the land give the share of the grid that is water
/// and the centre of that water, and the height distance is weighed with
/// `fNearWaterOutdoorTolerance`. The sound sits at the centre of the water
/// moved towards the player by `uNearWaterRadius * (1 - fraction)`, at the
/// height of the water; it is stopped and released when `fraction` is 0 or
/// less, started when it is above 0, and created (from the water type of the
/// player's cell) when there is no sound yet. With
/// `bDisplayWaterSoundPlacement` set, debug markers are added. The flag is
/// cleared at the end.
pub fn tes_water_system_update_water_sounds(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    let tes = e.global::<u32>(TES_POINTER);
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let sound = address_of(this, TESWaterSystem::WaterSound);
    let cell = if player != 0 {
        let radius = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_7600,
            crate::cell_refs::components::teswater_query_setting_near_water_radius(
                e,
                crate::word_as(this.addr())
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0093_bba0,
            crate::ai::player_character::player_character_get_water_cell(
                e,
                crate::word_as(player),
                crate::word_as(radius as f32)
            )
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7070,
            crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
        )
        .into_ret()
        .u32()
    };
    if cell == 0
        || !typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
    {
        if e.global::<u8>(WATER_SOUND_STARTED) != 0
            && typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
            )
            .into_ret()
            .bool()
        {
            e.set_global(WATER_SOUND_STARTED, 0u8);
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(sound))
            );
        }
        e.set_global(DISPLAY_WATER_SOUND_PLACEMENT, 0u8);
        return;
    }

    e.with_stack(0xe8, |e, frame| {
        let frame = frame.addr();
        // The sum (then the position) of the sound: an `NiPoint2`.
        let sum = frame;
        let sample = frame + 0x08;
        let land_height = frame + 0x14;
        let made = frame + 0x18;
        let made_again = frame + 0x24;
        let color = frame + 0x30;
        let scaled = frame + 0x40;
        let player_point = frame + 0x48;
        let marker_point = frame + 0x54;
        let color_b = frame + 0x60;
        let color_c = frame + 0x70;
        let handle = frame + 0x80;
        let buffer_a = frame + 0xa0;
        let buffer_b = frame + 0xc4;

        let water_height = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_71e0,
            crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                e,
                crate::word_as(cell)
            )
        )
        .into_ret()
        .f32();
        copy_words(e, ZERO_POINT2, sum, 2);
        let mut fraction: f32;
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let tolerance = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_7640,
                crate::cell_refs::components::teswater_query_setting_near_water_indoor_tolerance(
                    e,
                    crate::word_as(this.addr())
                )
            )
            .into_ret()
            .f32() as f64;
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(player))
            )
            .addr();
            let player_z = e.mem.f32(position + 8);
            if water_skipped(e) {
                fraction = 0.0;
            } else {
                let difference = (water_height as f64 - player_z as f64) as f32;
                let distance = typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(difference))
                )
                .into_ret()
                .f32();
                if (distance as f64) < tolerance {
                    let difference = (water_height as f64 - player_z as f64) as f32;
                    let distance = typed_call!(
                        crate::pathing::FAMILY,
                        0x0040_8840,
                        crate::pathing::point::abs(e, crate::word_as(difference))
                    )
                    .into_ret()
                    .f32();
                    fraction = ((x87_step(tolerance) - distance as f64) / tolerance).single();
                } else {
                    fraction = 0.0;
                }
            }
        } else {
            let points = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_7620,
                crate::cell_refs::components::teswater_query_setting_near_water_points(
                    e,
                    crate::word_as(this.addr())
                )
            )
            .into_ret()
            .u32() as f32;
            let radius = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_7600,
                crate::cell_refs::components::teswater_query_setting_near_water_radius(
                    e,
                    crate::word_as(this.addr())
                )
            )
            .into_ret()
            .u32() as f32;
            let tolerance = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_7660,
                crate::cell_refs::components::teswater_query_setting_near_water_outdoor_tolerance(
                    e,
                    crate::word_as(this.addr())
                )
            )
            .into_ret()
            .f32() as f64;
            let two: f64 = e.global(TWO);
            let one: f64 = e.global(ONE);
            let minus_one: f64 = e.global(MINUS_ONE_DOUBLE);
            let ten: f64 = e.global(TEN);
            let mut count = 0u32;
            let step = ((x87_step(radius as f64) * two) / (x87_step(points as f64) - one)).single();
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(player))
            )
            .addr();
            let player_z = e.mem.f32(position + 8);
            let mut cached_cell = 0u32;
            let mut i = 0i32;
            while (i as f64) < points as f64 {
                let mut j = 0i32;
                while (j as f64) < points as f64 {
                    let position = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_6aa0,
                        crate::dispatch::refs::position(e, crate::word_as(player))
                    )
                    .addr();
                    copy_words(e, position, sample, 3);
                    e.mem.set_f32(land_height, 0.0);
                    let x = (x87_step(radius as f64) * minus_one
                        + x87_step(i as f64) * step as f64
                        + e.mem.f32(sample) as f64)
                        .single();
                    e.mem.set_f32(sample, x);
                    let y = (x87_step(radius as f64) * minus_one
                        + x87_step(j as f64) * step as f64
                        + e.mem.f32(sample + 4) as f64)
                        .single();
                    e.mem.set_f32(sample + 4, y);

                    let mut inside_cached_cell = false;
                    if cached_cell != 0 {
                        typed_call!(
                            leaf::FAMILY,
                            0x0041_6870,
                            leaf::point3_new(e, made, x, y, 0.0f32)
                        );
                        inside_cached_cell = typed_call!(
                            crate::game_update::FAMILY,
                            0x0055_0200,
                            crate::game_update::frame::cell_holds_point(
                                e,
                                crate::word_as(cached_cell),
                                crate::word_as(made)
                            )
                        )
                        .into_ret()
                        .bool();
                    }
                    if !inside_cached_cell {
                        typed_call!(
                            leaf::FAMILY,
                            0x0041_6870,
                            leaf::point3_new(e, made_again, x, y, 0.0f32)
                        );
                        let world_space = typed_call!(
                            crate::multibound::FAMILY,
                            0x004f_d3e0,
                            crate::multibound::getters::world_space(e, crate::word_as(tes))
                        )
                        .into_ret()
                        .u32();
                        cached_cell = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0058_7550,
                            crate::cell_refs::components::tes_world_space_get_cell_from_world_coord(
                                e,
                                crate::word_as(world_space),
                                crate::word_as(made_again)
                            )
                        )
                        .addr();
                    }
                    let height_here = if cached_cell != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_71e0,
                            crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                                e,
                                crate::word_as(cached_cell)
                            )
                        )
                        .into_ret()
                        .f32()
                    } else {
                        e.global::<f32>(LOWEST_FLOAT)
                    };
                    let on_land = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_72e0,
                        crate::cell_refs::tes::fn_004572e0(
                            e,
                            crate::word_as(tes),
                            crate::word_as(sample),
                            crate::word_as(land_height)
                        )
                    )
                    .into_ret()
                    .bool();
                    let land = e.mem.f32(land_height);
                    let is_water = on_land && land < height_here;
                    if is_water {
                        count += 1;
                        let total = (e.mem.f32(sum) as f64 + x as f64) as f32;
                        e.mem.set_f32(sum, total);
                        let total = (e.mem.f32(sum + 4) as f64 + y as f64) as f32;
                        e.mem.set_f32(sum + 4, total);
                    }
                    if e.global::<u8>(DISPLAY_WATER_SOUND_PLACEMENT) != 0 {
                        let rgba = if is_water {
                            [0.0f32, 1.0, 0.0, 0.0]
                        } else {
                            [0.0f32, 0.0, 1.0, 0.0]
                        };
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_4430,
                            crate::extra_data::records::color_new(
                                e,
                                crate::word_as(color),
                                crate::word_as(rgba[0]),
                                crate::word_as(rgba[1]),
                                crate::word_as(rgba[2]),
                                crate::word_as(rgba[3])
                            )
                        );
                        let size = e.global::<f32>(TEN_FLOAT);
                        let marker = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_29b0,
                            crate::forms::impact_records::make_tri_point(
                                e,
                                crate::word_as(size),
                                crate::word_as(color),
                                crate::word_as(1u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        let water = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_71e0,
                            crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                                e,
                                crate::word_as(cell)
                            )
                        )
                        .into_ret()
                        .f32();
                        let top = typed_call!(
                            crate::draw_f::FAMILY,
                            0x0040_4010,
                            crate::draw_f::helpers::float_max(
                                e,
                                crate::word_as(water),
                                crate::word_as(land)
                            )
                        )
                        .into_ret()
                        .f32();
                        let z = (x87_step(top as f64) + ten).single();
                        let at = typed_call!(
                            leaf::FAMILY,
                            0x0041_6870,
                            leaf::point3_new(e, marker_point, x, y, z)
                        );
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0044_0460,
                            crate::animation::bone::set_translate(
                                e,
                                crate::word_as(marker),
                                crate::word_as(at)
                            )
                        );
                        let seconds = e.global::<f32>(TEN_FLOAT);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_8e20,
                            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                                e,
                                crate::word_as(tes),
                                crate::word_as(marker),
                                crate::word_as(seconds)
                            )
                        );
                    }
                    j += 1;
                }
                i += 1;
            }
            e.inline_helper()
                .call(0x004e_7530, &engine_core::args![sum, count as f32]);
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(player))
            )
            .addr();
            let value = (e.mem.f32(sum) as f64 - e.mem.f32(position) as f64) as f32;
            e.mem.set_f32(sum, value);
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(player))
            )
            .addr();
            let value = (e.mem.f32(sum + 4) as f64 - e.mem.f32(position + 4) as f64) as f32;
            e.mem.set_f32(sum + 4, value);
            fraction = ((x87_step(count as f64) * two) / (x87_step(points as f64) * points as f64))
                .single();
            if water_skipped(e) {
                fraction = 0.0;
            } else {
                let difference = (water_height as f64 - player_z as f64) as f32;
                let distance = typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(difference))
                )
                .into_ret()
                .f32();
                if (distance as f64) < tolerance {
                    let difference = (water_height as f64 - player_z as f64) as f32;
                    let distance = typed_call!(
                        crate::pathing::FAMILY,
                        0x0040_8840,
                        crate::pathing::point::abs(e, crate::word_as(difference))
                    )
                    .into_ret()
                    .f32();
                    let weight = ((x87_step(tolerance) - distance as f64) / tolerance).single();
                    fraction = (weight as f64 * fraction as f64) as f32;
                } else {
                    fraction = 0.0;
                }
            }
        }

        let one: f64 = e.global(ONE);
        if fraction as f64 > one {
            fraction = 1.0;
        }
        e.inline_helper()
            .call(0x004e_7560, &engine_core::args![sum]);
        let remaining = (x87_step(one) - fraction as f64).value();
        let radius = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_7600,
            crate::cell_refs::components::teswater_query_setting_near_water_radius(
                e,
                crate::word_as(this.addr())
            )
        )
        .into_ret()
        .u32();
        let distance = (radius as f64 * remaining) as f32;
        let product = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4f40,
            crate::cell_refs::reference_updates::bgsprimitive_initialize_offset(
                e,
                crate::word_as(sum),
                crate::word_as(scaled),
                crate::word_as(distance)
            )
        )
        .addr();
        copy_words(e, product, sum, 2);
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(player))
        )
        .addr();
        let value = (e.mem.f32(sum) as f64 + e.mem.f32(position) as f64) as f32;
        e.mem.set_f32(sum, value);
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(player))
        )
        .addr();
        let value = (e.mem.f32(sum + 4) as f64 + e.mem.f32(position + 4) as f64) as f32;
        e.mem.set_f32(sum + 4, value);

        let zero: f64 = e.global(ZERO);
        if typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
        )
        .into_ret()
        .bool()
        {
            if e.global::<u8>(DISPLAY_WATER_SOUND_PLACEMENT) != 0 {
                let location = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
                copy_words(e, location, player_point, 3);
                let ten: f64 = e.global(TEN);
                let raised = (x87_step(e.mem.f32(player_point + 8) as f64) + ten).single();
                e.mem.set_f32(player_point + 8, raised);
                let (x, y) = (e.mem.f32(sum), e.mem.f32(sum + 4));
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, marker_point, x, y, raised)
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32)
                    )
                );
                let size = e.global::<f32>(TEN_FLOAT);
                let marker = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_29b0,
                    crate::forms::impact_records::make_tri_point(
                        e,
                        crate::word_as(size),
                        crate::word_as(color),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(marker),
                        crate::word_as(marker_point)
                    )
                );
                let seconds = e.global::<f32>(TEN_FLOAT);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8e20,
                    crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                        e,
                        crate::word_as(tes),
                        crate::word_as(marker),
                        crate::word_as(seconds)
                    )
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color_b),
                        crate::word_as(1.0f32),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32)
                    )
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color_c),
                        crate::word_as(1.0f32),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32)
                    )
                );
                let line = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_3890,
                    crate::forms::impact_records::build_segment(
                        e,
                        crate::word_as(player_point),
                        crate::word_as(color_c),
                        crate::word_as(marker_point),
                        crate::word_as(color_b),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32();
                let seconds = e.global::<f32>(TEN_FLOAT);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8e20,
                    crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                        e,
                        crate::word_as(tes),
                        crate::word_as(line),
                        crate::word_as(seconds)
                    )
                );
            }
            let height = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_71e0,
                crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                    e,
                    crate::word_as(cell)
                )
            )
            .into_ret()
            .f32();
            let (x, y) = (e.mem.f32(sum), e.mem.f32(sum + 4));
            e.call(SOUND_HANDLE_SET_POSITION, &args![sound, x, y, height]);
            if typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8930,
                crate::bs_audio::handle::is_playing(e, crate::word_as(sound))
            )
            .into_ret()
            .bool()
                && fraction as f64 <= zero
            {
                e.set_global(WATER_SOUND_STARTED, 0u8);
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_88f0,
                    crate::bs_audio::handle::stop(e, crate::word_as(sound))
                );
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d10,
                    crate::bs_audio::handle::release(e, crate::word_as(sound))
                );
            } else if !typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8930,
                crate::bs_audio::handle::is_playing(e, crate::word_as(sound))
            )
            .into_ret()
            .bool()
                && fraction as f64 > zero
            {
                e.set_global(WATER_SOUND_STARTED, 1u8);
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(1u32))
                );
            }
        } else if fraction as f64 > zero && player != 0 {
            let player_cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            if player_cell != 0 {
                let water_type = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_7770,
                    crate::cell_refs::components::tes_object_cell_get_water_type(
                        e,
                        crate::word_as(player_cell)
                    )
                )
                .addr();
                if water_type != 0
                    && typed_call!(
                        crate::magic::FAMILY,
                        0x0040_7840,
                        crate::magic::effect_setting::enchant_effect(e, crate::word_as(water_type))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    let water_sound = |e: &mut Engine| {
                        let cell = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x008d_6f30,
                            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                        )
                        .into_ret()
                        .u32();
                        let water_type = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_7770,
                            crate::cell_refs::components::tes_object_cell_get_water_type(
                                e,
                                crate::word_as(cell)
                            )
                        )
                        .addr();
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_7840,
                            crate::magic::effect_setting::enchant_effect(
                                e,
                                crate::word_as(water_type)
                            )
                        )
                        .into_ret()
                        .u32()
                    };
                    let water_sound_a = water_sound(e);
                    let copy = e
                        .inline_helper()
                        .call(0x004e_75d0, &engine_core::args![water_sound_a, buffer_a])
                        .u32();
                    let first_word = e.mem.u32(copy + 4);
                    let audio_flags = typed_call!(
                        crate::forms::FAMILY,
                        0x005e_39b0,
                        crate::forms::run_005e::map_sound_flags(e, crate::word_as(first_word))
                    )
                    .into_ret()
                    .u32();
                    let copy = e
                        .inline_helper()
                        .call(0x004e_75d0, &engine_core::args![water_sound_a, buffer_b])
                        .u32();
                    let second_word = e.mem.u32(copy + 4);
                    let mask = if second_word & 0x40 != 0 {
                        0x07ff_ffff
                    } else {
                        0
                    };
                    let numeric_id = (mask + 2) | audio_flags;
                    let water_sound_b = water_sound(e);
                    let sound_number =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, water_sound_b));
                    let audio = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_3a70,
                        crate::game_update::readers::audio(e)
                    );
                    let created = e
                        .call(
                            AUDIO_GET_SOUND_HANDLE,
                            &args![audio, handle, sound_number, numeric_id],
                        )
                        .u32();
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8900,
                        crate::extra_data::access::sound_handle_copy(
                            e,
                            crate::word_as(sound),
                            crate::word_as(created)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                    );
                }
            }
        }
    });
    e.set_global(DISPLAY_WATER_SOUND_PLACEMENT, 0u8);
}

// Typed from 004e7770
/// `TESWaterSystem::CreateQuadData` (Xbox PDB): builds the `NiTriShapeData`
/// of a quad in the XY plane centred on the origin, `size_x` by `size_y`
/// (four vertices, the triangles 0-1-2 and 0-2-3). With `normals` the four
/// normals are `(0, 0, 1)`; with `colors` the four vertex colours are white
/// with the alpha of `fAlpha:Water` (clamped to 0..1 in the setting). The
/// texture coordinates run from 0 to `texture_scale` (1 when it is 1). Returns
/// null (after freeing what was allocated) when an allocation or the data
/// construction fails. The arrays are allocated in the memory scope of
/// `TESWater.cpp` line `0xbac`.
///
/// `this` and the word after the sizes are not read.
#[allow(clippy::too_many_arguments)]
pub fn tes_water_system_create_quad_data(
    e: &mut Engine,
    _unused_0: u32,
    size_x: f32,
    size_y: f32,
    _unused_3: u32,
    texture_scale: u32,
    normals: bool,
    colors: bool,
) -> u32 {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TESWATER_SOURCE_PATH),
                crate::word_as(0xbacu32)
            )
        );
        let data = quad_data_in_scope(e, size_x, size_y, texture_scale, normals, colors);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
        data
    })
}

/// Allocates `count` elements of `element_size` bytes (`size` bytes in all)
/// and runs `_vector_constructor_iterator_` with `constructor` on them;
/// null when the allocation fails.
fn new_constructed_array(
    e: &mut Engine,
    size: u32,
    element_size: u32,
    count: u32,
    constructor: u32,
) -> u32 {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if memory != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(memory),
                crate::word_as(element_size),
                crate::word_as(count),
                crate::word_as(constructor)
            )
        );
    }
    memory
}

/// The body of `CreateQuadData` between the creation and the destruction of
/// the memory scope.
fn quad_data_in_scope(
    e: &mut Engine,
    size_x: f32,
    size_y: f32,
    texture_scale: u32,
    normals: bool,
    colors: bool,
) -> u32 {
    let vertices = new_constructed_array(e, 0x30, 0x0c, 4, ADDRESS_OF_THIS);
    if vertices == 0 {
        return 0;
    }
    let two: f64 = e.global(TWO);
    let half_x = (size_x as f64 / two) as f32;
    let half_y = (size_y as f64 / two) as f32;
    let minus_half_x = (-(size_x as f64) / two) as f32;
    let minus_half_y = (-(size_y as f64) / two) as f32;
    e.with_stack(0x0c, |e, corner| {
        for (index, (x, y)) in [
            (half_x, half_y),
            (minus_half_x, half_y),
            (minus_half_x, minus_half_y),
            (half_x, minus_half_y),
        ]
        .into_iter()
        .enumerate()
        {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, corner, x, y, 0.0f32)
            );
            copy_words(e, made, vertices + 0x0c * index as u32, 3);
        }
    });
    if e.global::<u32>(QUAD_STATICS_BUILT) & 1 == 0 {
        let built = e.global::<u32>(QUAD_STATICS_BUILT);
        e.set_global(QUAD_STATICS_BUILT, built | 1);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, QUAD_NORMAL, 0.0f32, 0.0f32, 1.0f32)
        );
    }
    let uvs = new_constructed_array(e, 0x20, 0x08, 4, ADDRESS_OF_THIS);
    if uvs == 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(vertices))
        );
        return 0;
    }
    let triangles = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(0x0cu32))
    )
    .addr();
    if triangles == 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(vertices))
        );
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(uvs))
        );
        return 0;
    }
    for (index, value) in [0u16, 1, 2, 0, 2, 3].into_iter().enumerate() {
        e.mem.set_u16(triangles + 2 * index as u32, value);
    }

    let mut normal_array = 0;
    if normals {
        normal_array = new_constructed_array(e, 0x30, 0x0c, 4, ADDRESS_OF_THIS);
        if normal_array != 0 {
            for index in 0..4 {
                copy_words(e, QUAD_NORMAL, normal_array + 0x0c * index, 3);
            }
        }
    }

    let mut color_array = 0;
    if colors {
        color_array = new_constructed_array(e, 0x40, 0x10, 4, NI_COLOR_DEFAULT_CONSTRUCT);
        if color_array != 0 {
            if e.global::<u32>(QUAD_STATICS_BUILT) & 2 == 0 {
                let built = e.global::<u32>(QUAD_STATICS_BUILT);
                e.set_global(QUAD_STATICS_BUILT, built | 2);
                typed_call!(
                    crate::lockfree::FAMILY,
                    0x0044_f440,
                    crate::lockfree::library::construct_float_ini_setting(
                        e,
                        crate::word_as(SETTING_WATER_ALPHA),
                        crate::word_as(ALPHA_SETTING_NAME),
                        crate::word_as(1.0f32)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_658f,
                    crate::crt::runtime::atexit(e, crate::word_as(WATER_ALPHA_SETTING_DESTRUCT))
                );
            }
            if setting_float(e, SETTING_WATER_ALPHA) as f64 > e.global::<f64>(ONE) {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_d780,
                    crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                        e,
                        crate::word_as(SETTING_WATER_ALPHA),
                        crate::word_as(1.0f32)
                    )
                );
            } else if (setting_float(e, SETTING_WATER_ALPHA) as f64) < e.global::<f64>(ZERO) {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_d780,
                    crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                        e,
                        crate::word_as(SETTING_WATER_ALPHA),
                        crate::word_as(0.0f32)
                    )
                );
            }
            e.with_stack(0x10, |e, color| {
                for index in 0..4 {
                    let alpha = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_0410,
                        crate::cell_refs::methods::tes_query_setting_value_address_float(
                            e,
                            crate::word_as(SETTING_WATER_ALPHA)
                        )
                    )
                    .into_ret()
                    .f32();
                    let made = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_4430,
                        crate::extra_data::records::color_new(
                            e,
                            crate::word_as(color),
                            crate::word_as(1.0f32),
                            crate::word_as(1.0f32),
                            crate::word_as(1.0f32),
                            crate::word_as(alpha)
                        )
                    )
                    .into_ret()
                    .u32();
                    copy_words(e, made, color_array + 0x10 * index, 4);
                }
            });
        }
    }

    let scale = if texture_scale == 1 {
        1.0f32
    } else {
        texture_scale as f32
    };
    e.with_stack(0x08, |e, point| {
        for (index, (x, y)) in [(scale, 0.0f32), (0.0, 0.0), (0.0, scale), (scale, scale)]
            .into_iter()
            .enumerate()
        {
            let made = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(point),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            )
            .addr();
            copy_words(e, made, uvs + 8 * index as u32, 2);
        }
    });

    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x58u32))
    )
    .into_ret()
    .u32();
    let data = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_b630,
            crate::nimain::tri_shape_data::construct_with_arrays(
                e,
                crate::word_as(memory),
                crate::word_as(4u32),
                crate::word_as(vertices),
                crate::word_as(normal_array),
                crate::word_as(color_array),
                crate::word_as(uvs),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(2u32),
                crate::word_as(triangles)
            )
        )
        .addr()
    };
    if data == 0 {
        for array in [vertices, normal_array, uvs, triangles, color_array] {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(array))
            );
        }
    }
    data
}

// ---------------------------------------------------------------------------
// Helpers of the functions from `004e8000` on (third session).

/// Whether `test` is true for an item of an `NiTPointerList`: the same walk
/// as `for_each_list_item` (the next position first, then the item), but it
/// stops at the first item `test` accepts.
fn any_list_item(
    e: &mut Engine,
    list: u32,
    mut test: impl FnMut(&mut Engine, u32) -> bool,
) -> bool {
    let mut position = pointer_in_slot(e, list);
    while position != 0 {
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let item = e.mem.u32(slot);
        if test(e, item) {
            return true;
        }
        position = next;
    }
    false
}

/// `004b3ab0` applied to the displacement offsets: maps `value` from the
/// range `-512..512` onto `-0.5..0.5` (the four floats are read from the exe
/// in the order the game pushes them).
fn map_displacement(e: &mut Engine, value: f32) -> f32 {
    let low = e.global::<f32>(MAP_LOW);
    let high = e.global::<f32>(MAP_HIGH);
    let source_low = e.global::<f32>(MAP_SOURCE_LOW);
    let source_high = e.global::<f32>(MAP_SOURCE_HIGH);
    typed_call!(
        crate::scene::FAMILY,
        0x004b_3ab0,
        crate::scene::maths::lerp(
            e,
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(source_low),
            crate::word_as(source_high),
            crate::word_as(value)
        )
    )
    .into_ret()
    .f32()
}

/// `value / 2.0` computed in extended precision and stored as a `float`.
fn half_of(e: &mut Engine, value: f32) -> f32 {
    let two = e.global::<f64>(TWO);
    (value as f64 / two) as f32
}

/// `a - b` computed in extended precision and stored as a `float`.
fn float_difference(a: f32, b: f32) -> f32 {
    (a as f64 - b as f64) as f32
}

/// Allocates (`NiAlloc`) and constructs an `NiCamera` and stores it in the
/// `NiPointer` slot (null when the allocation fails).
fn assign_new_camera(e: &mut Engine, slot: u32) {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x114u32))
    )
    .into_ret()
    .u32();
    let camera = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(memory))
        )
        .addr()
    };
    assign_slot(e, slot, camera);
}

/// The same for a `BSShaderAccumulator` (0x280 bytes).
fn assign_new_accumulator(e: &mut Engine, slot: u32) {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x280u32))
    )
    .into_ret()
    .u32();
    let accumulator = if memory == 0 {
        0
    } else {
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_60d0,
            crate::shader::accumulator_passes::construct(
                e,
                crate::word_as(memory),
                crate::word_as(99u32),
                crate::word_as(1u32),
                crate::word_as(0x2f7u32)
            )
        )
        .addr()
    };
    assign_slot(e, slot, accumulator);
}

/// What every reflection setup does to its accumulator once the camera is
/// in place: the render-table word 0 into +0x194, `fn_004ea860(1)`, the
/// camera into the accumulator's virtual at +0x8c, and `bAccumulate`.
fn prepare_accumulator(e: &mut Engine, sorter_slot: u32, camera_slot: u32) {
    let table_entry = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let accumulator = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1020,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
            e,
            crate::word_as(accumulator),
            crate::word_as(table_entry)
        )
    );
    let accumulator = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a860,
        crate::cell_refs::fields::teswater_write_u8_at_164(
            e,
            crate::word_as(accumulator),
            crate::word_as(1u8)
        )
    );
    let accumulator = pointer_in_slot(e, sorter_slot);
    let camera = pointer_in_slot(e, camera_slot);
    e.vcall(accumulator, ACCUMULATOR_SET_CAMERA_VIRTUAL, &args![camera]);
    let accumulator = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c4a0,
        crate::forms::lifecycle::set_flag(e, crate::word_as(accumulator), crate::word_as(1u32))
    );
}

/// The silhouette colour of an accumulator: +0x19c is set to 0xf, and the
/// colour is the sky's three floats times the three floats `fn_004ea980`
/// leads to, with alpha 1.0.
fn set_silhouette_color(e: &mut Engine, sorter_slot: u32) {
    let accumulator = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1040,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(
            e,
            crate::word_as(accumulator),
            crate::word_as(0xfu32)
        )
    );
    let tes = e.global::<u32>(TES_POINTER);
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
    let sky_color = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a950,
        crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    let color: Vec<f32> = (0..3).map(|i| e.mem.f32(sky_color + 4 * i)).collect();
    let table_entry = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let holder = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a980,
        crate::cell_refs::operations::ni_pointer_get_offset(e, crate::word_as(table_entry))
    )
    .into_ret()
    .u32();
    let factor_address = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    let factor: Vec<f32> = (0..3).map(|i| e.mem.f32(factor_address + 4 * i)).collect();
    e.with_stack(0x10, |e, value| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(value),
                crate::word_as(color[0] * factor[0]),
                crate::word_as(color[1] * factor[1]),
                crate::word_as(color[2] * factor[2]),
                crate::word_as(1.0f32)
            )
        );
        let accumulator = pointer_in_slot(e, sorter_slot);
        e.inline_helper()
            .call(0x004e_a880, &engine_core::args![accumulator, value.addr()]);
    });
}

/// Hands the accumulator's work to the multithreaded renderer: the
/// `AddAccumTask` and `SetThreadStage` calls that end every reflection
/// setup.
fn add_accumulator_task(
    e: &mut Engine,
    camera_slot: u32,
    static_objects: u32,
    dynamic_objects: u32,
    sorter_slot: u32,
    stage: i32,
) {
    let accumulator = pointer_in_slot(e, sorter_slot);
    let camera = pointer_in_slot(e, camera_slot);
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3390,
        crate::shader::tasks::add_accum_task(
            e,
            crate::word_as(renderer),
            crate::word_as(camera),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(static_objects),
            crate::word_as(dynamic_objects),
            crate::word_as(accumulator),
            crate::word_as(4u32),
            crate::word_as(stage),
            crate::word_as(0u32)
        )
    );
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_30f0,
        crate::shader::tasks::set_thread_stage(
            e,
            crate::word_as(renderer),
            crate::word_as(0u32),
            crate::word_as(stage)
        )
    );
}

/// Builds the reflection plane the world and sky setups use: normal `(0, 0,
/// 1)` through `(0, 0, h)` with `h` the world space's water height, into
/// `plane` (0x10 bytes) with `normal` and `point` (0xc bytes each) as
/// scratch.
fn build_world_water_plane(e: &mut Engine, plane: u32, normal: u32, point: u32) {
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, normal, 0.0f32, 0.0f32, 1.0f32)
    );
    let tes = e.global::<u32>(TES_POINTER);
    let world_space = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    let height = typed_call!(
        crate::game_update::FAMILY,
        0x0045_cd80,
        crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(world_space))
    )
    .into_ret()
    .f32();
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, point, 0.0f32, 0.0f32, height)
    );
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9990,
        crate::culling::update::plane_through(
            e,
            crate::word_as(plane),
            crate::word_as(normal),
            crate::word_as(point)
        )
    );
}

/// `TES::GetWorldSpace` on the `TES` global.
fn current_world_space(e: &mut Engine) -> u32 {
    let tes = e.global::<u32>(TES_POINTER);
    typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32()
}

// Typed from 004e8160
/// Creates the wading-water geometry of `group` (no Xbox PDB name): a square
/// quad of side `size` (`fn_004e7730` with texture scale 1, normals and
/// colours) in an `NiTriShape` at the player's position, hung on the water
/// root node, with a new `WaterShaderProperty` (displacement on, blend radius
/// and blend-normals amount 1.0, the group's stencil mask, the group's noise
/// map and the shared depth and wading height maps). When the group's first
/// water reference has a water shader property, that property is handed the
/// new one (`00b6ab20`). Resets `fTimeSinceLastRipplePlaced` and returns the
/// shape.
///
/// The word after `group` (the callers pass the water root) is not read.
pub fn fn_004e8160(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    _unused_2: u32,
    size: f32,
) -> u32 {
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_7730,
        crate::cell_refs::operations::teswater_query_4(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(0x200u32),
            crate::word_as(1u32),
            crate::word_as(true),
            crate::word_as(true)
        )
    )
    .into_ret()
    .u32();
    let shape = e
        .inline_helper()
        .call(0x004e_7680, &args![this.addr(), data])
        .u32();
    e.with_stack(0x0c, |e, origin| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, origin, 0.0f32, 0.0f32, 0.0f32)
        );
        let player = e.global::<u32>(PLAYER_CHARACTER);
        if player == 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(shape),
                    crate::word_as(origin)
                )
            );
        } else {
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(player))
            )
            .addr();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(shape),
                    crate::word_as(position)
                )
            );
        }
    });
    let root = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_7ff0,
        crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
    );
    e.vcall(root, NODE_ATTACH_CHILD, &args![shape, 1u32]);
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x150u32))
    )
    .into_ret()
    .u32();
    let property: Ptr<WaterShaderProperty> = if memory == 0 {
        Ptr::new(0)
    } else {
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_abb0,
            crate::shader::water_init::construct(e, crate::word_as(memory))
        )
        .into_ret()
        .ptr()
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(shape),
            crate::word_as(property)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_7e30,
        crate::shader::manager::prepare_object(
            e,
            crate::word_as(shape),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.set(property, WaterShaderProperty::fBlendNormalsAmount, 1.0);

    let first_slot = typed_call!(
        crate::interface::FAMILY,
        0x0073_ac90,
        crate::interface::interface_ranges::fn_0073ac90(
            e,
            crate::word_as(group.at(PlaceableWaterGroup::PlaceableWaterList))
        )
    )
    .into_ret()
    .u32();
    let first_reference = e.mem.u32(first_slot);
    if first_reference != 0 {
        let geometry = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_8030,
            crate::cell_refs::components::teswater_update_node_first_child(
                e,
                crate::word_as(this),
                crate::word_as(first_reference)
            )
        )
        .into_ret()
        .u32();
        if geometry != 0 {
            let owner = typed_call!(
                crate::magic::FAMILY,
                0x0040_30b0,
                crate::magic::alchemy_item::addiction_item(e, crate::word_as(geometry))
            )
            .into_ret()
            .u32();
            if owner != 0
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner))
                    == WATER_OWNER_TYPE
            {
                let other = water_shader_property(e, geometry);
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_ab20,
                    crate::shader::water_property::clone_property(
                        e,
                        crate::word_as(other),
                        crate::word_as(property)
                    )
                );
            }
        }
    }

    assign_group_reflection_map(e, property, group);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(address_of(property, WaterShaderProperty::spDepthMap)),
            crate::word_as(DEPTH_MAP)
        )
    );
    let water_type = e.get(group, PlaceableWaterGroup::pWaterType);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(address_of(property, WaterShaderProperty::spNoiseNormalMap)),
            crate::word_as(address_of(
                water_type.cast::<TESWaterForm>(),
                TESWaterForm::spNoiseNormalMap
            ))
        )
    );
    let height_map = pointer_in_slot(e, WADING_WATER_HEIGHT_MAP);
    let texture = typed_call!(
        crate::scene::FAMILY,
        0x004b_c320,
        crate::scene::helpers::rendered_texture(
            e,
            crate::word_as(height_map),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    assign_slot(
        e,
        address_of(property, WaterShaderProperty::spDisplacementNormalMap),
        texture,
    );
    e.set(property, WaterShaderProperty::bDisplacement, true);
    e.set(property, WaterShaderProperty::fBlendRadius, 1.0);
    let stencil_mask = e.get(group, PlaceableWaterGroup::iStencilBitMask);
    e.set(property, WaterShaderProperty::iStencilMask, stencil_mask);
    e.set(this, TESWaterSystem::fTimeSinceLastRipplePlaced, 0.0);
    shape
}

// Typed from 004e83e0
/// Whether the player, or an actor in the group's `ActorsInWaterList` that
/// the actor virtual at +0x22c (called with 0) does not skip, is within
/// `fWadingWaterQuadSize` of the player on the ground plane (the heights are
/// zeroed before the distance is taken). The word before `group` (`this`) is
/// not read.
pub fn fn_004e83e0(e: &mut Engine, _unused_0: u32, group: Ptr<PlaceableWaterGroup>) -> bool {
    let actors = group.at(PlaceableWaterGroup::ActorsInWaterList).addr();
    any_list_item(e, actors, |e, actor| {
        let player = e.global::<u32>(PLAYER_CHARACTER);
        if player == actor {
            return true;
        }
        if e.vcall(actor, ACTOR_SKIP_VIRTUAL, &args![0u32]).bool() {
            return false;
        }
        e.with_stack(0x24, |e, frame| {
            let frame = frame.addr();
            let player_point = frame;
            let actor_point = frame + 0x0c;
            let difference = frame + 0x18;
            let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
            copy_words(e, position, player_point, 3);
            let position = e.vcall(actor, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
            copy_words(e, position, actor_point, 3);
            e.mem.set_f32(player_point + 8, 0.0);
            e.mem.set_f32(actor_point + 8, 0.0);
            let result = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(player_point),
                    crate::word_as(difference),
                    crate::word_as(actor_point)
                )
            )
            .addr();
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(result))
            )
            .into_ret()
            .f32();
            let limit = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
            distance <= limit
        })
    })
}

// Typed from 004e8510
/// `TESWaterSystem::AddRipple` (Xbox PDB): a ripple at `(x, y)` on the water
/// plane at `height`. Does nothing unless `bUseBulletWaterDisplacements` and
/// `bUseWaterDisplacements` are on and the point is within
/// `fWadingWaterQuadSize` of the player. Every group within
/// `fWaterGroupHeightRange` of `height` that has no wading geometry yet gets
/// one (creating the wading height map first when there is none), at the
/// player's position and the group's height. The offset from the player is
/// mapped to `-0.5..0.5` and, shifted by `size / 2` in both directions, put
/// into the two displacement arrays.
pub fn tes_water_system_add_ripple(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    x: f32,
    y: f32,
    height: f32,
    size: f32,
) {
    if !setting_flag(e, SETTING_USE_BULLET_WATER_DISPLACEMENTS) {
        return;
    }
    if !setting_flag(e, SETTING_USE_WATER_DISPLACEMENTS) {
        return;
    }
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        let player_point = frame;
        let ripple_point = frame + 0x08;
        let difference = frame + 0x10;
        let first_offset = frame + 0x18;
        let second_offset = frame + 0x20;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, player_point));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ripple_point));
        let player = e.global::<u32>(PLAYER_CHARACTER);
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let word = e.mem.u32(position);
        e.mem.set_u32(player_point, word);
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let word = e.mem.u32(position + 4);
        e.mem.set_u32(player_point + 4, word);
        e.mem.set_f32(ripple_point, x);
        e.mem.set_f32(ripple_point + 4, y);
        let separation = e
            .inline_helper()
            .call(
                0x004e_8880,
                &engine_core::args![player_point, difference, ripple_point],
            )
            .u32();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(separation))
        )
        .into_ret()
        .f32();
        let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
        // Not within the quad size (an unordered distance counts as outside).
        if !matches!(
            distance.partial_cmp(&quad_size),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ) {
            return;
        }

        let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            let range = setting_float(e, SETTING_WATER_GROUP_HEIGHT_RANGE);
            let plane = group.at(PlaceableWaterGroup::ReflectWaterPlane).addr();
            let constant = plane_constant(e, plane);
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x0049_e390,
                crate::dispatch::math::floats_close(
                    e,
                    crate::word_as(constant),
                    crate::word_as(height),
                    crate::word_as(range)
                )
            )
            .into_ret()
            .bool()
            {
                return;
            }
            let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
            if pointer_in_slot(e, geometry_slot) != 0 {
                return;
            }
            if pointer_in_slot(e, WADING_WATER_HEIGHT_MAP) == 0 {
                let texture = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_d290,
                    crate::cell_refs::reference_queries::tes_water_system_initialize_grey_texture(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .u32();
                assign_slot(e, WADING_WATER_HEIGHT_MAP, texture);
                e.set_global(WADING_MAP_CREATED_FLAG, 1u8);
            }
            let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
            let root = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_7ff0,
                crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
            );
            let geometry = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_8160,
                crate::cell_refs::water::fn_004e8160(
                    e,
                    crate::word_as(this),
                    crate::word_as(group),
                    crate::word_as(root),
                    crate::word_as(quad_size)
                )
            )
            .into_ret()
            .u32();
            assign_slot(e, geometry_slot, geometry);
            e.with_stack(0x0c, |e, spot| {
                let spot = spot.addr();
                let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
                copy_words(e, position, spot, 3);
                let constant = plane_constant(e, plane);
                e.mem.set_f32(spot + 8, constant);
                let node = pointer_in_slot(e, geometry_slot);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(node),
                        crate::word_as(spot)
                    )
                );
            });
            e.with_stack(0x10, |e, update_data| {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(update_data),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                let node = pointer_in_slot(e, geometry_slot);
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(
                        e,
                        crate::word_as(node),
                        crate::word_as(update_data)
                    )
                );
            });
        });

        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let player_x = e.mem.f32(position);
        e.mem.set_f32(ripple_point, float_difference(x, player_x));
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let player_y = e.mem.f32(position + 4);
        e.mem
            .set_f32(ripple_point + 4, float_difference(y, player_y));
        let mapped = e.mem.f32(ripple_point);
        let mapped = map_displacement(e, mapped);
        e.mem.set_f32(ripple_point, mapped);
        let mapped = e.mem.f32(ripple_point + 4);
        let mapped = map_displacement(e, mapped);
        e.mem.set_f32(ripple_point + 4, mapped);

        let half = half_of(e, size);
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(first_offset),
                crate::word_as(half),
                crate::word_as(half)
            )
        )
        .addr();
        e.inline_helper()
            .call(0x004e_88d0, &engine_core::args![ripple_point, offset]);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b840,
            crate::pathing::path_arrays::append_8(
                e,
                crate::word_as(DISPLACEMENT_POINTS_A),
                crate::word_as(ripple_point)
            )
        );
        let half = half_of(e, size);
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(second_offset),
                crate::word_as(half),
                crate::word_as(half)
            )
        )
        .addr();
        e.inline_helper()
            .call(0x004e_8910, &engine_core::args![ripple_point, offset]);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_b840,
            crate::pathing::path_arrays::append_8(
                e,
                crate::word_as(DISPLACEMENT_POINTS_B),
                crate::word_as(ripple_point)
            )
        );
    });
}

// Typed from 004e8950
/// Whether `bUseWaterDisplacements` is on and some group passes
/// `fn_004e83e0` (no Xbox PDB name).
pub fn fn_004e8950(e: &mut Engine, this: Ptr<TESWaterSystem>) -> bool {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_89e0,
        crate::cell_refs::methods::teswater_query_setting_value(e)
    ) == 0
    {
        return false;
    }
    let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    any_list_item(e, group_list, |e, group| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_83e0,
            crate::cell_refs::water::fn_004e83e0(
                e,
                crate::word_as(this.addr()),
                crate::word_as(Ptr::<()>::new(group))
            )
        )
        .into_ret()
        .bool()
    })
}

// Typed from 004e8a00
/// The wading-water update (no Xbox PDB name; the exception-unwinding frame
/// is not translated): unless the current interior cell has no water, every
/// rendered group whose actor list is not empty and which passes
/// `fn_004e83e0` handles its actors. An actor that is not in the water
/// (`00885520` on its location, its parent cell and 1.0) and passes `004938e0`
/// gets a `WadingWaterData` in the `WadingWaterMap` (created, with the
/// group's wading geometry, when it has none) holding its position and the
/// displacement offsets from the player, mapped to `-0.5..0.5`; any other
/// actor loses its entry.
pub fn fn_004e8a00(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    let tes = e.global::<u32>(TES_POINTER);
    let interior_cell = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    if interior_cell != 0
        && !typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(interior_cell))
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    for_each_list_item(e, group_list, |e, item| {
        let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
        if !e.get(group, PlaceableWaterGroup::bRenderGroup) {
            return;
        }
        let actors = group.at(PlaceableWaterGroup::ActorsInWaterList).addr();
        if typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(actors))
        )
        .into_ret()
        .bool()
        {
            return;
        }
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_83e0,
            crate::cell_refs::water::fn_004e83e0(
                e,
                crate::word_as(this.addr()),
                crate::word_as(group)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        for_each_list_item(e, actors, |e, actor| {
            update_wading_actor(e, this, group, actor);
        });
    });
}

/// One actor of `fn_004e8a00`.
fn update_wading_actor(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    actor: u32,
) {
    let map = address_of(this, TESWaterSystem::WadingWaterMap);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let location = e.vcall(actor, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
    let in_water = typed_call!(
        crate::ai::FAMILY,
        0x0088_5520,
        crate::ai::actor_steps::is_under_water(
            e,
            crate::word_as(actor),
            crate::word_as(location),
            crate::word_as(cell),
            crate::word_as(1.0f32)
        )
    )
    .into_ret()
    .bool();
    if in_water
        || !typed_call!(
            crate::game_update::FAMILY,
            0x0049_38e0,
            crate::game_update::readers::is_moving(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        e.with_stack(4, |e, out| {
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(map),
                    crate::word_as(actor),
                    crate::word_as(out)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(map),
                        crate::word_as(actor)
                    )
                );
            }
        });
        return;
    }

    let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
    if pointer_in_slot(e, geometry_slot) == 0 {
        let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
        let root = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_7ff0,
            crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
        );
        let geometry = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_8160,
            crate::cell_refs::water::fn_004e8160(
                e,
                crate::word_as(this),
                crate::word_as(group),
                crate::word_as(root),
                crate::word_as(quad_size)
            )
        )
        .into_ret()
        .u32();
        assign_slot(e, geometry_slot, geometry);
    }
    let plane = group.at(PlaceableWaterGroup::ReflectWaterPlane).addr();
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        let player_position = frame;
        let actor_position = frame + 0x0c;
        let item_slot = frame + 0x18;
        let first_offset = frame + 0x1c;
        let second_offset = frame + 0x24;
        let player = e.global::<u32>(PLAYER_CHARACTER);
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        copy_words(e, position, player_position, 3);
        let position = e.vcall(actor, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        copy_words(e, position, actor_position, 3);
        let constant = plane_constant(e, plane);
        e.mem.set_f32(actor_position + 8, constant);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(actor),
                crate::word_as(item_slot)
            )
        )
        .into_ret()
        .bool();
        let mut item = e.mem.u32(item_slot);
        if !found {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x1cu32))
            )
            .into_ret()
            .u32();
            item = if memory == 0 {
                0
            } else {
                e.inline_helper()
                    .call(0x004e_8e40, &engine_core::args![Ptr::<()>::new(memory)])
                    .u32()
            };
            copy_words(e, actor_position, item + 0x10, 3);
            typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(actor),
                    crate::word_as(item)
                )
            );
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first_offset));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second_offset));
        let data: Ptr<WadingWaterData> = Ptr::new(item);
        let player_x = e.mem.f32(player_position);
        let player_y = e.mem.f32(player_position + 4);
        let first_x = float_difference(e.mem.f32(actor_position), player_x);
        let first_y = float_difference(e.mem.f32(actor_position + 4), player_y);
        let last_x = e.get(data, WadingWaterData::fLastPositionX);
        let last_y = e.get(data, WadingWaterData::fLastPositionY);
        let second_x = float_difference(last_x, player_x);
        let second_y = float_difference(last_y, player_y);
        copy_words(e, actor_position, item + 0x10, 3);
        let mapped = map_displacement(e, first_x);
        e.set(data, WadingWaterData::fDisplaceOffsetX, mapped);
        let mapped = map_displacement(e, first_y);
        e.set(data, WadingWaterData::fDisplaceOffsetY, mapped);
        let mapped = map_displacement(e, second_x);
        e.set(data, WadingWaterData::fLastDisplaceOffsetX, mapped);
        let mapped = map_displacement(e, second_y);
        e.set(data, WadingWaterData::fLastDisplaceOffsetY, mapped);
    });
}

// Typed from 004e8ec0
/// `TESWaterSystem::UpdateWaterDisplacementSimulation` (Xbox PDB). While
/// `fTimeSinceLastRipplePlaced` is below 10.0 it renders the wading height
/// map: resets the render target when the renderer is outside a frame
/// (`fn_004e9510`), creates the grey height map when there is none, stops the
/// offscreen render into render-target mode 6, renders the wading geometry
/// (`fn_004e9550`) when the byte at `0x011ad832` asks for it, and moves each
/// group's wading geometry to the player (snapped to a 4.0 grid when the
/// player moved more than 4.0 from the geometry of the first group that has
/// one), refreshing the stencil mask and textures of its shader property. It
/// then publishes the displacement shader constants, fills the two
/// displacement arrays from the `WadingWaterMap`, resets the timer when a
/// displacement was added (else advances it) and renders the displacement
/// image-space effect. Otherwise it detaches the wading geometry of every
/// group and gives the height map back.
pub fn tes_water_system_update_water_displacement_simulation(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
) {
    let elapsed = e.get(this, TESWaterSystem::fTimeSinceLastRipplePlaced);
    let limit = e.global::<f64>(TEN);
    let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
    // Not below 10.0 (an unordered timer counts as over, as the game's compare does).
    if !matches!(
        (elapsed as f64).partial_cmp(&limit),
        Some(std::cmp::Ordering::Less)
    ) {
        // The simulation is over: detach the geometry and give the map back.
        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
            if pointer_in_slot(e, geometry_slot) == 0 {
                return;
            }
            let root = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_7ff0,
                crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
            );
            let geometry = pointer_in_slot(e, geometry_slot);
            e.vcall(root, NODE_DETACH_CHILD, &args![geometry]);
            assign_slot(e, geometry_slot, 0);
        });
        if return_rendered_texture(e, WADING_WATER_HEIGHT_MAP) {
            assign_slot(e, WADING_WATER_HEIGHT_MAP, 0);
        }
        e.set_global(DISPLACEMENT_ACTIVE_FLAG, 0u8);
        return;
    }

    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_9510,
        crate::cell_refs::methods::teswater_test_render_global_object(e)
    ) {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
    }
    if pointer_in_slot(e, WADING_WATER_HEIGHT_MAP) == 0 {
        let texture = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d290,
            crate::cell_refs::reference_queries::tes_water_system_initialize_grey_texture(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        assign_slot(e, WADING_WATER_HEIGHT_MAP, texture);
        e.set_global(WADING_MAP_CREATED_FLAG, 1u8);
    }
    let height_map = pointer_in_slot(e, WADING_WATER_HEIGHT_MAP);
    let stopped = typed_call!(
        crate::scene::FAMILY,
        0x00b6_b260,
        crate::scene::frame::render_target_group(e, crate::word_as(height_map))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_b8d0,
        crate::shader::render_targets::begin_default(
            e,
            crate::word_as(6u32),
            crate::word_as(stopped)
        )
    );
    if e.global::<u8>(DISPLACEMENT_RENDER_FLAG) != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_9550,
            crate::cell_refs::water::fn_004e9550(e, crate::word_as(this))
        );
    }
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_9510,
        crate::cell_refs::methods::teswater_test_render_global_object(e)
    ) {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
    }

    // The first group with wading geometry (or the last group). The game
    // reads the item of the first position before it tests the position, so an
    // empty list reads address 8.
    let mut position = pointer_in_slot(e, group_list);
    let slot = typed_call!(
        crate::multibound::FAMILY,
        0x0063_17a0,
        crate::multibound::getters::item_address(
            e,
            crate::word_as(group_list),
            crate::word_as(position)
        )
    )
    .into_ret()
    .u32();
    let mut group_address = e.mem.u32(slot);
    while position != 0
        && pointer_in_slot(
            e,
            group_address + PlaceableWaterGroup::spWadingWaterGeometry.off,
        ) == 0
    {
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(group_list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(group_list),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        group_address = e.mem.u32(slot);
        position = next;
    }

    let player = e.global::<u32>(PLAYER_CHARACTER);
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let player_point = frame;
        let geometry_point = frame + 0x0c;
        let difference = frame + 0x18;
        let update_data = frame + 0x20;
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        copy_words(e, position, player_point, 3);
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, geometry_point)
        );
        let first_geometry_slot = group_address + PlaceableWaterGroup::spWadingWaterGeometry.off;
        if pointer_in_slot(e, first_geometry_slot) != 0 {
            let node = pointer_in_slot(e, first_geometry_slot);
            let translate = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
            )
            .addr();
            copy_words(e, translate, geometry_point, 3);
        } else {
            copy_words(e, player_point, geometry_point, 3);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, difference));
        let difference_x = float_difference(e.mem.f32(player_point), e.mem.f32(geometry_point));
        let difference_y =
            float_difference(e.mem.f32(player_point + 4), e.mem.f32(geometry_point + 4));
        e.mem.set_f32(difference, difference_x);
        e.mem.set_f32(difference + 4, difference_y);
        let mut moved = false;
        let grid = e.global::<f64>(FOUR);
        let far_x = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(difference_x))
        )
        .into_ret()
        .f32();
        let far_y = if far_x as f64 > grid {
            0.0
        } else {
            typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(difference_y))
            )
            .into_ret()
            .f32()
        };
        if far_x as f64 > grid || far_y as f64 > grid {
            moved = true;
            for offset in [0, 4] {
                let coordinate = e.mem.f32(player_point + offset);
                let scaled = (x87_step(coordinate as f64) / grid).single();
                let floored = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6cc0,
                    crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(scaled))
                )
                .into_ret()
                .f32();
                e.mem.set_f32(
                    player_point + offset,
                    (x87_step(floored as f64) * grid).single(),
                );
            }
        }

        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            let geometry_slot = address_of(group, PlaceableWaterGroup::spWadingWaterGeometry);
            if pointer_in_slot(e, geometry_slot) == 0 {
                return;
            }
            let plane = group.at(PlaceableWaterGroup::ReflectWaterPlane).addr();
            let constant = plane_constant(e, plane);
            e.mem.set_f32(player_point + 8, constant);
            if moved {
                let node = pointer_in_slot(e, geometry_slot);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(node),
                        crate::word_as(player_point)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(update_data),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                let node = pointer_in_slot(e, geometry_slot);
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(
                        e,
                        crate::word_as(node),
                        crate::word_as(update_data)
                    )
                );
            }
            let node = pointer_in_slot(e, geometry_slot);
            let property = water_shader_property(e, node);
            let stencil_mask = e.get(group, PlaceableWaterGroup::iStencilBitMask);
            e.set(property, WaterShaderProperty::iStencilMask, stencil_mask);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    crate::word_as(address_of(property, WaterShaderProperty::spDepthMap)),
                    crate::word_as(DEPTH_MAP)
                )
            );
            let water_type = e.get(group, PlaceableWaterGroup::pWaterType);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    crate::word_as(address_of(property, WaterShaderProperty::spNoiseNormalMap)),
                    crate::word_as(address_of(
                        water_type.cast::<TESWaterForm>(),
                        TESWaterForm::spNoiseNormalMap
                    ))
                )
            );
            let height_map = pointer_in_slot(e, WADING_WATER_HEIGHT_MAP);
            let texture = typed_call!(
                crate::scene::FAMILY,
                0x004b_c320,
                crate::scene::helpers::rendered_texture(
                    e,
                    crate::word_as(height_map),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            assign_slot(
                e,
                address_of(property, WaterShaderProperty::spDisplacementNormalMap),
                texture,
            );
        });

        if moved {
            for (offset, shift) in [(0, DISPLACEMENT_SHIFT_X), (4, DISPLACEMENT_SHIFT_Y)] {
                let moved_by = float_difference(
                    e.mem.f32(player_point + offset),
                    e.mem.f32(geometry_point + offset),
                );
                let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
                let half = half_of(e, quad_size);
                let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
                let negative_half = -half_of(e, quad_size);
                let low = e.global::<f32>(MAP_LOW);
                let high = e.global::<f32>(MAP_HIGH);
                // The y shift is mapped onto the reversed range.
                let (first, second) = if offset == 0 {
                    (low, high)
                } else {
                    (high, low)
                };
                let shifted = typed_call!(
                    crate::scene::FAMILY,
                    0x004b_3ab0,
                    crate::scene::maths::lerp(
                        e,
                        crate::word_as(first),
                        crate::word_as(second),
                        crate::word_as(negative_half),
                        crate::word_as(half),
                        crate::word_as(moved_by)
                    )
                )
                .into_ret()
                .f32();
                e.set_global(shift, shifted);
            }
        } else {
            e.set_global(DISPLACEMENT_SHIFT_X, 0.0f32);
            e.set_global(DISPLACEMENT_SHIFT_Y, 0.0f32);
        }

        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c060,
            crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32))
        )
        .into_ret()
        .i32()
            >= 2
        {
            e.set_global(DISPLACEMENT_PASS_FLAG, 1u8);
            for (i, source) in DISPLACEMENT_CONSTANT_SOURCES.into_iter().enumerate() {
                let value = e.global::<f32>(source);
                e.set_global(DISPLACEMENT_CONSTANTS + 4 * i as u32, value);
            }
            let map = address_of(this, TESWaterSystem::WadingWaterMap);
            e.with_stack(0x0c, |e, locals| {
                let locals = locals.addr();
                let first = typed_call!(
                    crate::scene::FAMILY,
                    0x004b_9ba0,
                    crate::scene::maths::map_first(e, crate::word_as(map))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(locals, first);
                while e.mem.u32(locals) != 0 {
                    e.mem.set_u32(locals + 4, 0);
                    e.mem.set_u32(locals + 8, 0);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_7f20,
                        crate::pathing::navmesh_info_map::map_step(
                            e,
                            crate::word_as(map),
                            crate::word_as(locals),
                            crate::word_as(locals + 4),
                            crate::word_as(locals + 8)
                        )
                    );
                    let data = e.mem.u32(locals + 8);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_b840,
                        crate::pathing::path_arrays::append_8(
                            e,
                            crate::word_as(DISPLACEMENT_POINTS_A),
                            crate::word_as(data)
                        )
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_b840,
                        crate::pathing::path_arrays::append_8(
                            e,
                            crate::word_as(DISPLACEMENT_POINTS_B),
                            crate::word_as(data + 8)
                        )
                    );
                }
            });
            // Ripples placed restart the timer (004e93ce, 004e93d0).
            if typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, DISPLACEMENT_POINTS_A)
            ) != 0
            {
                e.set(this, TESWaterSystem::fTimeSinceLastRipplePlaced, 0.0);
            } else {
                let step = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2e70,
                    crate::game_update::tes_cells::wind_value(e, crate::word_as(1u32))
                )
                .into_ret()
                .f32();
                let timer = e.get(this, TESWaterSystem::fTimeSinceLastRipplePlaced);
                e.set(
                    this,
                    TESWaterSystem::fTimeSinceLastRipplePlaced,
                    (step as f64 + timer as f64) as f32,
                );
            }
            let first = pointer_in_slot(e, WADING_WATER_HEIGHT_MAP);
            let second = pointer_in_slot(e, WADING_WATER_HEIGHT_MAP);
            let renderer = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0e90,
                crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
            );
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004e_3270,
                crate::game_update::image_space::image_space_manager(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::shader::FAMILY,
                0x00b9_7550,
                crate::shader::image_manager::render_indexed(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0x20u32),
                    crate::word_as(renderer),
                    crate::word_as(second),
                    crate::word_as(first),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            e.set_global(DISPLACEMENT_PASS_FLAG, 0u8);
        }
    });
}

// Typed from 004e9550
/// Renders the wading geometry (no Xbox PDB name; the exception-unwinding
/// frame is not translated): builds an orthographic `NiCamera` (frustum
/// `fWadingWaterQuadSize` wide, near plane from the exe, far plane the
/// distance between the lowest and highest group plane plus 100.0) 50.0 above
/// the highest group plane at the player's x and y, looking at the player's x
/// and y on that plane, makes it the render object's camera data and, for
/// every water reference of every group whose cell kind is 6 and whose
/// geometry's water shader property has owner type `0xd`, forces the property's
/// stencil mask to 1 and draws the reference's render pass immediately when it
/// is in range of the camera.
///
/// A local `NiPoint3` the game fills from `0x011f426c` is never read and is
/// left out.
pub fn fn_004e9550(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    e.with_stack(0x150 + CULLING_PROCESS_SIZE + 0x20, |e, frame| {
        let frame = frame.addr();
        let camera = frame;
        let update_data = frame + 0x120;
        let frustum = frame + 0x130;
        let culling = frame + 0x150;
        let eye_point = culling + CULLING_PROCESS_SIZE;
        let target_point = eye_point + 0x10;
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(camera))
        );

        // The highest and lowest group plane.
        let highest = e.global::<f32>(HIGHEST_FLOAT);
        let highest_as_double = e.global::<f64>(HIGHEST_FLOAT_AS_DOUBLE);
        let mut top = highest;
        let mut bottom = highest;
        let group_list = this.at(TESWaterSystem::PlaceableWaterGroupList).addr();
        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            let plane = group.at(PlaceableWaterGroup::ReflectWaterPlane).addr();
            let constant = plane_constant(e, plane);
            if top < constant || top as f64 == highest_as_double {
                top = constant;
            }
            if constant < bottom || bottom as f64 == highest_as_double {
                bottom = constant;
            }
        });

        typed_call!(
            crate::culling::FAMILY,
            0x00a7_1b70,
            crate::culling::camera::frustum_new(e, crate::word_as(frustum), crate::word_as(0u32))
        );
        e.mem.set_u8(frustum + 0x18, 1);
        let near_plane = e.global::<f32>(WADING_NEAR_PLANE);
        e.mem.set_f32(frustum + 0x10, near_plane);
        let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
        let left = -half_of(e, quad_size);
        e.mem.set_f32(frustum, left);
        let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
        let right = half_of(e, quad_size);
        e.mem.set_f32(frustum + 4, right);
        let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
        let upper = half_of(e, quad_size);
        e.mem.set_f32(frustum + 8, upper);
        let quad_size = setting_float(e, SETTING_WADING_WATER_QUAD_SIZE);
        let lower = -half_of(e, quad_size);
        e.mem.set_f32(frustum + 0x0c, lower);
        let span = float_difference(bottom, top);
        let span = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(span))
        )
        .into_ret()
        .f32();
        let hundred = e.global::<f64>(ONE_HUNDRED);
        e.mem
            .set_f32(frustum + 0x14, (x87_step(span as f64) + hundred).single());

        // The camera sits above the highest plane at the player's x and y.
        let fifty = e.global::<f64>(FIFTY);
        let eye_height = (x87_step(top as f64) + fifty).single();
        let player = e.global::<u32>(PLAYER_CHARACTER);
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let player_y = e.mem.f32(position + 4);
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let player_x = e.mem.f32(position);
        let eye = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, eye_point, player_x, player_y, eye_height)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(camera), crate::word_as(eye))
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(camera),
                crate::word_as(frustum)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update_data),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(update_data))
        );
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let player_y = e.mem.f32(position + 4);
        let position = e.vcall(player, REFERENCE_GET_LOCATION_VIRTUAL, &[]).u32();
        let player_x = e.mem.f32(position);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, target_point, player_x, player_y, top)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_01b0,
            crate::nimain::camera::look_at_world_point(
                e,
                crate::word_as(camera),
                crate::word_as(target_point),
                crate::word_as(UP_VECTOR)
            )
        );
        let frustum_address = typed_call!(
            crate::draw::FAMILY,
            0x004a_0d10,
            crate::draw::packet::camera_frustum(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0dd0,
            crate::cell_refs::operations::bgsdecalmanager_invoke_text_set_screen_space_camera_data(
                e,
                crate::word_as(object),
                crate::word_as(frustum_address)
            )
        );
        e.set_global(WADING_RENDER_ACTIVE_FLAG, 1u8);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0eb0,
            crate::cell_refs::lifecycle::ni_pointer_construct(
                e,
                crate::word_as(culling),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(culling),
                crate::word_as(camera)
            )
        );
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::draw::FAMILY,
            0x004e_9bb0,
            crate::draw::packet::hand_camera(e, crate::word_as(object), crate::word_as(camera))
        );
        let planes = typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_94a0,
            crate::culling::process::set_frustum(
                e,
                crate::word_as(culling),
                crate::word_as(planes)
            )
        );

        for_each_list_item(e, group_list, |e, item| {
            let group: Ptr<PlaceableWaterGroup> = Ptr::new(item);
            let references = group.at(PlaceableWaterGroup::PlaceableWaterList).addr();
            for_each_list_item(e, references, |e, reference| {
                draw_wading_reference(e, this, camera, reference);
            });
        });

        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(culling),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_9ce0,
            crate::cell_refs::water::fn_004e9ce0(e, crate::word_as(0), crate::word_as(0))
        );
        e.set_global(WADING_RENDER_ACTIVE_FLAG, 0u8);
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0f60,
            crate::scene::frame::culling_process_destruct(e, crate::word_as(culling))
        );
        typed_call!(
            crate::geometry::FAMILY,
            0x00a6_fae0,
            crate::geometry::nimain_objects::av_object_construct(e, crate::word_as(camera))
        );
    });
}

/// One water reference of `fn_004e9550`.
fn draw_wading_reference(e: &mut Engine, this: Ptr<TESWaterSystem>, camera: u32, reference: u32) {
    if reference == 0 {
        return;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_0ff0,
        crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let geometry = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    if geometry == 0 {
        return;
    }
    let owner = typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(geometry))
    )
    .into_ret()
    .u32();
    if owner == 0
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner)) != WATER_OWNER_TYPE
    {
        return;
    }
    let property = water_shader_property(e, geometry);
    let saved_mask = e.get(property, WaterShaderProperty::iStencilMask);
    e.set(property, WaterShaderProperty::iStencilMask, 1);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_62e0,
        crate::cell_refs::components::teswater_query_node_first_child(
            e,
            crate::word_as(0u32),
            crate::word_as(reference),
            crate::word_as(camera)
        )
    )
    .into_ret()
    .u8()
        != 0
        && !property.is_null()
        && typed_call!(
            crate::shader::FAMILY,
            0x00b6_9f30,
            crate::shader::water_property::second_pass(
                e,
                crate::word_as(property),
                crate::word_as(geometry)
            )
        )
        .into_ret()
        .u32()
            != 0
    {
        let pass = typed_call!(
            crate::shader::FAMILY,
            0x00b6_9f30,
            crate::shader::water_property::second_pass(
                e,
                crate::word_as(property),
                crate::word_as(geometry)
            )
        )
        .into_ret()
        .u32();
        let count = e.mem.u16(pass + 4) as u32;
        typed_call!(
            crate::shader::FAMILY,
            0x00b9_94f0,
            crate::shader::batch::render_pass(
                e,
                crate::word_as(pass),
                crate::word_as(count),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    e.set(property, WaterShaderProperty::iStencilMask, saved_mask);
}

// Typed from 004e9ce0
/// Sets (`enabled` non-zero) or clears bit `index % 16` of the 16-bit word
/// at `0x011f941c` (cdecl).
pub fn fn_004e9ce0(e: &mut Engine, index: u32, enabled: u8) {
    let bit = 1u32 << (index % 16);
    let flags = e.global::<u16>(BIT_FLAGS_011F941C) as u32;
    let flags = if enabled != 0 {
        flags | bit
    } else {
        flags & !bit
    };
    e.set_global(BIT_FLAGS_011F941C, flags as u16);
}

// Typed from 004e9d40
/// Sets up the reflection of one group (no Xbox PDB name; the
/// exception-unwinding frame is not translated). Within an allocation scope
/// of `TESWater.cpp` line `0xefb`, when `bUseWaterShader` is on and there is a
/// `viewer` camera: makes the group's reflection camera by reflecting the
/// viewer about the group's plane, makes the group's reflection accumulator
/// (when it has none) and prepares it, sets its silhouette colour when the
/// group has silhouette reflections, and fills the group's static and dynamic
/// reflective object lists (the sky, the land LOD children of the loaded
/// grid, the terrain objects, the objects the group's water references
/// reflect, the explosions) as the form flags of the water references and the
/// INI settings ask. `low_detail` (the caller passes 0 for high detail
/// reflections or in an interior) keeps the land, reflected references and
/// the object lists of the whole reference list out. The task is then handed
/// to the multithreaded renderer.
pub fn fn_004e9d40(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    group: Ptr<PlaceableWaterGroup>,
    low_detail: bool,
) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TESWATER_SOURCE_PATH),
                crate::word_as(REFLECTION_SCOPE_LINE_GROUP)
            )
        );
        setup_group_reflections(e, this, viewer, group, low_detail);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
}

/// The body of `fn_004e9d40`.
fn setup_group_reflections(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    group: Ptr<PlaceableWaterGroup>,
    low_detail: bool,
) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || viewer == 0
    {
        return;
    }
    let camera_slot = address_of(group, PlaceableWaterGroup::spReflectionCamera);
    let sorter_slot = address_of(group, PlaceableWaterGroup::spGroupReflectionSorter);
    assign_new_camera(e, camera_slot);
    let camera = pointer_in_slot(e, camera_slot);
    let plane = group.at(PlaceableWaterGroup::ReflectWaterPlane).addr();
    typed_call!(
        crate::geometry::FAMILY,
        0x00c4_bf40,
        crate::geometry::utilities::reflect_camera(
            e,
            crate::word_as(viewer),
            crate::word_as(plane),
            crate::word_as(camera)
        )
    );
    if pointer_in_slot(e, sorter_slot) == 0 {
        assign_new_accumulator(e, sorter_slot);
    }
    prepare_accumulator(e, sorter_slot, camera_slot);
    if e.get(group, PlaceableWaterGroup::bRenderSilhouetteReflections) {
        set_silhouette_color(e, sorter_slot);
    }

    let static_objects = group
        .at(PlaceableWaterGroup::StaticReflectiveObjects)
        .addr();
    let dynamic_objects = group
        .at(PlaceableWaterGroup::DynamicReflectiveObjects)
        .addr();
    e.call(LIST_REMOVE_ALL, &args![static_objects]);
    e.call(LIST_REMOVE_ALL, &args![dynamic_objects]);
    let references = group.at(PlaceableWaterGroup::PlaceableWaterList).addr();
    let reflected_refs_map = address_of(this, TESWaterSystem::ReflectionRefMap);
    let mut sky_added = false;
    let mut land_added = false;
    let mut terrain_a_added = false;
    let mut terrain_b_added = false;
    let mut terrain_c_added = false;
    e.with_stack(4, |e, position_slot| {
        let position_slot = position_slot.addr();
        let first = pointer_in_slot(e, references);
        e.mem.set_u32(position_slot, first);
        while e.mem.u32(position_slot) != 0 {
            let item = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(references),
                    crate::word_as(position_slot)
                )
            )
            .into_ret()
            .u32();
            let reference = e.mem.u32(item);
            let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if reference == 0 {
                continue;
            }
            // Which references count: a reference in a cell of kind 6, or one
            // whose base form has the flag `0x08000000` outside interiors.
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            let cell_kind_six = cell != 0 && {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            };
            if !cell_kind_six
                && (base_form == 0
                    || !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_32c0,
                        crate::cell_refs::components::teswater_test_form_flag_8000000(
                            e,
                            crate::word_as(base_form)
                        )
                    )
                    .into_ret()
                    .bool()
                    || in_interior(e))
            {
                continue;
            }
            let geometry = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_8030,
                crate::cell_refs::components::teswater_update_node_first_child(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            let mut property = 0;
            if geometry != 0 {
                let candidate = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_9d30,
                    crate::cell_refs::scenegraph::get_property(
                        e,
                        crate::word_as(geometry),
                        crate::word_as(3u32)
                    )
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_bad0,
                    crate::multibound::getters::is_exactly(
                        e,
                        crate::word_as(WATER_SHADER_PROPERTY_RTTI),
                        crate::word_as(candidate)
                    )
                )
                .into_ret()
                .bool()
                {
                    property = candidate;
                }
            }
            if property == 0 {
                continue;
            }
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    crate::word_as(property + WaterShaderProperty::spReflectionMap.off),
                    crate::word_as(address_of(group, PlaceableWaterGroup::spGroupReflectionMap))
                )
            );

            if base_form != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_a930,
                    crate::cell_refs::components::teswater_test_form_flag_0040(
                        e,
                        crate::word_as(base_form)
                    )
                )
                .into_ret()
                .bool()
                && !sky_added
            {
                sky_added = true;
                let tes = e.global::<u32>(TES_POINTER);
                let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
                let sky_objects = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x007f_a950,
                    crate::ai_queries::queries::held_package(e, crate::word_as(sky))
                )
                .into_ret()
                .u32();
                list_add_head(e, static_objects, sky_objects);
            }

            if !low_detail
                && (setting_flag(e, SETTING_FORCE_HIGH_DETAIL_LAND_REFLECTIONS)
                    || (base_form != 0
                        && typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004e_a8b0,
                            crate::cell_refs::components::teswater_test_form_flag_0004(
                                e,
                                crate::word_as(base_form)
                            )
                        )
                        .into_ret()
                        .bool()
                        && !land_added
                        && !in_interior(e)))
            {
                land_added = true;
                let mut x = 0;
                while x < setting_int(e, SETTING_GRID_SIZE) {
                    let mut y = 0;
                    while y < setting_int(e, SETTING_GRID_SIZE) {
                        let tes = e.global::<u32>(TES_POINTER);
                        let slot = typed_call!(
                            crate::game_update::FAMILY,
                            0x0045_7050,
                            crate::game_update::tes_helpers::grid_cell(
                                e,
                                crate::word_as(tes),
                                crate::word_as(x),
                                crate::word_as(y)
                            )
                        )
                        .into_ret()
                        .u32();
                        let grid_cell = e.mem.u32(slot);
                        if grid_cell != 0 {
                            for index in 0..4u32 {
                                let grid_cell = e.mem.u32(slot);
                                let child = typed_call!(
                                    crate::game_update::FAMILY,
                                    0x0045_c9a0,
                                    crate::game_update::cells::quadrant_node(
                                        e,
                                        crate::word_as(grid_cell),
                                        crate::word_as(index)
                                    )
                                )
                                .into_ret()
                                .u32();
                                list_add_head(e, static_objects, child);
                            }
                        }
                        y += 1;
                    }
                    x += 1;
                }
            }

            if current_world_space(e) != 0 {
                let world_space = current_world_space(e);
                let terrain = typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(
                        e,
                        crate::word_as(world_space)
                    )
                )
                .into_ret()
                .u32();
                if terrain != 0 {
                    let terrain_ready = engine_core::typed_call!(
                        crate::distant_terrain::FAMILY,
                        0x006f_d150,
                        crate::distant_terrain::runs::current_world_has_lod(e)
                    );
                    if !in_interior(e) && terrain_ready {
                        engine_core::typed_call!(
                            crate::distant_terrain::FAMILY,
                            0x006f_d1a0,
                            crate::distant_terrain::runs::select_persistent_chunks(e)
                        );
                        if base_form != 0
                            && typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004e_a8d0,
                                crate::cell_refs::components::teswater_test_form_flag_0008(
                                    e,
                                    crate::word_as(base_form)
                                )
                            )
                            .into_ret()
                            .bool()
                            && !terrain_a_added
                        {
                            terrain_a_added = true;
                            add_terrain_object(e, terrain, 0x004e_a9a0, static_objects);
                        }
                        engine_core::typed_call!(
                            crate::distant_terrain::FAMILY,
                            0x006f_d1b0,
                            crate::distant_terrain::runs::restore_chunk_visibility(e)
                        );
                        if base_form != 0
                            && typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004e_a8f0,
                                crate::cell_refs::components::teswater_test_form_flag_0010(
                                    e,
                                    crate::word_as(base_form)
                                )
                            )
                            .into_ret()
                            .bool()
                            && !terrain_b_added
                        {
                            terrain_b_added = true;
                            add_terrain_object(e, terrain, 0x004e_a9c0, static_objects);
                        }
                        if base_form != 0
                            && typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004e_a910,
                                crate::cell_refs::components::teswater_test_form_flag_0020(
                                    e,
                                    crate::word_as(base_form)
                                )
                            )
                            .into_ret()
                            .bool()
                            && !terrain_c_added
                        {
                            terrain_c_added = true;
                            add_terrain_object(e, terrain, 0x004e_a9e0, static_objects);
                        }
                    }
                }
            }

            if !low_detail
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_62e0,
                    crate::cell_refs::components::teswater_query_node_first_child(
                        e,
                        crate::word_as(this.addr()),
                        crate::word_as(reference),
                        crate::word_as(viewer)
                    )
                )
                .into_ret()
                .u8()
                    != 0
            {
                let extra_data = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                let mut reflected = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_f140,
                    crate::extra_data::rooms::reflected_refs(e, crate::word_as(extra_data))
                )
                .into_ret()
                .u32();
                while reflected != 0
                    && !typed_call!(
                        leaf::FAMILY,
                        0x0082_56d0,
                        leaf::both_words_zero(e, reflected)
                    )
                {
                    let entry =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, reflected));
                    let data = e.mem.u32(entry);
                    if e.mem.u32(data + 4) & 1 != 0 {
                        let entry =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, reflected));
                        let data = e.mem.u32(entry);
                        let object = e.mem.u32(data);
                        add_reflected_reference(
                            e,
                            reflected_refs_map,
                            static_objects,
                            object,
                            true,
                        );
                    }
                    reflected =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, reflected));
                }
            }

            if !in_interior(e)
                && !low_detail
                && base_form != 0
                && typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2440,
                    crate::game_update::tes_cells::is_cell_water(e, crate::word_as(base_form))
                )
                .into_ret()
                .bool()
            {
                let mut node = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_3260,
                    crate::cell_refs::fields::teswater_return_constant_1(e)
                );
                while node != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                {
                    let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let object = e.mem.u32(entry);
                    if object != 0 {
                        add_reflected_reference(
                            e,
                            reflected_refs_map,
                            static_objects,
                            object,
                            false,
                        );
                    }
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                }
            }
        }
    });

    if setting_flag(e, SETTING_REFLECT_EXPLOSIONS) {
        // Only the first explosion is looked at (the game's loop has no
        // second iteration).
        let position = pointer_in_slot(e, EXPLOSIONS_LIST);
        let _next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(EXPLOSIONS_LIST),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        if position != 0 {
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x0063_17a0,
                crate::multibound::getters::item_address(
                    e,
                    crate::word_as(EXPLOSIONS_LIST),
                    crate::word_as(position)
                )
            )
            .into_ret()
            .u32();
            let explosion = e.mem.u32(slot);
            if reference_node(e, explosion) != 0 {
                let found = e.with_stack(4, |e, out| {
                    e.mem.set_u32(out.addr(), explosion);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0085_3130,
                        crate::dispatch::refs::map_lookup(
                            e,
                            crate::word_as(reflected_refs_map),
                            crate::word_as(explosion),
                            crate::word_as(out)
                        )
                    )
                    .into_ret()
                    .bool()
                });
                if !found {
                    let node = reference_node(e, explosion);
                    list_add_head(e, dynamic_objects, node);
                    typed_call!(
                        crate::save::FAMILY,
                        0x0084_4700,
                        crate::save::refs::set_at(
                            e,
                            crate::word_as(reflected_refs_map),
                            crate::word_as(explosion),
                            crate::word_as(explosion)
                        )
                    );
                }
            }
        }
    }

    let stage = e.get(group, PlaceableWaterGroup::iReflectionThreadStage);
    add_accumulator_task(
        e,
        camera_slot,
        static_objects,
        dynamic_objects,
        sorter_slot,
        stage.wrapping_add(1),
    );
}

/// Adds the 3D object of a terrain accessor's result (`fn_004ea9a0`,
/// `fn_004ea9c0` or `fn_004ea9e0` on the terrain manager) to `list`, when
/// the current cell is not an interior, there is a world space and the
/// result is not null.
fn add_terrain_object(e: &mut Engine, terrain: u32, accessor: u32, list: u32) {
    if in_interior(e) || current_world_space(e) == 0 {
        return;
    }
    if e.call(accessor, &args![terrain]).u32() == 0 {
        return;
    }
    let object = e.call(accessor, &args![terrain]).u32();
    list_add_head(e, list, object);
}

/// A reflected reference of `fn_004e9d40`: when it has a 3D object and
/// `ReflectionRefMap` does not have it yet, its 3D object goes to `list` and
/// the reference into the map. Outside interiors the references `00564e60`
/// excludes are left out; `interior_kept` makes the game's first group of
/// callers keep every reference in an interior (it tests the interior first
/// and again before the exclusion test), the second group tests the exclusion
/// only.
fn add_reflected_reference(e: &mut Engine, map: u32, list: u32, object: u32, interior_kept: bool) {
    if reference_node(e, object) == 0 {
        return;
    }
    let found = e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), object);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(object),
                crate::word_as(out)
            )
        )
        .into_ret()
        .bool()
    });
    if found {
        return;
    }
    if interior_kept {
        if !in_interior(e) {
            if in_interior(e) {
                return;
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x0056_4e60,
                crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
            {
                return;
            }
        }
    } else if typed_call!(
        crate::forms::FAMILY,
        0x0056_4e60,
        crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(object))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let node = reference_node(e, object);
    list_add_head(e, list, node);
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(map),
            crate::word_as(object),
            crate::word_as(object)
        )
    );
}

// Typed from 004eaa00
/// `UpdatePlaceableWater`'s world reflection setup (no Xbox PDB name; the
/// exception-unwinding frame is not translated). Within an allocation scope
/// of `TESWater.cpp` line `0xfe3`, when `bUseWaterShader` is on and there is
/// a `viewer`: makes the world reflection camera by reflecting the viewer
/// about the plane through the world space's water height, makes the world
/// reflection accumulator (when it has none) and prepares it, sets the
/// silhouette colour when `bAutoWaterSilhouetteReflections` or
/// `bForceLowDetailReflections` is on, and fills the static and dynamic world
/// object lists: with `bForceHighDetailReflections` the player's 3D object is
/// culled (and `bCull3rdPerson` set) when the player is in third person and
/// the `NiPointer` at `0x011deb7c` is added; otherwise the sky's objects and
/// the terrain objects are. The task goes to the multithreaded renderer with
/// the world reflection thread stage plus one.
pub fn fn_004eaa00(e: &mut Engine, this: Ptr<TESWaterSystem>, viewer: u32) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TESWATER_SOURCE_PATH),
                crate::word_as(REFLECTION_SCOPE_LINE_WORLD)
            )
        );
        setup_world_reflections(e, this, viewer);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
}

/// The body of `fn_004eaa00`.
fn setup_world_reflections(e: &mut Engine, this: Ptr<TESWaterSystem>, viewer: u32) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || viewer == 0
    {
        return;
    }
    assign_new_camera(e, WORLD_REFLECTION_CAMERA);
    e.with_stack(0x34, |e, scratch| {
        let scratch = scratch.addr();
        build_world_water_plane(e, scratch, scratch + 0x10, scratch + 0x1c);
        let camera = pointer_in_slot(e, WORLD_REFLECTION_CAMERA);
        typed_call!(
            crate::geometry::FAMILY,
            0x00c4_bf40,
            crate::geometry::utilities::reflect_camera(
                e,
                crate::word_as(viewer),
                crate::word_as(scratch),
                crate::word_as(camera)
            )
        );
    });
    if pointer_in_slot(e, WORLD_REFLECTION_SORTER) == 0 {
        assign_new_accumulator(e, WORLD_REFLECTION_SORTER);
    }
    prepare_accumulator(e, WORLD_REFLECTION_SORTER, WORLD_REFLECTION_CAMERA);
    if setting_flag(e, SETTING_AUTO_SILHOUETTE_REFLECTIONS)
        || setting_flag(e, SETTING_FORCE_LOW_DETAIL_REFLECTIONS)
    {
        set_silhouette_color(e, WORLD_REFLECTION_SORTER);
    }
    e.call(LIST_REMOVE_ALL, &args![STATIC_WORLD_REFLECTIVE_OBJECTS]);
    e.call(LIST_REMOVE_ALL, &args![DYNAMIC_WORLD_REFLECTIVE_OBJECTS]);
    let static_objects = STATIC_WORLD_REFLECTIVE_OBJECTS;
    if setting_flag(e, SETTING_FORCE_HIGH_DETAIL_REFLECTIONS) {
        let player = e.global::<u32>(PLAYER_CHARACTER);
        if typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        )
        .into_ret()
        .u8()
            == 0
        {
            e.set(this, TESWaterSystem::bCull3rdPerson, true);
            let node = reference_node(e, player);
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
            );
        }
        if current_world_space(e) != 0 {
            let object = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_c670,
                crate::game_update::readers::world_root(e)
            );
            list_add_head(e, static_objects, object);
        }
    } else {
        let tes = e.global::<u32>(TES_POINTER);
        let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
        let sky_objects = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(sky))
        )
        .into_ret()
        .u32();
        list_add_head(e, static_objects, sky_objects);
        if current_world_space(e) != 0 {
            let world_space = current_world_space(e);
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(
                    e,
                    crate::word_as(world_space)
                )
            )
            .into_ret()
            .u32();
            if terrain != 0 {
                let terrain_ready = engine_core::typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_d150,
                    crate::distant_terrain::runs::current_world_has_lod(e)
                );
                if !in_interior(e) && terrain_ready {
                    engine_core::typed_call!(
                        crate::distant_terrain::FAMILY,
                        0x006f_d1a0,
                        crate::distant_terrain::runs::select_persistent_chunks(e)
                    );
                    add_terrain_object(e, terrain, 0x004e_a9a0, static_objects);
                    engine_core::typed_call!(
                        crate::distant_terrain::FAMILY,
                        0x006f_d1b0,
                        crate::distant_terrain::runs::restore_chunk_visibility(e)
                    );
                    add_terrain_object(e, terrain, 0x004e_a9c0, static_objects);
                    add_terrain_object(e, terrain, 0x004e_a9e0, static_objects);
                }
            }
        }
    }
    let stage = e.global::<i32>(WORLD_REFLECTION_THREAD_STAGE);
    add_accumulator_task(
        e,
        WORLD_REFLECTION_CAMERA,
        STATIC_WORLD_REFLECTIVE_OBJECTS,
        DYNAMIC_WORLD_REFLECTIVE_OBJECTS,
        WORLD_REFLECTION_SORTER,
        stage.wrapping_add(1),
    );
}

// Typed from 004eaf80
/// `UpdatePlaceableWater`'s sky reflection setup (no Xbox PDB name; the
/// exception-unwinding frame is not translated): `fn_004eaa00` for the sky
/// camera, accumulator and lists, within the allocation scope of
/// `TESWater.cpp` line `0x1054`, without silhouette colour, with only the
/// sky's objects in the static list and with the sky reflection thread
/// stage plus one.
pub fn fn_004eaf80(e: &mut Engine, _unused_0: u32, viewer: u32) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TESWATER_SOURCE_PATH),
                crate::word_as(REFLECTION_SCOPE_LINE_SKY)
            )
        );
        setup_sky_reflections(e, viewer);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
}

/// The body of `fn_004eaf80`.
fn setup_sky_reflections(e: &mut Engine, viewer: u32) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || viewer == 0
    {
        return;
    }
    assign_new_camera(e, SKY_REFLECTION_CAMERA);
    e.with_stack(0x34, |e, scratch| {
        let scratch = scratch.addr();
        build_world_water_plane(e, scratch, scratch + 0x10, scratch + 0x1c);
        let camera = pointer_in_slot(e, SKY_REFLECTION_CAMERA);
        typed_call!(
            crate::geometry::FAMILY,
            0x00c4_bf40,
            crate::geometry::utilities::reflect_camera(
                e,
                crate::word_as(viewer),
                crate::word_as(scratch),
                crate::word_as(camera)
            )
        );
    });
    if pointer_in_slot(e, SKY_REFLECTION_SORTER) == 0 {
        assign_new_accumulator(e, SKY_REFLECTION_SORTER);
    }
    prepare_accumulator(e, SKY_REFLECTION_SORTER, SKY_REFLECTION_CAMERA);
    e.call(LIST_REMOVE_ALL, &args![STATIC_SKY_REFLECTIVE_OBJECTS]);
    e.call(LIST_REMOVE_ALL, &args![DYNAMIC_SKY_REFLECTIVE_OBJECTS]);
    let tes = e.global::<u32>(TES_POINTER);
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
    let sky_objects = typed_call!(
        crate::ai_queries::FAMILY,
        0x007f_a950,
        crate::ai_queries::queries::held_package(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    list_add_head(e, STATIC_SKY_REFLECTIVE_OBJECTS, sky_objects);
    let stage = e.global::<i32>(SKY_REFLECTION_THREAD_STAGE);
    add_accumulator_task(
        e,
        SKY_REFLECTION_CAMERA,
        STATIC_SKY_REFLECTIVE_OBJECTS,
        DYNAMIC_SKY_REFLECTIVE_OBJECTS,
        SKY_REFLECTION_SORTER,
        stage.wrapping_add(1),
    );
}

// Typed from 004eb220
/// Finishes the reflection of a group in an interior (no Xbox PDB name; the
/// exception-unwinding frame is not translated). Within an allocation scope
/// of `TESWater.cpp` line `0x1082`, when `bUseWaterShader` is on and the group
/// has a reflection camera: clears the renderer's clear-colour alpha, creates
/// the group's reflection texture when it has none, stops the offscreen
/// render of it into render-target mode 7, hands the camera to the render
/// object, runs `fn_004ecef0` with the reflection plane (its normal and the
/// negated constant), draws the group's accumulated scene, resets the render
/// target, restores the clear colour and drops the camera.
pub fn fn_004eb220(e: &mut Engine, this: Ptr<TESWaterSystem>, group: Ptr<PlaceableWaterGroup>) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TESWATER_SOURCE_PATH),
                crate::word_as(REFLECTION_SCOPE_LINE_FINISH)
            )
        );
        finish_group_interior(e, this, group);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
}

/// The body of `fn_004eb220`.
fn finish_group_interior(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
    {
        return;
    }
    let camera_slot = address_of(group, PlaceableWaterGroup::spReflectionCamera);
    if pointer_in_slot(e, camera_slot) == 0 {
        return;
    }
    let map_slot = address_of(group, PlaceableWaterGroup::spGroupReflectionMap);
    let sorter_slot = address_of(group, PlaceableWaterGroup::spGroupReflectionSorter);
    e.with_stack(0x20, |e, colors| {
        let colors = colors.addr();
        let original = colors;
        let transparent = colors + 0x10;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(original),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32)
            )
        );
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        e.vcall(renderer, RENDERER_GET_CLEAR_COLOR, &args![original]);
        copy_words(e, original, transparent, 4);
        e.mem.set_f32(transparent + 12, 0.0);
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        e.vcall(renderer, RENDERER_SET_CLEAR_COLOR, &args![transparent]);

        if pointer_in_slot(e, map_slot) == 0 {
            let renderer = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0e90,
                crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
            );
            let manager = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0ea0,
                crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
            );
            let texture = typed_call!(
                crate::shader::FAMILY,
                0x00b6_e110,
                crate::shader::texture_lists::by_kind(
                    e,
                    crate::word_as(manager),
                    crate::word_as(renderer),
                    crate::word_as(9u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            assign_slot(e, map_slot, texture);
        }
        let terrain_ready = engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_d150,
            crate::distant_terrain::runs::current_world_has_lod(e)
        );
        if !in_interior(e) && terrain_ready {
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d1c0,
                crate::distant_terrain::runs::enable_terrain_flag(e)
            );
        }
        let texture = pointer_in_slot(e, map_slot);
        let stopped = typed_call!(
            crate::scene::FAMILY,
            0x00b6_b260,
            crate::scene::frame::render_target_group(e, crate::word_as(texture))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_b8d0,
            crate::shader::render_targets::begin_default(
                e,
                crate::word_as(7u32),
                crate::word_as(stopped)
            )
        );
        let camera = pointer_in_slot(e, camera_slot);
        let frustum = typed_call!(
            crate::draw::FAMILY,
            0x004a_0d10,
            crate::draw::packet::camera_frustum(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0dd0,
            crate::cell_refs::operations::bgsdecalmanager_invoke_text_set_screen_space_camera_data(
                e,
                crate::word_as(object),
                crate::word_as(frustum)
            )
        );
        let stage = e
            .get(group, PlaceableWaterGroup::iReflectionThreadStage)
            .wrapping_add(1);
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_3130,
            crate::shader::tasks::wait_thread_stage(
                e,
                crate::word_as(renderer),
                crate::word_as(1u32),
                crate::word_as(stage)
            )
        );
        let camera = pointer_in_slot(e, camera_slot);
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::draw::FAMILY,
            0x004e_9bb0,
            crate::draw::packet::hand_camera(e, crate::word_as(object), crate::word_as(camera))
        );

        let plane = group.at(PlaceableWaterGroup::ReflectWaterPlane).addr();
        let constant = plane_constant(e, plane);
        let negated = -constant;
        let normal_z = {
            let normal = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, plane));
            e.mem.f32(normal + 8)
        };
        let normal_y = {
            let normal = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, plane));
            e.mem.f32(normal + 4)
        };
        let normal_x = {
            let normal = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, plane));
            e.mem.f32(normal)
        };
        e.with_stack(0x10, |e, vector| {
            let vector = vector.addr();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(vector),
                    crate::word_as(normal_x),
                    crate::word_as(normal_y),
                    crate::word_as(normal_z),
                    crate::word_as(negated)
                )
            );
            let words: Vec<u32> = (0..4).map(|i| e.mem.u32(vector + 4 * i)).collect();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_cef0,
                crate::cell_refs::water::fn_004ecef0(
                    e,
                    crate::word_as(this),
                    crate::word_as(words[0]),
                    crate::word_as(words[1]),
                    crate::word_as(words[2]),
                    crate::word_as(words[3]),
                    crate::word_as(0u32)
                )
            );
        });
        typed_call!(
            crate::shader::FAMILY,
            0x00b9_8280,
            crate::shader::state::set_clip_planes(
                e,
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let sorter = pointer_in_slot(e, sorter_slot);
        let camera = pointer_in_slot(e, camera_slot);
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(sorter)); words camera, sorter ; unused 0u32);
        typed_call!(
            crate::draw::FAMILY,
            0x004e_b510,
            crate::draw::group_c::release_clip_planes(e, crate::word_as(0))
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
        if !in_interior(e) && terrain_ready {
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d1e0,
                crate::distant_terrain::runs::disable_terrain_flag(e)
            );
        }
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        e.vcall(renderer, RENDERER_SET_CLEAR_COLOR, &args![original]);
        assign_slot(e, camera_slot, 0);
    });
}

// ---------------------------------------------------------------------------
// Helpers of the functions from `004eb540` on (fourth session).

/// Runs `body` between the allocation scope guard of `TESWater.cpp` line
/// `line` (`00404eb0(scope, 0x1d, 1, file name, line)` and `00404ee0`); the
/// guard is a four-byte object on the game's stack.
fn in_allocation_scope(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine)) {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TESWATER_SOURCE_PATH),
                crate::word_as(line)
            )
        );
        body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
}

/// `BSTextureManager::CreateRenderedTexture(manager, renderer, kind, 0, 0,
/// 0)` (`00b6e110`): the game fetches the renderer, then the texture
/// manager.
fn create_rendered_texture(e: &mut Engine, kind: u32) -> u32 {
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    let manager = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0ea0,
        crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_e110,
        crate::shader::texture_lists::by_kind(
            e,
            crate::word_as(manager),
            crate::word_as(renderer),
            crate::word_as(kind),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// Reads the renderer's clear colour into `original` (0x10 bytes) and sets
/// the same colour with alpha 0, built in `transparent` (0x10 bytes).
fn set_transparent_clear_color(e: &mut Engine, original: u32, transparent: u32) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(original),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32)
        )
    );
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    e.vcall(renderer, RENDERER_GET_CLEAR_COLOR, &args![original]);
    copy_words(e, original, transparent, 4);
    e.mem.set_f32(transparent + 12, 0.0);
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    e.vcall(renderer, RENDERER_SET_CLEAR_COLOR, &args![transparent]);
}

/// Gives the clear colour at `original` back to the renderer.
fn restore_clear_color(e: &mut Engine, original: u32) {
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    e.vcall(renderer, RENDERER_SET_CLEAR_COLOR, &args![original]);
}

/// Stops the offscreen render of the rendered texture in `map_slot` and
/// makes the result render-target mode 7 (`00b6b8d0(7, stopped)`).
fn stop_into_render_target(e: &mut Engine, map_slot: u32) {
    let texture = pointer_in_slot(e, map_slot);
    let stopped = typed_call!(
        crate::scene::FAMILY,
        0x00b6_b260,
        crate::scene::frame::render_target_group(e, crate::word_as(texture))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_b8d0,
        crate::shader::render_targets::begin_default(
            e,
            crate::word_as(7u32),
            crate::word_as(stopped)
        )
    );
}

/// Hands the frustum of the camera in `camera_slot` to the render object
/// (`004a0dd0(object, 004a0d10(camera))`).
fn give_camera_data_to_render_object(e: &mut Engine, camera_slot: u32) {
    let camera = pointer_in_slot(e, camera_slot);
    let frustum = typed_call!(
        crate::draw::FAMILY,
        0x004a_0d10,
        crate::draw::packet::camera_frustum(e, crate::word_as(camera))
    )
    .into_ret()
    .u32();
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0dd0,
        crate::cell_refs::operations::bgsdecalmanager_invoke_text_set_screen_space_camera_data(
            e,
            crate::word_as(object),
            crate::word_as(frustum)
        )
    );
}

/// `MTRenderingSystem::SetThreadStage`-like `00ba3130(system, 1, stage)`.
fn set_thread_stage_one(e: &mut Engine, stage: i32) {
    let system = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3130,
        crate::shader::tasks::wait_thread_stage(
            e,
            crate::word_as(system),
            crate::word_as(1u32),
            crate::word_as(stage)
        )
    );
}

/// Hands the reflection plane `plane` to the plane setup `fn_004ecef0`: its
/// normal and `last` as the fourth word (the game reads the normal's z, y
/// and x in that order).
fn submit_reflection_plane(e: &mut Engine, this: u32, plane: u32, last: f32) {
    let normal_z = {
        let normal = plane_normal(e, plane);
        e.mem.f32(normal + 8)
    };
    let normal_y = {
        let normal = plane_normal(e, plane);
        e.mem.f32(normal + 4)
    };
    let normal_x = {
        let normal = plane_normal(e, plane);
        e.mem.f32(normal)
    };
    e.with_stack(0x10, |e, vector| {
        let vector = vector.addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(vector),
                crate::word_as(normal_x),
                crate::word_as(normal_y),
                crate::word_as(normal_z),
                crate::word_as(last)
            )
        );
        let words: Vec<f32> = (0..4).map(|i| e.mem.f32(vector + 4 * i)).collect();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_cef0,
            crate::cell_refs::water::fn_004ecef0(
                e,
                crate::word_as(this),
                crate::word_as(words[0]),
                crate::word_as(words[1]),
                crate::word_as(words[2]),
                crate::word_as(words[3]),
                crate::word_as(0)
            )
        );
    });
}

/// What the world and the sky reflection finish do once the render target
/// is set: the world-space water plane (`plane`, 0x10 bytes, with `normal`
/// and `point`, 0xc bytes each, as scratch), the camera to the render
/// object, the plane to `fn_004ecef0` (its normal and the negated
/// constant), the accumulated scene drawn with the sorter, and the render
/// state reset.
fn draw_reflection_pass(
    e: &mut Engine,
    this: u32,
    camera_slot: u32,
    sorter_slot: u32,
    scratch: u32,
) {
    let plane = scratch;
    build_world_water_plane(e, plane, scratch + 0x10, scratch + 0x1c);
    let camera = pointer_in_slot(e, camera_slot);
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_9bb0,
        crate::draw::packet::hand_camera(e, crate::word_as(object), crate::word_as(camera))
    );
    let constant = plane_constant(e, plane);
    submit_reflection_plane(e, this, plane, -constant);
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8280,
        crate::shader::state::set_clip_planes(
            e,
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let sorter = pointer_in_slot(e, sorter_slot);
    let camera = pointer_in_slot(e, camera_slot);
    engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(sorter)); words camera, sorter ; unused 0u32);
    typed_call!(
        crate::draw::FAMILY,
        0x004e_b510,
        crate::draw::group_c::release_clip_planes(e, crate::word_as(0))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_b790,
        crate::shader::render_targets::leave_mode(e)
    );
}

/// The blur the world reflection is drawn through (`bUseWaterReflectionBlur`):
/// a rendered texture of kind `0x16` goes into slot 2 of the image-space
/// effect `0x10 + iWaterBlurAmount`, the effect is rendered with the world
/// reflection map as its input, and the texture is given back. `scratch`
/// (0x34 bytes) holds the `ImageSpaceTexture` holder and the
/// `ImageSpaceEffectParam`.
fn blur_world_reflection(e: &mut Engine, scratch: u32) {
    let texture_holder = scratch;
    let param = scratch + 0x10;
    let blur_texture = create_rendered_texture(e, 0x16);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bb70,
        crate::cell_refs::lifecycle::ni_pointer_update_pointer_temp_construct(
            e,
            crate::word_as(texture_holder)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_37a0,
        crate::scene::frame::set_texture(
            e,
            crate::word_as(texture_holder),
            crate::word_as(blur_texture)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_ba20,
        crate::cell_refs::lifecycle::image_space_effect_param_image_space_effect_param(
            e,
            crate::word_as(param)
        )
    );
    let amount = setting_int(e, SETTING_WATER_BLUR_AMOUNT);
    let one = e.global::<f64>(ONE);
    e.set_global(WATER_BLUR_FACTOR, (amount as f64 + one) as f32);
    let index = setting_int(e, SETTING_WATER_BLUR_AMOUNT).wrapping_add(BLUR_EFFECT_BASE_INDEX);
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    )
    .into_ret()
    .u32();
    let effect = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(
            e,
            crate::word_as(manager),
            crate::word_as(index)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3cb0,
        crate::scene::frame::effect_set_texture(
            e,
            crate::word_as(effect),
            crate::word_as(BLUR_EFFECT_TEXTURE_SLOT),
            crate::word_as(texture_holder),
            crate::word_as(0u32)
        )
    );
    let texture_a = pointer_in_slot(e, WORLD_REFLECTION_MAP);
    let texture_b = pointer_in_slot(e, WORLD_REFLECTION_MAP);
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_7550,
        crate::shader::image_manager::render_indexed(
            e,
            crate::word_as(manager),
            crate::word_as(index),
            crate::word_as(renderer),
            crate::word_as(texture_b),
            crate::word_as(texture_a),
            crate::word_as(param),
            crate::word_as(1u32)
        )
    );
    let texture_manager = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0ea0,
        crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_da10,
        crate::shader::texture_pool::give_back(
            e,
            crate::word_as(texture_manager),
            crate::word_as(blur_texture)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_ba90,
        crate::cell_refs::operations::teswater_destruct(e, crate::word_as(param))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3a00,
        crate::scene::frame::image_space_texture_destruct(e, crate::word_as(texture_holder))
    );
}

/// If the 3D object of `reference` exists and the system's `DepthRefMap`
/// has no entry for the reference: adds the 3D object to `list` and maps
/// the reference to itself. The game keeps the reference in a local it
/// passes to `GetAt` (which fills it when it finds an entry) and reads it
/// again for `SetAt`.
fn add_depth_object(e: &mut Engine, this: Ptr<TESWaterSystem>, list: u32, reference: u32) {
    if reference_node(e, reference) == 0 {
        return;
    }
    let map = address_of(this, TESWaterSystem::DepthRefMap);
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, reference);
        let key = e.mem.u32(local);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(local)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        let node = reference_node(e, reference);
        list_add_head(e, list, node);
        let key = e.mem.u32(local);
        let value = e.mem.u32(local);
        typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(value)
            )
        );
    });
}

/// What `fn_004ebef0` remembers while it walks the water references of a
/// group: the grid cells and the actors of the group are added only once.
#[derive(Default)]
struct DepthSetupDone {
    grid_cells: bool,
    actors: bool,
}

/// The cell nodes of the loaded grid (four children of every loaded cell)
/// become static depth objects of the group.
fn add_grid_depth_objects(e: &mut Engine, group: Ptr<PlaceableWaterGroup>) {
    let static_objects = address_of(group, PlaceableWaterGroup::StaticDepthObjects);
    let mut x = 0u32;
    while x < setting_int(e, SETTING_GRID_SIZE) {
        let mut y = 0u32;
        while y < setting_int(e, SETTING_GRID_SIZE) {
            let tes = e.global::<u32>(TES_POINTER);
            let slot = typed_call!(
                crate::game_update::FAMILY,
                0x0045_7050,
                crate::game_update::tes_helpers::grid_cell(
                    e,
                    crate::word_as(tes),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            )
            .into_ret()
            .u32();
            let cell = e.mem.u32(slot);
            if cell != 0 {
                for index in 0..4u32 {
                    let child = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_c9a0,
                        crate::game_update::cells::quadrant_node(
                            e,
                            crate::word_as(cell),
                            crate::word_as(index)
                        )
                    )
                    .into_ret()
                    .u32();
                    list_add_head(e, static_objects, child);
                }
            }
            y += 1;
        }
        x += 1;
    }
}

/// The actors in the water of the group become dynamic depth objects (the
/// player only when `fn_004eaf60` allows it).
fn add_actor_depth_objects(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
) {
    let actors = address_of(group, PlaceableWaterGroup::ActorsInWaterList);
    let dynamic_objects = address_of(group, PlaceableWaterGroup::DynamicDepthObjects);
    let mut position = pointer_in_slot(e, actors);
    while position != 0 {
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(actors),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(actors),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let actor = e.mem.u32(slot);
        let player = e.global::<u32>(PLAYER_CHARACTER);
        if actor != player
            || typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            )
            .into_ret()
            .u8()
                != 0
        {
            add_depth_object(e, this, dynamic_objects, actor);
        }
        position = next;
    }
}

/// The objects reflected in the water reference (`ExtraDataList::
/// GetReflectedRefs`) whose record has bit 2 set become static depth
/// objects.
fn add_reflected_depth_objects(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    reference: u32,
) {
    let static_objects = address_of(group, PlaceableWaterGroup::StaticDepthObjects);
    let extra_data = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f140,
        crate::extra_data::rooms::reflected_refs(e, crate::word_as(extra_data))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let record = {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.mem.u32(slot)
        };
        // The record: the reflected reference, then a flag word.
        if e.mem.u32(record + 4) & 2 != 0 {
            let record = {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.mem.u32(slot)
            };
            let reflected = e.mem.u32(record);
            add_depth_object(e, this, static_objects, reflected);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// The depth setup of one water reference of a group (`fn_004ebef0`).
fn setup_depth_for_reference(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    group: Ptr<PlaceableWaterGroup>,
    reference: u32,
    done: &mut DepthSetupDone,
) {
    if reference == 0
        || typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_0ff0,
        crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let geometry = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let property = if geometry != 0 {
        water_shader_property(e, geometry)
    } else {
        Ptr::new(0)
    };
    if property.is_null()
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_62e0,
            crate::cell_refs::components::teswater_query_node_first_child(
                e,
                crate::word_as(this.addr()),
                crate::word_as(reference),
                crate::word_as(viewer)
            )
        )
        .into_ret()
        .u8()
            == 0
    {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(address_of(property, WaterShaderProperty::spDepthMap)),
            crate::word_as(DEPTH_MAP)
        )
    );
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_32e0,
        crate::cell_refs::components::teswater_test_form_flag_10000000(e, crate::word_as(form))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if form != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_32a0,
            crate::cell_refs::components::teswater_test_form_flag_0800(e, crate::word_as(form))
        )
        .into_ret()
        .bool()
        && !done.grid_cells
    {
        done.grid_cells = true;
        add_grid_depth_objects(e, group);
    }
    if form != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_c7e0,
            crate::cell_refs::components::teswater_test_form_flag_0400(e, crate::word_as(form))
        )
        .into_ret()
        .bool()
        && !done.actors
    {
        done.actors = true;
        add_actor_depth_objects(e, this, group);
    }
    add_reflected_depth_objects(e, this, group, reference);
    // The objects in the water: the game takes the next position from the
    // group's `PlaceableWaterList` (the node's `next` does not depend on
    // the list it asks).
    let objects = address_of(group, PlaceableWaterGroup::ObjectInWaterList);
    let references = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
    let dynamic_objects = address_of(group, PlaceableWaterGroup::DynamicDepthObjects);
    let mut position = pointer_in_slot(e, objects);
    while position != 0 {
        let next = typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(references),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let slot = typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(objects),
                crate::word_as(position)
            )
        )
        .into_ret()
        .u32();
        let object = e.mem.u32(slot);
        add_depth_object(e, this, dynamic_objects, object);
        position = next;
    }
    if form != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0045_2440,
            crate::game_update::tes_cells::is_cell_water(e, crate::word_as(form))
        )
        .into_ret()
        .bool()
    {
        let static_objects = address_of(group, PlaceableWaterGroup::StaticDepthObjects);
        let mut node = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_c7b0,
            crate::cell_refs::fields::teswater_return_constant_3(e)
        );
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let object = {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.mem.u32(slot)
            };
            if object != 0 {
                add_depth_object(e, this, static_objects, object);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

// Typed from 004eb540
// ---------------------------------------------------------------------------
// Translated functions, fourth session (`004eb540` on).

/// The world reflection finish of `UpdatePlaceableWater` (no Xbox PDB name;
/// the exception-unwinding frame is not translated). Within an allocation
/// scope of `TESWater.cpp` line `0x10b8`, when `bUseWaterShader` is on and
/// the world reflection camera exists: clears the clear colour's alpha,
/// makes the world reflection texture (kind 9) when there is none, stops the
/// offscreen render of it into render-target mode 7, gives the camera to the
/// render object and sets the world thread stage plus one. The distant
/// terrain is toggled around the draw when it is ready (and
/// `bForceHighDetailReflections` is off) outside interiors; the player's 3D
/// object is shown again when the world setup had culled it. The scene is
/// drawn through the water plane (`fn_004ecef0`), the clear colour restored
/// and the camera dropped; with `bUseWaterReflectionBlur` the reflection is
/// then blurred by the image-space effect `0x10 + iWaterBlurAmount`.
pub fn fn_004eb540(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    in_allocation_scope(e, SCOPE_LINE_FINISH_WORLD, |e| {
        finish_world_reflections(e, this);
    });
}

/// The body of `fn_004eb540`.
fn finish_world_reflections(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || pointer_in_slot(e, WORLD_REFLECTION_CAMERA) == 0
    {
        return;
    }
    e.with_stack(0x60 + IMAGE_SPACE_EFFECT_PARAM_SIZE, |e, frame| {
        let frame = frame.addr();
        let original = frame;
        set_transparent_clear_color(e, original, frame + 0x10);
        if pointer_in_slot(e, WORLD_REFLECTION_MAP) == 0 {
            let texture = create_rendered_texture(e, 9);
            assign_slot(e, WORLD_REFLECTION_MAP, texture);
        }
        let terrain_ready = engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_d150,
            crate::distant_terrain::runs::current_world_has_lod(e)
        ) && !setting_flag(e, SETTING_FORCE_HIGH_DETAIL_REFLECTIONS);
        if !in_interior(e) && terrain_ready {
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d1c0,
                crate::distant_terrain::runs::enable_terrain_flag(e)
            );
        }
        stop_into_render_target(e, WORLD_REFLECTION_MAP);
        give_camera_data_to_render_object(e, WORLD_REFLECTION_CAMERA);
        let stage = e
            .global::<i32>(WORLD_REFLECTION_THREAD_STAGE)
            .wrapping_add(1);
        set_thread_stage_one(e, stage);
        if e.get(this, TESWaterSystem::bCull3rdPerson) {
            let player = e.global::<u32>(PLAYER_CHARACTER);
            if typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            )
            .into_ret()
            .u8()
                != 0
            {
                let node = reference_node(e, player);
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(node),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        draw_reflection_pass(
            e,
            this.addr(),
            WORLD_REFLECTION_CAMERA,
            WORLD_REFLECTION_SORTER,
            frame + 0x20,
        );
        if !in_interior(e) && terrain_ready {
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d1e0,
                crate::distant_terrain::runs::disable_terrain_flag(e)
            );
        }
        restore_clear_color(e, original);
        assign_slot(e, WORLD_REFLECTION_CAMERA, 0);
        if setting_flag(e, SETTING_USE_WATER_REFLECTION_BLUR) {
            blur_world_reflection(e, frame + 0x50);
        }
    });
}

// Typed from 004ebbe0
/// The sky reflection finish of `UpdatePlaceableWater` (no Xbox PDB name;
/// the exception-unwinding frame is not translated): `fn_004eb540` for the
/// sky camera, map and sorter, within the allocation scope of `TESWater.cpp`
/// line `0x1114`, with the sky thread stage plus one, the distant terrain
/// toggled whenever it is ready outside interiors, without the player
/// culling and without the blur.
pub fn fn_004ebbe0(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    in_allocation_scope(e, SCOPE_LINE_FINISH_SKY, |e| {
        finish_sky_reflections(e, this);
    });
}

/// The body of `fn_004ebbe0`.
fn finish_sky_reflections(e: &mut Engine, this: Ptr<TESWaterSystem>) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || pointer_in_slot(e, SKY_REFLECTION_CAMERA) == 0
    {
        return;
    }
    e.with_stack(0x50, |e, frame| {
        let frame = frame.addr();
        let original = frame;
        set_transparent_clear_color(e, original, frame + 0x10);
        if pointer_in_slot(e, SKY_REFLECTION_MAP) == 0 {
            let texture = create_rendered_texture(e, 9);
            assign_slot(e, SKY_REFLECTION_MAP, texture);
        }
        let terrain_ready = engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_d150,
            crate::distant_terrain::runs::current_world_has_lod(e)
        );
        if !in_interior(e) && terrain_ready {
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d1c0,
                crate::distant_terrain::runs::enable_terrain_flag(e)
            );
        }
        stop_into_render_target(e, SKY_REFLECTION_MAP);
        give_camera_data_to_render_object(e, SKY_REFLECTION_CAMERA);
        let stage = e.global::<i32>(SKY_REFLECTION_THREAD_STAGE).wrapping_add(1);
        set_thread_stage_one(e, stage);
        draw_reflection_pass(
            e,
            this.addr(),
            SKY_REFLECTION_CAMERA,
            SKY_REFLECTION_SORTER,
            frame + 0x20,
        );
        if !in_interior(e) && terrain_ready {
            engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_d1e0,
                crate::distant_terrain::runs::disable_terrain_flag(e)
            );
        }
        restore_clear_color(e, original);
        assign_slot(e, SKY_REFLECTION_CAMERA, 0);
    });
}

// Typed from 004ebef0
/// The depth setup of a water group (`SETUP_GROUP_DEPTH`; no Xbox PDB name;
/// the exception-unwinding frame is not translated). Within an allocation
/// scope of `TESWater.cpp` line `0x114f`, when `bUseWaterShader` is on and
/// there is a `viewer`: makes the group's depth camera from the viewer's
/// world translate, rotation, scale, the `float` at `+0xfc` and frustum,
/// updates it, makes the depth accumulator when the group has none and
/// prepares it, makes the shared depth map (kind `0x11`) when there is none,
/// and fills the group's static and dynamic depth object lists: for every
/// water reference of the group in range, the reference's shader property
/// takes the depth map and, by the flags of its base form, the loaded grid
/// cells (once), the actors in the water (once), the reflected references,
/// the objects in the water and the list at `0x011ca144` are added unless
/// the system's `DepthRefMap` already has them. The task goes to the
/// multithreaded renderer with the group's depth thread stage plus one.
pub fn fn_004ebef0(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    group: Ptr<PlaceableWaterGroup>,
) {
    in_allocation_scope(e, SCOPE_LINE_SETUP_DEPTH, |e| {
        setup_group_depth(e, this, viewer, group);
    });
}

/// The body of `fn_004ebef0`.
fn setup_group_depth(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    group: Ptr<PlaceableWaterGroup>,
) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || viewer == 0
    {
        return;
    }
    let camera_slot = address_of(group, PlaceableWaterGroup::spDepthCamera);
    let sorter_slot = address_of(group, PlaceableWaterGroup::spDepthSorter);
    assign_new_camera(e, camera_slot);
    let translate = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(viewer))
    )
    .into_ret()
    .u32();
    let camera = pointer_in_slot(e, camera_slot);
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(camera), crate::word_as(translate))
    );
    let rotate = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(viewer))
    )
    .into_ret()
    .u32();
    let camera = pointer_in_slot(e, camera_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(camera),
            crate::word_as(rotate)
        )
    );
    let scale = typed_call!(
        crate::ai::FAMILY,
        0x008d_01e0,
        crate::ai::run_008cfbc0::speed(e, crate::word_as(viewer))
    )
    .into_ret()
    .f32();
    let camera = pointer_in_slot(e, camera_slot);
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(camera), crate::word_as(scale))
    );
    let far_value = typed_call!(
        crate::forms::FAMILY,
        0x0064_47f0,
        crate::forms::fields::combatformulas_read_f32_at_fc(e, crate::word_as(viewer))
    )
    .into_ret()
    .f32();
    let camera = pointer_in_slot(e, camera_slot);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_7700,
        crate::forms::unplaced_a_004::set_float_fc(
            e,
            crate::word_as(camera),
            crate::word_as(far_value)
        )
    );
    let frustum = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, crate::word_as(viewer))
    )
    .into_ret()
    .u32();
    let camera = pointer_in_slot(e, camera_slot);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_faf0,
        crate::culling::camera::set_view_frustum(
            e,
            crate::word_as(camera),
            crate::word_as(frustum)
        )
    );
    e.with_stack(0x10, |e, update_data| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update_data),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let camera = pointer_in_slot(e, camera_slot);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(update_data))
        );
    });
    if pointer_in_slot(e, sorter_slot) == 0 {
        assign_new_accumulator(e, sorter_slot);
    }
    let table_entry = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let sorter = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1020,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
            e,
            crate::word_as(sorter),
            crate::word_as(table_entry)
        )
    );
    let sorter = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_c7c0,
        crate::cell_refs::fields::teswater_write_u8_at_165(
            e,
            crate::word_as(sorter),
            crate::word_as(1u8)
        )
    );
    let sorter = pointer_in_slot(e, sorter_slot);
    let camera = pointer_in_slot(e, camera_slot);
    e.vcall(sorter, ACCUMULATOR_SET_CAMERA_VIRTUAL, &args![camera]);
    let sorter = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c4a0,
        crate::forms::lifecycle::set_flag(e, crate::word_as(sorter), crate::word_as(1u32))
    );
    if pointer_in_slot(e, DEPTH_MAP) == 0 {
        let texture = create_rendered_texture(e, 0x11);
        assign_slot(e, DEPTH_MAP, texture);
    }

    let references = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
    let mut done = DepthSetupDone::default();
    e.with_stack(4, |e, cursor| {
        let cursor = cursor.addr();
        let head = pointer_in_slot(e, references);
        e.mem.set_u32(cursor, head);
        while e.mem.u32(cursor) != 0 {
            let slot = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(references),
                    crate::word_as(cursor)
                )
            )
            .into_ret()
            .u32();
            let reference = e.mem.u32(slot);
            setup_depth_for_reference(e, this, viewer, group, reference, &mut done);
        }
    });

    let stage = e.get(group, PlaceableWaterGroup::iDepthThreadStage);
    let sorter = pointer_in_slot(e, sorter_slot);
    let camera = pointer_in_slot(e, camera_slot);
    let system = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3390,
        crate::shader::tasks::add_accum_task(
            e,
            crate::word_as(system),
            crate::word_as(camera),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(address_of(group, PlaceableWaterGroup::StaticDepthObjects)),
            crate::word_as(address_of(group, PlaceableWaterGroup::DynamicDepthObjects)),
            crate::word_as(sorter),
            crate::word_as(0u32),
            crate::word_as(stage.wrapping_add(1)),
            crate::word_as(0u32)
        )
    );
    let stage = e.get(group, PlaceableWaterGroup::iDepthThreadStage);
    let system = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_30f0,
        crate::shader::tasks::set_thread_stage(
            e,
            crate::word_as(system),
            crate::word_as(0u32),
            crate::word_as(stage.wrapping_add(1))
        )
    );
}

// Typed from 004ec800
/// The depth render of a water group (`AFTER_GROUP_DEPTH`; no Xbox PDB
/// name; the exception-unwinding frame is not translated). Within an
/// allocation scope of `TESWater.cpp` line `0x1209`, when `bUseWaterShader`
/// is on and the group has a depth camera: hands the camera to the render
/// object, sets the group's depth thread stage plus one, publishes the water
/// form's two floats (`+0xa4`, `+0xa8`) and the group's reflect plane for the
/// shaders (`0x011f9604`, `0x011f9614`), sets the depth accumulator's word
/// `+0x19c` to `0xe` and the render states of the pass (stencil reference
/// `0xff`, mask `stencil_mask`), sends the refract plane lowered by
/// `fRefractionWaterPlaneBias` through `fn_004ecef0`, draws the group's
/// accumulated scene and resets the states and the camera.
pub fn fn_004ec800(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    stencil_mask: u16,
) {
    in_allocation_scope(e, SCOPE_LINE_FINISH_DEPTH, |e| {
        finish_group_depth(e, this, group, stencil_mask);
    });
}

/// The body of `fn_004ec800`.
fn finish_group_depth(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    group: Ptr<PlaceableWaterGroup>,
    stencil_mask: u16,
) {
    let camera_slot = address_of(group, PlaceableWaterGroup::spDepthCamera);
    let sorter_slot = address_of(group, PlaceableWaterGroup::spDepthSorter);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || pointer_in_slot(e, camera_slot) == 0
    {
        return;
    }
    give_camera_data_to_render_object(e, camera_slot);
    let stage = e.get(group, PlaceableWaterGroup::iDepthThreadStage);
    set_thread_stage_one(e, stage.wrapping_add(1));
    let camera = pointer_in_slot(e, camera_slot);
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_9bb0,
        crate::draw::packet::hand_camera(e, crate::word_as(object), crate::word_as(camera))
    );
    let water_type = e.get(group, PlaceableWaterGroup::pWaterType).addr();
    let second = typed_call!(
        crate::ai::FAMILY,
        0x009b_88a0,
        crate::ai::fields::low_process_get_death_time(e, crate::word_as(water_type))
    )
    .into_ret()
    .f32();
    let first = typed_call!(
        crate::ai::FAMILY,
        0x0081_2870,
        crate::ai::fields::low_process_get_essential_down_timer(e, crate::word_as(water_type))
    )
    .into_ret()
    .f32();
    e.with_stack(0x20, |e, scratch| {
        let scratch = scratch.addr();
        let range = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(scratch),
                crate::word_as(first),
                crate::word_as(second)
            )
        )
        .addr();
        let x = e.mem.u32(range);
        let y = e.mem.u32(range + 4);
        e.set_global(DEPTH_RANGE_SHADER_CONSTANT, x);
        e.set_global(DEPTH_RANGE_SHADER_CONSTANT + 4, y);
    });
    let sorter = pointer_in_slot(e, sorter_slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1040,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(
            e,
            crate::word_as(sorter),
            crate::word_as(0xeu32)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8070,
        crate::shader::state::set_stencil_enable(e, crate::word_as(1u32), crate::word_as(1u32))
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8180,
        crate::shader::state::set_stencil_function(
            e,
            crate::word_as(2u32),
            crate::word_as(DEPTH_STENCIL_REFERENCE),
            crate::word_as(stencil_mask as u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_80c0,
        crate::shader::state::set_stencil_operations(
            e,
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8230,
        crate::shader::state::set_stencil_write_mask(e, crate::word_as(0u32), crate::word_as(1u32))
    );
    let camera = pointer_in_slot(e, camera_slot);
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_9bb0,
        crate::draw::packet::hand_camera(e, crate::word_as(object), crate::word_as(camera))
    );
    let reflect_plane = address_of(group, PlaceableWaterGroup::ReflectWaterPlane);
    for i in 0..4 {
        let word = e.mem.u32(reflect_plane + 4 * i);
        e.set_global(DEPTH_PLANE_SHADER_CONSTANT + 4 * i, word);
    }
    let refract_plane = address_of(group, PlaceableWaterGroup::RefractWaterPlane);
    let constant = plane_constant(e, refract_plane);
    let bias = {
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(SETTING_REFRACTION_WATER_PLANE_BIAS)
            )
        )
        .into_ret()
        .u32();
        e.mem.f32(value)
    };
    let lowered = (bias as f64 + (-constant) as f64) as f32;
    submit_reflection_plane(e, this.addr(), refract_plane, lowered);
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8280,
        crate::shader::state::set_clip_planes(
            e,
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let sorter = pointer_in_slot(e, sorter_slot);
    let camera = pointer_in_slot(e, camera_slot);
    engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(sorter)); words camera, sorter ; unused 0u32);
    typed_call!(
        crate::draw::FAMILY,
        0x004e_b510,
        crate::draw::group_c::release_clip_planes(e, crate::word_as(0))
    );
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    let device = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_caf0,
        crate::cell_refs::fields::teswater_read_u32_at_8b8(e, crate::word_as(renderer))
    )
    .into_ret()
    .u32();
    e.vcall(
        device,
        DEVICE_SET_STATE_VIRTUAL,
        &args![DEPTH_PASS_RESET_STATE, 0u32, 0u32, 0u32],
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_cb40,
        crate::draw::group_c::release_stencil(e, crate::word_as(1))
    );
    e.inline_helper()
        .call(0x004e_cb10, &engine_core::args![10u32]);
    e.inline_helper()
        .call(0x004e_cb10, &engine_core::args![11u32]);
    e.inline_helper()
        .call(0x004e_cb10, &engine_core::args![12u32]);
    assign_slot(e, camera_slot, 0);
}

// Typed from 004ecb60
/// Draws the water of a group into the depth pass (`RENDER_GROUP_DEPTH`; no
/// Xbox PDB name; the exception-unwinding frame is not translated). Does
/// nothing without `bUseWaterShader` or a `viewer`. Sets the flag at
/// `0x011ff375` and makes a camera on the stack from the viewer (translate,
/// rotation, scale, the `float` at `+0xfc`, frustum), hands it to the render
/// object, and culls with it; every water reference of the group in a cell of
/// kind 6, whose 3D object has the water owner type and is in range of the
/// viewer, gets `stencil_mask` as the stencil mask of its water shader
/// property and its first render pass is drawn immediately. The word after
/// the group is not read.
pub fn fn_004ecb60(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    group: Ptr<PlaceableWaterGroup>,
    _unused_3: u32,
    stencil_mask: u16,
) {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_2160,
        crate::forms::methods::query_setting_value(e)
    ))
    .bool()
        || viewer == 0
    {
        return;
    }
    e.set_global(WADING_RENDER_ACTIVE_FLAG, 1u8);
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8380,
        crate::shader::state::set_color_write(e, crate::word_as(0u32), crate::word_as(1u32))
    );
    e.with_stack(0x114 + 0x10 + 0x10 + CULLING_PROCESS_SIZE, |e, frame| {
        let camera = frame.addr();
        let update_data = camera + 0x114;
        let culling = camera + 0x124;
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(camera))
        );
        let translate = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(viewer))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(camera),
                crate::word_as(translate)
            )
        );
        let rotate = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(viewer))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(camera),
                crate::word_as(rotate)
            )
        );
        let scale = typed_call!(
            crate::ai::FAMILY,
            0x008d_01e0,
            crate::ai::run_008cfbc0::speed(e, crate::word_as(viewer))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(camera), crate::word_as(scale))
        );
        let frustum = typed_call!(
            crate::draw::FAMILY,
            0x004a_0d10,
            crate::draw::packet::camera_frustum(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0dd0,
            crate::cell_refs::operations::bgsdecalmanager_invoke_text_set_screen_space_camera_data(
                e,
                crate::word_as(object),
                crate::word_as(frustum)
            )
        );
        let far_value = typed_call!(
            crate::forms::FAMILY,
            0x0064_47f0,
            crate::forms::fields::combatformulas_read_f32_at_fc(e, crate::word_as(viewer))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_7700,
            crate::forms::unplaced_a_004::set_float_fc(
                e,
                crate::word_as(camera),
                crate::word_as(far_value)
            )
        );
        let view_frustum = typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(viewer))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(camera),
                crate::word_as(view_frustum)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update_data),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(update_data))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0eb0,
            crate::cell_refs::lifecycle::ni_pointer_construct(
                e,
                crate::word_as(culling),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(culling),
                crate::word_as(camera)
            )
        );
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::draw::FAMILY,
            0x004e_9bb0,
            crate::draw::packet::hand_camera(e, crate::word_as(object), crate::word_as(camera))
        );
        let planes = typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_94a0,
            crate::culling::process::set_frustum(
                e,
                crate::word_as(culling),
                crate::word_as(planes)
            )
        );

        let references = address_of(group, PlaceableWaterGroup::PlaceableWaterList);
        let mut position = pointer_in_slot(e, references);
        while position != 0 {
            let next = typed_call!(
                crate::multibound::FAMILY,
                0x007b_52d0,
                crate::multibound::getters::next_position(
                    e,
                    crate::word_as(references),
                    crate::word_as(position)
                )
            )
            .into_ret()
            .u32();
            let slot = typed_call!(
                crate::multibound::FAMILY,
                0x0063_17a0,
                crate::multibound::getters::item_address(
                    e,
                    crate::word_as(references),
                    crate::word_as(position)
                )
            )
            .into_ret()
            .u32();
            let reference = e.mem.u32(slot);
            draw_depth_reference(e, this, viewer, reference, stencil_mask);
            position = next;
        }

        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(culling),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::draw::FAMILY,
            0x004e_ced0,
            crate::draw::group_c::release_color_write(e, crate::word_as(1))
        );
        e.set_global(WADING_RENDER_ACTIVE_FLAG, 0u8);
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0f60,
            crate::scene::frame::culling_process_destruct(e, crate::word_as(culling))
        );
        typed_call!(
            crate::geometry::FAMILY,
            0x00a6_fae0,
            crate::geometry::nimain_objects::av_object_construct(e, crate::word_as(camera))
        );
    });
}

/// One water reference of `fn_004ecb60`.
fn draw_depth_reference(
    e: &mut Engine,
    this: Ptr<TESWaterSystem>,
    viewer: u32,
    reference: u32,
    stencil_mask: u16,
) {
    if reference == 0
        || typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0045_0ff0,
        crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let geometry = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_8030,
        crate::cell_refs::components::teswater_update_node_first_child(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    if geometry == 0 {
        return;
    }
    let owner = typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(geometry))
    )
    .into_ret()
    .u32();
    if owner == 0
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner)) != WATER_OWNER_TYPE
    {
        return;
    }
    let property = water_shader_property(e, geometry);
    e.set(
        property,
        WaterShaderProperty::iStencilMask,
        stencil_mask as u32,
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_62e0,
        crate::cell_refs::components::teswater_query_node_first_child(
            e,
            crate::word_as(this.addr()),
            crate::word_as(reference),
            crate::word_as(viewer)
        )
    )
    .into_ret()
    .u8()
        != 0
        && !property.is_null()
        && typed_call!(
            crate::shader::FAMILY,
            0x00b6_9f30,
            crate::shader::water_property::second_pass(
                e,
                crate::word_as(property),
                crate::word_as(geometry)
            )
        )
        .into_ret()
        .u32()
            != 0
    {
        let pass = typed_call!(
            crate::shader::FAMILY,
            0x00b6_9f30,
            crate::shader::water_property::second_pass(
                e,
                crate::word_as(property),
                crate::word_as(geometry)
            )
        )
        .into_ret()
        .u32();
        let count = e.mem.u16(pass + 4) as u32;
        typed_call!(
            crate::shader::FAMILY,
            0x00b9_94f0,
            crate::shader::batch::render_pass(
                e,
                crate::word_as(pass),
                crate::word_as(count),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 004ecef0
/// Sets the clip plane the reflection and depth passes cut with (no Xbox PDB
/// name). The four floats are a plane; it is normalized and moved by the
/// transpose of the inverse of the renderer's view matrix (rebuilt here from
/// its rotation and the eye position) times its projection matrix, and handed
/// to the render object's device as clip plane 0. The word after the plane
/// and `ECX` are not read.
pub fn fn_004ecef0(
    e: &mut Engine,
    _unused_0: u32,
    plane_a: f32,
    plane_b: f32,
    plane_c: f32,
    plane_d: f32,
    _unused_5: u32,
) {
    // The 4x4 matrices: view at +0, projection at +0x40, their product at
    // +0x80, its inverse at +0xc0; then the plane at +0x100, its transform at
    // +0x110, and the three axes at +0x120.
    e.with_stack(0x150, |e, frame| {
        let frame = frame.addr();
        let view = frame;
        let projection = frame + 0x40;
        let product = frame + 0x80;
        let inverse = frame + 0xc0;
        let plane = frame + 0x100;
        let transformed = frame + 0x110;
        let axes = frame + 0x120;
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        let view_source = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d1f0,
            crate::cell_refs::fields::teswater_member_address_at_980(e, crate::word_as(renderer))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d110,
            crate::cell_refs::lifecycle::teswater_query_memory_copy(
                e,
                crate::word_as(view),
                crate::word_as(view_source)
            )
        );
        // The translation row: minus the eye position's dot product with each
        // axis (a column of the rotation).
        for column in 0..3u32 {
            let axis = axes + 0x0c * column;
            let x = e.mem.f32(view + 4 * column);
            let y = e.mem.f32(view + 0x10 + 4 * column);
            let z = e.mem.f32(view + 0x20 + 4 * column);
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, axis, x, y, z)
            );
            let eye = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_d180,
                crate::cell_refs::fields::ni_point3_return_constant(e)
            );
            let dot = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, eye, point));
            e.mem.set_f32(view + 0x30 + 4 * column, -dot);
        }
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0e90,
            crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
        );
        let projection_source = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d210,
            crate::cell_refs::fields::teswater_member_address_at_9c0(e, crate::word_as(renderer))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d110,
            crate::cell_refs::lifecycle::teswater_query_memory_copy(
                e,
                crate::word_as(projection),
                crate::word_as(projection_source)
            )
        );
        e.inline_helper()
            .call(0x004e_d140, &engine_core::args![view, product, projection]);
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dda,
            crate::draw::thunks::matrix_inverse(
                e,
                crate::word_as(inverse),
                crate::word_as(0u32),
                crate::word_as(product)
            )
        );
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dd4,
            crate::draw::thunks::matrix_transpose(
                e,
                crate::word_as(product),
                crate::word_as(inverse)
            )
        );
        for (i, value) in [plane_a, plane_b, plane_c, plane_d].into_iter().enumerate() {
            e.mem.set_f32(plane + 4 * i as u32, value);
        }
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dce,
            crate::draw::thunks::plane_normalize(e, crate::word_as(plane), crate::word_as(plane))
        );
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dc8,
            crate::draw::thunks::plane_transform(
                e,
                crate::word_as(transformed),
                crate::word_as(plane),
                crate::word_as(product)
            )
        );
        copy_words(e, transformed, plane, 4);
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.inline_helper()
            .call(0x004e_d190, &args![object, 0u32, 1u32, plane]);
    });
}

// Typed from 004ed3e0
/// The destructor body of `PlaceableWaterGroup` (the engine map has no
/// name; the exception-unwinding frame is not translated). Drops the two
/// accumulators, releases the group in the water system, hands the water
/// form's noise normal map back to the texture manager when the group held
/// its last other reference, empties the objects-in-water and actor lists,
/// detaches the wading geometry from the water root, then destroys the
/// members in reverse order.
pub fn fn_004ed3e0(e: &mut Engine, this: Ptr<PlaceableWaterGroup>) {
    assign_slot(
        e,
        address_of(this, PlaceableWaterGroup::spGroupReflectionSorter),
        0,
    );
    assign_slot(e, address_of(this, PlaceableWaterGroup::spDepthSorter), 0);
    let tes = e.global::<u32>(TES_POINTER);
    let system = typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_58a0,
        crate::cell_refs::water::fn_004e58a0(
            e,
            crate::word_as(Ptr::<()>::new(system)),
            crate::word_as(this),
            crate::word_as(1),
            crate::word_as(0)
        )
    );
    let water_type = e.get(this, PlaceableWaterGroup::pWaterType);
    if !water_type.is_null() {
        let form: Ptr<TESWaterForm> = Ptr::new(water_type.addr());
        let map_slot = address_of(form, TESWaterForm::spNoiseNormalMap);
        if pointer_in_slot(e, map_slot) != 0 {
            let texture = pointer_in_slot(e, map_slot);
            // The word at +4 of the texture is its reference count.
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, texture)) == 2 {
                let texture = pointer_in_slot(e, map_slot);
                let manager = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_0ea0,
                    crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
                );
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_da10,
                    crate::shader::texture_pool::give_back(
                        e,
                        crate::word_as(manager),
                        crate::word_as(texture)
                    )
                );
                assign_slot(e, map_slot, 0);
            }
        }
    }
    e.call(
        LIST_REMOVE_ALL,
        &args![address_of(this, PlaceableWaterGroup::ObjectInWaterList)],
    );
    e.call(
        LIST_REMOVE_ALL,
        &args![address_of(this, PlaceableWaterGroup::ActorsInWaterList)],
    );
    let geometry_slot = address_of(this, PlaceableWaterGroup::spWadingWaterGeometry);
    if pointer_in_slot(e, geometry_slot) != 0 {
        let root = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_7ff0,
            crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
        );
        let geometry = pointer_in_slot(e, geometry_slot);
        e.vcall(root, NODE_DETACH_CHILD, &args![geometry]);
        assign_slot(e, geometry_slot, 0);
    }
    for offset in [0xa8, 0xa4, 0x98, 0x94] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + offset))
        );
    }
    for offset in [0x88, 0x7c, 0x70, 0x64] {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1a30,
            crate::cell_refs::operations::bgsdecalmanager_destruct(
                e,
                crate::word_as(this.addr() + offset)
            )
        );
    }
    for offset in [0x58, 0x54] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + offset))
        );
    }
    for offset in [0x48, 0x3c, 0x30, 0x24] {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1a30,
            crate::cell_refs::operations::bgsdecalmanager_destruct(
                e,
                crate::word_as(this.addr() + offset)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x004e_21b0,
            tes_water_system_update_placeable_water(Ptr<TESWaterSystem>, Ptr, bool)
        ),
        entry!(
            0x004e_3320,
            tes_water_system_update_lod_water(Ptr<TESWaterSystem>, Ptr, bool)
        ),
        entry!(
            0x004e_3520,
            tes_water_system_update_water_shader_properties(
                Ptr<TESWaterSystem>,
                Ptr<PlaceableWaterGroup>,
            )
        ),
        entry!(
            0x004e_3590,
            tes_water_system_update_water_shader_properties_ov2(
                Ptr<TESWaterSystem>,
                Ptr<PlaceableWaterGroup>,
                u32,
            )
        ),
        entry!(
            0x004e_3d60,
            fn_004e3d60(Ptr<TESWaterSystem>, Ptr<PlaceableWaterGroup>)
        ),
        entry!(0x004e_45a0, fn_004e45a0(Ptr<TESWaterSystem>, u32)),
        entry!(
            0x004e_46b0,
            tes_water_system_add_placeable_water(Ptr<TESWaterSystem>, u32)
        ),
        entry!(
            0x004e_4730,
            tes_water_system_add_placeable_water_ov2(Ptr<TESWaterSystem>, u32, u32, u32) -> bool
        ),
        entry!(
            0x004e_4c80,
            fn_004e4c80(Ptr<TESWaterSystem>, u32, u32, u32, u32, bool) -> u32
        ),
        entry!(0x004e_5140, fn_004e5140(Ptr<TESWaterSystem>, u32, u32, u32)),
        entry!(
            0x004e_5370,
            tes_water_system_remove_placeable_water(Ptr<TESWaterSystem>, u32, u32, u32) -> bool
        ),
        entry!(
            0x004e_5640,
            tes_water_system_reset_stencil_bit_refs(Ptr<TESWaterSystem>)
        ),
        entry!(
            0x004e_56c0,
            fn_004e56c0(Ptr<TESWaterSystem>, Ptr<PlaceableWaterGroup>)
        ),
        entry!(
            0x004e_58a0,
            fn_004e58a0(Ptr<TESWaterSystem>, Ptr<PlaceableWaterGroup>, u32, u32)
        ),
        entry!(
            0x004e_59f0,
            fn_004e59f0(Ptr<TESWaterSystem>, u32, u32, f32) -> u32
        ),
        entry!(
            0x004e_5e50,
            tes_water_system_remove_tes_object_from_water_group_ov2(Ptr<TESWaterSystem>, u32, u32)
        ),
        entry!(0x004e_5fe0, fn_004e5fe0(Ptr<TESWaterSystem>, u32)),
        entry!(
            0x004e_6370,
            fn_004e6370(Ptr<TESWaterSystem>, bool, bool, bool)
        ),
        entry!(0x004e_6580, fn_004e6580(u32) -> bool),
        entry!(
            0x004e_6620,
            fn_004e6620(Ptr<TESWaterSystem>, bool, bool) -> bool
        ),
        entry!(
            0x004e_6a80,
            tes_water_system_update_water_sounds(Ptr<TESWaterSystem>)
        ),
        entry!(0x004e_7770, tes_water_system_create_quad_data(u32, f32, f32, u32, u32, bool, bool) -> u32),
        entry!(
            0x004e_8160,
            fn_004e8160(Ptr<TESWaterSystem>, Ptr<PlaceableWaterGroup>, u32, f32) -> u32
        ),
        entry!(
            0x004e_83e0,
            fn_004e83e0(u32, Ptr<PlaceableWaterGroup>) -> bool
        ),
        entry!(
            0x004e_8510,
            tes_water_system_add_ripple(Ptr<TESWaterSystem>, f32, f32, f32, f32)
        ),
        entry!(0x004e_8950, fn_004e8950(Ptr<TESWaterSystem>) -> bool),
        entry!(0x004e_8a00, fn_004e8a00(Ptr<TESWaterSystem>)),
        entry!(
            0x004e_8ec0,
            tes_water_system_update_water_displacement_simulation(Ptr<TESWaterSystem>)
        ),
        entry!(0x004e_9550, fn_004e9550(Ptr<TESWaterSystem>)),
        entry!(0x004e_9ce0, fn_004e9ce0(u32, u8)),
        entry!(
            0x004e_9d40,
            fn_004e9d40(Ptr<TESWaterSystem>, u32, Ptr<PlaceableWaterGroup>, bool)
        ),
        entry!(0x004e_aa00, fn_004eaa00(Ptr<TESWaterSystem>, u32)),
        entry!(0x004e_af80, fn_004eaf80(u32, u32)),
        entry!(
            0x004e_b220,
            fn_004eb220(Ptr<TESWaterSystem>, Ptr<PlaceableWaterGroup>)
        ),
        entry!(0x004e_b540, fn_004eb540(Ptr<TESWaterSystem>)),
        entry!(0x004e_bbe0, fn_004ebbe0(Ptr<TESWaterSystem>)),
        entry!(
            0x004e_bef0,
            fn_004ebef0(Ptr<TESWaterSystem>, u32, Ptr<PlaceableWaterGroup>)
        ),
        entry!(
            0x004e_c800,
            fn_004ec800(Ptr<TESWaterSystem>, Ptr<PlaceableWaterGroup>, u16)
        ),
        entry!(
            0x004e_cb60,
            fn_004ecb60(Ptr<TESWaterSystem>, u32, Ptr<PlaceableWaterGroup>, u32, u16)
        ),
        entry!(0x004e_cef0, fn_004ecef0(u32, f32, f32, f32, f32, u32)),
        entry!(0x004e_d3e0, fn_004ed3e0(Ptr<PlaceableWaterGroup>)),
    ]
}
