use engine_core::prelude::*;

use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as heap_allocator;

// Typed from 00e0cd20
pub fn the_tag_collector_inserts_each_command_word_and_the_names_inside_commands(
    e: &mut Engine,
    begin: u32,
    end: u32,
    map: u32,
) {
    let mut at = begin;
    while at < end {
        let word = e.mem.u32(at);
        if word < 10 {
            at = at.wrapping_add(4);
            continue;
        }
        let allocator = heap_allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1870,
            crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
                e,
                crate::word_as(map),
                crate::word_as(allocator),
                crate::word_as(word),
                crate::word_as(word)
            )
        );
        let tag = e.mem.u8(e.mem.u32(at)) as i8 as i32;
        if (tag.wrapping_sub(0x45) as u32) > 0x2b {
            return;
        }
        match tag.to_le_bytes()[0] {
            b'E' | b'S' | b'T' | b'l' => at = at.wrapping_add(0xc),
            b'L' | b'O' => {
                let key = e.mem.u32(at + 0xc);
                let allocator = heap_allocator(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_1870,
                    crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
                        e,
                        crate::word_as(map),
                        crate::word_as(allocator),
                        crate::word_as(key),
                        crate::word_as(key)
                    )
                );
                at = at.wrapping_add(0x10);
            }
            b'M' => at = at.wrapping_add(8),
            b'N' | b'P' | b'p' => at = at.wrapping_add(4),
            _ => return,
        }
    }
}
