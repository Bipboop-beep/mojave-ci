//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct PlayerCharacter: 0xe50 {
        0x698 fEyeHeight: f32,
    }
    struct TESSound: 0x68 {
        0x44 iMin: u8,
        0x4c iAttenuation: u16,
        0x5a iReverbAttenuation: u16,
    }
}

// Typed from 0070c3b0
pub fn get_player_character_f_eye_height(e: &mut Engine, this: Ptr) -> f32 {
    e.get(this.cast(), PlayerCharacter::fEyeHeight)
}

// Typed from 0082d660
pub fn get_tes_sound_i_min(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), TESSound::iMin)
}

// Typed from 0082d680
pub fn get_tes_sound_i_attenuation(e: &mut Engine, this: Ptr) -> u16 {
    e.get(this.cast(), TESSound::iAttenuation)
}

// Typed from 0082d6c0
pub fn get_tes_sound_i_reverb_attenuation(e: &mut Engine, this: Ptr) -> u16 {
    e.get(this.cast(), TESSound::iReverbAttenuation)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_c3b0, get_player_character_f_eye_height(Ptr) -> f32),
        entry!(0x0082_d660, get_tes_sound_i_min(Ptr) -> u8),
        entry!(0x0082_d680, get_tes_sound_i_attenuation(Ptr) -> u16),
        entry!(0x0082_d6c0, get_tes_sound_i_reverb_attenuation(Ptr) -> u16),
    ]
}
