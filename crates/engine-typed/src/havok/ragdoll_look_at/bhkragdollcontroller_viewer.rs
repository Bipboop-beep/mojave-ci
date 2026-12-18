use engine_core::prelude::*;
fn simple_array_destruct(e: &mut Engine, this: u32, vtable: u32) {
    let data = e.mem.u32(this + 4);
    e.mem.set_u32(this, vtable);
    if data != 0 {
        let free = e.mem.u32(vtable + 8);
        e.call(free, &args![this, data]);
        e.mem.set_u32(this + 4, 0);
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 8, 0);
    }
}

// Typed from 00c7a630
pub fn simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array(
    e: &mut Engine,
    this: Ptr,
) {
    simple_array_destruct(e, this.addr(), 0x010c_4db8);
}

// Typed from 00c7a660
pub fn simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2(
    e: &mut Engine,
    this: Ptr,
) {
    simple_array_destruct(e, this.addr(), 0x010c_4ce4);
}
