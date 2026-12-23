use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
const TES_PACKAGE_DATA_TYPE: u32 = 0x0119_bdec;
const TES_ESCORT_PACKAGE_DATA_TYPE: u32 = 0x0119_be60;

// Typed from 0067bd30
/// `TESEscortPackageData::Copy`: nothing unless `other` is a `TESEscortPackageData`.
pub fn tes_escort_package_data_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    let cast = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            crate::word_as(0u32),
            crate::word_as(TES_PACKAGE_DATA_TYPE),
            crate::word_as(TES_ESCORT_PACKAGE_DATA_TYPE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if cast == 0 {
        return;
    }
    let base = this.addr();
    if e.mem.u32(base + 4) != 0 {
        let location = e.mem.u32(base + 4);
        if location != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0067_0b30,
                crate::forms::destroy::package_location_destructor(
                    e,
                    crate::word_as(location),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_u32(base + 4, 0);
    }
    if e.mem.u32(cast + 4) != 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
        )
        .into_ret()
        .u32();
        let location = if block != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0067_f030,
                crate::forms::lifecycle::package_location_package_location(
                    e,
                    crate::word_as(block)
                )
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(base + 4, location);
        let theirs = e.mem.u32(cast + 4);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f4d0,
            crate::forms::package_location::copy_location(
                e,
                crate::word_as(location),
                crate::word_as(theirs),
                crate::word_as(0u32)
            )
        );
    }
    let value = e.mem.u32(cast + 8);
    e.mem.set_u32(base + 8, value);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0067_bd30, tes_escort_package_data_copy(Ptr, Ptr))]
}
