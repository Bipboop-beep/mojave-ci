use super::HkpSimulationIsland;
use engine_core::prelude::*;
const ISLAND_VTABLE: u32 = 0x010c_cf28;

const TIME_OF_DEACTIVATION_INITIAL: u32 = 0x0104_eb20;

// Typed from 00d07830
pub fn hkp_simulation_island_hkp_simulation_island(
    e: &mut Engine,
    this: Ptr<HkpSimulationIsland>,
    world: Ptr,
) -> Ptr<HkpSimulationIsland> {
    use HkpSimulationIsland as I;
    let flags = e.get(this, I::flags);
    e.set(this, I::flags, flags & 0xcc);
    e.set(this, I::m_world, world);
    e.set(this, I::vtable, ISLAND_VTABLE);
    e.set(this, I::flags2, 5);
    e.set(this, I::m_referenceCount, 1);
    e.set(this, I::m_dirtyListIndex, 0xffff);
    e.set(this, I::m_threadId, 0xffff_fff1);
    e.set(this, I::m_markCount, 0x8000);
    e.set(this, I::m_timeSinceLastHighFrequencyCheck, 0.0);
    e.set(this, I::m_timeSinceLastLowFrequencyCheck, 0.0);
    e.set(this, I::m_actions, Ptr::NULL);
    e.set(this, I::m_actionsSize, 0);
    e.set(this, I::m_actionsCapacity, 0x8000_0000);
    let initial = x87_quiet(e.global::<f32>(TIME_OF_DEACTIVATION_INITIAL));
    e.set(this, I::m_timeOfDeactivation, initial);
    e.set(this, I::m_entitiesSize, 0);
    e.set(this, I::m_entities, Ptr::new(this.addr() + 0x54));
    e.set(this, I::m_entitiesCapacity, 0x8000_0001);
    e.set(this, I::m_sectorsSize, 0);
    e.set(this, I::m_sectorsCapacity, 0x8000_0001);
    e.set(this, I::m_sectors, Ptr::new(this.addr() + 0x68));
    e.set(this, I::m_bytesUsedInLastSector, 0x200);
    let flags = e.get(this, I::flags);
    e.set(this, I::flags, flags & 0x3f);
    e.set(this, I::m_maxSizeOfSchema, 0);
    e.set(this, I::m_sizeOfSchemas, 0);
    e.set(this, I::m_numSolverResults, 0);
    e.set(this, I::m_numSolverElemTemps, 0);
    let flags = e.get(this, I::flags);
    e.set(this, I::flags, flags & 0xf3);
    e.set(this, I::m_numConstraints, 0);
    this
}
