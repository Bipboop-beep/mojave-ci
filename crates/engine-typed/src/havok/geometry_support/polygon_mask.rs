use super::shared::load_vec_at as load_vec;
use super::shared::store_vec_at as store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e49120
pub fn polygon_entry_keeps_the_vertices_with_set_bits(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    buffer: u32,
) -> u32 {
    let this = this.addr();
    let shape = if buffer == 0 {
        0
    } else {
        let radius = x87_quiet(e.mem.f32(this.wrapping_add(0x10)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_07c0, crate::havok::methods::construct_25(e,crate::word_as(buffer),crate::word_as(radius)); registers buffer, radius).u32()
    };
    let source = e.mem.u32(this.wrapping_add(0xc));
    e.mem.set_u32(shape.wrapping_add(0x20), source);
    let owner = e.mem.u32(this.wrapping_add(8));
    let sub_object = source.wrapping_add(0x10);
    let polygons = e.mem.u32(owner.wrapping_add(0x18));
    e.with_stack(0x200, |e, scratch| {
        let scratch = scratch.addr();
        if index < polygons {
            let numbers = e.mem.u32(owner.wrapping_add(0x14));
            let number = e.mem.u32(numbers.wrapping_add(index.wrapping_mul(4)));
            let words = e.mem.u32(owner.wrapping_add(8));
            let record = words.wrapping_add(number.wrapping_mul(4));
            let item_count = e.mem.i32(record);
            e.mem
                .set_u32(shape.wrapping_add(0x24), record.wrapping_add(4));
            let mut cursor = buffer.wrapping_add(0x3b) & 0xffff_fff0;
            e.mem.set_u32(shape.wrapping_add(0x18), cursor);
            e.mem.set_i32(shape.wrapping_add(0x28), item_count);
            e.mem.set_u32(shape.wrapping_add(0x1c), 0);
            let mut bit_base = 0u32;
            for item in 0..item_count.max(0) as u32 {
                let items = e.mem.u32(shape.wrapping_add(0x24));
                let id = e.mem.u32(items.wrapping_add(item.wrapping_mul(4)));
                let object = e.vcall(sub_object, 0x14, &args![id, scratch]).u32();
                for vertex in 0..3u32 {
                    let kept = e.with_stack(4, |e, flag| {
                        typed_call!(FAMILY,0x00e4_9040, crate::havok::geometry_support::filter_bits::bit_test_answers_its_out_pointer(e, Ptr::<()>::new(cursor.wrapping_sub(0x10)), flag.addr(), record, bit_base.wrapping_add(vertex)));
                        e.mem.u8(flag.addr()) != 0
                    });
                    if kept {
                        let point =
                            load_vec(e, object.wrapping_add(0x20).wrapping_add(16 * vertex));
                        store_vec(e, cursor, point);
                        cursor = cursor.wrapping_add(0x10);
                        let kept_count = e.mem.u32(shape.wrapping_add(0x1c));
                        e.mem
                            .set_u32(shape.wrapping_add(0x1c), kept_count.wrapping_add(1));
                    }
                }
                bit_base = bit_base.wrapping_add(3);
            }
        } else {
            e.mem.set_u32(shape.wrapping_add(0x28), 1);
            let extra = e.mem.u32(owner.wrapping_add(0x20));
            let item_slot = extra.wrapping_add(index.wrapping_sub(polygons).wrapping_mul(4));
            let cursor = buffer.wrapping_add(0x3b) & 0xffff_fff0;
            e.mem.set_u32(shape.wrapping_add(0x24), item_slot);
            e.mem.set_u32(shape.wrapping_add(0x18), cursor);
            e.mem.set_u32(shape.wrapping_add(0x1c), 3);
            let id = e.mem.u32(item_slot);
            let object = e.vcall(sub_object, 0x14, &args![id, scratch]).u32();
            for vertex in 0..3u32 {
                let point = load_vec(e, object.wrapping_add(0x20).wrapping_add(16 * vertex));
                store_vec(e, cursor.wrapping_add(16 * vertex), point);
            }
        }
    });
    shape
}
