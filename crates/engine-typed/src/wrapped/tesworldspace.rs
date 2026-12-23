use engine_core::prelude::*;
use engine_core::x87::x87_quiet;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESWorldSpace` (Xbox PDB), 0xEC bytes on PC (the Xbox class is 0xF4;
    /// see the module notes for the offsets). Only the fields translated
    /// code uses are listed.
    pub struct TESWorldSpace: 0xEC {
        /// `pCellMap` (Xbox PDB): `NiTPointerMap<int, TESObjectCELL *> *`.
        0x30 pCellMap: Ptr,
        /// `pPersistentCell` (Xbox PDB): `TESObjectCELL *`.
        0x34 pPersistentCell: Ptr,
        /// `pTerrainManager` (Xbox PDB): `BGSTerrainManager *`.
        0x3C pTerrainManager: Ptr,
        /// `pClimate` (Xbox PDB): `TESClimate *`. Holds the form ID until
        /// `InitItem` resolves it.
        0x40 pClimate: Ptr,
        /// `pImageSpace` (Xbox PDB): `TESImageSpace *` (form ID until
        /// `InitItem`).
        0x44 pImageSpace: Ptr,
        /// `pImpactSwap` (Xbox PDB): `ImpactSwap *`.
        0x48 pImpactSwap: Ptr,
        /// `cFlags` (Xbox PDB): bit 0 (no cells of its own), bit 1, bit 3
        /// (`GetHasBorderRegion`), bits 4, 5, 6 (inverted by `00586320`) and 7
        /// are read by the accessors translated here.
        0x4C cFlags: u8,
        /// `sParentUseFlags` (Xbox PDB): bit `n` says the world space uses
        /// its parent's value `n`.
        0x4E sParentUseFlags: u16,
        /// `FixedPersistentRefMap` (Xbox PDB): an
        /// `NiTPointerMap<unsigned int, BSSimpleList<TESObjectREFR *> *>`
        /// from a cell key to the fixed persistent references there.
        0x50 FixedPersistentRefMap: Inline<engine_core::types::NiTPointerMap>,
        /// `MobilePersistentRefList` (Xbox PDB): a
        /// `BSSimpleList<TESObjectREFR *>` head.
        0x60 MobilePersistentRefList: Inline<engine_core::types::BSSimpleList>,
        /// `pOverlappedMultiboundMap` (Xbox PDB): an `NiTPointerMap` from a
        /// cell key to the multibound references overlapping that cell.
        0x68 pOverlappedMultiboundMap: Ptr,
        /// `pParentWorld` (Xbox PDB): `TESWorldSpace *` (form ID until
        /// `InitItem`).
        0x70 pParentWorld: Ptr,
        /// `pWorldWater` (Xbox PDB): `TESWaterForm *`.
        0x74 pWorldWater: Ptr,
        /// `pLODWater` (Xbox PDB): `TESWaterForm *`.
        0x78 pLODWater: Ptr,
        /// `fLODWaterHeight` (Xbox PDB).
        0x7C fLODWaterHeight: f32,
        /// `WorldMapData` (Xbox PDB): a [`WorldMapData`].
        0x80 WorldMapData: Inline<WorldMapData>,
        /// `WorldMapOffsetData` (Xbox PDB): a [`WorldMapOffsetData`].
        0x90 WorldMapOffsetData: Inline<WorldMapOffsetData>,
        /// `pMusicType` (Xbox PDB): `BGSMusicType *` (form ID until
        /// `InitItem`).
        0x9C pMusicType: Ptr,
        /// `MinimumCoords` (Xbox PDB, `NiPoint2`): x.
        0xA0 MinimumCoords_x: f32,
        /// `MinimumCoords`: y.
        0xA4 MinimumCoords_y: f32,
        /// `MaximumCoords` (Xbox PDB, `NiPoint2`): x.
        0xA8 MaximumCoords_x: f32,
        /// `MaximumCoords`: y.
        /// `OffsetDataMap` (Xbox PDB): an `NiTMap<TESFile *,
        /// TESWorldSpace::OFFSET_DATA *>`.
        0xB0 OffsetDataMap: Inline<engine_core::types::NiTPointerMap>,
        0xAC MaximumCoords_y: f32,
        /// PC only: the editor ID, a `BSStringT` (the form's name getter,
        /// vtable slot `+0x130`, returns its text).
        0xC0 cEditorID: Inline<engine_core::types::BSStringT>,
        /// `fDefaultLandHeight` (Xbox PDB).
        0xC8 fDefaultLandHeight: f32,
        /// `fDefaultWaterHeight` (Xbox PDB).
        0xCC fDefaultWaterHeight: f32,
        /// `pEncounterZone` (Xbox PDB): `BGSEncounterZone *` (form ID until
        /// `InitItem`).
        0xD0 pEncounterZone: Ptr,
        /// `CanopyShadowTexture` (Xbox PDB): a `TESTexture`, 0xC bytes.
        0xD4 CanopyShadowTexture: u32,
        /// `WaterNoiseTexture` (Xbox PDB): a `TESTexture`, 0xC bytes.
        0xE0 WaterNoiseTexture: u32,
    }
}

layout! {
    /// `WORLD_MAP_DATA` (Xbox PDB), 0x10 bytes.
    pub struct WorldMapData: 0x10 {
        /// `iUsableWidth` (Xbox PDB).
        0x00 iUsableWidth: u32,
        /// `iUsableHeight` (Xbox PDB).
        0x04 iUsableHeight: u32,
        /// `sNWCellX` (Xbox PDB).
        0x08 sNWCellX: i16,
        /// `sNWCellY` (Xbox PDB).
        0x0A sNWCellY: i16,
        /// `sSECellX` (Xbox PDB).
        0x0C sSECellX: i16,
        /// `sSECellY` (Xbox PDB).
        0x0E sSECellY: i16,
    }
}

layout! {
    /// `WORLD_MAP_OFFSET_DATA` (Xbox PDB), 0xC bytes.
    pub struct WorldMapOffsetData: 0x0C {
        /// `fMapScale` (Xbox PDB).
        0x00 fMapScale: f32,
        /// `fMapOffsetX` (Xbox PDB).
        0x04 fMapOffsetX: f32,
        /// `fMapOffsetY` (Xbox PDB).
        0x08 fMapOffsetY: f32,
    }
}

layout! {
    /// `TESWorldSpace::OFFSET_DATA` (Xbox PDB), 0x18 bytes: the table of
    /// exterior cell record offsets one plugin file has for a world space.
    pub struct OffsetData: 0x18 {
        /// `pCellFileOffsets` (Xbox PDB): `u32 *`, one offset per cell of
        /// the grid (0 = none), row by row.
        0x00 pCellFileOffsets: Ptr,
        /// `OffsetMinCoords.x` (Xbox PDB, `NiPoint2` at +4).
        0x04 OffsetMinCoords_x: f32,
        /// `OffsetMinCoords.y`.
        0x08 OffsetMinCoords_y: f32,
        /// `OffsetMaxCoords.x` (Xbox PDB, `NiPoint2` at +0xC).
        0x0C OffsetMaxCoords_x: f32,
        /// `OffsetMaxCoords.y`.
        0x10 OffsetMaxCoords_y: f32,
        /// `iFileOffset` (Xbox PDB): added to the table entries.
        0x14 iFileOffset: u32,
    }
}

/// A four-character chunk tag as the record reader compares it (the bytes
/// in file order, read as a little-endian word).
const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}
/// `float min(a, b)` (`0040ebd0`) and `float max(a, b)` (`00404010`),
/// results in ST0.
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MAX: u32 = 0x0040_4010;
/// `ImpactSwap` (0x15C bytes): constructor (`0058efd0`),
/// destructor with delete flag (`0040f2a0`), `InitItem(world space)`
/// (`0058f210`), `Load` (`0058f180`), `Copy` (`0058f4c0`), `Compare`
/// (`0058f5c0`), `Save` (`0058f080`).
const IMPACT_SWAP_SIZE: u32 = 0x15C;
/// `NiTPointerMap<int, TESObjectCELL *>` (0x10 bytes) constructor with its
/// bucket count (`00589000`), and the map operations `GetFirstPos`
/// (`004b9ba0`), `GetNext(&pos, &key, &value)` (`006b7f20`), `SetAt(key,
/// value)` (`00844700`) and `RemoveAll` (`00438af0`).
const CELL_MAP_SIZE: u32 = 0x10;
/// Hash sizes `Load` gives the cell map: 0x1B59 when `00484e40` is true,
/// else 0x2BD.
const LARGE_CELL_MAP_BUCKETS: u32 = 0x1b59;
const SMALL_CELL_MAP_BUCKETS: u32 = 0x02bd;
const SLOT_SET_EDITOR_ID: u32 = 0x134;

// Globals: record tags initialized in the exe's data.
/// The `GRUP` tag word of group headers.
const GROUP_TAG: u32 = 0x0118_7020;
/// The tag word of cell records.
const CELL_TAG: u32 = 0x0118_72b4;
/// The tag word of a record the cell scan skips whole (`01187338`).
const SKIPPED_RECORD_TAG: u32 = 0x0118_7338;

// Form type and form flag values.
/// Record type of a world space (`'A'`).
const RECORD_TYPE_WORLD_SPACE: u32 = 0x41;

// Chunk tags of the world space record.
const CHUNK_CLIMATE: u32 = tag(b"CNAM");
const CHUNK_DATA: u32 = tag(b"DATA");
const CHUNK_LOD_WATER: u32 = tag(b"NAM3");
const CHUNK_MIN_COORDS: u32 = tag(b"NAM0");
const CHUNK_WATER: u32 = tag(b"NAM2");
const CHUNK_LOD_WATER_HEIGHT: u32 = tag(b"NAM4");
const CHUNK_MAX_COORDS: u32 = tag(b"NAM9");
const CHUNK_IMPACT_FIRST: u32 = tag(b"IMPF");
const CHUNK_IMPACT_SECOND: u32 = tag(b"IMPS");
const CHUNK_EDITOR_ID: u32 = tag(b"EDID");
const CHUNK_OBJECT_BOUNDS: u32 = tag(b"OBND");
const CHUNK_FULL_NAME: u32 = tag(b"FULL");
const CHUNK_ICON: u32 = tag(b"ICON");
const CHUNK_ENCOUNTER_ZONE: u32 = tag(b"XEZN");
const CHUNK_OFFSETS: u32 = tag(b"OFST");
const CHUNK_DEFAULT_HEIGHTS: u32 = tag(b"DNAM");
const CHUNK_IMAGE_SPACE: u32 = tag(b"INAM");
const CHUNK_MAP_DATA: u32 = tag(b"MNAM");
const CHUNK_CANOPY_TEXTURE: u32 = tag(b"NNAM");
const CHUNK_MAP_OFFSET_DATA: u32 = tag(b"ONAM");
const CHUNK_PARENT_USE_FLAGS: u32 = tag(b"PNAM");
const CHUNK_SKIPPED: u32 = tag(b"SNAM");
const CHUNK_PARENT_WORLD: u32 = tag(b"WNAM");
const CHUNK_WATER_NOISE_TEXTURE: u32 = tag(b"XNAM");
const CHUNK_MUSIC_TYPE: u32 = tag(b"ZNAM");
/// The cell record's grid position chunk (`XCLC`).
const CHUNK_CELL_GRID: u32 = tag(b"XCLC");

/// The `OFFSET_DATA` of a file for this world space (`00588a90`).
fn offset_data_of_file(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> Ptr<OffsetData> {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_8a90,
        crate::cell_refs::world_terrain::find_file_offsets(
            e,
            crate::word_as(this),
            crate::word_as(file)
        )
    )
    .into_ret()
    .ptr()
}

/// Swaps one 4-byte value of the loaded data in place.
fn swap_dword(e: &mut Engine, at: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(at), crate::word_as(0u32))
    );
}

// Typed from 00583560
/// `TESWorldSpace::Load`: reads the record chunk by chunk.
pub fn fn_00583560(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> bool {
    let record_type = typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8() as u32;
    if record_type != RECORD_TYPE_WORLD_SPACE {
        return false;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_1c20,
        crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
    {
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_8b00,
            crate::cell_refs::world_terrain::create_offset_data(
                e,
                crate::word_as(this),
                crate::word_as(file)
            )
        )
        .into_ret()
        .ptr::<OffsetData>();
        let offset = typed_call!(
            crate::forms::FAMILY,
            0x0046_7bb0,
            crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        e.set(data, OffsetData::iFileOffset, offset);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        if chunk == 0 {
            break;
        }
        load_chunk(e, this, file, chunk);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    // An empty cell map (and a world space that keeps cells) is replaced.
    let map = e.get(this, TESWorldSpace::pCellMap);
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, map));
    if count == 0
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_61b0,
            crate::cell_refs::records::tes_world_space_c_flags_bit_0_set(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        let map = e.get(this, TESWorldSpace::pCellMap);
        if !map.is_null() {
            e.vcall(map.addr(), 0, &args![1u32]);
        }
        let buckets = if typed_call!(
            crate::forms::FAMILY,
            0x0048_4e40,
            crate::forms::tesform::has_low_id(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            LARGE_CELL_MAP_BUCKETS
        } else {
            SMALL_CELL_MAP_BUCKETS
        };
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(CELL_MAP_SIZE))
        )
        .into_ret()
        .u32();
        let new_map = if block == 0 {
            0
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_9000,
                crate::cell_refs::operations::tesworldspace_construct_3(
                    e,
                    crate::word_as(block),
                    crate::word_as(buckets)
                )
            )
            .addr()
        };
        e.set(this, TESWorldSpace::pCellMap, Ptr::new(new_map));
    }
    true
}

/// One chunk of the world space record (`Load`'s switch).
fn load_chunk(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr, chunk: u32) {
    match chunk {
        CHUNK_CLIMATE => {
            let value = read_chunk_word(e, file);
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ce80,
                crate::task_queue::interface::fn_0087ce80(
                    e,
                    crate::word_as(this),
                    crate::word_as(value)
                )
            );
        }
        CHUNK_DATA => {
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            )
            .into_ret()
            .u32()
                == 4
            {
                let value = read_chunk_word(e, file);
                e.set(this, TESWorldSpace::cFlags, crate::crt::low_byte(value));
            } else {
                let at = this.addr() + 0x4C;
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(at),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        CHUNK_LOD_WATER => {
            let value = read_chunk_word(e, file);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_2a80,
                crate::cell_refs::fields::modelloader_write_u32_at_78(
                    e,
                    crate::word_as(this),
                    crate::word_as(value)
                )
            );
        }
        CHUNK_MIN_COORDS | CHUNK_MAX_COORDS => load_corner_chunk(e, this, file, chunk),
        CHUNK_WATER => {
            let value = read_chunk_word(e, file);
            typed_call!(
                crate::forms::FAMILY,
                0x004f_ebb0,
                crate::forms::fields::bgstalkingactivator_write_u32_at_74(
                    e,
                    crate::word_as(this),
                    crate::word_as(value)
                )
            );
        }
        CHUNK_LOD_WATER_HEIGHT => {
            let bits = read_chunk_word(e, file);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_4150,
                crate::cell_refs::records::set_tes_world_space_f_lod_water_height(
                    e,
                    crate::word_as(this),
                    crate::word_as(x87_quiet(f32::from_bits(bits)))
                )
            );
        }
        CHUNK_IMPACT_FIRST | CHUNK_IMPACT_SECOND => {
            if e.get(this, TESWorldSpace::pImpactSwap).is_null() {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(IMPACT_SWAP_SIZE))
                )
                .into_ret()
                .u32();
                let made = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0058_efd0,
                        crate::forms::lifecycle::impact_swap_construct(e, crate::word_as(block))
                    )
                    .addr()
                };
                e.set(this, TESWorldSpace::pImpactSwap, Ptr::new(made));
            }
            let swap = e.get(this, TESWorldSpace::pImpactSwap);
            typed_call!(
                crate::forms::FAMILY,
                0x0058_f180,
                crate::forms::impact_records::read_impact_swaps(
                    e,
                    crate::word_as(swap),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_EDITOR_ID => {
            let size = typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            )
            .into_ret()
            .u32();
            // The game allocates the chunk size on its stack (rounded up to
            // 16 bytes) and reads with a limit of 0x200.
            e.with_stack((size + 15) & !15, |e, buffer| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(buffer),
                        crate::word_as(0x200u32)
                    )
                );
                e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![buffer]);
            });
        }
        CHUNK_OBJECT_BOUNDS => {
            e.vcall(this.addr(), 0xE0, &args![file]);
        }
        CHUNK_ICON => {
            let texture = this.addr() + 0x24;
            typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(texture),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_FULL_NAME => {
            let name = this.addr() + 0x18;
            typed_call!(
                crate::forms::FAMILY,
                0x0048_7050,
                crate::forms::form_components::load_full_name(
                    e,
                    crate::word_as(name),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_ENCOUNTER_ZONE => {
            let value = read_chunk_word(e, file);
            e.set(this, TESWorldSpace::pEncounterZone, Ptr::new(value));
        }
        CHUNK_OFFSETS => load_offsets_chunk(e, this, file),
        CHUNK_DEFAULT_HEIGHTS => {
            e.with_stack(8, |e, block| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(block),
                        crate::word_as(8u32)
                    )
                );
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0046_2230,
                        crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                            e,
                            crate::word_as(block)
                        )
                    );
                }
                let land = x87_quiet(e.mem.f32(block.addr()));
                e.set(this, TESWorldSpace::fDefaultLandHeight, land);
                let water = x87_quiet(e.mem.f32(block.addr() + 4));
                e.set(this, TESWorldSpace::fDefaultWaterHeight, water);
            });
        }
        CHUNK_IMAGE_SPACE => {
            let value = read_chunk_word(e, file);
            typed_call!(
                crate::ai::FAMILY,
                0x008d_8040,
                crate::ai::records::low_process_set_generic_location(
                    e,
                    crate::word_as(this),
                    crate::word_as(value)
                )
            );
        }
        CHUNK_MAP_DATA => {
            let at = this.addr() + 0x80;
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(at),
                    crate::word_as(0x10u32)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_40b0,
                    crate::cell_refs::components::tesworldspace_invoke_offset(
                        e,
                        crate::word_as(Ptr::<()>::new(at))
                    )
                );
            }
        }
        CHUNK_CANOPY_TEXTURE => load_texture_name(e, this.addr() + 0xD4, file),
        CHUNK_MAP_OFFSET_DATA => {
            let at = this.addr() + 0x90;
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(at),
                    crate::word_as(0xCu32)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_6b10,
                    crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                        e,
                        crate::word_as(at)
                    )
                );
            }
        }
        CHUNK_PARENT_USE_FLAGS => {
            let at = this.addr() + 0x4E;
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2840,
                crate::forms::operations::tes_file_get_chunk_data_ov2(
                    e,
                    crate::word_as(file),
                    crate::word_as(at)
                )
            );
        }
        CHUNK_SKIPPED => {
            read_chunk_word(e, file);
        }
        CHUNK_PARENT_WORLD => {
            let value = read_chunk_word(e, file);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_63d0,
                crate::cell_refs::methods::tesworldspace_initialize_p_parent_world(
                    e,
                    crate::word_as(this),
                    crate::word_as(value)
                )
            );
            e.set(this, TESWorldSpace::sParentUseFlags, 0xffff);
        }
        CHUNK_WATER_NOISE_TEXTURE => load_texture_name(e, this.addr() + 0xE0, file),
        CHUNK_MUSIC_TYPE => {
            let value = read_chunk_word(e, file);
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0570,
                crate::magic::magic_ball_projectile::fn_00810570(
                    e,
                    crate::word_as(this),
                    crate::word_as(value)
                )
            );
        }
        _ => {}
    }
}

/// `GetChunkData(&word)` into a zeroed local.
fn read_chunk_word(e: &mut Engine, file: Ptr) -> u32 {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(local)
            )
        );
        e.mem.u32(local.addr())
    })
}

/// `NAM0` / `NAM9` inside `Load` (the same work as `LoadPartial`).
fn load_corner_chunk(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr, chunk: u32) {
    let is_min = chunk == CHUNK_MIN_COORDS;
    e.with_stack(8, |e, corner| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, corner));
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(corner),
                crate::word_as(8u32)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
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
        let own = x87_quiet(e.get(this, x_field));
        let read = x87_quiet(e.mem.f32(corner.addr()));
        let widened = e.call(combine, &args![own, read]).f32();
        e.set(this, x_field, widened);
        let own = x87_quiet(e.get(this, y_field));
        let read = x87_quiet(e.mem.f32(corner.addr() + 4));
        let widened = e.call(combine, &args![own, read]).f32();
        e.set(this, y_field, widened);
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            let data = typed_call!(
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

/// `OFST` inside `Load`: the table of cell record offsets of this file.
fn load_offsets_chunk(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if size == 0 {
        return;
    }
    let count = size >> 2;
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_8b00,
        crate::cell_refs::world_terrain::create_offset_data(
            e,
            crate::word_as(this),
            crate::word_as(file)
        )
    )
    .into_ret()
    .ptr::<OffsetData>();
    let old = e.get(data, OffsetData::pCellFileOffsets);
    if !old.is_null() {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(old))
        );
    }
    // `new u32[count]`: the byte count saturates when it overflows 32 bits.
    let bytes = count.saturating_mul(4);
    let table = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .ptr();
    e.set(data, OffsetData::pCellFileOffsets, table);
    // The table is read again from the offset data for each use.
    let table = e.get(data, OffsetData::pCellFileOffsets);
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2890,
        crate::forms::plugin_loading::read_sized_chunk(
            e,
            crate::word_as(file),
            crate::word_as(table),
            crate::word_as(0u32)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
    {
        for i in 0..count {
            let table = e.get(data, OffsetData::pCellFileOffsets);
            swap_dword(e, table.addr() + i * 4);
        }
    }
}

/// `NNAM` / `XNAM` inside `Load`: a texture path read into a stack buffer
/// and set on the `TESTexture` at `texture`.
fn load_texture_name(e: &mut Engine, texture: u32, file: Ptr) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if size != 0 {
        e.with_stack((size + 15) & !15, |e, buffer| {
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_9100,
                crate::forms::lifecycle::tessoundfile_set_sound_file(
                    e,
                    crate::word_as(texture),
                    crate::word_as(buffer)
                )
            );
        });
    }
}

// Typed from 005854f0
/// `TESWorldSpace::FindCellInFile`: moves the file to the record of the cell at these coordinates.
pub fn tes_world_space_find_cell_in_file(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    file: Ptr,
    x: i32,
    y: i32,
) -> bool {
    if !file.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_1c20,
            crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
    {
        let data = offset_data_of_file(e, this, file);
        if !data.is_null() && !e.get(data, OffsetData::pCellFileOffsets).is_null() {
            let index = typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_4530,
                crate::cell_refs::world_terrain::cell_grid_index(
                    e,
                    crate::word_as(this),
                    crate::word_as(file),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            )
            .into_ret()
            .i32();
            if index == -1 {
                return false;
            }
            let table = e.get(data, OffsetData::pCellFileOffsets).addr();
            let offset = e
                .mem
                .u32(table.wrapping_add((index as u32).wrapping_mul(4)));
            if offset == 0 {
                return false;
            }
            let base = e.get(data, OffsetData::iFileOffset);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_23a0,
                crate::forms::plugin_loading::set_offset(
                    e,
                    crate::word_as(file),
                    crate::word_as(offset.wrapping_add(base))
                )
            );
            return true;
        }
    }
    let mut result = false;
    let block_key = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_4280,
        crate::cell_refs::cell_state::tes_object_cell_calc_ext_group_block_key(
            e,
            crate::word_as(x),
            crate::word_as(y)
        )
    )
    .into_ret()
    .u32();
    let sub_block_key = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_42c0,
        crate::cell_refs::cell_state::tes_object_cell_calc_ext_group_sub_block_key(
            e,
            crate::word_as(x),
            crate::word_as(y)
        )
    )
    .into_ret()
    .u32();
    if !file.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_34d0,
            crate::forms::plugin_loading::find_form(e, crate::word_as(file), crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2150,
            crate::forms::component_queries::tes_file_next_form(
                e,
                crate::word_as(file),
                crate::word_as(1u32)
            )
        );
        let mut done = false;
        let record = typed_call!(
            crate::forms::FAMILY,
            0x0046_2270,
            crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
        )
        .addr();
        while record != 0 && !done {
            let record_tag = e.mem.u32(record);
            if record_tag == e.global::<u32>(GROUP_TAG) {
                let mut skip = true;
                done = true;
                let group_type = e.mem.u32(record + 0xC);
                let label = e.mem.u32(record + 8);
                match group_type {
                    1 => {
                        skip = false;
                        done = false;
                    }
                    4 => {
                        if block_key == label || sub_block_key == label {
                            skip = false;
                        }
                        done = false;
                    }
                    5 => {
                        if sub_block_key == label {
                            skip = false;
                        }
                        done = false;
                    }
                    6 | 8 | 9 => done = false,
                    _ => {}
                }
                if !done {
                    if !skip {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2150,
                            crate::forms::component_queries::tes_file_next_form(
                                e,
                                crate::word_as(file),
                                crate::word_as(1u32)
                            )
                        );
                    } else {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_3660,
                            crate::forms::operations::tesfile_test_form_header_size(
                                e,
                                crate::word_as(file)
                            )
                        );
                    }
                }
            } else if record_tag == e.global::<u32>(CELL_TAG) {
                let matched = scan_cell_record(e, file, record, x, y);
                if matched {
                    result = true;
                    done = true;
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2000,
                        crate::forms::components::tesfile_update_form_header_size(
                            e,
                            crate::word_as(file)
                        )
                    );
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2150,
                        crate::forms::component_queries::tes_file_next_form(
                            e,
                            crate::word_as(file),
                            crate::word_as(1u32)
                        )
                    );
                }
            } else if record_tag == e.global::<u32>(SKIPPED_RECORD_TAG) {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2150,
                    crate::forms::component_queries::tes_file_next_form(
                        e,
                        crate::word_as(file),
                        crate::word_as(1u32)
                    )
                );
            } else {
                done = true;
            }
        }
    }
    result
}

/// Whether the cell record under the reader is the exterior cell (`x`,
/// `y`): reads the `XCLC` chunk (three words, the grid x and y and flags)
/// into a zeroed local; an interior cell (record flag 0x400) has the grid x
/// 0x7fffffff.
fn scan_cell_record(e: &mut Engine, file: Ptr, record: u32, x: i32, y: i32) -> bool {
    e.with_stack(12, |e, grid| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_0720,
            crate::cell_refs::lifecycle::tesland_construct_2(e, crate::word_as(grid))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(grid),
                crate::word_as(0u32),
                crate::word_as(0xCu32)
            )
        );
        if e.mem.u32(record + 8) & 0x400 != 0 {
            e.mem.set_i32(grid.addr(), 0x7fff_ffff);
        } else {
            let mut found = false;
            let mut chunk = typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            )
            .into_ret()
            .u32();
            while chunk != 0 && !found {
                if chunk == CHUNK_CELL_GRID {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(grid),
                            crate::word_as(0xCu32)
                        )
                    );
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0046_2230,
                            crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                                e,
                                crate::word_as(grid)
                            )
                        );
                    }
                    found = true;
                }
                chunk = if typed_call!(
                    crate::forms::FAMILY,
                    0x0047_26f0,
                    crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_26b0,
                        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
                    )
                    .into_ret()
                    .u32()
                } else {
                    0
                };
            }
        }
        e.mem.i32(grid.addr()) == x && e.mem.i32(grid.addr() + 4) == y
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_3560, fn_00583560(Ptr<TESWorldSpace>, Ptr) -> bool),
        entry!(
            0x0058_54f0,
            tes_world_space_find_cell_in_file(Ptr<TESWorldSpace>, Ptr, i32, i32) -> bool
        ),
    ]
}
