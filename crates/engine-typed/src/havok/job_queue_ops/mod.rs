//! Havok job queue ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkjobqueue_object;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d0_4550,hkjobqueue_object::jumps_to_hook_a_of_the_jobs_type(Ptr, u32, Ptr, u32) -> u32),
        entry!(0x00d0_4570,hkjobqueue_object::jumps_to_hook_b_of_the_jobs_type(Ptr, u32, Ptr, u32) -> u32),
    ]
}
