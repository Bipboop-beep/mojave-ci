use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d4b400
pub fn releases_the_pointers_and_the_array_then_the_base(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let initial_size = e.mem.i32(me + 0x64);
    e.mem.set_u32(me, 0x010d_055c);
    e.mem.set_u32(me + 0x10, 0x010d_053c);
    if initial_size > 0 {
        let mut index = 0i32;
        loop {
            let data = e.mem.u32(me + 0x60);
            let item = e.mem.u32(data.wrapping_add(index as u32 * 4));
            e.call(0x00c9_05b0, &args![item]);
            index += 1;
            if index >= e.mem.i32(me + 0x64) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x68);
    e.mem.set_u32(me + 0x64, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x60);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x60, 0);
    e.mem.set_u32(me + 0x68, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_bd60,
        crate::havok::methods::hk_array_install_table_and_call(e, crate::word_as(this))
    );
}

// Typed from 00d4ba30
pub fn points_the_records_at_the_objects_data(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    let me = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_d380, crate::havok::object_dispatch_helpers::support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch::the_destructor_chain_ends_with_the_mesh_vtables(e,crate::word_as(this.addr()),crate::word_as(flag)); registers this.addr(), flag).u32();
    e.mem.set_u32(me, 0x010d_055c);
    e.mem.set_u32(me + 0x10, 0x010d_053c);
    if flag != 0 && e.mem.i32(me + 0x38) > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let items = e.mem.u32(me + 0x60);
            let record = e.mem.u32(me + 0x34).wrapping_add(offset);
            let item = e.mem.u32(items.wrapping_add(index as u32 * 4));
            let first = e.mem.u32(item + 8);
            e.mem.set_u32(record, first);
            let second = if e.mem.u8(record + 0x10) == 1 {
                e.mem.u32(item + 0x14)
            } else {
                e.mem.u32(item + 0x20)
            };
            e.mem.set_u32(record + 0xc, second);
            let third = if e.mem.u8(record + 0x11) == 1 {
                e.mem.u32(item + 0x2c)
            } else {
                e.mem.u32(item + 0x44)
            };
            e.mem.set_u32(record + 0x20, third);
            let fourth = e.mem.u32(item + 0x38);
            e.mem.set_u32(record + 0x28, fourth);
            offset = offset.wrapping_add(0x38);
            index += 1;
            if index >= e.mem.i32(me + 0x38) {
                break;
            }
        }
    }
    this
}
