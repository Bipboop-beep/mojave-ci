//! The crash and leak fixes of the menus: the Pip-Boy inventory, containers, the repair menu, the
//! companion wheel and the HUD ([`super`]).
//!
//! Written clean-room from behaviour specs; every address and offset below was checked in
//! FalloutNV.exe 1.4.0.525.

use super::Part;
use engine::engine_typed::interface::item_list_box;
use engine::prelude::*;
use engine::units::fallout_ai::actor_magic::actor_drink_potion;
use engine::units::fallout_interface::companionwheelmenu::companion_wheel_menu_do_use_stim;
use engine::units::fallout_interface::containermenu::container_menu_do_idle;
use engine::units::fallout_interface::hudmainmenu::{
    fn_0077f420, fn_0077f490, hud_main_menu_create_checked, hud_main_menu_set_target_type,
    hud_main_menu_set_worldspace_text,
};
use engine::units::fallout_interface::inventorymenu::{
    inventory_menu_do_click, inventory_menu_drop_current_item, inventory_menu_select_current_item,
};
use std::cell::Cell;

/// `InventoryMenu::DoClick`, `DropCurrentItem` and `SelectCurrentItem` (Xbox PDB).
pub const DO_CLICK: u32 = 0x0078_0140;
pub const DROP_CURRENT_ITEM: u32 = 0x0078_0c50;
pub const SELECT_CURRENT_ITEM: u32 = 0x0078_0d60;
/// `ContainerMenu::DoIdle` (Xbox PDB).
pub const CONTAINER_DO_IDLE: u32 = 0x0075_eac0;
/// `CompanionWheelMenu::Do_UseStim` (engine map) and `Actor::DrinkPotion` (Xbox PDB).
pub const DO_USE_STIM: u32 = 0x0075_6490;
pub const DRINK_POTION: u32 = 0x008c_1f80;

/// `HUDMainMenu::Create` (Xbox PDB). Its normal tile check is after layout, too late
/// to prevent `Tile::SetInt` from reading a missing tile's trait array at +0x14.
pub const HUD_CREATE: u32 = 0x0076_bfe0;
pub const HUD_SET_WORLDSPACE_TEXT: u32 = 0x0077_2c30;
pub const HUD_SET_TARGET_TYPE: u32 = 0x0077_2d10;
pub const HUD_PLAYER_HIT: u32 = 0x0077_f420;
pub const HUD_TARGET_HIT: u32 = 0x0077_f490;
const HUD_MENU: u32 = 0x011d_96c0;
pub const MISSING_HUD_TILE: Part = Part {
    name: "missing HUD tile",
    env: "NV_CRASH_FIX_MISSING_HUD_TILE",
    addresses: &[HUD_CREATE, HUD_SET_WORLDSPACE_TEXT, HUD_SET_TARGET_TYPE, HUD_PLAYER_HIT, HUD_TARGET_HIT],
    summary: "if a required HUD tile is missing, log its name and close the incomplete HUD; skip target, location and hit indicator updates while the HUD is absent",
    install: install_missing_hud_tile,
};

fn install_missing_hud_tile(e: &mut Engine) {
    e.register(HUD_CREATE, |e, _| {
        hud_main_menu_create_checked(e).addr().into_ret()
    });
    e.register(HUD_SET_TARGET_TYPE, hud_set_target_type);
    e.register(HUD_SET_WORLDSPACE_TEXT, |e, a| {
        // PositionPlayer can supply a name even without a HUD. The game's no-name
        // path initializes the hold trait but skips the HUD +0x68 read (00772c9c).
        let name = if e.mem.u32(HUD_MENU) == 0 { 0 } else { a[0] };
        hud_main_menu_set_worldspace_text(e, Ptr::new(name));
        Ret::default()
    });
    // Hit notifications write their timers at HUD +0x24c and +0x250 before
    // testing visibility (0077f433 and 0077f4a3). Neither has work without a HUD.
    e.register(HUD_PLAYER_HIT, |e, a| {
        if e.mem.u32(HUD_MENU) != 0 {
            fn_0077f420(e, a[0] as u8);
        }
        Ret::default()
    });
    e.register(HUD_TARGET_HIT, |e, a| {
        if e.mem.u32(HUD_MENU) != 0 {
            fn_0077f490(e, a[0] as u8);
        }
        Ret::default()
    });
}

/// Player updates continue after Create closes an incomplete HUD. The game's null-HUD
/// branch (00772d30) still reads the enemy tile at HUD +0x120 (00772fac). Skip only
/// the tile work, keeping the blocked target's flag writes at 0077302b and 0077303a.
fn hud_set_target_type(e: &mut Engine, a: &[u32]) -> Ret {
    let enabled = a[1] as u8 != 0;
    if e.mem.u32(HUD_MENU) == 0 {
        e.mem.set_u8(0x011d_96ba, 0);
        e.mem.set_u8(0x011d_96b9, u8::from(enabled));
    } else {
        hud_main_menu_set_target_type(e, Ptr::new(a[0]), enabled);
    }
    Ret::default()
}

/// The inventory's highlighted entry (an `ItemChange`; 0 when none is highlighted) and the
/// container menu's.
const INVENTORY_ENTRY: u32 = 0x011d_9ea8;
const CONTAINER_ENTRY: u32 = 0x011d_93fc;
/// An inventory entry's form (`0044ddc0`: the word at +8).
fn entry_form(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
}

/// The inventory's use button: equip, hot-key, or (with the keyring open) swap ammunition.
const USE_BUTTON: i32 = 0x1d;

/// The use button with no entry highlighted.
pub const INVENTORY_USE: Part = Part {
    name: "inventory use with nothing selected",
    env: "NV_CRASH_FIX_INVENTORY_USE",
    addresses: &[DO_CLICK],
    summary: "the Pip-Boy inventory's use click (or its gamepad button) with no item selected does nothing instead of stopping the game",
    install: install_inventory_use,
};

fn install_inventory_use(e: &mut Engine) {
    e.register(DO_CLICK, inventory_click);
}

/// `DoClick`'s use case tests the highlighted entry, but its "no entry" branch falls into the
/// ammunition step after it, which reads the entry's form (`0x78062d`). With no entry the use
/// click does nothing more; every other click, and every click with an entry, is the game's.
fn inventory_click(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, id, tile) = (a[0], a[1] as i32, a[2]);
    if id == USE_BUTTON && e.global::<u32>(INVENTORY_ENTRY) == 0 {
        return Ret::default();
    }
    inventory_menu_do_click(e, Ptr::new(this), id, tile);
    Ret::default()
}

/// The quantity menu's drop after the stack is gone.
pub const QUANTITY_DROP: Part = Part {
    name: "quantity drop after the item is gone",
    env: "NV_CRASH_FIX_QUANTITY_DROP",
    addresses: &[DROP_CURRENT_ITEM],
    summary: "confirming the Pip-Boy's \"how many\" drop after the stack was taken away drops nothing instead of stopping the game",
    install: install_quantity_drop,
};

fn install_quantity_drop(e: &mut Engine) {
    e.register(DROP_CURRENT_ITEM, drop_current_entry);
}

/// The drop (the quantity menu's callback) reads the entry's form and extra list before any
/// test. With no entry nothing is dropped.
fn drop_current_entry(e: &mut Engine, a: &[u32]) -> Ret {
    if e.global::<u32>(INVENTORY_ENTRY) != 0 {
        inventory_menu_drop_current_item(e, a[0] as i32);
    }
    Ret::default()
}

/// Equip or unequip with no entry highlighted.
pub const INVENTORY_EQUIP: Part = Part {
    name: "inventory equip with nothing selected",
    env: "NV_CRASH_FIX_INVENTORY_EQUIP",
    addresses: &[SELECT_CURRENT_ITEM],
    summary: "equipping or unequipping from the Pip-Boy inventory with no item selected does nothing instead of stopping the game",
    install: install_inventory_equip,
};

fn install_inventory_equip(e: &mut Engine) {
    e.register(SELECT_CURRENT_ITEM, select_current_entry);
}

/// Equipping reads the entry's form and extra list before any test. With no entry: nothing
/// equipped, nothing unequipped, the menu not refreshed.
fn select_current_entry(e: &mut Engine, a: &[u32]) -> Ret {
    if e.global::<u32>(INVENTORY_ENTRY) != 0 {
        inventory_menu_select_current_item(e, Ptr::new(a[0]));
    }
    Ret::default()
}

/// The container menu's hover over an entry whose item has no form.
pub const CONTAINER_HOVER: Part = Part {
    name: "container hover over an item without a form",
    env: "NV_CRASH_FIX_CONTAINER_HOVER",
    addresses: &[CONTAINER_DO_IDLE],
    summary: "pointing at a container or companion inventory entry whose item has no form any more shows no item card instead of stopping the game",
    install: install_container_hover,
};

fn install_container_hover(e: &mut Engine) {
    e.register(CONTAINER_DO_IDLE, container_idle);
}

/// `ContainerMenu`'s subtitle clear time (`DoIdle` reads `+0xfc`).
const SUBTITLE_CLEAR_TIME: u32 = 0xfc;
/// The clock (`00457fe0`), `Tile::GetChildByName`-like lookup (`00a08b20`), the subtitle tile's
/// name `"CM_Subtitle"`, the string trait setter (`00a01350`), the string trait and the empty
/// string.
const CURRENT_TIME: u32 = 0x0045_7fe0;
const TILE_FIND_CHILD: u32 = 0x00a0_8b20;
const SUBTITLE_NAME: u32 = 0x0107_21f4;
const SET_STRING_TRAIT: u32 = 0x00a0_1350;
const TRAIT_STRING: u32 = 0xfc4;
const EMPTY_STRING: u32 = 0x0101_1584;
const CONTAINER_MENU: u32 = 0x011d_93f8;

/// `DoIdle` first clears a subtitle whose time is up, then fills the item card of the hovered
/// entry: its form's type picks a weapon's card (`0x28`), then an armour's (`0x18`), and the type
/// is read through the form with no test. An entry whose form is gone ends `DoIdle` after the
/// subtitle step, as an entry that is neither does; any other idle is the game's.
fn container_idle(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let entry = e.global::<u32>(CONTAINER_ENTRY);
    if entry != 0 && entry_form(e, entry) == 0 {
        clear_subtitle_when_due(e, this);
    } else {
        container_menu_do_idle(e, Ptr::new(this));
    }
    Ret::default()
}

/// `DoIdle`'s first step: a subtitle whose time is up is cleared.
fn clear_subtitle_when_due(e: &mut Engine, this: u32) {
    let due = e.mem.u32(this + SUBTITLE_CLEAR_TIME);
    if due == 0 || e.call(CURRENT_TIME, &args![]).u32() <= due {
        return;
    }
    e.mem.set_u32(this + SUBTITLE_CLEAR_TIME, 0);
    let menu = e.global::<u32>(CONTAINER_MENU);
    let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    let subtitle = e
        .call(TILE_FIND_CHILD, &args![menu_tile, SUBTITLE_NAME])
        .u32();
    if subtitle != 0 {
        e.call(
            SET_STRING_TRAIT,
            &args![subtitle, TRAIT_STRING, EMPTY_STRING, true],
        );
    }
}

/// The repair menu's item freed with the list behind it.
pub const REPAIR_TARGET: Part = Part {
    name: "repair target kept while the repair menu is open",
    env: "NV_CRASH_FIX_REPAIR_TARGET",
    addresses: &[],
    summary: "an item list rebuilt behind the open repair menu no longer frees the item being repaired, so the menu keeps the right item and values and the repair no longer stops the game",
    install: install_repair_target,
};

fn install_repair_target(e: &mut Engine) {
    e.set_repair_target_guard(true);
}

/// The wheel's stimpak taken from the companion too.
pub const WHEEL_STIMPAK: Part = Part {
    name: "companion wheel stimpak taken once",
    env: "NV_CRASH_FIX_WHEEL_STIMPAK",
    addresses: &[DO_USE_STIM, DRINK_POTION],
    summary: "\"Use Stimpak\" in the companion wheel takes one stimpak, the player's, and no longer one of the companion's own as well",
    install: install_wheel_stimpak,
};

fn install_wheel_stimpak(e: &mut Engine) {
    e.register(DO_USE_STIM, wheel_use_stimpak);
    e.register(DRINK_POTION, drink_potion);
}

thread_local! {
    /// The companion of the wheel's stimpak use running on this thread (0 when none runs).
    static WHEEL_COMPANION: Cell<u32> = const { Cell::new(0) };
}

/// The wheel's companion (`CompanionWheelMenu` +0x68, the actor its stimpak use makes drink).
const WHEEL_MENU_COMPANION: u32 = 0x68;

/// Puts back what [`WHEEL_COMPANION`] held when the use ends, a stop included.
struct WheelStimpak(u32);

impl WheelStimpak {
    fn begin(companion: u32) -> WheelStimpak {
        WheelStimpak(WHEEL_COMPANION.with(|c| c.replace(companion)))
    }
}

impl Drop for WheelStimpak {
    fn drop(&mut self) {
        WHEEL_COMPANION.with(|c| c.set(self.0));
    }
}

/// The stimpak button's use (`CompanionWheelMenu::DoClick`, button 1, calls it by its address),
/// marked with the wheel's companion while it runs.
fn wheel_use_stimpak(e: &mut Engine, a: &[u32]) -> Ret {
    let companion = e.mem.u32(a[0] + WHEEL_MENU_COMPANION);
    let _use = WheelStimpak::begin(companion);
    companion_wheel_menu_do_use_stim(e, Ptr::new(a[0]));
    Ret::default()
}

/// The player (`011dea3c`), an actor's magic caster (+0x88), the caster's cast slot (+0x40,
/// given the potion's effect list at +0x30) and `MagicCaster::ReleaseCast` (`00815870`).
const PLAYER: u32 = 0x011d_ea3c;
const MAGIC_CASTER: u32 = 0x88;
const CAST_SLOT: u32 = 0x40;
const POTION_EFFECTS: u32 = 0x30;
const RELEASE_CAST: u32 = 0x0081_5870;

/// `Do_UseStim` makes the companion drink the player's stimpak, and for an actor other than the
/// player `DrinkPotion` casts the potion and then removes one of it from the drinker (its
/// `+0x17c`), the companion; the wheel then removes the player's. Inside the wheel's use the
/// wheel's companion's drink casts as the game's and removes nothing; every other drink (another
/// actor's included) is the game's.
fn drink_potion(e: &mut Engine, a: &[u32]) -> Ret {
    let (actor, potion, extra, consume_now) = (a[0], a[1], a[2], a[3] as u8 != 0);
    let companion = WHEEL_COMPANION.with(Cell::get);
    if companion == 0 || actor != companion || actor == e.global::<u32>(PLAYER) {
        let drunk = actor_drink_potion(
            e,
            Ptr::new(actor),
            Ptr::new(potion),
            Ptr::new(extra),
            consume_now,
        );
        return u32::from(drunk).into_ret();
    }
    if potion == 0 {
        return 0u32.into_ret();
    }
    let caster = actor + MAGIC_CASTER;
    e.vcall(caster, CAST_SLOT, &args![potion + POTION_EFFECTS]);
    e.call(RELEASE_CAST, &args![caster, 0u32]);
    1u32.into_ret()
}

/// An item list with an item whose form has no name.
pub const NAMELESS_ITEM: Part = Part {
    name: "item list with a nameless item",
    env: "NV_CRASH_FIX_NAMELESS_ITEM",
    addresses: &[],
    summary: "a container, barter or Pip-Boy list with an item whose form has no name lists it blank instead of stopping the game",
    install: install_nameless_item,
};

/// The list's fill from a container (`00719ef0`) is the interface family's native code: the fix
/// acts there, behind the run's switch, and nothing is registered at the fill
/// ([`item_list_box::set_nameless_item_guard`]). The fill casts each item's form to `TESFullName`
/// and reads its name through the cast twice (`00408da0` at `0x71a019` and `0x71a02d`) with no
/// test of it; with the switch, a missing name component reads as the empty string in both places
/// and the item is listed, blank. The part needs the interface family on (as in play): with the
/// family turned off (`NV_TYPED`, an engineering switch) the fill is the translation, which has no
/// guard, and the part does nothing.
fn install_nameless_item(e: &mut Engine) {
    item_list_box::set_nameless_item_guard(e, true);
}

#[cfg(test)]
mod tests;
