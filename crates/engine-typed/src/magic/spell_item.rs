use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


// Typed from 0040e280
/// Unnamed in the engine map (`thiscall`): the chunk tag `0x54495053`
/// (`"SPIT"`).
pub fn fn_0040e280(e: &mut Engine, this: Ptr) -> u32 {
    let _ = (e, this);
    0x5449_5053
}
/// `__RTDynamicCast` (CRT), cdecl, and the type descriptors of `MagicItem`
/// and `SpellItem`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
/// The `MagicItem` virtual slot +0x18: a word (the spell type; `GetCost`
/// treats 2 and 3 apart).
const SLOT_MAGIC_ITEM_TYPE: u32 = 0x18;
/// Thiscall: the word at +0x38 (`iCostOverride`) and at +0x3c
/// (`eLevelOverride`) (folded code).
const WORD_AT_38: u32 = 0x009e_32d0;
const WORD_AT_3C: u32 = 0x0063_9b40;

/// `other` (a `MagicItem`) as a `SpellItem` (`__RTDynamicCast`), or 0.
fn as_spell_item(e: &mut Engine, other: u32) -> u32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_43fb, crate::crt::rtti::rt_dyn_cast(e, crate::word_as(other), crate::word_as(0u32), crate::word_as(TYPE_MAGIC_ITEM), crate::word_as(TYPE_SPELL_ITEM), crate::word_as(0u32))).into_ret().u32()
}

// Typed from 0040e3c0
/// Unnamed in the engine map (`thiscall` on the `MagicItem` base at +0x18,
/// `RET 4`): whether `other` (a `MagicItem`) differs from this spell: true
/// when it is not a `SpellItem`, or when its spell type (the `MagicItem`
/// virtual slot +0x18), cost override (+0x38), level override (+0x3c; each
/// `other`'s first) or flags byte (+0x40) differs from this spell's.
pub fn fn_0040e3c0(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let other = as_spell_item(e, other);
    if other == 0 {
        return true;
    }
    let theirs = e
        .vcall(other.wrapping_add(0x18), SLOT_MAGIC_ITEM_TYPE, &args![])
        .u32();
    let ours = e.vcall(this.addr(), SLOT_MAGIC_ITEM_TYPE, &args![]).u32();
    if theirs != ours {
        return true;
    }
    let form = this.addr().wrapping_sub(0x18);
    for getter in [WORD_AT_38, WORD_AT_3C] {
        let theirs = e.call(getter, &args![other]).u32();
        let ours = e.call(getter, &args![form]).u32();
        if theirs != ours {
            return true;
        }
    }
    e.mem.u8(other + 0x40) != e.mem.u8(this.addr() + 0x28)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_e280, fn_0040e280(Ptr) -> u32),
        entry!(0x0040_e3c0, fn_0040e3c0(Ptr, u32) -> bool),
    ]
}
