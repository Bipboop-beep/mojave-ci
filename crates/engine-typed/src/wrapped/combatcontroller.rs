use crate::ai::combat_decisions::action_vcall;
use crate::ai::combat_decisions::movement_vcall;
pub use crate::ai::combat_decisions::CombatController;
use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatTimer` (Xbox PDB, `LowProcess::fCombatDelayTimer`): the time
    /// the timer was started and its delay.
    pub struct CombatTimer: 0x8 {
        /// The game time at the start.
        0x00 fStartTime: f32,
        /// The delay.
        0x04 fDelay: f32,
    }
}

// Typed from 00980110
/// `CombatController::SetActionProcedure`: ends and deletes the old procedure, then starts the new one.
pub fn combat_controller_set_action_procedure(
    e: &mut Engine,
    this: Ptr<CombatController>,
    procedure: Ptr,
) {
    if !e.get(this, CombatController::pActionProcedure).is_null() {
        let old = e.get(this, CombatController::pActionProcedure);
        e.vcall(old.addr(), 0x0c, &[]);
        let old = e.get(this, CombatController::pActionProcedure);
        if !old.is_null() {
            e.vcall(old.addr(), 0x00, &args![1u32]);
        }
    }
    e.set(this, CombatController::pActionProcedure, procedure);
    action_vcall(e, this, 0x08, &args![this]);
}

// Typed from 009801b0
/// `CombatController::SetMovementProcedure`: as [`combat_controller_set_action_procedure`], for movement.
pub fn combat_controller_set_movement_procedure(
    e: &mut Engine,
    this: Ptr<CombatController>,
    procedure: Ptr,
) {
    if !e.get(this, CombatController::pMovementProcedure).is_null() {
        let old = e.get(this, CombatController::pMovementProcedure);
        e.vcall(old.addr(), 0x0c, &[]);
        let old = e.get(this, CombatController::pMovementProcedure);
        if !old.is_null() {
            e.vcall(old.addr(), 0x00, &args![1u32]);
        }
    }
    e.set(this, CombatController::pMovementProcedure, procedure);
    movement_vcall(e, this, 0x08, &args![this]);
}

// Typed from 00981520
/// Forces the combatant to sneak or stops it, when it can sneak at all.
pub fn fn_00981520(e: &mut Engine, this: Ptr<CombatController>, value: u8) {
    if e.get(this, CombatController::bAttackerCanSneak) == 0 {
        return;
    }
    if e.mem.u8(this.addr() + 0xc7) == value {
        return;
    }
    e.mem.set_u8(this.addr() + 0xc7, value);
    let mode = e.get(this, CombatController::iMoveMode);
    typed_call!(crate::ai::FAMILY, 0x0098_15f0, crate::ai::process_tasks::combatcontroller_update_b_force_sneak(e, crate::word_as(this), crate::word_as(mode)); inline);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0098_0110,
            combat_controller_set_action_procedure(Ptr<CombatController>, Ptr)
        ),
        entry!(
            0x0098_01b0,
            combat_controller_set_movement_procedure(Ptr<CombatController>, Ptr)
        ),
        entry!(0x0098_1520, fn_00981520(Ptr<CombatController>, u8)),
    ]
}
