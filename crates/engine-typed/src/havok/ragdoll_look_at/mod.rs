//! Havok ragdoll look at in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkragdollcontroller_ragdoll_pose;
pub mod bhkragdollcontroller_viewer;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c7_a630,bhkragdollcontroller_viewer::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array(Ptr)),
entry!(0x00c7_a660,bhkragdollcontroller_viewer::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2(Ptr)),
entry!(0x00c7_aa60,bhkragdollcontroller_ragdoll_pose::bhk_ragdoll_controller_do_look_at_ik(Ptr, u32)),
]
}
