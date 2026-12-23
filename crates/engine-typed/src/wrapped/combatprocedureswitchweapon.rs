use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// ---- Batch n025 ---------------------------------------------------------------------------

/// `CombatProcedureSwitchWeapon` (Xbox PDB), 0x18 bytes: the `CombatProcedure` base
/// (vtable, `pCombatController` +0x4, `eStatus` +0x8, `pFailureReason` +0xc), then
/// `pWeapon` +0x10 and `bEquipQueued` +0x14; the PC offsets are the PDB's (constructor
/// `009da720`).
const SWITCH_WEAPON: u32 = 0x10;
const SWITCH_EQUIP_QUEUED: u32 = 0x14;

// Typed from 009da7c0
/// `CombatProcedureSwitchWeapon::Update`: queues the change of weapon once, then ends when the new weapon is out.
pub fn combat_procedure_switch_weapon_update(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let controller = e.mem.u32(me + 4);
    if typed_call!(
        crate::ai::FAMILY,
        0x0098_1990,
        crate::ai::methods::combat_controller_is_fleeing(e, crate::word_as(controller))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x009c_aae0,
            crate::ai::fields::combatprocedureactivateobject_write_u32_at_8(
                e,
                crate::word_as(this)
            )
        );
        return;
    }
    let attacker = typed_call!(
        crate::ai::FAMILY,
        0x0099_6de0,
        crate::ai::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::ai::FAMILY,
        0x008a_7570,
        crate::ai::actor_steps::anim_action(e, crate::word_as(attacker))
    )
    .into_ret()
    .i32()
        != -1
    {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
    let entry = e.vcall(process, 0x148, &args![]).u32();
    let current = if entry != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
    } else {
        0
    };
    if e.mem.u8(me + SWITCH_EQUIP_QUEUED) == 0 && current != e.mem.u32(me + SWITCH_WEAPON) {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        if e.vcall(process, 0x454, &args![]).bool() {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_6840,
                crate::ai::actor_packages::set_weapon_out(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(0u32)
                )
            );
            return;
        }
        if e.mem.u32(me + SWITCH_WEAPON) != 0 {
            let mut count = 1u32;
            let weapon = e.mem.u32(me + SWITCH_WEAPON);
            if typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
            )
            .into_ret()
            .bool()
            {
                let weapon = e.mem.u32(me + SWITCH_WEAPON);
                count = typed_call!(
                    crate::ai::FAMILY,
                    0x0057_5610,
                    crate::ai::actor_core::item_count_in_container(
                        e,
                        crate::word_as(attacker),
                        crate::word_as(weapon)
                    )
                )
                .into_ret()
                .u32();
            }
            let weapon = e.mem.u32(me + SWITCH_WEAPON);
            typed_call!(
                crate::ai::FAMILY,
                0x0088_c650,
                crate::ai::actor_p2_equip::queue_equip_object(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(weapon),
                    crate::word_as(count),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        } else if e.hook_users(engine_core::extend::Hook::LockEquipment) == 0
            || e.site(0x009d_a8e3, &[attacker]).is_none()
        {
            // The seam before the unequip (`0x9DA8E3`, ADR-0016): JIP LN NVSE's LockEquipment
            // hook, asked with the attacker; an answer leaves the weapon on (an attacker whose
            // equipment a script locked). While the hook has no user: one load.
            let extra = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
            typed_call!(
                crate::ai::FAMILY,
                0x0088_c790,
                crate::ai::actor_p2_equip::queue_un_equip_object(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(current),
                    crate::word_as(extra),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_u8(me + SWITCH_EQUIP_QUEUED, 1);
        return;
    }
    if current != e.mem.u32(me + SWITCH_WEAPON) {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
    if !e.vcall(process, 0x454, &args![]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6840,
            crate::ai::actor_packages::set_weapon_out(
                e,
                crate::word_as(attacker),
                crate::word_as(1u32)
            )
        );
    }
    if current == 0
        || typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(current))
        )
        .into_ret()
        .bool()
    {
        let controller = e.mem.u32(me + 4);
        typed_call!(
            crate::ai::FAMILY,
            0x0097_ff60,
            crate::ai::combat_behavior::combat_controller_determine_power_attack_deltas(
                e,
                crate::word_as(controller)
            )
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009c_aae0,
        crate::ai::fields::combatprocedureactivateobject_write_u32_at_8(e, crate::word_as(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x009d_a7c0,
        combat_procedure_switch_weapon_update(Ptr)
    )]
}
