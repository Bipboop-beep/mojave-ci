use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The float a game setting holds (`00403e20(setting)` gives its address).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}
const PROCESS_SLOT_GET_RUN_ONCE_PACKAGE: u32 = 0x20c;
const PROCESS_SLOT_GET_CURRENT_PACKAGE: u32 = 0x22c;
const PROCESS_SLOT_0X848: u32 = 0x848;

// ---- Combat entry, actor values, followers, spells, head tracking --------------------------

/// `MiddleHighProcess::EnterCombat` (`00916880`, 13 stack words, the byte
/// parameters passed zero-extended).
const MIDDLE_HIGH_ENTER_COMBAT: u32 = 0x0091_6880;
/// Process slots: `0x324` `GetFinishingCombatPackage`, `0x848` the armour
/// re-equip call (`(actor, 0, 0)`), `0x33c` `EnterCombat`, `0x7cc` and
/// `0x298` (`ProcessFollow`) the summon-defend fallbacks.
const PROCESS_SLOT_GET_FINISHING_COMBAT_PACKAGE: u32 = 0x324;
/// Setting copied into `fReEquipArmorTimer` by `EnterCombat`.
const RE_EQUIP_ARMOR_SETTING: u32 = 0x011c_da64;
/// Package type code (`0041ca90`) of the run-once packages `EnterCombat`
/// does not interrupt.
const PACKAGE_TYPE_NO_COMBAT: u32 = 0x10;

// Typed from 009001c0
/// `HighProcess::EnterCombat` (Xbox PDB): returns false when
/// `GetFinishingCombatPackage` (slot `0x324`) is set or the run-once package
/// (slot `0x20c`) has type code `0x10`. Otherwise, when the armour was taken
/// off to swim (+0x3a8) it calls slot `0x848(actor, 0, 0)`, clears the flag
/// and restarts `fReEquipArmorTimer` (+0x3a4) from the setting `011cda64`.
/// Then returns `MiddleHighProcess::EnterCombat` (`00916880`) with all 13
/// words (the byte-sized ones zero-extended). The word named `target` is the
/// second one; the other names only number the words.
#[allow(clippy::too_many_arguments)]
pub fn high_process_enter_combat(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    target: u32,
    flag_2: u8,
    flag_3: u8,
    word_4: u32,
    flag_5: u8,
    flag_6: u8,
    flag_7: u8,
    flag_8: u8,
    flag_9: u8,
    flag_10: u8,
    flag_11: u8,
    word_12: u32,
) -> bool {
    // The seam at its entry (`0x9001C6`, ADR-0016): JIP LN NVSE's StartCombat hook, asked with the
    // actor; an answer returns false (an actor a script disabled combat for). While the hook has
    // no user: one load.
    if e.hook_users(engine_core::extend::Hook::StartCombat) != 0
        && e.site(0x0090_01c6, &[actor]).is_some()
    {
        return false;
    }
    let base = this.addr();
    let run_once = e
        .vcall(base, PROCESS_SLOT_GET_RUN_ONCE_PACKAGE, &args![])
        .u32();
    e.vcall(base, PROCESS_SLOT_GET_CURRENT_PACKAGE, &args![]);
    let finishing = e
        .vcall(base, PROCESS_SLOT_GET_FINISHING_COMBAT_PACKAGE, &args![])
        .bool();
    if finishing
        || (run_once != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(run_once))
            )
            .into_ret()
            .u32()
                == PACKAGE_TYPE_NO_COMBAT)
    {
        return false;
    }
    if e.mem.u8(base + 0x3a8) != 0 {
        e.vcall(base, PROCESS_SLOT_0X848, &args![actor, 0u32, 0u32]);
        e.mem.set_u8(base + 0x3a8, 0);
        let timer = setting_float(e, RE_EQUIP_ARMOR_SETTING);
        e.mem.set_f32(base + 0x3a4, timer);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_6880,
        crate::ai::middle_high_process::middle_high_process_enter_combat(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(target),
            crate::word_as(u32::from(flag_2)),
            crate::word_as(u32::from(flag_3)),
            crate::word_as(word_4),
            crate::word_as(u32::from(flag_5)),
            crate::word_as(u32::from(flag_6)),
            crate::word_as(u32::from(flag_7)),
            crate::word_as(u32::from(flag_8)),
            crate::word_as(u32::from(flag_9)),
            crate::word_as(u32::from(flag_10)),
            crate::word_as(u32::from(flag_11)),
            crate::word_as(word_12)
        )
    )
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0090_01c0, high_process_enter_combat(Ptr, u32, u32, u8, u8, u32, u8, u8, u8, u8, u8, u8, u8, u32) -> bool),
    ]
}
