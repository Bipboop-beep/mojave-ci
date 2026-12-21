//! The item modification menu unit (the Xbox PDB's `fallout/interface/menus/itemmodmenu`
//! source): the menu's constructor and destructor, its class and tile attaching, `Create`, the
//! list entry set-up and sort, the mod fitting, the enter and leave of the list, the gamepad
//! button, the list update, the reset and `InitItemModMenu`. The translation is
//! engine-fallout-interface's `itemmodmenu.rs`, which these functions replace at the same
//! addresses (its `DoClick`, `007838a0`, is an `overridable.tsv` row and stays translated).
//!
//! **Native.** The menu singleton, the item being modified, the four trait ids and the equipped
//! flag are read and written in place, as are the words at +0, +4 and +8 of an entry, a form's
//! type byte, a setting's text, integer and float and the menu's fields. The tiles' getters and
//! setters are the dispatch family's (through `typed_call!`), `_ftol2` the C runtime's; what no
//! family types stays a call by address.
//!
//! **Floats.** The main thread's precision: the x87 steps in the exe's order, a float to an
//! integer through `_ftol2`.

use super::companion_wheel_menu::setting_string;
use super::hotkeys_wheel::set_string;
use super::hotkeys_wheel::set_trait_from_int as set_int;
use super::interface_cpp::in_place;
use super::menu_manager_p2::ftol2;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `ItemModMenu::pMe` (Xbox PDB static): the menu singleton.
const ITEM_MOD_MENU: u32 = 0x011d_9f54;
/// The menu class number.
const ITEM_MOD_MENU_CLASS: u32 = 0x425;
/// `ItemModMenu`'s vtable.
const ITEM_MOD_MENU_VTABLE: u32 = 0x0107_3b7c;
/// The four trait ids the constructor looks up (`iUT_Title`, `iUT_Value`, `iUT_Enabled` and
/// `iUT_IsItemModItem`; which address is which is not confirmed, so they are named by the
/// address of the trait name each is looked up with).
const TITLE_TRAIT: u32 = 0x011d_9f3c;
const VALUE_TRAIT: u32 = 0x011d_9f44;
const ENABLED_TRAIT: u32 = 0x011d_9f48;
const ITEM_MOD_TRAIT: u32 = 0x011d_9f4c;
/// A byte static the constructor clears (the Xbox PDB has one `bool` static, `bIsEquipped`).
const MODDING_UNEQUIPPED: u32 = 0x011d_9f40;
/// The check that all fourteen tiles from +0x28 are set (`007273f0`).
const ALL_TILES_SET: u32 = 0x0072_73f0;

const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const ITEM_GET_MOD_SLOTS: u32 = 0x004b_d820;
const WEAPON_MOD: u32 = 0x004b_d570;
const LIST_ADD_ITEM: u32 = 0x0071_a320;
const GET_ITEM_MOD_GROUP: u32 = 0x004d_4ca0;
const KNOB_STEP_SETTING: u32 = 0x011d_b2f0;
const KNOB_TIME_SETTING: u32 = 0x011d_b358;
/// `DoEnter`'s static: the last highlighted row.
const LAST_ROW: u32 = 0x011d_9fd0;

/// `ItemChange`'s object (`0044ddc0` is done in place), `GetWorn`, `SetIsModding` and
/// `RemoveIsModding`.
/// `GetObjectInList` (`this`, object, flag, flag); `GetInventoryChanges` is above.
const GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
/// The health rounding `00476b20` (cdecl float) and the damage rounding `004bd510`
/// (value, step).
const ROUND_TO_MULTIPLE: u32 = 0x004b_d510;
/// `CombatFormulas::CalcWeaponDamageForDisplay`, `CalcArmorRating` (cdecl; ST0) and the armour
/// value `004be060` of an object.
const CALC_WEAPON_DAMAGE: u32 = 0x0064_50f0;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const SET_FOCUS_TARGET: u32 = 0x0071_5860;
/// The `100.0` double.
const FULL_HEALTH: u32 = 0x0101_7a40;
/// `TESObjectWEAP::GetModEffectValue` (this, effect, flag; ST0).
const WEAPON_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;

/// The player (`PlayerCharacter *` global).
const PLAYER: u32 = 0x011d_ea3c;
/// The item being modified, an `ItemChange *` static.
const MOD_ITEM: u32 = 0x011d_9f58;

/// The menu file name, the missing-tile message and the list template.
const MENU_FILE: u32 = 0x0107_3c34;
const MISSING_TILE_MESSAGE: u32 = 0x0107_3be0;
const ITEM_TEMPLATE_NAME: u32 = 0x0107_3bc4;
/// The `double` stacking types the depth is set for.
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
/// Tile traits.
const TRAIT_STACKING_TYPE: i32 = 0xfa7;
const TRAIT_DEPTH: i32 = 0xfad;
const TRAIT_0XFA9: i32 = 0xfa9;
/// Offset of `lbItemModList` (Xbox PDB).
const MOD_LIST: u32 = 0x60;
/// The dimmed alpha of a fitted mod (`float`), the `0.0` double, the alpha below which an
/// entry cannot be chosen and the `100.0` double.
const FITTED_ALPHA: u32 = 0x0107_3c54;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The empty text, the description signature and the trait name and float of the description
/// tile.
const EMPTY_TEXT: u32 = 0x0101_1584;
const DESCRIPTION_SIGNATURE: u32 = 0x4353_4544;
const DESCRIPTION_TRAIT_NAME: u32 = 0x0107_27cc;
const DESCRIPTION_FLOAT: u32 = 0x0102_3cd8;
/// The language setting and the string it is compared with, the label child's name.
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const LANGUAGE_DEFAULT: u32 = 0x0101_8348;
const LABEL_CHILD_NAME: u32 = 0x0107_3c6c;
/// The word at +0 (a string's characters, a list's head), at +4 (a count, a next node) and at +8
/// (an item's object) of an object, done in place.
#[inline]
fn word_at_0(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}
#[inline]
fn word_at_4(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(4))
}
#[inline]
fn word_at_8(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(8))
}

/// A setting's float address (`00403e20`: its +4).
#[inline]
fn setting_float(setting: u32) -> u32 {
    setting.wrapping_add(4)
}

/// `_ftol2_sse` of a double, as a signed integer.
fn ftol(e: &mut Engine, value: f64) -> i32 {
    ftol2(e, value)
}

fn me(e: &Engine) -> u32 {
    e.global::<u32>(ITEM_MOD_MENU)
}

fn mod_item(e: &Engine) -> u32 {
    e.global::<u32>(MOD_ITEM)
}

/// The element of a list node (`006815c0` in place: the node itself, its first word the item).
#[inline]
fn node_item(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The first extra data list of an item, or 0 without one.
fn first_extra_list(e: &Engine, item: u32) -> u32 {
    let list = word_at_0(e, item);
    if list == 0 {
        0
    } else {
        node_item(e, list)
    }
}

/// Sets the trait of an entry's tile through `006317a0` (the tile's word at +4).
fn set_entry_trait(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    let word = word_at_0(e, tile.wrapping_add(4));
    // `006317a0` (a list node's item, in place): the node's +8.
    let target = e.mem.u32(word.wrapping_add(8));
    set_int(e, target, trait_id as i32, value as i32);
}

/// `Tile::SetFloat` with the flag 1 (the dispatch family's), the float's bits.
#[inline]
pub(super) fn set_float(e: &mut Engine, tile: u32, trait_id: i32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), trait_id, f32::from_bits(bits), 1)
    );
}

/// `Tile::GetFloat` (the dispatch family's).
#[inline]
pub(super) fn get_float(e: &mut Engine, tile: u32, trait_id: i32) -> f32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), trait_id)
    )
}

// Typed from 00783310
pub fn item_mod_menu_item_mod_menu(e: &mut Engine, this: Ptr) -> Ptr {
    super::menu_manager::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), ITEM_MOD_MENU_VTABLE);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_0810,
        crate::interface::barter_menu::list_box_item_change_list_box(
            e,
            crate::word_as(this.byte_add(MOD_LIST))
        )
    );
    for (name, slot) in [
        (0x0106_ed20u32, TITLE_TRAIT),
        (0x0106_ed18, VALUE_TRAIT),
        (0x0107_0244, ENABLED_TRAIT),
        (0x0107_3b64, ITEM_MOD_TRAIT),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(name))
            )
            .to_ne_bytes(),
        );
        e.set_global(slot, id);
    }
    e.set_global(MODDING_UNEQUIPPED, 0u8);
    this
}

// Typed from 007833d0
/// `ItemModMenu::GetClass` (Xbox PDB): the class number `0x425`.
pub fn item_mod_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    ITEM_MOD_MENU_CLASS
}

// Typed from 007833e0
pub fn item_mod_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0xe).contains(&id) {
        e.mem
            .set_u32(this.addr().wrapping_add(0x28 + 4 * id as u32), tile);
    }
}

// Typed from 00783440
/// `ItemModMenu::Create` (Xbox PDB, cdecl, no arguments): deletes an open menu of the class,
/// reads the menu file and takes its menu as `pMe`. For a menu of this class: attaches the tile,
/// marks it rendered, checks all fourteen tiles (else prints a message and answers 0), sets the
/// depth for the two stacking types, sets up the item list on the tile at +0x2c, calls
/// `007a1930(list, 0)`, pokes 1.0 into the trait of the tiles at +0x3c and +0x50 and prepares the
/// menu for showing (flag 1). Returns the root tile. A menu of another class is deleted (when it
/// has a tile) and the result is 0.
pub fn item_mod_menu_create(e: &mut Engine) -> u32 {
    let interface = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x0078_3640, fn_00783640(e));
    let old = in_place::menu_by_class(e, class as i32);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(ITEM_MOD_MENU, menu);
    if me(e) != 0 {
        let class = e.vcall(me(e), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x0078_3640, fn_00783640(e)) {
            return finish_create(e, root);
        }
    }
    if me(e) != 0 && word_at_4(e, me(e)) != 0 {
        let menu = me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

/// The part of [`item_mod_menu_create`] after the menu of the class was read.
fn finish_create(e: &mut Engine, root: u32) -> u32 {
    let menu = me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words menu, root, 0u32
    );
    let menu = me(e);
    typed_call!(
        crate::save::FAMILY,
        0x0086_7a20,
        crate::save::calendar::fn_00867a20(e, crate::word_as(menu))
    );
    let menu = me(e);
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_73f0,
        crate::interface::recipemenu::fn_007273f0(e, crate::word_as(menu))
    ) {
        e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE]);
        return 0;
    }
    let kind = f64::from(get_float(e, root, TRAIT_STACKING_TYPE));
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = f64::from(get_float(e, root, TRAIT_STACKING_TYPE));
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        set_float(e, root, TRAIT_DEPTH, x87_store32(depth));
    }
    let container = e.mem.u32(me(e).wrapping_add(0x2c));
    let list = me(e).wrapping_add(MOD_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(list),
            crate::word_as(container),
            crate::word_as(ITEM_TEMPLATE_NAME)
        )
    );
    let list = me(e).wrapping_add(MOD_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x007a_1930,
        crate::interface::map_menu::fn_007a1930(e, crate::word_as(list), 0u8)
    );
    for offset in [0x3cu32, 0x50] {
        let trait_id = e.global::<u32>(VALUE_TRAIT);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(e, crate::word_as(tile), crate::word_as(trait_id), 1.0f32)
        );
    }
    let menu = me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(1u32)
        );
        words menu, 1u32
    );
    root
}

// Typed from 00783640
/// The menu class number `0x425`, without an object (no `this`).
pub fn fn_00783640(_e: &mut Engine) -> u32 {
    ITEM_MOD_MENU_CLASS
}

// Typed from 007836d0
pub fn item_mod_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if tile == 0 || item == 0 {
        return;
    }
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    ));
    let _ = x87_store32(health);
    set_int(e, tile, 0xfaa, 0xf);
    let row = f64::from(get_float(e, tile, 0xfac));
    // FCOMP; TEST AH,1; JNZ: hidden when below 0.0 or unordered.
    let visible = !(row < e.global::<f64>(ZERO_DOUBLE) || row.is_nan());
    set_int(e, tile, 0xfa3, i32::from(visible));
    set_float(e, tile, 0xfa3, 1.0f32.to_bits());
    let weapon = word_at_8(e, mod_item(e));
    if e.call(ITEM_GET_MOD_SLOTS, &args![mod_item(e)]).u8() == 0 {
        return;
    }
    let object = word_at_8(e, item);
    let fitted = [1u32, 2, 4].into_iter().any(|bit| {
        u32::from(e.call(ITEM_GET_MOD_SLOTS, &args![mod_item(e)]).u8()) & bit != 0
            && object == e.call(WEAPON_MOD, &args![weapon, bit]).u32()
    });
    if fitted {
        let alpha = x87_quiet_bits(e.global::<u32>(FITTED_ALPHA));
        // `007b5370` (in place): the slot `[this + 4] + 8`, this being the tile + 4.
        let slot = e.mem.u32(tile.wrapping_add(8)).wrapping_add(8);
        let target = e.mem.u32(slot);
        set_float(e, target, 0xfa9, alpha);
    }
}

/// Whether an entry's tile (through `006317a0`) is visible.
fn entry_visible(e: &mut Engine, entry: u32) -> bool {
    let tile = e.mem.u32(entry);
    let word = word_at_0(e, tile.wrapping_add(4));
    // `006317a0` (a list node's item, in place): the node's +8.
    let target = e.mem.u32(word.wrapping_add(8));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_40a0,
        crate::dispatch::tile_graph::is_visible(e, crate::word_as(target))
    )
}

// Typed from 00783810
pub fn fn_00783810(e: &mut Engine, a: u32, b: u32) -> i32 {
    let first = entry_visible(e, a);
    let second = entry_visible(e, b);
    if first && !second {
        -1
    } else if !first && second {
        1
    } else {
        0
    }
}

// Typed from 00783af0
pub fn item_mod_menu_item_mod_item(e: &mut Engine, _this: Ptr, item: u32) -> bool {
    let object = word_at_8(e, mod_item(e));
    let player = e.global::<u32>(PLAYER);
    let changes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    );
    let entry = e
        .call(GET_OBJECT_IN_LIST, &args![changes, object, 1u32, 0u32])
        .u32();
    let old_extra = first_extra_list(e, mod_item(e));
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    let new_extra = if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0041_0360,
            crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
        )
    } else {
        0
    };
    e.with_stack(8, |e, lists| {
        e.mem.set_u32(lists.addr(), new_extra);
        e.mem.set_u32(lists.addr() + 4, old_extra);
        let new_slot = lists.addr();
        let old_slot = lists.addr() + 4;
        let mut merged = false;
        let mut fitted = false;
        let weapon = word_at_8(e, mod_item(e));
        let mod_object = word_at_8(e, item);
        let count = super::stack_count(e, old_extra);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_2380,
            crate::extra_data::copy::duplicate_for_container(
                e,
                crate::word_as(new_extra),
                crate::word_as(old_extra)
            )
        );
        super::set_stack_count(e, new_extra, 1);
        let list = word_at_0(e, mod_item(e));
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        if count > 1 {
            super::set_stack_count(e, old_extra, count - 1);
        }
        let mut slot = 0u8;
        for bit in [1u8, 2, 4] {
            let flags = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_e560,
                crate::extra_data::more_setters::weapon_mod_flags(e, crate::word_as(new_extra))
            );
            if flags & bit == 0
                && e.call(WEAPON_MOD, &args![weapon, u32::from(bit)]).u32() == mod_object
            {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_e380,
                    crate::extra_data::more_setters::set_weapon_mod_slot(
                        e,
                        crate::word_as(new_extra),
                        crate::word_as(u32::from(bit))
                    )
                );
                slot = bit;
                fitted = true;
                break;
            }
        }
        let mut node = word_at_0(e, entry);
        while node != 0 {
            if node_item(e, node) == 0 {
                break;
            }
            let other = node_item(e, node);
            let same = !typed_call!(
                crate::extra_data::FAMILY,
                0x0041_26c0,
                crate::extra_data::copy::compare_list_for_container(
                    e,
                    crate::word_as(other),
                    crate::word_as(new_extra),
                    true,
                    false
                )
            ) && {
                let other = node_item(e, node);
                !typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_26c0,
                    crate::extra_data::copy::compare_list_for_container(
                        e,
                        crate::word_as(new_extra),
                        crate::word_as(other),
                        true,
                        false
                    )
                )
            };
            if same {
                let other = node_item(e, node);
                let other_count = super::stack_count(e, other);
                let other = node_item(e, node);
                super::set_stack_count(e, other, other_count + 1);
                let list = word_at_0(e, mod_item(e));
                crate::forms::unplaced_a_005::prepend(e, list, node);
                merged = true;
            }
            node = word_at_4(e, node);
        }
        let mut result = 0u32;
        if !merged {
            if count > 1 {
                let list = word_at_0(e, entry);
                crate::forms::unplaced_a_005::prepend(e, list, new_slot);
                let list = word_at_0(e, mod_item(e));
                crate::forms::unplaced_a_005::prepend(e, list, new_slot);
                result = e.mem.u32(new_slot);
            } else {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_e380,
                    crate::extra_data::more_setters::set_weapon_mod_slot(
                        e,
                        crate::word_as(old_extra),
                        crate::word_as(u32::from(slot))
                    )
                );
                let list = word_at_0(e, mod_item(e));
                crate::forms::unplaced_a_005::prepend(e, list, old_slot);
                result = e.mem.u32(old_slot);
            }
        } else if count == 1 {
            let list = word_at_0(e, entry);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(list),
                    crate::word_as(old_slot)
                )
            );
        }
        if merged || count == 1 {
            let new_extra = e.mem.u32(new_slot);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9f80,
                crate::extra_data::access::set_script_locals(e, crate::word_as(new_extra), 0u32)
            );
            let new_extra = e.mem.u32(new_slot);
            if new_extra != 0 {
                e.vcall(new_extra, 0, &args![1u32]);
            }
            if result == e.mem.u32(new_slot) {
                result = 0;
            }
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_d880,
            crate::forms::inventory_stacks::find_mod_object(
                e,
                crate::word_as(weapon),
                u32::from(slot)
            )
        ) == 0xa
            && result != 0
        {
            let health = f64::from(typed_call!(
                crate::extra_data::FAMILY,
                0x0041_86f0,
                crate::extra_data::access::health(e, crate::word_as(result))
            ));
            let value = e
                .call(WEAPON_MOD_EFFECT_VALUE, &args![weapon, 0xau32, 0u32])
                .f64();
            let health = x87_store32(x87_add(value, health));
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9970,
                crate::extra_data::access::set_health(
                    e,
                    crate::word_as(result),
                    crate::word_as(health)
                )
            );
        }
        if fitted {
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x21u32))
            );
        }
        fitted
    })
}

// Typed from 00783ed0
/// `ItemModMenu::DoEnter` (Xbox PDB): entering the list (`0xf`) moves the Pip-Boy knob when the
/// highlighted row changed, clears the description and, for a highlighted item with a weapon
/// being modified, shows the item's description (`DESC`), its icon and the description trait's
/// float.
pub fn item_mod_menu_do_enter(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    let base = this.addr();
    if id != 0xf {
        return;
    }
    let item = typed_call!(
        crate::interface::FAMILY,
        0x007a_1910,
        crate::interface::map_menu::fn_007a1910(e, crate::word_as(base + MOD_LIST))
    );
    let row = if item != 0 {
        let tile = e.vcall(base + MOD_LIST, 4, &args![]).u32();
        let value = f64::from(get_float(e, tile, 0xfac));
        ftol(e, value)
    } else {
        0
    };
    if e.global::<i32>(LAST_ROW) != row {
        let step = setting_float(KNOB_STEP_SETTING);
        let step = if e.global::<i32>(LAST_ROW) < row {
            x87_quiet_bits(e.mem.u32(step))
        } else {
            x87_store32(-x87_load32(e.mem.u32(step)))
        };
        let time = setting_float(KNOB_TIME_SETTING);
        let time = x87_quiet_bits(e.mem.u32(time));
        let manager = in_place::manager(e);
        let pipboy = typed_call!(
            crate::interface::FAMILY,
            0x0070_4370,
            crate::interface::interface_ranges::fn_00704370(e, crate::word_as(manager))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_8610,
            crate::interface::pipboy::move_knob(
                e,
                crate::word_as(pipboy),
                0u32,
                crate::word_as(step),
                crate::word_as(time),
                1u8
            )
        );
        e.set_global(LAST_ROW, row);
    }
    let description = e.mem.u32(base + 0x5c);
    set_string(e, description, 0xfc4, EMPTY_TEXT);
    if item == 0 || mod_item(e) == 0 {
        return;
    }
    let object = word_at_8(e, item);
    let text = e
        .vcall(
            object.wrapping_add(0x74),
            0x10,
            &args![0u32, DESCRIPTION_SIGNATURE],
        )
        .u32();
    let description = e.mem.u32(base + 0x5c);
    set_string(e, description, 0xfc4, text);
    let icon = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_e200,
        crate::forms::component_queries::item_change_get_icon_one(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    );
    let image = e.mem.u32(me(e).wrapping_add(0x34));
    set_string(e, image, 0xfcc, icon);
    let value = x87_quiet_bits(e.global::<u32>(DESCRIPTION_FLOAT));
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(DESCRIPTION_TRAIT_NAME))
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(base + 0x54);
    set_float(e, tile, trait_id as i32, value);
}

// Typed from 00784050
pub fn item_mod_menu_do_leave(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    let base = this.addr();
    if id != 0xf {
        return;
    }
    let tile = e.mem.u32(base + 0x4c);
    set_int(e, tile, 0xfa3, 0);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(
            e,
            crate::word_as(base + MOD_LIST)
        )
    ))
    .u32()
        > 1
    {
        let tile = e.mem.u32(base + 0x48);
        set_int(e, tile, 0xfa3, 0);
    }
}

// Typed from 007840a0
pub fn item_mod_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    if button != 6 && button != 0xa {
        return false;
    }
    typed_call!(
        super::FAMILY,
        0x0070_6f30,
        super::interface_cpp_p2::interface_play_menu_sound(e, 3)
    );
    e.vcall(this.addr(), 0xc, &args![0xcu32, 0u32]);
    true
}

/// Adds `item` to the mod list with its full name and sets the entry's trait `011d9f4c` to 1;
/// answers the entry.
fn add_mod_entry(e: &mut Engine, item: u32) -> u32 {
    let name = typed_call!(
        crate::forms::FAMILY,
        0x004b_e2d0,
        crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
    );
    let list = me(e) + MOD_LIST;
    let entry = e
        .call(LIST_ADD_ITEM, &args![list, item, name, 0u32, 0u32])
        .u32();
    let trait_id = e.global::<u32>(ITEM_MOD_TRAIT);
    set_int(e, entry, trait_id as i32, 1);
    entry
}

/// A new `ItemChange` of `count` of `object` (0x0c bytes; 0 when the allocation fails).
fn new_item_change(e: &mut Engine, object: impl FnOnce(&mut Engine) -> u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    let object = object(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c550,
        crate::forms::component_queries::item_change_item_change(
            e,
            crate::word_as(block),
            crate::word_as(object),
            crate::word_as(1u32)
        )
    )
    .addr()
}

// Typed from 007840f0
pub fn item_mod_menu_update(e: &mut Engine) {
    if mod_item(e) == 0 {
        return;
    }
    let weapon = word_at_8(e, mod_item(e));
    let mut mods = [0u32; 3];
    let slots = e.call(ITEM_GET_MOD_SLOTS, &args![mod_item(e)]).u8() as i8;
    if slots != 0 {
        for (i, bit) in [1u32, 2, 4].into_iter().enumerate() {
            if (slots as i32 as u32) & bit == 0 {
                continue;
            }
            mods[i] = e.call(WEAPON_MOD, &args![weapon, bit]).u32();
            let mod_object = mods[i];
            let item = new_item_change(e, |_| mod_object);
            let entry = add_mod_entry(e, item);
            set_entry_trait(e, entry, 0xfa3, 1);
        }
    }
    e.with_stack(8, |e, group| {
        super::menu_manager::empty_list(e, group.addr());
        let player = e.global::<u32>(PLAYER);
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        );
        let object = word_at_8(e, mod_item(e));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_4ca0,
            crate::forms::inventorychanges::inventory_changes_get_item_mod_group(
                e,
                crate::word_as(changes),
                crate::word_as(object),
                crate::word_as(group)
            )
        );
        let mut node = group.addr();
        while node != 0 && node_item(e, node) != 0 {
            let mut k = 0i32;
            loop {
                let stack = node_item(e, node);
                if k >= word_at_4(e, stack) as i32 {
                    break;
                }
                let stack = node_item(e, node);
                let is_fitted = |e: &mut Engine| {
                    mods.iter().any(|&fitted| {
                        let object = word_at_8(e, stack);
                        object == fitted
                    })
                };
                if !is_fitted(e) {
                    if k == 0 {
                        add_mod_entry(e, stack);
                    } else {
                        let copy = new_item_change(e, |e| {
                            let stack = node_item(e, node);
                            word_at_8(e, stack)
                        });
                        let stack = node_item(e, node);
                        let mut extra = word_at_0(e, stack);
                        while extra != 0 && node_item(e, extra) != 0 {
                            let element = extra;
                            let list = word_at_0(e, copy);
                            crate::forms::unplaced_a_005::prepend(e, list, element);
                            extra = word_at_4(e, extra);
                        }
                        add_mod_entry(e, copy);
                    }
                }
                k += 1;
            }
            node = word_at_4(e, node);
        }
        let language = setting_string(e, LANGUAGE_SETTING);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(language),
                crate::word_as(LANGUAGE_DEFAULT)
            )
        ) != 0
        {
            relabel(e);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(group))
        );
    });
}

/// The labels [`item_mod_menu_update`] sets for another language.
fn relabel(e: &mut Engine) {
    let text = setting_string(e, 0x011d_4378);
    let menu_tile = word_at_4(e, me(e));
    let child = e
        .call(TILE_GET_CHILD_BY_NAME, &args![menu_tile, LABEL_CHILD_NAME])
        .u32();
    set_string(e, child, 0xfc4, text);
    let title = e.global::<u32>(TITLE_TRAIT);
    for offset in [0x38u32, 0x4c] {
        let text = setting_string(e, 0x011d_4da4);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        set_string(e, tile, title as i32, text);
    }
    for (offset, setting) in [(0x54u32, 0x011d_1f2cu32), (0x58, 0x011d_29f4)] {
        let text = setting_string(e, setting);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        set_string(e, tile, 0xfc4, text);
    }
}

// Typed from 007846a0
pub fn item_mod_menu_reset_menu(e: &mut Engine) {
    e.vcall(me(e) + MOD_LIST, 0x1c, &args![]);
    e.set_global(MOD_ITEM, 0u32);
    e.vcall(me(e), 0x14, &args![0xfu32, 0u32]);
    let tile = e.mem.u32(me(e) + 0x48);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7dc0,
        crate::dispatch::tile_graph::remove_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0XFA9)
        )
    );
    let tile = e.mem.u32(me(e) + 0x48);
    set_int(e, tile, 0xfa3, 0);
}

// Typed from 00783410
pub fn item_mod_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0078_3650,
        item_mod_menu_destructor(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00783650
pub fn item_mod_menu_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ITEM_MOD_MENU_VTABLE);
    let tile = e.mem.u32(this.addr().wrapping_add(0x48));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7dc0,
        crate::dispatch::tile_graph::remove_fade_control(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0XFA9)
        )
    );
    e.set_global(ITEM_MOD_MENU, 0u32);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_08e0,
        crate::interface::barter_menu::fn_007308e0(e, crate::word_as(this.byte_add(MOD_LIST)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00784710
pub fn item_mod_menu_init_item_mod_menu(e: &mut Engine, item: u32, flag: u8) {
    if flag != 0 {
        e.set_global(MODDING_UNEQUIPPED, 0u8);
    }
    if me(e) == 0 {
        return;
    }
    if item != 0 {
        e.set_global(MOD_ITEM, item);
    }
    if mod_item(e) != 0
        && flag != 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ddd0,
            crate::forms::record_streams::item_change_get_worn(
                e,
                crate::word_as(mod_item(e)),
                crate::word_as(0u32)
            )
        )
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_db40,
            crate::forms::inventory_stacks::item_change_set_is_modding(
                e,
                crate::word_as(mod_item(e))
            )
        );
        let extra = first_extra_list(e, mod_item(e));
        let count = word_at_4(e, mod_item(e));
        let object = word_at_8(e, mod_item(e));
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0088_c790,
            crate::ai::actor_p2_equip::queue_un_equip_object(
                e,
                crate::word_as(player),
                crate::word_as(object),
                crate::word_as(count),
                crate::word_as(extra),
                0u8,
                0u8,
                1u8
            )
        );
        e.set_global(MODDING_UNEQUIPPED, 1u8);
    }
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(mod_item(e)),
            crate::word_as(1u32)
        )
    ));
    let ratio = x87_store32(x87_div(health, e.global::<f64>(FULL_HEALTH)));
    let bar = e.mem.u32(me(e) + 0x38);
    set_float(e, bar, 0x1004, ratio);
    let bar = e.mem.u32(me(e) + 0x38);
    set_int(e, bar, 0xfa3, 1);
    let object = word_at_8(e, mod_item(e));
    let title = e.global::<u32>(TITLE_TRAIT);
    let value_trait = VALUE_TRAIT;
    if u32::from(e.mem.u8(object.wrapping_add(4))) == 0x28 {
        let text = setting_string(e, 0x011d_2c7cu32);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_string(e, tile, title as i32, text);
        let object = word_at_8(e, mod_item(e));
        // 00784856: the cdecl `006450f0` reads four words (its [EBP+0x14] too); the fourth is
        // the 0 pushed at 0078483d (ADD ESP,0xc pops only three, the slot is reused for
        // `004bd510`'s first word).
        let damage = e
            .call(CALC_WEAPON_DAMAGE, &args![object, ratio, item, 0u32])
            .f64();
        let rounded = e
            .call(
                ROUND_TO_MULTIPLE,
                &args![x87_store32(damage), 1.0f32.to_bits()],
            )
            .f64();
        let damage = ftol(e, rounded);
        let trait_id = e.global::<u32>(value_trait);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_int(e, tile, trait_id as i32, damage);
        let object = word_at_8(e, mod_item(e));
        let name = super::interface_cpp_p2::name_characters(e, object.wrapping_add(0x30));
        let tile = e.mem.u32(me(e) + 0x28);
        set_string(e, tile, 0xfc4, name);
    } else {
        let text = setting_string(e, 0x011d_20c4u32);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_string(e, tile, title as i32, text);
        let object = word_at_8(e, mod_item(e));
        let armor = typed_call!(crate::forms::FAMILY, 0x004b_e060, crate::forms::operations::inventorychanges_query(e, crate::word_as(object)); registers object).f64();
        let armor = ftol(e, armor);
        // 007848f1: the cdecl `00646360` takes (armour, ratio); its second word is the
        // ratio pushed at 007848d2 (ADD ESP,4 pops only the first, the slot is reused
        // for `00476b20`).
        let rating = e.call(CALC_ARMOR_RATING, &args![armor, ratio]).f64();
        let rounded = { let arg0 = x87_store32(rating); engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b20, crate::forms::impact_records::round_health_up(e, crate::word_as(arg0)); registers arg0) }.f64();
        let rating = ftol(e, rounded);
        let trait_id = e.global::<u32>(value_trait);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_int(e, tile, trait_id as i32, rating);
    }
    if item != 0 {
        e.vcall(me(e) + MOD_LIST, 0x1c, &args![]);
        let icon = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_e200,
            crate::forms::component_queries::item_change_get_icon_one(
                e,
                crate::word_as(mod_item(e)),
                crate::word_as(0u32)
            )
        );
        let image = e.mem.u32(me(e) + 0x34);
        set_string(e, image, 0xfcc, icon);
        typed_call!(super::FAMILY, 0x0078_40f0, item_mod_menu_update(e));
    }
    let list = me(e) + MOD_LIST;
    typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            0x0078_36d0u32,
            crate::word_as(0u32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
    e.vcall(me(e) + MOD_LIST, 0x20, &args![0x0078_3810u32]);
    if item != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
    {
        // 007849ca: the list's +0x14 (`007a30a0`, RET 8) takes the 1 and 0 pushed last;
        // the 0xfc3 and 1 pushed first are the last two words of `00715860` (RET 0xc).
        let first = e.vcall(me(e) + MOD_LIST, 0x14, &args![1u32, 0u32]).u32();
        let manager = in_place::manager(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5860,
            crate::interface::interface_manager::interface_manager_set_current_focus_target(
                e,
                crate::word_as(manager),
                crate::word_as(first),
                crate::word_as(0xfc3u32),
                crate::word_as(1u32)
            )
        );
    }
    let highlighted = e.vcall(me(e) + MOD_LIST, 4, &args![]).u32();
    e.vcall(me(e), 0x10, &args![0xfu32, highlighted]);
    if item != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_46f0,
            crate::interface::interface_cpp::fn_007046f0(e, 1u8, 0u8, 0u8)
        );
        let class = typed_call!(super::FAMILY, 0x0078_3640, fn_00783640(e));
        let manager = in_place::manager(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_8630,
            crate::interface::menu_navigation::tutorial_manager_show_message(
                e,
                crate::word_as(manager.wrapping_add(0x4d4)),
                crate::word_as(6u32),
                crate::word_as(class),
                crate::word_as(0x1f4u32)
            )
        );
    }
}

/// This unit's functions, by exe address (its `DoClick`, `007838a0`, is overridable: callers keep
/// calling it by address).
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0078_3310, item_mod_menu_item_mod_menu(Ptr) -> Ptr),
        entry!(0x0078_33d0, item_mod_menu_get_class(Ptr) -> u32),
        entry!(0x0078_33e0, item_mod_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x0078_3410,
            item_mod_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0078_3440, item_mod_menu_create() -> u32),
        entry!(0x0078_3640, fn_00783640() -> u32),
        entry!(0x0078_3650, item_mod_menu_destructor(Ptr)),
        entry!(0x0078_36d0, item_mod_menu_init_func(u32, u32)),
        entry!(0x0078_3810, fn_00783810(u32, u32) -> i32),
        entry!(0x0078_3af0, item_mod_menu_item_mod_item(Ptr, u32) -> bool),
        entry!(0x0078_3ed0, item_mod_menu_do_enter(Ptr, i32, u32)),
        entry!(0x0078_4050, item_mod_menu_do_leave(Ptr, i32, u32)),
        entry!(
            0x0078_40a0,
            item_mod_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool
        ),
        entry!(0x0078_40f0, item_mod_menu_update()),
        entry!(0x0078_46a0, item_mod_menu_reset_menu()),
        entry!(0x0078_4710, item_mod_menu_init_item_mod_menu(u32, u8)),
    ]
}
