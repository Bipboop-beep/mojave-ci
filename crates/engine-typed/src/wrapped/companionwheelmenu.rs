use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CompanionWheelMenu` (Xbox PDB), a `Menu` (0x28 bytes); the PC code uses the PDB's
    /// offsets (sixteen tiles in `pTiles` from +0x28).
    pub struct CompanionWheelMenu: 0x88 {
        /// `pTiles` (Xbox PDB): `Tile*[16]`.
        0x28 pTiles: u32,
        /// `m_pRelatedCompanion` (Xbox PDB): `Actor*`.
        0x68 m_pRelatedCompanion: u32,
        /// `m_bFollowingLong` (Xbox PDB).
        0x6C m_bFollowingLong: u8,
        /// `m_bAggressiveStance` (Xbox PDB).
        0x6D m_bAggressiveStance: u8,
        /// `m_bRangedCombat` (Xbox PDB).
        0x6E m_bRangedCombat: u8,
        /// `m_bFollowing` (Xbox PDB; set when the companion is waiting).
        0x6F m_bFollowing: u8,
        /// `m_CurrentlySelectedTile` (Xbox PDB): the selected button, -1 for none.
        0x70 m_CurrentlySelectedTile: i32,
        /// `bTalkToOnClose` (Xbox PDB).
        0x74 bTalkToOnClose: u8,
        /// `m_nTimeToClearSubtitle` (Xbox PDB).
        0x78 m_nTimeToClearSubtitle: u32,
        /// `m_hCurrentReactivityBark` (Xbox PDB): a `BSSoundHandle`, 0xc bytes.
        0x7C m_hCurrentReactivityBark: u32,
    }
}
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The type descriptors given to `__RTDynamicCast`.
const TYPE_TESFORM: u32 = 0x0118_3028;
const TYPE_TESBOUNDOBJECT: u32 = 0x0118_3108;
const TYPE_ALCHEMYITEM: u32 = 0x0118_30cc;
const ACTOR_DRINK_POTION: u32 = 0x008c_1f80;
/// `0.0` and `1.0` (`double`s), the `6006` and `102` the menu's trait `0xfa7` is compared
/// with (`double`s).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
/// The `float` the use-stimpak path restores each value by (`01013974`).
const RESTORE_AMOUNT: u32 = 0x0101_3974;

/// The companion's actor-value owner (`companion + 0xa4`, 0 for no companion).
fn values_of(companion: u32) -> u32 {
    if companion == 0 {
        0
    } else {
        companion.wrapping_add(0xa4)
    }
}

/// The player's stimpak entry: the default object 0 (`GetDefaultObject(0)` cast from
/// `TESForm` to `TESBoundObject`) and the player's inventory entry for it
/// (`GetInventoryItem(object, 0)`); 0 when either is missing.
fn stimpak_entry(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::forms::FAMILY,
        0x0058_db10,
        crate::forms::bgs_default_object_manager::get_default_object(e, crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(TYPE_TESFORM),
            crate::word_as(TYPE_TESBOUNDOBJECT),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if object == 0 {
        return 0;
    }
    let player: u32 = e.global(PLAYER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6260,
        crate::cell_refs::components::tes_object_refr_get_inventory_item(
            e,
            crate::word_as(player),
            crate::word_as(object),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// An inventory entry's extra list word (`00559450`; when set, the word at
/// `006815c0` of it), 0 otherwise.
fn entry_extra(e: &mut Engine, entry: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) == 0 {
        return 0;
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    e.mem.u32(node)
}

/// Whether a body part condition (`GetBodyPartCondition(values, part, 0)`, stored as a
/// `float`) is 0.0 (ordered and equal).
fn part_crippled(e: &mut Engine, this: Ptr<CompanionWheelMenu>, part: u32) -> bool {
    let values = values_of(e.mem.u32(this.addr() + 0x68));
    let condition = typed_call!(
        crate::forms::FAMILY,
        0x0064_6800,
        crate::forms::component_queries::combat_formulas_get_body_part_condition(
            e,
            crate::word_as(values),
            crate::word_as(part),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    x87_load32(x87_store32(condition)) == zero
}

// Typed from 00756490
/// `CompanionWheelMenu::Do_UseStim`: gives the companion a stimpak of the player's when it is hurt or crippled.
pub fn companion_wheel_menu_do_use_stim(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    if e.mem.u32(base + 0x68) == 0 || e.global::<u32>(PLAYER) == 0 {
        return;
    }
    let entry = stimpak_entry(e);
    if entry == 0 {
        return;
    }
    let companion = e.mem.u32(base + 0x68);
    let health = x87_store32(
        typed_call!(
            crate::ai::FAMILY,
            0x0089_3590,
            crate::ai::actor_p3::actor_get_health_percentage(e, crate::word_as(companion))
        )
        .into_ret()
        .f64(),
    );
    let mut crippled = 0i32;
    for part in [0x1bu32, 0x1d, 0x1e, 0x1c, 0x19, 0x1a] {
        if part_crippled(e, this, part) {
            crippled += 1;
        }
    }
    let one: f64 = e.global(ONE_DOUBLE);
    let low = x87_load32(health) < one;
    if low || crippled > 0 {
        if x87_load32(health) < one {
            let extra = entry_extra(e, entry);
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let potion = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TESBOUNDOBJECT),
                    crate::word_as(TYPE_ALCHEMYITEM),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let companion = e.mem.u32(base + 0x68);
            e.call(ACTOR_DRINK_POTION, &args![companion, potion, extra, 1u32]);
        }
        let extra = entry_extra(e, entry);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let player: u32 = e.global(PLAYER);
        e.vcall(
            player,
            0x17c,
            &args![form, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
        let companion = e.mem.u32(base + 0x68);
        typed_call!(
            crate::ai::FAMILY,
            0x008c_3c40,
            crate::ai::actor_update::update_magic(
                e,
                crate::word_as(companion),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        for value in [0x1fu32, 0x1d, 0x1e, 0x1b, 0x1c, 0x1a, 0x19] {
            let amount = x87_quiet_bits(e.mem.u32(RESTORE_AMOUNT));
            let companion = e.mem.u32(base + 0x68);
            typed_call!(
                crate::ai::FAMILY,
                0x0088_b740,
                crate::ai::actor_p2_sight::restore_actor_value(
                    e,
                    crate::word_as(companion),
                    crate::word_as(value),
                    crate::word_as(amount)
                )
            );
        }
        let topic = typed_call!(
            crate::ai::FAMILY,
            0x008d_5910,
            crate::ai::process_actions::follower_barks_get_bark_topic_by_type(
                e,
                crate::word_as(0xdu32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0075_73d0,
            crate::interface::companion_wheel_menu::companion_wheel_menu_play_reactivity_bark(
                e,
                crate::word_as(this),
                crate::word_as(topic)
            )
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_59e0,
        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
            e,
            crate::word_as(entry),
            crate::word_as(1u32)
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0075_6490,
        companion_wheel_menu_do_use_stim(Ptr<CompanionWheelMenu>)
    )]
}
