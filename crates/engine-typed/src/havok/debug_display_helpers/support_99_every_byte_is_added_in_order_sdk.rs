use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn ask_for_bytes(e: &mut Engine, source: u32) -> u32 {
    let block = e.mem.alloc(8);
    e.vcall(source, 8, &args![block + 4, block]);
    block
}

// Typed from 00dd95b0
pub fn every_byte_is_added_in_order(e: &mut Engine, this: u32, source: u32) {
    let block = ask_for_bytes(e, source);
    if e.mem.i32(block) > 0 {
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(block + 4);
            let byte = e.mem.u8(data.wrapping_add(index));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1fb0,
                crate::havok::operations::hkmap_query_m_hash_mod(
                    e,
                    crate::word_as(this + 8),
                    crate::word_as(u32::from(byte))
                )
            );
            index += 1;
            if index as i32 >= e.mem.i32(block) {
                break;
            }
        }
    }
    e.mem.free(block);
}

// Typed from 00dd9600
pub fn the_allocator_form_passes_the_allocator_and_the_source(
    e: &mut Engine,
    this: u32,
    source: u32,
) {
    let block = ask_for_bytes(e, source);
    if e.mem.i32(block) > 0 {
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(block + 4);
            let byte = e.mem.u8(data.wrapping_add(index));
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1870,
                crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
                    e,
                    crate::word_as(this + 8),
                    crate::word_as(allocator),
                    crate::word_as(u32::from(byte)),
                    crate::word_as(source)
                )
            );
            index += 1;
            if index as i32 >= e.mem.i32(block) {
                break;
            }
        }
    }
    e.mem.free(block);
}
