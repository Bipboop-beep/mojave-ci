use crate::havok::rigid_body_serialization::bhkragdollconstraint_conversion::new_constraint;
use engine_core::prelude::*;

// Typed from 00cc67a0
pub fn factory_builds_the_object_or_answers_null(e: &mut Engine) -> Ptr {
    Ptr::new(new_constraint(e))
}
