//! Havok resource lookup functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod containers;
pub mod resources;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e2_dfd0,containers::find_container_by_name(Ptr, u32, u32) -> u32),
        entry!(0x00e2_ebc0,containers::finish_container(Ptr, u32) -> Ptr),
        entry!(0x00e2_edb0,resources::find_resource_by_name(Ptr, u32, u32, u32) -> u32),
    ]
}
