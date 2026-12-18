//! Havok constraints, entities and geometry helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkdashpotaction_dispatch;
pub mod bhkdashpotaction_object;
pub mod bhkdashpotaction_sdk;
pub mod bhkdashpotaction_service;
pub mod bhkentity_group;
pub mod bhkextendedmeshshape_state;
pub mod bhkextradata_object;
pub mod bhkfixedconstraint_link;
pub mod bhkfixedconstraint_object;
pub mod bhkforcecontroller_agent;
pub mod bhkforcecontroller_link;
pub mod bhkforcecontroller_object;
pub mod bhkgenericconstraint_link;
pub mod bhkgeometryutil_sdk;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_d4f0,bhkentity_group::bhk_entity_load_binary(Ptr<BhkEntity>, u32)),
entry!(0x00c9_d530,bhkentity_group::bhk_entity_save_binary(Ptr<BhkEntity>, u32)),
entry!(0x00c9_d6b0,bhkentity_group::bhk_entity_get_viewer_strings(Ptr<BhkEntity>, u32)),
entry!(0x00cb_9320,bhkforcecontroller_agent::first_add_force_creates_a_controller_and_stores_the_scaled_vector(u32, u32, u32)),
entry!(0x00cb_94a0,bhkforcecontroller_agent::second_add_force_uses_the_other_lane_formula_and_the_limit_argument(u32, u32, f32)),
entry!(0x00cb_9650,bhkforcecontroller_link::bhk_force_controller_remove_force(u32)),
entry!(0x00cb_96c0,bhkforcecontroller_object::bhk_force_controller_create_clone(Ptr, u32) -> u32),
entry!(0x00cc_1990,bhkextradata_object::bhk_extra_data_register_streamables(Ptr, u32) -> u8),
entry!(0x00cc_1b40,bhkextradata_object::set_size_grows_by_copying_entries_and_adding_references(Ptr, u32)),
entry!(0x00cc_1cf0,bhkextradata_object::remove_all_releases_and_clears_every_entry(Ptr)),
entry!(0x00cc_1f80,bhkextradata_object::bhk_extra_data_get_viewer_strings(Ptr, u32)),
entry!(0x00cc_2120,bhkextradata_object::copy_into_clone_adds_each_entry_clone_and_restores_the_scope(Ptr, u32, u32)),
entry!(0x00cc_3a50,bhkdashpotaction_dispatch::bhk_dashpot_action_copy_cinfo(Ptr, u32)),
entry!(0x00cc_3bd0,bhkdashpotaction_object::bhk_dashpot_action_load_binary(Ptr, u32)),
entry!(0x00cc_3c50,bhkdashpotaction_sdk::bhk_dashpot_action_save_binary(Ptr, u32)),
entry!(0x00cc_3e50,bhkdashpotaction_service::bhk_dashpot_action_create_cinfo(Ptr, Ptr) -> u32),
entry!(0x00cc_3f40,bhkdashpotaction_object::bhk_dashpot_action_init(Ptr, u32)),
entry!(0x00cc_4070,bhkdashpotaction_service::bhk_dashpot_action_get_viewer_strings(Ptr, u32)),
entry!(0x00cc_7dc0,bhkfixedconstraint_link::constructor_builds_the_generic_part_then_attaches_the_holder(Ptr, u32) -> Ptr),
entry!(0x00cc_7e70,bhkfixedconstraint_link::factory_builds_a_fixed_constraint_or_nothing() -> u32),
entry!(0x00cc_7f30,bhkgenericconstraint_link::clone_fixed_data(Ptr, u32, u32) -> u32),
entry!(0x00cc_80d0,bhkfixedconstraint_link::bhk_fixed_constraint_create_clone(Ptr, u32) -> u32),
entry!(0x00cc_81c0,bhkfixedconstraint_object::bhk_fixed_constraint_fix_constraint(Ptr, f32) -> u32),
entry!(0x00cc_bd70,bhkextendedmeshshape_state::factory_builds_a_shape_or_nothing() -> u32),
entry!(0x00cc_be10,bhkextendedmeshshape_state::bhk_extended_mesh_shape_create_clone(Ptr, u32) -> u32),
entry!(0x00d5_0140,bhkgenericconstraint_link::create_data_builds_the_block_once(Ptr) -> u32),
entry!(0x00d5_01f0,bhkgenericconstraint_link::bhk_generic_constraint_create_clone(Ptr, u32) -> u32),
entry!(0x00d5_a510,bhkgeometryutil_sdk::bhk_geometry_util_compute_planes_from_vertices(Ptr, u32, Ptr)),
]
}

crate::image! {
    pub struct BhkEntity / BhkEntityImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0xc reserved_c: [u8; 8],
    }
}
