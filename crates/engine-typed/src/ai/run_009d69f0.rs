use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `009ca680` (unnamed): the base constructor (`ECX` only).
const BASE_CONSTRUCT_009CA680: u32 = 0x009c_a680;
/// The vtable `01091bb4` (RTTI `.?AVCombatProcedureMove@@`).
const MOVE_VTABLE: u32 = 0x0109_1bb4;
/// `0097ede0` (named `BGSWorldLocation::CheckSpace` in the engine map; a folded body): the
/// constructor of the 0x10-byte world locations at `+0x14` and `+0x24` (`ECX` only).
const LOCATION_CONSTRUCT: u32 = 0x0097_ede0;
/// `00906f60` (unnamed): stores 0.0 in the two floats at `this` (`ECX` only; the
/// timers).
const CLEAR_TWO_FLOATS: u32 = 0x0090_6f60;
/// `00633c90` (unnamed): `thiscall`, one word (`RET 4`); constructs the pointer at `+0x58`.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// `0044edb0` (named `BaseProcess::GetCurrentProcedureIndex` in the engine map; a folded
/// getter): `thiscall`; the location's word.
const LOCATION_WORD: u32 = 0x0044_edb0;
/// `0097be60` (unnamed, `combatactions.cpp`): `thiscall`, one word (`RET 4`); a `bool`.
const LOCATION_TEST: u32 = 0x0097_be60;

// Typed from 009d69f0
/// Unnamed in the engine map (`thiscall`, `RET 0xc`): the `CombatProcedureMove`
/// constructor (vtable `01091bb4`; the fields named after the Xbox PDB as
/// `combatproceduremove.rs` declares them): the base `009ca680`, `eState` 0, the two
/// locations (`+0x14` `Destination`, `+0x24` `CurrentDestination`, `0097ede0`),
/// `fTargetRadius` = `radius` (`FLD`/`FSTP`), `pTargetRef` 0, `iLocation` = `index`, the
/// timers (`+0x40`, `+0x64`, `+0x6c`, `+0x74`, `00906f60`), the look-at point (`+0x48`),
/// `bReservedSecondaryLocation` false, `spQueuedPathingRequest` (`00633c90` with 0),
/// `bHasQueuedPathingRequest` false and `iCurrentNode` -1. With a `location` both
/// destinations become its four words, `pTargetRef` its `0044edb0` word, and the radius is
/// negated when `0097be60` (with 2) says so. Returns `this`.
pub fn fn_009d69f0(e: &mut Engine, this: Ptr, location: u32, radius: f32, index: u32) -> Ptr {
    let p = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x009c_a680,
        crate::ai::lifecycle::combat_procedure_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(p, MOVE_VTABLE);
    // eState
    e.mem.set_u32(p + 0x10, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(e, crate::word_as(p + 0x14))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(e, crate::word_as(p + 0x24))
    );
    // fTargetRadius
    e.mem.set_u32(p + 0x34, x87_quiet_bits(radius.to_bits()));
    // pTargetRef
    e.mem.set_u32(p + 0x38, 0);
    // iLocation
    e.mem.set_u32(p + 0x3c, index);
    typed_call!(
        crate::ai::FAMILY,
        0x0090_6f60,
        crate::ai::lifecycle::construct_2(e, crate::word_as(p + 0x40))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x48));
    // bReservedSecondaryLocation
    e.mem.set_u8(p + 0x54, 0);
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(p + 0x58), crate::word_as(0u32))
    );
    // bHasQueuedPathingRequest, iCurrentNode
    e.mem.set_u8(p + 0x5c, 0);
    e.mem.set_u32(p + 0x60, 0xffff_ffff);
    for offset in [0x64u32, 0x6c, 0x74] {
        typed_call!(
            crate::ai::FAMILY,
            0x0090_6f60,
            crate::ai::lifecycle::construct_2(e, crate::word_as(p + offset))
        );
    }
    if location != 0 {
        let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
        let words = e.mem.bytes(source, 0x10);
        e.mem.write(p + 0x14, &words);
        let words = e.mem.bytes(p + 0x14, 0x10);
        e.mem.write(p + 0x24, &words);
        let target = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(location))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0x38, target);
        if typed_call!(
            crate::ai::FAMILY,
            0x0097_be60,
            crate::ai::methods::combatactions_get_offset(
                e,
                crate::word_as(location),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let radius = x87_load32(e.mem.u32(p + 0x34));
            e.mem.set_u32(p + 0x34, x87_store32(-radius));
        }
    }
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_69f0, fn_009d69f0(Ptr, u32, f32, u32) -> Ptr)]
}
