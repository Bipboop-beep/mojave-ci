use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE_28: u32 = 0x010c_b1d4;

const BASE_VTABLE_2C: u32 = 0x010c_cf7c;

const VIEWER_VTABLE: u32 = 0x010d_1854;

const VIEWER_VTABLE_20: u32 = 0x010d_1824;

const VIEWER_VTABLE_28: u32 = 0x010d_1814;

const VIEWER_VTABLE_2C: u32 = 0x010d_1804;

const VIEWER_VTABLE_8: u32 = 0x010d_1834;

// Typed from 00d63cb0
pub fn releases_the_entities_and_the_array(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, VIEWER_VTABLE);
    e.mem.set_u32(t + 8, VIEWER_VTABLE_8);
    e.mem.set_u32(t + 0x20, VIEWER_VTABLE_20);
    e.mem.set_u32(t + 0x28, VIEWER_VTABLE_28);
    e.mem.set_u32(t + 0x2c, VIEWER_VTABLE_2C);
    let world = e.mem.u32(t + 0x24);
    if world != 0 && e.mem.i32(world + 0x70) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(t + 0x24);
            let entities = e.mem.u32(world + 0x6c);
            let entity = e.mem.u32(entities.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00d6_3480,
                crate::havok::methods::hkpvehicleviewer_invoke_entity_call_a(
                    e,
                    Ptr::<()>::new(t + 0x20),
                    entity
                )
            );
            let world = e.mem.u32(t + 0x24);
            index += 1;
            if index as i32 >= e.mem.i32(world + 0x70) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(t + 0x38);
    e.mem.set_u32(t + 0x34, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(t + 0x30);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t + 0x38, 0x8000_0000);
    e.mem.set_u32(t + 0x2c, BASE_VTABLE_2C);
    e.mem.set_u32(t + 0x28, BASE_VTABLE_28);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::methods::hkpworldviewerbase_destruct(e, Ptr::new(t))
    );
}
