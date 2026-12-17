use super::hkpagent1nmachine_agent_tracks::contact_relation;
use engine_core::prelude::*;

// Typed from 00da37d0
pub fn contact_comparison_returns_two_for_a_conflict(
    e: &mut Engine,
    this_contact: Ptr,
    other: Ptr,
    tolerance: f32,
    limit: Ptr,
    margin: f32,
) -> u32 {
    let sum = crate::native::to_float(f64::from(tolerance) + f64::from(margin));
    contact_relation(
        e,
        this_contact.addr(),
        other.addr(),
        tolerance,
        sum,
        limit.addr(),
    )
}
