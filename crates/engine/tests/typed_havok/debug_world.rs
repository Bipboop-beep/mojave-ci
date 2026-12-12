use engine_core::prelude::*;

pub fn with_color_array(e: &mut Engine) -> u32 {
    const COLORS: u32 = 0x7c;
    const ARRAY_BYTES: u32 = 12;
    const COLOR_BYTES: u32 = 8;
    const CAPACITY: u32 = 2;
    const ROUTER_INDEX: u32 = 0x0126_8108;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    e.map(ROUTER_INDEX, 4);
    e.register(TLS_GET_VALUE, |_, _| Ret::default());
    let world = e.mem.alloc(COLORS + ARRAY_BYTES);
    let entries = e.mem.alloc(COLOR_BYTES * CAPACITY);
    let colors = world + COLORS;
    e.mem.set_u32(colors, entries);
    e.mem.set_u32(colors + 4, 0);
    e.mem.set_u32(colors + 8, CAPACITY);
    world
}
