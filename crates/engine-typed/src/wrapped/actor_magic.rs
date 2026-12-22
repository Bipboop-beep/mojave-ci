use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// ---- Layout offsets used throughout (PC build)

/// The `MagicCaster` base inside an `Actor`.
const MAGIC_CASTER: u32 = 0x88;

// ---- Exe data

/// The player character singleton pointer (`thePlayer`).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// `Actor` virtuals.
const ACTOR_SLOT_0X17C: u32 = 0x17c;
const CASTER_SLOT_0X40: u32 = 0x40;

fn player(e: &Engine) -> u32 {
    e.global(PLAYER_CHARACTER)
}

/// A virtual call on the actor's magic caster base.
fn caster_vcall(e: &mut Engine, actor: u32, slot: u32, arguments: &[u32]) -> Ret {
    e.vcall(actor + MAGIC_CASTER, slot, arguments)
}

/// `MagicCaster::ReleaseCast(value)` on the actor's magic caster base.
fn release_cast(e: &mut Engine, actor: u32, value: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5870,
        crate::magic::magic_caster::magic_caster_release_cast(
            e,
            crate::word_as(actor + MAGIC_CASTER),
            crate::word_as(value)
        )
    );
}

/// The actor's virtual `+0x17c` with the ten words the use-item code always
/// passes: (item, extra, 1, 0, 0, 0, 0, 0, 1, 0).
fn finish_use(e: &mut Engine, this: Ptr, item: Ptr, extra: Ptr) {
    e.vcall(
        this.addr(),
        ACTOR_SLOT_0X17C,
        &args![item, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
}

// Typed from 008c1f80
/// `Actor::DrinkPotion`: queues the potion for the player, or drinks it at once. False only without an item.
pub fn actor_drink_potion(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    extra: Ptr,
    consume_now: bool,
) -> bool {
    if item.is_null() {
        return false;
    }
    let mut result = true;
    let effects = item.addr() + 0x30;
    if this.addr() != player(e) || consume_now {
        caster_vcall(e, this.addr(), CASTER_SLOT_0X40, &args![effects]);
        release_cast(e, this.addr(), 0);
        if this.addr() != player(e) {
            finish_use(e, this, item, extra);
        }
    } else {
        let player_ptr = player(e);
        result = typed_call!(
            crate::ai::FAMILY,
            0x0095_d0b0,
            crate::ai::player_character_p3::player_character_add_eat_drink_item(
                e,
                crate::word_as(player_ptr),
                crate::word_as(effects)
            )
        )
        .into_ret()
        .bool();
        if result {
            finish_use(e, this, item, extra);
        }
    }
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008c_1f80, actor_drink_potion(Ptr, Ptr, Ptr, bool) -> bool)]
}
