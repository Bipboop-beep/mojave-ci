//! Native conversions for `engine-fallout-unplaced-b` Group B1 (`unplaced-b-004`..`008`, 92 functions).

use engine_core::AbiFn;

pub mod directshow;
pub mod input_rumble;
pub mod vats_camera;

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    let mut funcs = Vec::with_capacity(92);
    funcs.extend(vats_camera::funcs());
    funcs.extend(directshow::funcs());
    funcs.extend(input_rumble::funcs());
    funcs
}
