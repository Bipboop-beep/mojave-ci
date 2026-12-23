use crate::ai::actor_update::list_next;
use crate::forms::tesform::list_item;
use crate::interface::loading_menu::flag;
use crate::interface::loading_menu::overlay_active;
pub use crate::interface::loading_menu::LoadingMenu;
use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Byte cleared by the destructor and tested by `00788ab0` and `_Create`.
pub(crate) const MENU_REPLACED: u32 = 0x011d_8907;
/// Word: pointer to the object that holds the list of all load screens at
/// `+0x128`.
const LOAD_SCREEN_OWNER: u32 = 0x011c_3f2c;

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
