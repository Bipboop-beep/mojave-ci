//! The player name entry menu unit (the Xbox PDB's `fallout/interface/menus/playernameentrymenu`
//! source): the menu's constructor body, its deleting destructor, the entered name cleared, and
//! the idle that takes an entered name. The translation is engine-fallout-interface's
//! `playernameentrymenu.rs`, which these functions replace at the same addresses.
//!
//! **Native.** The vtable word stored at the menu's start, the entered name at `011daed8` and the
//! menu's forwarded calls are done as the exe does them: the entered name's clear, its characters'
//! getter, the name's taker, the menu's set-up and the free stay calls by address.

use engine_core::prelude::*;

/// The menu's vtable (`010757fc`, RTTI `.?AVPlayerNameEntryMenu@@`).
const VTABLE: u32 = 0x0107_57fc;
/// The entered name (`011daed8`, a string) and its clear (`thiscall`, one word).
const ENTERED_NAME: u32 = 0x011d_aed8;
/// The menu base's set-up (thiscall), the entered name's characters getter (no words) and the
/// taker of a name (thiscall).
const MENU_BASE: u32 = 0x00a1_c520;

// Typed from 007ab7a0
/// Stores the vtable at `+0` of `this` (`ECX`), then hands `this` to `00a1c520`. One word, plain
/// `RET`, returns nothing.
pub fn fn_007ab7a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(MENU_BASE, &args![this]);
}

// Typed from 007ab770
/// `PlayerNameEntryMenu::_scalar_deleting_destructor_` (`thiscall`, `RET 4`: the flags): runs the
/// destructor body ([`fn_007ab7a0`]) and frees the menu (`00401030`) when bit 0 of the flags is
/// set. Returns `this`.
pub fn player_name_entry_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(super::FAMILY, 0x007a_b7a0, fn_007ab7a0(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007ab7c0
pub fn fn_007ab7c0(e: &mut Engine) {
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(e, crate::word_as(ENTERED_NAME), 0u32)
    );
}

// Typed from 007ab7e0
/// `PlayerNameEntryMenu::DoIdle` (`thiscall`): when a name has been entered (`007ab810`), the
/// menu takes it (`007ab9a0`) and the entered name is cleared ([`fn_007ab7c0`]).
pub fn player_name_entry_menu_do_idle(e: &mut Engine, this: Ptr) {
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_b810,
        crate::interface::methods::read_global_entered_name(e)
    ) == 0
    {
        return;
    }
    let name = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_b810,
        crate::interface::methods::read_global_entered_name(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_b9a0,
        crate::interface::methods::stats_menu_update_set_string(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    );
    typed_call!(super::FAMILY, 0x007a_b7c0, fn_007ab7c0(e));
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007a_b7a0, fn_007ab7a0(Ptr)),
        entry!(
            0x007a_b770,
            player_name_entry_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x007a_b7c0, fn_007ab7c0()),
        entry!(0x007a_b7e0, player_name_entry_menu_do_idle(Ptr)),
    ]
}
