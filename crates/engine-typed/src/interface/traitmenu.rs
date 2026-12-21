use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TraitMenu`'s class id (`GetClass`, `007e6dc0`).
const TRAIT_MENU_CLASS: u32 = 0x43c;
/// `TraitMenu::pMe` (Xbox PDB static): the open menu.
const TRAIT_MENU_ME: u32 = 0x011d_af74;
/// The player (`PlayerCharacter *`).
const PLAYER: u32 = 0x011d_ea3c;
/// User trait ids (`iUT_*` statics of the class; which is which is not confirmed).
const USER_TRAIT_011DAF5C: u32 = 0x011d_af5c;
const USER_TRAIT_011DAF64: u32 = 0x011d_af64;
const USER_TRAIT_011DAF68: u32 = 0x011d_af68;
const USER_TRAIT_011DAF70: u32 = 0x011d_af70;
const USER_TRAIT_011DAF78: u32 = 0x011d_af78;

/// The player's vtable slot that answers a perk's rank (`(perk, 0)`, a byte).
const PLAYER_SLOT_PERK_RANK: u32 = 0x4a0;
/// `pTiles` (Xbox PDB): nine tiles.
const TILES: u32 = 0x28;
/// `iCurrPoints` (Xbox PDB).
const CURR_POINTS: u32 = 0x4c;
/// `iMaxPoints` (Xbox PDB).
const MAX_POINTS: u32 = 0x50;
/// `lbPerksList` (Xbox PDB): `ListBox<BGSPerk *>`.
const PERKS_LIST: u32 = 0x54;
/// `AvailablePerks` (Xbox PDB): `BSSimpleList<BGSPerk *>` (item at +0, next at +4).
const AVAILABLE_PERKS: u32 = 0x84;
/// thiscall on a game setting: its string value.
const SETTING_STRING: u32 = 0x0040_3df0;
/// cdecl (buffer, size, format, ...): formatted print into the buffer.
const PRINT_FORMATTED: u32 = 0x0040_6d00;
/// cdecl (buffer, size, text): string copy into the buffer.
const COPY_STRING: u32 = 0x0040_6d30;
/// thiscall on a setting object: the address of its value.
const SETTING_VALUE: u32 = 0x0040_8d60;
/// cdecl (left, right): string compare.
const COMPARE_STRINGS: u32 = 0x0040_8b20;
/// thiscall (no words): the text of a string member (`MapMarkerData::GetLocationName` in the engine map; folded code).
const STRING_C_STR: u32 = 0x0040_8da0;
/// `EffectItemData` (0x14 bytes) constructor, thiscall.
const EFFECT_ITEM_DATA_CONSTRUCT: u32 = 0x0040_3ba0;
/// thiscall on an `EffectItem`: its effect code (-1 for none).
const EFFECT_ITEM_CODE: u32 = 0x0040_3ea0;
/// `EffectItem::GetMagnitude` (engine map), thiscall.
const EFFECT_ITEM_GET_MAGNITUDE: u32 = 0x0040_4390;
/// thiscall (setting object): a pointer to the trait-point count.
const TRAIT_POINTS_VALUE: u32 = 0x0043_d4d0;
/// The setting object `0043d4d0` reads.
const TRAIT_POINTS_OBJECT: u32 = 0x011d_2f94;
/// cdecl (text): the string's length.
const STRING_LENGTH: u32 = 0x0044_a670;
/// thiscall on the object at `011c3f2c`: its list at +0x178.
const LIST_AT_178: u32 = 0x0046_0fb0;
/// The global whose word `00460fb0` is called on.
const LIST_OWNER_011C3F2C: u32 = 0x011c_3f2c;
/// cdecl (), the object at `011d8a80`.
const INTERFACE_OBJECT: u32 = 0x004b_7210;
/// thiscall (no words): the tile reader at +0x9c of that object.
const TILE_READER: u32 = 0x0058_6150;
/// cdecl (text): prints a message.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// thiscall on a perk: its number of ranks (byte).
const PERK_NUM_RANKS: u32 = 0x005d_4ee0;
/// thiscall on a perk: a check of the list filter.
const PERK_CHECK_5EB5E0: u32 = 0x005e_b5e0;
/// thiscall on a perk: a check of the list filter.
const PERK_CHECK_7A9280: u32 = 0x007a_9280;
/// thiscall (perk, rank): the perk's entry for that rank.
const PERK_ENTRY_FOR_RANK: u32 = 0x005e_b900;
/// `BGSPerk::IsPerkAttainable` (engine map), thiscall (perk, player).
const PERK_IS_ATTAINABLE: u32 = 0x005e_ba00;
/// `BGSPerk::BuildDescriptionString` (engine map), thiscall (perk, buffer, size).
const PERK_BUILD_DESCRIPTION: u32 = 0x005e_bac0;
/// thiscall on a perk: its level (signed byte).
const PERK_LEVEL: u32 = 0x006a_abf0;
/// thiscall (tile, trait, value): sets an integer trait value.
const TILE_SET_VALUE: u32 = 0x0070_0320;
/// `Interface::PlayMenuSound` (engine map), cdecl (sound).
const PLAY_MENU_SOUND: u32 = 0x0070_6f30;
/// thiscall (list box, callback, 0, 0x7fffffff): runs the callback over the items.
const LIST_BOX_FOR_EACH: u32 = 0x0073_14c0;
/// `ListBox<unsigned int>::Initialize` (engine map, folded), thiscall (list box, tile, name).
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
/// thiscall (perk, player): whether the perk's requirements are met.
const PERK_REQUIREMENTS_MET: u32 = 0x0078_5150;
/// `ListBox<BGSPerk *>::AddItem` (engine map), thiscall (list box, perk, text, 0, 0): the item's tile.
const LIST_BOX_ADD_ITEM: u32 = 0x0078_6cf0;
/// thiscall (owner, code).
const EFFECT_CODE_CHECK: u32 = 0x0078_69e0;
/// `ListBox<BGSPerk *>::RestoreListState` (engine map), thiscall (list box, 1).
const LIST_BOX_RESTORE_STATE: u32 = 0x0078_7600;
/// thiscall (array, item): appends an `EffectItemData` copy.
const EFFECT_ARRAY_ADD: u32 = 0x0078_7950;
/// thiscall (list box, tile): the item (perk) of a tile.
const LIST_BOX_ITEM_OF_TILE: u32 = 0x007e_1110;
/// thiscall: the word at +0x14 of an effect item.
const EFFECT_ITEM_FIELD_14: u32 = 0x0082_5c00;
/// thiscall (array, flag): empties the effect array.
const EFFECT_ARRAY_CLEAR: u32 = 0x0084_54f0;
/// `TraitMenu::PerkEffectList` (Xbox PDB static, `BSSimpleArray<EffectItemData,1024>`).
const PERK_EFFECT_LIST: u32 = 0x011d_aff0;
/// thiscall on the player: its level (16 bits).
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
/// thiscall (list, &item): adds the item to a `BSSimpleList`.
const SIMPLE_LIST_ADD: u32 = 0x0090_5820;
/// thiscall (tile, trait): the trait's float value in ST0.
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
/// `Tile::GetString` (engine map), thiscall (tile, trait).
const TILE_GET_STRING: u32 = 0x00a0_11f0;
/// `Tile::IsTrue` (engine map), thiscall (tile, trait).
const TILE_IS_TRUE: u32 = 0x00a0_1230;
/// `Tile::Poke` (engine map), thiscall (tile, trait, float).
const TILE_POKE: u32 = 0x00a0_1290;
/// thiscall (tile, trait, float, flag): sets a float trait value.
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
/// thiscall (tile, trait, text, flag): sets a string trait value.
const TILE_SET_STRING: u32 = 0x00a0_1350;
/// `Tile::GetMaximumDepth` (engine map), cdecl: a float in ST0.
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
/// `Tile::TextToTrait` (engine map), cdecl (name).
const TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
/// `Tile::ReadFile` (engine map), thiscall (reader, path): the root tile.
const TILE_READ_FILE: u32 = 0x00a0_1b00;
/// `Tile::GetMenu` (engine map), thiscall.
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `Tile::GetMenuByClass` (engine map), cdecl (class).
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// `Menu::SetMenuTile` (engine map), thiscall (menu, tile, 0).
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;

// Data.
/// `"Data\Menus\trait_menu.xml"`.
const MENU_FILE: u32 = 0x0107_7a5c;
/// `"MENUS: Trait Menu Creation Failed... Are your menu and art resources up to date?"`.
const CREATION_FAILED_MESSAGE: u32 = 0x0107_7a08;
/// The two `double`s the root's trait 0xfa7 is compared with (6006.0 and 102.0 in the C).
const ROOT_VALUE_A: u32 = 0x0107_04f0;
const ROOT_VALUE_B: u32 = 0x0107_04e8;
/// The settings whose strings format the points line (one point / several).
const POINTS_FORMAT_ONE: u32 = 0x011d_351c;
const POINTS_FORMAT_MANY: u32 = 0x011d_2310;
/// The settings whose strings go into the tiles at +0x3c and +0x40.
const TEXT_FOR_TILE_3C: u32 = 0x011d_33d8;
const TEXT_FOR_TILE_40: u32 = 0x011d_35c4;
/// `"_Title"`.
const TITLE_TRAIT_NAME: u32 = 0x0106_ed20;
/// The setting `00408d60` reads in the list filter.
const FILTER_SETTING: u32 = 0x011d_a034;
/// The list box name `0075a0d0` gets.
const LIST_BOX_NAME: u32 = 0x0107_3db8;
/// The setting used when a perk has no name.
const NO_NAME_TEXT: u32 = 0x011d_35b8;
/// The format for a perk with several ranks (read from the exe).
const RANKED_NAME_FORMAT: u32 = 0x0106_eb00;
/// Trait names `DoEnter` sets and pokes.
const ENTER_TRAIT_A: u32 = 0x0107_02d8;
const ENTER_TRAIT_B: u32 = 0x0107_0250;

/// The callbacks the list box gets (functions of this unit, passed by address).
const CALLBACK_SET_VALUE: u32 = 0x007e_7670;
const CALLBACK_COMPARE: u32 = 0x007e_7740;

fn tile_at(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem.u32(this + TILES + 4 * index)
}

// Typed from 007e6990
/// `TraitMenu::Create` (Xbox PDB), `cdecl`: deletes an open trait menu
/// (vtable slot 0 with 1), reads `Data\Menus\trait_menu.xml` and makes the
/// menu `pMe`. When the new menu's class is the trait menu's, it takes the
/// tile, checks all nine tiles are attached (otherwise prints the creation
/// failure and answers 0), resizes the root when its trait 0xfa7 is one of
/// the two values at `010704f0`/`010704e8`, sets the points (0 of the
/// count at `011d2f94`) and the captions, fills `AvailablePerks` with the
/// perks of the list at +0x178 of the object at `011c3f2c` that pass the
/// filter, fills the list box, shows the counters, hooks the callbacks and
/// restores the list state; answers the root tile. Otherwise deletes a
/// menu that has a tile and answers 0.
pub fn trait_menu_create(e: &mut Engine) -> u32 {
    let existing = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(TRAIT_MENU_CLASS))
    )
    .into_ret()
    .u32();
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if existing != 0 {
        e.vcall(existing, 0, &args![1u32]);
    }
    let reader = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(interface))
    )
    .addr();
    let root = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(TRAIT_MENU_ME, menu);
    if menu != 0 {
        let class = e.vcall(menu, 0x34, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_6dc0,
                crate::interface::fields::traitmenu_return_constant(e)
            )
        {
            return create_contents(e, root);
        }
    }
    let menu: u32 = e.global(TRAIT_MENU_ME);
    if menu != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
        let menu: u32 = e.global(TRAIT_MENU_ME);
        if menu != 0 {
            e.vcall(menu, 0, &args![1u32]);
        }
    }
    0
}

/// The part of [`trait_menu_create`] once the menu is the trait menu.
fn create_contents(e: &mut Engine, root: u32) -> u32 {
    let menu: u32 = e.global(TRAIT_MENU_ME);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        )
    );
    let menu: u32 = e.global(TRAIT_MENU_ME);
    if !typed_call!(
        crate::interface::FAMILY,
        0x007e_6dd0,
        crate::interface::traitmenu::fn_007e6dd0(e, crate::word_as(Ptr::<()>::new(menu)))
    )
    .into_ret()
    .bool()
    {
        e.call(PRINT_MESSAGE, &args![CREATION_FAILED_MESSAGE]);
        return 0;
    }
    let first = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
    )
    .into_ret()
    .f64();
    let resize = first == e.global::<f64>(ROOT_VALUE_A) || {
        let second = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
        )
        .into_ret()
        .f64();
        second == e.global::<f64>(ROOT_VALUE_B)
    };
    if resize {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f64();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(root),
                crate::word_as(0xfadu32),
                crate::word_as(x87_store32(depth)),
                crate::word_as(1u32)
            )
        );
    }
    let points_at = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(TRAIT_POINTS_OBJECT))
    )
    .into_ret()
    .u32();
    let points = e.mem.u32(points_at);
    let menu: u32 = e.global(TRAIT_MENU_ME);
    e.mem.set_u32(menu + CURR_POINTS, 0);
    let menu: u32 = e.global(TRAIT_MENU_ME);
    e.mem.set_u32(menu + MAX_POINTS, points);
    e.with_stack(0x40, |e, buffer| {
        let format_setting = if points == 1 {
            POINTS_FORMAT_ONE
        } else {
            POINTS_FORMAT_MANY
        };
        let format = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(format_setting))
        )
        .into_ret()
        .u32();
        e.call(PRINT_FORMATTED, &args![buffer, 0x40u32, format, points]);
        let menu: u32 = e.global(TRAIT_MENU_ME);
        let tile = tile_at(e, menu, 0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(buffer),
                crate::word_as(1u32)
            )
        );
    });
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(TEXT_FOR_TILE_3C))
    )
    .into_ret()
    .u32();
    let menu: u32 = e.global(TRAIT_MENU_ME);
    let tile = tile_at(e, menu, 5);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(TEXT_FOR_TILE_40))
    )
    .into_ret()
    .u32();
    let trait_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(TITLE_TRAIT_NAME))
    )
    .into_ret()
    .u32();
    let menu: u32 = e.global(TRAIT_MENU_ME);
    let tile = tile_at(e, menu, 6);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );

    let owner: u32 = e.global(LIST_OWNER_011C3F2C);
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0046_0fb0,
        crate::forms::unplaced_members::member_178(e, crate::word_as(owner))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, perk_slot| {
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let perk = e.mem.u32(item);
            e.mem.set_u32(perk_slot.addr(), perk);
            if offer_perk(e, perk) {
                let menu: u32 = e.global(TRAIT_MENU_ME);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(menu + AVAILABLE_PERKS),
                        crate::word_as(perk_slot)
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });

    let menu: u32 = e.global(TRAIT_MENU_ME);
    typed_call!(
        crate::interface::FAMILY,
        0x007e_7030,
        crate::interface::traitmenu::fn_007e7030(e, crate::word_as(Ptr::<()>::new(menu)))
    );
    for (field, trait_global) in [
        (CURR_POINTS, USER_TRAIT_011DAF64),
        (MAX_POINTS, USER_TRAIT_011DAF68),
    ] {
        let menu: u32 = e.global(TRAIT_MENU_ME);
        let value = e.mem.u32(menu + field);
        let trait_id: u32 = e.global(trait_global);
        let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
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
    let menu: u32 = e.global(TRAIT_MENU_ME);
    e.inline_helper()
        .call(0x007e_71b0, &engine_core::args![Ptr::<()>::new(menu)]);
    let menu: u32 = e.global(TRAIT_MENU_ME);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(menu + PERKS_LIST),
            crate::word_as(CALLBACK_SET_VALUE),
            crate::word_as(0u32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
    let menu: u32 = e.global(TRAIT_MENU_ME);
    e.vcall(menu + PERKS_LIST, 0x20, &args![CALLBACK_COMPARE]);
    let menu: u32 = e.global(TRAIT_MENU_ME);
    typed_call!(
        crate::interface::FAMILY,
        0x0078_7600,
        crate::interface::menu_selection::list_box_bgs_perk_restore_list_state(
            e,
            crate::word_as(menu + PERKS_LIST),
            crate::word_as(1u32)
        )
    );
    root
}

/// The filter of [`trait_menu_create`]'s perk loop: the perk's level (a
/// signed byte) is above 0, the player's rank in it is below its number of
/// ranks, the three checks pass, and, when the setting at `011da034` is
/// on, its requirements are met and its level is at most the player's.
fn offer_perk(e: &mut Engine, perk: u32) -> bool {
    if typed_call!(
        crate::pathing::FAMILY,
        0x006a_abf0,
        crate::pathing::los::flag_byte(e, crate::word_as(perk))
    )
    .into_ret()
    .u8() as i8
        <= 0
    {
        return false;
    }
    let player: u32 = e.global(PLAYER);
    let rank = e
        .vcall(player, PLAYER_SLOT_PERK_RANK, &args![perk, 0u32])
        .u8();
    let ranks = typed_call!(
        crate::scripts::FAMILY,
        0x005d_4ee0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_3a(e, crate::word_as(perk))
    )
    .into_ret()
    .u8();
    if rank >= ranks {
        return false;
    }
    if !typed_call!(
        crate::interface::FAMILY,
        0x007a_9280,
        crate::interface::records::get_message_menu_entry_b_is_modal(e, crate::word_as(perk))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let player: u32 = e.global(PLAYER);
    if !typed_call!(
        crate::forms::FAMILY,
        0x005e_ba00,
        crate::forms::entry_conditions::bgs_perk_is_perk_attainable(
            e,
            crate::word_as(perk),
            crate::word_as(player)
        )
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_b5e0,
        crate::forms::perk::player_sex_matches(e, crate::word_as(perk))
    ))
    .bool()
    {
        return false;
    }
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(FILTER_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(setting) == 0 {
        return true;
    }
    let player: u32 = e.global(PLAYER);
    if !typed_call!(
        crate::interface::FAMILY,
        0x0078_5150,
        crate::interface::framed::levelupmenu_is_true_ov2(
            e,
            crate::word_as(perk),
            crate::word_as(player)
        )
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let level = i32::from(
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_abf0,
            crate::pathing::los::flag_byte(e, crate::word_as(perk))
        )
        .into_ret()
        .u8() as i8,
    );
    let player: u32 = e.global(PLAYER);
    let player_level = i32::from(
        typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
        )
        .into_ret()
        .u16(),
    );
    level <= player_level
}

// Typed from 007e6dd0
/// Whether all nine tiles of `pTiles` (+0x28) are attached (unnamed in the
/// engine map); stops at the first missing one.
pub fn fn_007e6dd0(e: &mut Engine, this: Ptr) -> bool {
    (0..9).all(|index| tile_at(e, this.addr(), index) != 0)
}

// Typed from 007e6ea0
/// `TraitMenu::DoEnter` (Xbox PDB): for id 10 (a list item), shows the
/// item's perk: its name (the string at +0x2c of the perk) in tile +0x30's
/// trait 0xfcc, its description (built into a 0x200-byte buffer) in tile
/// +0x34's trait 0xfc4, makes tile +0x30 visible (trait 0xfa3) when the
/// name is longer than one character, shows tile +0x34, hides tile +0x44,
/// plays menu sound 4 and resets two traits of tile +0x48 (set to 0.0,
/// poked with 1.0). Other ids do nothing.
pub fn trait_menu_do_enter(e: &mut Engine, this: Ptr, id: u32, tile: u32) {
    if id != 0xa {
        return;
    }
    let base = this.addr();
    let perk = typed_call!(
        crate::interface::FAMILY,
        0x007e_1110,
        crate::interface::stats_menu::fn_007e1110(
            e,
            crate::word_as(base + PERKS_LIST),
            crate::word_as(tile)
        )
    )
    .into_ret()
    .u32();
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(perk.wrapping_add(0x2c))
        )
    )
    .into_ret()
    .u32();
    let name_tile = tile_at(e, base, 2);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(name_tile),
            crate::word_as(0xfccu32),
            crate::word_as(name),
            crate::word_as(1u32)
        )
    );
    // JIP LN NVSE's G11 at `0x007E6F04` (group GA's row and handler, a fix row: the frame
    // `0x7E6EA6`, the size `0x7E6F04` and the two buffer addresses `0x7E6F09`, `0x7E6F2B`): the
    // seam answers the description buffer's size (0x400 with JIP; JIP's buffer address bytes
    // put it below its frame, here it is the frame's own block). One load while JIP's fixes are
    // not in.
    let size = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x007e_6f04, &[0x200]).unwrap_or(0x200)
    } else {
        0x200
    };
    e.with_stack(size, |e, buffer| {
        let perk = typed_call!(
            crate::interface::FAMILY,
            0x007e_1110,
            crate::interface::stats_menu::fn_007e1110(
                e,
                crate::word_as(base + PERKS_LIST),
                crate::word_as(tile)
            )
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_bac0,
            crate::forms::perk::build_description(
                e,
                crate::word_as(perk),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        let text_tile = tile_at(e, base, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(text_tile),
                crate::word_as(0xfc4u32),
                crate::word_as(buffer),
                crate::word_as(1u32)
            )
        );
    });
    let name_tile = tile_at(e, base, 2);
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(name_tile), crate::word_as(0xfccu32))
    )
    .addr();
    let length = typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    )
    .into_ret()
    .u32();
    let name_tile = tile_at(e, base, 2);
    let visible = u32::from(length > 1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(name_tile),
            crate::word_as(0xfa3u32),
            crate::word_as(visible)
        )
    );
    let text_tile = tile_at(e, base, 3);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(text_tile),
            crate::word_as(0xfa3u32),
            crate::word_as(1u32)
        )
    );
    let hidden_tile = tile_at(e, base, 7);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(hidden_tile),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    e.call(PLAY_MENU_SOUND, &args![4u32]);
    let target = tile_at(e, base, 8);
    let first = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(ENTER_TRAIT_A))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(target),
            crate::word_as(first),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0u32)
        )
    );
    let second = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(ENTER_TRAIT_B))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(target),
            crate::word_as(second),
            crate::word_as(1.0f32.to_bits())
        )
    );
}

// Typed from 007e7030
/// Fills the list box (unnamed in the engine map): initializes it on tile
/// +0x2c with the name at `01073db8`, then adds one item per perk of
/// `AvailablePerks`: its name (or the setting at `011d35b8` when empty),
/// with the player's next rank formatted in when the perk has more than one
/// rank and the player has a rank in it; sets trait 0xfaa of the item's
/// tile to 10 and the trait at `011daf78` to the next rank.
pub fn fn_007e7030(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let list_tile = tile_at(e, base, 1);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(base + PERKS_LIST),
            crate::word_as(list_tile),
            crate::word_as(LIST_BOX_NAME)
        )
    );
    let mut node = base + AVAILABLE_PERKS;
    e.with_stack(0x40, |e, buffer| {
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let perk = e.mem.u32(item);
            let player: u32 = e.global(PLAYER);
            let rank = u32::from(
                e.vcall(player, PLAYER_SLOT_PERK_RANK, &args![perk, 0u32])
                    .u8(),
            );
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let perk = e.mem.u32(item);
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(perk.wrapping_add(0x18))
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(0x40u32),
                    crate::word_as(name)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(buffer))
            )
            .into_ret()
            .u32()
                == 0
            {
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(NO_NAME_TEXT))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(0x40u32),
                        crate::word_as(text)
                    )
                );
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let perk = e.mem.u32(item);
            let ranks = typed_call!(
                crate::scripts::FAMILY,
                0x005d_4ee0,
                crate::scripts::fields::tesscriptfunctions_read_u8_at_3a(e, crate::word_as(perk))
            )
            .into_ret()
            .u8();
            if ranks > 1 && rank > 0 {
                e.call(
                    PRINT_FORMATTED,
                    &args![buffer, 0x40u32, RANKED_NAME_FORMAT, buffer, rank + 1],
                );
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let perk = e.mem.u32(item);
            let item_tile = typed_call!(
                crate::interface::FAMILY,
                0x0078_6cf0,
                crate::interface::menu_selection::list_box_bgs_perk_add_item(
                    e,
                    crate::word_as(base + PERKS_LIST),
                    crate::word_as(perk),
                    crate::word_as(buffer),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(item_tile),
                    crate::word_as(0xfaau32),
                    crate::word_as(0xau32)
                )
            );
            let trait_id: u32 = e.global(USER_TRAIT_011DAF78);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(item_tile),
                    crate::word_as(trait_id),
                    crate::word_as(rank + 1)
                )
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 007e7740
/// List box sort callback, `cdecl (left, right)` (unnamed in the engine
/// map); each item is a tile (+0) and a perk (+4). Answers 1 when the right
/// tile's trait at `011daf70` is above the left's, -1 when it is below,
/// then -1 or 1 by the perks' levels (signed bytes, lower first), and
/// otherwise the string compare of the tiles' trait 0xfc4 (left, right).
/// NaN values compare neither above nor below.
pub fn fn_007e7740(e: &mut Engine, left: u32, right: u32) -> i32 {
    let (left_value, right_value) = trait_values(e, left, right);
    if right_value > left_value {
        return 1;
    }
    let (left_value, right_value) = trait_values(e, left, right);
    if right_value < left_value {
        return -1;
    }
    let left_level = item_perk_level(e, left);
    let right_level = item_perk_level(e, right);
    if left_level < right_level {
        return -1;
    }
    let left_level = item_perk_level(e, left);
    let right_level = item_perk_level(e, right);
    if left_level > right_level {
        return 1;
    }
    let right_tile = e.mem.u32(right);
    let right_text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(right_tile), crate::word_as(0xfc4u32))
    )
    .addr();
    let left_tile = e.mem.u32(left);
    let left_text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(left_tile), crate::word_as(0xfc4u32))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(left_text),
            crate::word_as(right_text)
        )
    )
    .into_ret()
    .i32()
}

/// The two items' tiles' trait at `011daf70` (left read first), as the
/// `double`s the comparison sees.
fn trait_values(e: &mut Engine, left: u32, right: u32) -> (f64, f64) {
    let trait_id: u32 = e.global(USER_TRAIT_011DAF70);
    let left_tile = e.mem.u32(left);
    let left_value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(left_tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64();
    let trait_id: u32 = e.global(USER_TRAIT_011DAF70);
    let right_tile = e.mem.u32(right);
    let right_value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(right_tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64();
    (left_value, right_value)
}

/// The level (signed byte) of the perk of a sort item (+4).
fn item_perk_level(e: &mut Engine, item: u32) -> i32 {
    let perk = e.mem.u32(item + 4);
    i32::from(
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_abf0,
            crate::pathing::los::flag_byte(e, crate::word_as(perk))
        )
        .into_ret()
        .u8() as i8,
    )
}

// Typed from 007e7850
/// `TraitMenu::ApplyPerkEffects` (Xbox PDB): for the perk of the clicked
/// tile, at the rank of the tile's trait at `011daf78` (truncated, low
/// byte), takes the rank's entry and, when its type (vtable +0x10) is 1,
/// rebuilds `PerkEffectList` (`011daff0`): for each effect item of the
/// entry's object (list at +0x28) with a code other than -1, an
/// `EffectItemData` (0x14 bytes, magnitude +0, code +0x10) holding its
/// magnitude minus the magnitudes of the previous rank's items with the
/// same code, negated when the tile's trait at `011daf5c` is false and
/// again when `007869e0` answers true for the item's +0x14 word and the
/// code.
pub fn trait_menu_apply_perk_effects(e: &mut Engine, this: Ptr, tile: u32) {
    let perk = typed_call!(
        crate::interface::FAMILY,
        0x007e_1110,
        crate::interface::stats_menu::fn_007e1110(
            e,
            crate::word_as(this.addr() + PERKS_LIST),
            crate::word_as(tile)
        )
    )
    .into_ret()
    .u32();
    let trait_id: u32 = e.global(USER_TRAIT_011DAF78);
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64();
    let rank = engine_core::x87::fistp_chop(value) as u8;
    let entry = typed_call!(
        crate::forms::FAMILY,
        0x005e_b900,
        crate::forms::component_queries::bgsperk_query_entry_rank(
            e,
            crate::word_as(perk),
            crate::word_as(u32::from(rank))
        )
    )
    .into_ret()
    .u32();
    let previous = if rank > 1 {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_b900,
            crate::forms::component_queries::bgsperk_query_entry_rank(
                e,
                crate::word_as(perk),
                crate::word_as(u32::from(rank) - 1)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if entry == 0 || e.vcall(entry, 0x10, &args![]).u32() != 1 {
        return;
    }
    let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    let previous_spell = if previous != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, previous))
    } else {
        0
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(
            e,
            crate::word_as(PERK_EFFECT_LIST),
            crate::word_as(1u32)
        )
    );
    let mut node = if spell != 0 { spell + 0x28 } else { 0 };
    e.with_stack(0x14, |e, data| {
        let data = data.addr();
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            typed_call!(
                crate::magic::FAMILY,
                0x0040_3ba0,
                crate::magic::lifecycle::effect_item_data_initialize_i_area(
                    e,
                    crate::word_as(data)
                )
            );
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let effect = e.mem.u32(item);
            let code = typed_call!(
                crate::magic::FAMILY,
                0x0040_3ea0,
                crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(data + 0x10, code);
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let effect = e.mem.u32(item);
            let magnitude = typed_call!(
                crate::magic::FAMILY,
                0x0040_4390,
                crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(effect))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(data, magnitude);
            if code != 0xffff_ffff {
                subtract_previous(e, previous_spell, data);
                let trait_id: u32 = e.global(USER_TRAIT_011DAF5C);
                if !typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(tile),
                        crate::word_as(trait_id)
                    )
                )
                .into_ret()
                .bool()
                {
                    let magnitude = e.mem.i32(data).wrapping_mul(-1);
                    e.mem.set_i32(data, magnitude);
                }
                let code = e.mem.u32(data + 0x10);
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let effect = e.mem.u32(item);
                let owner = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(effect))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0078_69e0,
                    crate::interface::components::levelupmenu_query_flag_test(
                        e,
                        crate::word_as(owner),
                        crate::word_as(code)
                    )
                )
                .into_ret()
                .bool()
                {
                    let magnitude = e.mem.i32(data).wrapping_mul(-1);
                    e.mem.set_i32(data, magnitude);
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0078_7950,
                    crate::interface::framed::levelupmenu_update_in_order(
                        e,
                        crate::word_as(PERK_EFFECT_LIST),
                        crate::word_as(data)
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

/// The inner loop of [`trait_menu_apply_perk_effects`]: subtracts from the
/// data's magnitude (+0) the magnitude of every item of the previous rank's
/// list (+0x28 of `previous_spell`) whose code equals the data's (+0x10).
fn subtract_previous(e: &mut Engine, previous_spell: u32, data: u32) {
    let mut other = if previous_spell != 0 {
        previous_spell + 0x28
    } else {
        0
    };
    while other != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
        let effect = e.mem.u32(item);
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
        )
        .into_ret()
        .u32()
            == e.mem.u32(data + 0x10)
        {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
            let effect = e.mem.u32(item);
            let other_magnitude = typed_call!(
                crate::magic::FAMILY,
                0x0040_4390,
                crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(effect))
            )
            .into_ret()
            .u32();
            let magnitude = e.mem.u32(data).wrapping_sub(other_magnitude);
            e.mem.set_u32(data, magnitude);
        }
        other = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other));
    }
}

/// `Tile::PlayTileSound` (`00a0b110`, `RET 4`), `00709d40` (no words; whether the
/// gamepad is in use, by its use here), the input object (`011dea0c`) with its device
/// (`00877720`) and that device's axis (`00a23390`, `RET 8`: 0 and 0xa), the magnitude
/// (`00408820`, cdecl, a `float`, `ST0`) and its dead zone (`010745f8`, a `double`),
/// the clock (`00457fe0`) and the next repeat time (`011db004`), `_ftol2` (`00ec62c0`).
const TILE_PLAY_TILE_SOUND: u32 = 0x00a0_b110;
const GAMEPAD_IN_USE_00709D40: u32 = 0x0070_9d40;
const INPUT_011DEA0C: u32 = 0x011d_ea0c;
const INPUT_DEVICE_00877720: u32 = 0x0087_7720;
const DEVICE_AXIS_00A23390: u32 = 0x00a2_3390;
const MAGNITUDE_00408820: u32 = 0x0040_8820;
const AXIS_DEAD_ZONE: u32 = 0x0107_45f8;
const CLOCK_00457FE0: u32 = 0x0045_7fe0;
const NEXT_REPEAT_011DB004: u32 = 0x011d_b004;
const FTOL2: u32 = 0x00ec_62c0;

// Typed from 007e73f0
/// `TraitMenu::DoGamepad` (Xbox PDB; `thiscall`, `RET 8`: the button and a word not
/// read). Button 9 with a list box selection (`lbPerksList` slot +4): its tile plays
/// sound 0xfcb and the menu clicks it (slot +0xc with 10 and the tile); handled. Then,
/// with the gamepad in use and tile +0x48 shown (`Tile::IsTrue` 0xfa3): the axis
/// outside the dead zone steps tile +0x48's `"_current_value"` by one (up for a
/// negative axis), at most every 500 ms at first and 50 ms while held (`011db004`),
/// poking `"_SetInCode"` when the value read back changed; a centred axis clears the repeat
/// time. Answers whether the button was handled.
pub fn trait_menu_do_gamepad(e: &mut Engine, this: Ptr, button: u32, _unused_2: u32) -> bool {
    let base = this.addr();
    let mut handled = false;
    let list_box = base + PERKS_LIST;
    if button == 9 && e.vcall(list_box, 4, &args![]).u32() != 0 {
        let tile = e.vcall(list_box, 4, &args![]).u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b110,
            crate::dispatch::tile_graph::play_tile_sound(
                e,
                crate::word_as(tile),
                crate::word_as(0xfcbu32)
            )
        );
        let tile = e.vcall(list_box, 4, &args![]).u32();
        e.vcall(base, 0xc, &args![0xau32, tile]);
        handled = true;
    }
    if !e.call(GAMEPAD_IN_USE_00709D40, &args![]).bool() {
        return handled;
    }
    let slider = e.mem.u32(base + 0x48);
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(slider), crate::word_as(0xfa3u32))
    )
    .into_ret()
    .bool()
    {
        return handled;
    }
    let input = e.global::<u32>(INPUT_011DEA0C);
    let device = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(input))
    )
    .into_ret()
    .u32();
    let mut axis = typed_call!(
        crate::game_update::FAMILY,
        0x00a2_3390,
        crate::game_update::controls::axis_value(
            e,
            crate::word_as(device),
            crate::word_as(0u32),
            crate::word_as(0xau32)
        )
    )
    .into_ret()
    .i32();
    let magnitude = typed_call!(
        crate::animation::FAMILY,
        0x0040_8820,
        crate::animation::bone::abs_of(e, crate::word_as(x87_store32(f64::from(axis))))
    )
    .into_ret()
    .f64();
    // FCOMP with the dead zone; TEST AH,0x41: inside (or on) it the axis is 0.
    if magnitude <= e.global::<f64>(AXIS_DEAD_ZONE) {
        axis = 0;
    }
    let step = if axis != 0 {
        if axis < 0 {
            1
        } else {
            -1
        }
    } else {
        0
    };
    if step != 0 {
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32();
        if now > e.global::<u32>(NEXT_REPEAT_011DB004) {
            let slider = e.mem.u32(base + 0x48);
            let current = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(ENTER_TRAIT_A))
            )
            .into_ret()
            .u32();
            let value = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(slider),
                    crate::word_as(current)
                )
            )
            .into_ret()
            .f64();
            let value = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            )
            .into_ret()
            .i32();
            let stepped = x87_store32(f64::from(value.wrapping_add(step)));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_12d0,
                crate::dispatch::tile::set_float(
                    e,
                    crate::word_as(slider),
                    crate::word_as(current),
                    crate::word_as(stepped),
                    crate::word_as(0u32)
                )
            );
            let before = f64::from(value);
            let now_value = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(slider),
                    crate::word_as(current)
                )
            )
            .into_ret()
            .f64();
            // FUCOMPP; TEST AH,0x44; JNP: poked when the value read back differs.
            if before != now_value {
                let set_in_code = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(ENTER_TRAIT_B))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1290,
                    crate::dispatch::tile::poke(
                        e,
                        crate::word_as(slider),
                        crate::word_as(set_in_code),
                        crate::word_as(x87_store32(1.0))
                    )
                );
            }
            let now = typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            )
            .into_ret()
            .u32();
            let delay = if e.global::<u32>(NEXT_REPEAT_011DB004) != 0 {
                0x32
            } else {
                0x1f4
            };
            e.set_global(NEXT_REPEAT_011DB004, now.wrapping_add(delay));
        }
    } else {
        e.set_global(NEXT_REPEAT_011DB004, 0u32);
    }
    handled
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007e_6990, trait_menu_create() -> u32),
        entry!(0x007e_6dd0, fn_007e6dd0(Ptr) -> bool),
        entry!(0x007e_6ea0, trait_menu_do_enter(Ptr, u32, u32)),
        entry!(0x007e_7030, fn_007e7030(Ptr)),
        entry!(0x007e_73f0, trait_menu_do_gamepad(Ptr, u32, u32) -> bool),
        entry!(0x007e_7740, fn_007e7740(u32, u32) -> i32),
        entry!(0x007e_7850, trait_menu_apply_perk_effects(Ptr, u32)),
    ]
}
