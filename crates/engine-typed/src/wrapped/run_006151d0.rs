use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// `sprintf_s` wrapper (`00406d00`, cdecl: buffer, size, format, ...).
const SPRINTF: u32 = 0x0040_6d00;
/// `"%s\n%s"` (`0104bb5c`).
const FORMAT_TWO_LINES: u32 = 0x0104_bb5c;

// Typed from 006155f0
/// Shows the reputation level message box: `"%s\n%s"`-style text
/// (`0104bb5c`) of the title (`00616710`) and the level text (`00616890`)
/// in a 0x200-byte buffer, `00718630` on the tutorial manager (at 0x4D4 of
/// `004b7210`) with 0x27, 0 and 0x1F4, then the message box (`00703f10`) with
/// the text, `006167d0`, the name at +0x18, the button setting `011cbcb0`
/// (the flag at +0x4C is 1) or `011cba30`, the callback `00615720`, 1,
/// 0x17, two zero floats, the setting `011d38b8` and 0.
pub fn fn_006155f0(e: &mut Engine, this: Ptr) {
    e.with_stack(0x200, |e, text| {
        let level_text = typed_call!(
            crate::forms::FAMILY,
            0x0061_6890,
            crate::forms::reputation::title(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let title = typed_call!(
            crate::forms::FAMILY,
            0x0061_6710,
            crate::forms::record_loaders::reputation_title(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        e.call(
            SPRINTF,
            &args![text, 0x200u32, FORMAT_TWO_LINES, title, level_text],
        );
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_8630,
            crate::interface::menu_navigation::tutorial_manager_show_message(
                e,
                crate::word_as(manager.wrapping_add(0x4d4)),
                crate::word_as(0x27u32),
                crate::word_as(0u32),
                crate::word_as(0x1f4u32)
            )
        );
        let first = e.mem.u32(this.addr() + 0x4c) == 1;
        let button_setting = if first { 0x011c_bcb0u32 } else { 0x011c_ba30 };
        let last = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_38b8u32))
        )
        .into_ret()
        .u32();
        let button = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(button_setting))
        )
        .into_ret()
        .u32();
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(this.addr() + 0x18)
            )
        )
        .into_ret()
        .u32();
        // Seam (JohnnyGuitar's `ExtraReputationIcons`, its call detours at `0x6156A2` and
        // `0x6156FB`): words: the reputation; an answer is the icon path.
        let icon = if first {
            e.site(0x0061_56a2, &[this.addr()])
        } else {
            e.site(0x0061_56fb, &[this.addr()])
        };
        let image = icon.unwrap_or_else(|| {
            typed_call!(
                crate::forms::FAMILY,
                0x0061_67d0,
                crate::forms::reputation::picture(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
        });
        e.call(
            0x0070_3f10,
            &args![
                text,
                image,
                name,
                button,
                0x0061_5720u32,
                1u32,
                0x17u32,
                0u32,
                0u32,
                last,
                0u32
            ],
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0061_55f0, fn_006155f0(Ptr))]
}
