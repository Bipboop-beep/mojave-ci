use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `DestructibleObjectStage` (Xbox PDB), 0x18 bytes on the PC as well.
    pub struct DestructibleObjectStage: 0x18 {
        /// `cModelDamageStage` (Xbox PDB).
        0x00 cModelDamageStage: u8,
        /// `cHealthPercentage` (Xbox PDB): the stage applies once the
        /// object's health has fallen to this percentage.
        0x01 cHealthPercentage: u8,
        /// `cFlags` (Xbox PDB): see [`STAGE_FLAG_CAP_DAMAGE`] and the two
        /// after it.
        0x02 cFlags: u8,
        /// `iSelfDamagePerSecond` (Xbox PDB).
        0x04 iSelfDamagePerSecond: u32,
        /// `pExplosion` (Xbox PDB): `BGSExplosion*`.
        0x08 pExplosion: Ptr,
        /// `pDebris` (Xbox PDB): `BGSDebris*`.
        0x0C pDebris: Ptr,
        /// `iDebrisCount` (Xbox PDB).
        0x10 iDebrisCount: u32,
        /// `pReplacementModel` (Xbox PDB): `TESModelTextureSwap*`.
        0x14 pReplacementModel: Ptr,
    }
}

layout! {
    /// `DestructibleObjectData` (Xbox PDB), 0x14 bytes on the PC as well.
    pub struct DestructibleObjectData: 0x14 {
        /// `iHealth` (Xbox PDB): the object's total health.
        0x00 iHealth: u32,
        /// `cNumStages` (Xbox PDB).
        0x04 cNumStages: u8,
        /// `cFlags` (Xbox PDB).
        0x05 cFlags: u8,
        /// `pStagesArray` (Xbox PDB): `DestructibleObjectStage**`.
        0x08 pStagesArray: Ptr,
        /// `iReplacementModelRefCount` (Xbox PDB).
        0x0C iReplacementModelRefCount: i32,
        /// `spPreloadedReplacementModels` (Xbox PDB): `NiPointer<QueuedFile>`.
        0x10 spPreloadedReplacementModels: Ptr,
    }
}

layout! {
    /// `BGSDestructibleObjectForm` (Xbox PDB), 8 bytes: the component's
    /// vtable and its data.
    pub struct BGSDestructibleObjectForm: 0x08 {
        /// `pData` (Xbox PDB).
        0x04 pData: Ptr<DestructibleObjectData>,
    }
}

/// `double 100.0`.
pub(crate) const HUNDRED: u32 = 0x0101_7a40;
/// `float -1.0`.
pub(crate) const MINUS_ONE: u32 = 0x0101_2054;

/// The stage pointer at `index` of the data's stage array (no range check).
fn stage_at(
    e: &Engine,
    data: Ptr<DestructibleObjectData>,
    index: u32,
) -> Ptr<DestructibleObjectStage> {
    let stages = e.get(data, DestructibleObjectData::pStagesArray);
    Ptr::new(e.mem.u32(stages.addr().wrapping_add(index.wrapping_mul(4))))
}

// Typed from 00477970
/// First stage (in order) whose health percentage is below `percentage`
/// and whose explosion has a radius (`GetRadiusBSUnits`) of at least
/// `radius_limit` and a value from `006a78f0` of at least `other_limit`:
/// returns the health at which the stage begins (`percentage / 100` of the
/// total health, as `float`) and stores the explosion through `out` when
/// it is not null. Without such a stage the result is -1.0.
pub fn fn_00477970(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    percentage: u8,
    radius_limit: f32,
    other_limit: f32,
    out: Ptr,
) -> f32 {
    let mut index = 0u32;
    loop {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
            return e.global(MINUS_ONE);
        }
        let stage = stage_at(e, data, index);
        let stage_percentage = e.get(stage, DestructibleObjectStage::cHealthPercentage);
        let explosion = e.get(stage, DestructibleObjectStage::pExplosion);
        if stage_percentage < percentage && !explosion.is_null() {
            let radius = e.inline_helper().call(0x0047_7900, &args![explosion]).f32() as f64;
            if radius_limit as f64 <= radius {
                let other = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_78f0,
                    crate::pathing::navmesh_search::center_radius(e, crate::word_as(explosion))
                )
                .into_ret()
                .f32() as f64;
                if other_limit as f64 <= other {
                    let hundred: f64 = e.global(HUNDRED);
                    let data = e.get(this, BGSDestructibleObjectForm::pData);
                    let health = e.get(data, DestructibleObjectData::iHealth);
                    let value =
                        ((x87_step(stage_percentage as f64) / hundred) * health as f64).single();
                    if !out.is_null() {
                        e.mem.set_u32(out.addr(), explosion.addr());
                    }
                    return value;
                }
            }
        }
        index += 1;
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0047_7970,
        fn_00477970(Ptr<BGSDestructibleObjectForm>, u8, f32, f32, Ptr) -> f32
    )]
}
