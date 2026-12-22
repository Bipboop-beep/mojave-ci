use super::inventorychanges::{list_item, list_next};
use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, BSStringT, NiColorA, NiTPointerList};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `LoadingMenu` (Xbox PDB), 0x5c0 bytes on the Xbox (the PC size was
    /// not confirmed; the last field used ends at 0x5c0). Offsets checked
    /// against the PC code.
    pub struct LoadingMenu: 0x5c0 {
        /// Vtable (slot `0x00` `~Menu`, `0x04` `AttachTileByID`, `0x34`
        /// `GetClass`).
        0x00 vtable: u32,
        /// `pMenu` (Xbox PDB): `TileMenu*`.
        0x04 pMenu: Ptr,
        /// `rLoadScreenTypeTextWindowFaces` (Xbox PDB), a `tagRECT`: `left`.
        0xC0 faceLeft: i32,
        /// `top` of the same rectangle.
        0xC4 faceTop: i32,
        /// `right` of the same rectangle.
        0xC8 faceRight: i32,
        /// `bottom` of the same rectangle.
        0xCC faceBottom: i32,
        /// `StatsTilesList` (Xbox PDB): `NiTPointerList<Tile*>`.
        0xD0 StatsTilesList: Inline<NiTPointerList>,
        /// `ObjectiveTilesList` (Xbox PDB).
        0xDC ObjectiveTilesList: Inline<NiTPointerList>,
        /// `XPProgressTilesList` (Xbox PDB).
        0xE8 XPProgressTilesList: Inline<NiTPointerList>,
        /// `TipTilesList` (Xbox PDB).
        0xF4 TipTilesList: Inline<NiTPointerList>,
        /// `TipTilesList02` (Xbox PDB).
        0x100 TipTilesList02: Inline<NiTPointerList>,
        /// `strBuffer` (Xbox PDB): `BSStringT<char>`.
        0x1B8 strBuffer: Inline<BSStringT>,
        /// `SaveBackgroundColor` (Xbox PDB): `NiColorA`.
        0x1C0 SaveBackgroundColor: Inline<NiColorA>,
        /// `LoadScreens` (Xbox PDB): `BSSimpleList<TESLoadScreen*>`.
        0x1D0 LoadScreens: Inline<BSSimpleList>,
        /// `pNextLoadScreen` (Xbox PDB): the list node after the current one.
        0x1D8 pNextLoadScreen: Ptr,
        /// `pCurrentLoadScreen` (Xbox PDB): `TESLoadScreen*`.
        0x1DC pCurrentLoadScreen: Ptr,
        /// `uiNextBackgroundSwap` (Xbox PDB): tick count of the next swap.
        0x1E0 uiNextBackgroundSwap: u32,
        /// `uiFadeInComplete` (Xbox PDB).
        0x1E4 uiFadeInComplete: u32,
        /// `pLocation` (Xbox PDB): `TESForm*` the screen list was built for.
        0x1E8 pLocation: Ptr,
        /// `pSlide1TSP` (Xbox PDB): `TileShaderProperty*`.
        0x1EC pSlide1TSP: Ptr,
        /// `pSlide2TSP` (Xbox PDB).
        0x1F0 pSlide2TSP: Ptr,
        /// `m_nHoldTextureIndex` (Xbox PDB).
        0x21C m_nHoldTextureIndex: u32,
        /// `usFlags` (Xbox PDB): bits are tested and set through `00458110`
        /// and `00458080` (bit number as argument). Bits seen: 0 the list has
        /// one screen only, 1 slide toggle, 2 audio made multi-threaded,
        /// 3 re-show, 4 fade state, 5 overlay mode, 6 tips enabled,
        /// 7 first screen pending, 8 single screen, 9 interior location.
        0x222 usFlags: u16,
        /// `m_TileCrossFadeStartTime` (Xbox PDB).
        0x5B4 m_TileCrossFadeStartTime: u32,
        /// `m_SlideCount` (Xbox PDB).
        0x5B8 m_SlideCount: u32,
        /// `m_DelayedTipMatteUpdate` (Xbox PDB): bits 0 and 1 ask `Update`
        /// to copy a tip tile's values to its matte tile.
        0x5BC m_DelayedTipMatteUpdate: u32,
    }
}

/// Byte cleared by the destructor and tested by `00788ab0` and `_Create`.
pub(crate) const MENU_REPLACED: u32 = 0x011d_8907;
/// Word: object tested with `00678ce0` (byte at `+2`) for overlay mode.
const OVERLAY_OWNER: u32 = 0x011d_ea0c;
/// Word: pointer to the object that holds the list of all load screens at
/// `+0x128`.
const LOAD_SCREEN_OWNER: u32 = 0x011c_3f2c;

/// Whether bit `bit` of the state word is set (`00458110`).
fn flag(e: &mut Engine, this: Ptr<LoadingMenu>, bit: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8110,
        crate::cell_refs::tes_p2::fn_00458110(e, crate::word_as(this), crate::word_as(bit))
    )
    .into_ret()
    .bool()
}

fn overlay_active(e: &mut Engine) -> bool {
    let owner = e.mem.u32(OVERLAY_OWNER);
    typed_call!(
        crate::forms::FAMILY,
        0x0067_8ce0,
        crate::forms::schedule::date(e, crate::word_as(owner))
    )
    .into_ret()
    .bool()
}

// Typed from 0078ac60
/// `LoadingMenu::BuildCandidateList`: the load screens that suit the place being loaded.
pub fn loading_menu_build_candidate_list(e: &mut Engine, this: Ptr<LoadingMenu>, list: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(list), crate::word_as(0u32))
    );
    let owner = e.mem.u32(LOAD_SCREEN_OWNER);
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0046_1070,
        crate::forms::unplaced_members::member_128(e, crate::word_as(owner))
    )
    .into_ret()
    .u32();
    while node != 0 {
        if list_item(e, node) == 0 {
            break;
        }
        // The node's item, the flag and the location are read again for each use.
        let masked = flag(e, this, 5) && {
            let screen = list_item(e, node);
            typed_call!(
                crate::interface::FAMILY,
                0x0078_ada0,
                crate::interface::methods::loadingmenu_get_mask(e, crate::word_as(screen))
            )
            .into_ret()
            .bool()
        };
        let suits = masked
            || (!flag(e, this, 5)
                && if e.get(this, LoadingMenu::pLocation).addr() != 0 {
                    let location = e.get(this, LoadingMenu::pLocation).addr();
                    let screen = list_item(e, node);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_6ec0,
                        crate::forms::record_loaders::can_display_screen(
                            e,
                            crate::word_as(screen),
                            crate::word_as(location)
                        )
                    )
                    .into_ret()
                    .bool()
                } else {
                    let screen = list_item(e, node);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_7110,
                        crate::forms::load_screen::list_empty(e, crate::word_as(screen))
                    )
                    .into_ret()
                    .bool()
                });
        if suits {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let index = typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            )
            .into_ret()
            .u32();
            let screen = list_item(e, node);
            let kind = typed_call!(
                crate::forms::FAMILY,
                0x005a_7130,
                crate::forms::load_screen::object_word(e, crate::word_as(screen))
            )
            .into_ret()
            .u32();
            if (e.mem.u8(MENU_REPLACED) != 0 || overlay_active(e)) && kind != 3 && kind != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009a_4320,
                    crate::ai::methods::bs_simple_array_body_part_move_items(
                        e,
                        crate::word_as(list),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        node = list_next(e, node);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0078_ac60,
        loading_menu_build_candidate_list(Ptr<LoadingMenu>, u32)
    )]
}
