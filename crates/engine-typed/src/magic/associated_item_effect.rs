//! `AssociatedItemEffect` (the Xbox PDB unit `fallout shared/magic/associateditemeffect`,
//! translated in `associateditemeffect.rs`), native: an active effect that carries an associated
//! item, with its copy, the copy of its data, and its save, load and load-init of the item.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ActiveEffect` base methods
//! stay by address.
//!
//! **Floats.** None.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `AssociatedItemEffect` (Xbox PDB): an `ActiveEffect` (0x48 bytes) with the associated
    /// item; 0x4c bytes (the PC `Copy` allocates 0x4c).
    pub struct AssociatedItemEffect / AssociatedItemEffectImage: 0x4c {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 4],
        0x08 pSpell: u32,
        0x0c pEffect: u32,
        0x10 padding_10: [u8; 0x18],
        0x28 pCaster: u32,
        0x2c padding_2c: [u8; 0x1c],
        0x48 pAssociatedItem: u32,
    }
}

/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `ActiveEffect`'s RTTI type descriptor (`.?AVActiveEffect@@`).
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
/// `AssociatedItemEffect`'s RTTI type descriptor (`.?AVAssociatedItemEffect@@`).
const ASSOCIATED_ITEM_EFFECT_TYPE: u32 = 0x011a_0d60;
/// The `TESSaveLoadGame` pointer (`011de45c`).
const SAVE_LOAD_GAME_POINTER: u32 = 0x011d_e45c;

// Typed from 00806ca0
pub fn associated_item_effect_copy(e: &mut Engine, this: Ptr<AssociatedItemEffect>) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_6c20,
            crate::magic::effect_classes::associated_item_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(item)
            )
        )
        .addr()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 00806d50
pub fn associated_item_effect_copy_data(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    target: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_4090,
        crate::magic::active_effect::active_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(target)
        )
    );
    let cast = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                target,
                0u32,
                ACTIVE_EFFECT_TYPE,
                ASSOCIATED_ITEM_EFFECT_TYPE,
                0u32
            ],
        )
        .u32();
    if cast != 0 {
        let item = e.get(this, AssociatedItemEffect::pAssociatedItem);
        e.mem.set_u32(cast + 0x48, item);
    }
}

// Typed from 00806de0
pub fn associated_item_effect_save_game(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    argument: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_50d0,
        crate::magic::active_effect::active_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.with_stack(4, |e, id| {
        let item = e.get(this, AssociatedItemEffect::pAssociatedItem);
        let value = if item == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item))
        };
        e.mem.set_u32(id.addr(), value);
        let game = e.global::<u32>(SAVE_LOAD_GAME_POINTER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(game),
                crate::word_as(id),
                crate::word_as(4u32)
            )
        );
    });
}

// Typed from 00806e30
pub fn associated_item_effect_load_game(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    argument: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5330,
        crate::magic::active_effect::active_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.with_stack(4, |e, id| {
        let game = e.global::<u32>(SAVE_LOAD_GAME_POINTER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(game),
                crate::word_as(id),
                crate::word_as(4u32)
            )
        );
        let value = e.mem.u32(id.addr());
        e.set(this, AssociatedItemEffect::pAssociatedItem, value);
    });
}

// Typed from 00806e70
pub fn associated_item_effect_init_load_game(
    e: &mut Engine,
    this: Ptr<AssociatedItemEffect>,
    argument: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5670,
        crate::magic::active_effect::active_effect_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    let id = e.get(this, AssociatedItemEffect::pAssociatedItem);
    if id != 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        e.set(this, AssociatedItemEffect::pAssociatedItem, form);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_6ca0,
            associated_item_effect_copy(Ptr<AssociatedItemEffect>) -> u32
        ),
        entry!(
            0x0080_6d50,
            associated_item_effect_copy_data(Ptr<AssociatedItemEffect>, u32)
        ),
        entry!(
            0x0080_6de0,
            associated_item_effect_save_game(Ptr<AssociatedItemEffect>, u32)
        ),
        entry!(
            0x0080_6e30,
            associated_item_effect_load_game(Ptr<AssociatedItemEffect>, u32)
        ),
        entry!(
            0x0080_6e70,
            associated_item_effect_init_load_game(Ptr<AssociatedItemEffect>, u32)
        ),
    ]
}
