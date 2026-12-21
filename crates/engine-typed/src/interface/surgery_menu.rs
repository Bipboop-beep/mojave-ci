use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// `SurgeryMenu` (Xbox PDB; the PC offsets are the code's): the animation state (+0x28),
// the tiles (`pTiles`, +0x2c), the tool location (+0x74), the burning flag (+0x90), the
// two sound handles (+0x94, +0xa0), the pain (+0xac), the current damaged part (+0xc0)
// and level (+0xc4). `pSurgeryMenu` is `011dada4`; `xLimbWounds` (`011dae48`) is a list
// of `LimbWound`s (a list of sequences +0, the actor value +4, the damage level +8 and a
// reset flag +0xc).

/// `SurgeryMenu::pSurgeryMenu` (`011dada4`, by its use), the limb wounds list head
/// (`011dae48`), the skin and camera holders (`011dae5c`, `011dade8`; `NiPointer`s read
/// through `00559450`) and the class number.
const SURGERY_MENU_ME: u32 = 0x011d_ada4;
const LIMB_WOUNDS: u32 = 0x011d_ae48;
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_STOP: u32 = 0x00ad_88f0;
const SOUND_RELEASE: u32 = 0x00ad_8d10;
const EXIT_SOUND: u32 = 0x0107_767c;

/// The items of the list from `node` while it is not empty (`008256d0`), as the code
/// walks them: `visit` gets each node; it answers false to stop.
fn walk_list(e: &mut Engine, mut node: u32, mut visit: impl FnMut(&mut Engine, u32) -> bool) {
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        if !visit(e, node) {
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// The item of a list node (the word its slot holds).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

// Typed from 007e1980
/// `SurgeryMenu::Close` (Xbox PDB; no words): nothing without the menu's tile. With the
/// menu: plays `"UISurgeryExit"`, sets the tile's trait 0x1772 to 1, fades the menu out,
/// resets each limb (`ResetLimb` of each wound's actor value) and sets the interface
/// manager's menu tile's 0xfa9 to 255. Then `Shutdown3DElements`, and both sound
/// handles (+0x94, +0xa0) stopped and released.
pub fn surgery_menu_close(e: &mut Engine) {
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_1970,
        crate::interface::fields::surgerymenu_return_constant(e)
    );
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    )
    .into_ret()
    .u32();
    if tile == 0 {
        return;
    }
    if e.global::<u32>(SURGERY_MENU_ME) != 0 {
        // The handle locals at `EBP - 0x1c` and `EBP - 0x2c`.
        e.with_stack(0x18, |e, frame| {
            let (sound, found) = (frame.addr() + 0xc, frame.addr());
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_a250,
                crate::extra_data::access::sound_handle_init(e, crate::word_as(sound))
            );
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let handle = e
                .call(
                    GET_SOUND_HANDLE_BY_NAME,
                    &args![audio, found, EXIT_SOUND, 0x121u32],
                )
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(sound),
                    crate::word_as(handle)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(found))
            );
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0x1772u32),
                    crate::word_as(1u32)
                )
            );
            let me = e.global::<u32>(SURGERY_MENU_ME);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_d910,
                crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(me))
            );
            walk_list(e, LIMB_WOUNDS, |e, node| {
                let wound = node_item(e, node);
                let limb = e.mem.u32(wound + 4);
                typed_call!(
                    crate::interface::FAMILY,
                    0x007e_5810,
                    crate::interface::character_menus::surgery_menu_reset_limb(
                        e,
                        crate::word_as(limb)
                    )
                );
                true
            });
            let manager = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            let menu_tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, manager));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(menu_tile),
                    crate::word_as(0xfa9u32),
                    crate::word_as(0xffu32)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
            );
        });
    }
    e.inline_helper().call(0x007e_5170, &[]);
    for (call, offset) in [
        (SOUND_STOP, 0x94u32),
        (SOUND_STOP, 0xa0),
        (SOUND_RELEASE, 0x94),
        (SOUND_RELEASE, 0xa0),
    ] {
        let me = e.global::<u32>(SURGERY_MENU_ME);
        e.call(call, &args![me + offset]);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007e_1980, surgery_menu_close())]
}
