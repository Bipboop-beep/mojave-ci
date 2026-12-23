use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESS_TAG: u32 = 0x0126_9010;

// Typed from 00d68aa0
pub fn removing_an_entity_takes_its_id_out_of_the_entry(e: &mut Engine, this: Ptr, entity: Ptr) {
    let (this, entity) = (this.addr(), entity.addr());
    if e.mem.u32(entity + 0x10) == 0 {
        return;
    }
    let key = e.mem.u32(entity + 8);
    let index = typed_call!(
        FAMILY,
        0x00d6_8a70,
        crate::havok::data_containers::hkpconvexradiusviewer_get_offset(
            e,
            Ptr::<()>::new(this - 0x28),
            key
        )
    );
    if index < 0 {
        return;
    }
    let entry = e.mem.u32(e.mem.u32(this + 8) + index as u32 * 4);
    let handler = e.mem.u32(this - 0x10);
    let tag: u32 = e.global(PROCESS_TAG);
    let id = entity + 0x13;
    e.vcall(handler, 0x14, &args![id, tag, 0u32]);
    let count = e.mem.i32(entry + 8);
    let data = e.mem.u32(entry + 4);
    for position in 0..count.max(0) {
        if e.mem.u32(data + position as u32 * 4) == id {
            let last = count - 1;
            e.mem.set_i32(entry + 8, last);
            if last != position {
                let moved = e.mem.u32(data + last as u32 * 4);
                e.mem.set_u32(data + position as u32 * 4, moved);
            }
            return;
        }
    }
}

// Typed from 00d68b20
pub fn clearing_an_entry_removes_all_its_geometries(e: &mut Engine, this: Ptr, index: u32) {
    let this = this.addr();
    let entry = e.mem.u32(e.mem.u32(this + 0x30) + index * 4);
    let mut position = 0;
    while position < e.mem.i32(entry + 8) {
        let handler = e.mem.u32(this + 0x18);
        let tag: u32 = e.global(PROCESS_TAG);
        let id = e.mem.u32(e.mem.u32(entry + 4) + position as u32 * 4);
        e.vcall(handler, 0x14, &args![id, tag, 0u32]);
        position += 1;
    }
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(entry + 8, 0);
}
