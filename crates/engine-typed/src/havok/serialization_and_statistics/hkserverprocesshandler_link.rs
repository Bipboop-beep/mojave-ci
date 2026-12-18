use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use engine_core::prelude::*;

const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;

const PROCESS_HANDLER_VTABLE: u32 = 0x010d_1528;

const PROCESS_VTABLE: u32 = 0x010d_1508;

const SERVER_HANDLER_PROCESS_HANDLER_VTABLE: u32 = 0x010d_1578;

const SERVER_HANDLER_PROCESS_VTABLE: u32 = 0x010d_1558;

const SERVER_HANDLER_VTABLE: u32 = 0x010d_1598;

fn storage_bytes(flags: u32) -> u32 {
    (flags & 0x3fff_ffff).wrapping_mul(4)
}

// Typed from 00d610e0
pub fn hk_server_process_handler_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, SERVER_HANDLER_VTABLE);
    e.mem
        .set_u32(this + 8, SERVER_HANDLER_PROCESS_HANDLER_VTABLE);
    e.mem.set_u32(this + 0xc, SERVER_HANDLER_PROCESS_VTABLE);
    let count = e.mem.i32(this + 0x3c);
    if count > 0 {
        let mut index: u32 = 0;
        loop {
            let data = e.mem.u32(this + 0x38);
            let process = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            if process != 0 {
                e.vcall(process, 0, &args![1u32]);
            }
            index += 1;
            if (index as i32) >= e.mem.i32(this + 0x3c) {
                break;
            }
        }
    }
    for field in [0x14, 0x18, 0x1c] {
        let object = e.mem.u32(this + field);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
    }
    let allocator = router_allocator(e);
    let flags = e.mem.u32(this + 0x4c);
    e.mem.set_u32(this + 0x48, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(this + 0x44);
        e.vcall(allocator, 0x10, &args![data, storage_bytes(flags)]);
    }
    e.mem.set_u32(this + 0x44, 0);
    e.mem.set_u32(this + 0x4c, 0x8000_0000);
    let allocator = router_allocator(e);
    let flags = e.mem.u32(this + 0x40);
    e.mem.set_u32(this + 0x3c, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(this + 0x38);
        e.vcall(allocator, 0x10, &args![data, storage_bytes(flags)]);
    }
    e.mem.set_u32(this + 0x40, 0x8000_0000);
    e.mem.set_u32(this + 0x38, 0);
    let map = this + 0x2c;
    let allocator = router_allocator(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)); words map, allocator);
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    e.mem.set_u32(this + 0x24, BASE_OBJECT_VTABLE);
    e.mem.set_u32(this + 0xc, PROCESS_VTABLE);
    e.mem.set_u32(this + 8, PROCESS_HANDLER_VTABLE);
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}
