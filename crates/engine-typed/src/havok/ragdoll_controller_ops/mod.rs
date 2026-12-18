//! Havok ragdoll controller operations in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkragdollcontroller_dispatch;
pub mod bhkragdollcontroller_ragdoll_pose;
pub mod bhkragdollcontroller_sdk;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c7_4ed0,bhkragdollcontroller_dispatch::fills_the_record_with_defaults(Ptr) -> Ptr),
        entry!(0x00c7_57b0,bhkragdollcontroller_sdk::bhk_ragdoll_controller_get_eye_offset(Ptr, Ptr) -> bool),
        entry!(0x00c7_7460,bhkragdollcontroller_ragdoll_pose::bhk_ragdoll_controller_cast_ray(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c7_7ac0,bhkragdollcontroller_ragdoll_pose::resolve_leg_bones(Ptr, u32, u32) -> bool),
    ]
}

fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
