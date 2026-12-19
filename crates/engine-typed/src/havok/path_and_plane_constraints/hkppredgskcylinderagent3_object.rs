use crate::havok::path_and_plane_constraints::hkppredgskcylinderagent3_callback::replace_selected_cylinders;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d40a10
pub fn replace_cylinders_with_capsules_in_cd_bodies(
    e: &mut Engine,
    flags: Ptr,
    saved: Ptr,
    slots: Ptr,
    records: Ptr,
) {
    replace_selected_cylinders(e, flags.addr(), saved.addr(), slots.addr(), records.addr());
}
