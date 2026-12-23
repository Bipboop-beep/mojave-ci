//! `DebugTextTexture::IsMenuTexture` (`0071dca0`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

/// The text `"\menus"` (`0106fe88`).
const TEXT_MENUS: u32 = 0x0106_fe88;

// Typed from 0071dca0
/// `DebugTextTexture::IsMenuTexture`: whether a backslash in the texture's name starts `\menus`.
/// The name is asked for twice.
pub fn debug_text_texture_is_menu_texture(e: &mut Engine, _this: Ptr, texture: u32) -> u8 {
    let mut found = 0;
    if texture == 0 {
        return found;
    }
    let object = e.vcall(texture, 0x9c, &[]).u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(object))
    )
    .into_ret()
    .u32()
        == 0
    {
        return found;
    }
    let object = e.vcall(texture, 0x9c, &[]).u32();
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    let mut at = typed_call!(
        crate::crt::FAMILY,
        0x00ec_7690,
        crate::crt::string::strchr(e, crate::word_as(name), crate::word_as(0x5cu32))
    )
    .into_ret()
    .u32();
    while at != 0 {
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ec0,
            crate::crt::string::strnicmp(
                e,
                crate::word_as(at),
                crate::word_as(TEXT_MENUS),
                crate::word_as(6u32)
            )
        )
        .into_ret()
        .u32()
            == 0
        {
            found = 1;
            at = 0;
        } else {
            at = typed_call!(
                crate::crt::FAMILY,
                0x00ec_7690,
                crate::crt::string::strchr(
                    e,
                    crate::word_as(at.wrapping_add(1)),
                    crate::word_as(0x5cu32)
                )
            )
            .into_ret()
            .u32();
        }
    }
    found
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0071_dca0, debug_text_texture_is_menu_texture(Ptr, u32) -> u8)]
}
