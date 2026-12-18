use crate::havok::actions::enter_scope;
use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
use crate::havok::shape_queries_and_streams::bhkstream_dispatch::read_from_stream;
use crate::havok::shape_queries_and_streams::bhkstream_dispatch::swap_four_words;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_MOPP_CODE: u32 = 0x0102_e368;

// Typed from 00cf1270
pub fn bhk_stream_load_binary_ov3(e: &mut Engine, stream: u32, out: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let heap = allocator(e);
    let object = e.vcall(heap, 4, &args![0x30u32]).u32();
    e.mem.set_u32(object, VTABLE_MOPP_CODE);
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u16(object + 4, 0x30);
    e.mem.set_u32(object + 0x20, 0);
    e.mem.set_u32(object + 0x24, 0);
    e.mem.set_u32(object + 0x28, 0x8000_0000);
    e.mem.set_u8(object + 0x2c, 2);
    for lane in 0..4 {
        e.mem.set_u32(object + 0x10 + 4 * lane, 0);
    }
    e.mem.set_u32(out.addr(), object);
    let result = e.with_stack(4, |e, cell| {
        let cell = cell.addr();
        read_from_stream(e, stream, cell, 4, true);
        let object = e.mem.u32(out.addr());
        read_from_stream(e, stream, object + 0x10, 0x10, false);
        if e.mem.u32(stream + 4) < 6 && e.mem.u32(cell) != 0 {
            let reduced = e.mem.u32(cell).wrapping_sub(0x30);
            e.mem.set_u32(cell, reduced);
            // exe 00cf136a-00cf1396: the count slot holds 4, not the size (00cf1389), so the
            // reader takes the 0x20 bytes as eight 4-byte words; flag 1.
            e.with_stack(0x20, |e, dropped| {
                let io = e.mem.u32(stream + 0x24c);
                let function = e.mem.u32(io + 8);
                let done = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), 4);
                    e.call(function, &args![io, dropped.addr(), 0x20u32, slot, 1u32])
                        .u32()
                });
                let position = e.mem.u32(io + 4);
                e.mem.set_u32(io + 4, position.wrapping_add(done));
            });
        }
        let count = e.mem.u32(cell);
        if count != 0 {
            let object = e.mem.u32(out.addr());
            let array = object + 0x20;
            let heap = allocator(e);
            let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
            if capacity < count as i32 {
                let doubled = capacity.wrapping_add(capacity);
                let wanted = if count as i32 >= doubled {
                    count as i32
                } else {
                    doubled
                };
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(heap),
                        Ptr::new(array),
                        wanted,
                        1u32 as i32
                    )
                );
            }
            e.mem.set_u32(array + 4, count);
            let object = e.mem.u32(out.addr());
            let data = e.mem.u32(object + 0x20);
            let count = e.mem.u32(cell);
            read_from_stream(e, stream, data, count, false);
        }
        if e.mem.u8(stream + 0x1e5) != 1 {
            let object = e.mem.u32(out.addr());
            swap_four_words(e, object + 0x10);
        }
        e.mem.u32(cell)
    });
    e.mem.set_u32(word, saved);
    result
}
