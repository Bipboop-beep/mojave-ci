use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cbfd20
pub fn hkp_agent_register_util_register_all_agents(e: &mut Engine, dispatcher: u32) {
    typed_call!(
        FAMILY,
        0x00d4_6410,
        crate::havok::constraint_context::invoke_second(e, Ptr::new(dispatcher))
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_5f80, crate::havok::collision_builders::hkpbvagent_agent::registration_hands_the_dispatcher_both_entries(e,crate::word_as(dispatcher)));
    typed_call!(
        FAMILY,
        0x00d4_4d50,
        crate::havok::collision_manifolds::register_sphere_agents(e, dispatcher)
    );
    typed_call!(FAMILY,0x00cb_fc10, crate::havok::box_contacts::hkpagentregisterutil_dispatch::first_group_clears_the_flag_around_the_registrations(e, dispatcher));
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::fields::write_u8_at_1e23(e, Ptr::new(dispatcher), 0u8)
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_4310, crate::havok::group_index_helpers::support_93_registers_the_two_records_sdk::registers_the_two_records(e,crate::word_as(Ptr::<()>::new(dispatcher))));
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::fields::write_u8_at_1e23(e, Ptr::new(dispatcher), 1u8)
    );
    typed_call!(FAMILY,0x00cb_fc60, crate::havok::box_contacts::hkpagentregisterutil_dispatch::second_group_sets_the_flag_around_two_registrations(e, dispatcher));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_3120, crate::havok::transform_and_triangle::hkptransformagent_scene::registration_hands_the_dispatcher_both_entries(e,crate::word_as(dispatcher)));
    typed_call!(
        FAMILY,
        0x00d4_2960,
        crate::havok::collision_agents::update_in_order(e, Ptr::new(dispatcher))
    );
    typed_call!(FAMILY,0x00cb_fcb0, crate::havok::box_contacts::hkpagentregisterutil_dispatch::third_group_passes_the_two_extra_words_to_the_second_registration(e, dispatcher));
}
