//! Havok island partitioning functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod agents;
pub mod split;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00cb_3ee0,
            agents::remove_fixed_partner_agents(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00cb_6060,
            split::split_simulation_island(Ptr, Ptr, Ptr, Ptr)
        ),
    ]
}
