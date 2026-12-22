use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// RTTI type descriptor of `TESForm` (`.?AVTESForm@@`).
const RTTI_TES_FORM: u32 = 0x0118_3028;
/// RTTI type descriptor of `TESImageSpaceModifier`.
const RTTI_TES_IMAGE_SPACE_MODIFIER: u32 = 0x0118_62b8;
/// Byte: the image space modifier getter returns null when it is clear.
const IMAGE_SPACE_ENABLED: u32 = 0x0118_abb1;
/// The cached modifier `005d2860` finds.
const CACHED_GET_HIT_MODIFIER: u32 = 0x011c_9700;
/// Index of the default form `005d2860` looks up.
const GET_HIT_DEFAULT_FORM_INDEX: u32 = 0x162;

// Typed from 005d2860
/// `TESImageSpaceModifier::GetGetHit`: the screen effect of being hit, looked up once. Null while the default objects
/// are not there.
pub fn tes_image_space_modifier_get_get_hit(e: &mut Engine) -> u32 {
    if e.global::<u8>(IMAGE_SPACE_ENABLED) == 0 {
        return 0;
    }
    if e.global::<u32>(CACHED_GET_HIT_MODIFIER) == 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(GET_HIT_DEFAULT_FORM_INDEX))
        )
        .into_ret()
        .u32();
        let modifier = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(RTTI_TES_FORM),
                crate::word_as(RTTI_TES_IMAGE_SPACE_MODIFIER),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        e.set_global(CACHED_GET_HIT_MODIFIER, modifier);
    }
    e.global::<u32>(CACHED_GET_HIT_MODIFIER)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005d_2860, tes_image_space_modifier_get_get_hit() -> u32)]
}
