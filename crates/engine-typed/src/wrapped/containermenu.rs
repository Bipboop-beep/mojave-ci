use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `ContainerMenu` (Xbox PDB), 0x10c bytes; the PC code uses the PDB's
    /// offsets.
    pub struct ContainerMenu: 0x10c {
        /// `pContainerRef` (Xbox PDB): `TESObjectREFR *`.
        0x74 pContainerRef: u32,
        /// `eContainerMode` (Xbox PDB).
        0x80 eContainerMode: i32,
        /// `iValueStolen` (Xbox PDB).
        0x84 iValueStolen: i32,
        /// `bPickPocketTallied` (Xbox PDB).
        0x88 bPickPocketTallied: u8,
        /// `bPickpocketFail` (Xbox PDB).
        0x89 bPickpocketFail: u8,
        /// `eItemsFilterMode` (Xbox PDB).
        0x8C eItemsFilterMode: i32,
        /// `eContainerFilterMode` (Xbox PDB).
        0x90 eContainerFilterMode: i32,
        /// `eFilterSound` (Xbox PDB).
        0x94 eFilterSound: i32,
        /// `plbCurrListbox` (Xbox PDB).
        0xF8 plbCurrListbox: u32,
        /// `m_nTimeToClearSubtitle` (Xbox PDB).
        0xFC m_nTimeToClearSubtitle: u32,
    }
}

/// `ContainerMenu::pMe` (Xbox PDB static): the menu singleton.
const CONTAINER_MENU: u32 = 0x011d_93f8;
/// `ContainerMenu::pCurrItem` (Xbox PDB static): the selected item.
const CURRENT_ITEM: u32 = 0x011d_93fc;
/// A byte static set when an item is entered and cleared when one is
/// clicked (its name is not confirmed; `DoIdle` refreshes the item card
/// while it is set).
const ITEM_ENTERED: u32 = 0x011a_002c;
/// `TESForm::GetFormByEditorID` (cdecl, one word).
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
/// The child tile name the menu clears and its empty text.
const SUBTITLE_TILE_NAME: u32 = 0x0107_21f4;
const EMPTY_TEXT: u32 = 0x0101_1584;
const FILTER_FORM_LIST: u32 = 0x0107_22f4;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const TRAIT_STRING: i32 = 0xfc4;
const ITEMS: u32 = 0x98;
const CONTAINER: u32 = 0xc8;

fn me(e: &Engine) -> u32 {
    e.global::<u32>(CONTAINER_MENU)
}

fn menu(e: &Engine) -> Ptr<ContainerMenu> {
    Ptr::new(me(e))
}

fn current_item(e: &Engine) -> u32 {
    e.global::<u32>(CURRENT_ITEM)
}

fn tile_at(e: &Engine, object: u32, offset: u32) -> u32 {
    e.mem.u32(object.wrapping_add(offset))
}

fn set_string(e: &mut Engine, tile: u32, trait_id: i32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(text),
            crate::word_as(true)
        )
    );
}

/// The type byte of the object of an item.
fn item_type(e: &mut Engine, item: u32) -> u8 {
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
    .into_ret()
    .u8()
}

// Typed from 0075e650
/// `ContainerMenu::FilterModeFunc`: whether the list's current filter hides this item.
pub fn container_menu_filter_mode_func(e: &mut Engine, item: u32) -> bool {
    let kind = i32::from(item_type(e, item));
    let (mode, in_items) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        let list = me(e).wrapping_add(ITEMS);
        let tile = typed_call!(
            crate::interface::FAMILY,
            0x007a_22d0,
            crate::interface::lanes::list_box_get_tile_for(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        )
        .addr();
        if tile != 0 {
            (e.get(menu(e), ContainerMenu::eItemsFilterMode), true)
        } else {
            let list = me(e).wrapping_add(CONTAINER);
            typed_call!(
                crate::interface::FAMILY,
                0x007a_22d0,
                crate::interface::lanes::list_box_get_tile_for(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
            (e.get(menu(e), ContainerMenu::eContainerFilterMode), false)
        }
    });
    let mut hidden = match mode {
        1 => kind != 0x28,
        2 => !(kind == 0x18 || kind == 0x1a),
        3 => !(kind == 0x1d || kind == 0x2f || kind == 0x19),
        4 => matches!(
            kind,
            0x28 | 0x18 | 0x1a | 0x1d | 0x2f | 0x29 | 0x19 | 0x6c | 0x73 | 0x74
        ),
        5 => kind != 0x29,
        _ => false,
    };
    if kind == 0x29 {
        let list = e.call(FORM_BY_EDITOR_ID, &args![FILTER_FORM_LIST]).u32();
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if list != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0058_ff60,
                crate::forms::record_values::bgs_list_form_get_item_index(
                    e,
                    crate::word_as(list),
                    crate::word_as(object)
                )
            )
            .into_ret()
            .i32()
                >= 0
        {
            hidden = true;
        }
        if object != 0
            && !typed_call!(
                crate::forms::FAMILY,
                0x004c_94d0,
                crate::forms::fields::inventorychanges_test_bit_1_at_ac(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
        {
            hidden = true;
        }
    }
    if in_items {
        hidden = hidden || kind == 0x2e || {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            e.vcall(object, 0x94, &args![]).bool()
        };
    } else if e.get(menu(e), ContainerMenu::eContainerMode) == 2 {
        hidden = hidden
            || typed_call!(
                crate::forms::FAMILY,
                0x004b_ddd0,
                crate::forms::record_streams::item_change_get_worn(
                    e,
                    crate::word_as(item),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool();
    }
    hidden
}

// Typed from 0075eac0
/// `ContainerMenu::DoIdle`: clears an expired subtitle and fills in the card of the selected weapon or armour.
pub fn container_menu_do_idle(e: &mut Engine, this: Ptr<ContainerMenu>) {
    let me_addr = this.addr();
    if e.get(this, ContainerMenu::m_nTimeToClearSubtitle) != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32()
            > e.get(this, ContainerMenu::m_nTimeToClearSubtitle)
    {
        e.set(this, ContainerMenu::m_nTimeToClearSubtitle, 0);
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me(e)));
        let subtitle = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_8b20,
            crate::dispatch::tile::find_by_path(
                e,
                crate::word_as(menu_tile),
                crate::word_as(SUBTITLE_TILE_NAME)
            )
        )
        .addr();
        if subtitle != 0 {
            set_string(e, subtitle, TRAIT_STRING, EMPTY_TEXT);
        }
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(me_addr + CONTAINER))
    )
    .into_ret()
    .u32()
        == 0
        || e.global::<u8>(ITEM_ENTERED) == 0
    {
        return;
    }
    if current_item(e) != 0 && item_type(e, current_item(e)) == 0x28 {
        let first = tile_at(e, me_addr, 0x60);
        let second = tile_at(e, me_addr, 0x64);
        let third = tile_at(e, me_addr, 0x68);
        let item = current_item(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9790,
            crate::interface::interface_manager_p2::fn_00719790(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        );
    } else if current_item(e) != 0 && item_type(e, current_item(e)) == 0x18 {
        let zero = e.global::<f64>(ZERO_DOUBLE);
        let has_dt = current_item(e) != 0 && {
            let object = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, current_item(e))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004b_e180,
                crate::forms::fields::inventorychanges_read_f32_at_17c(e, crate::word_as(object))
            )
            .into_ret()
            .f64()
                != zero
        };
        let second = if has_dt { tile_at(e, me_addr, 0x70) } else { 0 };
        let has_dr = current_item(e) != 0 && {
            let object = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, current_item(e))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004b_e060,
                crate::forms::operations::inventorychanges_query(e, crate::word_as(object))
            )
            .into_ret()
            .f64()
                != zero
        };
        let first = if has_dr { tile_at(e, me_addr, 0x6c) } else { 0 };
        let item = current_item(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9790,
            crate::interface::interface_manager_p2::fn_00719790(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(0u32),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_e650, container_menu_filter_mode_func(u32) -> bool),
        entry!(0x0075_eac0, container_menu_do_idle(Ptr<ContainerMenu>)),
    ]
}
