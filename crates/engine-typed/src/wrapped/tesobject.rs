use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// Name comparison (0 when equal).
const COMPARE_NAMES: u32 = 0x0040_4dc0;
/// `"EditorMarker.NIF"`.
const EDITOR_MARKER_MODEL: u32 = 0x0102_9c94;

/// The global form pointer `IsMarker` compares a type 0x1c form with.
const MARKER_FORM_TYPE_1C: u32 = 0x011c_a258;
/// The fourteen globals `IsMarker` compares a type 0x20 form with.
const MARKER_FORMS_TYPE_20: [u32; 14] = [
    0x011c_a220,
    0x011c_a250,
    0x011c_a25c,
    0x011c_a260,
    0x011c_a254,
    0x011c_a224,
    0x011c_a26c,
    0x011c_a244,
    0x011c_a248,
    0x011c_a24c,
    0x011c_a230,
    0x011c_a264,
    0x011c_a228,
    0x011c_a22c,
];

// Typed from 0050f9e0
/// `TESObject::IsMarker`: whether the form is only shown in the editor.
pub fn tes_object_is_marker(e: &mut Engine, this: Ptr) -> bool {
    if this.is_null() {
        return false;
    }
    let form_type = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    match form_type {
        0x04 | 0x30 => return true,
        0x15 => {
            let model = typed_call!(
                crate::forms::FAMILY,
                0x0048_95b0,
                crate::forms::component_queries::tes_model_get_model(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if e.call(COMPARE_NAMES, &args![model, EDITOR_MARKER_MODEL])
                .u32()
                == 0
            {
                return true;
            }
        }
        0x1c => {
            if e.global::<u32>(MARKER_FORM_TYPE_1C) == this.addr() {
                return true;
            }
        }
        0x1e => {
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_9540,
                crate::forms::component_queries::tes_model_get_model_length(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                return true;
            }
        }
        0x20 => {
            for global in MARKER_FORMS_TYPE_20 {
                if e.global::<u32>(global) == this.addr() {
                    return true;
                }
            }
        }
        _ => {}
    }
    let subtype = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    (0x64..=0x77).contains(&subtype)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0050_f9e0, tes_object_is_marker(Ptr) -> bool)]
}
