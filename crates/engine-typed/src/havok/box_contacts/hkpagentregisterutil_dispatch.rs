use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;


// Typed from 00cbfc10
pub fn first_group_clears_the_flag_around_the_registrations(e: &mut Engine, dispatcher: u32) {
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::fields::write_u8_at_1e23(e, Ptr::new(dispatcher), 0u8)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_14e0,
        crate::havok::bv_tree_agent::register_agent(e, crate::word_as(dispatcher))
    );
    typed_call!(
        FAMILY,
        0x00d2_f2c0,
        crate::havok::mesh_agents::hkpmoppagent_sdk::three_entries_are_registered_with_their_types(
            e,
            Ptr::new(dispatcher)
        )
    );
    typed_call!(
        FAMILY,
        0x00d2_e6d0,
        crate::havok::hkpbvtreestreamagent::registration_for_the_types_8_and_0x12(
            e,
            Ptr::new(dispatcher)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_dc70, crate::havok::pair_sorting_helpers::support_92_registers_the_three_groups_sdk::registers_the_three_groups(e,crate::word_as(dispatcher)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_da20,
        crate::havok::bv_tree_agent3::register_agent(e, crate::word_as(dispatcher))
    );
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::fields::write_u8_at_1e23(e, Ptr::new(dispatcher), 1u8)
    );
}

// Typed from 00cbfc60
pub fn second_group_sets_the_flag_around_two_registrations(e: &mut Engine, dispatcher: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_6c60,
        crate::havok::collision_agents::hkplistagent_update_register_agent(
            e,
            crate::word_as(dispatcher)
        )
    );
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::fields::write_u8_at_1e23(e, Ptr::new(dispatcher), 0u8)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_67d0,
        crate::havok::collision_agents::update_frame_bytes_2(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_62c0,
        crate::havok::constraint_context::hkpcollectioncollectionagent3_update_register_agent3(
            e,
            crate::word_as(dispatcher)
        )
    );
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::fields::write_u8_at_1e23(e, Ptr::new(dispatcher), 1u8)
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_46b0, crate::havok::convex_list::hkpconvexlistagent_agent::registration_hands_the_three_tables_to_the_registry(e,crate::word_as(dispatcher)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_31a0,
        crate::havok::collision_agents::register_convex_list_agent(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_21e0, crate::havok::gsk_contacts::hkpheightfieldagent_utility::registration_builds_the_agent_entries_for_the_height_field_pair(e,crate::word_as(dispatcher)));
}

// Typed from 00cbfcb0
pub fn third_group_passes_the_two_extra_words_to_the_second_registration(
    e: &mut Engine,
    dispatcher: u32,
) {
    typed_call!(
        FAMILY,
        0x00d4_1fd0,
        crate::havok::collision_agents::update(e, Ptr::new(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_1f00,
        crate::havok::collision_agents::update_frame_bytes_6(
            e,
            crate::word_as(dispatcher),
            crate::word_as(0x12u32),
            crate::word_as(0x12u32)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_1710,
        crate::havok::constraint_context::update_frame_bytes_2(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_0910,
        crate::havok::collision_agents::update_frame_bytes_5(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_0130,
        crate::havok::collision_agents::update_frame_bytes_4(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_fd00,
        crate::havok::collision_agents::update_frame_bytes_3(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(crate::havok::FAMILY,0x00d3_ef70,crate::havok::island_solver::hkpspherecapsuleagent_utility::registration_adds_the_symmetric_then_the_direct_entry(e,crate::word_as(dispatcher)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_dca0, crate::havok::springs_and_storage::hkpspheretriangleagent_utility::the_other_registration_adds_the_same_entries(e,crate::word_as(dispatcher)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_cef0,
        crate::havok::constraint_context::hkpsphereboxagent_update_register_agent(
            e,
            crate::word_as(dispatcher)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_c010,
        crate::havok::capsule_capsule_agent::register_agent(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_abc0,
        crate::havok::capsule_triangle_agent::register_agent(e, crate::word_as(dispatcher))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_9840,
        crate::havok::constraint_context::update_frame_bytes(e, crate::word_as(dispatcher))
    );
    typed_call!(
        FAMILY,
        0x00d3_89f0,
        crate::havok::multi_shape::hkpmultispheretriangleagent_sdk::registration_makes_two_records(
            e, dispatcher
        )
    );
    typed_call!(
        FAMILY,
        0x00d3_77d0,
        crate::havok::multi_shape::hkpmultirayconvexagent_scene::the_registration_hands_over_two_records(e, Ptr::new(dispatcher))
    );
    typed_call!(
        FAMILY,
        0x00d2_e760,
        crate::havok::hkpbvtreestreamagent::registration_for_the_types_8_and_0x18(
            e,
            Ptr::new(dispatcher)
        )
    );
}
