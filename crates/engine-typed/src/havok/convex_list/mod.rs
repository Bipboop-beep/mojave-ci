//! Convex list in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpconvexlistagent_agent;
pub mod hkpconvexlistagent_forward;
pub mod hkpconvexlistagent_geometry;
pub mod hkpconvexlistagent_link;
pub mod hkpconvexlistagent_list_agents;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d3_39d0,hkpconvexlistagent_agent::hkp_convex_list_agent_static_get_closest_points(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_3b90,hkpconvexlistagent_agent::hkp_convex_list_agent_static_get_penetrations(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_3ca0,hkpconvexlistagent_link::convex_cast_forwards_only_when_the_collector_flag_is_set(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d3_3ef0,hkpconvexlistagent_agent::re_entering_multi_contact_mode_resets_the_machine(Ptr, u32)),
entry!(0x00d3_3f40,hkpconvexlistagent_list_agents::hkp_convex_list_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_46b0,hkpconvexlistagent_agent::registration_hands_the_three_tables_to_the_registry(Ptr)),
entry!(0x00d3_4810,hkpconvexlistagent_link::forwarding_cast_builds_one_or_two_collectors_and_negates_the_vector(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d3_49b0,hkpconvexlistagent_forward::cast_stubs_build_the_negated_copy_and_the_collectors_1(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d3_4b40,hkpconvexlistagent_forward::hkp_symmetric_agent_convex_list_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d3_4c10,hkpconvexlistagent_geometry::hkp_symmetric_agent_linear_cast_convex_list_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
]
}
