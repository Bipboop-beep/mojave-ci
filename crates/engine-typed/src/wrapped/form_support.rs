use engine_core::prelude::*;
use engine_core::types::TESForm;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 004f15a0
/// Sets the form's type and gives the form back.
pub fn set_form_type(e: &mut Engine, this: Ptr<TESForm>, kind: u8) -> Ptr<TESForm> {
    e.set(this, TESForm::cFormType, kind);
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x004f_15a0,
        set_form_type(Ptr<TESForm>, u8) -> Ptr<TESForm>
    )]
}
