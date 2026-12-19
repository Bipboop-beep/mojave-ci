use engine_core::prelude::*;
const ABS_MASK: u32 = 0x0101_7d10;

use crate::havok::island_solver::solver_output::load_lanes;

use crate::havok::island_solver::solver_output::mulps;

use crate::havok::data_objects::sse as sse_lane;

// Typed from 00d679c0
pub fn finds_the_largest_component_and_adds_3_when_it_is_positive(
    e: &mut Engine,
    vector: Ptr,
) -> i32 {
    let lanes = load_lanes(e, vector.addr());
    let squares = mulps(lanes, lanes);
    let mask = load_lanes(e, ABS_MASK);
    let value = |lane: usize| x87_load32(squares[lane] & mask[lane]);
    let (a, b, c) = (value(0), value(1), value(2));
    // `x` is not above `y` (the `FCOM` flags C0 or C3: below, equal or unordered).
    let not_above = |x: f64, y: f64| x <= y || x.is_nan() || y.is_nan();
    let index: u32 = if not_above(b, a) {
        if not_above(c, a) {
            0
        } else {
            2
        }
    } else if not_above(c, b) {
        1
    } else {
        2
    };
    let component = e.mem.u32(vector.addr().wrapping_add(index.wrapping_mul(4)));
    if 0.0 < x87_m32(component) {
        (index + 3) as i32
    } else {
        index as i32
    }
}
