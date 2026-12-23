//! `MagicTarget`'s base (the Xbox PDB unit `fallout/magic/magictarget`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_008229d0.rs` and
//! `run_008255a0.rs`), native: its constructor and destructor body, the scalar deleting
//! destructor of its vtable, two vtable answers (`CheckResistance`'s float compare and a 1.0),
//! and the walk that re-evaluates the conditions of its effects.
//!
//! **Threads.** Targets are updated on the main thread and read by the AI threads:
//! [`super::MAGIC`] is `Threads::Both`. **Floats.** `CheckResistance` only loads and compares its
//! argument with a `double` (no result), so the value is quieted and the compare's operands are
//! read; nothing is stored.

use engine_core::prelude::*;
use engine_core::typed::leaf;

/// `MagicTarget`'s vtable (`0107bc28`, RTTI `.?AVMagicTarget@@`).
const MAGIC_TARGET_VTABLE: u32 = 0x0107_bc28;
/// The `double` `CheckResistance` compares its argument with (`01012060`).
const COMPARED_DOUBLE: u32 = 0x0101_2060;
/// The magic target's vtable slot +8 (`GetActiveEffectList`): the first node of its effect
/// list.
const SLOT_ACTIVE_EFFECT_LIST: u32 = 0x8;

/// The forwarder body of `00822a00`: runs the projectile destructor on `this`.
fn projectile_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_de70,
        crate::magic::effect_processing::magic_projectile_destructor(e, crate::word_as(this))
    );
}

// Typed from 00822a00
/// A forwarder: hands `this` to `0081de70`, `MagicProjectile::~MagicProjectile`.
pub fn magic_projectile_destruct_forward(e: &mut Engine, this: Ptr) {
    projectile_destruct(e, this);
}

// Typed from 00822a40
/// The `MagicTarget` constructor: the vtable `0107bc28`, the dispel list at +8
/// (`0096a2d0`), and `bShowTargetStats` (+4) and `bUpdating` (+5) cleared. Returns `this`.
pub fn magic_target_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), MAGIC_TARGET_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.byte_add(8)))
    );
    e.mem.set_u8(this.addr() + 4, 0);
    e.mem.set_u8(this.addr() + 5, 0);
    this
}

// Typed from 00822a80
/// `MagicTarget`'s destructor body: the vtable, then each non-null item of the dispel list at
/// +8 (walked until a null or empty node) freed (`00401030`); then the list emptied
/// (`00470470`) and its destructor body (`0046ffb0`).
pub fn magic_target_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAGIC_TARGET_VTABLE);
    let list = this.byte_add(8);
    let mut node = list.addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(item))
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(list))
    );
}

// Typed from 008229d0
/// A scalar deleting destructor (`thiscall`, `RET 4`): the destructor `00822a00`, then
/// `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_target_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0082_2a00,
        magic_projectile_destruct_forward(e, this)
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00822a20
/// The slot +0x24 of `MagicTarget` vtables (`CheckResistance` in the Xbox PDB's slot list;
/// `thiscall`, `RET 4`): loads the float argument and compares it with the `double` at
/// `01012060` (`FLD`, `FCOMP`), keeps no result and returns with the x87 stack as it found it.
pub fn check_resistance(e: &mut Engine, _this: Ptr, value: f32) {
    let _loaded = x87_quiet(value);
    let _compared: f64 = e.global(COMPARED_DOUBLE);
}

// Typed from 00822a70
/// Unnamed (`thiscall`, `RET 0xc`, the three stack words unread): 1.0 in `ST0` (`FLD1`).
pub fn answers_one(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> f32 {
    1.0
}

// Typed from 008255a0
/// Unnamed in the engine map (`thiscall` on a magic target): walks the effect list (vtable +8)
/// and calls `008043f0` with 0.0 and 1 on every effect whose flag 0x80 (`007df210`) is set or
/// whose word at +0x44 (`008041a0`) is not null; null items are skipped. The next node is taken
/// before the call.
pub fn evaluate_effect_conditions(e: &mut Engine, this: Ptr) {
    let mut node = e
        .vcall(this.addr(), SLOT_ACTIVE_EFFECT_LIST, &args![])
        .u32();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if effect != 0
            && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_f210,
                crate::interface::stats_menu::fn_007df210(e, crate::word_as(effect))
            ))
            .bool()
                || engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0080_41a0,
                    crate::ai::actor_frame::generic_location(e, crate::word_as(effect))
                ) != 0)
        {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_43f0,
                crate::magic::active_effect::fn_008043f0(e, crate::word_as(effect), 0.0f32, true)
            );
        }
    }
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_2a00, magic_projectile_destruct_forward(Ptr)),
        entry!(0x00822a40, magic_target_construct(Ptr) -> Ptr),
        entry!(0x0082_2a80, magic_target_destruct(Ptr)),
        entry!(0x0082_29d0, magic_target_delete(Ptr, u32) -> Ptr),
        entry!(0x0082_2a20, check_resistance(Ptr, f32)),
        entry!(0x0082_2a70, answers_one(Ptr, u32, u32, u32) -> f32),
        entry!(0x0082_55a0, evaluate_effect_conditions(Ptr)),
    ]
}
