use super::hkpcylindershape_link::settle_index_offset;
use engine_core::prelude::*;
const BASE_SHAPE_VTABLE: u32 = 0x0103_05a8;

const CYLINDER_VTABLE: u32 = 0x010d_0f1c;

const TYPE_FINAL: u32 = 2;

const TYPE_INTERIM: u32 = 0x12;

// Typed from 00d57b20
pub fn loaded_object_constructor_only_settles_the_constant_when_asked(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, BASE_SHAPE_VTABLE);
    if flag != 0 {
        e.mem.set_u32(me + 0xc, 0);
    }
    e.mem.set_u32(me + 0xc, TYPE_INTERIM);
    e.mem.set_u32(me, CYLINDER_VTABLE);
    if flag != 0 {
        settle_index_offset(e);
    }
    e.mem.set_u32(me + 0xc, TYPE_FINAL);
    this
}
