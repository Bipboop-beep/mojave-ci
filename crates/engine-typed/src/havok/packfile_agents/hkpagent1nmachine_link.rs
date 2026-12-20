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
    let sum = f32::from_bits(x87_store32(x87_add(
        x87_load32(tolerance.to_bits()),
        x87_m32(margin.to_bits()),
    )));
    contact_relation(
        e,
        this_contact.addr(),
        other.addr(),
        tolerance,
        sum,
        limit.addr(),
    )
}
