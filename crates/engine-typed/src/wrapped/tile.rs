use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, BSStringT, NiTPointerList};
use engine_core::units::platform::MEMORY_MANAGER;
use engine_core::x87::x87_quiet;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Tile::Value` (Xbox PDB), 0x14 bytes: one trait of a tile.
    pub struct TileValue: 0x14 {
        /// `eIndex` (Xbox PDB): the trait id.
        0x00 eIndex: i32,
        /// `pParent` (Xbox PDB): the owning tile.
        0x04 pParent: Ptr<Tile>,
        /// `fValue` (Xbox PDB).
        0x08 fValue: f32,
        /// `strValue` (Xbox PDB): `char *`.
        0x0C strValue: Ptr,
        /// `pActionListA` (Xbox PDB).
        0x10 pActionListA: Ptr,
    }
}

layout! {
    /// `Tile` (Xbox PDB), 0x38 bytes on PC as on the Xbox. The offsets of
    /// the fields match the PDB.
    pub struct Tile: 0x38 {
        /// `xChildren` (Xbox PDB): `NiTPointerList<Tile *>`, head pointer at
        /// +4, item count at +0xC.
        0x04 xChildren: Inline<NiTPointerList>,
        /// `xTraits` (Xbox PDB): `BSSimpleArray<Tile::Value *, 8>`, kept
        /// sorted by trait id; buffer at +0x14, size at +0x18.
        0x10 xTraits: Inline<BSSimpleArray>,
        /// `xName` (Xbox PDB): `BSStringT<char>`.
        0x20 xName: Inline<BSStringT>,
        /// `pParent` (Xbox PDB).
        0x28 pParent: Ptr<Tile>,
        /// `spModel` (Xbox PDB): `NiPointer<NiNode>`.
        0x2C spModel: Ptr,
        /// `uiFlags` (Xbox PDB): the `enumbfUpdate` bits.
        0x30 uiFlags: u32,
        /// `bNeedsNiUpdate` (Xbox PDB).
        0x34 bNeedsNiUpdate: bool,
        /// `bSpeechChallengeFailure` (Xbox PDB).
        0x35 bSpeechChallengeFailure: bool,
    }
}

/// `MemoryManager::Allocate(size)` and `Deallocate(block)` (methods of the
/// singleton at [`MEMORY_MANAGER`]).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `Tile::Value::CalculateValue(bool)` (Xbox PDB).
const VALUE_CALCULATE_VALUE: u32 = 0x00a0_9410;

/// `new`: a block from the memory manager singleton.
fn allocate(e: &mut Engine, size: u32) -> Ptr {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).ptr()
}

/// `delete`: gives a block back to the memory manager singleton.
fn deallocate(e: &mut Engine, block: u32) {
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00a0a270
/// `Tile::Value::SetFloat`: makes the value a number and has the tile update when it changed.
pub fn value_set_float(e: &mut Engine, this: Ptr<TileValue>, value: f32, flag: bool) {
    let old = e.get(this, TileValue::fValue);
    let text = e.get(this, TileValue::strValue);
    let unchanged = value == old && text.is_null();
    let changed = !unchanged;
    e.set(this, TileValue::fValue, x87_quiet(value));
    if !text.is_null() {
        deallocate(e, text.addr());
        e.set(this, TileValue::strValue, Ptr::NULL);
    }
    if flag {
        // By address, as the exe calls it: `ClearActions` is typed.
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9200,
            crate::dispatch::tile::clear_actions(e, crate::word_as(this))
        );
    }
    // By address, as the exe calls it: `CalculateValue` is overridable (and typed).
    e.call(VALUE_CALCULATE_VALUE, &args![this, u32::from(changed)]);
}

// Typed from 00a0a300
/// `Tile::Value::SetString`: makes the value a text and has the tile update when it changed.
pub fn value_set_string(e: &mut Engine, this: Ptr<TileValue>, text: Ptr, flag: bool) {
    let old = e.get(this, TileValue::strValue);
    let changed = if old.is_null() != text.is_null() {
        true
    } else if !old.is_null() {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6da0,
            crate::crt::string::strcmp(e, crate::word_as(old), crate::word_as(text))
        )
        .into_ret()
        .i32()
            != 0
    } else {
        false
    };
    if !old.is_null() {
        deallocate(e, old.addr());
        e.set(this, TileValue::strValue, Ptr::NULL);
    }
    if !text.is_null() {
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        )
        .into_ret()
        .u32();
        let copy = allocate(e, length + 1);
        e.set(this, TileValue::strValue, copy);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(
                e,
                crate::word_as(copy),
                crate::word_as(length + 1),
                crate::word_as(text)
            )
        );
    }
    e.set(this, TileValue::fValue, 0.0);
    if flag {
        // By address, as the exe calls it: `ClearActions` is typed.
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9200,
            crate::dispatch::tile::clear_actions(e, crate::word_as(this))
        );
    }
    // By address, as the exe calls it: `CalculateValue` is overridable (and typed).
    e.call(VALUE_CALCULATE_VALUE, &args![this, u32::from(changed)]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_a270, value_set_float(Ptr<TileValue>, f32, bool)),
        entry!(0x00a0_a300, value_set_string(Ptr<TileValue>, Ptr, bool)),
    ]
}
