use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
const TRAIT_STACKING_TYPE: u32 = 4007;
const TRAIT_DEPTH: u32 = 4013;

fn tile_value(e: &mut Engine, tile: Ptr, id: u32) -> f32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(id))
    )
    .into_ret()
    .f32()
}

fn set_tile_value(e: &mut Engine, tile: Ptr, id: u32, value: f32, flag: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(value),
            crate::word_as(flag)
        )
    );
}

/// The start menu object (`StartMenu::pMe`, Xbox PDB), the global at
/// `011daac0`; 0 while the menu does not exist.
const START_MENU: u32 = 0x011d_aac0;
/// Tick counts taken when the menu is created (`011daab4`, `011daab8`).
const TICK_CREATED: u32 = 0x011d_aab4;
const TICK_CREATED_NEW_GAME: u32 = 0x011d_aab8;
/// The loading-menu byte tested before `SetupForMainMenu` (`011a0294`).
const LOADING_BYTE: u32 = 0x011a_0294;
/// Object that gets the menu's callbacks (`011de134`) and the object whose
/// byte at `+8` says that no menu elements exist yet (`011dab88`).
const CALLBACK_OWNER: u32 = 0x011d_e134;
const ELEMENTS_OBJECT: u32 = 0x011d_ab88;
/// The class number of the start menu.
const START_MENU_CLASS: u32 = 0x3f5;
/// The source file name and line the guard is given.
const SOURCE_FILE_NAME: u32 = 0x0107_6db0;
const MENU_CALLBACK: u32 = 0x007d_69d0;
/// The path `"Data\Menus\Options\start_menu.xml"` and its source line.
const START_MENU_XML: u32 = 0x0107_6d8c;
/// The `float` constant (`double` in the exe's data) that `Create`
/// compares the stacking type with: 6008, 6006 and 102.
const STACKING_DOES_NOT_STACK: u32 = 0x0107_0210;
const STACKING_NO_CLICK_PAST_DONE: u32 = 0x0107_04f0;
const STACKING_102: u32 = 0x0107_04e8;

// Typed from 007cb7d0
/// `StartMenu::Create` (cdecl, two byte arguments): takes the
/// creation tick counts, sets up the loading menu for the main menu when
/// `flag_a` is 0, builds the menu elements when none exist, refuses (returns
/// 0) when another menu that is fading in or out and does not carry
/// `eDoesNotStack` is in the menus list, otherwise destroys any old start
/// menu, reads `Data\Menus\Options\start_menu.xml` as the menu, installs it as
/// `StartMenu::pMe` and runs `_Create`. Returns whether the menu was made.
pub fn start_menu_create(e: &mut Engine, flag_a: u8, flag_b: u8) -> bool {
    e.with_stack(0x64, |e, frame| {
        let guard = frame.addr() + 0x40;
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xdu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(0x151u32)
            )
        );
        let result = start_menu_create_body(e, frame.addr(), flag_a, flag_b);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        result
    })
}

fn start_menu_create_body(e: &mut Engine, frame: u32, flag_a: u8, flag_b: u8) -> bool {
    let now = typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
    .into_ret()
    .u32();
    e.set_global(TICK_CREATED, now);
    if flag_a != 0 {
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32();
        e.set_global(TICK_CREATED_NEW_GAME, now);
    }
    if flag_a == 0 && e.global::<u8>(LOADING_BYTE) == 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0078_d280,
            crate::interface::operations::loading_menu_setup_for_main_menu(e, crate::word_as(1u32))
        );
    }
    let owner = e.global::<u32>(CALLBACK_OWNER);
    if owner != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0061_cc40,
            crate::forms::records::set_tes_response_p_next(
                e,
                crate::word_as(owner),
                crate::word_as(MENU_CALLBACK)
            )
        );
        let owner = e.global::<u32>(CALLBACK_OWNER);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_cf00,
            crate::main_unit::unit::fn_0086cf00(
                e,
                crate::word_as(owner),
                crate::word_as(MENU_CALLBACK)
            )
        );
    }
    if typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(ELEMENTS_OBJECT))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::interface::FAMILY,
            0x007c_c6e0,
            crate::interface::menu_selection::start_create_menu_elements(e)
        );
    }
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let root = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
    )
    .addr();
    let list = root + 4;
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    let blocked = 'scan: {
        let position = Ptr::<()>::new(frame + 0x3c);
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            let slot = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(position))
            )
            .into_ret()
            .u32();
            let tile = e.mem.u32(slot);
            let menu = if tile == 0 {
                0
            } else {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3c90,
                    crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
                )
                .addr()
            };
            if menu != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
                let state = typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(menu)
                    )
                )
                .into_ret()
                .u32();
                if state == 8 || state == 2 {
                    let stacking = tile_value(e, Ptr::new(tile), TRAIT_STACKING_TYPE);
                    if f64::from(stacking) != e.global::<f64>(STACKING_DOES_NOT_STACK) {
                        break 'scan true;
                    }
                }
            }
        }
        false
    };
    if blocked {
        return false;
    }
    let old = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(START_MENU_CLASS))
    )
    .into_ret()
    .u32();
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let depth = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1530,
        crate::dispatch::tile_graph::get_maximum_depth(e)
    )
    .into_ret()
    .f32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_44f0,
        crate::dispatch::tile::lock(e)
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let root = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
    )
    .addr();
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(root),
            crate::word_as(START_MENU_XML)
        )
    )
    .addr();
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    if menu != 0 {
        let class = e.vcall(menu, 0x34, &args![]).u32();
        if class
            == typed_call!(
                crate::interface::FAMILY,
                0x0070_ede0,
                crate::interface::unplaced_a_012::constant_menu_id_3f5(e)
            )
            .into_ret()
            .u32()
        {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(menu),
                    crate::word_as(tile),
                    crate::word_as(0u32)
                )
            );
            e.set_global(START_MENU, menu);
            let stacking = tile_value(e, Ptr::new(tile), TRAIT_STACKING_TYPE);
            let stacking = f64::from(stacking);
            if stacking == e.global::<f64>(STACKING_NO_CLICK_PAST_DONE) || {
                let again = tile_value(e, Ptr::new(tile), TRAIT_STACKING_TYPE);
                f64::from(again) == e.global::<f64>(STACKING_102)
            } {
                set_tile_value(e, Ptr::new(tile), TRAIT_DEPTH, depth, 1);
            }
            let this = e.global::<u32>(START_MENU);
            typed_call!(
                crate::interface::FAMILY,
                0x007c_baf0,
                crate::interface::menu_selection::start_create_inner(
                    e,
                    crate::word_as(Ptr::<()>::new(this)),
                    crate::word_as(flag_a),
                    crate::word_as(flag_b)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_4500,
                crate::dispatch::tile::unlock(e)
            );
            return true;
        }
    }
    if menu != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
        e.vcall(menu, 0, &args![1u32]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_4500,
        crate::dispatch::tile::unlock(e)
    );
    false
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007c_b7d0, start_menu_create(u8, u8) -> bool)]
}
