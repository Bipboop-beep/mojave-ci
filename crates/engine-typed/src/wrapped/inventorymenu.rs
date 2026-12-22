use super::inventorychanges::list_item;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `InventoryMenu` (Xbox PDB), 0x124 bytes; the PC code uses the PDB's
    /// offsets.
    pub struct InventoryMenu: 0x124 {
        /// `iCurrTab` (Xbox PDB).
        0x84 iCurrTab: i32,
    }
}

/// `InventoryMenu::pMe` (Xbox PDB static): the menu singleton.
const INVENTORY_MENU: u32 = 0x011d_9ea4;
/// `InventoryMenu::pCurrItem` (Xbox PDB static): the selected item.
const CURRENT_ITEM: u32 = 0x011d_9ea8;
/// The trait id of `_KeyringOpen`.
const KEYRING_OPEN_TRAIT: u32 = 0x011d_9eb8;
/// The trait id of `_EquippableItem`.
const EQUIPPABLE_ITEM_TRAIT: u32 = 0x011d_9ebc;
/// The player (`PlayerCharacter *` global).
const PLAYER: u32 = 0x011d_ea3c;
/// The message box shower (cdecl, six words).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// The two strings and the float the message boxes are shown with.
const MESSAGE_TEXT_ONE: u32 = 0x0102_08a0;
const MESSAGE_TEXT_TWO: u32 = 0x0107_3a94;
const MESSAGE_TIME: u32 = 0x0101_62c0;
/// The two message settings.
const BROKEN_ITEM_SETTING: u32 = 0x011d_3810;
const NO_HOTKEY_SETTING: u32 = 0x011d_1e18;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// Tile traits.
const TRAIT_VISIBLE: i32 = 0xfa3;
const INVENTORY_LIST: u32 = 0xb8;
const HOT_KEY_WHEEL: u32 = 0xe8;
const ITEM_UPDATE_LIST: u32 = 0x11c;

fn me(e: &Engine) -> u32 {
    e.global::<u32>(INVENTORY_MENU)
}

fn current_item(e: &Engine) -> u32 {
    e.global::<u32>(CURRENT_ITEM)
}

fn tile_at(e: &Engine, menu: u32, offset: u32) -> u32 {
    e.mem.u32(menu.wrapping_add(offset))
}

fn set_trait_from_int(e: &mut Engine, tile: u32, trait_id: i32, value: i32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

/// The type byte of the selected item's object.
fn current_item_type(e: &mut Engine) -> u8 {
    let item = current_item(e);
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
    .into_ret()
    .u8()
}
/// The position the dropped item starts from (three floats).
const DROP_POSITION: u32 = 0x011f_426c;
/// `Actor::QueueEquipObject` and `Actor::QueueUnEquipObject` (Xbox PDB).
const QUEUE_EQUIP: u32 = 0x0088_c650;
const QUEUE_UNEQUIP: u32 = 0x0088_c790;
/// The setting of the message `SelectCurrentItem` shows.
const CANNOT_USE_SETTING: u32 = 0x011d_2af0;
/// The form id of the item the select refuses, as it does the default object 0.
const BLOCKED_ITEM_FORM_ID: u32 = 0x000c_cef2;
const GET_FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
/// The editor id of the form list the last tab filters with.
const FILTER_LIST_EDITOR_ID: u32 = 0x0107_22f4;

/// The first extra data list of an item (`*006815c0(item's list)`), or 0.
fn first_extra_list(e: &mut Engine, item: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
        return 0;
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    e.mem.u32(node)
}

// Typed from 00780c50
/// `InventoryMenu::DropCurrentItem`: drops `count` of the selected item in front of the player.
pub fn inventory_menu_drop_current_item(e: &mut Engine, count: i32) {
    e.with_stack(0xc, |e, position| {
        for i in 0..3 {
            let word = e.mem.u32(DROP_POSITION + 4 * i);
            e.mem.set_u32(position.addr() + 4 * i, word);
        }
        let object = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, current_item(e))
        );
        let mut extra = first_extra_list(e, current_item(e));
        if count == 0 {
            return;
        }
        if extra != 0
            && i32::from(
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .into_ret()
                .u16() as i16,
            ) < count
        {
            extra = 0;
        }
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_14b0,
            crate::ai::player_character_p3::fn_009614b0(
                e,
                crate::word_as(player),
                crate::word_as(object),
                crate::word_as(position),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, 0x3cc, &args![object, extra, count, position, 0u32]);
        if me(e) == 0 {
            return;
        }
        if current_item(e) != 0 {
            let object = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, current_item(e))
            );
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), object);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(me(e) + ITEM_UPDATE_LIST),
                        crate::word_as(slot)
                    )
                );
            });
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0078_2a90,
            crate::interface::inventory_dialog::inventory_menu_update_inventory_menu(e)
        );
    });
}

/// Shows the "cannot use" message of `SelectCurrentItem`.
fn show_cannot_use(e: &mut Engine) {
    let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_69f0,
        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
            e,
            crate::word_as(CANNOT_USE_SETTING)
        )
    )
    .into_ret()
    .u32();
    e.call(SHOW_MESSAGE, &args![text, 0u32, 0u32, 0u32, time, 0u32]);
}

/// A player's actor value through `this + 0xa4`'s vtable slot (`+0x8`
/// current, `+0x1c` base).
fn player_value(e: &mut Engine, slot: u32, id: u32) -> i32 {
    let player = e.global::<u32>(PLAYER);
    e.vcall(player.wrapping_add(0xa4), slot, &args![id]).i32()
}

// Typed from 00780d60
/// `InventoryMenu::SelectCurrentItem`: equips the selected item, takes it off, or says why it can't be used.
pub fn inventory_menu_select_current_item(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let base = this.addr();
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    let extra = first_extra_list(e, current_item(e));
    let keyring = e.global::<u32>(EQUIPPABLE_ITEM_TRAIT);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(keyring))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(base + INVENTORY_LIST),
                crate::word_as(0x0078_32a0u32),
                crate::word_as(0u32),
                crate::word_as(0x7fff_ffffu32)
            )
        );
    }
    let updated = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), updated);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(base + ITEM_UPDATE_LIST),
                crate::word_as(slot)
            )
        );
    });
    let current = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    let special = current
        == typed_call!(
            crate::forms::FAMILY,
            0x0058_db10,
            crate::forms::bgs_default_object_manager::get_default_object(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32()
        || {
            let current = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, current_item(e))
            );
            current
                == typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(BLOCKED_ITEM_FORM_ID))
                )
                .into_ret()
                .u32()
        };
    if special && player_value(e, 8, 0x10) == player_value(e, 0x1c, 0x10) {
        show_cannot_use(e);
    } else {
        let current = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, current_item(e))
        );
        if current == typed_call!(crate::forms::FAMILY, 0x0058_db10, crate::forms::bgs_default_object_manager::get_default_object(e, crate::word_as(0x15u32))).into_ret().u32()
            && !typed_call!(crate::interface::FAMILY, 0x0078_0f70, crate::interface::control::inventorymenu_read_global_first(e); inline).into_ret().bool()
        {
            show_cannot_use(e);
        } else {
            let worn = typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(current_item(e)), crate::word_as(0u32))).into_ret().bool();
            let count = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, current_item(e))
            );
            let player = e.global::<u32>(PLAYER);
            let queue = if worn { QUEUE_UNEQUIP } else { QUEUE_EQUIP };
            e.call(
                queue,
                &args![player, object, count, extra, 0u32, 0u32, 1u32],
            );
        }
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0078_2a90,
        crate::interface::inventory_dialog::inventory_menu_update_inventory_menu(e)
    );
}

// Typed from 00782620
/// `InventoryMenu::FilterFunc`: whether the current tab hides this item.
pub fn inventory_menu_filter_func(e: &mut Engine, item: u32) -> bool {
    if me(e) == 0 {
        return true;
    }
    let object = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    let tab = e.mem.u32(me(e) + 0x84).wrapping_add(0x18);
    if object == 0 {
        return tab != 0x1b;
    }
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    let biped = typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(object))
    )
    .addr();
    if biped != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        )
        .into_ret()
        .bool()
    {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_1f10,
        crate::forms::methods::tes_container_is_gold(e, crate::word_as(object))
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    if e.vcall(object, 0x94, &args![]).bool() {
        let player = e.global::<u32>(PLAYER);
        if !typed_call!(
            crate::forms::FAMILY,
            0x004b_e580,
            crate::forms::fields::inventorychanges_read_u8_at_240(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            return true;
        }
    }
    if kind == 0x2e {
        return true;
    }
    match tab.wrapping_sub(0x18) {
        0 => kind != 0x28,
        1 => !(kind == 0x18 || kind == 0x1a),
        2 => !(kind == 0x1d || kind == 0x2f || kind == 0x19),
        3 => [0x28, 0x18, 0x1a, 0x1d, 0x2f, 0x29, 0x19].contains(&kind),
        4 => {
            if kind != 0x29 {
                return true;
            }
            let list = e
                .call(GET_FORM_BY_EDITOR_ID, &args![FILTER_LIST_EDITOR_ID])
                .u32();
            list != 0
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
        }
        _ => true,
    }
}

/// The tab trait `011d9eac` and the burst of the tab switch:
/// `FORenderedMenu::TriggerBurst` (Xbox PDB) with two settings and a float.
const TAB_TRAIT: u32 = 0x011d_9eac;
const BURST_SETTING_ONE: u32 = 0x011d_b458;
const BURST_SETTING_TWO: u32 = 0x011d_b37c;
const BURST_FLOAT: u32 = 0x0101_6248;
const HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const EXTRA_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const QUANTITY_SETTING: u32 = 0x011d_2418;

/// A message box with a setting's text (`007052f0`): the three words after
/// the text, the time float `010162c0` and 0.
fn message_box(e: &mut Engine, setting: u32, words: [u32; 3]) {
    let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.call(
        SHOW_MESSAGE,
        &args![text, words[0], words[1], words[2], time, 0u32],
    );
}

/// The player's update after an equip or a drop: `UpdatePlayer3d`, the
/// process's vtable `+0x580(1, 0, 0)` and the player's `+0x3c4`.
fn refresh_player(e: &mut Engine) {
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0030,
        crate::ai::operations::player_character_update_player_3d(e, crate::word_as(player))
    );
    let player = e.global::<u32>(PLAYER);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    e.vcall(process, 0x580, &args![1u32, 0u32, 0u32]);
    let player = e.global::<u32>(PLAYER);
    e.vcall(player, 0x3c4, &args![]);
}

/// The keyring trait of the menu tile.
fn keyring_open(e: &mut Engine, this: Ptr<InventoryMenu>) -> bool {
    let keyring = e.global::<u32>(KEYRING_OPEN_TRAIT);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(keyring))
    )
    .into_ret()
    .bool()
}

/// Sets the keyring trait of the menu tile.
fn set_keyring(e: &mut Engine, this: Ptr<InventoryMenu>, value: u32) {
    let keyring = e.global::<u32>(KEYRING_OPEN_TRAIT);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(keyring),
            crate::word_as(value)
        )
    );
}

/// Filters the list with `filter` and sorts it (`00780c00`, -1).
fn filter_and_sort(e: &mut Engine, list: u32, filter: u32) {
    typed_call!(
        crate::interface::FAMILY,
        0x0073_0bb0,
        crate::interface::barter_menu::list_box_item_change_filter(
            e,
            crate::word_as(list),
            crate::word_as(filter)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            crate::word_as(0x0078_0c00u32),
            crate::word_as(-1i32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
}

/// Marks the selected item's object for update and updates the menu.
fn update_current_object(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), object);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(this.addr() + ITEM_UPDATE_LIST),
                crate::word_as(slot)
            )
        );
    });
    typed_call!(
        crate::interface::FAMILY,
        0x0078_2a90,
        crate::interface::inventory_dialog::inventory_menu_update_inventory_menu(e)
    );
}

// Typed from 00780140
/// `InventoryMenu::DoClick`: what each button, tab and list entry does.
pub fn inventory_menu_do_click(e: &mut Engine, this: Ptr<InventoryMenu>, id: i32, tile: u32) {
    let base = this.addr();
    // The clicked tile is looked up as the code does; no case reads it.
    let _clicked = if tile == 0 && (0..0x17).contains(&id) {
        tile_at(e, base, 0x28 + 4 * id as u32)
    } else {
        tile
    };
    match id {
        0x18..=0x1c => click_tab(e, this, id),
        8 => {
            if current_item(e) != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_7280,
                    crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                        e,
                        crate::word_as(0x24u32)
                    )
                );
                typed_call!(crate::interface::FAMILY, 0x0077_ffd0, crate::interface::menu_navigation::inventory_menu_save_page_state(e); inline);
                typed_call!(
                    crate::interface::FAMILY,
                    0x007b_7020,
                    crate::interface::repair_menu::repair_menu_init_repair_menu(
                        e,
                        crate::word_as(current_item(e))
                    )
                );
            }
        }
        0x13 => {
            if current_item(e) != 0 && current_item_type(e) == 0x28 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_7280,
                    crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                        e,
                        crate::word_as(0x24u32)
                    )
                );
                typed_call!(crate::interface::FAMILY, 0x0077_ffd0, crate::interface::menu_navigation::inventory_menu_save_page_state(e); inline);
                if typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, current_item(e))
                ) != 0
                {
                    let list = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, current_item(e))
                    );
                    if list_item(e, list) == 0 {
                        let player = e.global::<u32>(PLAYER);
                        let changes = typed_call!(crate::forms::FAMILY, 0x004b_f220, crate::forms::component_queries::inventory_changes_get_inventory_changes(e, crate::word_as(player))).into_ret().u32();
                        let count = typed_call!(
                            leaf::FAMILY,
                            0x0072_6070,
                            leaf::word_at_4(e, current_item(e))
                        );
                        let object = typed_call!(
                            leaf::FAMILY,
                            0x0044_ddc0,
                            leaf::word_at_8(e, current_item(e))
                        );
                        let player = e.global::<u32>(PLAYER);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004c_1520,
                            crate::forms::actor_inventory::add_counted_item(
                                e,
                                crate::word_as(changes),
                                crate::word_as(object),
                                crate::word_as(count),
                                crate::word_as(player),
                                crate::word_as(0u32),
                                crate::word_as(current_item(e))
                            )
                        );
                    }
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0078_4710,
                    crate::interface::item_mod_menu::item_mod_menu_init_item_mod_menu(
                        e,
                        crate::word_as(current_item(e)),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        0x1d => click_use(e, this),
        0x1e => {
            if !typed_call!(
                crate::interface::FAMILY,
                0x0070_1740,
                crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                    e,
                    crate::word_as(base + HOT_KEY_WHEEL)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(crate::interface::FAMILY, 0x0077_ffd0, crate::interface::menu_navigation::inventory_menu_save_page_state(e); inline);
                set_keyring(e, this, 1);
                filter_and_sort(e, base + INVENTORY_LIST, 0x0078_2810);
                typed_call!(crate::interface::FAMILY, 0x0078_1b10, crate::interface::framed::inventory_menu_clear_current_item(e, crate::word_as(this)); inline);
                typed_call!(crate::interface::FAMILY, 0x0078_00c0, crate::interface::menu_navigation::inventory_menu_load_page_state(e); inline);
            } else {
                message_box(
                    e,
                    NO_HOTKEY_SETTING,
                    [0, MESSAGE_TEXT_ONE, MESSAGE_TEXT_TWO],
                );
            }
        }
        0xa => {
            typed_call!(crate::interface::FAMILY, 0x0077_ffd0, crate::interface::menu_navigation::inventory_menu_save_page_state(e); inline);
            set_keyring(e, this, 0);
            filter_and_sort(e, base + INVENTORY_LIST, 0x0078_2620);
            typed_call!(crate::interface::FAMILY, 0x0078_00c0, crate::interface::menu_navigation::inventory_menu_load_page_state(e); inline);
        }
        7 => click_drop(e, this),
        _ => {}
    }
}

/// The tab buttons of [`inventory_menu_do_click`].
fn click_tab(e: &mut Engine, this: Ptr<InventoryMenu>, id: i32) {
    let base = this.addr();
    if e.get(this, InventoryMenu::iCurrTab) != id - 0x18 {
        if keyring_open(e, this) {
            set_keyring(e, this, 0);
        }
        typed_call!(crate::interface::FAMILY, 0x0078_1b10, crate::interface::framed::inventory_menu_clear_current_item(e, crate::word_as(this)); inline);
        typed_call!(crate::interface::FAMILY, 0x0077_ffd0, crate::interface::menu_navigation::inventory_menu_save_page_state(e); inline);
        e.set(this, InventoryMenu::iCurrTab, id - 0x18);
        let tab = e.get(this, InventoryMenu::iCurrTab);
        let tab_trait = e.global::<u32>(TAB_TRAIT);
        let tile = tile_at(e, base, 0x5c);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(tab_trait),
                crate::word_as(tab)
            )
        );
        let constant = x87_quiet_bits(e.global::<u32>(BURST_FLOAT));
        let second = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(BURST_SETTING_TWO))
        )
        .into_ret()
        .u32();
        let second = x87_quiet_bits(e.mem.u32(second));
        let first = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(BURST_SETTING_ONE))
        )
        .into_ret()
        .u32();
        let first = x87_quiet_bits(e.mem.u32(first));
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let pipboy = typed_call!(
            crate::interface::FAMILY,
            0x0070_4370,
            crate::interface::interface_ranges::fn_00704370(e, crate::word_as(manager))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x007f_b150,
            crate::interface::streams::fo_rendered_menu_trigger_burst(
                e,
                crate::word_as(pipboy),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(constant)
            )
        );
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0078_0be0,
            crate::interface::fields::inventorymenu_write_u8_at_13(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(crate::crt::low_byte(crate::crt::unsigned(id)))
            )
        );
        filter_and_sort(e, base + INVENTORY_LIST, 0x0078_2620);
        typed_call!(crate::interface::FAMILY, 0x0078_00c0, crate::interface::menu_navigation::inventory_menu_load_page_state(e); inline);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_2470,
            crate::interface::operations::inventorymenu_invoke_interface_singleton(
                e,
                crate::word_as(1u8)
            )
        );
    }
    if id == 0x18 {
        let tile = tile_at(e, base, 0x74);
        set_trait_from_int(e, tile, TRAIT_VISIBLE, 1);
    } else if id == 0x1c {
        let class = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_ff80,
            crate::interface::fields::inventorymenu_return_constant(e)
        );
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0071_8630,
            crate::interface::menu_navigation::tutorial_manager_show_message(
                e,
                crate::word_as(manager.wrapping_add(0x4d4)),
                crate::word_as(0x24u32),
                crate::word_as(class),
                crate::word_as(0x1f4u32)
            )
        );
        let list = me(e) + INVENTORY_LIST;
        typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(list),
                crate::word_as(0x0078_2850u32),
                crate::word_as(0u32),
                crate::word_as(0x7fff_ffffu32)
            )
        );
    } else {
        if id == 0x19 {
            let class = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0077_ff80,
                crate::interface::fields::inventorymenu_return_constant(e)
            );
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0071_8630,
                crate::interface::menu_navigation::tutorial_manager_show_message(
                    e,
                    crate::word_as(manager.wrapping_add(0x4d4)),
                    crate::word_as(0x23u32),
                    crate::word_as(class),
                    crate::word_as(0x200u32)
                )
            );
        }
        for offset in [0x74u32, 0x78, 0x80] {
            let tile = tile_at(e, base, offset);
            set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
        }
    }
}

/// The use button (`0x1d`) of [`inventory_menu_do_click`].
fn click_use(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let base = this.addr();
    let usable = current_item(e) != 0 && !keyring_open(e, this) && current_item_type(e) != 0x29;
    if usable {
        let mut selected = false;
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                e,
                crate::word_as(base + HOT_KEY_WHEEL)
            )
        )
        .into_ret()
        .bool()
        {
            if !typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            )
            .into_ret()
            .bool()
            {
                let broken = current_item(e) != 0 && {
                    let health = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_cdb0,
                        crate::forms::component_queries::item_change_get_item_health(
                            e,
                            crate::word_as(current_item(e)),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .f64();
                    health == e.global::<f64>(ZERO_DOUBLE)
                };
                if broken {
                    message_box(e, BROKEN_ITEM_SETTING, [2, 0, MESSAGE_TEXT_TWO]);
                } else {
                    let keyring = e.global::<u32>(EQUIPPABLE_ITEM_TRAIT);
                    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
                    let refused = !typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1230,
                        crate::dispatch::tile::is_true(
                            e,
                            crate::word_as(tile),
                            crate::word_as(keyring)
                        )
                    )
                    .into_ret()
                    .bool()
                        || current_item_type(e) == 0x19;
                    if refused {
                        message_box(e, NO_HOTKEY_SETTING, [2, 0, MESSAGE_TEXT_TWO]);
                    } else {
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0070_19e0,
                            crate::interface::hotkeys_wheel::fn_007019e0(
                                e,
                                crate::word_as(base + HOT_KEY_WHEEL),
                                crate::word_as(current_item(e))
                            )
                        );
                        update_current_object(e, this);
                    }
                }
            }
        } else {
            e.call(0x0078_0d60, &args![this]);
            selected = true;
        }
        if selected {
            refresh_player(e);
        }
        return;
    }
    if current_item_type(e) != 0x29 {
        return;
    }
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    if object == 0 {
        return;
    }
    let keyring = e.global::<u32>(EQUIPPABLE_ITEM_TRAIT);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(keyring))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
    )
    .into_ret()
    .u32();
    let item = if block != 0 {
        let count = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, current_item(e))
        );
        let object = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, current_item(e))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c550,
            crate::forms::component_queries::item_change_item_change(
                e,
                crate::word_as(block),
                crate::word_as(object),
                crate::word_as(count)
            )
        )
        .addr()
    } else {
        0
    };
    let player = e.global::<u32>(PLAYER);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    let player = e.global::<u32>(PLAYER);
    let npc = typed_call!(
        crate::forms::FAMILY,
        0x0060_44c0,
        crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(player))
    )
    .addr();
    let player = e.global::<u32>(PLAYER);
    let weapon = typed_call!(
        crate::ai::FAMILY,
        0x008a_1710,
        crate::ai::actor_update::current_weapon(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    e.vcall(process, 0x168, &args![item]);
    let link = e.vcall(process, 0x14c, &args![]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(link),
            crate::word_as(0u32)
        )
    );
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ded0,
        crate::ai::actor_melee::play_pickup_sound(
            e,
            crate::word_as(player),
            crate::word_as(object),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    let flag = if npc != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0049_38c0,
            crate::forms::fields::run_read_u8_at_384(e, crate::word_as(npc))
        )
        .into_ret()
        .bool()
    {
        0u32
    } else {
        2
    };
    let held = e.vcall(process, 0x148, &args![]).u32();
    let active = e.call(HAS_MOD_EFFECT_ACTIVE, &args![held, 2u32]).bool();
    let player = e.global::<u32>(PLAYER);
    e.vcall(player, 0x3ec, &args![weapon, flag, u32::from(active), 0u32]);
    update_current_object(e, this);
}

/// The drop button (7) of [`inventory_menu_do_click`].
fn click_drop(e: &mut Engine, this: Ptr<InventoryMenu>) {
    if current_item(e) == 0 {
        return;
    }
    e.with_stack(0xc, |e, position| {
        for i in 0..3 {
            let word = e.mem.u32(DROP_POSITION + 4 * i);
            e.mem.set_u32(position.addr() + 4 * i, word);
        }
        let object = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, current_item(e))
        );
        let extra = first_extra_list(e, current_item(e));
        if keyring_open(e, this) {
            e.with_stack(0xc, |e, handle| {
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                )
                .into_ret()
                .u32();
                let sound = typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7550,
                    crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                        e,
                        crate::word_as(audio),
                        crate::word_as(handle),
                        crate::word_as(MESSAGE_TEXT_TWO),
                        crate::word_as(0x121u32)
                    )
                )
                .addr();
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
            return;
        }
        if e.vcall(object, 0x94, &args![]).bool() {
            message_box(e, 0x011d_47a4, [2, 0, 0]);
            return;
        }
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(player))
        )
        .into_ret()
        .i32()
            != -1
            && typed_call!(
                crate::forms::FAMILY,
                0x004b_ddd0,
                crate::forms::record_streams::item_change_get_worn(
                    e,
                    crate::word_as(current_item(e)),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
        {
            message_box(e, 0x011d_22c8, [2, 0, 0]);
            return;
        }
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x0093_37b0,
            crate::ai::mobile_object::controller_state_is_2(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
        {
            message_box(e, 0x011d_43e4, [2, 0, 0]);
            return;
        }
        if extra != 0
            && e.call(EXTRA_CAN_NOT_WEAR, &args![extra]).bool()
            && typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8ab0,
                crate::extra_data::access::worn(e, crate::word_as(extra), crate::word_as(0u32))
            )
            .into_ret()
            .bool()
        {
            message_box(e, 0x011d_31f8, [2, 0, 0]);
            return;
        }
        let player = e.global::<u32>(PLAYER);
        if !typed_call!(
            crate::ai::FAMILY,
            0x0096_14b0,
            crate::ai::player_character_p3::fn_009614b0(
                e,
                crate::word_as(player),
                crate::word_as(object),
                crate::word_as(position),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            message_box(e, 0x011d_3d30, [2, 0, 0]);
            return;
        }
        let count = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, current_item(e))
        )
        .into_ret()
        .i32();
        // `0x780B09` (JIP LN NVSE's `QttSelectInventoryHook`, O9, with `bQttSelectShortKeys`):
        // Ctrl drops one, Shift the whole stack, without the quantity menu (the answer is the
        // count). One load while off.
        if let Some(chosen) = jip_quantity_keys(e, 0x0078_0b09, count) {
            e.call(0x0078_0c50, &args![chosen]);
        } else {
            let limit = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(QUANTITY_SETTING))
            )
            .into_ret()
            .u32();
            if count > e.mem.i32(limit) {
                let count = typed_call!(
                    leaf::FAMILY,
                    0x0072_6070,
                    leaf::word_at_4(e, current_item(e))
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_ba00,
                    crate::interface::quantity_menu::quantity_menu_create(
                        e,
                        crate::word_as(count),
                        crate::word_as(0x0078_0c50u32),
                        crate::word_as(0x7fff_ffffu32)
                    )
                );
            } else {
                e.call(0x0078_0c50, &args![1]);
            }
        }
        refresh_player(e);
    });
}

/// JIP LN NVSE's quantity short keys (O9, `bQttSelectShortKeys`, step 3.9 GB-4) at `site` with the
/// stack's count: the count to take without the quantity menu, `None` for the exe's test (and
/// with the switch's bit clear, the only load).
fn jip_quantity_keys(e: &mut Engine, site: u32, count: i32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::QTT_SELECT_SHORT_KEYS == 0 {
        return None;
    }
    e.site(site, &[count as u32])
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0078_0140,
            inventory_menu_do_click(Ptr<InventoryMenu>, i32, u32)
        ),
        entry!(0x0078_0c50, inventory_menu_drop_current_item(i32)),
        entry!(
            0x0078_0d60,
            inventory_menu_select_current_item(Ptr<InventoryMenu>)
        ),
        entry!(0x0078_2620, inventory_menu_filter_func(u32) -> bool),
    ]
}
