use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TutorialMenu` (Xbox PDB): a `Menu` (0x28 bytes) followed by eight
    /// tiles. The PC object has no `iTimer`: the help manual node pointer
    /// follows the page count at +0x50 (the PDB has `iTimer` there and
    /// `pHelpManual` at +0x54). The allocation size is not read from a
    /// constructor; 0x54 is the end of the last field.
    pub struct TutorialMenu: 0x54 {
        /// `iCurrentPage` (Xbox PDB).
        0x48 iCurrentPage: u32,
        /// `iNumPages` (Xbox PDB).
        0x4C iNumPages: u32,
        /// `pHelpManual` (Xbox PDB name, PC offset): the first node of the
        /// manual's message list (`BSSimpleList<TESForm *>`).
        0x50 pHelpManual: u32,
    }
}

/// `TutorialMenu::pMe` (Xbox PDB static): the menu singleton.
const TUTORIAL_MENU: u32 = 0x011d_b088;
/// Sets a float trait from an integer: `FILD`, then `00a012d0` with the
/// flag set. Arguments: tile, trait id, integer.
const SET_TRAIT_FROM_INT: u32 = 0x0070_0320;
/// Sets a float trait (tile, trait id, float, flag).
const SET_FLOAT_TRAIT: u32 = 0x00a0_12d0;
/// Sets a string trait (tile, trait id, string, flag).
const SET_STRING_TRAIT: u32 = 0x00a0_1350;
/// The float of a trait, in `ST0` (tile, trait id).
const GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
/// `Tile::GetMaximumDepth` (engine map), the float in `ST0`.
const GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
/// `Menu::SetMenuTile` (engine map): the `TileMenu *` and a flag.
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
/// `Menu::PrepForVisibility` (engine map), one flag argument.
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
/// The getter of the word at `011d8a80` (the interface singleton).
const INTERFACE_SINGLETON: u32 = 0x004b_7210;
/// Reads the word at +0x9c of the interface singleton (the tile reader).
const TILE_READER: u32 = 0x0058_6150;
/// `Tile::ReadFile` (engine map): reader, path; returns the tile root.
const TILE_READ_FILE: u32 = 0x00a0_1b00;
/// `Tile::GetMenu` (engine map).
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `Tile::GetMenuByClass` (engine map), cdecl, one class id.
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// Returns the constant 0x423, the class id of this menu: `Create` looks
/// the menu up by it and compares it with the new menu's `GetClass` slot.
const MENU_CLASS: u32 = 0x007c_c6d0;
/// Whether the gamepad interface is in use (a byte flag and a further
/// check, `004b71d0`).
const GAMEPAD_IN_USE: u32 = 0x004b_71d0;
/// The form with the given id (cdecl, one id), or null.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// The embedded list of a form list (`this + 0x18`).
const FORM_LIST_OF: u32 = 0x0050_0940;
/// An empty member function (`RET`).
const EMPTY_MEMBER: u32 = 0x0048_3710;
/// Returns the word at +4 of the object at its `this`, 0 for a null object
/// (the value of a game setting in the calls below).
const SETTING_VALUE: u32 = 0x0040_3df0;
/// Constructs an 8-byte `BSStringT<char>` in place.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
/// Destroys an 8-byte `BSStringT<char>`.
const STRING_DESTROY: u32 = 0x0040_37d0;
/// `sprintf` into a `BSStringT` (string, format, arguments...), cdecl.
const STRING_FORMAT: u32 = 0x0040_6f60;
/// Prints a message (level, format, arguments...), cdecl.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `__RTDynamicCast`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;

/// The doubles 6006.0 and 102.0 the tile root's trait `0xfa7` is compared with.
const KIND_ONE_DOUBLE: u32 = 0x0107_04f0;
const KIND_TWO_DOUBLE: u32 = 0x0107_04e8;

/// `Tile`'s RTTI type descriptor.
const TYPE_TILE: u32 = 0x0119_f4cc;
/// `TileMenu`'s RTTI type descriptor.
const TYPE_TILE_MENU: u32 = 0x0119_f49c;
/// `TESForm`'s RTTI type descriptor.
const TYPE_FORM: u32 = 0x0118_3028;
/// `BGSMessage`'s RTTI type descriptor.
const TYPE_MESSAGE: u32 = 0x0118_6130;
/// `BGSListForm`'s RTTI type descriptor.
const TYPE_FORM_LIST: u32 = 0x0118_63d4;

/// `"Data\Menus\tutorial_menu.xml"`.
const MENU_FILE: u32 = 0x0107_7ba4;
/// `"%d/%d"`.
const PAGE_FORMAT: u32 = 0x0107_3b14;
/// `"Warning:  Unable to find valid starting message for Tutorial Menu."`.
const NO_STARTING_MESSAGE: u32 = 0x0107_7b60;
/// A `float` constant (255.0) used for an alpha trait.
const FULL_ALPHA: u32 = 0x0102_3cd8;
/// The game setting objects whose values are the texts of the menu's
/// tiles (title, the two page buttons, the done button).
const SETTING_TITLE: u32 = 0x011d_2340;
const SETTING_NEXT: u32 = 0x011d_34b0;
const SETTING_PREVIOUS: u32 = 0x011d_4468;
const SETTING_DONE: u32 = 0x011d_22b0;

/// Trait ids (the `Tile::enumTrait` numbers the PC build uses).
const TRAIT_VISIBLE: i32 = 0xfa3;
const TRAIT_STACKING_TYPE: i32 = 0xfa7;
const TRAIT_DEPTH: i32 = 0xfad;
const TRAIT_ALPHA: i32 = 0xfa9;
const TRAIT_STRING: i32 = 0xfc4;

/// The singleton, read from its global each time as the code does.
fn menu(e: &Engine) -> Ptr<TutorialMenu> {
    Ptr::new(e.global(TUTORIAL_MENU))
}

/// The tile pointer at `this + offset`.
fn tile_at(e: &Engine, this: Ptr<TutorialMenu>, offset: u32) -> u32 {
    e.mem.u32(this.addr() + offset)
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

fn set_string(e: &mut Engine, tile: u32, trait_id: i32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(text),
            crate::word_as(true)
        )
    );
}

// Typed from 007e8890
/// `TutorialMenu::Create` (Xbox PDB): builds the menu from
/// `Data\Menus\tutorial_menu.xml`. Arguments: the message to open on
/// (null for the first message of the manual) and whether the page buttons
/// are shown. Returns whether the menu was created.
///
/// Deletes an existing menu of the class first. When the file does not give
/// a menu of this class the new object is deleted (when it exists) and the
/// result is false. With the buttons, the help manual is the form list `0x165`
/// (gamepad in use) or `0x163`; its first message is the default start. The
/// manual is then walked to count the pages and find the start message's
/// page; a missing start message prints a warning and deletes the menu.
pub fn tutorial_menu_create(e: &mut Engine, mut start_message: u32, with_buttons: bool) -> bool {
    // The seam at the start (`0x7E88B6`, ADR-0016): JIP LN NVSE's MessageDisabled hook answers
    // true without a menu for a start message a script disabled. While the hook has no user:
    // one load.
    if e.hook_users(engine_core::extend::Hook::MessageDisabled) != 0
        && start_message != 0
        && e.site(0x007e_88b6, &[start_message]).is_some()
    {
        return true;
    }
    let class = typed_call!(
        crate::interface::FAMILY,
        0x007c_c6d0,
        crate::interface::fields::startmenu_return_constant(e)
    )
    .into_ret()
    .u32();
    let old = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    )
    .into_ret()
    .u32();
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let singleton = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let reader = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(singleton))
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
    let found_menu = if root != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
        )
        .addr()
    } else {
        0
    };
    e.set_global(TUTORIAL_MENU, found_menu);

    if !menu(e).is_null() {
        let this_class = e.vcall(menu(e).addr(), 0x34, &args![]).u32();
        let wanted = typed_call!(
            crate::interface::FAMILY,
            0x007c_c6d0,
            crate::interface::fields::startmenu_return_constant(e)
        )
        .into_ret()
        .u32();
        if this_class == wanted {
            return finish_create(e, root, &mut start_message, with_buttons);
        }
    }
    // Not a menu of this class (or none): delete the object, if any.
    let me = menu(e);
    if !me.is_null() && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me)) != 0 {
        let me = menu(e);
        e.vcall(me.addr(), 0, &args![1u32]);
    }
    false
}

/// The part of [`tutorial_menu_create`] after the menu of the right class
/// was read from the file.
fn finish_create(e: &mut Engine, root: u32, start_message: &mut u32, with_buttons: bool) -> bool {
    let tile_menu = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(root),
            crate::word_as(0i32),
            crate::word_as(TYPE_TILE),
            crate::word_as(TYPE_TILE_MENU),
            crate::word_as(0i32)
        )
    )
    .into_ret()
    .u32();
    let me = menu(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(me),
            crate::word_as(tile_menu),
            crate::word_as(0u32)
        )
    );
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(root),
            crate::word_as(TRAIT_STACKING_TYPE)
        )
    )
    .into_ret()
    .f32();
    let kind_matches = kind as f64 == e.global::<f64>(KIND_ONE_DOUBLE) || {
        let again = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(root),
                crate::word_as(TRAIT_STACKING_TYPE)
            )
        )
        .into_ret()
        .f32();
        again as f64 == e.global::<f64>(KIND_TWO_DOUBLE)
    };
    if kind_matches {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(root),
                crate::word_as(TRAIT_DEPTH),
                crate::word_as(depth),
                crate::word_as(true)
            )
        );
    }
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_TITLE))
    )
    .into_ret()
    .u32();
    let tile = tile_at(e, menu(e), 0x44);
    set_string(e, tile, TRAIT_STRING, setting);

    if with_buttons {
        let list_id = if typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .bool()
        {
            0x165u32
        } else {
            0x163u32
        };
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(list_id))
        )
        .into_ret()
        .u32();
        let form_list = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0i32),
                crate::word_as(TYPE_FORM),
                crate::word_as(TYPE_FORM_LIST),
                crate::word_as(0i32)
            )
        )
        .into_ret()
        .u32();
        if form_list != 0 {
            let manual = typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(form_list))
            )
            .into_ret()
            .u32();
            let me = menu(e);
            e.set(me, TutorialMenu::pHelpManual, manual);
            if *start_message == 0 {
                let node = e.get(menu(e), TutorialMenu::pHelpManual);
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let first = e.mem.u32(item);
                *start_message = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(first),
                        crate::word_as(0i32),
                        crate::word_as(TYPE_FORM),
                        crate::word_as(TYPE_MESSAGE),
                        crate::word_as(0i32)
                    )
                )
                .into_ret()
                .u32();
            }
        }
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_NEXT))
        )
        .into_ret()
        .u32();
        let tile = tile_at(e, menu(e), 0x2c);
        set_string(e, tile, TRAIT_STRING, text);
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_PREVIOUS))
        )
        .into_ret()
        .u32();
        let tile = tile_at(e, menu(e), 0x30);
        set_string(e, tile, TRAIT_STRING, text);
    } else {
        let tile = tile_at(e, menu(e), 0x2c);
        set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
        let tile = tile_at(e, menu(e), 0x30);
        set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
    }
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_DONE))
    )
    .into_ret()
    .u32();
    let tile = tile_at(e, menu(e), 0x34);
    set_string(e, tile, TRAIT_STRING, text);
    if *start_message == 0 {
        e.call(PRINT_MESSAGE, &args![0x12u32, NO_STARTING_MESSAGE]);
    }

    // Count the pages and find the one holding the start message.
    let me = menu(e);
    e.set(me, TutorialMenu::iNumPages, 0);
    e.set(me, TutorialMenu::iCurrentPage, 0);
    let mut found = false;
    let mut node = e.get(me, TutorialMenu::pHelpManual);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        if !found {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == *start_message {
                let me = menu(e);
                let count = e.get(me, TutorialMenu::iNumPages);
                e.set(me, TutorialMenu::iCurrentPage, count);
                found = true;
            }
        }
        let me = menu(e);
        let count = e.get(me, TutorialMenu::iNumPages);
        e.set(me, TutorialMenu::iNumPages, count.wrapping_add(1));
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    if found {
        // The frame of `007e8890` (`SUB ESP,0x48` under the exception record, then `ESI` and
        // the record link): the page text at `EBP-0x28` (+0x34).
        e.with_stack(0x5c, |e, frame| {
            let text = frame.addr() + 0x34;
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
            );
            let me = menu(e);
            let current = e.get(me, TutorialMenu::iCurrentPage);
            let count = e.get(me, TutorialMenu::iNumPages);
            e.call(
                STRING_FORMAT,
                &args![text, PAGE_FORMAT, current.wrapping_add(1), count],
            );
            let c_str = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
            let tile = tile_at(e, menu(e), 0x3c);
            set_string(e, tile, TRAIT_STRING, c_str);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
        });
    } else {
        let tile = tile_at(e, menu(e), 0x3c);
        set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
        let me = menu(e);
        e.set(me, TutorialMenu::iNumPages, 0);
    }

    if *start_message == 0 {
        let me = menu(e);
        if !me.is_null() {
            e.vcall(me.addr(), 0, &args![1u32]);
        }
        return false;
    }
    let me = menu(e);
    e.inline_helper()
        .call(0x007e_9060, &engine_core::args![me, *start_message]);
    let me = menu(e);
    typed_call!(
        crate::interface::FAMILY,
        0x007e_9010,
        crate::interface::components::tutorial_menu_update_prev_next(e, crate::word_as(me))
    );
    let me = menu(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(me))
    );
    let alpha = through_x87(e.global::<f32>(FULL_ALPHA));
    let hud = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let hud_tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, hud));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(hud_tile),
            crate::word_as(TRAIT_ALPHA),
            crate::word_as(alpha),
            crate::word_as(true)
        )
    );
    let me = menu(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(me),
            crate::word_as(0u32)
        )
    );
    true
}

/// A `float` copied through `FLD` / `FSTP`: a signaling NaN comes out quiet.
fn through_x87(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007e_8890, tutorial_menu_create(u32, bool) -> bool)]
}
