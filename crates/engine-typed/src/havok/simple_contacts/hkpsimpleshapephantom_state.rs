use crate::havok::simple_contacts::hkpsimpleshapephantom_dispatch::collision_function;
use engine_core::prelude::*;

// Typed from 00d1f520
pub fn hkp_simple_shape_phantom_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    input: u32,
) {
    let base = this.addr();
    let mut input = input;
    if input == 0 {
        let world = e.mem.u32(base + 8);
        input = e.mem.u32(world + 0x78);
    }
    let mut index = e.mem.i32(base + 0x164).wrapping_sub(1);
    let dispatcher = e.mem.u32(input);
    while index >= 0 {
        let (function, other) = collision_function(e, base, index, dispatcher, 0x9a4);
        e.call(function, &args![base + 0x10, other, input, collector]);
        if e.mem.u8(collector + 4) != 0 {
            break;
        }
        index = index.wrapping_sub(1);
    }
}
