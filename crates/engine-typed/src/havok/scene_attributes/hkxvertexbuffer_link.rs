use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const DATA_ARRAYS: [(u32, u32, u32, u32); 5] = [
    (0x38, 0x58, 0, 1),
    (0x2c, 0x54, 1, 2),
    (0x20, 0x50, 2, 4),
    (0x14, 0x4c, 2, 4),
    (0x08, 0x48, 4, 0x10),
];




// Typed from 00e3e030
pub fn hkx_vertex_buffer_copy_vertex(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    source: i32,
    destination: i32,
) {
    let (base, other_base) = (this.addr(), other.addr());
    let same = engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_dee0, crate::havok::scene_attributes::hkxvertexdescription_vertex_match::hkx_vertex_description_operator_eq(e,crate::word_as(base + 0x5c),crate::word_as(other_base + 0x5c)));
    e.with_stack(0x410, |e, counts| {
        let counts = counts.addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e,crate::word_as(counts),crate::word_as(0u32),crate::word_as(0x404u32)));
        if destination < e.mem.i32(base + 0x44) && source < e.mem.i32(other_base + 0x44) {
            if same {
                for (array, stride, _, _) in DATA_ARRAYS {
                    let size = e.mem.u32(base + stride);
                    if size > 0 {
                        let to = e.mem.u32(base + array);
                        let from = e.mem.u32(other_base + array);
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(to),crate::word_as(from),crate::word_as(size)));
                    }
                }
            } else if e.mem.i32(base + 0x60) > 0 {
                let mut offset = 0u32;
                let mut index = 0;
                loop {
                    let element = e.mem.u32(base + 0x5c).wrapping_add(offset);
                    let usage = e.mem.u16(element + 6);
                    let slot = counts.wrapping_add(u32::from(usage) * 4);
                    let seen = e.mem.u32(slot);
                    let found = typed_call!(FAMILY,0x00e3_df60, crate::havok::scene_attributes::hkxvertexbuffer_dispatch::hkx_vertex_description_get_element_decl(e, Ptr::<()>::new(other_base + 0x5c), usage, seen as i32));
                    if found != 0 && e.mem.u16(element + 4) == e.mem.u16(found + 4) {
                        let seen = e.mem.u32(slot);
                        e.mem.set_u32(slot, seen.wrapping_add(1));
                        let mine =
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_dfb0, crate::havok::scene_attributes::hkxvertexbuffer_query::hkx_vertex_buffer_get_vertex_data_ptr(e,crate::word_as(this),crate::word_as(element)); registers this, element).u32();
                        let theirs = engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_e020, crate::havok::operations::hkxvertexbuffer_query(e,crate::word_as(other),crate::word_as(found)); registers other, found).u32();
                        let size = match e.mem.u16(element + 4) {
                            1..=4 => 4,
                            5 => 8,
                            6 | 7 => 0x10,
                            _ => 0,
                        };
                        let to = e
                            .mem
                            .u32(element + 8)
                            .wrapping_mul(destination as u32)
                            .wrapping_add(mine);
                        let from = e
                            .mem
                            .u32(found + 8)
                            .wrapping_mul(source as u32)
                            .wrapping_add(theirs);
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(to),crate::word_as(from),crate::word_as(size)));
                    }
                    offset = offset.wrapping_add(0xc);
                    index += 1;
                    if index >= e.mem.i32(base + 0x60) {
                        break;
                    }
                }
            }
        }
    });
}
