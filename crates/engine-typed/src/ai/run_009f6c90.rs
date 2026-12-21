use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `00457fe0` (unnamed, `tes.cpp`): no words; the import at `0x00fdf060`'s answer (a time).
const CURRENT_TICKS: u32 = 0x0045_7fe0;
/// `0x428` slot object, then `007031c0` (unnamed, `interface.cpp`) and `00446390`
/// (unnamed, `modelloader.cpp`): `thiscall`; the kind the switch picks from.
const SLOT_OBJECT_007031C0: u32 = 0x0070_31c0;
const KIND_00446390: u32 = 0x0044_6390;
/// `512.0` (`0x010231a0`), `256.0` (`0x01032adc`) and `128.0` (`0x0101e704`), `float`s.
const DISTANCE_512: u32 = 0x0102_31a0;
const DISTANCE_256: u32 = 0x0103_2adc;
const DISTANCE_128: u32 = 0x0101_e704;
/// `00647b70` (unnamed): `cdecl` (a word, the level); the new word at `+8`.
const UPDATE_00647B70: u32 = 0x0064_7b70;

// Typed from 009f6d50
/// Unnamed in the engine map (`ECX` only): refreshes the record. With an actor at `+0`
/// the time at `+0xc` becomes `00457fe0`'s (kept otherwise); the points at `+0x14` and
/// `+0x20` become the positions (slot `+0x1f4`) of the objects at `+0` and `+4` (kept
/// when they are null). The actor's slot `+0x428` object (`007031c0`, `00446390`) picks
/// a level and the float at `+0x10` (the compiler's switch, cases 0 to 4: 3 and 512.0, 2
/// and 256.0, 1 and 128.0, 3 and 512.0, 3 and 256.0; otherwise level 0 and the float
/// kept); `+8` becomes `00647b70` of it and the level.
pub fn fn_009f6d50(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    let actor = e.mem.u32(p);
    let time = if actor != 0 {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
    } else {
        e.mem.u32(p + 0xc)
    };
    e.mem.set_u32(p + 0xc, time);
    let source = if e.mem.u32(p) != 0 {
        let actor = e.mem.u32(p);
        e.vcall(actor, 0x1f4, &[]).u32()
    } else {
        p + 0x14
    };
    let words = e.mem.bytes(source, 0xc);
    e.mem.write(p + 0x14, &words);
    let source = if e.mem.u32(p + 0x4) != 0 {
        let other = e.mem.u32(p + 0x4);
        e.vcall(other, 0x1f4, &[]).u32()
    } else {
        p + 0x20
    };
    let words = e.mem.bytes(source, 0xc);
    e.mem.write(p + 0x20, &words);
    let object = if e.mem.u32(p) != 0 {
        let actor = e.mem.u32(p);
        e.vcall(actor, 0x428, &[]).u32()
    } else {
        0
    };
    let record = if object != 0 {
        e.call(SLOT_OBJECT_007031C0, &args![object]).u32()
    } else {
        0
    };
    let mut level = 0u32;
    if record != 0 {
        let kind = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(record))
        )
        .into_ret()
        .u32();
        let pick = match kind {
            0 => Some((3, DISTANCE_512)),
            1 => Some((2, DISTANCE_256)),
            2 => Some((1, DISTANCE_128)),
            3 => Some((3, DISTANCE_512)),
            4 => Some((3, DISTANCE_256)),
            _ => None,
        };
        if let Some((picked, distance)) = pick {
            level = picked;
            let value = x87_quiet_bits(e.mem.u32(distance));
            e.mem.set_u32(p + 0x10, value);
        }
    }
    let word = e.mem.u32(p + 0x8);
    let updated = typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(word), crate::word_as(level))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(p + 0x8, updated);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009f_6d50, fn_009f6d50(Ptr))]
}
