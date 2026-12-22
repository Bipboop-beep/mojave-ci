use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `ExtraDataList` (Xbox PDB): a `BaseExtraList` with its own vtable and
    /// no fields of its own.
    pub struct ExtraDataList: 0x20 {
        /// `pHead` (Xbox PDB), as in `BaseExtraList`.
        0x04 pHead: Ptr,
    }
}

pub(crate) const EXTRA_CAN_NOT_WEAR: u8 = 0x3e;

// Typed from 00418b10
/// `ExtraDataList::GetCanNotWear`: whether the list has the extra data that forbids wearing the item.
pub fn extra_data_list_get_can_not_wear(e: &mut Engine, this: Ptr<ExtraDataList>) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_fe80,
        crate::cell_refs::extra_list::has_extra_type(
            e,
            crate::word_as(this),
            crate::word_as(EXTRA_CAN_NOT_WEAR)
        )
    )
    .into_ret()
    .bool()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0041_8b10,
        extra_data_list_get_can_not_wear(Ptr<ExtraDataList>) -> bool
    )]
}
