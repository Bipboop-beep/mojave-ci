use super::shared::first_triangle_that_is_not_degenerate;
use engine_core::prelude::*;

// Typed from 00e3c3b0
pub fn starts_after_the_index(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    first_triangle_that_is_not_degenerate(e, this.addr(), index.wrapping_add(1), 0)
}
