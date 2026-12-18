use engine_core::prelude::*;

const WORLD_TEXT: u32 = 0x0108_2c9c;

// Typed from 00d63300
pub fn each_world_entry_goes_to_the_embedded_object(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut world = e.mem.u32(me + 0x1c);
    if world == 0 {
        return;
    }
    let mut index = 0i32;
    if e.mem.i32(world + 0x70) <= index {
        return;
    }
    loop {
        let array = e.mem.u32(world + 0x6c);
        let entry = e.mem.u32(array + index as u32 * 4);
        e.vcall(me + 0x18, 4, &args![entry]);
        world = e.mem.u32(me + 0x1c);
        index += 1;
        if index >= e.mem.i32(world + 0x70) {
            break;
        }
    }
}

// Typed from 00d63370
pub fn dump_writes_each_world_entry_and_hands_the_stream_data_on(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
) {
    let me = this.addr();
    let stream = me + 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_f050, crate::havok::lifecycle::hkstreamstatisticscollector_clear(e, crate::word_as(stream)); words stream);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_f030, crate::dispatch::forward::hkstreamstatisticscollector_forward_to_member_map_clear(e, crate::word_as(stream), crate::word_as(0u32)); words stream, 0u32);
    let mut world = e.mem.u32(me + 0x1c);
    let mut index = 0i32;
    if e.mem.i32(world + 0x70) > index {
        loop {
            let array = e.mem.u32(world + 0x6c);
            let entry = e.mem.u32(array + index as u32 * 4);
            e.vcall(stream, 0xc, &args![WORLD_TEXT, entry, 0u32]);
            world = e.mem.u32(me + 0x1c);
            index += 1;
            if index >= e.mem.i32(world + 0x70) {
                break;
            }
        }
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_f040, crate::dispatch::forward::hkstreamstatisticscollector_forward_to_member_map_clear_2(e, crate::word_as(stream)); words stream);
    if e.mem.i32(stream + 0x18) > 0 && e.mem.u32(stream + 0x14) != 0 {
        let size = e.mem.u32(me + 0x38);
        let sink = e.mem.u32(me + 0x10);
        if e.mem.i32(stream + 0x18) > 0 {
            let data = e.mem.u32(stream + 0x14);
            e.vcall(sink, 0x40, &args![data, size]);
        } else {
            e.vcall(sink, 0x40, &args![0u32, size]);
        }
    }
}
