//! Continuous monitor in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpcontinuoussimulation_monitoring;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00d0_c480,
        hkpcontinuoussimulation_monitoring::hk_ls_do_simple_collision_response(u32, u32, f32, u32)
    )]
}
