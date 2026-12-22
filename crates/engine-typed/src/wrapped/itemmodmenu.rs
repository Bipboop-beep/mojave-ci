use super::inventorychanges::list_item;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Set while the item being modified was unequipped for it; the constructor clears it.
const MODDING_UNEQUIPPED: u32 = 0x011d_9f40;

/// Offset of `lbItemModList` (Xbox PDB).
const MOD_LIST: u32 = 0x60;

/// The item being modified, an `ItemChange *` static (the Xbox PDB's one
/// `ItemChange *` static of the class is `pBrokenItem`; that this is it is
/// not confirmed).
const MOD_ITEM: u32 = 0x011d_9f58;
/// The player (`PlayerCharacter *` global).
const PLAYER: u32 = 0x011d_ea3c;
const ENABLED_ALPHA: u32 = 0x0101_e568;
/// The sound of a fitted mod.
const MOD_SOUND: u32 = 0x0107_3c58;

/// The first extra data list of an item, or 0 without one.
fn first_extra_list(e: &mut Engine, item: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
        return 0;
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    list_item(e, list)
}

fn mod_item(e: &Engine) -> u32 {
    e.global::<u32>(MOD_ITEM)
}

// Typed from 007838a0
/// `ItemModMenu::DoClick`: closes the menu, or fits the chosen mod to the weapon.
pub fn item_mod_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let base = this.addr();
    let tile = if tile == 0 && (0..0xe).contains(&id) {
        e.mem.u32(base.wrapping_add(0x28 + 4 * id as u32))
    } else {
        tile
    };
    if id == 0xc {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_7280,
            crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                e,
                crate::word_as(0x24u32)
            )
        );
        if e.global::<u8>(MODDING_UNEQUIPPED) == 1 {
            let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mod_item(e)));
            let extra = list_item(e, list);
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mod_item(e)));
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, mod_item(e)));
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                crate::ai::FAMILY,
                0x0088_c650,
                crate::ai::actor_p2_equip::queue_equip_object(
                    e,
                    crate::word_as(player),
                    crate::word_as(object),
                    crate::word_as(count),
                    crate::word_as(extra),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004b_dc70,
                crate::forms::component_queries::item_change_remove_is_modding(
                    e,
                    crate::word_as(mod_item(e))
                )
            );
            e.set_global(MODDING_UNEQUIPPED, 0u8);
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0070_48f0,
            crate::interface::interface_cpp::interface_set_inventory_menu_visible(
                e,
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if id != 0xf {
        return;
    }
    let slot = typed_call!(
        crate::dispatch::FAMILY,
        0x007b_5370,
        crate::dispatch::unplaced_a_011::list_tail_item_ptr(
            e,
            crate::word_as(tile.wrapping_add(4))
        )
    )
    .into_ret()
    .u32();
    let target = e.mem.u32(slot);
    let alpha = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(target), crate::word_as(0xfa9u32))
    )
    .into_ret()
    .f64();
    if alpha < e.global::<f64>(ENABLED_ALPHA) {
        return;
    }
    let selected = typed_call!(
        crate::interface::FAMILY,
        0x007a_1910,
        crate::interface::map_menu::fn_007a1910(e, crate::word_as(base + MOD_LIST))
    )
    .into_ret()
    .u32();
    if selected == mod_item(e) {
        return;
    }
    let item = typed_call!(
        crate::interface::FAMILY,
        0x007a_1910,
        crate::interface::map_menu::fn_007a1910(e, crate::word_as(base + MOD_LIST))
    )
    .into_ret()
    .u32();
    let extra = first_extra_list(e, item);
    if !typed_call!(
        crate::interface::FAMILY,
        0x0078_3af0,
        crate::interface::item_mod_menu::item_mod_menu_item_mod_item(
            e,
            crate::word_as(this),
            crate::word_as(item)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    let player = e.global::<u32>(PLAYER);
    e.vcall(
        player,
        0x17c,
        &args![object, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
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
                crate::word_as(MOD_SOUND),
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
    let highlighted = e.vcall(base + MOD_LIST, 4, &args![]).u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_a5c0,
        crate::interface::item_list_box::list_box_remove_item(
            e,
            crate::word_as(base + MOD_LIST),
            crate::word_as(highlighted)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0078_4710,
        crate::interface::item_mod_menu::item_mod_menu_init_item_mod_menu(
            e,
            crate::word_as(mod_item(e)),
            crate::word_as(0u32)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x004b_ddd0,
        crate::forms::record_streams::item_change_get_worn(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .bool()
    {
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, 0x3c4, &args![]);
        typed_call!(
            crate::interface::FAMILY,
            0x0078_2a90,
            crate::interface::inventory_dialog::inventory_menu_update_inventory_menu(e)
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0078_38a0, item_mod_menu_do_click(Ptr, i32, u32))]
}
