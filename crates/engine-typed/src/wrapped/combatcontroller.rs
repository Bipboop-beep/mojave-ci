use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, NiPoint3};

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

layout! {
    /// `CombatController` (Xbox PDB), 0x188 bytes on PC. Field names from the
    /// Xbox PDB, offsets 0x10 lower than the PDB's (see the module notes).
    pub struct CombatController: 0x188 {
        /// `pCombatGroup` (Xbox PDB): `CombatGroup*`.
        0x80 pCombatGroup: Ptr,
        /// `pActionProcedure` (Xbox PDB): `CombatProcedure*`.
        0x84 pActionProcedure: Ptr,
        /// `pMovementProcedure` (Xbox PDB): `CombatProcedure*`.
        0x88 pMovementProcedure: Ptr,
        /// `BackgroundProcedures` (Xbox PDB):
        /// `BSSimpleArray<CombatProcedure *, 1024>`.
        0x8c BackgroundProcedures: Inline<BSSimpleArray>,
        /// `pCombatState` (Xbox PDB): `CombatState*`.
        0x9c pCombatState: Ptr,
        /// `pCombatPlan` (Xbox PDB): `CombatPlan*`.
        0xa0 pCombatPlan: Ptr,
        /// `pCombatPlannerData` (Xbox PDB): `CombatPlannerData*`.
        0xa4 pCombatPlannerData: Ptr,
        /// `pCurrentAction` (Xbox PDB): `CombatAction*`.
        0xa8 pCurrentAction: Ptr,
        /// `pCurrentGoal` (Xbox PDB): `CombatGoal*`.
        0xac pCurrentGoal: Ptr,
        /// `iCurrentActionValue` (Xbox PDB).
        0xb0 iCurrentActionValue: i32,
        /// `PlanTimer` (Xbox PDB): a `CombatTimer`.
        0xb4 PlanTimer: Inline<CombatTimer>,
        /// `pAttacker` (Xbox PDB): `Actor*`.
        0xbc pAttacker: Ptr,
        /// `pTarget` (Xbox PDB): `Actor*`.
        0xc0 pTarget: Ptr,
        /// `bForceCombat` (Xbox PDB).
        0xc4 bForceCombat: bool,
        /// `bUpdatedDetection` (Xbox PDB).
        0xc5 bUpdatedDetection: bool,
        /// `cUseIronSights` (Xbox PDB): a signed byte, -1 after construction.
        0xc6 cUseIronSights: i8,
        /// `bForceSneak` (Xbox PDB).
        0xc7 bForceSneak: bool,
        /// `iMoveMode` (Xbox PDB).
        0xc8 iMoveMode: u32,
        /// `fAttackerHeight` (Xbox PDB).
        0xcc fAttackerHeight: f32,
        /// `fAttackerSneakHeight` (Xbox PDB).
        0xd0 fAttackerSneakHeight: f32,
        /// `bAttackerCanSneak` (Xbox PDB): the byte `008eea60` returns.
        0xd4 bAttackerCanSneak: u8,
        /// `bAttackerCanMove` (Xbox PDB).
        0xd5 bAttackerCanMove: bool,
        /// `fWalkSpeedMult` (Xbox PDB).
        0xd8 fWalkSpeedMult: f32,
        /// `fRunSpeedMult` (Xbox PDB).
        0xdc fRunSpeedMult: f32,
        /// `fCombatPosition` (Xbox PDB).
        0xe0 fCombatPosition: f32,
        /// `bFirstUpdate` (Xbox PDB): set once the attacker information
        /// has been initialised (`0097d990`).
        0xe4 bFirstUpdate: bool,
        /// `spDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0xe8 spDebugGeometry: Ptr,
        /// `spCellDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0xec spCellDebugGeometry: Ptr,
        /// `pCurrentWeapon` (Xbox PDB): `TESObjectWEAP*`.
        0xf0 pCurrentWeapon: Ptr,
        /// `pCurrentCombatStyle` (Xbox PDB): `TESCombatStyle*`.
        0xf4 pCurrentCombatStyle: Ptr,
        /// `bDestructing` (Xbox PDB).
        0xf8 bDestructing: bool,
        /// `bDeterminedPowerAttackDeltas` (Xbox PDB).
        0xf9 bDeterminedPowerAttackDeltas: bool,
        /// `fPowerAttackRanges` (Xbox PDB): five floats.
        0xfc fPowerAttackRanges: f32,
        /// `fPowerAttackHitTimes` (Xbox PDB): five floats.
        0x110 fPowerAttackHitTimes: f32,
        /// `bHasForwardAttacks` (Xbox PDB).
        0x124 bHasForwardAttacks: bool,
        /// `bStopCombat` (Xbox PDB).
        0x125 bStopCombat: bool,
        /// `bStoppingCombat` (Xbox PDB).
        0x126 bStoppingCombat: bool,
        /// `LookAtTarget` (Xbox PDB): two `NiPoint3`.
        0x128 LookAtTarget: Inline<NiPoint3>,
        /// `cLookAtTargetPriority` (Xbox PDB): two bytes.
        0x140 cLookAtTargetPriority: u8,
        /// `cIgnoreLookAtTarget` (Xbox PDB).
        0x142 cIgnoreLookAtTarget: u8,
        /// `eLowState` (Xbox PDB).
        0x144 eLowState: u32,
        /// `fLowMovementDelta` (Xbox PDB).
        0x148 fLowMovementDelta: f32,
        /// `FailedCombatProcedures` (Xbox PDB): 0x3c bytes.
        0x14c FailedCombatProcedures: u32,
    }
}

/// Calls vtable slot `slot` with `words` on the action procedure, when set.
fn action_vcall(e: &mut Engine, this: Ptr<CombatController>, slot: u32, words: &[u32]) {
    if !e.get(this, CombatController::pActionProcedure).is_null() {
        let procedure = e.get(this, CombatController::pActionProcedure);
        e.vcall(procedure.addr(), slot, words);
    }
}

/// Calls vtable slot `slot` with `words` on the movement procedure, when
/// set.
fn movement_vcall(e: &mut Engine, this: Ptr<CombatController>, slot: u32, words: &[u32]) {
    if !e.get(this, CombatController::pMovementProcedure).is_null() {
        let procedure = e.get(this, CombatController::pMovementProcedure);
        e.vcall(procedure.addr(), slot, words);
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
