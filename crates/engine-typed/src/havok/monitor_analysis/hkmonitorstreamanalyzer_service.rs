use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;

const NODE_SIZE: u32 = 0x58;

fn object_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x14)
}

const NOT_OWNED: u32 = 0x8000_0000;

fn destroy_node_array(e: &mut Engine, allocator: u32, array: u32) {
    let count = e.mem.i32(array + 4);
    let mut at = e.mem.u32(array);
    for _ in 0..count.max(0) {
        typed_call!(FAMILY,0x00e0_d0a0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(e, Ptr::new(at)));
        at = at.wrapping_add(NODE_SIZE);
    }
    release_array(e, allocator, array, NODE_SIZE);
}

fn release_array(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}

// Typed from 00e10930
pub fn hk_monitor_stream_analyzer_print_by_type_info_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = object_allocator(e);
    destroy_node_array(e, allocator, base + 0x64);
    let allocator = object_allocator(e);
    destroy_node_array(e, allocator, base + 0x58);
    typed_call!(FAMILY,0x00e0_d0a0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(e, this));
}
