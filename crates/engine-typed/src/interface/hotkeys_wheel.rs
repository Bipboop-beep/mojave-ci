//! The hot keys wheel unit (the Xbox PDB's `fallout/interface/hotkeyswheel` source): the wheel's
//! set-up, visibility, hotkey list, assignment and use, the highlight's move and its setting, and
//! the d-pad test. The translation is engine-fallout-interface's `hotkeyswheel.rs`, which these
//! functions replace at the same addresses.
//!
//! **Native.** The wheel's fields are read and written in place (the parent tile at +0, the eight
//! tile pointers at +4, the selecting flag at +0x24, the last highlighted hotkey at +0x28 and the
//! two user trait ids at +0x2c and +0x30), as are the player's word, the tick object, the last
//! asked hotkey and its tick, the model object, a form's type byte, the words at +0, +4 and +8 of
//! an entry, a word's own address and the player's saved acquire object. The tiles' getters and
//! setters are the dispatch family's (through `typed_call!`); everything else no family types
//! stays a call by address (the inventory changes and their hotkey entries, the item's name and
//! worn state, the equipment queues, the player's 3D update, the model loader and the strings).
//!
//! **Floats.** The main thread's precision: the x87 steps in the exe's order, a float to an
//! integer through `_ftol2_sse`.

use super::interface_cpp::in_place;
use super::interface_cpp_p3;
use super::menu_manager_p2::child_by_name as get_child_by_name;
use crate::dispatch;
use engine_core::args;
use engine_core::prelude::*;
use engine_core::typed_call;

/// The player character object (the word at `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The object whose word at +0x14 is a tick count (`00825c00` reads it).
const TICK_OBJECT: u32 = 0x011f_6394;
/// The hotkey `MoveHighlight` last asked to highlight (a static `int`, initially -1) and the tick
/// count when that changed.
const LAST_ASKED: u32 = 0x0119_f33c;
const LAST_ASKED_TICK: u32 = 0x011d_88f4;
/// The `float` 50.0: ticks the highlight waits before following the pad.
const HIGHLIGHT_DELAY: u32 = 0x0101_b268;
/// A `float` constant (2.0) passed to the message call.
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// The object (word at `011c3b3c`) that model paths are handed to.
const MODEL_OBJECT: u32 = 0x011c_3b3c;

/// The `HotKeysWheel` object's fields (0x34 bytes; the eight tile pointers at +4).
const P_WHEEL: u32 = 0x00;
const TILES: u32 = 4;
const B_SELECTING_HOTKEY: u32 = 0x24;
const LAST_HIGHLIGHTED: u32 = 0x28;
const UT_HIGHLIGHTED_HOTKEY: u32 = 0x2c;
const UT_HIGHLIGHTED_TEXT: u32 = 0x30;
/// The number of hotkey tiles and the hotkey (1) that is never shown or used.
const HOTKEY_COUNT: u32 = 8;
const SKIPPED_HOTKEY: i32 = 1;
/// Trait ids (the `Tile::enumTrait` numbers the PC build uses).
const TRAIT_VISIBLE: i32 = 0xfa3;
const TRAIT_STRING: i32 = 0xfc4;

const CHECK_MENU_BUTTON: u32 = 0x0071_7a40;
/// The tick count's field in the tick object (the word at +0x14, `00825c00`), done in place.
const TICK_COUNT_FIELD: u32 = 0x14;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const HOTKEY_ENTRY: u32 = 0x004b_f4b0;
const HOTKEY_ENTRIES: u32 = 0x004b_f660;
const GET_EQUIP_TYPE_ICON_FILENAME: u32 = 0x0047_9540;
const QUEUE_EQUIP_OBJECT: u32 = 0x0088_c650;
const QUEUE_UNEQUIP_OBJECT: u32 = 0x0088_c790;
const MESSAGE_SETTING: u32 = 0x011d_2af0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;

/// `TESBoundObject`'s and `TESModelTextureSwap`'s RTTI type descriptors.
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_MODEL_TEXTURE_SWAP: u32 = 0x0118_31c4;

/// `"HotKeyWheel: Hot key wheel being initialized with a NULL parent tile.
/// This...should not...be!"`.
const NULL_PARENT_MESSAGE: u32 = 0x0106_eaa0;
/// `"HK_Item_%d"`, `"_SelectedHotkey"`, `"_SelectedText"`.
const ITEM_NAME_FORMAT: u32 = 0x0106_ea94;
const SELECTED_HOTKEY_NAME: u32 = 0x0106_ea84;
const SELECTED_TEXT_NAME: u32 = 0x0106_ea74;
/// The interface's icon folder name, `"_HotKeyIcon"`, `"_HotKeyAssigned"` and `"%s (%d)"`.
const ICON_DIRECTORY: u32 = 0x0106_eb24;
const HOTKEY_ICON_NAME: u32 = 0x0106_eb18;
const HOTKEY_ASSIGNED_NAME: u32 = 0x0106_eb08;
const NAME_AND_COUNT_FORMAT: u32 = 0x0106_eb00;
/// The empty string.
const EMPTY_STRING: u32 = 0x0101_1584;

/// A `float` copied through `FLD` / `FSTP`: a signaling NaN comes out quiet.
#[inline]
pub(crate) fn through_x87(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

/// The tile of hotkey `index` (the pointer array has no bounds check).
#[inline]
pub(crate) fn hotkey_tile(e: &Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(TILES)
            .wrapping_add(index.wrapping_mul(4)),
    )
}

/// `Tile::SetInt` (the dispatch family's).
#[inline]
pub(super) fn set_trait_from_int(e: &mut Engine, tile: u32, trait_id: i32, value: i32) {
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(tile), trait_id, value)
    );
}

/// `Tile::SetString` with the flag 1 (the dispatch family's).
#[inline]
pub(super) fn set_string(e: &mut Engine, tile: u32, trait_id: i32, text: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1350,
        dispatch::tile::set_string(e, Ptr::new(tile), trait_id, Ptr::new(text), 1)
    );
}

/// `Tile::GetString` (the dispatch family's).
#[inline]
fn get_string(e: &mut Engine, tile: u32, trait_id: i32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11f0,
        dispatch::tile::get_string(e, Ptr::new(tile), trait_id)
    )
    .addr()
}

/// `Tile::IsTrue` (the dispatch family's).
#[inline]
fn is_trait_true(e: &mut Engine, tile: u32, trait_id: i32) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1230,
        dispatch::tile::is_true(e, Ptr::new(tile), trait_id)
    )
}

/// `InterfaceManager::CheckMenuButton` (cdecl: button, flag).
fn check_menu_button(e: &mut Engine, button: u32) -> i32 {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7a40,
        crate::interface::interface_manager_p2::interface_manager_check_menu_button(
            e,
            crate::word_as(button),
            crate::word_as(0u32)
        )
    )
}

/// The first extra data list of an inventory entry: the first item of the list its first word
/// points at, 0 for none.
fn first_extra_data(e: &mut Engine, entry: u32) -> u32 {
    let list = e.mem.u32(entry);
    if list == 0 {
        0
    } else {
        e.mem.u32(list)
    }
}

/// The biped model of an object: `GetBipedTESModel` of the object and the player, or the object
/// cast to `TESModelTextureSwap` when that is null.
fn biped_model(e: &mut Engine, entry: u32) -> u32 {
    let form = e.mem.u32(entry.wrapping_add(8));
    let player: u32 = e.global(PLAYER);
    let model = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1090,
        crate::forms::record_streams::tes_biped_model_form_get_biped_tes_model(
            e,
            crate::word_as(form),
            crate::word_as(player)
        )
    );
    if model != 0 {
        return model;
    }
    let form = e.mem.u32(entry.wrapping_add(8));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0i32),
            crate::word_as(TYPE_BOUND_OBJECT),
            crate::word_as(TYPE_MODEL_TEXTURE_SWAP),
            crate::word_as(0i32)
        )
    )
}

// Typed from 00701610
pub fn hotkeys_wheel_initialize(e: &mut Engine, this: Ptr, parent: Ptr) {
    // The exe's frame (`SUB ESP,0x10` under the exception record, then the record link): the
    // text at `EBP-0x14` (+0xc).
    e.with_stack(0x20, |e, frame| {
        let text = frame.addr() + 0xc;
        in_place::empty_string(e, text);
        if parent.is_null() {
            e.call(PRINT_MESSAGE, &args![NULL_PARENT_MESSAGE]);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
            return;
        }
        e.mem
            .set_u32(this.addr().wrapping_add(P_WHEEL), parent.addr());
        for index in 0..HOTKEY_COUNT {
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, ITEM_NAME_FORMAT, index]); words text, ITEM_NAME_FORMAT, index);
            let name = e.mem.u32(text);
            let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
            let tile = get_child_by_name(e, wheel, name);
            e.mem.set_u32(
                this.addr().wrapping_add(TILES).wrapping_add(4 * index),
                tile,
            );
        }
        let id = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(SELECTED_HOTKEY_NAME),
                crate::word_as(-1i32)
            )
        );
        e.mem
            .set_u32(this.addr().wrapping_add(UT_HIGHLIGHTED_HOTKEY), id as u32);
        let id = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(SELECTED_TEXT_NAME),
                crate::word_as(-1i32)
            )
        );
        e.mem
            .set_u32(this.addr().wrapping_add(UT_HIGHLIGHTED_TEXT), id as u32);
        e.mem
            .set_u8(this.addr().wrapping_add(B_SELECTING_HOTKEY), 0);
        let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
        let hotkey_trait = e.mem.i32(this.addr().wrapping_add(UT_HIGHLIGHTED_HOTKEY));
        set_trait_from_int(e, wheel, hotkey_trait, -1);
        let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
        let text_trait = e.mem.i32(this.addr().wrapping_add(UT_HIGHLIGHTED_TEXT));
        set_string(e, wheel, text_trait, EMPTY_STRING);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 00701740
pub fn hotkeys_wheel_get_visible(e: &mut Engine, this: Ptr) -> bool {
    let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
    is_trait_true(e, wheel, TRAIT_VISIBLE)
}

// Typed from 00701760
pub fn hotkeys_wheel_set_visible(e: &mut Engine, this: Ptr, visible: bool) {
    if visible {
        typed_call!(
            super::FAMILY,
            0x0070_17b0,
            hotkeys_wheel_update_hotkey_list(e, this)
        );
        let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
        set_trait_from_int(e, wheel, TRAIT_VISIBLE, 1);
    } else {
        let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
        set_trait_from_int(e, wheel, TRAIT_VISIBLE, 0);
    }
}

// Typed from 007017b0
/// `HotKeysWheel::UpdateHotkeyList` (Xbox PDB): with inventory changes for the player, fills each
/// hotkey tile except number 1 from the player's hotkey entries. An assigned tile gets the icon
/// (the equip type's icon in the interface's icon folder, user trait `_HotKeyIcon`), the user trait `_HotKeyAssigned`
/// set to 1 and its string trait set to the item's name (`"<name> (<count>)"` for a count above 1).
/// An empty tile gets `_HotKeyAssigned` 0 and an empty string. Every entry is destroyed at the end
/// (also number 1) and the array freed.
pub fn hotkeys_wheel_update_hotkey_list(e: &mut Engine, this: Ptr) {
    let player: u32 = e.global(PLAYER);
    let inventory = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    );
    // The exe's frame (`SUB ESP,0x30` under the exception record, then the record link): the
    // text at `EBP-0x14` (+0x2c).
    e.with_stack(0x40, |e, frame| {
        let text = frame.addr() + 0x2c;
        in_place::empty_string(e, text);
        if inventory != 0 {
            let entries = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_f660, crate::forms::inventory_changes::fn_004bf660(e, crate::word_as(inventory), crate::word_as(0u32), crate::word_as(7u32)));
            for index in 0..HOTKEY_COUNT {
                if index as i32 == SKIPPED_HOTKEY {
                    continue;
                }
                let entry = e.mem.u32(entries.wrapping_add(4 * index));
                if entry != 0 {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0043_8390,
                        crate::extra_data::object_templates::fn_00438390(
                            e,
                            crate::word_as(text),
                            crate::word_as(ICON_DIRECTORY)
                        )
                    );
                    let form = e.mem.u32(entry.wrapping_add(8));
                    let equip_type = typed_call!(
                        crate::forms::FAMILY,
                        0x0047_9430,
                        crate::forms::bgs_equip_type::get_equip_type(e, crate::word_as(form))
                    );
                    let icon = e
                        .call(GET_EQUIP_TYPE_ICON_FILENAME, &args![equip_type])
                        .u32();
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_4820,
                        crate::magic::operations::bs_string_append(
                            e,
                            crate::word_as(text),
                            crate::word_as(icon)
                        )
                    );
                    let path = e.mem.u32(text);
                    let icon_trait = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1860,
                        crate::dispatch::text_traits::lookup(e, crate::word_as(HOTKEY_ICON_NAME))
                    );
                    let tile = hotkey_tile(e, this, index);
                    set_string(e, tile, icon_trait, path);
                    let assigned = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1860,
                        crate::dispatch::text_traits::lookup(
                            e,
                            crate::word_as(HOTKEY_ASSIGNED_NAME)
                        )
                    );
                    let tile = hotkey_tile(e, this, index);
                    set_trait_from_int(e, tile, assigned, 1);
                    let count = e.mem.u32(entry.wrapping_add(4)) as i32;
                    if count > 1 {
                        let count = e.mem.u32(entry.wrapping_add(4));
                        let name = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_e2d0,
                            crate::forms::operations::item_change_get_full_name(
                                e,
                                crate::word_as(entry)
                            )
                        );
                        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, NAME_AND_COUNT_FORMAT, name, count]); words text, NAME_AND_COUNT_FORMAT, name, count);
                    } else {
                        let name = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_e2d0,
                            crate::forms::operations::item_change_get_full_name(
                                e,
                                crate::word_as(entry)
                            )
                        );
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0043_8390,
                            crate::extra_data::object_templates::fn_00438390(
                                e,
                                crate::word_as(text),
                                crate::word_as(name)
                            )
                        );
                    }
                    let shown = e.mem.u32(text);
                    let tile = hotkey_tile(e, this, index);
                    set_string(e, tile, TRAIT_STRING, shown);
                } else {
                    let assigned = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1860,
                        crate::dispatch::text_traits::lookup(
                            e,
                            crate::word_as(HOTKEY_ASSIGNED_NAME)
                        )
                    );
                    let tile = hotkey_tile(e, this, index);
                    set_trait_from_int(e, tile, assigned, 0);
                    let tile = hotkey_tile(e, this, index);
                    set_string(e, tile, TRAIT_STRING, EMPTY_STRING);
                }
            }
            for index in 0..HOTKEY_COUNT {
                let entry = e.mem.u32(entries.wrapping_add(4 * index));
                if entry != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_59e0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                            e,
                            crate::word_as(entry),
                            1u32
                        )
                    );
                }
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(entries))
            );
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 007019e0
pub fn fn_007019e0(e: &mut Engine, this: Ptr, entry: u32) {
    let player: u32 = e.global(PLAYER);
    let inventory = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    );
    if entry == 0 || e.mem.u8(this.addr().wrapping_add(B_SELECTING_HOTKEY)) == 0 || inventory == 0 {
        return;
    }
    let hotkey = e.mem.i32(this.addr().wrapping_add(LAST_HIGHLIGHTED));
    let old = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f4b0,
        crate::forms::inventory_changes::fn_004bf4b0(
            e,
            crate::word_as(inventory),
            crate::word_as(hotkey)
        )
    );
    let extra = first_extra_data(e, entry);
    if old != 0 {
        let hotkey = e.mem.i32(this.addr().wrapping_add(LAST_HIGHLIGHTED));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f330,
            crate::forms::inventory_stacks::inventory_changes_remove_hot_key_item(
                e,
                crate::word_as(inventory),
                crate::word_as(old),
                hotkey
            )
        );
        if e.mem.u32(old.wrapping_add(8)) != 0 {
            let model = biped_model(e, old);
            if model != 0 {
                let path = e.vcall(model, 0x14, &args![]).u32();
                let loader: u32 = e.global(MODEL_OBJECT);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_a5e0,
                    crate::cell_refs::tes_p2::fn_0045a5e0(
                        e,
                        crate::word_as(loader),
                        crate::word_as(path)
                    )
                );
            }
        }
    }
    let hotkey = e.mem.i32(this.addr().wrapping_add(LAST_HIGHLIGHTED));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f800,
        crate::forms::inventory_stacks::inventory_changes_set_hot_key_item(
            e,
            crate::word_as(inventory),
            crate::word_as(entry),
            crate::word_as(extra),
            hotkey
        )
    );
    if e.mem.u32(entry.wrapping_add(8)) != 0 {
        let model = biped_model(e, entry);
        if model != 0 {
            let path = e.vcall(model, 0x14, &args![]).u32();
            let loader: u32 = e.global(MODEL_OBJECT);
            typed_call!(crate::cell_refs::FAMILY, 0x0044_7080, crate::cell_refs::model_requests::model_loader_load_file(e, Ptr::new(loader), path, 0, 1, 0, 0, 0); words loader, path, 0u32, 1u32, 0u32, 0u32, 0u32);
        }
    }
    typed_call!(
        super::FAMILY,
        0x0070_17b0,
        hotkeys_wheel_update_hotkey_list(e, this)
    );
    let form = e.mem.u32(entry.wrapping_add(8));
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ded0,
        crate::ai::actor_melee::play_pickup_sound(
            e,
            crate::word_as(player),
            crate::word_as(form),
            1u8,
            0u8
        )
    );
    e.mem
        .set_u8(this.addr().wrapping_add(B_SELECTING_HOTKEY), 0);
    if old != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(old),
                1u32
            )
        );
    }
}

// Typed from 00701bd0
/// `HotKeysWheel::MoveHighlight` (Xbox PDB): returns the hotkey now highlighted (-1 for none) and
/// highlights it. Hotkey 1 does nothing and answers -1.
///
/// Without the gamepad the hotkey is the argument (-1 for a negative one). With it, a negative
/// argument is read from the four d-pad buttons; the highlight then moves when the hotkey differs
/// from the current one and either more than 50 ticks have passed since the pad last asked for a
/// different hotkey or one of the two is -1.
pub fn hotkeys_wheel_move_highlight(e: &mut Engine, this: Ptr, hotkey: i32) -> i32 {
    let mut result = -1;
    if hotkey == SKIPPED_HOTKEY {
        return -1;
    }
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        if hotkey >= 0 {
            result = hotkey;
        }
        typed_call!(
            super::FAMILY,
            0x0070_1e00,
            hotkeys_wheel_highlight_hotkey(e, this, result)
        );
        return result;
    }
    if hotkey < 0 {
        let held = |button: i32| button == 2 || button == 0;
        let up = check_menu_button(e, 2);
        let left = check_menu_button(e, 1);
        let right = check_menu_button(e, 4);
        let down = check_menu_button(e, 3);
        let (up, left, right, down) = (held(up), held(left), held(right), held(down));
        if up {
            result = if right {
                5
            } else if down {
                7
            } else {
                6
            };
        } else if left {
            if right {
                result = 0;
            } else if down {
                result = 2;
            }
        } else if right {
            result = 3;
        } else if down {
            result = 4;
        }
    }
    let highlighted_trait = e.mem.i32(this.addr().wrapping_add(UT_HIGHLIGHTED_HOTKEY));
    let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
    let highlighted = typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(wheel), highlighted_trait)
    );
    let current = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(highlighted))
    ))
    .i32();
    if result != current {
        if result != e.global::<i32>(LAST_ASKED) {
            e.set_global(LAST_ASKED, result);
            let ticks = e.mem.u32(TICK_OBJECT.wrapping_add(TICK_COUNT_FIELD));
            e.set_global(LAST_ASKED_TICK, ticks);
        }
        let ticks = e.mem.u32(TICK_OBJECT.wrapping_add(TICK_COUNT_FIELD));
        let elapsed = ticks.wrapping_sub(e.global::<u32>(LAST_ASKED_TICK));
        let delay: f32 = e.global(HIGHLIGHT_DELAY);
        if f64::from(delay) < f64::from(elapsed) || result == -1 || current == -1 {
            typed_call!(
                super::FAMILY,
                0x0070_1e00,
                hotkeys_wheel_highlight_hotkey(e, this, result)
            );
        }
    }
    result
}

// Typed from 00701e00
pub fn hotkeys_wheel_highlight_hotkey(e: &mut Engine, this: Ptr, hotkey: i32) {
    let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
    let highlighted_trait = e.mem.i32(this.addr().wrapping_add(UT_HIGHLIGHTED_HOTKEY));
    set_trait_from_int(e, wheel, highlighted_trait, hotkey);
    let text = if hotkey >= 0 && hotkey != SKIPPED_HOTKEY {
        let tile = hotkey_tile(e, this, hotkey as u32);
        get_string(e, tile, TRAIT_STRING)
    } else {
        EMPTY_STRING
    };
    let wheel = e.mem.u32(this.addr().wrapping_add(P_WHEEL));
    let text_trait = e.mem.i32(this.addr().wrapping_add(UT_HIGHLIGHTED_TEXT));
    set_string(e, wheel, text_trait, text);
    if hotkey >= 0 {
        e.mem
            .set_u32(this.addr().wrapping_add(LAST_HIGHLIGHTED), hotkey as u32);
        e.mem
            .set_u8(this.addr().wrapping_add(B_SELECTING_HOTKEY), 1);
    }
}

// Typed from 00701e80
/// Uses the highlighted hotkey (a handler of the wheel's menu): equips the entry on the hotkey,
/// or unequips it when it is worn.
pub fn fn_00701e80(e: &mut Engine, this: Ptr) {
    let player: u32 = e.global(PLAYER);
    let inventory = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    );
    let entry = if inventory != 0 {
        let hotkey = e.mem.i32(this.addr().wrapping_add(LAST_HIGHLIGHTED));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f4b0,
            crate::forms::inventory_changes::fn_004bf4b0(
                e,
                crate::word_as(inventory),
                crate::word_as(hotkey)
            )
        )
    } else {
        0
    };
    let extra = if entry != 0 {
        first_extra_data(e, entry)
    } else {
        0
    };
    let mut counted = false;
    if entry != 0 {
        let form = e.mem.u32(entry.wrapping_add(8));
        if u32::from(e.mem.u8(form.wrapping_add(4))) == 0x28 {
            let form = e.mem.u32(entry.wrapping_add(8));
            if typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(form))
            ) {
                counted = true;
            }
        }
    }
    if e.mem.u8(this.addr().wrapping_add(B_SELECTING_HOTKEY)) == 0 || inventory == 0 || entry == 0 {
        return;
    }
    for form_type in [0x18u32, 0x28] {
        if typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(player))
        ) != -1
        {
            let form = e.mem.u32(entry.wrapping_add(8));
            if u32::from(e.mem.u8(form.wrapping_add(4))) == form_type {
                return;
            }
        }
    }
    let form = e.mem.u32(entry.wrapping_add(8));
    let default_object = typed_call!(
        crate::forms::FAMILY,
        0x0058_db10,
        crate::forms::bgs_default_object_manager::get_default_object(e, 0u32)
    );
    if form == default_object {
        let slots = player.wrapping_add(0xa4);
        let first = e.vcall(slots, 8, &args![0x10u32]).u32();
        let second = e.vcall(slots, 0x1c, &args![0x10u32]).u32();
        if first == second {
            let seconds = through_x87(e.global(MESSAGE_SECONDS));
            let text = typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(MESSAGE_SETTING)
                )
            );
            e.call(SHOW_MESSAGE, &args![text, 0u32, 0u32, 0u32, seconds, 0u32]);
            return;
        }
    }
    let worn = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_ddd0,
        crate::forms::record_streams::item_change_get_worn(
            e,
            crate::word_as(entry),
            crate::word_as(0u32)
        )
    );
    let count = if counted {
        e.mem.u32(entry.wrapping_add(4))
    } else {
        1
    };
    let object = e.mem.u32(entry.wrapping_add(8));
    let queue = if worn {
        QUEUE_UNEQUIP_OBJECT
    } else {
        QUEUE_EQUIP_OBJECT
    };
    e.call(
        queue,
        &args![player, object, count, extra, 0u32, 0u32, 1u32],
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0030,
        crate::ai::operations::player_character_update_player_3d(e, crate::word_as(player))
    );
    let acquire = e.mem.u32(player.wrapping_add(0x68));
    e.vcall(acquire, 0x580, &args![1u32, 0u32, 0u32]);
    let player: u32 = e.global(PLAYER);
    e.vcall(player, 0x3c4, &args![]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_59e0,
        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
            e,
            crate::word_as(entry),
            1u32
        )
    );
}

// Typed from 00702140
/// `HotKeysWheel::IsDPadPressed` (Xbox PDB): with the gamepad in use (`00709d40`), whether any of
/// the buttons 2, 1, 4 and 3 answers other than -1 (tested in that order, stopping at the first).
/// Static: no word and ECX not read.
pub fn hotkeys_wheel_is_d_pad_pressed(e: &mut Engine) -> bool {
    if !typed_call!(super::FAMILY, 0x0070_9d40, interface_cpp_p3::fn_00709d40(e)) {
        return false;
    }
    [2u32, 1, 4, 3]
        .into_iter()
        .any(|button| check_menu_button(e, button) != -1)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_1610, hotkeys_wheel_initialize(Ptr, Ptr)),
        entry!(0x0070_1740, hotkeys_wheel_get_visible(Ptr) -> bool),
        entry!(0x0070_1760, hotkeys_wheel_set_visible(Ptr, bool)),
        entry!(0x0070_17b0, hotkeys_wheel_update_hotkey_list(Ptr)),
        entry!(0x0070_19e0, fn_007019e0(Ptr, u32)),
        entry!(0x0070_1bd0, hotkeys_wheel_move_highlight(Ptr, i32) -> i32),
        entry!(0x0070_1e00, hotkeys_wheel_highlight_hotkey(Ptr, i32)),
        entry!(0x0070_1e80, fn_00701e80(Ptr)),
        entry!(0x0070_2140, hotkeys_wheel_is_d_pad_pressed() -> bool),
    ]
}
