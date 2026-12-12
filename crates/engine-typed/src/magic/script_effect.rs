//! `ScriptEffect` (the Xbox PDB unit `scripteffect`, translated in `scripteffect.rs`): the
//! constructor, its destructor and deleting destructor, `Copy`, `CopyData`, the factory,
//! `Start`, `Update` and `Finish`, the save size, the old save and load, `Revert`, and the
//! buffered save and load of the effect's `ScriptLocals`.
//!
//! **Native.** The base `ActiveEffect` methods, the script's helpers and the save buffer's
//! accessors are calls by address; the leaf family's list and word helpers are typed calls. The
//! x87 loads of a variable's `double` and of the seconds use the engine's helpers.

use super::FAMILY;
use engine_core::prelude::*;

/// `ScriptEffect`'s vtable (RTTI `.?AVScriptEffect@@`).
const SCRIPT_EFFECT_VTABLE: u32 = 0x0107_c164;
/// `pScript` and `pEffectLocals` (Xbox PDB).
const SCRIPT: u32 = 0x48;
const EFFECT_LOCALS: u32 = 0x4c;
/// `ActiveEffect` fields (Xbox PDB).
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;

/// The `ScriptLocals` deleting destructor (`0041af70`, thiscall (locals, flags)).
const LOCALS_DELETING_DESTRUCTOR: u32 = 0x0041_af70;
/// `__RTDynamicCast` (engine map), cdecl (object, offset, source type, target type, is reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptors of `ActiveEffect` and `ScriptEffect`.
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
const SCRIPT_EFFECT_TYPE: u32 = 0x011a_1490;
/// Thiscall on an `ActiveEffect`: `pTarget` (+0x24) (folded code).
const ACTIVE_EFFECT_TARGET: u32 = 0x0059_bb30;

/// The `MagicTarget` vtable slot called for the reference the script runs on (+4; no stack
/// words).
const TARGET_SLOT_REFERENCE: u32 = 0x4;
/// The `ActiveEffect` vtable slot `Copy` calls on the script_copy's source (`CopyData`).
const SLOT_COPY_DATA: u32 = 0x44;

/// The save game object (`011de45c`).
const SAVE_GAME: u32 = 0x011d_e45c;
/// The version from which the locals' size is saved as a 16-bit word.
const VERSION_SIZED_LOCALS: i32 = 0x2a;
/// `ActiveEffect::GetSaveSize` (`00804f80`), `::SaveGame` (`008050d0`), `::LoadGame`
/// (`00805330`), `::LoadGame_ov2` (`00806420`) (thiscall, one word each).
const ACTIVE_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_4f80;
/// The save game object's write (`008579b0`) and read (`008579e0`) of raw bytes (thiscall, two
/// words: address, size), and its skip (`00857bd0`, one word: a byte count added to its
/// position at +0x14).

/// The save game object's version byte, as the exe compares it (`MOVZX`, signed `CMP`).
fn save_version(e: &mut Engine) -> i32 {
    let script_save_game: u32 = e.global(SAVE_GAME);
    i32::from(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(script_save_game))
    ))
}

// Typed from 00827740
pub fn script_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_3d30,
        crate::magic::active_effect_lifetime::construct(
            e,
            crate::word_as(base),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(base, SCRIPT_EFFECT_VTABLE);
    let script = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_45e0,
        crate::magic::methods::effectitem_query_argument(e, crate::word_as(effect))
    )
    .addr();
    e.mem.set_u32(base + SCRIPT, script);
    e.mem.set_u32(base + EFFECT_LOCALS, 0);
    this
}

// Typed from 00827a40
pub fn script_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_7740,
        script_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 008277f0
pub fn script_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SCRIPT_EFFECT_VTABLE);
    let locals = e.mem.u32(base + EFFECT_LOCALS);
    if locals != 0 {
        e.call(LOCALS_DELETING_DESTRUCTOR, &args![locals, 1u32]);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_3ed0,
        crate::magic::active_effect_lifetime::destruct(e, crate::word_as(base))
    );
}

// Typed from 008277c0
pub fn script_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_77f0, script_destroy(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00827880
/// `ScriptEffect::Copy` (Xbox PDB): allocates a `ScriptEffect` (0x50 bytes), constructs it with
/// this effect's `pCaster` (+0x28), `pSpell` (+8) and `pEffect` (+0xC) (0 when the allocation
/// failed), lets this effect script_copy its data into it (vtable +0x44 on `this` with the script_copy) and
/// answers the script_copy.
pub fn script_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let script_copy = if block != 0 {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_7740,
            script_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, SLOT_COPY_DATA, &args![script_copy]);
    script_copy
}

// Typed from 00827930
pub fn script_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4090,
        crate::magic::active_effect::active_effect_copy_data(
            e,
            crate::word_as(base),
            crate::word_as(target)
        )
    );
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![target, 0u32, ACTIVE_EFFECT_TYPE, SCRIPT_EFFECT_TYPE, 0u32],
        )
        .u32();
    if cast == 0 {
        return;
    }
    let script = e.mem.u32(base + SCRIPT);
    e.mem.set_u32(cast + SCRIPT, script);
    if e.mem.u32(base + SCRIPT) == 0 || e.mem.u32(base + EFFECT_LOCALS) == 0 {
        return;
    }
    let script = e.mem.u32(base + SCRIPT);
    let locals = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_bf60,
        crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
    )
    .addr();
    e.mem.set_u32(cast + EFFECT_LOCALS, locals);
    let source = e.mem.u32(base + EFFECT_LOCALS);
    let locals = e.mem.u32(cast + EFFECT_LOCALS);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_8f40,
        crate::scripts::tesscript::fn_005a8f40(e, crate::word_as(locals), crate::word_as(source))
    );
    let source = e.mem.u32(base + EFFECT_LOCALS);
    let mut node = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, source));
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let variable = e.mem.u32(item);
        let value = x87_load64(e.mem.u64(variable + 8));
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let variable = e.mem.u32(item);
        let id = e.mem.u32(variable);
        let locals = e.mem.u32(cast + EFFECT_LOCALS);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_9290,
            crate::scripts::run::set_variable(e, crate::word_as(locals), crate::word_as(id), value)
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let source = e.mem.u32(base + EFFECT_LOCALS);
    if e.mem.u32(source + 0x10) != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let locals = e.mem.u32(cast + EFFECT_LOCALS);
        e.mem.set_u32(locals + 0x10, block);
    }
}

// Typed from 00827ac0
/// `ScriptEffect::Start` (Xbox PDB): when there is a script, makes its locals
/// (`pEffectLocals`) and runs its effect-script_start block on the target's reference (`pTarget`'s
/// vtable +4) with them.
pub fn script_start(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + SCRIPT) == 0 {
        return;
    }
    let script = e.mem.u32(base + SCRIPT);
    let locals = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_bf60,
        crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
    )
    .addr();
    e.mem.set_u32(base + EFFECT_LOCALS, locals);
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![base]).u32();
    let locals = e.mem.u32(base + EFFECT_LOCALS);
    let reference = e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32();
    let script = e.mem.u32(base + SCRIPT);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_c340,
        crate::scripts::run::run_effect_start(
            e,
            crate::word_as(script),
            crate::word_as(reference),
            crate::word_as(locals)
        )
    );
}

// Typed from 00827bd0
/// `ScriptEffect::Update` (Xbox PDB), thiscall `(seconds)`: when there is a script, runs its
/// effect-script_update block on the target's reference (`pTarget`'s vtable +4) with
/// `pEffectLocals` and the seconds (passed on through `FLD`/`FSTP`: a signalling NaN comes out
/// quiet).
pub fn script_update(e: &mut Engine, this: Ptr, seconds: u32) {
    let base = this.addr();
    if e.mem.u32(base + SCRIPT) == 0 {
        return;
    }
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![base]).u32();
    let seconds = x87_quiet_bits(seconds);
    let locals = e.mem.u32(base + EFFECT_LOCALS);
    let reference = e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32();
    let script = e.mem.u32(base + SCRIPT);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_c3c0,
        crate::scripts::run::run_effect_update(
            e,
            crate::word_as(script),
            crate::word_as(reference),
            crate::word_as(locals),
            crate::word_as(seconds)
        )
    );
}

// Typed from 00827b20
/// `ScriptEffect::Finish` (Xbox PDB): when there is a script and the save game object's byte
/// `0047c850` is clear (asked twice: run when the first answer is clear or the second set), runs
/// the script's effect-script_finish block (`005ac380`) on the target's reference (`pTarget`'s vtable
/// +4) with `pEffectLocals`; then, when there are locals, deletes them (their deleting
/// destructor with 1) and clears `pEffectLocals`.
pub fn script_finish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + SCRIPT) != 0 {
        let script_save_game: u32 = e.global(SAVE_GAME);
        let run = !engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(script_save_game))
        ) || {
            let script_save_game: u32 = e.global(SAVE_GAME);
            engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(script_save_game))
            )
        };
        if run {
            let target = e.call(ACTIVE_EFFECT_TARGET, &args![base]).u32();
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            let reference = e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32();
            let script = e.mem.u32(base + SCRIPT);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_c380,
                crate::scripts::run::run_effect_finish(
                    e,
                    crate::word_as(script),
                    crate::word_as(reference),
                    crate::word_as(locals)
                )
            );
        }
    }
    if e.mem.u32(base + EFFECT_LOCALS) != 0 {
        let locals = e.mem.u32(base + EFFECT_LOCALS);
        if locals != 0 {
            e.call(LOCALS_DELETING_DESTRUCTOR, &args![locals, 1u32]);
        }
        e.mem.set_u32(base + EFFECT_LOCALS, 0);
    }
}

// Typed from 00827c20
pub fn script_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let base = this.addr();
    let mut size = e
        .call(ACTIVE_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    if save_version(e) >= VERSION_SIZED_LOCALS {
        size = size.wrapping_add(2);
    }
    if e.mem.u32(base + EFFECT_LOCALS) != 0 {
        let locals = e.mem.u32(base + EFFECT_LOCALS);
        let locals_size = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_94f0,
            crate::scripts::tesscript::fn_005a94f0(e, crate::word_as(locals))
        );
        size = size.wrapping_add(locals_size);
    }
    size
}

// Typed from 00827ca0
pub fn script_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_50d0,
        crate::magic::active_effect::active_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.with_stack(4, |e, size| {
        e.mem.set_u16(size.addr(), 0);
        if save_version(e) >= VERSION_SIZED_LOCALS {
            if e.mem.u32(base + EFFECT_LOCALS) != 0 {
                let locals = e.mem.u32(base + EFFECT_LOCALS);
                let locals_size = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_94f0,
                    crate::scripts::tesscript::fn_005a94f0(e, crate::word_as(locals))
                );
                e.mem.set_u16(size.addr(), locals_size);
            }
            let script_save_game: u32 = e.global(SAVE_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(script_save_game),
                    crate::word_as(size),
                    2u32
                )
            );
        }
        if save_version(e) < VERSION_SIZED_LOCALS {
            e.mem.set_u16(size.addr(), 1);
        }
        if e.mem.u16(size.addr()) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_9670,
                crate::scripts::tesscript::fn_005a9670(e, crate::word_as(locals))
            );
        }
    });
}

// Typed from 00827d30
pub fn script_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5330,
        crate::magic::active_effect::active_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.with_stack(4, |e, size| {
        e.mem.set_u16(size.addr(), 0);
        if save_version(e) >= VERSION_SIZED_LOCALS {
            let script_save_game: u32 = e.global(SAVE_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(script_save_game),
                    crate::word_as(size),
                    2u32
                )
            );
        }
        if save_version(e) < VERSION_SIZED_LOCALS {
            e.mem.set_u16(size.addr(), 1);
        }
        let bytes = e.mem.u16(size.addr());
        if bytes == 0 {
            return;
        }
        if e.mem.u32(base + EFFECT_LOCALS) == 0 {
            let script = e.mem.u32(base + SCRIPT);
            let locals = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_bf60,
                crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
            )
            .addr();
            e.mem.set_u32(base + EFFECT_LOCALS, locals);
        }
        if e.mem.u32(base + EFFECT_LOCALS) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_9950,
                crate::scripts::tesscript::fn_005a9950(e, crate::word_as(locals))
            );
        } else {
            let script_save_game: u32 = e.global(SAVE_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_7bd0,
                crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                    e,
                    crate::word_as(script_save_game),
                    u32::from(bytes)
                )
            );
        }
    });
}

// Typed from 00827de0
/// `ScriptEffect::Revert` (Xbox PDB; `thiscall`, `RET 4`): the base's `004534f0` (an empty body)
/// with the same word, then, when there are locals, their script_revert (`005a9d00`).
pub fn script_revert(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(argument))
    );
    if e.mem.u32(base + EFFECT_LOCALS) != 0 {
        let locals = e.mem.u32(base + EFFECT_LOCALS);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_9d00,
            crate::scripts::tesscript::fn_005a9d00(e, crate::word_as(locals))
        );
    }
}

// Typed from 00827e10
pub fn script_save_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6230,
        crate::magic::active_effect::active_effect_save_game_ov2(
            e,
            crate::word_as(base),
            crate::word_as(buffer)
        )
    );
    let has_locals = e.mem.u32(base + EFFECT_LOCALS) != 0;
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), u8::from(has_locals));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32,
                0u32
            )
        );
        if e.mem.u8(flag.addr()) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_9db0,
                crate::scripts::tesscript::script_locals_save_game(
                    e,
                    crate::word_as(locals),
                    crate::word_as(buffer)
                )
            );
        }
    });
}

// Typed from 00827e60
pub fn script_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6420,
        crate::magic::active_effect::active_effect_load_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    e.with_stack(0x20, |e, frame| {
        let flag = frame.addr() + 0x18;
        let scratch_locals = frame.addr();
        e.mem.set_u8(flag, 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32
            )
        );
        if e.mem.u8(flag) == 0 {
            return;
        }
        if e.mem.u32(base + EFFECT_LOCALS) == 0 {
            let script = e.mem.u32(base + SCRIPT);
            let locals = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_bf60,
                crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
            )
            .addr();
            e.mem.set_u32(base + EFFECT_LOCALS, locals);
        }
        if e.mem.u32(base + EFFECT_LOCALS) != 0 {
            let locals = e.mem.u32(base + EFFECT_LOCALS);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_9f20,
                crate::scripts::tesscript::script_locals_load_game(
                    e,
                    crate::word_as(locals),
                    crate::word_as(buffer)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_8b80,
                crate::scripts::tesscript::script_locals_construct(
                    e,
                    crate::word_as(scratch_locals)
                )
            );
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_9f20,
                crate::scripts::tesscript::script_locals_load_game(
                    e,
                    crate::word_as(scratch_locals),
                    crate::word_as(buffer)
                )
            );
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_8bc0,
                crate::scripts::tesscript::fn_005a8bc0(e, crate::word_as(scratch_locals))
            );
        }
    });
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_7740, script_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_77c0, script_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_77f0, script_destroy(Ptr)),
        entry!(0x0082_7880, script_copy(Ptr) -> u32),
        entry!(0x0082_7930, script_copy_data(Ptr, u32)),
        entry!(0x0082_7a40, script_make(u32, u32, u32) -> u32),
        entry!(0x0082_7ac0, script_start(Ptr)),
        entry!(0x0082_7bd0, script_update(Ptr, u32)),
        entry!(0x0082_7b20, script_finish(Ptr)),
        entry!(0x0082_7c20, script_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_7ca0, script_save_game(Ptr, u32)),
        entry!(0x0082_7d30, script_load_game(Ptr, u32)),
        entry!(0x0082_7de0, script_revert(Ptr, u32)),
        entry!(0x0082_7e10, script_save_game_ov2(Ptr, u32)),
        entry!(0x0082_7e60, script_load_game_ov2(Ptr, u32)),
    ]
}
