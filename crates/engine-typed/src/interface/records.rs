//! Access to named record fields.

use engine_core::prelude::*;

engine_core::layout! {
    struct AnimatingText: 0x2c {
        0x08 string_trait: u32,
        0x0c visibility: u32,
        0x10 interval: u32,
        0x14 on_time: u32,
        0x18 off_time: u32,
        0x1c next_display: u32,
        0x20 next_flash: u32,
        0x24 buffer: u32,
        0x28 ucAnimationTypes: u8,
        0x29 finished: u8,
    }
    struct FORenderedMenu: 0xd8 {
        0xb9 bMenuRendering: u8,
    }
    struct InterfaceManager: 0x580 {
        0xf0 pPickRef: u32,
        0x14c iModifierKeys: i32,
    }
    struct MessageMenuEntry: 0x50 {
        0x38 bIsModal: u8,
    }
    struct TextEntry: 0x24 {
        0x21 active: u8,
    }
}

// Typed from 007000f0
pub fn get_animating_text_uc_animation_types(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    u32::from(e.get(this.cast(), AnimatingText::ucAnimationTypes)) & mask != 0
}

// Typed from 0070ecd0
pub fn interface_manager_i_modifier_keys_bit_0_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: i32 = 1;
    e.get(this.cast(), InterfaceManager::iModifierKeys) & MASK != 0
}

// Typed from 00714d70
pub fn set_interface_manager_p_pick_ref(e: &mut Engine, this: Ptr, reference: u32) {
    e.set(this.cast(), InterfaceManager::pPickRef, reference);
}

// Typed from 00716ae0
pub fn get_text_entry_active(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), TextEntry::active)
}

// Typed from 007a9280
pub fn get_message_menu_entry_b_is_modal(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), MessageMenuEntry::bIsModal)
}

// Typed from 007faef0
pub fn get_fo_rendered_menu_b_menu_rendering(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), FORenderedMenu::bMenuRendering)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_fe10, reset_animation(Ptr)),
        entry!(0x006f_fe80, connect_animation(Ptr, u32, u32)),
        entry!(0x0071_1e00,controls_bit_three(Ptr)->u32),
        entry!(0x0071_7e30,dump_texture_packer(Ptr)->engine_core::Ret),
        entry!(0x0075_9330,construct_text_data(Ptr,u32,u32,u32,u32,u32)->Ptr),
        entry!(0x006f_fea0, update_text(Ptr)),
        entry!(0x0070_00f0, get_animating_text_uc_animation_types(Ptr, u32) -> bool),
        entry!(0x0070_ecd0, interface_manager_i_modifier_keys_bit_0_set(Ptr) -> bool),
        entry!(0x0071_4d70, set_interface_manager_p_pick_ref(Ptr, u32)),
        entry!(0x0071_6ae0, get_text_entry_active(Ptr) -> u8),
        entry!(0x007a_9280, get_message_menu_entry_b_is_modal(Ptr) -> u8),
        entry!(0x007f_aef0, get_fo_rendered_menu_b_menu_rendering(Ptr) -> u8),
    ]
}
fn ticks(e: &mut Engine) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
}

fn remaining(e: &mut Engine, text: Ptr, shown: u32) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, text)
    )
    .wrapping_sub(shown)
}

fn reveal(e: &mut Engine, text: Ptr<AnimatingText>) {
    let raw = text.cast();
    super::components::component_show_tiles(e, raw);
    let buffer = e.get(text, AnimatingText::buffer);
    if e.get(text, AnimatingText::string_trait) == 0
        || buffer == 0
        || !typed_call!(
            super::FAMILY,
            0x0070_0270,
            super::interface_ranges::fn_00700270(e, raw, buffer)
        )
    {
        e.set(text, AnimatingText::finished, 1);
        return;
    }
    let buffer = e.get(text, AnimatingText::buffer);
    let shown = typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, buffer)
    );
    let mut count = if e.get(text, AnimatingText::next_display) == 0 {
        1
    } else {
        let elapsed = ticks(e).wrapping_sub(e.get(text, AnimatingText::next_display));
        elapsed / e.get(text, AnimatingText::interval) + 1
    };
    // Exact fits finish on the next update. The length is sampled again on overflow.
    if count > remaining(e, raw, shown) {
        count = remaining(e, raw, shown);
        e.set(text, AnimatingText::finished, 1);
    }
    let source = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, raw));
    let buffer = e.get(text, AnimatingText::buffer);
    let dest = Ptr::new(buffer.wrapping_add(shown));
    let source = Ptr::new(source.wrapping_add(shown));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, dest, source, count)
    );
    let tile = e.get(text, AnimatingText::string_trait);
    let buffer = e.get(text, AnimatingText::buffer);
    e.call(0x00a0_a300, &args![tile, buffer, 1u32]);
}

// Typed from 006ffea0
pub fn update_text(e: &mut Engine, raw: Ptr) {
    let text = raw.cast::<AnimatingText>();
    if typed_call!(
        super::FAMILY,
        0x0070_00b0,
        super::operations::animatingtext_test(e, raw)
    ) && ticks(e) >= e.get(text, AnimatingText::next_display)
        && e.get(text, AnimatingText::finished) == 0
    {
        reveal(e, text);
        let due = ticks(e).wrapping_add(e.get(text, AnimatingText::interval));
        e.set(text, AnimatingText::next_display, due);
    }
    if typed_call!(
        super::FAMILY,
        0x0070_00d0,
        super::operations::animatingtext_test_argument(e, raw)
    ) && ticks(e) >= e.get(text, AnimatingText::next_flash)
    {
        let vis = e.get(text, AnimatingText::visibility);
        let one = e.global::<f64>(0x0101_2070);
        let (value, duration) = if x87_load32(e.mem.u32(vis.wrapping_add(8))) == one {
            (0.0, AnimatingText::off_time)
        } else {
            (1.0, AnimatingText::on_time)
        };
        super::components::component_set_float(e, vis, value);
        let due = ticks(e).wrapping_add(e.get(text, duration));
        e.set(text, AnimatingText::next_flash, due);
    }
}

// Typed from 006ffe10
pub fn reset_animation(e: &mut Engine, text: Ptr) {
    engine_core::typed_call!(super::FAMILY,0x006f_fe80,connect_animation(e,text,0u32,0u32); inline);
    let record = text.cast::<AnimatingText>();
    for (offset, field) in [
        (0, AnimatingText::interval),
        (4, AnimatingText::on_time),
        (8, AnimatingText::off_time),
    ] {
        let value = e.mem.u32(0x0119_f278 + offset);
        e.set(record, field, value);
    }
    e.set(record, AnimatingText::next_flash, 0);
    e.set(record, AnimatingText::next_display, 0);
    e.set(record, AnimatingText::buffer, 0);
    e.set(record, AnimatingText::ucAnimationTypes, 1);
    e.set(record, AnimatingText::finished, 0);
}

// Typed from 006ffe80
pub fn connect_animation(e: &mut Engine, text: Ptr, string_trait: u32, visibility: u32) {
    let record = text.cast::<AnimatingText>();
    e.set(record, AnimatingText::string_trait, string_trait);
    e.set(record, AnimatingText::visibility, visibility);
}

// Typed from 00711e00
pub fn controls_bit_three(e: &mut Engine, controls: Ptr) -> u32 {
    u32::from(e.mem.u32(controls.addr() + 4) & 8 != 0)
}

// Typed from 00717e30
pub fn dump_texture_packer(e: &mut Engine, manager: Ptr) -> engine_core::Ret {
    let packer = e
        .call(0x0071_7e50, &engine_core::args![manager.addr() + 0x178])
        .u32();
    engine_core::typed_call!(super::FAMILY,0x0070_0350,super::packing::dump_info(e,Ptr::new(packer)); registers packer)
}

// Typed from 00759330
pub fn construct_text_data(
    e: &mut Engine,
    record: Ptr,
    width: u32,
    height: u32,
    first: u32,
    last: u32,
    separator: u32,
) -> Ptr {
    use crate::dispatch::text_layout::TextData;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, record)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(record.addr() + 0x20))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(e, record.addr(), 0x0101_1584u32)
    );
    let data = record.cast::<TextData>();
    e.set(data, TextData::iWidth, width as i32);
    e.set(data, TextData::iHeight, height as i32);
    e.set(data, TextData::iLineStart, first as i32);
    e.set(data, TextData::iLineEnd, last as i32);
    e.set(data, TextData::iCharCount, 0);
    e.set(data, TextData::cLineSep, separator as u8);
    record
}
