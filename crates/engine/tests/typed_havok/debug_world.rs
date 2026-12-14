use engine_core::prelude::*;

pub fn with_color_array(e: &mut Engine) -> u32 {
    const COLORS: u32 = 0x7c;
    const COLOR_BYTES: u32 = 8;
    const CAPACITY: u32 = 2;
    const ROUTER_INDEX: u32 = 0x0126_8108;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    e.map(ROUTER_INDEX, 4);
    e.register(TLS_GET_VALUE, |_, _| Ret::default());
    let world = e.mem.alloc(0xa0);
    let entries = e.mem.alloc(COLOR_BYTES * CAPACITY);
    let colors = world + COLORS;
    e.mem.set_u32(colors, entries);
    e.mem.set_u32(colors + 4, 0);
    e.mem.set_u32(colors + 8, CAPACITY);
    batch_queries(e, world);
    world
}

pub fn batch_queries(e: &mut Engine, world: u32) {
    const GET_WORLD: u32 = 0x0900_f094;
    const GET_WORLD_SLOT: u32 = 0x94;
    if e.mem.u32(world) == 0 {
        let table = e.mem.alloc(GET_WORLD_SLOT + 4);
        e.mem.set_u32(table + GET_WORLD_SLOT, GET_WORLD);
        e.mem.set_u32(world, table);
        let hk_world = e.mem.alloc(0x400);
        e.register_double(GET_WORLD, move |_, _| hk_world.into_ret());
    }
    e.mem.set_u32(world + 0x18, 1);
    e.mem.set_u32(world + 0x1c, 1);
    for field in [0x2c, 0x34, 0x3c, 0x44, 0x4c] {
        let entries = e.mem.alloc(16);
        e.mem.set_u32(world + field, entries);
        e.mem.set_u32(world + field + 4, 0);
    }
}
