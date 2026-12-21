use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `__RTDynamicCast(object, vfDelta, sourceType, targetType, isReference)`
/// (`cdecl`, five words) and the RTTI type descriptors of `TESPackageData`
/// and `TESEscortPackageData` (`.?AV<Class>@@` at +8, read from the exe).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TES_PACKAGE_DATA_TYPE: u32 = 0x0119_bdec;
const TES_ESCORT_PACKAGE_DATA_TYPE: u32 = 0x0119_be60;
/// `operator new` (`00401000`, `cdecl`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `PackageLocation::PackageLocation` (engine map, `0067f030`, `thiscall`),
/// `PackageLocation::Copy` (`0067f4d0`, `RET 8`: the other, a word),
/// `PackageLocation::Compare` (`0067f600`, `RET 4`) and
/// `PackageLocation::Save` (`0067f6c0`, `RET 4`: the chunk type).
const LOCATION_CONSTRUCT: u32 = 0x0067_f030;
const LOCATION_COPY: u32 = 0x0067_f4d0;
/// `00670b30` (`thiscall`, `RET 4`; engine map `PackageLocation::~PackageLocation`):
/// run with 1 on a location to delete it.
const LOCATION_DELETE: u32 = 0x0067_0b30;

// Typed from 0067bd30
/// `TESEscortPackageData::Copy` (Xbox PDB name in the engine map;
/// `thiscall`, `RET 4`): nothing unless `other` is a
/// `TESEscortPackageData`. The location at +4 is deleted (`00670b30` with
/// 1) and cleared; when the other has one, a new 0xc-byte location
/// (`0067f030`; null when the allocation fails) takes a copy of it
/// (`0067f4d0` with 0). Then the word at +8 is copied.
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
