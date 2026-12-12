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
    const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
    const TES_WORLD_SPACE: u32 = 0x88;
    const GET_WORLD_SPACE: u32 = 0x004f_d3e0;
    e.map(EXTERIOR_WORLD, 4);
    e.mem.set_u32(EXTERIOR_WORLD, 0);
    let tes = e.mem.alloc(TES_SIZE);
    grid_steps_turn_on(e);
    grid_steps_leave_pending(e, tes, OLD_WORLD, 1, 2);
    assert_eq!(grid_steps_pending(e), 1);
    e.register(GET_WORLD_SPACE, |e, args| {
        assert_eq!(grid_steps_pending(e), 0);
        grid_steps_turn_off(e);
        e.mem.u32(args[0] + TES_WORLD_SPACE).into_ret()
    });
}
