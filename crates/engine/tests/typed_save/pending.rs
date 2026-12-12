use engine_core::grid_steps::{
    grid_steps_leave_pending, grid_steps_pending, grid_steps_turn_off, grid_steps_turn_on,
};
use engine_core::prelude::*;

pub const CELL_QUERIES: &[u32] = &[0x005f_36f0, 0x004f_d3e0];

// The grid changed worlds after the border crossing. Both entries must look up and
// discard this pending place before starting any file work.
pub fn after_border_crossing(e: &mut Engine) {
    const TES_SIZE: u32 = 0x100;
    const OLD_WORLD: u32 = 0x6000;
    const HAVOK_WORLD: u32 = 0x0045_1010;
    let tes = e.mem.alloc(TES_SIZE);
    grid_steps_turn_on(e);
    grid_steps_leave_pending(e, tes, OLD_WORLD, 1, 2);
    assert_eq!(grid_steps_pending(e), 1);
    e.register(HAVOK_WORLD, |e, _| {
        if grid_steps_pending(e) == 0 {
            grid_steps_turn_off(e);
        }
        Ret::default()
    });
}
