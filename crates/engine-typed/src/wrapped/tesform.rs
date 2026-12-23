use engine_core::prelude::*;
use engine_core::types::TESForm;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Editor ID to form map (pointer).
const EDITOR_ID_MAP: u32 = 0x011c_54c8;

// Typed from 00483a00
/// `TESForm::GetFormByEditorID`: the form with this editor ID, or null.
pub fn tes_form_get_form_by_editor_id(e: &mut Engine, editor_id: Ptr) -> Ptr<TESForm> {
    if editor_id.is_null() || e.mem.i8(editor_id.addr()) == 0 {
        return Ptr::NULL;
    }
    let map = e.global::<u32>(EDITOR_ID_MAP);
    if map == 0 {
        return Ptr::NULL;
    }
    e.with_stack(4, |e, result| {
        e.mem.set_u32(result.addr(), 0);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(editor_id),
                crate::word_as(result)
            )
        )
        .into_ret()
        .bool()
        {
            Ptr::new(e.mem.u32(result.addr()))
        } else {
            Ptr::NULL
        }
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0048_3a00, tes_form_get_form_by_editor_id(Ptr) -> Ptr<TESForm>)]
}
