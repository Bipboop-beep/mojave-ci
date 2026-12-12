//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct AnimatingText: 0x2c {
        0x28 ucAnimationTypes: u8,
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
        entry!(0x0070_00f0, get_animating_text_uc_animation_types(Ptr, u32) -> bool),
        entry!(0x0070_ecd0, interface_manager_i_modifier_keys_bit_0_set(Ptr) -> bool),
        entry!(0x0071_4d70, set_interface_manager_p_pick_ref(Ptr, u32)),
        entry!(0x0071_6ae0, get_text_entry_active(Ptr) -> u8),
        entry!(0x007a_9280, get_message_menu_entry_b_is_modal(Ptr) -> u8),
        entry!(0x007f_aef0, get_fo_rendered_menu_b_menu_rendering(Ptr) -> u8),
    ]
}
