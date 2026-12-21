//! World-space cells, map data, terrain textures and mesh geometry.
use super::cell_walks::node_is_end as list_is_empty;
use super::components::component_swap_dword as swap_dword;
use super::model_requests::new_list;
use super::tesland::{
    construct_words, copy_words as copy_land_snapshot, ni_color, ni_point3, read_words, write_words,
};
use super::{node_item as list_item, node_next as list_next};
use engine_core::prelude::*;
use engine_core::x87::fistp_chop as x87_truncate;
use engine_core::x87::x87_step;
layout! {



    pub struct TESWorldSpace: 0xEC {

        0x30 pCellMap: Ptr,

        0x34 pPersistentCell: Ptr,

        0x3C pTerrainManager: Ptr,


        0x40 pClimate: Ptr,


        0x44 pImageSpace: Ptr,

        0x48 pImpactSwap: Ptr,



        0x4C cFlags: u8,


        0x4E sParentUseFlags: u16,



        0x50 FixedPersistentRefMap: Inline<engine_core::types::NiTPointerMap>,


        0x60 MobilePersistentRefList: Inline<engine_core::types::BSSimpleList>,


        0x68 pOverlappedMultiboundMap: Ptr,


        0x70 pParentWorld: Ptr,

        0x74 pWorldWater: Ptr,

        0x78 pLODWater: Ptr,

        0x7C fLODWaterHeight: f32,

        0x80 WorldMapData: Inline<WorldMapData>,

        0x90 WorldMapOffsetData: Inline<WorldMapOffsetData>,


        0x9C pMusicType: Ptr,

        0xA0 MinimumCoords_x: f32,

        0xA4 MinimumCoords_y: f32,

        0xA8 MaximumCoords_x: f32,



        0xB0 OffsetDataMap: Inline<engine_core::types::NiTPointerMap>,
        0xAC MaximumCoords_y: f32,


        0xC0 cEditorID: Inline<engine_core::types::BSStringT>,

        0xC8 fDefaultLandHeight: f32,

        0xCC fDefaultWaterHeight: f32,


        0xD0 pEncounterZone: Ptr,

        0xD4 CanopyShadowTexture: u32,

        0xE0 WaterNoiseTexture: u32,
    }


    pub struct WorldMapData: 0x10 {

        0x00 iUsableWidth: u32,

        0x04 iUsableHeight: u32,

        0x08 sNWCellX: i16,

        0x0A sNWCellY: i16,

        0x0C sSECellX: i16,

        0x0E sSECellY: i16,
    }


    pub struct WorldMapOffsetData: 0x0C {

        0x00 fMapScale: f32,

        0x04 fMapOffsetX: f32,

        0x08 fMapOffsetY: f32,
    }



    pub struct OffsetData: 0x18 {


        0x00 pCellFileOffsets: Ptr,

        0x04 OffsetMinCoords_x: f32,

        0x08 OffsetMinCoords_y: f32,

        0x0C OffsetMaxCoords_x: f32,

        0x10 OffsetMaxCoords_y: f32,

        0x14 iFileOffset: u32,
    }
}
layout! {
    /// `TESObjectLAND` (Xbox PDB), 0x2C bytes on the PC: `TESForm` (0x18),
    /// the `TESChildCell` vtable at +0x18, then the fields below.
    pub struct TESObjectLAND: 0x2c {
        /// `Data` (Xbox PDB, `OBJ_LAND`): the land's flags. Bit 0x01: height
        /// and normal data present; 0x02: vertex colours; 0x04: textures; 0x08: the
        /// vertex data is loaded;
        /// 0x10: set by the editor; 0x400: the data is read from the world
        /// space's land file; 0x800: the Havok MOPP code was built.
        0x1C Data: u32,
        /// `pParentCell` (Xbox PDB): the cell the land belongs to.
        0x20 pParentCell: Ptr,
        /// `spQueuedTextures` (Xbox PDB): `NiPointer<QueuedFile>` slot.
        0x24 spQueuedTextures: Ptr,
        /// `pLoadedData` (Xbox PDB): `LoadedLandData*`.
        0x28 pLoadedData: Ptr,
    }
    /// `TESObjectLAND::LoadedLandData` (Xbox PDB), 0xA4 bytes on both builds.
    pub struct LoadedLandData: 0xa4 {
        /// `ppMesh` (Xbox PDB): four `NiNode*`.
        0x00 ppMesh: Ptr,
        /// `ppVertices` (Xbox PDB): four arrays of 0x121 `NiPoint3`.
        0x04 ppVertices: Ptr,
        /// `ppNormals` (Xbox PDB): four arrays of 0x121 `NiPoint3`.
        0x08 ppNormals: Ptr,
        /// `ppColorsA` (Xbox PDB): four arrays of 0x121 `NiColorA`.
        0x0C ppColorsA: Ptr,
        /// `ppNormalsSet` (Xbox PDB).
        0x10 ppNormalsSet: Ptr,
        /// `spBorder` (Xbox PDB): `NiPointer<NiLines>` slot.
        0x14 spBorder: Ptr,
        /// `HeightExtents.x` (Xbox PDB `NiPoint2`): the lowest vertex height.
        0x18 HeightExtentsMin: f32,
        /// `HeightExtents.y` (Xbox PDB): the highest vertex height.
        0x1C HeightExtentsMax: f32,
        /// `pDefQuadTexture` (Xbox PDB): four `TESLandTexture*`.
        0x20 pDefQuadTexture: Ptr,
        /// `pQuadTextureArray` (Xbox PDB): four arrays of layer textures.
        0x30 pQuadTextureArray: Ptr,
        /// `ppPercentArrays` (Xbox PDB): four arrays of 0x121-entry opacity
        /// blocks, one per layer.
        0x40 ppPercentArrays: Ptr,
        /// `pMoppCode` (Xbox PDB): `hkpMoppCode*`.
        0x50 pMoppCode: Ptr,
        /// `pmGrassMap` (Xbox PDB): four `NiTPointerMap`s (0x10 bytes each).
        0x54 pmGrassMap: Ptr,
        /// `spLandRB` (Xbox PDB): `NiPointer<bhkRigidBody>` slot.
        0x94 spLandRB: Ptr,
        /// `iCellX` (Xbox PDB).
        0x98 iCellX: i32,
        /// `iCellY` (Xbox PDB).
        0x9C iCellY: i32,
        /// `fBaseHeight` (Xbox PDB): the mid height of the land; vertex
        /// heights are stored relative to it.
        0xA0 fBaseHeight: f32,
    }
}
layout! {
    /// What `GetCoordData` (`0053b550`) works out for a world position
    /// (0x4E bytes on the PC; the Xbox PDB has no name for it): the
    /// position relative to the land's cell corner, its quadrant (2048
    /// units), its 128-unit block, the triangle of the block that holds it
    /// and the vertex nearest to it. `QuadrantOffset*` and `BlockOffset*`
    /// are relative to the quadrant and block corners. The vector at +0x30
    /// is the position of the nearest vertex plus the cell origin.
    pub struct CoordData: 0x50 {
        /// The position minus the cell corner (x).
        0x00 CellOffsetX: f32,
        /// The position minus the cell corner (y).
        0x04 CellOffsetY: f32,
        /// The position minus the quadrant corner (x).
        0x08 QuadrantOffsetX: f32,
        /// The position minus the quadrant corner (y).
        0x0C QuadrantOffsetY: f32,
        /// `trunc(CellOffsetX / 2048)`, less one on an exact boundary.
        0x10 QuadrantColumn: i32,
        /// `trunc(CellOffsetY / 2048)`, less one on an exact boundary.
        0x14 QuadrantRow: i32,
        /// `QuadrantColumn + 2 * QuadrantRow`: the quadrant index.
        0x18 Quadrant: i32,
        /// The position minus the 128-unit block corner (x).
        0x1C BlockOffsetX: f32,
        /// The position minus the 128-unit block corner (y).
        0x20 BlockOffsetY: f32,
        /// The block column inside the quadrant.
        0x24 BlockColumn: i32,
        /// The block row inside the quadrant.
        0x28 BlockRow: i32,
        /// A copy of the quadrant index.
        0x2C QuadrantCopy: i32,
        /// The vector the nearest vertex gives (see the struct doc).
        0x30 VertexPositionX: f32,
        0x34 VertexPositionY: f32,
        0x38 VertexPositionZ: f32,
        /// The index of the nearest vertex of the quadrant.
        0x3C NearestVertex: i32,
        /// The three vertices of the triangle that holds the position.
        0x40 TriangleVertex2: i32,
        0x44 TriangleVertex0: i32,
        0x48 TriangleVertex1: i32,
        /// Set when the block's diagonal runs the other way (odd block).
        0x4C OddBlock: u8,
        /// Set for the second triangle of the block.
        0x4D SecondTriangle: u8,
    }
}
const BLEND_BLOCK_WORDS: u32 = 0x011a_9bd0;
const BLEND_TEXTURE_INDEX: i32 = 9;
const BLEND_TYPE_FIRST: i32 = 8;
const BLEND_TYPE_LAST: i32 = 12;
const BORDER_EVEN_BLUE: u32 = 0x011c_9fac;
const BORDER_EVEN_GREEN: u32 = 0x011c_a024;
const BORDER_EVEN_RED: u32 = 0x011c_9ff4;
const BORDER_ODD_BLUE: u32 = 0x011c_9fc8;
const BORDER_ODD_GREEN: u32 = 0x011c_9f9c;
const BORDER_ODD_RED: u32 = 0x011c_9f20;
const BORDER_OWNER_SLOT: u32 = 0xe8;
const BORDER_SHADER_WORD: u32 = 0x21;
const BORDER_VERTICES: u32 = 0x80;
const CHUNK_CANOPY_TEXTURE: u32 = u32::from_le_bytes(*b"NNAM");
const CHUNK_CLIMATE: u32 = u32::from_le_bytes(*b"CNAM");
const CHUNK_DATA: u32 = u32::from_le_bytes(*b"DATA");
const CHUNK_DEFAULT_HEIGHTS: u32 = u32::from_le_bytes(*b"DNAM");
const CHUNK_EDITOR_ID: u32 = u32::from_le_bytes(*b"EDID");
const CHUNK_ENCOUNTER_ZONE: u32 = u32::from_le_bytes(*b"XEZN");
const CHUNK_ICON: u32 = u32::from_le_bytes(*b"ICON");
const CHUNK_IMAGE_SPACE: u32 = u32::from_le_bytes(*b"INAM");
const CHUNK_LOD_WATER: u32 = u32::from_le_bytes(*b"NAM3");
const CHUNK_LOD_WATER_HEIGHT: u32 = u32::from_le_bytes(*b"NAM4");
const CHUNK_MAP_DATA: u32 = u32::from_le_bytes(*b"MNAM");
const CHUNK_MAP_OFFSET_DATA: u32 = u32::from_le_bytes(*b"ONAM");
const CHUNK_MAX_COORDS: u32 = u32::from_le_bytes(*b"NAM9");
const CHUNK_MIN_COORDS: u32 = u32::from_le_bytes(*b"NAM0");
const CHUNK_MUSIC_TYPE: u32 = u32::from_le_bytes(*b"ZNAM");
const CHUNK_PARENT_USE_FLAGS: u32 = u32::from_le_bytes(*b"PNAM");
const CHUNK_PARENT_WORLD: u32 = u32::from_le_bytes(*b"WNAM");
const CHUNK_WATER: u32 = u32::from_le_bytes(*b"NAM2");
const CHUNK_WATER_NOISE_TEXTURE: u32 = u32::from_le_bytes(*b"XNAM");
const COLOR_TIMES_SCALAR: u32 = 0x0053_2f60;
const COORD_DATA_SIZE: u32 = 0x50;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_CELL_FROM_COORD: u32 = 0x0046_1bc0;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const DEFAULT_LAND_TEXTURE: u32 = 0x011c_9f04;
const DEFAULT_NORMAL_WORDS: u32 = 0x011f_426c;
const DEFAULT_TRIANGLE_LIST: u32 = 0x011c_9ee8;
const DEFAULT_WATER: u32 = 0x011c_a53c;
const DOUBLE_FLOAT_MAX: u32 = 0x0102_31b0;
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const EDITOR_ID_COMPARE: u32 = 0x0040_4dc0;
const EDITOR_ID_LENGTH: u32 = 0x0047_4cb0;
const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const EXTERIOR_LOADER: u32 = 0x011d_ea10;
const EXTRA_DATA_SIZE: u32 = 0x14;
const F32_128: u32 = 0x0101_e704;
const F32_4096: u32 = 0x0101_7a3c;
const F32_HALF: u32 = 0x0101_6248;
const F64_127: u32 = 0x0102_dfe0;
const F64_128: u32 = 0x0102_e430;
const F64_2048: u32 = 0x0101_6968;
const F64_255: u32 = 0x0101_e568;
const F64_289: u32 = 0x0102_e428;
const F64_4096: u32 = 0x0101_7a10;
const F64_FIVE: u32 = 0x0102_0998;
const F64_HALF: u32 = 0x0101_1588;
const F64_HUNDRED: u32 = 0x0101_7a40;
const F64_LARGEST: u32 = 0x0102_31b0;
const F64_LOWEST: u32 = 0x0102_41b0;
const F64_MILLIONTH: u32 = 0x0101_7cf8;
const F64_NINE: u32 = 0x0102_e438;
const F64_ONE: u32 = 0x0101_2070;
const F64_POINT_NINE: u32 = 0x0102_e440;
const F64_TENTH: u32 = 0x0101_ffa0;
const F64_THOUSANDTH: u32 = 0x0101_6978;
const F64_ZERO: u32 = 0x0101_2060;
const FIND_CELL_IN_FILE: u32 = 0x0058_54f0;
const FLAG_COLORS: u32 = 0x2;
const FLAG_HEIGHTS: u32 = 0x1;
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_MAX_VALUE: u32 = 0x0101_6970;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MIN_VALUE: u32 = 0x0101_5f5c;
const FORM_CREATE_DUPLICATE: u32 = 0x0048_67a0;
const FORM_SAVES_BEFORE_HEADER: u32 = 0x0048_4150;
const GRASS_MAP_DEFAULT_CONSTRUCT: u32 = 0x0054_0700;
const GRASS_MAP_DESTRUCT: u32 = 0x0054_09b0;
const GRASS_MAP_OFFSET: u32 = 0x54;
const GRASS_RECORD_SIZE: u32 = 0x44;
const GRASS_SAMPLE_OFFSETS: [i32; 9] = [-0x12, -0x11, -0x10, -1, 0, 1, 0x10, 0x11, 0x12];
const GRASS_SETTING_MAXIMUM: u32 = 0x011c_9f74;
const GRASS_SETTING_STEP: u32 = 0x011c_9fb8;
const GRASS_SETTING_THRESHOLD: u32 = 0x011c_9f38;
const GRASS_SLOT_BYTE_AT_1C: u32 = 0x1d0;
const GRASS_SLOT_BYTE_AT_1D: u32 = 0x1d8;
const GRASS_SLOT_BYTE_AT_1E: u32 = 0x1e0;
const GRASS_SLOT_PARAMETER_AT_0C: u32 = 0x1b8;
const GRASS_SLOT_PARAMETER_AT_10: u32 = 0x1c0;
const GRASS_SLOT_PARAMETER_AT_18: u32 = 0x1c8;
const GRASS_SLOT_PARAMETER_AT_8: u32 = 0x1b0;
const GRASS_SLOT_PERCENT: u32 = 0x180;
const GRASS_STEP: u32 = 0x011c_9f6c;
const GROUP_TAG: u32 = 0x0118_7020;
const GUARD_SIZE: u32 = 4;
const GUARD_TAG: u32 = 0x1b;
const IMPACT_SWAP_SIZE: u32 = 0x15C;
const LARGEST_F32: u32 = 0x0101_6970;
const LIST_MAP_SIZE: u32 = 0x10;
const LOCAL_STRUCT_CONSTRUCT: u32 = 0x0068_15c0;
const LOG: u32 = 0x005b_5e40;
const LOWEST_F32: u32 = 0x0101_5f5c;
const MESH_PATH_FORMAT: u32 = 0x0103_1f5c;
const MSG_CELL_EXISTS: u32 = 0x0103_1f6c;
const MSG_CLIMATE_ID: u32 = 0x0103_1e30;
const MSG_CLIMATE_NAMED: u32 = 0x0103_1e78;
const MSG_ENCOUNTER_ZONE_ID: u32 = 0x0103_1d10;
const MSG_ENCOUNTER_ZONE_NAMED: u32 = 0x0103_1d54;
const MSG_IMAGE_SPACE_ID: u32 = 0x0103_1d98;
const MSG_IMAGE_SPACE_NAMED: u32 = 0x0103_1de8;
const MSG_INVALID_CELL_COORD: u32 = 0x0101_87a0;
const MSG_LOD_WATER_ID: u32 = 0x0103_1bd8;
const MSG_LOD_WATER_NAMED: u32 = 0x0103_1c28;
const MSG_MUSIC_ID: u32 = 0x0103_1b40;
const MSG_MUSIC_NAMED: u32 = 0x0103_1b90;
const MSG_PARENT_ID: u32 = 0x0103_1aa0;
const MSG_PARENT_NAMED: u32 = 0x0103_1af0;
const MSG_WATER_ID: u32 = 0x0103_1c78;
const MSG_WATER_NAMED: u32 = 0x0103_1cc8;
const MULTIBOUND_INTERSECTS_CELL: u32 = 0x0043_9940;
const MULTIBOUND_MAP_BUCKETS: u32 = 0x25;
const NEIGHBOUR_OFFSETS: [(i32, i32); 8] = [
    (-1, 1),
    (0, 1),
    (1, 1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
const NI_COLOR_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
const NI_POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
const NI_POINT3_SAME_XY: u32 = 0x0043_90c0;
const NODE_ATTACH_BORDER_SLOT: u32 = 0xdc;
const NODE_SLOT_AS_GEOMETRY: u32 = 0x18;
const OFFSET_DATA_SIZE: u32 = 0x18;
const PERSISTENT_REF_LOCK: u32 = 0x011c_a60c;
const PROPERTY_BLEND_BLOCK_OFFSET: u32 = 0x94;
const PROPERTY_SLOT_BLEND_FIRST: u32 = 0xfc;
const PROPERTY_SLOT_BLEND_SECOND: u32 = 0x100;
const PROPERTY_SLOT_TANGENT_SPACE: u32 = 0xd4;
const QUADRANTS: u32 = 4;
const QUADRANT_VERTICES: u32 = 0x121;
const RECORD_TYPE_CELL: u32 = 0x39;
const REFERENCE_MULTIBOUND_HALF_EXTENT: u32 = 0x0056_9880;
const REGION_LIST_GET_DERIVED_DATA: u32 = 0x004f_6800;
const RTTI_TES_LAND_TEXTURE: u32 = 0x0118_6350;
const RTTI_TES_TEXTURE: u32 = 0x0118_3218;
const SETTING_GET_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SHADER_PROPERTY_SIZE: u32 = 0x104;
const SHADER_PROPERTY_SLOT_UPDATE: u32 = 0x9c;
const SLOT_EDITOR_ID: u32 = 0x130;
const SLOT_POSITION: u32 = 0x1f4;
const SOURCE_FILE: u32 = 0x0102_de60;
const SPRINTF_S: u32 = 0x0040_6d00;
const TERRAIN_BLEND_OBJECT: u32 = 0x006f_ceb0;
const TERRAIN_BLEND_SECOND: u32 = 0x006f_ce70;
const TERRAIN_MANAGER_SIZE: u32 = 0x3C;
const TERRAIN_NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const TES_GET_CELL: u32 = 0x0046_1c20;
const TYPE_BGS_ENCOUNTER_ZONE: u32 = 0x0118_40dc;
const TYPE_BGS_MUSIC_TYPE: u32 = 0x0118_40fc;
const TYPE_TES_CHILD_CELL: u32 = 0x0118_ac2c;
const TYPE_TES_CLIMATE: u32 = 0x0118_4170;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_IMAGE_SPACE: u32 = 0x0118_4154;
const TYPE_TES_OBJECT_CELL: u32 = 0x0118_3fb4;
const TYPE_TES_WATER_FORM: u32 = 0x0118_4118;
const TYPE_TES_WORLD_SPACE: u32 = 0x0118_3fd0;

fn allocate_vector(
    e: &mut Engine,
    size: u32,
    element_size: u32,
    count: u32,
    construct: u32,
) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if memory != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(memory),
                crate::word_as(element_size),
                crate::word_as(count),
                crate::word_as(construct)
            )
        );
    }
    memory
}

fn block_index(value: f32, divisor: f64, modulus: i32) -> i32 {
    let mut index = x87_truncate(value as f64 / divisor);
    let integer = x87_truncate(value as f64);
    if integer % modulus == 0 && integer != 0 {
        index = index.wrapping_sub(1);
    }
    index
}

fn build_quadrant_material(e: &mut Engine, data: Ptr<LoadedLandData>, meshes: Ptr, quadrant: u32) {
    let mesh = element(e, meshes, quadrant);
    if data
        .addr()
        .wrapping_add(LoadedLandData::ppPercentArrays.off)
        != 0
    {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(EXTRA_DATA_SIZE))
        );
        let extra = if memory == 0 {
            0
        } else {
            let percent = e
                .mem
                .u32(data.addr() + LoadedLandData::ppPercentArrays.off + 4 * quadrant);
            let first = e.mem.u32(percent);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_9f50,
                crate::cell_refs::operations::tesland_destruct(
                    e,
                    crate::word_as(memory),
                    0x2420u32,
                    crate::word_as(first)
                )
            )
            .addr()
        };
        let key = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_9f40,
            crate::cell_refs::fields::tesland_read_extra_data_key(e)
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_bc40, crate::nimain::object_net::add_extra_data(e, crate::word_as(mesh), crate::word_as(key), crate::word_as(extra)); registers mesh, key, extra);
    }
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(SHADER_PROPERTY_SIZE))
    );
    let property = if memory == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_6f50,
            crate::shader::lighting_textures::construct(e, crate::word_as(memory))
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_8060,
        crate::ai::lifecycle::low_process_set_number_of_items_activated(
            e,
            crate::word_as(property),
            crate::word_as(1u32)
        )
    );
    if property == 0 {
        return;
    }
    let default_slot = data.addr() + LoadedLandData::pDefQuadTexture.off + 4 * quadrant;
    let layers = e
        .mem
        .u32(data.addr() + LoadedLandData::pQuadTextureArray.off + 4 * quadrant);

    let texture = e.mem.u32(default_slot);
    let texture_set = if texture != 0
        && engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
        ) != 0
    {
        let set = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_2cf0,
            crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
                e,
                crate::word_as(set)
            )
        )
    } else {
        let default_texture = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_5ae0, crate::cell_refs::tesland::fn_00535ae0(e); registers ).u32();
        let set = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(default_texture))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_2cf0,
            crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
                e,
                crate::word_as(set)
            )
        )
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_8660,
        crate::shader::lighting_textures::load_set_at(
            e,
            crate::word_as(property),
            0,
            crate::word_as(texture_set)
        )
    );
    for slot in 1..7u32 {
        let texture = e.mem.u32(layers + 4 * slot - 4);
        if texture != 0
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
            ) != 0
        {
            let set = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
            );
            let shader_set = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0059_2cf0,
                crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
                    e,
                    crate::word_as(set)
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8660,
                crate::shader::lighting_textures::load_set_at(
                    e,
                    crate::word_as(property),
                    crate::word_as(slot),
                    crate::word_as(shader_set)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8660,
                crate::shader::lighting_textures::load_set_at(
                    e,
                    crate::word_as(property),
                    crate::word_as(slot),
                    0
                )
            );
        }
    }

    let sources = [
        e.mem.u32(layers + 0x14),
        e.mem.u32(layers + 0x10),
        e.mem.u32(layers + 0xc),
        e.mem.u32(layers + 8),
        e.mem.u32(layers + 4),
        e.mem.u32(layers),
        e.mem.u32(default_slot),
    ];
    let mut flag_bytes = [0u32; 7];
    for (flag_byte, source) in flag_bytes.iter_mut().zip(sources) {
        *flag_byte = if source == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0054_1590,
                crate::forms::fallout_shared::byte_1f(e, crate::word_as(source))
            ) as u32
        };
    }
    let [layer5, layer4, layer3, layer2, layer1, layer0, default_flag] = flag_bytes;
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6640, crate::shader::lighting_slots::set_channels(e, crate::word_as(property), crate::word_as(default_flag), crate::word_as(layer0), crate::word_as(layer1), crate::word_as(layer2), crate::word_as(layer3), crate::word_as(layer4), crate::word_as(layer5), crate::word_as(0u32), crate::word_as(0u32), 0); words property, default_flag, layer0, layer1, layer2, layer3, layer4, layer5, 0u32, 0u32, 0u32);
    let geometry = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(mesh), 0u32)
    );
    let tangent_space = engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00b5_4b60,
        crate::geometry::tangent::create_tangent_space(e, crate::word_as(geometry))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0053_9f20,
        crate::dispatch::forward::tesland_forward_to_member_texturing_property_set(
            e,
            crate::word_as(Ptr::<()>::new(property)),
            crate::word_as(tangent_space)
        )
    );
    let shared = e
        .vcall(property, PROPERTY_SLOT_TANGENT_SPACE, &args![geometry])
        .u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_9ef0,
        crate::cell_refs::methods::tesland_call_member_geometry_data_set_shared(
            e,
            crate::word_as(Ptr::<()>::new(geometry)),
            crate::word_as(shared)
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
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(mesh), crate::word_as(0u32), crate::word_as(0u32)); words mesh, 0u32, 0u32);
}

fn build_world_list(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    all: u8,
    recurse: fn(&mut Engine, Ptr<TESWorldSpace>, u8) -> Ptr,
    fill: u32,
) -> Ptr {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(2u32)
        )
    ))
    .ptr::<TESWorldSpace>()
    .is_null()
        && all == 0
    {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(2u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        return recurse(e, parent.cast(), 0);
    }
    let list = Ptr::new(new_list(e));
    e.call(fill, &args![this, list]);
    if all == 0 {
        let handler = e.global::<u32>(DATA_HANDLER_POINTER);
        let mut node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(handler))
        )
        .addr();
        while node != 0 {
            let world = list_item(e, node);
            if world != 0
                && engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6390,
                    crate::game_update::cell_frame::world_parent_for(
                        e,
                        crate::word_as(world),
                        crate::word_as(2u32)
                    )
                ) == this.addr()
            {
                e.call(fill, &args![world, list]);
            }
            node = list_next(e, node);
        }
    }
    list
}

fn cell_centre_vector(e: &mut Engine, this: Ptr<TESObjectLAND>) -> Vec<u32> {
    let two_thousand = e.global::<f64>(F64_2048);
    let y = (x87_step(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_4080,
        crate::cell_refs::tesland::fn_00534080(e, crate::word_as(this))
    )) + two_thousand)
        .single();
    let x = (x87_step(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_4050,
        crate::cell_refs::tesland::fn_00534050(e, crate::word_as(this))
    )) + two_thousand)
        .single();
    ni_point3(e, x, y, 0.0)
}

fn cell_coordinate(e: &mut Engine, value: f32) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(value))
    ) >> 12
}

fn cell_key(e: &mut Engine, cell: u32) -> u32 {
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
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(crate::word_as::<i16>(x)), crate::word_as(crate::word_as::<i16>(y))); words crate::word_as::<i16>(x), crate::word_as::<i16>(y))
}

fn clear_weak_samples(e: &mut Engine, record: u32, threshold: f32) {
    let mut sum = 0.0f32;
    for sample in 0..9u32 {
        sum = sum_f32(sum, e.mem.f32(record + 0x20 + 4 * sample));
    }

    if (threshold as f64) > x87_div(f64::from(sum), e.global::<f64>(F64_NINE)) {
        for sample in 0..9u32 {
            e.mem.set_f32(record + 0x20 + 4 * sample, 0.0);
        }
    }
}

fn combine(e: &mut Engine, terms: [u32; 3], scalar: f32, slots: [u32; 3]) -> Vec<u32> {
    let [first, second, last] = terms;
    let [sum, scaled, total] = slots;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(first),
            crate::word_as(sum),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(sum),
            crate::word_as(scaled),
            crate::word_as(scalar)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(scaled),
            crate::word_as(total),
            crate::word_as(last)
        )
    );
    read_words(e, total, 3)
}

fn cast_object(e: &mut Engine, form: u32, target: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    )
}

pub(crate) fn element(e: &Engine, array: Ptr, index: u32) -> u32 {
    e.mem.u32(array.addr().wrapping_add(index.wrapping_mul(4)))
}

fn fill_grass_record(e: &mut Engine, record: u32, form: u32) -> f32 {
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_a550,
        crate::forms::methods::get_offset_11(e, crate::word_as(form))
    );
    e.mem.set_u32(record, name);
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    e.mem.set_u32(record + 4, id);
    let setting = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_ca40,
        crate::cell_refs::methods::tesland_query_setting_get_float_address(e)
    );
    e.mem.set_f32(record + 0x14, setting);
    let value = e.vcall(form, GRASS_SLOT_PARAMETER_AT_18, &args![]).f32();
    e.mem.set_f32(record + 0x18, value);
    let value = e.vcall(form, GRASS_SLOT_PARAMETER_AT_10, &args![]).f32();
    e.mem.set_f32(record + 0x10, value);
    let value = e.vcall(form, GRASS_SLOT_PARAMETER_AT_8, &args![]).f32();
    e.mem.set_f32(record + 8, value);
    let value = e.vcall(form, GRASS_SLOT_PARAMETER_AT_0C, &args![]).f32();
    e.mem.set_f32(record + 0xc, value);
    let value = e.vcall(form, GRASS_SLOT_BYTE_AT_1C, &args![]).u8();
    e.mem.set_u8(record + 0x1c, value);
    let value = e.vcall(form, GRASS_SLOT_BYTE_AT_1E, &args![]).u8();
    e.mem.set_u8(record + 0x1e, value);
    let value = e.vcall(form, GRASS_SLOT_BYTE_AT_1D, &args![]).u8();
    e.mem.set_u8(record + 0x1d, value);
    let fraction = e.vcall(form, GRASS_SLOT_PERCENT, &args![]).u8();
    crate::native::to_float(fraction as f64 / e.global::<f64>(F64_HUNDRED))
}

fn first_master_file(e: &mut Engine, file: u32) -> u32 {
    let mut node = file;
    while node != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3c70,
            crate::forms::inventory_updates::tesfile_get_p_thread_safe_parent(
                e,
                crate::word_as(node)
            )
        ))
        .u32()
            != 0
    {
        node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3c70,
            crate::forms::inventory_updates::tesfile_get_p_thread_safe_parent(
                e,
                crate::word_as(node)
            )
        ))
        .u32();
    }
    node
}

fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value as f64)
    ))
    .i32()
}

fn form_get_file(e: &mut Engine, form: u32, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(index))
    ))
    .ptr()
}

fn grass_entries(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    out: Ptr,
    count: u32,
    points: u32,
    list: u32,
) {
    let bytes = u32::try_from((count as u64 * 4).min(u32::MAX as u64)).unwrap();
    let sources = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(sources),
            crate::word_as(0u32),
            crate::word_as(count.wrapping_shl(2))
        )
    );
    let mut cursor = list;
    for i in 0..count {
        let slot = out.addr() + i * 0x44;
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(slot + 0x20),
                crate::word_as(0u32),
                0x24u32
            )
        );
        let old = e.mem.u32(slot);
        if old != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(old))
            );
        }
        e.mem.set_u32(slot, 0);
        if cursor == 0 {
            continue;
        }
        let mut entry = list_item(e, cursor);
        while entry == 0 {
            cursor = list_next(e, cursor);
            if cursor == 0 {
                break;
            }
            entry = list_item(e, cursor);
        }
        if entry == 0 {
            continue;
        }
        let region = e.mem.u32(entry);
        let form = e.vcall(region, 4, &args![]).u32();
        e.mem.set_u32(sources + i * 4, region);
        let old = e.mem.u32(slot);
        if old != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(old))
            );
        }
        let path = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x104u32)
        )
        .addr();
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_a550,
            crate::forms::methods::get_offset_11(e, crate::word_as(form))
        );
        e.call(SPRINTF_S, &args![path, 0x104u32, MESH_PATH_FORMAT, name]);
        e.mem.set_u32(slot, path);
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.mem.set_u32(slot + 4, form_id);
        for (offset, vtable_slot) in [(8u32, 0x1b0u32), (0xc, 0x1b8), (0x10, 0x1c0), (0x18, 0x1c8)]
        {
            let value = e.vcall(form, vtable_slot, &args![]).f32();
            e.mem.set_f32(slot + offset, value);
        }
        for (offset, vtable_slot) in [(0x1cu32, 0x1d0u32), (0x1d, 0x1d8), (0x1e, 0x1e0)] {
            let value = e.vcall(form, vtable_slot, &args![]).u8();
            e.mem.set_u8(slot + offset, value);
        }
        let setting = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_ca40,
            crate::cell_refs::methods::tesland_query_setting_get_float_address(e)
        );
        e.mem.set_f32(slot + 0x14, setting);
        cursor = list_next(e, cursor);
    }
    for sample in 0..9u32 {
        for i in 0..count {
            let region = e.mem.u32(sources + i * 4);
            let slot = out.addr() + i * 0x44;
            if region != 0 && e.mem.u32(slot + 4) != 0 {
                let weight = e
                    .vcall(region, 0x18, &args![points + sample * 12, this, 1u32])
                    .f32();
                e.mem.set_f32(slot + 0x20 + sample * 4, weight);
            }
        }
    }
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(sources))
    );
    let mut cursor = list;
    while cursor != 0 && list_item(e, cursor) != 0 {
        let entry = list_item(e, cursor);
        cursor = list_next(e, cursor);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_02f0,
        crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
    );
}

#[allow(clippy::too_many_arguments)]
fn grass_vertex(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    data: Ptr<LoadedLandData>,
    quadrant: u32,
    row: i32,
    column: i32,
    threshold: f32,
    maximum: i32,
) {
    let table_size = 16u32;
    let allocation = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(table_size * 4))
    )
    .addr();
    let table = allocation;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(table_size * 4)
        )
    );
    let key = row * 0x11 + column;
    let mut count = 0u32;
    let default_texture = e
        .mem
        .u32(data.addr() + LoadedLandData::pDefQuadTexture.off + 4 * quadrant);
    if default_texture != 0 {
        let mut position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(default_texture))
        );
        let mut used = 0i32;
        while position != 0 && count < table_size && used <= maximum {
            let element = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            let form = e.mem.u32(element);
            if form != 0 {
                used += 1;
                let record = new_grass_record(e);
                e.mem.set_u32(table + 4 * count, record);
                let fraction = fill_grass_record(e, record, form);
                for (sample, offset) in GRASS_SAMPLE_OFFSETS.iter().enumerate() {
                    let free = typed_call!(crate::cell_refs::FAMILY, 0x0053_a7a0, crate::cell_refs::world_terrain::default_opacity(e, this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(key + offset)); inline);
                    let value = if (threshold as f64) < free as f64 {
                        fraction
                    } else {
                        0.0
                    };
                    e.mem
                        .set_f32(record + 0x20 + 4 * u32::try_from(sample).unwrap(), value);
                }
                clear_weak_samples(e, record, threshold);
                count += 1;
            }
            position = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, position));
        }
    }
    for layer in 0..6u32 {
        let layers = layer_array(e, data, quadrant);
        let layer_texture = e.mem.u32(layers + 4 * layer);
        if layer_texture == 0 {
            continue;
        }
        let percent = percent_array(e, data, quadrant);
        if percent == 0 {
            continue;
        }
        let mut strong = false;
        for offset in GRASS_SAMPLE_OFFSETS {
            let row_pointer = percent_row(e, percent, (key + offset) as u32);
            if (e.mem.f32(row_pointer + 4 * layer) as f64) > e.global::<f64>(F64_TENTH) {
                strong = true;
                break;
            }
        }
        if !strong {
            continue;
        }
        let mut used = 0i32;
        let mut position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(layer_texture))
        );
        while position != 0 && count < table_size && used <= maximum {
            let element = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            let form = e.mem.u32(element);
            if form != 0 {
                let record = new_grass_record(e);
                e.mem.set_u32(table + 4 * count, record);
                used += 1;
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(record + 0x20),
                        crate::word_as(0u32),
                        0x24u32
                    )
                );
                let fraction = fill_grass_record(e, record, form);
                for (sample, offset) in GRASS_SAMPLE_OFFSETS.iter().enumerate() {
                    let row_pointer = percent_row(e, percent, (key + offset) as u32);
                    let opacity = e.mem.f32(row_pointer + 4 * layer);
                    let value = if (threshold as f64) < opacity as f64 {
                        fraction
                    } else {
                        0.0
                    };
                    e.mem
                        .set_f32(record + 0x20 + 4 * u32::try_from(sample).unwrap(), value);
                }
                clear_weak_samples(e, record, threshold);
                count += 1;
            }
            position = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, position));
        }
    }
    if e.mem.u32(table) != 0 {
        let map = data.addr() + GRASS_MAP_OFFSET + (quadrant << 4);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(e, crate::word_as(map), key as u32, crate::word_as(table))
        );
    } else {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(table))
        );
    }
}

fn has_vertex_arrays(e: &mut Engine, this: Ptr<TESObjectLAND>) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cb90,
        crate::game_update::tes_settings::held_word_set(e, crate::word_as(this))
    )
}

fn is_below(distance: f64, limit: f32) -> bool {
    distance < limit as f64
}

fn layer_array(e: &Engine, data: Ptr<LoadedLandData>, quadrant: u32) -> u32 {
    e.mem.u32(
        data.addr()
            .wrapping_add(LoadedLandData::pQuadTextureArray.off)
            .wrapping_add(4u32.wrapping_mul(quadrant)),
    )
}

fn list_add(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn list_remove(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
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

fn load_corner_chunk(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr, chunk: u32) {
    let is_min = chunk == CHUNK_MIN_COORDS;
    e.with_stack(8, |e, corner| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, corner));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(corner), crate::word_as(8u32)); registers file, corner, 8u32);
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        ) != 0)
        {
            swap_dword(e, corner.addr());
            swap_dword(e, corner.addr() + 4);
        }
        let (x_field, y_field, combine) = if is_min {
            (
                TESWorldSpace::MinimumCoords_x,
                TESWorldSpace::MinimumCoords_y,
                FLOAT_MIN,
            )
        } else {
            (
                TESWorldSpace::MaximumCoords_x,
                TESWorldSpace::MaximumCoords_y,
                FLOAT_MAX,
            )
        };
        let own = e.get(this, x_field);
        let read = e.mem.f32(corner.addr());
        let widened = e.call(combine, &args![own, read]).f32();
        e.set(this, x_field, widened);
        let own = e.get(this, y_field);
        let read = e.mem.f32(corner.addr() + 4);
        let widened = e.call(combine, &args![own, read]).f32();
        e.set(this, y_field, widened);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        ) {
            let data = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_8b00,
                crate::cell_refs::world_terrain::create_offset_data(
                    e,
                    crate::word_as(this),
                    crate::word_as(file)
                )
            )
            .addr();
            let (x_at, y_at) = if is_min { (4, 8) } else { (0xC, 0x10) };
            let x_bits = e.mem.u32(corner.addr());
            let y_bits = e.mem.u32(corner.addr() + 4);
            e.mem.set_u32(data + x_at, x_bits);
            e.mem.set_u32(data + y_at, y_bits);
        }
    });
}

pub(crate) fn loaded_data(e: &Engine, this: Ptr<TESObjectLAND>) -> Ptr<LoadedLandData> {
    e.get(this, TESObjectLAND::pLoadedData).cast()
}

fn log_unresolved(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    id: u32,
    message_named: u32,
    message_id: u32,
) {
    if e.call(EDITOR_ID_LENGTH, &args![this]).u32() != 0 {
        let name = e.vcall(this.addr(), SLOT_EDITOR_ID, &args![]).u32();
        e.call(LOG, &args![message_named, id, name]);
    } else {
        let own_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        e.call(LOG, &args![message_id, id, own_id]);
    }
}

fn map_get(e: &mut Engine, map: u32, key: u32) -> (bool, u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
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
    })
}

fn map_get_next(e: &mut Engine, map: u32, position: u32) -> (u32, u32, u32) {
    e.with_stack(12, |e, locals| {
        let at = locals.addr();
        e.mem.set_u32(at, position);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_7f20,
            crate::pathing::navmesh_info_map::map_step(
                e,
                crate::word_as(map),
                crate::word_as(at),
                crate::word_as(at + 4),
                crate::word_as(at + 8)
            )
        );
        (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8))
    })
}

fn new_grass_record(e: &mut Engine) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(GRASS_RECORD_SIZE))
    )
    .addr();
    let record = if memory != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_ca60,
            crate::cell_refs::lifecycle::tesland_construct(
                e,
                crate::word_as(Ptr::<()>::new(memory))
            )
        )
        .addr()
    } else {
        0
    };
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(record),
            crate::word_as(0u32),
            crate::word_as(GRASS_RECORD_SIZE)
        )
    );
    record
}

fn ni_point2(e: &mut Engine, x: f32, y: f32) -> Vec<u32> {
    construct_words(e, TERRAIN_NI_POINT2_CONSTRUCT, 8, &args![x, y])
}

fn offset_data_bounds(e: &mut Engine, data: Ptr<OffsetData>) -> (i32, i32, i32, i32) {
    let min_x = e.get(data, OffsetData::OffsetMinCoords_x);
    let min_x = float_to_int(e, min_x) >> 12;
    let min_y = e.get(data, OffsetData::OffsetMinCoords_y);
    let min_y = float_to_int(e, min_y) >> 12;
    let max_x = e.get(data, OffsetData::OffsetMaxCoords_x);
    let max_x = float_to_int(e, max_x) >> 12;
    let max_y = e.get(data, OffsetData::OffsetMaxCoords_y);
    let max_y = float_to_int(e, max_y) >> 12;
    (min_x, min_y, max_x, max_y)
}

fn offset_data_of_file(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> Ptr<OffsetData> {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_8a90,
        crate::cell_refs::world_terrain::find_file_offsets(
            e,
            crate::word_as(this),
            crate::word_as(file)
        )
    ))
    .ptr()
}

fn percent_array(e: &Engine, data: Ptr<LoadedLandData>, quadrant: u32) -> u32 {
    e.mem.u32(
        data.addr()
            .wrapping_add(LoadedLandData::ppPercentArrays.off)
            .wrapping_add(4u32.wrapping_mul(quadrant)),
    )
}

fn percent_row(e: &Engine, percent: u32, vertex: u32) -> u32 {
    e.mem.u32(percent.wrapping_add(4u32.wrapping_mul(vertex)))
}

fn resolve_form_reference(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    stored_id: u32,
    target: u32,
    message_named: u32,
    message_id: u32,
) -> u32 {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), stored_id);
        let file = form_get_file(e, this.addr(), 0xffff_ffff);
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
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let cast = cast_object(e, form, target);
        if cast == 0 {
            log_unresolved(e, this, id, message_named, message_id);
        }
        cast
    })
}

fn save_texture_name(e: &mut Engine, texture: u32, chunk: u32) {
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(texture))
    );
    let text = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56f0,
        crate::forms::tesform::add_chunk_array(
            e,
            crate::word_as(chunk),
            crate::word_as(text),
            crate::word_as(length + 1)
        )
    );
}

fn scoped<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(GUARD_SIZE, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(GUARD_TAG), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(line)); words guard, GUARD_TAG, 1u32, SOURCE_FILE, line);
        let result = body(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        result
    })
}

fn sum_f32(a: f32, b: f32) -> f32 {
    crate::native::to_float(a as f64 + b as f64)
}

fn texture_cast(e: &mut Engine, texture: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(texture),
            0u32,
            crate::word_as(RTTI_TES_LAND_TEXTURE),
            crate::word_as(RTTI_TES_TEXTURE),
            0u32
        )
    )
}

fn thread_safe_file(e: &mut Engine, file: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_39b0,
        crate::forms::file_records::tes_file_get_thread_safe_file(e, crate::word_as(file))
    ))
    .ptr()
}

#[allow(clippy::too_many_arguments)]
fn triangle_normal(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    info: Ptr<CoordData>,
    quadrant: i32,
    u: f32,
    v: f32,
    out_position: Ptr,
    out_normal: Ptr,
) {
    let odd = e.get(info, CoordData::OddBlock) != 0;
    let second = e.get(info, CoordData::SecondTriangle) != 0;
    let indices = [
        e.get(info, CoordData::TriangleVertex2),
        e.get(info, CoordData::TriangleVertex0),
        e.get(info, CoordData::TriangleVertex1),
    ];

    e.with_stack(12 * 14, |e, scratch| {
        let slot = |index: u32| scratch.addr() + 12 * index;
        let (a, b, c) = (slot(0), slot(1), slot(2));
        for vector in [a, b, c] {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        }
        for (vector, index) in [a, b, c].into_iter().zip(indices) {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4390, crate::cell_refs::tesland::fn_00534390(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(index), crate::word_as(vector)));
        }
        let one_minus_u = crate::native::to_float(1.0 - u as f64);
        let one_minus_v = crate::native::to_float(1.0 - v as f64);
        let scale = |e: &mut Engine, target: u32, scalar: f32, vector: u32| -> u32 {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_3760, crate::pathing::point::scaled(e, crate::word_as(target), crate::word_as(scalar), crate::word_as(vector))).addr()
        };
        let (t1, t2, t3) = (slot(3), slot(4), slot(5));
        let results = [slot(6), slot(7), slot(8)];
        let weighted = match (odd, second) {
            (false, false) => {

                let last = scale(e, t1, v, c);
                let second_term = scale(e, t2, u, a);
                let first = scale(e, t3, one_minus_u, b);
                combine(e, [first, second_term, last], one_minus_v, results)
            }
            (false, true) => {

                let last = scale(e, t1, one_minus_v, b);
                let second_term = scale(e, t2, u, c);
                let first = scale(e, t3, one_minus_u, a);
                combine(e, [first, second_term, last], v, results)
            }
            (true, false) => {

                let last = scale(e, t1, v, c);
                let second_term = scale(e, t2, u, b);
                let first = scale(e, t3, one_minus_u, a);
                combine(e, [first, second_term, last], one_minus_v, results)
            }
            (true, true) => {

                let last = scale(e, t1, one_minus_v, b);
                let second_term = scale(e, t2, u, a);
                let first = scale(e, t3, one_minus_u, c);
                combine(e, [first, second_term, last], v, results)
            }
        };
        write_words(e, out_position.addr(), &weighted);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(out_position)));

        let (edge_a, other_a, edge_b, other_b) = (slot(9), slot(10), slot(11), slot(12));
        for vector in [edge_a, other_a, edge_b, other_b] {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4240, crate::cell_refs::tesland::fn_00534240(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(indices[0]), crate::word_as(edge_a)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4240, crate::cell_refs::tesland::fn_00534240(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(indices[1]), crate::word_as(other_a)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(edge_a), crate::word_as(other_a)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4240, crate::cell_refs::tesland::fn_00534240(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(indices[0]), crate::word_as(edge_b)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4240, crate::cell_refs::tesland::fn_00534240(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(indices[2]), crate::word_as(other_b)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(edge_b), crate::word_as(other_b)));
        let target = Ptr::new(slot(13));
        let cross = if odd != second {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_d1a0, crate::cell_refs::world_terrain::ni_point3_unit_cross(e, Ptr::new(edge_a), target, Ptr::new(edge_b)); inline)
        } else {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_d1a0, crate::cell_refs::world_terrain::ni_point3_unit_cross(e, Ptr::new(edge_b), target, Ptr::new(edge_a)); inline)
        };
        copy_land_snapshot(e, cross.addr(), out_normal.addr(), 3);
    });
}

fn update_mesh_materials(e: &mut Engine, data: Ptr<LoadedLandData>, mesh: u32, quadrant: u32) {
    let node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(mesh), 0u32)
    );
    let geometry = if node == 0 {
        0
    } else {
        e.vcall(node, NODE_SLOT_AS_GEOMETRY, &args![]).u32()
    };
    if geometry == 0 {
        return;
    }
    let vertex_count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_6650,
        crate::forms::unplaced_members::member_fatigue(e, crate::word_as(geometry))
    );
    let positions = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ec60,
        crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(geometry))
    );
    let bound = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b10,
        crate::cell_refs::tesland::fn_00537b10(e, crate::word_as(geometry))
    );
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a7_ee30,
        crate::geometry::bound::compute_from_data(
            e,
            crate::word_as(bound),
            crate::word_as(vertex_count as u32),
            crate::word_as(positions)
        )
    );
    let geometry_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .addr();
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, crate::word_as(geometry_data), 0xfu32)
    );
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(3u32)
        )
    );
    let is_shader = if property == 0 {
        false
    } else {
        let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(property))
        ))
        .i32();
        kind >= 8
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(property))
            ))
            .i32()
                <= 0xc
    };
    let shader = if is_shader { property } else { 0 };
    if shader == 0 {
        return;
    }
    let geometry_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .addr();
    let locked = crate::forms::unplaced_a_005::read_word_24(e, geometry_data);
    let normals = e.get(data, LoadedLandData::ppNormals);
    let source = element(e, normals, quadrant);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(locked),
            crate::word_as(source),
            0xd8cu32
        )
    );
    let geometry_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .addr();
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a6_6a60,
        crate::geometry::lifecycle::set_normal_method(e, crate::word_as(geometry_data), 0u32)
    );
    e.vcall(shader, SHADER_PROPERTY_SLOT_UPDATE, &args![geometry]);

    let default_slot = data.addr() + LoadedLandData::pDefQuadTexture.off + 4 * quadrant;
    let texture = e.mem.u32(default_slot);
    let texture_set = if texture != 0
        && engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
        ) != 0
    {
        let set = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_2cf0,
            crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
                e,
                crate::word_as(set)
            )
        )
    } else {
        let default_texture = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_5ae0, crate::cell_refs::tesland::fn_00535ae0(e); registers ).u32();
        let set = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(default_texture))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_2cf0,
            crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
                e,
                crate::word_as(set)
            )
        )
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_8660,
        crate::shader::lighting_textures::load_set_at(
            e,
            crate::word_as(shader),
            0,
            crate::word_as(texture_set)
        )
    );
    let layers = layer_array(e, data, quadrant);
    for slot in 1..7u32 {
        let texture = e.mem.u32(layers + 4 * slot - 4);
        if texture != 0
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
            ) != 0
        {
            let set = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(texture))
            );
            let shader_set = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0059_2cf0,
                crate::forms::methods::bgs_texture_set_get_as_shader_texture_set(
                    e,
                    crate::word_as(set)
                )
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8660,
                crate::shader::lighting_textures::load_set_at(
                    e,
                    crate::word_as(shader),
                    crate::word_as(slot),
                    crate::word_as(shader_set)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_8660,
                crate::shader::lighting_textures::load_set_at(
                    e,
                    crate::word_as(shader),
                    crate::word_as(slot),
                    0
                )
            );
        }
    }

    let sources = [
        e.mem.u32(layers + 0x14),
        e.mem.u32(layers + 0x10),
        e.mem.u32(layers + 0xc),
        e.mem.u32(layers + 8),
        e.mem.u32(layers + 4),
        e.mem.u32(layers),
        e.mem.u32(default_slot),
    ];
    let mut flag_bytes = [0u32; 7];
    for (flag_byte, source) in flag_bytes.iter_mut().zip(sources) {
        *flag_byte = if source == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0054_1590,
                crate::forms::fallout_shared::byte_1f(e, crate::word_as(source))
            ) as u32
        };
    }
    let [layer5, layer4, layer3, layer2, layer1, layer0, default_flag] = flag_bytes;
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6640, crate::shader::lighting_slots::set_channels(e, crate::word_as(shader), crate::word_as(default_flag), crate::word_as(layer0), crate::word_as(layer1), crate::word_as(layer2), crate::word_as(layer3), crate::word_as(layer4), crate::word_as(layer5), crate::word_as(0u32), crate::word_as(0u32), 0); words shader, default_flag, layer0, layer1, layer2, layer3, layer4, layer5, 0u32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_a000,
        crate::shader::pass_list::free_lists(e, crate::word_as(shader))
    );
}

fn with_cell_centre<R>(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    body: impl FnOnce(&mut Engine, Ptr) -> R,
) -> R {
    e.with_stack(12, |e, vector| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        let words = cell_centre_vector(e, this);
        write_words(e, vector.addr(), &words);
        body(e, vector)
    })
}

fn with_coord_data<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, Ptr<CoordData>) -> R) -> R {
    e.with_stack(COORD_DATA_SIZE, |e, info| {
        {
            let parameters = args![info];
            e.inline_helper().call(0x0053_a510, &parameters).ptr::<()>()
        };
        body(e, info.cast())
    })
}

fn within_limit(
    e: &mut Engine,
    cell: Ptr,
    centre: Ptr,
    radius: f32,
    second_centre: Ptr,
    second_radius: f32,
) -> bool {
    let no_limit = e.global::<f64>(DOUBLE_FLOAT_MAX);
    if radius as f64 != no_limit {
        let distance = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_fb70, crate::cell_refs::cell_members::distance_to_square(e, crate::word_as(cell), crate::word_as(centre)); registers cell, centre).f64();
        if !is_below(distance, radius) {
            return false;
        }
    }
    if second_radius as f64 != no_limit {
        let distance = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_fb70, crate::cell_refs::cell_members::distance_to_square(e, crate::word_as(cell), crate::word_as(second_centre)); registers cell, second_centre)
            .f64();
        if !is_below(distance, second_radius) {
            return false;
        }
    }
    true
}

// Typed from 00539960
pub fn build_quadrant_materials(e: &mut Engine, this: Ptr<TESObjectLAND>) -> bool {
    scoped(e, 0xca4, |e| {
        let data = loaded_data(e, this);
        if data.is_null() {
            return false;
        }
        let meshes = e.get(data, LoadedLandData::ppMesh);
        if meshes.is_null() || element(e, meshes, 0) == 0 {
            return false;
        }
        let white = ni_color(e, 1.0, 1.0, 1.0, 0.0);
        if e.get(this, TESObjectLAND::Data) & FLAG_COLORS == 0 {
            let colors = e.get(data, LoadedLandData::ppColorsA);
            for quadrant in 0..QUADRANTS {
                for row in 0..0x11 {
                    for column in 0..0x11 {
                        let at = element(e, colors, quadrant) + (row * 0x11 + column) * 0x10;
                        write_words(e, at, &white);
                    }
                }
            }
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_94c0, crate::cell_refs::tesland::fn_005394c0(e, crate::word_as(this), true); words this, true);
        for quadrant in 0..QUADRANTS {
            build_quadrant_material(e, data, meshes, quadrant);
        }
        true
    })
}

// Typed from 0053a090
pub fn update_mesh(e: &mut Engine, this: Ptr<TESObjectLAND>, update_materials: u8, _unused_1: u32) {
    let data = loaded_data(e, this);
    if e.get(data, LoadedLandData::ppMesh).is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_9500,
            crate::cell_refs::tesland::fn_00539500(e, crate::word_as(this), 0u32)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_74f0,
            crate::cell_refs::tesland::fn_005374f0(e, crate::word_as(this))
        );
        return;
    }
    for quadrant in 0..4i32 {
        let mesh = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_5af0,
            crate::cell_refs::tesland::fn_00535af0(
                e,
                crate::word_as(this),
                crate::word_as(quadrant)
            )
        );
        if mesh == 0 {
            continue;
        }
        if update_materials != 0 {
            update_mesh_materials(e, data, mesh, crate::word_as::<u32>(quadrant));
        }
        e.with_stack(12, |e, update_data| {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update_data), 0.0f32, 0u8, 0u8); words update_data, 0.0f32, 0u32, 0u32);
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(mesh), crate::word_as(update_data)));
        });
        if update_materials != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(mesh))
            );
        }
    }
    if update_materials != 0 {
        let loader = e.global::<u32>(EXTERIOR_LOADER);
        let flag = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8790,
            crate::cell_refs::fields::exteriorcellloader_read_u8_at_60(e, crate::word_as(loader))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_fa40, crate::cell_refs::world_terrain::build_border(e, crate::word_as(this), crate::word_as(flag as u32)); words this, flag as u32);
    }
}

// Typed from 0053a5e0
pub fn texture_at_position(e: &mut Engine, this: Ptr<TESObjectLAND>, position: Ptr) -> u32 {
    e.with_stack(COORD_DATA_SIZE, |e, info| {
        {let parameters=args![info]; e.inline_helper().call(0x0053_a510,&parameters).ptr::<()>()};
        if typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, this, info.cast(), position, true); inline) {
            let quadrant = e.mem.u8(info.addr() + CoordData::Quadrant.off);
            let vertex = e.mem.u16(info.addr() + CoordData::NearestVertex.off);
            typed_call!(crate::cell_refs::FAMILY, 0x0053_a630, crate::cell_refs::world_terrain::dominant_texture(e, this, quadrant, vertex); inline)
        } else {
            0
        }
    })
}

// Typed from 0053a630
pub fn dominant_texture(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    quadrant: u8,
    vertex: u16,
) -> u32 {
    if quadrant >= 4 || vertex >= 0x121 {
        return 0;
    }
    let mut highest = e.global::<f32>(LOWEST_F32);
    let mut best = 0u16;
    for layer in 0..6u16 {
        let opacity = typed_call!(crate::cell_refs::FAMILY, 0x0053_a830, crate::cell_refs::world_terrain::layer_opacity(e, this, quadrant, vertex, layer); inline);
        if highest < opacity {
            best = layer;
            highest = opacity;
        }
    }
    if best == 0 {
        {
            let parameters = args![this, quadrant];
            e.inline_helper().call(0x0053_a5a0, &parameters).u32()
        }
    } else {
        {
            let parameters = args![this, quadrant, best - 1];
            e.inline_helper().call(0x0053_a700, &parameters).u32()
        }
    }
}

// Typed from 0053a7a0
pub fn default_opacity(e: &mut Engine, this: Ptr<TESObjectLAND>, quadrant: u8, vertex: u16) -> f32 {
    let mut sum = 0.0f32;
    let data = loaded_data(e, this);
    if quadrant < 4 && vertex < 0x121 && !data.is_null() {
        let percent = percent_array(e, data, crate::word_as::<u32>(quadrant));
        if percent != 0 {
            let row = percent_row(e, percent, vertex as u32);
            for layer in 0..6u32 {
                sum = sum_f32(sum, e.mem.f32(row + 4 * layer));
            }
        }
    }
    crate::native::to_float(1.0 - sum as f64)
}

// Typed from 0053a830
pub fn layer_opacity(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    quadrant: u8,
    vertex: u16,
    layer: u16,
) -> f32 {
    let data = loaded_data(e, this);
    if quadrant < 4 && vertex < 0x121 && layer < 6 && !data.is_null() {
        let percent = percent_array(e, data, crate::word_as::<u32>(quadrant));
        if percent != 0 {
            let row = percent_row(e, percent, vertex as u32);
            return x87_quiet(e.mem.f32(row + 4 * layer as u32));
        }
    }
    0.0
}

// Typed from 0053a8a0
pub fn set_layer_opacity(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    quadrant: u8,
    vertex: u16,
    layer: u16,
    opacity: f32,
) {
    let data = loaded_data(e, this);
    if quadrant >= 4 || vertex >= 0x121 || layer >= 6 || data.is_null() {
        return;
    }
    let percent = percent_array(e, data, crate::word_as::<u32>(quadrant));
    if opacity as f64 > e.global::<f64>(F64_ZERO) {
        let row = percent_row(e, percent, vertex as u32);
        e.mem.set_f32(row + 4 * layer as u32, opacity);
    } else if percent != 0 {
        let row = percent_row(e, percent, vertex as u32);
        e.mem.set_f32(row + 4 * layer as u32, 0.0);
    }
}

// Typed from 0053a940
pub fn discard_weak_layers(e: &mut Engine, this: Ptr<TESObjectLAND>) {
    let data = loaded_data(e, this);
    if data.is_null() {
        return;
    }
    for quadrant in 0..4u32 {
        let layers = layer_array(e, data, quadrant);
        for layer in 0..6u32 {
            if e.mem.u32(layers + 4 * layer) == 0 {
                continue;
            }
            let total = typed_call!(crate::cell_refs::FAMILY, 0x0053_ae30, crate::cell_refs::world_terrain::total_layer_opacity(e, this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(layer)); inline);
            let share = crate::native::to_float(total as f64 / e.global::<f64>(F64_289));
            if (share as f64) < e.global::<f64>(F64_THOUSANDTH) {
                e.mem.set_u32(layers + 4 * layer, 0);
            }
        }
        let mut count = 6u32;
        let mut index = 0u32;
        while index < count {
            while e.mem.u32(layers + 4 * index) == 0 && index < count {
                typed_call!(crate::cell_refs::FAMILY, 0x0053_abb0, crate::cell_refs::world_terrain::remove_texture_layer(e, this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(index)); inline);
                count -= 1;
            }
            index += 1;
        }
        let size = count * 4 + 4;
        let sums = engine_core::typed_call!(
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
                crate::word_as(sums),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
        for vertex in 0..QUADRANT_VERTICES {
            let mut row_sum = 0.0f32;
            for layer in 0..count {
                let opacity = typed_call!(crate::cell_refs::FAMILY, 0x0053_a830, crate::cell_refs::world_terrain::layer_opacity(e, this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(vertex), crate::word_as::<u16>(layer)); inline);
                let total = sum_f32(e.mem.f32(sums + 4 * layer), opacity);
                e.mem.set_f32(sums + 4 * layer, total);
                row_sum = sum_f32(row_sum, opacity);
            }
            if (row_sum as f64) < e.global::<f64>(F64_ONE) {
                let share = x87_sub(1.0, f64::from(row_sum));
                let rest = x87_add(share, x87_m32(e.mem.u32(sums + 4 * count)));
                e.mem.set_u32(sums + 4 * count, x87_store32(rest));
            }
        }
        let mut best = None;
        let mut highest = e.mem.f32(sums + 4 * count);
        for layer in 0..count {
            let total = e.mem.f32(sums + 4 * layer);
            if highest < total {
                highest = total;
                best = Some(layer);
            }
        }
        if let Some(layer) = best {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_ace0, crate::cell_refs::world_terrain::swap_default_texture(e, this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(layer)); inline);
        }
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(sums))
        );
    }
}

// Typed from 0053abb0
pub fn remove_texture_layer(e: &mut Engine, this: Ptr<TESObjectLAND>, quadrant: u8, layer: u16) {
    let data = loaded_data(e, this);
    if quadrant >= 4 || layer >= 6 || data.is_null() {
        return;
    }
    let layers = layer_array(e, data, crate::word_as::<u32>(quadrant));
    for index in layer as u32..5 {
        let next = e.mem.u32(layers + 4 * index + 4);
        e.mem.set_u32(layers + 4 * index, next);
    }
    e.mem.set_u32(layers + 0x14, 0);
    let percent = percent_array(e, data, crate::word_as::<u32>(quadrant));
    if percent == 0 {
        return;
    }
    for vertex in 0..QUADRANT_VERTICES {
        let row = percent_row(e, percent, vertex);
        for index in layer as u32..5 {
            let next = e.mem.f32(row + 4 * index + 4);
            e.mem.set_f32(row + 4 * index, next);
        }
        e.mem.set_f32(row + 0x14, 0.0);
    }
}

// Typed from 0053ace0
pub fn swap_default_texture(e: &mut Engine, this: Ptr<TESObjectLAND>, quadrant: u8, layer: u16) {
    let data = loaded_data(e, this);
    if quadrant >= 4 || layer >= 6 || data.is_null() {
        return;
    }
    let layers = layer_array(e, data, crate::word_as::<u32>(quadrant));
    let layer_texture = e.mem.u32(layers + 4 * layer as u32);
    let default_slot =
        data.addr() + LoadedLandData::pDefQuadTexture.off + 4 * crate::word_as::<u32>(quadrant);
    let default_texture = e.mem.u32(default_slot);
    e.mem.set_u32(default_slot, layer_texture);
    e.mem.set_u32(layers + 4 * layer as u32, default_texture);
    let percent = percent_array(e, data, crate::word_as::<u32>(quadrant));
    if percent == 0 {
        return;
    }
    for vertex in 0..QUADRANT_VERTICES {
        let mut sum = 0.0f32;
        for index in 0..6u16 {
            let opacity = typed_call!(crate::cell_refs::FAMILY, 0x0053_a830, crate::cell_refs::world_terrain::layer_opacity(e, this, quadrant, crate::word_as::<u16>(vertex), index); inline);
            sum = sum_f32(opacity, sum);
        }
        let mut rest = crate::native::to_float(1.0 - sum as f64);
        if (rest as f64) < e.global::<f64>(F64_ZERO) {
            rest = 0.0;
        }
        let row = percent_row(e, percent, vertex);
        e.mem.set_f32(row + 4 * layer as u32, rest);
    }
}

// Typed from 0053ae30
pub fn total_layer_opacity(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    quadrant: u8,
    layer: u16,
) -> f32 {
    let mut total = 0.0f32;
    if quadrant < 4 && layer < 6 && {
        let parameters = args![this, quadrant, layer];
        e.inline_helper().call(0x0053_a700, &parameters).u32()
    } != 0
    {
        for vertex in 0..QUADRANT_VERTICES {
            let opacity = typed_call!(crate::cell_refs::FAMILY, 0x0053_a830, crate::cell_refs::world_terrain::layer_opacity(e, this, quadrant, crate::word_as::<u16>(vertex), layer); inline);
            total = sum_f32(opacity, total);
        }
    }
    total
}

// Typed from 0053aeb0
pub fn merge_texture_layers(e: &mut Engine, this: Ptr<TESObjectLAND>) {
    for quadrant in 0..4u32 {
        let default_texture = {
            let parameters = args![this, crate::word_as::<u8>(quadrant)];
            e.inline_helper().call(0x0053_a5a0, &parameters).u32()
        };
        let default_cast = texture_cast(e, default_texture);
        e.with_stack(0x484, |e, totals| {
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(totals), crate::word_as(0u32), 0x484u32));
            let data = loaded_data(e, this);
            let percent = percent_array(e, data, quadrant);
            for layer in 0..6u32 {
                let texture = {let parameters=args![this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(layer)]; e.inline_helper().call(0x0053_a700,&parameters).u32()};
                let layer_cast = texture_cast(e, texture);
                if layer_cast != 0 {
                    for other in 0..6u32 {
                        if layer == other {
                            continue;
                        }
                        let other_texture = {let parameters=args![this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(other)]; e.inline_helper().call(0x0053_a700,&parameters).u32()};
                        let other_cast = texture_cast(e, other_texture);
                        if other_cast == 0 {
                            continue;
                        }
                        if engine_core::typed_call!(crate::forms::FAMILY, 0x0048_e4f0, crate::forms::methods::testexture_compare_component(e, crate::word_as(layer_cast), crate::word_as(other_cast)))
                        {
                            continue;
                        }
                        for vertex in 0..QUADRANT_VERTICES {
                            let row = percent_row(e, percent, vertex);
                            let merged =
                                sum_f32(e.mem.f32(row + 4 * layer), e.mem.f32(row + 4 * other));
                            e.mem.set_f32(row + 4 * layer, merged);
                            e.mem.set_f32(row + 4 * other, 0.0);
                        }
                        {let parameters=args![this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(other), 0]; e.inline_helper().call(0x0053_a760,&parameters);};
                    }
                    if default_cast != 0
                        && !engine_core::typed_call!(crate::forms::FAMILY, 0x0048_e4f0, crate::forms::methods::testexture_compare_component(e, crate::word_as(layer_cast), crate::word_as(default_cast)))
                    {
                        for vertex in 0..QUADRANT_VERTICES {
                            let row = percent_row(e, percent, vertex);
                            e.mem.set_f32(row + 4 * layer, 0.0);
                        }
                        {let parameters=args![this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(layer), 0]; e.inline_helper().call(0x0053_a760,&parameters);};
                    }
                }
                for vertex in 0..QUADRANT_VERTICES {
                    let row = percent_row(e, percent, vertex);
                    let total = sum_f32(
                        e.mem.f32(totals.addr() + 4 * vertex),
                        e.mem.f32(row + 4 * layer),
                    );
                    e.mem.set_f32(totals.addr() + 4 * vertex, total);
                }
            }
            let layers = layer_array(e, data, quadrant);
            let mut count = 6u32;
            let mut index = 0u32;
            while index < count {
                while e.mem.u32(layers + 4 * index) == 0 && index < count {
                    typed_call!(crate::cell_refs::FAMILY, 0x0053_abb0, crate::cell_refs::world_terrain::remove_texture_layer(e, this, crate::word_as::<u8>(quadrant), crate::word_as::<u16>(index)); inline);
                    count -= 1;
                }
                index += 1;
            }
            for vertex in 0..QUADRANT_VERTICES {
                let row = percent_row(e, percent, vertex);
                let mut sum = 0.0f32;
                for slot in (1..=6u32).rev() {


                    let lower = e.mem.u32(row + 4 * (slot - 1));
                    e.mem.set_u32(row + 4 * slot, x87_quiet_bits(lower));
                    sum = sum_f32(sum, e.mem.f32(row + 4 * slot));
                }
                let rest = crate::native::to_float(1.0 - sum as f64);
                let at_least_zero = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(rest)));
                let share = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, 1.0f32, crate::word_as(at_least_zero)));
                e.mem.set_f32(row, share);
                if (e.mem.f32(totals.addr() + 4 * vertex) as f64) > e.global::<f64>(F64_ONE) {
                    for slot in (1..=6u32).rev() {
                        let scaled = e.mem.f32(row + 4 * slot) as f64 / sum as f64;
                        e.mem.set_f32(row + 4 * slot, crate::native::to_float(scaled));
                    }
                }
            }
        });
    }
}

// Typed from 0053b450
pub fn vertex_world_position(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    out: Ptr,
    quadrant: u8,
    vertex: u16,
    cell_x: Ptr,
    cell_y: Ptr,
) -> Ptr {
    e.with_stack(12, |e, local| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
        let mut x: f32 = e.global(F32_4096);
        let mut y: f32 = e.global(F32_4096);
        let column = if cell_x.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_3fd0,
                crate::cell_refs::tesland::fn_00533fd0(e, crate::word_as(this))
            )
        } else {
            e.mem.i32(cell_x.addr())
        };
        x = crate::native::to_float(column as f64 * x as f64);
        let row = if cell_y.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_4010,
                crate::cell_refs::tesland::fn_00534010(e, crate::word_as(this))
            )
        } else {
            e.mem.i32(cell_y.addr())
        };
        y = crate::native::to_float(row as f64 * y as f64);
        let right = if quadrant & 1 != 0 { 0x800 } else { 0 };
        x = sum_f32(right as f32, x);
        let upper = if quadrant & 2 != 0 { 0x800 } else { 0 };
        y = sum_f32(upper as f32, y);
        x = sum_f32((((vertex as i32) % 0x11) << 7) as f32, x);
        y = sum_f32((((vertex as i32) / 0x11) << 7) as f32, y);
        e.mem.set_f32(out.addr(), x);
        e.mem.set_f32(out.addr() + 4, y);
        e.mem.set_f32(out.addr() + 8, 0.0);
        out
    })
}

// Typed from 0053b550
pub fn get_coord_data(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    out: Ptr<CoordData>,
    position: Ptr,
    recurse: bool,
) -> bool {
    let cell_size = e.global::<f64>(F64_4096);
    let corner_x = crate::native::to_float(
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_3fd0,
            crate::cell_refs::tesland::fn_00533fd0(e, crate::word_as(this))
        ) as f64
            * cell_size,
    );
    let corner_y = crate::native::to_float(
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_4010,
            crate::cell_refs::tesland::fn_00534010(e, crate::word_as(this))
        ) as f64
            * cell_size,
    );
    let data = loaded_data(e, this);
    if data.is_null() {
        return false;
    }
    if e.get(data, LoadedLandData::ppVertices).is_null()
        && e.get(data, LoadedLandData::ppMesh).is_null()
    {
        return false;
    }
    let x = e.mem.f32(position.addr());
    let y = e.mem.f32(position.addr() + 4);
    if corner_x > x {
        return false;
    }
    if x > crate::native::to_float(corner_x as f64 + cell_size) {
        return false;
    }
    if corner_y > y {
        return false;
    }
    if y > crate::native::to_float(corner_y as f64 + cell_size) {
        return false;
    }
    let cell_offset_x = crate::native::to_float(x as f64 - corner_x as f64);
    e.set(out, CoordData::CellOffsetX, cell_offset_x);
    let cell_offset_y = crate::native::to_float(y as f64 - corner_y as f64);
    e.set(out, CoordData::CellOffsetY, cell_offset_y);
    let two_thousand = e.global::<f64>(F64_2048);
    let column = block_index(cell_offset_x, two_thousand, 2048);
    e.set(out, CoordData::QuadrantColumn, column);
    let row = block_index(cell_offset_y, two_thousand, 2048);
    e.set(out, CoordData::QuadrantRow, row);
    let quadrant = column.wrapping_add(row.wrapping_mul(2));
    e.set(out, CoordData::Quadrant, quadrant);
    let quadrant_x = crate::native::to_float(column.wrapping_shl(11) as f64 + corner_x as f64);
    let quadrant_y = crate::native::to_float(row.wrapping_shl(11) as f64 + corner_y as f64);
    let quadrant_offset_x = crate::native::to_float(x as f64 - quadrant_x as f64);
    e.set(out, CoordData::QuadrantOffsetX, quadrant_offset_x);
    let quadrant_offset_y = crate::native::to_float(y as f64 - quadrant_y as f64);
    e.set(out, CoordData::QuadrantOffsetY, quadrant_offset_y);
    with_cell_centre(e, this, |e, centre| {
        let block_size = e.global::<f64>(F64_128);
        let block_column = block_index(quadrant_offset_x, block_size, 128);
        e.set(out, CoordData::BlockColumn, block_column);
        let block_row = block_index(quadrant_offset_y, block_size, 128);
        e.set(out, CoordData::BlockRow, block_row);
        let block_x =
            crate::native::to_float(block_column.wrapping_shl(7) as f64 + quadrant_x as f64);
        let block_y = crate::native::to_float(block_row.wrapping_shl(7) as f64 + quadrant_y as f64);
        let block_offset_x = crate::native::to_float(x as f64 - block_x as f64);
        e.set(out, CoordData::BlockOffsetX, block_offset_x);
        let block_offset_y = crate::native::to_float(y as f64 - block_y as f64);
        e.set(out, CoordData::BlockOffsetY, block_offset_y);
        e.set(out, CoordData::QuadrantCopy, quadrant);
        let first = block_row.wrapping_mul(0x11).wrapping_add(block_column);
        let next_row = block_row
            .wrapping_add(1)
            .wrapping_mul(0x11)
            .wrapping_add(block_column);
        if block_column.wrapping_add(block_row) % 2 == 0 {
            e.set(out, CoordData::OddBlock, 0u8);
            e.set(out, CoordData::TriangleVertex0, first);
            e.set(out, CoordData::TriangleVertex1, next_row.wrapping_add(1));
            if block_offset_y < block_offset_x {
                e.set(out, CoordData::TriangleVertex2, first.wrapping_add(1));
                e.set(out, CoordData::SecondTriangle, 0u8);
            } else {
                e.set(out, CoordData::TriangleVertex2, next_row);
                e.set(out, CoordData::SecondTriangle, 1u8);
            }
        } else {
            e.set(out, CoordData::OddBlock, 1u8);
            e.set(out, CoordData::TriangleVertex0, first.wrapping_add(1));
            e.set(out, CoordData::TriangleVertex1, next_row);

            let offset_sum = x87_add(f64::from(block_offset_x), f64::from(block_offset_y));
            if offset_sum > e.global::<f64>(F64_128) {
                e.set(out, CoordData::TriangleVertex2, next_row.wrapping_add(1));
                e.set(out, CoordData::SecondTriangle, 1u8);
            } else {
                e.set(out, CoordData::TriangleVertex2, first);
                e.set(out, CoordData::SecondTriangle, 0u8);
            }
        }
        let on_grid = x87_truncate(x as f64) % 128 == 0 && x87_truncate(y as f64) % 128 == 0;
        if on_grid {
            let rows = x87_truncate(quadrant_offset_y as f64) / 128;
            let columns = x87_truncate(quadrant_offset_x as f64) / 128;
            let index = rows.wrapping_mul(0x11).wrapping_add(columns);
            let vertex = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, index as f32)
            );
            e.set(out, CoordData::NearestVertex, vertex);
        } else {
            let mut nearest_distance = 0.0f32;
            let mut nearest = 0u32;
            e.with_stack(8, |e, target| {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(
                        e,
                        crate::word_as(target),
                        crate::word_as(x87_quiet(x)),
                        crate::word_as(x87_quiet(y))
                    )
                );
                for candidate in 0..3u32 {
                    let index = e
                        .mem
                        .i32(out.addr() + CoordData::TriangleVertex2.off + 4 * candidate);
                    let distance = e.with_stack(12, |e, vertex| {
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vertex));
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0053_4240,
                            crate::cell_refs::tesland::fn_00534240(
                                e,
                                crate::word_as(this),
                                crate::word_as::<u32>(quadrant),
                                crate::word_as(index),
                                crate::word_as(vertex)
                            )
                        );
                        let vertex_x = e.mem.f32(vertex.addr());
                        let vertex_y = e.mem.f32(vertex.addr() + 4);
                        let centre_x = e.mem.f32(centre.addr());
                        let centre_y = e.mem.f32(centre.addr() + 4);
                        let point_y = sum_f32(centre_y, vertex_y);
                        let point_x = sum_f32(centre_x, vertex_x);
                        e.with_stack(8, |e, point| {
                            e.with_stack(8, |e, difference| {
                                engine_core::typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x0045_2dc0,
                                    crate::dispatch::math::point2_new(
                                        e,
                                        crate::word_as(point),
                                        crate::word_as(point_x),
                                        crate::word_as(point_y)
                                    )
                                );
                                engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x004e_8880,
                                    crate::cell_refs::reference_updates::teswater_get_offset_2(
                                        e,
                                        crate::word_as(point),
                                        crate::word_as(difference),
                                        crate::word_as(target)
                                    )
                                );
                                engine_core::typed_call!(
                                    crate::pathing::FAMILY,
                                    0x0058_9850,
                                    crate::pathing::point::length_2d(e, crate::word_as(difference))
                                )
                            })
                        })
                    });
                    if candidate == 0 || distance < nearest_distance {
                        nearest = candidate;
                        nearest_distance = distance;
                    }
                }
            });
            let vertex = e
                .mem
                .i32(out.addr() + CoordData::TriangleVertex2.off + 4 * nearest);
            e.set(out, CoordData::NearestVertex, vertex);
        }
        let nearest_vertex = e.get(out, CoordData::NearestVertex);
        e.with_stack(12, |e, vertex| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vertex));
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_4240,
                crate::cell_refs::tesland::fn_00534240(
                    e,
                    crate::word_as(this),
                    crate::word_as::<u32>(quadrant),
                    crate::word_as(nearest_vertex),
                    crate::word_as(vertex)
                )
            );
            e.with_stack(12, |e, sum| {
                let result = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(centre),
                        crate::word_as(sum),
                        crate::word_as(vertex)
                    )
                )
                .addr();
                copy_land_snapshot(e, result, out.addr() + CoordData::VertexPositionX.off, 3);
            });
        });
        true
    });
    if recurse {
        let vertex_position = out.addr() + CoordData::VertexPositionX.off;
        return typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, this, out, Ptr::new(vertex_position), false); inline);
    }
    true
}

// Typed from 0053bc10
pub fn build_grass_records(e: &mut Engine, this: Ptr<TESObjectLAND>) -> bool {
    let data = loaded_data(e, this);
    if data.is_null() {
        return false;
    }
    let setting = e
        .call(SETTING_GET_FLOAT_ADDRESS, &args![GRASS_SETTING_THRESHOLD])
        .u32();
    let mut threshold = e.mem.f32(setting);
    if threshold < 0.0 {
        threshold = 0.0;
    }
    if threshold as f64 > e.global::<f64>(F64_ONE) {
        threshold = crate::native::to_float(e.global::<f64>(F64_POINT_NINE));
    }
    let setting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GRASS_SETTING_MAXIMUM))
    );
    let maximum = e.mem.i32(setting);
    let setting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GRASS_SETTING_STEP))
    );
    let step = e.mem.i32(setting);
    e.mem.set_i32(GRASS_STEP, step);
    if !matches!(step, 1 | 2 | 4 | 8) {
        e.mem.set_i32(GRASS_STEP, 2);
    }
    for quadrant in 0..4u32 {
        let step = e.mem.i32(GRASS_STEP);
        let mut column = step;
        while column < 0x10 {
            let mut row = e.mem.i32(GRASS_STEP);
            while row < 0x10 {
                grass_vertex(e, this, data, quadrant, row, column, threshold, maximum);
                row += e.mem.i32(GRASS_STEP) * 2;
            }
            column += e.mem.i32(GRASS_STEP) * 2;
        }
    }
    true
}

// Typed from 0053ca80
pub fn lookup_grass_record(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    quadrant: i32,
    key: i32,
) -> u32 {
    let data = loaded_data(e, this);
    if data.is_null() || quadrant >= 4 || key + 0x12 >= 0x121 || key - 0x12 < 0 {
        return 0;
    }
    e.with_stack(4, |e, found| {
        let map = data.addr() + GRASS_MAP_OFFSET + ((crate::word_as::<u32>(quadrant)) << 4);
        if (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                key as u32,
                crate::word_as(found)
            )
        ) != 0)
        {
            e.mem.u32(found.addr())
        } else {
            0
        }
    })
}

// Typed from 0053caf0
pub fn vertex_position_and_normal(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    info: Ptr<CoordData>,
    out_position: Ptr,
    out_normal: Ptr,
) -> bool {
    let quadrant = e.get(info, CoordData::Quadrant);
    let nearest = e.get(info, CoordData::NearestVertex);
    e.with_stack(12, |e, vertex| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vertex));
        e.with_stack(12, |e, grid| {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_b450, crate::cell_refs::world_terrain::vertex_world_position(e,
                this,
                grid,
                crate::word_as::<u8>(quadrant),
                crate::word_as::<u16>(nearest),
                Ptr::NULL,
                Ptr::NULL); inline);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4240, crate::cell_refs::tesland::fn_00534240(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(nearest), crate::word_as(vertex)));
            e.with_stack(12, |e, centre| {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, centre));
                let words = cell_centre_vector(e, this);
                write_words(e, centre.addr(), &words);
                e.with_stack(12, |e, position| {
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(vertex), crate::word_as(position), crate::word_as(centre)));
                    e.mem.set_u32(position.addr() + 8, 0);
                    let same = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_90c0, crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(e, crate::word_as(position), crate::word_as(grid)));
                    if same {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4390, crate::cell_refs::tesland::fn_00534390(e, crate::word_as(this), crate::word_as::<u32>(quadrant), crate::word_as(nearest), crate::word_as(out_position)));
                        copy_land_snapshot(e, out_position.addr(), out_normal.addr(), 3);
                        return;
                    }
                    let grid_x = e.mem.f32(grid.addr());
                    let grid_y = e.mem.f32(grid.addr() + 4);
                    let block: f32 = e.global(F32_128);
                    let u = (x87_step(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1520, crate::forms::inventory_updates::globalfunc_query_crt_fmod(e, crate::word_as(grid_x), crate::word_as(block)))).f32() as f64) / e.global::<f64>(F64_128)).single();
                    let v = (x87_step(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1520, crate::forms::inventory_updates::globalfunc_query_crt_fmod(e, crate::word_as(grid_y), crate::word_as(block)))).f32() as f64) / e.global::<f64>(F64_128)).single();
                    triangle_normal(e, this, info, quadrant, u, v, out_position, out_normal);
                });
            });
        });
    });
    true
}

// Typed from 0053d1a0
pub fn ni_point3_unit_cross(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let a = [
        e.mem.f32(this.addr()),
        e.mem.f32(this.addr() + 4),
        e.mem.f32(this.addr() + 8),
    ];
    let b = [
        e.mem.f32(other.addr()),
        e.mem.f32(other.addr() + 4),
        e.mem.f32(other.addr() + 8),
    ];
    let z = crate::native::to_float(a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64);
    let y = crate::native::to_float(a[2] as f64 * b[0] as f64 - a[0] as f64 * b[2] as f64);
    let x = crate::native::to_float(a[1] as f64 * b[2] as f64 - a[2] as f64 * b[1] as f64);
    e.with_stack(12, |e, cross| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, cross, x, y, z)
        );
        let length = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(cross))
        );
        if (length as f64) > e.global::<f64>(F64_MILLIONTH) {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0053_d280,
                crate::dispatch::math::divided(
                    e,
                    crate::word_as(cross),
                    crate::word_as(out),
                    crate::word_as(length)
                )
            );
        } else {
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, out, 0.0f32, 0.0f32, 0.0f32)
            );
        }
    });
    out
}

// Typed from 0053d330
pub fn find_neighbours(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    lands: Ptr,
    load_missing: bool,
    loaded: Ptr,
) {
    if lands.is_null() {
        return;
    }
    for (index, (dx, dy)) in NEIGHBOUR_OFFSETS.into_iter().enumerate() {
        let index = u32::try_from(index).unwrap();
        let world_space = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_40b0,
            crate::cell_refs::tesland::fn_005340b0(e, crate::word_as(this))
        );
        let y = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_4010,
            crate::cell_refs::tesland::fn_00534010(e, crate::word_as(this))
        )
        .wrapping_add(dy);
        let x = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_3fd0,
            crate::cell_refs::tesland::fn_00533fd0(e, crate::word_as(this))
        )
        .wrapping_add(dx);
        let handler = e.global::<u32>(DATA_HANDLER);
        let cell = e
            .call(TES_GET_CELL, &args![handler, x, y, world_space, 0u32])
            .u32();
        let slot = lands.addr() + 4 * index;
        if cell != 0 {
            let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(cell)
                )
            ))
            .u32();
            if has_vertex_arrays(e, Ptr::new(land)) {
                let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6fb0,
                    crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                        e,
                        crate::word_as(cell)
                    )
                ))
                .u32();
                e.mem.set_u32(slot, land);
                continue;
            }
        }
        if cell != 0 {
            let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(cell)
                )
            ))
            .u32();
            if !has_vertex_arrays(e, Ptr::new(land)) && load_missing && !loaded.is_null() {
                let land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6fb0,
                    crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                        e,
                        crate::word_as(cell)
                    )
                ))
                .u32();
                e.mem.set_u32(slot, land);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_5b90, crate::cell_refs::tesland::tes_object_land_load_vertices(e, crate::word_as(land), false); words land, false);
                e.mem.set_u8(loaded.addr() + index, 1);
                continue;
            }
        }
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 0053d8f0
pub fn compute_border_normals(e: &mut Engine, this: Ptr<TESObjectLAND>, lands: Ptr, bounds: Ptr) {
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_94a0,
        crate::cell_refs::tesland::fn_005394a0(e, crate::word_as(this))
    ) {
        return;
    }
    e.with_stack(0x20, |e, local| {
        let lands = if lands.is_null() {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_d330, crate::cell_refs::world_terrain::find_neighbours(e, this, local, false, Ptr::NULL); inline);
            local
        } else {
            lands
        };
        e.with_stack(12, |e, scratch| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, scratch));
            let data = loaded_data(e, this);
            for quadrant in 0..QUADRANTS {
                for vertex in 0..QUADRANT_VERTICES {
                    let border = !(0x11..=0x110).contains(&vertex)
                        || vertex % 0x11 == 0
                        || (vertex + 1) % 0x11 == 0;
                    if !border {
                        continue;
                    }
                    if !bounds.is_null() {
                        let vertices = e.get(data, LoadedLandData::ppVertices);
                        let at = element(e, vertices, quadrant) + vertex * 12;
                        if !typed_call!(crate::cell_refs::FAMILY, 0x0053_da60, crate::cell_refs::world_terrain::contains_world_point(e, this, bounds, Ptr::new(at)); inline) {
                            continue;
                        }
                    }
                    let normals = e.get(data, LoadedLandData::ppNormals);
                    let at = element(e, normals, quadrant) + vertex * 12;
                    {let parameters=args![this, quadrant as i32, vertex as i32, Ptr::<()>::new(at), lands]; e.inline_helper().call(0x0053_e290,&parameters);};
                }
            }
            let all_present = (0..8).all(|index| e.mem.u32(lands.addr() + 4 * index) != 0);
            if all_present {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4200, crate::cell_refs::tesland::fn_00534200(e, crate::word_as(this), true); words this, true);
            }
        });
    });
}

// Typed from 0053da60
pub fn contains_world_point(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    bounds: Ptr,
    vertex: Ptr,
) -> bool {
    if bounds.is_null() {
        return true;
    }
    let centre = cell_centre_vector(e, this);
    e.with_stack(12, |e, position| {
        write_words(e, position.addr(), &centre);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(vertex))
        );
        let x = e.mem.f32(position.addr()) as f64;
        let y = e.mem.f32(position.addr() + 4) as f64;
        let left = e.mem.i32(bounds.addr()) as f64;
        let top = e.mem.i32(bounds.addr() + 4) as f64;
        let right = e.mem.i32(bounds.addr() + 8) as f64;
        let bottom = e.mem.i32(bounds.addr() + 0xc) as f64;
        !(x > right || y > top || x < left || y < bottom)
    })
}

// Typed from 0053db20
pub fn update_neighbour_normals(e: &mut Engine, this: Ptr<TESObjectLAND>) -> bool {
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_94a0,
        crate::cell_refs::tesland::fn_005394a0(e, crate::word_as(this))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_4140,
        crate::cell_refs::tesland::fn_00534140(e, crate::word_as(this))
    ) {
        return false;
    }
    e.with_stack(8, |e, loaded| {
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(loaded), crate::word_as(0u32), 8u32));
        e.with_stack(0x20, |e, lands| {
            typed_call!(crate::cell_refs::FAMILY, 0x0053_d330, crate::cell_refs::world_terrain::find_neighbours(e, this, lands, true, loaded); inline);
            e.with_stack(0x1b180, |e, saved| {
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1050, crate::dispatch::math::construct_array(e, crate::word_as(saved), 0xcu32, crate::word_as(0x2420u32), crate::word_as(NI_POINT3_DEFAULT_CONSTRUCT)));
                for neighbour in 0..8u32 {
                    let land = e.mem.u32(lands.addr() + 4 * neighbour);
                    if land == 0 {
                        continue;
                    }
                    for quadrant in 0..4u32 {
                        let normals = e
                            .call(0x0053_df00, &engine_core::args![Ptr::<()>::new(land)])
                            .u32();
                        let source = e.mem.u32(normals + 4 * quadrant);
                        let target = saved.addr() + neighbour * 0x3630 + quadrant * 0xd8c;
                        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(target), crate::word_as(source), 0xd8cu32));
                    }
                    typed_call!(crate::cell_refs::FAMILY, 0x0053_df30, crate::cell_refs::world_terrain::rebuild_triangle_normals(e, Ptr::new(land), Ptr::NULL); inline);
                }
                typed_call!(crate::cell_refs::FAMILY, 0x0053_df30, crate::cell_refs::world_terrain::rebuild_triangle_normals(e, this, Ptr::NULL); inline);
                typed_call!(crate::cell_refs::FAMILY, 0x0053_d8f0, crate::cell_refs::world_terrain::compute_border_normals(e, this, lands, Ptr::NULL); inline);
                let data = loaded_data(e, this);
                let scale = e.global::<f64>(F64_127);
                for quadrant in 0..QUADRANTS {
                    for vertex in 0..QUADRANT_VERTICES {
                        let normals = e.get(data, LoadedLandData::ppNormals);
                        let normal = element(e, normals, quadrant) + vertex * 12;
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(normal)));
                        let mut bytes = [0i8; 3];
                        for (axis, byte) in bytes.iter_mut().enumerate() {
                            let component = e.mem.f32(normal + 4 * u32::try_from(axis).unwrap());
                            *byte = crate::word_as::<i8>(x87_truncate(component as f64 * scale));
                        }
                        for (axis, byte) in bytes.into_iter().enumerate() {
                            e.mem
                                .set_f32(normal + 4 * u32::try_from(axis).unwrap(), crate::native::to_float(byte as f64 / scale));
                        }
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(normal)));
                    }
                }
                for neighbour in 0..8u32 {
                    let land = e.mem.u32(lands.addr() + 4 * neighbour);
                    if land == 0 {
                        continue;
                    }
                    for quadrant in 0..4u32 {
                        let normals = e
                            .call(0x0053_df00, &engine_core::args![Ptr::<()>::new(land)])
                            .u32();
                        let target = e.mem.u32(normals + 4 * quadrant);
                        let source = saved.addr() + neighbour * 0x3630 + quadrant * 0xd8c;
                        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(target), crate::word_as(source), 0xd8cu32));
                    }
                    if e.mem.u8(loaded.addr() + neighbour) != 0 {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_6d80, crate::cell_refs::tesland::tes_object_land_un_load_vertices(e, crate::word_as(land)));
                    }
                }
            });
        });
    });
    true
}

// Typed from 0053df30
pub fn rebuild_triangle_normals(e: &mut Engine, this: Ptr<TESObjectLAND>, bounds: Ptr) {
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_94a0,
        crate::cell_refs::tesland::fn_005394a0(e, crate::word_as(this))
    ) {
        return;
    }
    let data = loaded_data(e, this);
    for quadrant in 0..QUADRANTS {
        for vertex in 0..QUADRANT_VERTICES {
            let in_range = bounds.is_null()
                || {
                    let vertices = e.get(data, LoadedLandData::ppVertices);
                    let at = element(e, vertices, quadrant) + vertex * 12;
                    typed_call!(crate::cell_refs::FAMILY, 0x0053_da60, crate::cell_refs::world_terrain::contains_world_point(e, this, bounds, Ptr::new(at)); inline)
                };
            if in_range {
                let normals = e.get(data, LoadedLandData::ppNormals);
                let normal = element(e, normals, quadrant) + vertex * 12;
                copy_land_snapshot(e, DEFAULT_NORMAL_WORDS, normal, 3);
                let set = e.get(data, LoadedLandData::ppNormalsSet);
                e.mem.set_u8(element(e, set, quadrant) + vertex, 0);
            }
        }
        let mut triangles = e.global::<u32>(DEFAULT_TRIANGLE_LIST);
        for _ in 0..0x200u32 {
            let a = e.mem.u16(triangles) as u32;
            let b = e.mem.u16(triangles + 2) as u32;
            let c = e.mem.u16(triangles + 4) as u32;
            triangles += 6;
            let vertices = e.get(data, LoadedLandData::ppVertices);
            let base = element(e, vertices, quadrant);
            e.with_stack(36, |e, scratch| {
                let first_edge = scratch.addr();
                let second_edge = scratch.addr() + 12;
                let cross = scratch.addr() + 24;
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(base + b * 12), crate::word_as(first_edge), crate::word_as(base + a * 12)));
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(base + c * 12), crate::word_as(second_edge), crate::word_as(base + b * 12)));
                engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3800, crate::forms::impact_records::compute_cross_product(e, crate::word_as(first_edge), crate::word_as(cross), crate::word_as(second_edge)); registers first_edge, cross, second_edge);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(cross)); registers cross);
                for corner in [a, b, c] {
                    let in_range = bounds.is_null()
                        || typed_call!(crate::cell_refs::FAMILY, 0x0053_da60, crate::cell_refs::world_terrain::contains_world_point(e, this, bounds, Ptr::new(base + corner * 12)); inline);
                    if in_range {
                        let normals = e.get(data, LoadedLandData::ppNormals);
                        let normal = element(e, normals, quadrant) + corner * 12;
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x0063_c8a0, crate::pathing::point::add_to(e, crate::word_as(normal), crate::word_as(cross)));
                    }
                }
            });
        }
        let normals = e.get(data, LoadedLandData::ppNormals);
        let block = element(e, normals, quadrant);
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a7_e960,
            crate::nimain::point3_xenon::unitize_vectors(
                e,
                crate::word_as(block),
                crate::word_as(QUADRANT_VERTICES),
                0xcu32
            )
        );
    }
}

// Typed from 0053f0e0
pub fn mesh_at_position(e: &mut Engine, this: Ptr<TESObjectLAND>, position: Ptr) -> Ptr {
    with_coord_data(e, |e, info| {
        if !typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, this, info, position, false); inline)
        {
            return Ptr::NULL;
        }
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f120,
            crate::cell_refs::components::tesland_query_node_first_geometry(
                e,
                crate::word_as(this),
                crate::word_as(info)
            )
        ))
        .ptr()
    })
}

// Typed from 0053f180
pub fn get_land_height(e: &mut Engine, this: Ptr<TESObjectLAND>, position: Ptr, out: Ptr) -> bool {
    with_coord_data(e, |e, info| {
        if !typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, this, info, position, false); inline)
        {
            let height = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a550,
                crate::cell_refs::components::tesland_query_cell_get_world_space(
                    e,
                    crate::word_as(this)
                )
            );
            e.mem.set_f32(out.addr(), height);
            return false;
        }
        {
            let parameters = args![this, info, out];
            e.inline_helper().call(0x0053_f1e0, &parameters).bool()
        }
    })
}

// Typed from 0053f390
pub fn quadrant_extents(e: &mut Engine, this: Ptr<TESObjectLAND>, out: Ptr, quadrant: i32) -> Ptr {
    let largest = e.global::<f32>(LARGEST_F32);
    let lowest = e.global::<f32>(LOWEST_F32);
    let extents = ni_point2(e, largest, lowest);
    let mut low = f32::from_bits(extents[0]);
    let mut high = f32::from_bits(extents[1]);
    e.with_stack(12, |e, vertex| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vertex));
        if quadrant < 0x10 {
            for index in 0..QUADRANT_VERTICES as i32 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_4240,
                    crate::cell_refs::tesland::fn_00534240(
                        e,
                        crate::word_as(this),
                        crate::word_as::<u32>(quadrant),
                        crate::word_as(index),
                        crate::word_as(vertex)
                    )
                );
                let height = e.mem.f32(vertex.addr() + 8);
                if height < low {
                    low = height;
                }
                if high < height {
                    high = height;
                }
            }
        }
    });
    e.mem.set_f32(out.addr(), low);
    e.mem.set_f32(out.addr() + 4, high);
    out
}

// Typed from 0053f440
pub fn get_min_max_land_height(e: &mut Engine, this: Ptr<TESObjectLAND>, out: Ptr) -> Ptr {
    let data = loaded_data(e, this);
    if data.is_null() {
        let largest = e.global::<f32>(LARGEST_F32);
        let lowest = e.global::<f32>(LOWEST_F32);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(out),
                crate::word_as(largest),
                crate::word_as(lowest)
            )
        );
        return out;
    }
    let largest = e.global::<f64>(F64_LARGEST);
    let lowest = e.global::<f64>(F64_LOWEST);
    let low = e.get(data, LoadedLandData::HeightExtentsMin) as f64;
    let high = e.get(data, LoadedLandData::HeightExtentsMax) as f64;
    if low == largest || high == lowest {
        if e.get(this, TESObjectLAND::Data) & FLAG_HEIGHTS != 0 {
            e.with_stack(8, |e, extents| {
                for quadrant in 0..QUADRANTS as i32 {
                    typed_call!(crate::cell_refs::FAMILY, 0x0053_f390, crate::cell_refs::world_terrain::quadrant_extents(e, this, extents, quadrant); inline);
                    let data = loaded_data(e, this);
                    let new_low = e.mem.f32(extents.addr());
                    if new_low < e.get(data, LoadedLandData::HeightExtentsMin) {
                        e.set(data, LoadedLandData::HeightExtentsMin, new_low);
                    }
                    let data = loaded_data(e, this);
                    let new_high = e.mem.f32(extents.addr() + 4);
                    if e.get(data, LoadedLandData::HeightExtentsMax) < new_high {
                        e.set(data, LoadedLandData::HeightExtentsMax, new_high);
                    }
                }
            });
        } else {
            let first = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a550,
                crate::cell_refs::components::tesland_query_cell_get_world_space(
                    e,
                    crate::word_as(this)
                )
            );
            let second = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a550,
                crate::cell_refs::components::tesland_query_cell_get_world_space(
                    e,
                    crate::word_as(this)
                )
            );
            let words = ni_point2(e, second, first);
            let data = loaded_data(e, this);
            write_words(
                e,
                data.addr() + LoadedLandData::HeightExtentsMin.off,
                &words,
            );
        }
    }
    let data = loaded_data(e, this);
    copy_land_snapshot(
        e,
        data.addr() + LoadedLandData::HeightExtentsMin.off,
        out.addr(),
        2,
    );
    out
}

// Typed from 0053f570
pub fn vertex_colour_at_position(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    position: Ptr,
    out: Ptr,
) -> bool {
    with_coord_data(e, |e, info| {
        if !typed_call!(crate::cell_refs::FAMILY, 0x0053_b550, crate::cell_refs::world_terrain::get_coord_data(e, this, info, position, false); inline)
        {
            return false;
        }

        e.with_stack(0x90, |e, frame| {
            let colors = [
                frame.byte_add(0x00),
                frame.byte_add(0x10),
                frame.byte_add(0x20),
            ];
            for color in colors {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color),
                        0.0f32,
                        0.0f32,
                        0.0f32,
                        0.0f32
                    )
                );
            }
            let block = e.global::<f32>(F32_128);
            let divisor = e.global::<f64>(F64_128);
            let x = e.mem.f32(position.addr());
            let s = crate::native::to_float(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_1520,
                    crate::forms::inventory_updates::globalfunc_query_crt_fmod(
                        e,
                        crate::word_as(x),
                        crate::word_as(block)
                    )
                ))
                .f32() as f64
                    / divisor,
            );
            let y = e.mem.f32(position.addr() + 4);
            let t = crate::native::to_float(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_1520,
                    crate::forms::inventory_updates::globalfunc_query_crt_fmod(
                        e,
                        crate::word_as(y),
                        crate::word_as(block)
                    )
                ))
                .f32() as f64
                    / divisor,
            );
            let quadrant = e.get(info, CoordData::Quadrant) as u32;
            for (color, field) in colors.into_iter().zip([
                CoordData::TriangleVertex2,
                CoordData::TriangleVertex0,
                CoordData::TriangleVertex1,
            ]) {
                let vertex = e.get(info, field);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_45c0,
                    crate::cell_refs::tesland::fn_005345c0(
                        e,
                        crate::word_as(this),
                        crate::word_as(quadrant),
                        crate::word_as(vertex),
                        crate::word_as(color)
                    )
                );
            }
            let [c1, c2, c3] = colors;
            let odd = e.get(info, CoordData::OddBlock) != 0;
            let second_triangle = e.get(info, CoordData::SecondTriangle) != 0;
            let one_minus_s = crate::native::to_float(1.0f64 - s as f64);
            let one_minus_t = crate::native::to_float(1.0f64 - t as f64);

            let (first, b, c, scale) = match (odd, second_triangle) {
                (false, false) => ((t, c3), c1, c2, one_minus_t),
                (false, true) => ((one_minus_t, c2), c3, c1, t),
                (true, false) => ((t, c3), c2, c1, one_minus_t),
                (true, true) => ((one_minus_t, c2), c1, c3, t),
            };
            let temporaries = frame.byte_add(0x30);
            let temporary = |index: u32| temporaries.byte_add(0x10 * index);
            let a = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0053_2f40,
                crate::forms::fallout_shared::scale_four(
                    e,
                    crate::word_as(temporary(0)),
                    crate::word_as(first.0),
                    crate::word_as(first.1)
                )
            );
            let b = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0053_2f40,
                crate::forms::fallout_shared::scale_four(
                    e,
                    crate::word_as(temporary(1)),
                    crate::word_as(s),
                    crate::word_as(b)
                )
            );
            let c = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0053_2f40,
                crate::forms::fallout_shared::scale_four(
                    e,
                    crate::word_as(temporary(2)),
                    crate::word_as(one_minus_s),
                    crate::word_as(c)
                )
            );
            let sum = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0053_2e40,
                crate::forms::fallout_shared::add_four(
                    e,
                    crate::word_as(c),
                    crate::word_as(temporary(3)),
                    crate::word_as(b)
                )
            );
            let scaled = e
                .call(COLOR_TIMES_SCALAR, &args![sum, temporary(4), scale])
                .u32();
            let result = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0053_2e40,
                crate::forms::fallout_shared::add_four(
                    e,
                    crate::word_as(scaled),
                    crate::word_as(temporary(5)),
                    crate::word_as(a)
                )
            );
            copy_land_snapshot(e, result, out.addr(), 4);
            true
        })
    })
}

// Typed from 0053fa40
pub fn build_border(e: &mut Engine, this: Ptr<TESObjectLAND>, build: bool) {
    if !has_vertex_arrays(e, this) {
        return;
    }
    let cell = e.get(this, TESObjectLAND::pParentCell);
    let node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0054_5cb0,
        crate::multibound::getters::cell_3d(e, crate::word_as(cell))
    );
    if node == 0 {
        return;
    }
    let data = loaded_data(e, this);
    let slot = data.byte_add(LoadedLandData::spBorder.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        e.vcall(node, BORDER_OWNER_SLOT, &args![border]);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(slot),
                engine_core::Ptr::new(0)
            )
        );
    }
    if !build {
        return;
    }
    let positions = allocate_vector(e, 0x600, 12, BORDER_VERTICES, NI_POINT3_DEFAULT_CONSTRUCT);
    let colors = allocate_vector(e, 0x800, 16, BORDER_VERTICES, NI_COLOR_DEFAULT_CONSTRUCT);
    let flags = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x80u32)
    )
    .addr();

    e.with_stack(0x80, |e, frame| {
        let origin = frame;
        let sum = frame.byte_add(0x10);
        let step = frame.byte_add(0x20);
        let height = frame.byte_add(0x30);
        let relative = frame.byte_add(0x40);
        let update_data = frame.byte_add(0x50);
        let corner_y = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4080, crate::cell_refs::tesland::fn_00534080(e, crate::word_as(this))));
        let corner_x = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_4050, crate::cell_refs::tesland::fn_00534050(e, crate::word_as(this))));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, origin, corner_x, corner_y, 0.0f32)
        );
        let step_size = e.global::<f64>(F64_128);
        let height_offset = e.global::<f64>(F64_FIVE);
        let color_scale = e.global::<f64>(F64_255);
        for column in 0..0x21u32 {
            for row in 0..0x21u32 {
                if !(column == 0 || row == 0 || column == 0x20 || row == 0x20) {
                    continue;
                }
                let index = if row == 0 {
                    column
                } else if column == 0x20 {
                    row + 0x20
                } else if row == 0x20 {
                    0x60 - column
                } else {
                    0x80 - row
                };
                let (red, green, blue) = if index & 1 == 0 {
                    (BORDER_EVEN_RED, BORDER_EVEN_GREEN, BORDER_EVEN_BLUE)
                } else {
                    (BORDER_ODD_RED, BORDER_ODD_GREEN, BORDER_ODD_BLUE)
                };

                let mut components = [0.0f32; 3];
                for (component, setting) in components.iter_mut().zip([blue, green, red]) {
                    let address = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(setting)));
                    *component = crate::native::to_float(e.mem.i32(address) as f64 / color_scale);
                }
                let color = ni_color(e, components[2], components[1], components[0], 1.0);
                write_words(e, colors + index * 16, &color);
                e.mem.set_u8(flags + index, 1);
                let step_x = crate::native::to_float(column as i32 as f64 * step_size);
                let step_y = crate::native::to_float(row as i32 as f64 * step_size);
                let offset = typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, step, step_x, step_y, 0.0f32)
                );
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(origin), crate::word_as(sum), crate::word_as(offset)));
                typed_call!(crate::cell_refs::FAMILY, 0x0053_f180, crate::cell_refs::world_terrain::get_land_height(e, this, sum, height); inline);
                let lifted = crate::native::to_float(e.mem.f32(height.addr()) as f64 + height_offset);
                e.mem.set_f32(sum.addr() + 8, lifted);
                let point = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(sum), crate::word_as(relative), crate::word_as(origin))).addr();
                copy_land_snapshot(e, point, positions + index * 12, 3);
            }
        }
        let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xc4u32));
        let lines = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a7_46e0,
                crate::nimain::lines::construct(
                    e,
                    crate::word_as(memory),
                    BORDER_VERTICES,
                    positions,
                    colors,
                    0,
                    0,
                    0,
                    flags
                )
            )
            .addr()
        };
        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(lines)));
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(border), crate::word_as(origin)));
        let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x30u32));
        let texturing = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_aa40, crate::nimain::texturing_property::construct(e, crate::word_as(memory)); registers memory).u32()
        };
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_3f40, crate::cell_refs::tesland::fn_00533f40(e, crate::word_as(texturing), 0u32));
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_a150, crate::nimain::texturing_property::set_decal_map(e, crate::word_as(texturing), crate::word_as(0u32), crate::word_as(0u32)); registers texturing, 0u32, 0u32);
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(border), crate::word_as(texturing)));
        let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x80u32));
        let shader = if memory == 0 {
            0
        } else {
            engine_core::typed_call!(crate::shader::FAMILY,0x00b6_fc90,crate::shader::unlit::construct(e,engine_core::ptr::Ptr::new(memory))).addr()
        };
        engine_core::typed_call!(crate::ai::FAMILY, 0x005a_8060, crate::ai::lifecycle::low_process_set_number_of_items_activated(e, crate::word_as(shader), crate::word_as(BORDER_SHADER_WORD)));
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(border), crate::word_as(shader)));
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(border), crate::word_as(0u32), crate::word_as(0u32)); words border, 0u32, 0u32);
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        e.vcall(node, NODE_ATTACH_BORDER_SLOT, &args![border, 1u32]);
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(border)));
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update_data), 0.0f32, 0u8, 0u8); words update_data, 0.0f32, 0u32, 0u32);
        let border = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(border), crate::word_as(update_data)));
    });
}

// Typed from 005400e0
pub fn init_distant_texture_blending(e: &mut Engine, this: Ptr<TESObjectLAND>) {
    let exterior = e.global::<u32>(EXTERIOR_LOADER);
    let terrain = if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(exterior))
    ) != 0
    {
        let world_space = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(exterior))
        );
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        )
    } else {
        0
    };
    let data = loaded_data(e, this);
    let cell_x = e.get(data, LoadedLandData::iCellX);
    let cell_y = e.get(data, LoadedLandData::iCellY);
    let half = e.global::<f64>(F64_HALF);
    let cell_size = e.global::<f64>(F64_4096);

    e.with_stack(12, |e, position| {
        copy_land_snapshot(e, DEFAULT_NORMAL_WORDS, position.addr(), 3);
        e.mem.set_f32(
            position.addr(),
            crate::native::to_float((cell_x as f64 + half) * cell_size),
        );
        e.mem.set_f32(
            position.addr() + 4,
            crate::native::to_float((cell_y as f64 + half) * cell_size),
        );
        for quadrant in 0..4u32 {
            let data = loaded_data(e, this);
            let meshes = e.get(data, LoadedLandData::ppMesh);
            if meshes.is_null() || terrain == 0 {
                continue;
            }
            let node = element(e, meshes, quadrant);
            let geometry = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
            );
            let property = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(3u32)
                )
            );
            let takes_blending = property != 0 && {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(property))
                ))
                .i32()
                    >= BLEND_TYPE_FIRST
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(property))
                    ))
                    .i32()
                        <= BLEND_TYPE_LAST
            };
            let property = if takes_blending { property } else { 0 };
            if property == 0 {
                continue;
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_0540,
                crate::cell_refs::components::tesland_get_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(property)),
                    crate::word_as(BLEND_TEXTURE_INDEX)
                )
            ) != 0
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_0570,
                    crate::cell_refs::components::tesland_get_offset_2(
                        e,
                        crate::word_as(Ptr::<()>::new(property)),
                        crate::word_as(BLEND_TEXTURE_INDEX)
                    )
                ) != 0
            {
                continue;
            }
            let first = engine_core::typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_ce30,
                crate::distant_terrain::terrain_manager::diffuse_texture(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(position)
                )
            );
            let second = e
                .call(TERRAIN_BLEND_SECOND, &args![terrain, position])
                .u32();
            e.vcall(
                property,
                PROPERTY_SLOT_BLEND_FIRST,
                &args![BLEND_TEXTURE_INDEX as u32, first],
            );
            e.vcall(
                property,
                PROPERTY_SLOT_BLEND_SECOND,
                &args![BLEND_TEXTURE_INDEX as u32, second],
            );
            let mut block = [
                e.mem.u32(BLEND_BLOCK_WORDS),
                e.mem.u32(BLEND_BLOCK_WORDS + 4),
                e.mem.u32(BLEND_BLOCK_WORDS + 8),
                e.mem.u32(BLEND_BLOCK_WORDS + 12),
            ];
            let offset = match quadrant {
                0 => {
                    let words = ni_point2(e, 0.0, 0.0);
                    [f32::from_bits(words[0]), f32::from_bits(words[1])]
                }
                1 => {
                    let half = e.global::<f32>(F32_HALF);
                    let words = ni_point2(e, half, 0.0);
                    [f32::from_bits(words[0]), f32::from_bits(words[1])]
                }
                2 => {
                    let half = e.global::<f32>(F32_HALF);
                    let words = ni_point2(e, 0.0, half);
                    [f32::from_bits(words[0]), f32::from_bits(words[1])]
                }
                _ => {
                    let half = e.global::<f32>(F32_HALF);
                    let words = ni_point2(e, half, half);
                    [f32::from_bits(words[0]), f32::from_bits(words[1])]
                }
            };
            let object = e
                .call(TERRAIN_BLEND_OBJECT, &args![terrain, position])
                .u32();
            if object == 0 {
                continue;
            }
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
            let first_short = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8ae0,
                crate::forms::actor_base_data::fatigue(e, crate::word_as(target))
            ) as i16;
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
            let second_short = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_d3f0,
                crate::forms::actor_base_data::bartergold(e, crate::word_as(target))
            ) as i16;
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, target));
            let data = loaded_data(e, this);
            let cell_x = e.get(data, LoadedLandData::iCellX);
            let cell_y = e.get(data, LoadedLandData::iCellY);
            let along_x = crate::native::to_float(cell_x as f64 - first_short as f64);
            let along_y = crate::native::to_float(cell_y as f64 - second_short as f64);

            let sum_x = x87_add(f64::from(along_x), x87_m32(offset[0].to_bits()));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
            let divisor_x = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, target));
            let quotient_x = x87_div(sum_x, f64::from(divisor_x));
            let mut fraction_x = f32::from_bits(x87_store32(quotient_x));
            let sum_y = x87_add(f64::from(along_y), x87_m32(offset[1].to_bits()));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
            let divisor_y = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, target));
            let quotient_y = x87_div(sum_y, f64::from(divisor_y));
            let mut fraction_y = f32::from_bits(x87_store32(quotient_y));
            let one = e.global::<f64>(F64_ONE);
            let zero = e.global::<f64>(F64_ZERO);
            while fraction_x as f64 > one {
                fraction_x = crate::native::to_float(fraction_x as f64 - one);
            }
            while (fraction_x as f64) < zero {
                fraction_x = crate::native::to_float(fraction_x as f64 + one);
            }
            while fraction_y as f64 > one {
                fraction_y = crate::native::to_float(fraction_y as f64 - one);
            }
            while (fraction_y as f64) < zero {
                fraction_y = crate::native::to_float(fraction_y as f64 + one);
            }
            block[0] = fraction_x.to_bits();
            block[1] = fraction_y.to_bits();
            write_words(e, property + PROPERTY_BLEND_BLOCK_OFFSET, &block);
        }
    });
}

// Typed from 005405a0
pub fn initialize_land_data(e: &mut Engine, this: Ptr<LoadedLandData>) -> Ptr<LoadedLandData> {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(LoadedLandData::spBorder.off)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(LoadedLandData::HeightExtentsMin.off))
    );
    e.call(
        EH_VECTOR_CONSTRUCT,
        &args![
            this.byte_add(GRASS_MAP_OFFSET),
            0x10u32,
            QUADRANTS,
            GRASS_MAP_DEFAULT_CONSTRUCT,
            GRASS_MAP_DESTRUCT
        ],
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(LoadedLandData::spLandRB.off)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, LoadedLandData::ppMesh, Ptr::NULL);
    e.set(this, LoadedLandData::ppVertices, Ptr::NULL);
    e.set(this, LoadedLandData::ppNormals, Ptr::NULL);
    e.set(this, LoadedLandData::ppColorsA, Ptr::NULL);
    e.set(this, LoadedLandData::ppNormalsSet, Ptr::NULL);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(LoadedLandData::spBorder.off)),
            engine_core::Ptr::new(0)
        )
    );
    let largest = e.global::<f32>(LARGEST_F32);
    let lowest = e.global::<f32>(LOWEST_F32);
    let extents = ni_point2(e, largest, lowest);
    write_words(
        e,
        this.addr() + LoadedLandData::HeightExtentsMin.off,
        &extents,
    );
    let default_texture = e.global::<u32>(DEFAULT_LAND_TEXTURE);
    for quadrant in 0..QUADRANTS {
        e.mem.set_u32(
            this.addr() + LoadedLandData::pDefQuadTexture.off + 4 * quadrant,
            default_texture,
        );
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x30)),
            crate::word_as(0u32),
            0x10u32
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x40)),
            crate::word_as(0u32),
            0x10u32
        )
    );
    e.set(this, LoadedLandData::pMoppCode, Ptr::NULL);
    e.set(this, LoadedLandData::fBaseHeight, 0.0);
    this
}

// Typed from 00540860
pub fn resize_byte_array(e: &mut Engine, this: Ptr, allocator: u32, new_size: i32) {
    {
        let parameters = args![this, allocator, new_size];
        e.inline_helper().call(0x0054_0bc0, &parameters);
    };
    let data = e.mem.u32(this.addr());
    let size = e.mem.i32(this.addr() + 4);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words data.wrapping_add(new_size as u32), size.wrapping_sub(new_size), 0u32);
    let data = e.mem.u32(this.addr());
    let size = e.mem.i32(this.addr() + 4);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words data.wrapping_add(size as u32), new_size.wrapping_sub(size), 0u32);
    e.mem.set_i32(this.addr() + 4, new_size);
}

// Typed from 00583360
pub fn load_partial(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> bool {
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            return true;
        }
        if chunk == CHUNK_MIN_COORDS || chunk == CHUNK_MAX_COORDS {
            load_corner_chunk(e, this, file, chunk);
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            return true;
        }
    }
}

// Typed from 00584170
pub fn save_world_chunks(e: &mut Engine, this: Ptr<TESWorldSpace>) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(this.addr() + 0x18))
    );
    if !e.get(this, TESWorldSpace::pEncounterZone).is_null() {
        let zone = e.get(this, TESWorldSpace::pEncounterZone);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, zone));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_ENCOUNTER_ZONE),
                crate::word_as(id)
            )
        );
    }
    if !e.get(this, TESWorldSpace::pParentWorld).is_null() {
        let parent = e.get(this, TESWorldSpace::pParentWorld);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_PARENT_WORLD),
                crate::word_as(id)
            )
        );
        let flags = e.get(this, TESWorldSpace::sParentUseFlags) as u32;
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5950,
            crate::forms::tesform::add_chunk_half(
                e,
                crate::word_as(CHUNK_PARENT_USE_FLAGS),
                crate::word_as(flags)
            )
        );
    }
    if !{
        let parameters = args![this, 4];
        e.inline_helper().call(0x0058_6340, &parameters).bool()
    } {
        let climate = typed_call!(crate::cell_refs::FAMILY, 0x0058_5fe0, crate::cell_refs::world_terrain::inherited_climate(e, this); inline);
        if !climate.is_null() {
            let climate = typed_call!(crate::cell_refs::FAMILY, 0x0058_5fe0, crate::cell_refs::world_terrain::inherited_climate(e, this); inline);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, climate));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_CLIMATE),
                    crate::word_as(id)
                )
            );
        }
    }
    if !{
        let parameters = args![this, 3];
        e.inline_helper().call(0x0058_6340, &parameters).bool()
    } {
        let water = typed_call!(crate::cell_refs::FAMILY, 0x0058_6070, crate::cell_refs::world_terrain::inherited_water(e, this); inline);
        if !water.is_null() {
            let water = typed_call!(crate::cell_refs::FAMILY, 0x0058_6070, crate::cell_refs::world_terrain::inherited_water(e, this); inline);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, water));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_WATER),
                    crate::word_as(id)
                )
            );
        }
    }
    if !{
        let parameters = args![this, 1];
        e.inline_helper().call(0x0058_6340, &parameters).bool()
    } {
        let lod_water = typed_call!(crate::cell_refs::FAMILY, 0x0058_60c0, crate::cell_refs::world_terrain::inherited_distant_water(e, this); inline);
        if !lod_water.is_null() {
            let lod_water = typed_call!(crate::cell_refs::FAMILY, 0x0058_60c0, crate::cell_refs::world_terrain::inherited_distant_water(e, this); inline);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, lod_water));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_LOD_WATER),
                    crate::word_as(id)
                )
            );
            let height = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_cd80,
                crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_LOD_WATER_HEIGHT),
                    crate::word_as(height)
                )
            );
        }
    }
    if !{
        let parameters = args![this, 0];
        e.inline_helper().call(0x0058_6340, &parameters).bool()
    } {
        e.with_stack(8, |e, block| {
            let land = e.get(this, TESWorldSpace::fDefaultLandHeight);
            e.mem.set_f32(block.addr(), land);
            let water = e.get(this, TESWorldSpace::fDefaultWaterHeight);
            e.mem.set_f32(block.addr() + 4, water);
            if (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_1500,
                crate::forms::fields::read_byte_order_flag(e)
            ) != 0)
            {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_2230,
                    crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                        e,
                        crate::word_as(block)
                    )
                );
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5990,
                crate::forms::tesform::add_chunk_data(
                    e,
                    crate::word_as(CHUNK_DEFAULT_HEIGHTS),
                    crate::word_as(block),
                    8u32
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
                    0x0046_2230,
                    crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                        e,
                        crate::word_as(block)
                    )
                );
            }
        });
    }
    if !{
        let parameters = args![this, 2];
        e.inline_helper().call(0x0058_6340, &parameters).bool()
    } {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e370,
            crate::forms::methods::tes_texture_save(
                e,
                crate::word_as(this.addr() + 0x24),
                crate::word_as(CHUNK_ICON)
            )
        );
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_40b0,
                crate::cell_refs::components::tesworldspace_invoke_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(this.addr() + 0x80))
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_MAP_DATA),
                crate::word_as(this.addr() + 0x80),
                0x10u32
            )
        );
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_40b0,
                crate::cell_refs::components::tesworldspace_invoke_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(this.addr() + 0x80))
                )
            );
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
                crate::word_as(this.addr() + 0x90)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_MAP_OFFSET_DATA),
            crate::word_as(this.addr() + 0x90),
            0xCu32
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
                crate::word_as(this.addr() + 0x90)
            )
        );
    }
    if !{
        let parameters = args![this, 5];
        e.inline_helper().call(0x0058_6340, &parameters).bool()
    } {
        let image_space = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            crate::ai::actor_frame::generic_location(e, crate::word_as(this))
        );
        if image_space != 0 {
            let image_space = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(this))
            );
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, image_space));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_IMAGE_SPACE),
                    crate::word_as(id)
                )
            );
        }
    }
    let flags = e.get(this, TESWorldSpace::cFlags) as u32;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_58f0,
        crate::forms::tesform::add_chunk_byte(e, crate::word_as(CHUNK_DATA), crate::word_as(flags))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(CHUNK_MIN_COORDS),
            crate::word_as(this.addr() + 0xA0),
            2u32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5710,
        crate::forms::tesform::add_chunk_array_words(
            e,
            crate::word_as(CHUNK_MAX_COORDS),
            crate::word_as(this.addr() + 0xA8),
            2u32
        )
    );
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
    ))
    .ptr::<()>()
    .is_null()
    {
        let music: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
        ))
        .ptr();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, music));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_MUSIC_TYPE),
                crate::word_as(id)
            )
        );
    }
    save_texture_name(e, this.addr() + 0xD4, CHUNK_CANOPY_TEXTURE);
    save_texture_name(e, this.addr() + 0xE0, CHUNK_WATER_NOISE_TEXTURE);
    let swap = e.get(this, TESWorldSpace::pImpactSwap);
    if !swap.is_null() {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0058_f080, crate::forms::impact_records::impact_swap_save(e, crate::word_as(swap)); registers swap);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00584530
pub fn cell_grid_index(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr, x: i32, y: i32) -> i32 {
    let data = offset_data_of_file(e, this, file);
    if data.is_null() {
        return -1;
    }
    let (min_x, min_y, max_x, max_y) = offset_data_bounds(e, data);
    if x > max_x || x < min_x || y > max_y || y < min_y {
        return -1;
    }
    max_x
        .wrapping_sub(min_x)
        .wrapping_add(1)
        .wrapping_mul(y.wrapping_sub(min_y))
        .wrapping_add(x)
        .wrapping_sub(min_x)
}

// Typed from 005845e0
pub fn init_item(e: &mut Engine, this: Ptr<TESWorldSpace>) {
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        let climate = e.get(this, TESWorldSpace::pClimate).addr();
        if climate != 0 {
            let form = resolve_form_reference(
                e,
                this,
                climate,
                TYPE_TES_CLIMATE,
                MSG_CLIMATE_NAMED,
                MSG_CLIMATE_ID,
            );
            engine_core::typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ce80,
                crate::task_queue::interface::fn_0087ce80(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
        let image_space = e.get(this, TESWorldSpace::pImageSpace).addr();
        if image_space != 0 {
            let form = resolve_form_reference(
                e,
                this,
                image_space,
                TYPE_TES_IMAGE_SPACE,
                MSG_IMAGE_SPACE_NAMED,
                MSG_IMAGE_SPACE_ID,
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_8040,
                crate::ai::records::low_process_set_generic_location(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
        let zone = e.get(this, TESWorldSpace::pEncounterZone).addr();
        if zone != 0 {
            let form = resolve_form_reference(
                e,
                this,
                zone,
                TYPE_BGS_ENCOUNTER_ZONE,
                MSG_ENCOUNTER_ZONE_NAMED,
                MSG_ENCOUNTER_ZONE_ID,
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_4bc0,
                crate::cell_refs::records::set_tes_world_space_p_encounter_zone(
                    e,
                    crate::word_as(this),
                    crate::word_as(Ptr::<()>::new(form))
                )
            );
        }
        let water = e.get(this, TESWorldSpace::pWorldWater).addr();
        if water != 0 {
            let form = resolve_form_reference(
                e,
                this,
                water,
                TYPE_TES_WATER_FORM,
                MSG_WATER_NAMED,
                MSG_WATER_ID,
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_ebb0,
                crate::forms::fields::bgstalkingactivator_write_u32_at_74(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
        let lod_water = e.get(this, TESWorldSpace::pLODWater).addr();
        if lod_water != 0 {
            let form = resolve_form_reference(
                e,
                this,
                lod_water,
                TYPE_TES_WATER_FORM,
                MSG_LOD_WATER_NAMED,
                MSG_LOD_WATER_ID,
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_2a80,
                crate::cell_refs::fields::modelloader_write_u32_at_78(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
        let music = e.get(this, TESWorldSpace::pMusicType).addr();
        if music != 0 {
            let form = resolve_form_reference(
                e,
                this,
                music,
                TYPE_BGS_MUSIC_TYPE,
                MSG_MUSIC_NAMED,
                MSG_MUSIC_ID,
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0081_0570,
                crate::magic::magic_ball_projectile::fn_00810570(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
        let parent = e.get(this, TESWorldSpace::pParentWorld).addr();
        if parent != 0 {
            let form = resolve_form_reference(
                e,
                this,
                parent,
                TYPE_TES_WORLD_SPACE,
                MSG_PARENT_NAMED,
                MSG_PARENT_ID,
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_63d0,
                crate::cell_refs::methods::tesworldspace_initialize_p_parent_world(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
        let swap = e.get(this, TESWorldSpace::pImpactSwap);
        if !swap.is_null() {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0058_f210, crate::forms::impact_records::impact_swap_init_item(e, crate::word_as(swap), crate::word_as(this)); registers swap, this);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    }

    let map = e.get(this, TESWorldSpace::pCellMap);
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    while position != 0 {
        let (next, _key, cell) = map_get_next(e, map.addr(), position);
        position = next;
        if cell != 0 {
            e.vcall(cell, 0x88, &args![]);
        }
    }
    let persistent = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if persistent != 0 {
        e.vcall(persistent, 0x88, &args![]);
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(TERRAIN_MANAGER_SIZE))
    )
    .addr();
    let manager = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_c490,
            crate::distant_terrain::terrain_manager::manager_new(
                e,
                crate::word_as(block),
                crate::word_as(this)
            )
        )
        .addr()
    };
    e.set(this, TESWorldSpace::pTerrainManager, Ptr::new(manager));
}

// Typed from 00584be0
pub fn save_before_form(e: &mut Engine, this: Ptr<TESWorldSpace>, form: Ptr) -> bool {
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    match form_type {
        RECORD_TYPE_CELL => {
            let cell = cast_object(e, form.addr(), TYPE_TES_OBJECT_CELL);
            let world = if cell == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
                )
            };
            if world == this.addr() {
                true
            } else if world != 0 {
                e.vcall(this.addr(), 0x3C, &args![world]).bool()
            } else {
                false
            }
        }
        0x3a..=0x40 | 0x42 | 0x43 | 0x69 => {
            let child = cast_object(e, form.addr(), TYPE_TES_CHILD_CELL);
            let owner = e.vcall(child, 0, &args![]).u32();
            e.vcall(this.addr(), 0x3C, &args![owner]).bool()
        }
        0x41 => {
            let own_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let other_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            own_id < other_id
        }
        _ => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4020,
            crate::forms::tesform::type_ranks_before(e, crate::word_as(this), crate::word_as(form))
        ),
    }
}

// Typed from 00584d40
pub fn save_before_group(e: &mut Engine, this: Ptr<TESWorldSpace>, header: Ptr) -> bool {
    if header.is_null() || e.mem.u32(header.addr()) != e.global::<u32>(GROUP_TAG) {
        return false;
    }
    let group_type = e.mem.u32(header.addr() + 0xC);
    let label = e.mem.u32(header.addr() + 8);
    match group_type {
        0 => e
            .call(FORM_SAVES_BEFORE_HEADER, &args![this, header])
            .bool(),
        1 | 6 => {
            let target = if group_type == 1 {
                TYPE_TES_WORLD_SPACE
            } else {
                TYPE_TES_OBJECT_CELL
            };
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(label))
            );
            let cast = cast_object(e, form, target);
            if cast == 0 {
                false
            } else {
                e.vcall(this.addr(), 0x3C, &args![cast]).bool()
            }
        }
        7 => true,
        _ => false,
    }
}

// Typed from 00584e60
pub fn duplicate_world(e: &mut Engine, this: Ptr<TESWorldSpace>, flag: u8, other: Ptr) -> Ptr {
    let duplicate = e
        .call(FORM_CREATE_DUPLICATE, &args![this, flag, other])
        .u32();
    let copy = Ptr::<TESWorldSpace>::new(cast_object(e, duplicate, TYPE_TES_WORLD_SPACE));
    let copy_map = e.mem.u32(copy.addr() + 0x30);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(copy_map))
    );
    let map = e.get(this, TESWorldSpace::pCellMap);
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    while position != 0 {
        let (next, _key, cell) = map_get_next(e, map.addr(), position);
        position = next;
        if cell != 0 {
            let cell_copy = e.vcall(cell, 0x40, &args![0u32, other]).u32();
            let cell_copy = cast_object(e, cell_copy, TYPE_TES_OBJECT_CELL);
            if cell_copy != 0 {
                e.vcall(cell_copy, 0xC8, &args![1u32]);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_7670,
                    crate::cell_refs::world_terrain::add_cell(
                        e,
                        crate::word_as(copy),
                        crate::word_as(cell_copy)
                    )
                );
            }
        }
    }
    let persistent = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if persistent != 0 {
        let cell_copy = e.vcall(persistent, 0x40, &args![0u32, other]).u32();
        let cell_copy = cast_object(e, cell_copy, TYPE_TES_OBJECT_CELL);
        if cell_copy != 0 {
            e.set(copy, TESWorldSpace::pPersistentCell, Ptr::new(cell_copy));
            e.vcall(cell_copy, 0xC8, &args![1u32]);
        }
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_8120,
        crate::cell_refs::methods::tesworldspace_invoke_get_persistent_cell(
            e,
            crate::word_as(copy)
        )
    );
    copy.cast()
}

// Typed from 00584fa0
pub fn copy_world(e: &mut Engine, this: Ptr<TESWorldSpace>, source: Ptr) {
    let source = Ptr::<TESWorldSpace>::new(cast_object(e, source.addr(), TYPE_TES_WORLD_SPACE));
    if source.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let flags = e.get(source, TESWorldSpace::cFlags);
    e.set(this, TESWorldSpace::cFlags, flags);
    let parent_flags = e.get(source, TESWorldSpace::sParentUseFlags);
    e.set(this, TESWorldSpace::sParentUseFlags, parent_flags);
    let parent = e.get(source, TESWorldSpace::pParentWorld);
    e.set(this, TESWorldSpace::pParentWorld, parent);
    let zone = e.get(source, TESWorldSpace::pEncounterZone);
    e.set(this, TESWorldSpace::pEncounterZone, zone);
    let climate = typed_call!(crate::cell_refs::FAMILY, 0x0058_5fe0, crate::cell_refs::world_terrain::inherited_climate(e, source); inline);
    e.set(this, TESWorldSpace::pClimate, climate);
    let image_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0080_41a0,
        crate::ai::actor_frame::generic_location(e, crate::word_as(source))
    ))
    .ptr();
    e.set(this, TESWorldSpace::pImageSpace, image_space);
    let source_swap = e.get(source, TESWorldSpace::pImpactSwap);
    if !source_swap.is_null() {
        if e.get(this, TESWorldSpace::pImpactSwap).is_null() {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(IMPACT_SWAP_SIZE))
            )
            .addr();
            let made = if block == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_efd0,
                    crate::forms::lifecycle::impact_swap_construct(e, crate::word_as(block))
                )
                .addr()
            };
            e.set(this, TESWorldSpace::pImpactSwap, Ptr::new(made));
        }
        let own = e.get(this, TESWorldSpace::pImpactSwap);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0058_f4c0, crate::forms::impact_records::copy_impact_swaps(e, crate::word_as(own), crate::word_as(source_swap)); registers own, source_swap);
    } else if !e.get(this, TESWorldSpace::pImpactSwap).is_null() {
        let own = e.get(this, TESWorldSpace::pImpactSwap);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0040_f2a0,
            crate::extra_data::cell_objects::fn_0040f2a0(e, crate::word_as(own), 1u32)
        );
        e.set(this, TESWorldSpace::pImpactSwap, Ptr::NULL);
    }
    let water = typed_call!(crate::cell_refs::FAMILY, 0x0058_6070, crate::cell_refs::world_terrain::inherited_water(e, source); inline);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebb0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_74(
            e,
            crate::word_as(this),
            crate::word_as(water)
        )
    );
    let lod_water = typed_call!(crate::cell_refs::FAMILY, 0x0058_60c0, crate::cell_refs::world_terrain::inherited_distant_water(e, source); inline);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2a80,
        crate::cell_refs::fields::modelloader_write_u32_at_78(
            e,
            crate::word_as(this),
            crate::word_as(lod_water)
        )
    );
    let height = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cd80,
        crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_4150,
        crate::cell_refs::records::set_tes_world_space_f_lod_water_height(
            e,
            crate::word_as(this),
            crate::word_as(height)
        )
    );
    let land = e.get(source, TESWorldSpace::fDefaultLandHeight);
    e.set(this, TESWorldSpace::fDefaultLandHeight, land);
    let water_height = e.get(source, TESWorldSpace::fDefaultWaterHeight);
    e.set(this, TESWorldSpace::fDefaultWaterHeight, water_height);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + 0x80),
            crate::word_as(source.addr() + 0x80),
            0x10u32
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + 0x90),
            crate::word_as(source.addr() + 0x90),
            0xCu32
        )
    );
    let music: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(source))
    ))
    .ptr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_0570,
        crate::magic::magic_ball_projectile::fn_00810570(
            e,
            crate::word_as(this),
            crate::word_as(music)
        )
    );
    let own_map = e.get(this, TESWorldSpace::pCellMap);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(own_map))
    );
    let source_map = e.get(source, TESWorldSpace::pCellMap);
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(source_map))
    );
    while position != 0 {
        let (next, key, value) = map_get_next(e, source_map.addr(), position);
        position = next;
        let own_map = e.get(this, TESWorldSpace::pCellMap);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(own_map),
                crate::word_as(key),
                crate::word_as(value)
            )
        );
    }

    e.vcall(this.addr() + 0xD4, 8, &args![source.addr() + 0xD4]);
    e.vcall(this.addr() + 0xE0, 8, &args![source.addr() + 0xE0]);
}

// Typed from 00585250
pub fn compare_worlds(e: &mut Engine, this: Ptr<TESWorldSpace>, other: Ptr) -> bool {
    let other = Ptr::<TESWorldSpace>::new(cast_object(e, other.addr(), TYPE_TES_WORLD_SPACE));
    if other.is_null() {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    if e.get(this, TESWorldSpace::cFlags) != e.get(other, TESWorldSpace::cFlags) {
        return true;
    }
    if e.get(this, TESWorldSpace::sParentUseFlags) != e.get(other, TESWorldSpace::sParentUseFlags) {
        return true;
    }
    if e.get(this, TESWorldSpace::pParentWorld) != e.get(other, TESWorldSpace::pParentWorld) {
        return true;
    }
    if e.get(this, TESWorldSpace::pEncounterZone) != e.get(other, TESWorldSpace::pEncounterZone) {
        return true;
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0058_5fe0, crate::cell_refs::world_terrain::inherited_climate(e, this); inline)
        != typed_call!(crate::cell_refs::FAMILY, 0x0058_5fe0, crate::cell_refs::world_terrain::inherited_climate(e, other); inline)
    {
        return true;
    }
    let own_image = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0080_41a0,
        crate::ai::actor_frame::generic_location(e, crate::word_as(this))
    );
    let other_image = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0080_41a0,
        crate::ai::actor_frame::generic_location(e, crate::word_as(other))
    );
    if own_image != other_image {
        return true;
    }
    let own_swap = e.get(this, TESWorldSpace::pImpactSwap);
    let other_swap = e.get(other, TESWorldSpace::pImpactSwap);
    if !own_swap.is_null() && !other_swap.is_null() {
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0058_f5c0, crate::forms::impact_records::impact_swap_compare(e, crate::word_as(own_swap), crate::word_as(other_swap)); registers own_swap, other_swap)
            .bool()
        {
            return true;
        }
    } else if !own_swap.is_null() || !other_swap.is_null() {
        return true;
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0058_6070, crate::cell_refs::world_terrain::inherited_water(e, this); inline)
        != typed_call!(crate::cell_refs::FAMILY, 0x0058_6070, crate::cell_refs::world_terrain::inherited_water(e, other); inline)
    {
        return true;
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0058_60c0, crate::cell_refs::world_terrain::inherited_distant_water(e, this); inline)
        != typed_call!(crate::cell_refs::FAMILY, 0x0058_60c0, crate::cell_refs::world_terrain::inherited_distant_water(e, other); inline)
    {
        return true;
    }
    let own_height = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_cd80, crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(this)); registers this).f64();
    let other_height = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_cd80, crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(other)); registers other).f64();
    if own_height != other_height {
        return true;
    }
    if e.get(this, TESWorldSpace::fDefaultLandHeight)
        != e.get(other, TESWorldSpace::fDefaultLandHeight)
        || e.get(this, TESWorldSpace::fDefaultWaterHeight)
            != e.get(other, TESWorldSpace::fDefaultWaterHeight)
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + 0x80),
            crate::word_as(other.addr() + 0x80),
            0x10u32
        )
    ) != 0
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + 0x90),
            crate::word_as(other.addr() + 0x90),
            0xCu32
        )
    ) != 0
    {
        return true;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
    ))
    .ptr::<()>()
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(other))
        ))
        .ptr()
    {
        return true;
    }
    if e.vcall(this.addr() + 0xD4, 0xC, &args![other.addr() + 0xD4])
        .bool()
    {
        return true;
    }
    e.vcall(this.addr() + 0xE0, 0xC, &args![other.addr() + 0xE0])
        .bool()
}

// Typed from 005857b0
pub fn adjust_cell_offsets(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr, delta: u32) {
    let data = offset_data_of_file(e, this, file);
    if data.is_null() || e.get(data, OffsetData::pCellFileOffsets).is_null() || delta == 0 {
        return;
    }
    let (min_x, min_y, max_x, max_y) = offset_data_bounds(e, data);
    for x in min_x..=max_x {
        for y in min_y..=max_y {
            let index = typed_call!(crate::cell_refs::FAMILY, 0x0058_4530, crate::cell_refs::world_terrain::cell_grid_index(e, this, file, x, y); inline);
            if index >= 0 {
                let table = e.get(data, OffsetData::pCellFileOffsets).addr();
                let at = table.wrapping_add((index as u32).wrapping_mul(4));
                let entry = e.mem.u32(at);
                if entry != 0 {
                    e.mem.set_u32(at, entry.wrapping_add(delta));
                }
            }
        }
    }
}

// Typed from 00585940
pub fn get_ext_cell_data_from_file_by_editor_id(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    editor_id: Ptr,
    out_x: Ptr,
    out_y: Ptr,
) -> bool {
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_04e0,
        crate::cell_refs::cell_file::file_count(e, crate::word_as(this))
    ))
    .u32();
    for index in 0..count {
        let file = form_get_file(e, this.addr(), index);
        let file = thread_safe_file(e, file);
        let data = offset_data_of_file(e, this, file);
        if data.is_null() {
            continue;
        }
        let (min_x, min_y, max_x, max_y) = offset_data_bounds(e, data);
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                let cell_index = typed_call!(crate::cell_refs::FAMILY, 0x0058_4530, crate::cell_refs::world_terrain::cell_grid_index(e, this, file, x, y); inline);
                if cell_index == -1 {
                    continue;
                }
                let table = e.get(data, OffsetData::pCellFileOffsets).addr();
                let offset = e
                    .mem
                    .u32(table.wrapping_add((cell_index as u32).wrapping_mul(4)));
                if offset == 0 {
                    continue;
                }
                let base = e.get(data, OffsetData::iFileOffset);
                let arg0 = offset.wrapping_add(base);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_23a0, crate::forms::plugin_loading::set_offset(e, crate::word_as(file), crate::word_as(arg0)); registers file, arg0);
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2660,
                    crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
                ) != RECORD_TYPE_CELL
                {
                    continue;
                }
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_26b0,
                    crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
                ) != CHUNK_EDITOR_ID
                {
                    continue;
                }
                let size = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                ) + 1;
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
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0u32)); registers file, buffer, 0u32);
                let differs = e.call(EDITOR_ID_COMPARE, &args![buffer, editor_id]).i32();
                if differs == 0 {
                    e.mem.set_i32(out_x.addr(), x);
                    e.mem.set_i32(out_y.addr(), y);
                    engine_core::typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_1030,
                        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
                    );
                    return true;
                }
                engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
                );
            }
        }
    }
    false
}

// Typed from 00585ee0
pub fn find_land_data_in_file(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    x: i32,
    y: i32,
    out_file: Ptr,
    out_offset: Ptr,
) -> bool {
    e.mem.set_u32(out_file.addr(), 0);
    e.mem.set_u32(out_offset.addr(), 0);

    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    ))
    .ptr::<TESWorldSpace>()
    .is_null()
    {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        return typed_call!(crate::cell_refs::FAMILY, 0x0058_5ee0, crate::cell_refs::world_terrain::find_land_data_in_file(e, parent, x, y, out_file, out_offset); inline);
    }
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_04e0,
        crate::cell_refs::cell_file::file_count(e, crate::word_as(this))
    ))
    .u32();
    for index in (0..count).rev() {
        let file = form_get_file(e, this.addr(), index);
        let file = thread_safe_file(e, file);
        if !file.is_null()
            && e.call(FIND_CELL_IN_FILE, &args![this, file, x, y]).bool()
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_0f60,
                crate::cell_refs::cell_file::find_land_data_in_file(e, crate::word_as(file))
            )
        {
            e.mem.set_u32(out_file.addr(), file.addr());
            let offset = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_7bb0,
                crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))
            );
            e.mem.set_u32(out_offset.addr(), offset);
            return true;
        }
    }
    false
}

// Typed from 00585fe0
pub fn inherited_climate(e: &mut Engine, this: Ptr<TESWorldSpace>) -> Ptr {
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(4u32)
        )
    ))
    .ptr::<TESWorldSpace>();
    if !parent.is_null() {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(4u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        typed_call!(crate::cell_refs::FAMILY, 0x0058_5fe0, crate::cell_refs::world_terrain::inherited_climate(e, parent); inline)
    } else {
        e.get(this, TESWorldSpace::pClimate)
    }
}

// Typed from 00586020
pub fn inherited_image_space(e: &mut Engine, this: Ptr<TESWorldSpace>) -> Ptr {
    let mut image_space = e.get(this, TESWorldSpace::pImageSpace);
    if image_space.is_null() {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(5u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        if !parent.is_null() {
            let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0058_6390,
                crate::game_update::cell_frame::world_parent_for(
                    e,
                    crate::word_as(this),
                    crate::word_as(5u32)
                )
            ))
            .ptr::<TESWorldSpace>();
            image_space = typed_call!(crate::cell_refs::FAMILY, 0x0058_6020, crate::cell_refs::world_terrain::inherited_image_space(e, parent); inline);
        }
    }
    image_space
}

// Typed from 00586070
pub fn inherited_water(e: &mut Engine, this: Ptr<TESWorldSpace>) -> Ptr {
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(3u32)
        )
    ))
    .ptr::<TESWorldSpace>();
    if !parent.is_null() {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(3u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        typed_call!(crate::cell_refs::FAMILY, 0x0058_6070, crate::cell_refs::world_terrain::inherited_water(e, parent); inline)
    } else if !e.get(this, TESWorldSpace::pWorldWater).is_null() {
        e.get(this, TESWorldSpace::pWorldWater)
    } else {
        e.global::<Ptr>(DEFAULT_WATER)
    }
}

// Typed from 005860c0
pub fn inherited_distant_water(e: &mut Engine, this: Ptr<TESWorldSpace>) -> Ptr {
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    ))
    .ptr::<TESWorldSpace>();
    if !parent.is_null() {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        typed_call!(crate::cell_refs::FAMILY, 0x0058_60c0, crate::cell_refs::world_terrain::inherited_distant_water(e, parent); inline)
    } else if !e.get(this, TESWorldSpace::pLODWater).is_null() {
        e.get(this, TESWorldSpace::pLODWater)
    } else {
        e.global::<Ptr>(DEFAULT_WATER)
    }
}

// Typed from 00586400
pub fn get_world_map_data(e: &mut Engine, this: Ptr<TESWorldSpace>) -> Ptr {
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(2u32)
        )
    ))
    .ptr::<TESWorldSpace>();
    if !parent.is_null() {
        let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(2u32)
            )
        ))
        .ptr::<TESWorldSpace>();
        typed_call!(crate::cell_refs::FAMILY, 0x0058_6400, crate::cell_refs::world_terrain::get_world_map_data(e, parent.cast()); inline)
    } else {
        this.at(TESWorldSpace::WorldMapData).cast()
    }
}

// Typed from 00586990
#[allow(clippy::too_many_arguments)]
pub fn get_grass_for_location(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    out: Ptr,
    count: u32,
) {
    e.with_stack(0x6c + 12, |e, block| {
        let points = block.addr();
        let centre = block.addr() + 0x6c;
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1050, crate::dispatch::math::construct_array(e, crate::word_as(points), 0xCu32, crate::word_as(9u32), crate::word_as(LOCAL_STRUCT_CONSTRUCT)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, centre));
        let handler = e.global::<u32>(DATA_HANDLER_POINTER);
        if handler == 0 || count == 0 {
            return;
        }
        let two = e.global::<f64>(DOUBLE_TWO);
        let centre_x = crate::native::to_float((x1 as f64 + x2 as f64) / two);
        let centre_y = crate::native::to_float((y1 as f64 + y2 as f64) / two);
        e.mem.set_f32(centre, centre_x);
        e.mem.set_f32(centre + 4, centre_y);
        e.mem.set_f32(centre + 8, 0.0);
        let step_x = crate::native::to_float((x2 as f64 - x1 as f64) / two);
        let step_y = crate::native::to_float((y2 as f64 - y1 as f64) / two);
        let cell = e
            .call(
                DATA_HANDLER_CELL_FROM_COORD,
                &args![handler, centre_x, centre_y, this, 0u32],
            )
            .u32();
        if cell == 0 || engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_7110, crate::cell_refs::components::tes_object_cell_get_region_list(e, crate::word_as(cell), true); words cell, 1u32).addr() == 0 {
            return;
        }
        for i in 0..9u32 {
            let at = points + i * 12;
            e.mem
                .set_f32(at, crate::native::to_float((i % 3) as f64 * step_x as f64 + x1 as f64));
            e.mem
                .set_f32(at + 4, crate::native::to_float((i / 3) as f64 * step_y as f64 + y1 as f64));
            e.mem.set_f32(at + 8, 0.0);
        }
        let manager = engine_core::typed_call!(crate::interface::FAMILY, 0x0074_0940, crate::interface::caravan_menu::fn_00740940(e, crate::word_as(handler)));
        let region_list = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_7110, crate::cell_refs::components::tes_object_cell_get_region_list(e, crate::word_as(cell), true); words cell, 1u32).addr();
        let derived = e
            .call(
                REGION_LIST_GET_DERIVED_DATA,
                &args![region_list, 6u32, centre, this],
            )
            .u32();
        let region_data = e.vcall(manager, 0x18, &args![derived]).u32();
        if region_data == 0 {
            return;
        }
        let list = new_list(e);
        for first_pass in [true, false] {
            let head = e.vcall(region_data, 0x28, &args![]).u32();
            let mut node = if head != 0 { head + 4 } else { 0 };
            while node != 0 {
                let item = list_item(e, node);
                let form = if item != 0 {
                    e.vcall(item, 4, &args![]).u32()
                } else {
                    0
                };
                let wanted = item != 0
                    && {
                        let slot_c = e.vcall(item, 0xc, &args![]).u32();
                        (slot_c != 0) == first_pass
                    }
                    && form != 0
                    && e.vcall(form, 0x180, &args![]).u8() != 0
                    && e.vcall(item, 0x18, &args![centre, this, 0u32]).f64()
                        != e.global::<f64>(DOUBLE_ZERO);
                if wanted {
                    let entry = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 8u32)).addr();
                    e.mem.set_u32(entry, item);
                    let weight = e.vcall(form, 0x180, &args![]).u8();
                    let hundred = e.global::<f64>(DOUBLE_HUNDRED);
                    e.mem.set_f32(entry + 4, crate::native::to_float(weight as f64 / hundred));
                    list_add(e, list, entry);
                }
                node = list_next(e, node);
            }
        }
        if list == 0 || list_is_empty(e, list) {
            if list != 0 {
                engine_core::typed_call!(crate::scene::FAMILY, 0x0047_02f0, crate::scene::containers::list_delete(e, crate::word_as(list), 1u32));
            }
            return;
        }
        grass_entries(e, this, out, count, points, list);
    });
}

// Typed from 00587520
pub fn split_cell_key(e: &mut Engine, key: u32, out_x: Ptr, out_y: Ptr) {
    e.mem.set_u16(out_x.addr(), (key >> 16) as u16);
    e.mem.set_u16(out_y.addr(), crate::word_as::<u16>(key));
}

// Typed from 005875a0
pub fn get_cell_from_cell_coord(e: &mut Engine, this: Ptr<TESWorldSpace>, x: i32, y: i32) -> Ptr {
    if x > 0x7fff || y > 0x7fff || x < -0x8000 || y < -0x8000 {
        e.call(LOG, &args![MSG_INVALID_CELL_COORD, -0x8000i32, 0x7fffu32]);
        return Ptr::new(0);
    }
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(crate::word_as::<i16>(x)), crate::word_as(crate::word_as::<i16>(y))); words crate::word_as::<i16>(x), crate::word_as::<i16>(y));
    let map = e.get(this, TESWorldSpace::pCellMap).addr();
    let (found, cell) = map_get(e, map, key);
    if found {
        Ptr::new(cell)
    } else {
        Ptr::new(0)
    }
}

// Typed from 00587630
pub fn get_cell_from_key(e: &mut Engine, this: Ptr<TESWorldSpace>, key: u32) -> Ptr {
    let map = e.get(this, TESWorldSpace::pCellMap).addr();
    let (found, cell) = map_get(e, map, key);
    if found {
        Ptr::new(cell)
    } else {
        Ptr::new(0)
    }
}

// Typed from 00587670
pub fn add_cell(e: &mut Engine, this: Ptr<TESWorldSpace>, cell: Ptr) -> bool {
    if cell.is_null()
        || engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
    {
        return false;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_16c0,
        crate::cell_refs::cell_members::is_persistent(e, crate::word_as(cell))
    ) {
        if !e.get(this, TESWorldSpace::pPersistentCell).is_null() {
            return false;
        }
        e.set(this, TESWorldSpace::pPersistentCell, cell);
    } else {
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
        let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(crate::word_as::<i16>(x)), crate::word_as(crate::word_as::<i16>(y))); words crate::word_as::<i16>(x), crate::word_as::<i16>(y));
        let map = e.get(this, TESWorldSpace::pCellMap).addr();
        let (found, existing) = map_get(e, map, key);
        if found {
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
            let name = e.vcall(existing, SLOT_EDITOR_ID, &args![]).u32();
            let existing_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, existing));
            e.call(LOG, &args![MSG_CELL_EXISTS, existing_id, name, x, y]);
            return false;
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(cell)
            )
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_de10,
        crate::cell_refs::cell_members::set_world_space(
            e,
            crate::word_as(cell),
            crate::word_as(this)
        )
    );
    true
}

// Typed from 00587760
pub fn release_cell(e: &mut Engine, this: Ptr<TESWorldSpace>, cell: Ptr) {
    if cell.is_null()
        || engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
    {
        return;
    }
    let key = cell_key(e, cell.addr());
    let map = e.get(this, TESWorldSpace::pCellMap).addr();
    let (found, stored) = map_get(e, map, key);
    if found && stored == cell.addr() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0040_5430,
            crate::ai::combat_threat_map::remove_at(e, crate::word_as(map), crate::word_as(key))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_de10,
            crate::cell_refs::cell_members::set_world_space(e, crate::word_as(cell), 0u32)
        );
    }
}

// Typed from 005877e0
pub fn delete_world_cells(e: &mut Engine, this: Ptr<TESWorldSpace>) {
    let map = e.get(this, TESWorldSpace::pCellMap).addr();
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    ) {
        let mut position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        while position != 0 {
            let (next, _key, cell) = map_get_next(e, map, position);
            position = next;
            if cell != 0 {
                e.vcall(cell, 0x10, &args![1u32]);
            }
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
}

// Typed from 00587870
pub fn overlapping_multibounds(e: &mut Engine, this: Ptr<TESWorldSpace>, cell: Ptr) -> Ptr {
    let mut list = 0;
    let map = e.get(this, TESWorldSpace::pOverlappedMultiboundMap).addr();
    if map != 0 {
        let key = cell_key(e, cell.addr());
        list = map_get(e, map, key).1;
    }
    Ptr::new(list)
}

// Typed from 005878d0
pub fn add_multi_bound_ref(e: &mut Engine, this: Ptr<TESWorldSpace>, reference: Ptr) {
    if reference.is_null()
        || !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f90,
            crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(
                e,
                crate::word_as(reference)
            )
        )
    {
        return;
    }
    let extent = e
        .call(REFERENCE_MULTIBOUND_HALF_EXTENT, &args![reference])
        .u32();
    let radius = e.with_stack(12, |e, copy| {
        for word in 0..3 {
            let value = e.mem.u32(extent + word * 4);
            e.mem.set_u32(copy.addr() + word * 4, value);
        }
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(copy))
        )
    });
    let position = |e: &mut Engine, axis: u32| -> f32 {
        let at = e.vcall(reference.addr(), SLOT_POSITION, &args![]).u32();
        e.mem.f32(at + axis * 4)
    };
    let low_x = crate::native::to_float(position(e, 0) as f64 - radius as f64);
    let low_x = cell_coordinate(e, low_x);
    let low_y = crate::native::to_float(position(e, 1) as f64 - radius as f64);
    let low_y = cell_coordinate(e, low_y);
    let high_x = crate::native::to_float(position(e, 0) as f64 + radius as f64);
    let high_x = cell_coordinate(e, high_x);
    let high_y = crate::native::to_float(position(e, 1) as f64 + radius as f64);
    let high_y = cell_coordinate(e, high_y);
    let own_x = position(e, 0);
    let own_x = cell_coordinate(e, own_x);
    let own_y = position(e, 1);
    let own_y = cell_coordinate(e, own_y);
    let mut x = low_x;
    while x <= high_x {
        let mut y = low_y;
        while y <= high_y {
            if (x != own_x || y != own_y)
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_9940,
                    crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_intersects_cell(
                        e,
                        crate::word_as(reference),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                )
            {
                if e.get(this, TESWorldSpace::pOverlappedMultiboundMap)
                    .is_null()
                {
                    let block = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(LIST_MAP_SIZE))
                    )
                    .addr();
                    let map = if block == 0 {
                        0
                    } else {
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0058_8fa0,
                            crate::cell_refs::operations::tesworldspace_construct(
                                e,
                                crate::word_as(block),
                                crate::word_as(MULTIBOUND_MAP_BUCKETS)
                            )
                        )
                        .addr()
                    };
                    e.set(this, TESWorldSpace::pOverlappedMultiboundMap, Ptr::new(map));
                }
                let map = e.get(this, TESWorldSpace::pOverlappedMultiboundMap).addr();
                let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(crate::word_as::<i16>(x)), crate::word_as(crate::word_as::<i16>(y))); words crate::word_as::<i16>(x), crate::word_as::<i16>(y));
                let (_, mut list) = map_get(e, map, key);
                if list == 0 {
                    list = new_list(e);
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_4700,
                        crate::save::refs::set_at(
                            e,
                            crate::word_as(map),
                            crate::word_as(key),
                            crate::word_as(list)
                        )
                    );
                }
                list_add(e, list, reference.addr());
            }
            y += 1;
        }
        x += 1;
    }
}

// Typed from 00587bb0
pub fn delete_multibound_data(e: &mut Engine, this: Ptr<TESWorldSpace>) {
    let map = e.get(this, TESWorldSpace::pOverlappedMultiboundMap).addr();
    if map == 0 {
        return;
    }
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    while position != 0 {
        let (next, _key, list) = map_get_next(e, map, position);
        position = next;
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
    let map = e.get(this, TESWorldSpace::pOverlappedMultiboundMap).addr();
    if map != 0 {
        e.vcall(map, 0, &args![1u32]);
    }
    e.set(this, TESWorldSpace::pOverlappedMultiboundMap, Ptr::new(0));
}

// Typed from 00587c80
pub fn is_fixed_ref(e: &mut Engine, reference: Ptr) -> bool {
    if reference.is_null() {
        return false;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if base == 0 {
        return false;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    matches!(
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32(),
        0xd | 0x15 | 0x1b | 0x1c | 0x20 | 0x21 | 0x25 | 0x26 | 0x27 | 0x2c | 0x2d
    )
}

// Typed from 00587d10
pub fn add_to_persistent_ref_data(e: &mut Engine, this: Ptr<TESWorldSpace>, reference: Ptr) {
    if reference.is_null()
        || engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(reference))
        )
    {
        return;
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(PERSISTENT_REF_LOCK), 0u32)
    );
    if !typed_call!(crate::cell_refs::FAMILY, 0x0058_7c80, crate::cell_refs::world_terrain::is_fixed_ref(e, reference); inline)
    {
        let list = this.at(TESWorldSpace::MobilePersistentRefList).addr();
        list_add(e, list, reference.addr());
    } else {
        let position = e.vcall(reference.addr(), SLOT_POSITION, &args![]).u32();
        let key = {
            let parameters = args![Ptr::<()>::new(position)];
            e.inline_helper().call(0x0058_7440, &parameters).u32()
        };
        let map = this.at(TESWorldSpace::FixedPersistentRefMap).addr();
        let (_, mut list) = map_get(e, map, key);
        if list == 0 {
            list = new_list(e);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(key),
                    crate::word_as(list)
                )
            );
        }
        list_add(e, list, reference.addr());
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(PERSISTENT_REF_LOCK))
    );
}

// Typed from 00587e40
pub fn remove_from_persistent_ref_data(e: &mut Engine, this: Ptr<TESWorldSpace>, reference: Ptr) {
    if reference.is_null()
        || engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(reference))
        )
    {
        return;
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(PERSISTENT_REF_LOCK), 0u32)
    );
    if !typed_call!(crate::cell_refs::FAMILY, 0x0058_7c80, crate::cell_refs::world_terrain::is_fixed_ref(e, reference); inline)
    {
        let list = this.at(TESWorldSpace::MobilePersistentRefList).addr();
        list_remove(e, list, reference.addr());
    } else {
        let position = e.vcall(reference.addr(), SLOT_POSITION, &args![]).u32();
        let key = {
            let parameters = args![Ptr::<()>::new(position)];
            e.inline_helper().call(0x0058_7440, &parameters).u32()
        };
        let map = this.at(TESWorldSpace::FixedPersistentRefMap).addr();
        let (_, list) = map_get(e, map, key);
        if list != 0 {
            list_remove(e, list, reference.addr());
            if list_is_empty(e, list) {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(map),
                        crate::word_as(key)
                    )
                );
            }
        }
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(PERSISTENT_REF_LOCK))
    );
}

// Typed from 00587f40
pub fn clear_persistent_references(e: &mut Engine, this: Ptr<TESWorldSpace>) {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(PERSISTENT_REF_LOCK), 0u32)
    );
    let mobile = this.at(TESWorldSpace::MobilePersistentRefList).addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(mobile))
    );
    let map = this.at(TESWorldSpace::FixedPersistentRefMap).addr();
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    while position != 0 {
        let (next, _key, list) = map_get_next(e, map, position);
        position = next;
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(PERSISTENT_REF_LOCK))
    );
}

// Typed from 00588150
pub fn assign_persistent_refs_to_cell(e: &mut Engine, this: Ptr<TESWorldSpace>, cell: Ptr) {
    if cell.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(PERSISTENT_REF_LOCK), 0u32)
    );
    let key = cell_key(e, cell.addr());
    let map = this.at(TESWorldSpace::FixedPersistentRefMap).addr();
    let (_, mut node) = map_get(e, map, key);
    while node != 0 && !list_is_empty(e, node) {
        let reference = list_item(e, node);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(cell), crate::word_as(reference), crate::word_as(0u32)); registers cell, reference, 0u32);
        node = list_next(e, node);
    }
    let mut node = this.at(TESWorldSpace::MobilePersistentRefList).addr();
    while node != 0 && !list_is_empty(e, node) {
        let reference = list_item(e, node);
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        ) != cell.addr()
        {
            let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
            if engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0055_0200,
                crate::game_update::frame::cell_holds_point(
                    e,
                    crate::word_as(cell),
                    crate::word_as(position)
                )
            ) {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_8230, crate::cell_refs::scene_effects::tes_object_cell_add_reference(e, crate::word_as(cell), crate::word_as(reference), crate::word_as(0u32)); registers cell, reference, 0u32);
            }
        }
        node = list_next(e, node);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(PERSISTENT_REF_LOCK))
    );
}

// Typed from 005882a0
pub fn build_map_marker_list(e: &mut Engine, this: Ptr<TESWorldSpace>, all: u8) -> Ptr {
    build_world_list(
        e,
        this,
        all,
        |e, world, all| typed_call!(crate::cell_refs::FAMILY, 0x0058_82a0, crate::cell_refs::world_terrain::build_map_marker_list(e,world,all); inline),
        0x0058_84e0,
    )
}

// Typed from 005883c0
pub fn build_secondary_markers(e: &mut Engine, this: Ptr<TESWorldSpace>, all: u8) -> Ptr {
    build_world_list(
        e,
        this,
        all,
        |e, world, all| typed_call!(crate::cell_refs::FAMILY, 0x0058_83c0, crate::cell_refs::world_terrain::build_secondary_markers(e,world,all); inline),
        0x0058_8520,
    )
}

// Typed from 00588560
pub fn cell_by_editor_id(e: &mut Engine, this: Ptr<TESWorldSpace>, name: Ptr) -> Ptr {
    let mut found = 0;
    if !name.is_null() {
        let map = e.get(this, TESWorldSpace::pCellMap).addr();
        let mut position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        while position != 0 && found == 0 {
            let (next, _key, cell) = map_get_next(e, map, position);
            position = next;
            if cell != 0 {
                let editor_id = e.vcall(cell, SLOT_EDITOR_ID, &args![]).u32();
                if e.call(EDITOR_ID_COMPARE, &args![editor_id, name]).i32() == 0 {
                    found = cell;
                }
            }
        }
    }
    Ptr::new(found)
}

// Typed from 005885f0
#[allow(clippy::too_many_arguments)]
pub fn visit_cell_rings(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    centre: Ptr,
    radius: f32,
    second_centre: Ptr,
    second_radius: f32,
    visitor: u32,
    context: u32,
) {
    if visitor == 0 {
        return;
    }
    let mut cells_in_ring = 1;
    let mut side = 0;
    let x = e.mem.f32(centre.addr());
    let mut cell_x = float_to_int(e, x) >> 12;
    let y = e.mem.f32(centre.addr() + 4);
    let mut cell_y = float_to_int(e, y) >> 12;
    let cell = typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, this, cell_x, cell_y); inline);
    let visit = |e: &mut Engine, cell: Ptr| -> bool {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_da20,
            crate::cell_refs::cell_walks::references_in_range(
                e,
                crate::word_as(cell),
                crate::word_as(centre),
                crate::word_as(radius),
                crate::word_as(second_centre),
                crate::word_as(second_radius),
                crate::word_as(visitor),
                crate::word_as(context)
            )
        )
    };
    if !cell.is_null() && !visit(e, cell) {
        return;
    }

    let ring_cell = |e: &mut Engine,
                     cell_x: &mut i32,
                     cell_y: &mut i32,
                     step_x: i32,
                     step_y: i32,
                     side: i32,
                     count: &mut i32|
     -> bool {
        for _ in 0..side {
            let cell = typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, this, *cell_x, *cell_y); inline);
            if !cell.is_null()
                && within_limit(e, cell, centre, radius, second_centre, second_radius)
            {
                *count += 1;
                if !visit(e, cell) {
                    return false;
                }
            }
            *cell_x += step_x;
            *cell_y += step_y;
        }
        true
    };
    while cells_in_ring != 0 {
        cell_x -= 1;
        cell_y -= 1;
        side += 2;
        cells_in_ring = 0;
        if !ring_cell(e, &mut cell_x, &mut cell_y, 1, 0, side, &mut cells_in_ring) {
            return;
        }
        if !ring_cell(e, &mut cell_x, &mut cell_y, 0, 1, side, &mut cells_in_ring) {
            return;
        }
        if !ring_cell(e, &mut cell_x, &mut cell_y, -1, 0, side, &mut cells_in_ring) {
            return;
        }
        if !ring_cell(e, &mut cell_x, &mut cell_y, 0, -1, side, &mut cells_in_ring) {
            return;
        }
    }
    let persistent = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if persistent != 0 {
        visit(e, Ptr::new(persistent));
    }
}

// Typed from 00588a90
pub fn find_file_offsets(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> Ptr {
    let node = first_master_file(e, file.addr());
    let map = this.at(TESWorldSpace::OffsetDataMap).addr();
    let (found, data) = map_get(e, map, node);
    Ptr::new(if found { data } else { 0 })
}

// Typed from 00588b00
pub fn create_offset_data(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> Ptr<OffsetData> {
    let node = first_master_file(e, file.addr());
    let map = this.at(TESWorldSpace::OffsetDataMap).addr();
    let (found, mut data) = map_get(e, map, node);
    if !found || data == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(OFFSET_DATA_SIZE))
        )
        .addr();
        data = if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_8c50,
                crate::cell_refs::methods::tesworldspace_construct(e, crate::word_as(block))
            )
            .addr()
        };
        let data_ptr = Ptr::<OffsetData>::new(data);
        e.set(data_ptr, OffsetData::pCellFileOffsets, Ptr::new(0));
        e.set(data_ptr, OffsetData::iFileOffset, 0);
        let maximum = e.global::<f32>(FLOAT_MAX_VALUE);
        let corner = e.with_stack(8, |e, point| {
            let at = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(point),
                    crate::word_as(maximum),
                    crate::word_as(maximum)
                )
            )
            .addr();
            (e.mem.u32(at), e.mem.u32(at + 4))
        });
        e.mem.set_u32(data + 4, corner.0);
        e.mem.set_u32(data + 8, corner.1);
        let minimum = e.global::<f32>(FLOAT_MIN_VALUE);
        let corner = e.with_stack(8, |e, point| {
            let at = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(point),
                    crate::word_as(minimum),
                    crate::word_as(minimum)
                )
            )
            .addr();
            (e.mem.u32(at), e.mem.u32(at + 4))
        });
        e.mem.set_u32(data + 0xc, corner.0);
        e.mem.set_u32(data + 0x10, corner.1);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(map),
                crate::word_as(node),
                crate::word_as(data)
            )
        );
    }
    Ptr::new(data)
}

// Typed from 00588c80
pub fn clear_offset_map(e: &mut Engine, this: Ptr<TESWorldSpace>) {
    let map = this.at(TESWorldSpace::OffsetDataMap).addr();
    let mut position = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    while position != 0 {
        let (next, _key, data) = map_get_next(e, map, position);
        position = next;
        let table = e.mem.u32(data);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(table))
        );
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(data))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0053_9960,
            build_quadrant_materials(Ptr<TESObjectLAND>) -> bool
        ),
        entry!(0x0053_a090, update_mesh(Ptr<TESObjectLAND>, u8, u32)),
        entry!(
            0x0053_a5e0,
            texture_at_position(Ptr<TESObjectLAND>, Ptr) -> u32
        ),
        entry!(
            0x0053_a630,
            dominant_texture(Ptr<TESObjectLAND>, u8, u16) -> u32
        ),
        entry!(
            0x0053_a7a0,
            default_opacity(Ptr<TESObjectLAND>, u8, u16) -> f32
        ),
        entry!(
            0x0053_a830,
            layer_opacity(Ptr<TESObjectLAND>, u8, u16, u16) -> f32
        ),
        entry!(
            0x0053_a8a0,
            set_layer_opacity(Ptr<TESObjectLAND>, u8, u16, u16, f32)
        ),
        entry!(0x0053_a940, discard_weak_layers(Ptr<TESObjectLAND>)),
        entry!(
            0x0053_abb0,
            remove_texture_layer(Ptr<TESObjectLAND>, u8, u16)
        ),
        entry!(
            0x0053_ace0,
            swap_default_texture(Ptr<TESObjectLAND>, u8, u16)
        ),
        entry!(
            0x0053_ae30,
            total_layer_opacity(Ptr<TESObjectLAND>, u8, u16) -> f32
        ),
        entry!(0x0053_aeb0, merge_texture_layers(Ptr<TESObjectLAND>)),
        entry!(
            0x0053_b450,
            vertex_world_position(Ptr<TESObjectLAND>, Ptr, u8, u16, Ptr, Ptr) -> Ptr
        ),
        entry!(
            0x0053_b550,
            get_coord_data(Ptr<TESObjectLAND>, Ptr<CoordData>, Ptr, bool) -> bool
        ),
        entry!(0x0053_bc10, build_grass_records(Ptr<TESObjectLAND>) -> bool),
        entry!(
            0x0053_ca80,
            lookup_grass_record(Ptr<TESObjectLAND>, i32, i32) -> u32
        ),
        entry!(
            0x0053_caf0,
            vertex_position_and_normal(Ptr<TESObjectLAND>, Ptr<CoordData>, Ptr, Ptr) -> bool
        ),
        entry!(0x0053_d1a0, ni_point3_unit_cross(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x0053_d330,
            find_neighbours(Ptr<TESObjectLAND>, Ptr, bool, Ptr)
        ),
        entry!(
            0x0053_d8f0,
            compute_border_normals(Ptr<TESObjectLAND>, Ptr, Ptr)
        ),
        entry!(
            0x0053_da60,
            contains_world_point(Ptr<TESObjectLAND>, Ptr, Ptr) -> bool
        ),
        entry!(
            0x0053_db20,
            update_neighbour_normals(Ptr<TESObjectLAND>) -> bool
        ),
        entry!(
            0x0053_df30,
            rebuild_triangle_normals(Ptr<TESObjectLAND>, Ptr)
        ),
        entry!(
            0x0053_f0e0,
            mesh_at_position(Ptr<TESObjectLAND>, Ptr) -> Ptr
        ),
        entry!(
            0x0053_f180,
            get_land_height(Ptr<TESObjectLAND>, Ptr, Ptr) -> bool
        ),
        entry!(
            0x0053_f390,
            quadrant_extents(Ptr<TESObjectLAND>, Ptr, i32) -> Ptr
        ),
        entry!(
            0x0053_f440,
            get_min_max_land_height(Ptr<TESObjectLAND>, Ptr) -> Ptr
        ),
        entry!(
            0x0053_f570,
            vertex_colour_at_position(Ptr<TESObjectLAND>, Ptr, Ptr) -> bool
        ),
        entry!(0x0053_fa40, build_border(Ptr<TESObjectLAND>, bool)),
        entry!(
            0x0054_00e0,
            init_distant_texture_blending(Ptr<TESObjectLAND>)
        ),
        entry!(
            0x0054_05a0,
            initialize_land_data(Ptr<LoadedLandData>) -> Ptr<LoadedLandData>
        ),
        entry!(0x0054_0860, resize_byte_array(Ptr, u32, i32)),
        entry!(0x0058_3360, load_partial(Ptr<TESWorldSpace>, Ptr) -> bool),
        entry!(0x0058_4170, save_world_chunks(Ptr<TESWorldSpace>)),
        entry!(
            0x0058_4530,
            cell_grid_index(Ptr<TESWorldSpace>, Ptr, i32, i32) -> i32
        ),
        entry!(0x0058_45e0, init_item(Ptr<TESWorldSpace>)),
        entry!(
            0x0058_4be0,
            save_before_form(Ptr<TESWorldSpace>, Ptr) -> bool
        ),
        entry!(
            0x0058_4d40,
            save_before_group(Ptr<TESWorldSpace>, Ptr) -> bool
        ),
        entry!(
            0x0058_4e60,
            duplicate_world(Ptr<TESWorldSpace>, u8, Ptr) -> Ptr
        ),
        entry!(0x0058_4fa0, copy_world(Ptr<TESWorldSpace>, Ptr)),
        entry!(0x0058_5250, compare_worlds(Ptr<TESWorldSpace>, Ptr) -> bool),
        entry!(
            0x0058_57b0,
            adjust_cell_offsets(Ptr<TESWorldSpace>, Ptr, u32)
        ),
        entry!(
            0x0058_5940,
            get_ext_cell_data_from_file_by_editor_id(Ptr<TESWorldSpace>, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x0058_5ee0,
            find_land_data_in_file(Ptr<TESWorldSpace>, i32, i32, Ptr, Ptr) -> bool
        ),
        entry!(0x0058_5fe0, inherited_climate(Ptr<TESWorldSpace>) -> Ptr),
        entry!(
            0x0058_6020,
            inherited_image_space(Ptr<TESWorldSpace>) -> Ptr
        ),
        entry!(0x0058_6070, inherited_water(Ptr<TESWorldSpace>) -> Ptr),
        entry!(
            0x0058_60c0,
            inherited_distant_water(Ptr<TESWorldSpace>) -> Ptr
        ),
        entry!(0x0058_6400, get_world_map_data(Ptr<TESWorldSpace>) -> Ptr),
        entry!(
            0x0058_6990,
            get_grass_for_location(Ptr<TESWorldSpace>, f32, f32, f32, f32, Ptr, u32)
        ),
        entry!(0x0058_7520, split_cell_key(u32, Ptr, Ptr)),
        entry!(
            0x0058_75a0,
            get_cell_from_cell_coord(Ptr<TESWorldSpace>, i32, i32) -> Ptr
        ),
        entry!(
            0x0058_7630,
            get_cell_from_key(Ptr<TESWorldSpace>, u32) -> Ptr
        ),
        entry!(0x0058_7670, add_cell(Ptr<TESWorldSpace>, Ptr) -> bool),
        entry!(0x0058_7760, release_cell(Ptr<TESWorldSpace>, Ptr)),
        entry!(0x0058_77e0, delete_world_cells(Ptr<TESWorldSpace>)),
        entry!(
            0x0058_7870,
            overlapping_multibounds(Ptr<TESWorldSpace>, Ptr) -> Ptr
        ),
        entry!(0x0058_78d0, add_multi_bound_ref(Ptr<TESWorldSpace>, Ptr)),
        entry!(0x0058_7bb0, delete_multibound_data(Ptr<TESWorldSpace>)),
        entry!(0x0058_7c80, is_fixed_ref(Ptr) -> bool),
        entry!(
            0x0058_7d10,
            add_to_persistent_ref_data(Ptr<TESWorldSpace>, Ptr)
        ),
        entry!(
            0x0058_7e40,
            remove_from_persistent_ref_data(Ptr<TESWorldSpace>, Ptr)
        ),
        entry!(0x0058_7f40, clear_persistent_references(Ptr<TESWorldSpace>)),
        entry!(
            0x0058_8150,
            assign_persistent_refs_to_cell(Ptr<TESWorldSpace>, Ptr)
        ),
        entry!(
            0x0058_82a0,
            build_map_marker_list(Ptr<TESWorldSpace>, u8) -> Ptr
        ),
        entry!(
            0x0058_83c0,
            build_secondary_markers(Ptr<TESWorldSpace>, u8) -> Ptr
        ),
        entry!(
            0x0058_8560,
            cell_by_editor_id(Ptr<TESWorldSpace>, Ptr) -> Ptr
        ),
        entry!(
            0x0058_85f0,
            visit_cell_rings(Ptr<TESWorldSpace>, Ptr, f32, Ptr, f32, u32, u32)
        ),
        entry!(
            0x0058_8a90,
            find_file_offsets(Ptr<TESWorldSpace>, Ptr) -> Ptr
        ),
        entry!(
            0x0058_8b00,
            create_offset_data(Ptr<TESWorldSpace>, Ptr) -> Ptr<OffsetData>
        ),
        entry!(0x0058_8c80, clear_offset_map(Ptr<TESWorldSpace>)),
    ]
}
