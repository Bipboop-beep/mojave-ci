//! The worn question after fitting a weapon mod (`NV_MOD_WORN`), a fix of the `fixes` preset
//! ([`crate::fixes`], docs/FIXES.md): **not 1:1 with FalloutNV.exe**, and in the `vanilla` preset
//! nothing here runs.
//!
//! **What the original does.** Fitting a mod in the item mod menu (`ItemModMenu::DoClick`,
//! `007838a0`, the list's click) fits it to the weapon (`ItemModItem`), removes one of the mod
//! from the player (the player's vtable `+0x17c`, `007839ca`), plays the sound, takes the entry
//! out of the menu's list and rebuilds the menu, and only then asks `ItemChange::GetWorn`
//! (`00783a3f`) of the *mod's* list entry, not the weapon's: a slip. That entry is a copy of the
//! inventory's whose extra list is the mod's own, and the removal deletes that list when the last
//! of the mod goes, so the question reads a released block. In the original it nearly always
//! answers "no" (the list's flag bytes were cleared before the delete and a freed 32-byte pool
//! block keeps them), and then nothing more happens. A "yes" makes the player update its equipment
//! (vtable `+0x3c4`) and rebuilds the inventory list (`InventoryMenu::UpdateInventoryMenu`
//! `00782a90`), which frees the weapon entry the mod menu keeps (`011d9f58`); closing the menu
//! then re-equips the weapon through that freed entry and the game stops
//! (measure/weapon-mod-crash, 2026-11-07).
//!
//! **What this does.** The list's click runs as the original's, step for step, except that the
//! worn question is asked of the same entry just before the removal, while its extra list still
//! exists, and its answer is used where the original asks. A mod is never worn, so the answer is
//! the original's usual "no", and no released memory is read. Every other click is the
//! translation's own.

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::fallout_interface::itemmodmenu::item_mod_menu_do_click;

/// `ItemModMenu::DoClick` (Xbox PDB).
pub const DO_CLICK: u32 = 0x0078_38a0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "mod fit worn question",
    env: "NV_MOD_WORN",
    addresses: &[DO_CLICK],
    summary: "fitting a weapon mod asks whether the mod is worn before removing it, not after",
    install,
};

/// The menu's item list (`lbItemModList`, Xbox PDB) and the list's id.
const MOD_LIST: u32 = 0x60;
const LIST_ID: i32 = 0xf;
/// `ItemModMenu`'s item being modified (the weapon's entry) and the player.
const MOD_ITEM: u32 = 0x011d_9f58;
const PLAYER: u32 = 0x011d_ea3c;
/// The word at +4 used on a tile + 4, `Tile::GetFloatTrait` (`this`, trait; ST0), the trait the
/// entry's alpha is in and the alpha below which an entry can't be chosen (`double`).
const WORD_AT_FOUR_007B5370: u32 = 0x007b_5370;
const GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
const TRAIT_ALPHA: u32 = 0xfa9;
const ENABLED_ALPHA: u32 = 0x0101_e568;
/// `ListBox<ItemChange *>`'s highlighted item and `RemoveItem` (Xbox PDB).
const LIST_SELECTED_ITEM: u32 = 0x007a_1910;
const LIST_REMOVE_ITEM: u32 = 0x0071_a5c0;
/// The player's vtable slots: remove an item, update the equipment.
const REMOVE_ITEM_SLOT: u32 = 0x17c;
const UPDATE_EQUIPMENT_SLOT: u32 = 0x3c4;
/// `BSAudio::QInstance`, `BSAudio::GetSoundHandleByName`, `BSSoundHandle::Play` (Xbox PDB), the
/// handle's destructor body and the sound of a fitted mod.
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_GET_SOUND: u32 = 0x00ad_7550;
const SOUND_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const MOD_SOUND: u32 = 0x0107_3c58;
/// `ItemChange::GetWorn` and `InventoryMenu::UpdateInventoryMenu` (Xbox PDB).
const ITEM_GET_WORN: u32 = 0x004b_ddd0;
const UPDATE_INVENTORY_MENU: u32 = 0x0078_2a90;

/// Registers the click at `007838a0`.
pub fn install(e: &mut Engine) {
    e.register(DO_CLICK, do_click_entry);
}

fn do_click_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, id, tile) = (Ptr::new(a[0]), a[1] as i32, a[2]);
    if id == LIST_ID {
        fit_clicked_mod(e, this, tile);
    } else {
        item_mod_menu_do_click(e, this, id, tile);
    }
    Ret::default()
}

/// `DoClick`'s list case as the translation has it, with the worn question moved before the
/// removal (module documentation).
fn fit_clicked_mod(e: &mut Engine, this: Ptr, tile: u32) {
    let base = this.addr();
    let slot = e
        .call(WORD_AT_FOUR_007B5370, &args![tile.wrapping_add(4)])
        .u32();
    let target = e.mem.u32(slot);
    let alpha = e.call(GET_FLOAT_TRAIT, &args![target, TRAIT_ALPHA]).f64();
    if alpha < e.global::<f64>(ENABLED_ALPHA) {
        return;
    }
    let mod_item = e.global::<u32>(MOD_ITEM);
    let selected = e.call(LIST_SELECTED_ITEM, &args![base + MOD_LIST]).u32();
    if selected == mod_item {
        return;
    }
    let item = e.call(LIST_SELECTED_ITEM, &args![base + MOD_LIST]).u32();
    let extra = first_extra_list(e, item);
    if !e.call(0x0078_3af0, &args![this, item]).bool() {
        return;
    }
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    // The fix: asked while the mod's extra list still exists.
    let worn = e.call(ITEM_GET_WORN, &args![item, 0u32]).bool();
    let player = e.global::<u32>(PLAYER);
    e.vcall(
        player,
        REMOVE_ITEM_SLOT,
        &args![object, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
    e.with_stack(0xc, |e, handle| {
        let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
        let sound = e
            .call(AUDIO_GET_SOUND, &args![audio, handle, MOD_SOUND, 0x121u32])
            .u32();
        e.call(SOUND_PLAY, &args![sound, 0u32]);
        e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
    });
    let highlighted = e.vcall(base + MOD_LIST, 4, &args![]).u32();
    e.call(LIST_REMOVE_ITEM, &args![base + MOD_LIST, highlighted]);
    let mod_item = e.global::<u32>(MOD_ITEM);
    e.call(0x0078_4710, &args![mod_item, 0u32]);
    if worn {
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, UPDATE_EQUIPMENT_SLOT, &args![]);
        e.call(UPDATE_INVENTORY_MENU, &args![]);
    }
}

/// The first extra data list of an item, or 0 without one.
fn first_extra_list(e: &mut Engine, item: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
        return 0;
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    e.mem.u32(slot)
}

#[cfg(test)]
mod tests;
