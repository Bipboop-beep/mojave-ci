use engine_core::prelude::*;
use engine_core::x87::x87_step;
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
/// `TESDataHandler` (the object `0x011c3f2c` points to):
/// `GetCellFromWorldCoord(x, y, world, 0)` (`00461bc0`), the region manager
/// (`00740940`, the word at `+0x624`), the list of world spaces
/// (`00460140`, the address `+0x10`) and the list at `+0x1d8`
/// (`004169d0`).
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `NiPoint3::operator==` (`004390c0`, `__thiscall`, takes the address of
/// the other point).
const POINT_EQUAL: u32 = 0x0043_90c0;
const LOCATION_CACHE_ATEXIT: u32 = 0x00fc_b0c0;
/// The statics of the location name function (`00586500`): the world
/// space, the point (`NiPoint3`) and the text (`BSStringT`) of its last
/// answer, and the guard bits of their initialization.
const LOCATION_CACHE_WORLD: u32 = 0x011c_a648;
const LOCATION_CACHE_POINT: u32 = 0x011c_a64c;
const LOCATION_CACHE_TEXT: u32 = 0x011c_a658;
const LOCATION_CACHE_GUARD: u32 = 0x011c_a660;
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// The float `0.5` (`01016248`) and the double `1.0` (`01012070`) of
/// `AdjustMapMarkerCoord`; the double `0.0` is `DOUBLE_ZERO`.
const FLOAT_HALF: u32 = 0x0101_6248;
const DOUBLE_ONE: u32 = 0x0101_2070;

// Typed from 00586340
/// Whether this world space takes value number `which` (0 to 5) from its parent: bit
/// `which` of `sParentUseFlags`. Any other number: true.
pub fn fn_00586340(e: &mut Engine, this: Ptr<TESWorldSpace>, which: i32) -> bool {
    if !(0..6).contains(&which) {
        return true;
    }
    let bit = (1u32 << which) as u8 as u16;
    e.get(this, TESWorldSpace::sParentUseFlags) & bit != 0
}

// ---- Second session: 00586390 to 00588b00 --------------------------------------

/// The item of a `BSSimpleList` node (`*006815c0(node)`).
fn list_item(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

/// The next node of a `BSSimpleList` (`00726070`).
fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// Whether a `BSSimpleList` node is empty (`008256d0`).
fn list_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

// Typed from 00586500
/// Writes into `out` (a `BSStringT`) the name of the place at the point
/// (`x`, `y`, `z`) of this world space: the name of the region data of the
/// cell there (through slot `+0x28` of the region data), else the cell's own
/// name; with no cell at the point, the best of the region data entries of
/// the data handler's list whose world space is this one and whose area holds
/// the point (preferring entries with the flag at `+4`, then the higher byte
/// at `+6`); at last the world space's own name and `00586980`'s text. The
/// last answer is cached per world space and point; the function returns
/// whether the text differs from the cached one, which it then replaces.
pub fn fn_00586500(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    out: Ptr,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    let guard = e.global::<u32>(LOCATION_CACHE_GUARD);
    if guard & 1 == 0 {
        e.set_global(LOCATION_CACHE_GUARD, guard | 1);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(
                e,
                crate::word_as(LOCATION_CACHE_TEXT)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(LOCATION_CACHE_ATEXIT))
        );
    }
    let guard = e.global::<u32>(LOCATION_CACHE_GUARD);
    if guard & 2 == 0 {
        e.set_global(LOCATION_CACHE_GUARD, guard | 2);
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, LOCATION_CACHE_POINT)
        );
    }
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    if handler == 0 {
        return false;
    }
    e.with_stack(12, |e, point| {
        e.mem.set_f32(point.addr(), x);
        e.mem.set_f32(point.addr() + 4, y);
        e.mem.set_f32(point.addr() + 8, z);
        location_name(e, this, out, handler, point.addr())
    })
}

/// The body of `00586500` once the point is on the stack at `point`.
fn location_name(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    out: Ptr,
    handler: u32,
    point: u32,
) -> bool {
    let cached_world = e.global::<u32>(LOCATION_CACHE_WORLD);
    if cached_world == this.addr()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(LOCATION_CACHE_POINT),
                crate::word_as(point)
            )
        )
    {
        let text = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, LOCATION_CACHE_TEXT)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(out),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
        return false;
    }
    if cached_world != this.addr() {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(LOCATION_CACHE_TEXT),
                crate::word_as(EMPTY_TEXT),
                crate::word_as(0u32)
            )
        );
    }
    e.set_global(LOCATION_CACHE_WORLD, this.addr());
    for word in 0..3 {
        let value = e.mem.u32(point + word * 4);
        e.set_global(LOCATION_CACHE_POINT + word * 4, value);
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(out),
            crate::word_as(EMPTY_TEXT),
            crate::word_as(0u32)
        )
    );
    let (x, y) = (e.mem.f32(point), e.mem.f32(point + 4));
    let cell = typed_call!(
        crate::forms::FAMILY,
        0x0046_1bc0,
        crate::forms::operations::tes_data_handler_get_cell_from_world_coord(
            e,
            crate::word_as(handler),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(this),
            crate::word_as(0u32)
        )
    )
    .addr();
    if cell != 0 {
        let mut region_data = 0;
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_7110,
            crate::cell_refs::components::tes_object_cell_get_region_list(
                e,
                crate::word_as(cell),
                crate::word_as(1u32)
            )
        )
        .addr()
            != 0
        {
            let manager = typed_call!(
                crate::interface::FAMILY,
                0x0074_0940,
                crate::interface::caravan_menu::fn_00740940(e, crate::word_as(handler))
            )
            .into_ret()
            .u32();
            let list = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_7110,
                crate::cell_refs::components::tes_object_cell_get_region_list(
                    e,
                    crate::word_as(cell),
                    crate::word_as(1u32)
                )
            )
            .addr();
            let derived = typed_call!(
                crate::forms::FAMILY,
                0x004f_6800,
                crate::forms::region::derived_data_at_point(
                    e,
                    crate::word_as(list),
                    crate::word_as(4u32),
                    crate::word_as(point),
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            region_data = e.vcall(manager, 0x10, &args![derived]).u32();
        }
        if region_data != 0 {
            e.vcall(region_data, 0x28, &args![out]);
        } else {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(cell + 0x18))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(out),
                    crate::word_as(name),
                    crate::word_as(0u32)
                )
            );
        }
    } else {
        best_region_name(e, this, out, handler, point);
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(out))
    )
    .into_ret()
    .u32()
        == 0
    {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(this.addr() + 0x18)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(out),
                crate::word_as(name),
                crate::word_as(0u32)
            )
        );
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(out))
    )
    .into_ret()
    .u32()
        == 0
    {
        let text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0058_6980,
            crate::dispatch::forward::tesworldspace_forward_default_location_text(e)
        )
        .addr();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(out),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
    }
    let cached = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, LOCATION_CACHE_TEXT)
    );
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_8a80,
        crate::magic::effect_setting::str_cmp(
            e,
            crate::word_as(out),
            crate::word_as(cached),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .i32()
        != 0
    {
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out));
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(LOCATION_CACHE_TEXT),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
        true
    } else {
        false
    }
}

/// The loop of `00586500` for a point with no cell: goes over the list of
/// the data handler (`+0x1d8`), keeps the entries of this world space whose
/// region entry list holds the point, and lets the best region data write
/// its name into `out`.
fn best_region_name(e: &mut Engine, this: Ptr<TESWorldSpace>, out: Ptr, handler: u32, point: u32) {
    let list = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69d0,
        crate::extra_data::records::word_1d8(e, crate::word_as(handler))
    )
    .into_ret()
    .u32();
    let mut node = if list != 0 { list + 4 } else { 0 };
    let mut best_flag = false;
    let mut best_priority: i32 = -1;
    e.with_stack(8, |e, probe| {
        typed_call!(
            crate::forms::FAMILY,
            0x004f_7030,
            crate::forms::region::construct_point_from_floats(
                e,
                crate::word_as(probe),
                crate::word_as(point)
            )
        );
        while node != 0 {
            let item_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item_at) == 0 {
                break;
            }
            let entry = list_item(e, node);
            let mut found = false;
            let skip = typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, entry))
                || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, entry))
                    != this.addr()
                || typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(entry))
                )
                .into_ret()
                .u32()
                    == 0
                || {
                    let entries = typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(entry))
                    )
                    .into_ret()
                    .u32();
                    list_is_empty(e, entries)
                };
            if skip {
                node = list_next(e, node);
                continue;
            }
            let manager = typed_call!(
                crate::interface::FAMILY,
                0x0074_0940,
                crate::interface::caravan_menu::fn_00740940(e, crate::word_as(handler))
            )
            .into_ret()
            .u32();
            let data_list = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(entry))
            )
            .into_ret()
            .u32();
            let find = typed_call!(
                crate::forms::FAMILY,
                0x004f_35b0,
                crate::forms::region::find_data(e, crate::word_as(data_list), crate::word_as(4u32))
            )
            .into_ret()
            .u32();
            let region_data = e.vcall(manager, 0x10, &args![find]).u32();
            if region_data == 0 {
                node = list_next(e, node);
                continue;
            }
            let mut entries = typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(entry))
            )
            .into_ret()
            .u32();
            while entries != 0 && list_item(e, entries) != 0 {
                let candidate = list_item(e, entries);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x004f_8360,
                    crate::forms::unplaced_a_004::polygon_contains_point(
                        e,
                        crate::word_as(candidate),
                        crate::word_as(probe)
                    )
                )
                .into_ret()
                .bool()
                {
                    found = true;
                    break;
                }
                entries = list_next(e, entries);
            }
            if !found {
                node = list_next(e, node);
                continue;
            }
            let flag = typed_call!(
                crate::dispatch::FAMILY,
                0x004f_1540,
                crate::dispatch::refs::extra_kind(e, crate::word_as(region_data))
            )
            .into_ret()
            .bool();
            let accept = if flag && !best_flag {
                true
            } else if !flag && best_flag {
                false
            } else {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_b4d0,
                    crate::scripts::fields::tesscriptfunctions_read_u8_at_6(
                        e,
                        crate::word_as(region_data)
                    )
                )
                .into_ret()
                .u8() as i32
                    > best_priority
            };
            if accept {
                best_flag = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_1540,
                    crate::dispatch::refs::extra_kind(e, crate::word_as(region_data))
                )
                .into_ret()
                .bool();
                best_priority = typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_b4d0,
                    crate::scripts::fields::tesscriptfunctions_read_u8_at_6(
                        e,
                        crate::word_as(region_data)
                    )
                )
                .into_ret()
                .u8() as i32;
                e.vcall(region_data, 0x28, &args![out]);
            }
            node = list_next(e, node);
        }
    });
}

// Typed from 00588e40
/// `TESWorldSpace::AdjustMapMarkerCoord` (Xbox PDB): converts the position
/// (three floats at `coords`) between world and map space. With `to_map`
/// set it first subtracts the map offsets (x, y); then, when the map scale
/// is neither 1 nor 0, it recentres on the middle of the minimum and maximum
/// coordinates, scales by the scale (or its inverse when `to_map` is set)
/// and moves back; without `to_map` it finally adds the map offsets.
pub fn tes_world_space_adjust_map_marker_coord(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    coords: Ptr,
    to_map: u8,
) {
    let at = coords.addr();
    if to_map != 0 {
        let offset_x = typed_call!(
            crate::forms::FAMILY,
            0x0064_4930,
            crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let x = f32::from_bits(e.mem.u32(at)) as f64;
        e.mem
            .set_u32(at, ((x87_step(x) - offset_x).single()).to_bits());
        let offset_y = typed_call!(
            crate::ai::FAMILY,
            0x008d_01e0,
            crate::ai::run_008cfbc0::speed(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let y = f32::from_bits(e.mem.u32(at + 4)) as f64;
        e.mem
            .set_u32(at + 4, ((x87_step(y) - offset_y).single()).to_bits());
    }
    let scale = typed_call!(
        crate::pathing::FAMILY,
        0x006c_a4e0,
        crate::pathing::builder_accessors::initial_heading(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    if scale != e.global::<f64>(DOUBLE_ONE) && scale != e.global::<f64>(DOUBLE_ZERO) {
        // The middle point is three stack words: the sum of the minimum and
        // maximum coordinates (z is 0), halved.
        let minimum_x = e.get(this, TESWorldSpace::MinimumCoords_x) as f64;
        let maximum_x = e.get(this, TESWorldSpace::MaximumCoords_x) as f64;
        let minimum_y = e.get(this, TESWorldSpace::MinimumCoords_y) as f64;
        let maximum_y = e.get(this, TESWorldSpace::MaximumCoords_y) as f64;
        let half = e.global::<f32>(FLOAT_HALF);
        let factor = if to_map == 0 {
            scale
        } else {
            (x87_step(1.0) / scale).value()
        } as f32;
        e.with_stack(12, |e, middle| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, middle));
            let m = middle.addr();
            e.mem.set_u32(m, ((minimum_x + maximum_x) as f32).to_bits());
            e.mem
                .set_u32(m + 4, ((minimum_y + maximum_y) as f32).to_bits());
            e.mem.set_u32(m + 8, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(middle), crate::word_as(half))
            );
            e.with_stack(12, |e, relative| {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(coords),
                        crate::word_as(relative),
                        crate::word_as(middle)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9180,
                    crate::pathing::point::scale_by(
                        e,
                        crate::word_as(relative),
                        crate::word_as(factor)
                    )
                );
                e.with_stack(12, |e, moved| {
                    let result = typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9e90,
                        crate::pathing::point::add(
                            e,
                            crate::word_as(middle),
                            crate::word_as(moved),
                            crate::word_as(relative)
                        )
                    )
                    .addr();
                    for word in 0..3 {
                        let value = e.mem.u32(result + word * 4);
                        e.mem.set_u32(at + word * 4, value);
                    }
                });
            });
        });
    }
    if to_map == 0 {
        let offset_x = typed_call!(
            crate::forms::FAMILY,
            0x0064_4930,
            crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let x = f32::from_bits(e.mem.u32(at)) as f64;
        e.mem
            .set_u32(at, ((x87_step(offset_x) + x).single()).to_bits());
        let offset_y = typed_call!(
            crate::ai::FAMILY,
            0x008d_01e0,
            crate::ai::run_008cfbc0::speed(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        let y = f32::from_bits(e.mem.u32(at + 4)) as f64;
        e.mem
            .set_u32(at + 4, ((x87_step(offset_y) + y).single()).to_bits());
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_6340, fn_00586340(Ptr<TESWorldSpace>, i32) -> bool),
        entry!(
            0x0058_6500,
            fn_00586500(Ptr<TESWorldSpace>, Ptr, f32, f32, f32) -> bool
        ),
        entry!(
            0x0058_8e40,
            tes_world_space_adjust_map_marker_coord(Ptr<TESWorldSpace>, Ptr, u8)
        ),
    ]
}
