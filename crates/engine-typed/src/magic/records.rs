//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct BSStringT: 0x8 {
        0x4 sLen: u16,
        0x6 sMaxLen: u16,
    }
    struct BSTempEffect: 0x18 {
        0x14 bInitialized: u8,
    }
    struct MagicHitEffect: 0x28 {
        0x1c pTarget: u32,
    }
    struct SettingCollectionMap: 0x120 {
        0x108 pHandle: Ptr,
    }
}

// Typed from 004039a0
pub fn get_bs_string_t_s_max_len(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), BSStringT::sMaxLen) as u32
}

// Typed from 00404d30
pub fn get_setting_collection_map_p_handle(e: &mut Engine, this: Ptr) -> bool {
    !e.get(this.cast(), SettingCollectionMap::pHandle).is_null()
}

// Typed from 00682810
pub fn bs_temp_effect_initialize(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), BSTempEffect::bInitialized, 1);
}

// Typed from 0081bc50
pub fn magic_hit_effect_clear_target(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), MagicHitEffect::pTarget, 0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_39c0, set_string_length(Ptr, u32)),
        entry!(0x0040_3a00, set_string_capacity(Ptr, u32)),
        entry!(0x0040_39a0, get_bs_string_t_s_max_len(Ptr) -> u32),
        entry!(0x0040_4d30, get_setting_collection_map_p_handle(Ptr) -> bool),
        entry!(0x0068_2810, bs_temp_effect_initialize(Ptr)),
        entry!(0x0081_bc50, magic_hit_effect_clear_target(Ptr)),
    ]
}

// Typed from 004039c0
/// Saturate the requested length to the guest string's 16-bit field.
pub fn set_string_length(e: &mut Engine, this: Ptr, value: u32) {
    let stored = u16::try_from(value).unwrap_or(u16::MAX);
    e.set(this.cast(), BSStringT::sLen, stored);
}

// Typed from 00403a00
/// Saturate the requested capacity to the guest string's 16-bit field.
pub fn set_string_capacity(e: &mut Engine, this: Ptr, value: u32) {
    let stored = u16::try_from(value).unwrap_or(u16::MAX);
    e.set(this.cast(), BSStringT::sMaxLen, stored);
}
