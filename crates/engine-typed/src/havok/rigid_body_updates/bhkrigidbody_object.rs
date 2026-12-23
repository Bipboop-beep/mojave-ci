use crate::havok::rigid_body_updates::bhkrigidbody_link::construct_rigid_body;
use engine_core::prelude::*;

// Typed from 00c8ed70
pub fn constructs_an_empty_rigid_body(e: &mut Engine) -> u32 {
    construct_rigid_body(e)
}
