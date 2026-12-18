//! Havok triangle and weapon shapes in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hknitristripsshape_dispatch;
pub mod hknitristripsshape_link;
pub mod hknitristripsshape_service;
pub mod hknormaltriangleshape_scene;
pub mod hkorienthingedbodyaction_conversion;
pub mod hkpackednitristripsshape_conversion;
pub mod hkpackednitristripsshape_dispatch;
pub mod hkpackednitristripsshape_record;
pub mod hkpackednitristripsshape_state;
pub mod hkpackednitristripsshape_strip_transforms;
pub mod scalar_havok;
pub mod support_21_a_known_body_is_not_added_state;
pub mod support_21_a_missing_array_changes_nothing_object;
pub mod support_21_a_record_copy_follows_the_chains_dispatch;
pub mod support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape_record;
pub mod support_21_adds_the_cross_product_to_the_base_contact;
pub mod support_21_constructs_a_character_controller_sweep;
pub mod support_21_copies_the_two_words_of_the_inner_object_object;
pub mod support_21_creates_the_block_and_tells_the_parent_state;
pub mod support_21_folds_the_transformed_points_and_grows_the_box_state;
pub mod support_21_nothing_happens_without_a_limit_service;
pub mod support_21_reads_the_data_size_into_a_temporary_buffer_state;
pub mod support_21_transform_strip_bounds_strip_transforms;
pub mod support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state;
pub mod weaponobject_dispatch;
pub mod weaponobject_link;
pub mod weaponobject_object;
pub mod weaponobject_strip_transforms;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c7_41e0,support_21_constructs_a_character_controller_sweep::constructs_a_character_controller(Ptr, Ptr) -> Ptr),
entry!(0x00c7_47d0,scalar_havok::update_ragdoll_state(u32, u32)),
entry!(0x00c8_84c0,weaponobject_dispatch::get_transform_recursive(u32, u32, u32)),
entry!(0x00c8_8810,weaponobject_dispatch::weapon_object_update_chain(u32)),
entry!(0x00c8_8a40,weaponobject_link::weapon_object_constrain(u32, u32, u32, u32, u32)),
entry!(0x00c8_9050,weaponobject_link::weapon_object_update_constraints(u32, u32, u32, u32)),
entry!(0x00c8_91c0,weaponobject_object::weapon_object_update_child_rb3d(u32)),
entry!(0x00c8_92c0,weaponobject_strip_transforms::weapon_object_init(u32, u32, u32, u32, u32, u32)),
entry!(0x00c8_a800,support_21_copies_the_two_words_of_the_inner_object_object::copies_the_two_words_of_the_inner_object(u32, u32)),
entry!(0x00ca_0c40,support_21_adds_the_cross_product_to_the_base_contact::adds_the_cross_product_to_the_base(Ptr, Ptr, Ptr)),
entry!(0x00ca_2ad0,support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(u32, u32, u32) -> bool),
entry!(0x00ca_35d0,hkpackednitristripsshape_conversion::hk_packed_ni_tri_strips_shape_get_next_key(Ptr, u32) -> u32),
entry!(0x00ca_35f5,hkpackednitristripsshape_strip_transforms::advance_strip_part(Ptr<HkPackedNiTriStripsData>, u32, u32) -> u32),
entry!(0x00ca_3670,hkpackednitristripsshape_record::hk_packed_ni_tri_strips_shape_get_collision_filter_info(Ptr, u32) -> u32),
entry!(0x00ca_36a0,hkpackednitristripsshape_state::the_transform_setter_copies_the_transform_and_grows_the_box_over_the_vertices(u32, u32)),
entry!(0x00ca_39f0,hkpackednitristripsshape_state::hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape(u32, u32) -> u32),
entry!(0x00ca_3b20,hkpackednitristripsshape_state::hk_packed_ni_tri_strips_shape_copy_cinfo(u32, u32)),
entry!(0x00ca_3b90,hkpackednitristripsshape_dispatch::the_shape_destructor_releases_the_data_and_ends_with_its_vtables(u32)),
entry!(0x00ca_3dc0,hkpackednitristripsshape_state::hk_packed_ni_tri_strips_data_save_binary(u32, u32)),
entry!(0x00ca_3f10,hkpackednitristripsshape_state::hk_packed_ni_tri_strips_data_load_binary(u32, u32)),
entry!(0x00ca_4120,support_21_transform_strip_bounds_strip_transforms::transform_strip_bounds(u32, u32)),
entry!(0x00ca_4280,support_21_folds_the_transformed_points_and_grows_the_box_state::folds_the_transformed_points_and_grows_the_box(Ptr, u32, f32, Ptr)),
entry!(0x00ca_4520,hknitristripsshape_dispatch::a_triangle_is_degenerate_when_two_indices_match(Ptr, u32) -> bool),
entry!(0x00ca_45b0,support_21_a_triangle_of_the_first_strip_is_scaled_into_the_shape_record::a_triangle_of_the_first_strip_is_scaled_into_the_shape(Ptr<TriStripsShape>, u32, Ptr) -> Ptr),
entry!(0x00ca_47f0,hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(u32, u32)),
entry!(0x00ca_4ac0,hknitristripsshape_service::the_next_valid_triangle_skips_degenerate_ones(Ptr, u32) -> u32),
entry!(0x00ca_4b20,hknitristripsshape_dispatch::ni_t_large_array_hk_ni_tri_strips_data_remove_all(u32)),
entry!(0x00ca_4bc0,hknitristripsshape_link::hk_ni_tri_strips_shape_hk_ni_tri_strips_shape(u32, u32) -> u32),
entry!(0x00ca_fef0,support_21_a_missing_array_changes_nothing_object::a_missing_array_changes_nothing(u32)),
entry!(0x00cb_9810,support_21_a_known_body_is_not_added_state::a_known_body_is_not_added(u32, u32, u32)),
entry!(0x00cb_d700,support_21_a_record_copy_follows_the_chains_dispatch::a_record_copy_follows_the_chains(u32, u32)),
entry!(0x00cb_d7a0,support_21_nothing_happens_without_a_limit_service::nothing_happens_without_a_limit(u32, u32)),
entry!(0x00cc_2a00,support_21_creates_the_block_and_tells_the_parent_state::creates_the_block_and_tells_the_parent(u32, u32) -> u32),
entry!(0x00cc_c2f0,support_21_reads_the_data_size_into_a_temporary_buffer_state::reads_the_data_size_into_a_temporary_buffer(u32, u32) -> u32),
entry!(0x00d2_12d0,hknormaltriangleshape_scene::hk_normal_triangle_shape_cast_ray(Ptr, Ptr, Ptr, u32) -> Ptr),
entry!(0x00d2_ad50,hkorienthingedbodyaction_conversion::hk_orient_hinged_body_action_apply_action(u32, u32)),
]
}

crate::image! {
    pub struct HkPackedNiTriStripsData / HkPackedNiTriStripsDataImage: 0x30 {
        0x0 reserved_0: [u8; 8],
        0x08 uiKeyCount: u32,
        0x0c uiVertCount: u32,
        0x10 usPartCount: u16,
        0x12 reserved_12: [u8; 2],
        0x14 paTriData: u32,
        0x18 paVertData: u32,
        0x1c reserved_1c: [u8; 8],
        0x24 paSubPartData: u32,
        0x28 reserved_28: [u8; 8],
    }
}

crate::image! {
    pub struct HkPackedNiTriStripsShape / HkPackedNiTriStripsShapeImage: 0xb0 {
        0x0 reserved_0: [u8; 20],
        0x14 m_disableWelding: u8,
        0x15 reserved_15: [u8; 107],
        0x80 fAabbScale: f32,
        0x84 spTriStripsData: Ptr<HkPackedNiTriStripsData> = u32,
        0x88 reserved_88: [u8; 24],
        0xa0 fRadius: f32,
        0xa4 reserved_a4: [u8; 12],
    }
}

crate::image! {
    pub struct TriStripsShape / TriStripsShapeImage: 0x90 {
        0x0 reserved_0: [u8; 112],
        0x70 m_scale_x: f32,
        0x74 m_scale_y: f32,
        0x78 m_scale_z: f32,
        0x7c m_scale_w: f32,
        0x80 m_radius: f32,
        0x84 reserved_84: [u8; 4],
        0x88 m_entries: Ptr = u32,
        0x8c reserved_8c: [u8; 4],
    }
}

fn quiet_bits(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

fn quiet(value: f32) -> f32 {
    f32::from_bits(quiet_bits(value.to_bits()))
}
