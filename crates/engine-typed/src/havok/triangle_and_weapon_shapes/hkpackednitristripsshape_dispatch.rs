use engine_core::prelude::*;
const BASE_ENDED_VTABLE: u32 = 0x010c_6fb0;

const CONTAINER_VTABLE: u32 = 0x010c_753c;

const SHAPE_ENDED_VTABLE: u32 = 0x0102_e388;

const SHAPE_VTABLE: u32 = 0x010c_755c;

fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ca3b90
pub fn the_shape_destructor_releases_the_data_and_ends_with_its_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, SHAPE_VTABLE);
    e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
    let data = e.mem.u32(this + 0x84);
    if data != 0 {
        release_ni_object(e, data);
        e.mem.set_u32(this + 0x84, 0);
    }
    let data = e.mem.u32(this + 0x84);
    if data != 0 {
        release_ni_object(e, data);
    }
    e.mem.set_u32(this + 0x10, BASE_ENDED_VTABLE);
    e.mem.set_u32(this, SHAPE_ENDED_VTABLE);
}
