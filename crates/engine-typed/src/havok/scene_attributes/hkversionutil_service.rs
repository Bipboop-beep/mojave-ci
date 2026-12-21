use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const LAYOUT_RULES: u32 = 0x011b_7b88;

// Typed from 00dc12c0
pub fn copy_some_objects(
    e: &mut Engine,
    indices: Ptr,
    objects: Ptr,
    offsets: Ptr,
    sink: Ptr,
) -> u32 {
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let layout_one = f;
        let layout_two = f + 4;
        let pair_value = f + 8;
        let pair_key = f + 0xc;
        let bytes = f + 0x10;
        let map = f + 0x1c;
        let stream = f + 0x28;
        let copier = f + 0x34;
        let relocations = f + 0x4c;
        e.mem.set_u32(bytes, 0);
        e.mem.set_u32(bytes + 4, 0);
        e.mem.set_u32(bytes + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00cc_0630, crate::havok::components::hk_ostream_constructor_ov2(e, Ptr::new(stream), Ptr::new(bytes)));
        for array in 0..4u32 {
            let at = relocations + 0xc * array;
            e.mem.set_u32(at, 0);
            e.mem.set_u32(at + 4, 0);
            e.mem.set_u32(at + 8, 0x8000_0000);
        }
        e.mem.set_u32(relocations + 0x30, 0);
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(0u32)));
        let mut index = 0i32;
        while index < e.mem.i32(indices.addr() + 4) {
            let ray = e.mem.u32(
                e.mem
                    .u32(indices.addr())
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let offset = ray.wrapping_mul(8);
            let record = e.mem.u32(objects.addr()).wrapping_add(offset);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_1680, crate::havok::lifecycle::hk_structure_layout_hk_structure_layout_ov2(e,crate::word_as(layout_one),crate::word_as(LAYOUT_RULES)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_1680, crate::havok::lifecycle::hk_structure_layout_hk_structure_layout_ov2(e,crate::word_as(layout_two),crate::word_as(LAYOUT_RULES)));
            typed_call!(FAMILY,0x00dc_1040, crate::havok::lifecycle::hkversionutil_construct(e, Ptr::new(copier), layout_two, layout_one))
                .cast::<()>();
            let written = e.mem.u32(offsets.addr()).wrapping_add(offset);
            let previous = e.mem.u32(written + 4);
            let size = e.mem.u32(bytes + 4);
            e.mem.set_u32(written, size);
            let object = e.mem.u32(record);
            e.mem.set_u32(pair_value, size);
            e.mem.set_u32(pair_key, object);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(object),crate::word_as(size)));
            let writer = e.mem.u32(stream + 8);
            let class = e.mem.u32(record + 4);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_4920, crate::havok::vehicle_meshes::copy_object(e,crate::word_as(copier),crate::word_as(object),crate::word_as(class),crate::word_as(writer),crate::word_as(previous),crate::word_as(relocations)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_3160, crate::havok::fields::hk_object_copier_destructor(e,crate::word_as(copier)));
            index += 1;
        }
        let total = e.mem.u32(bytes + 4);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let mut block = 0u32;
        if total != 0 {
            block = e.vcall(allocator, 4, &args![total]).u32();
            e.vcall(sink.addr(), 0x10, &args![block, e.mem.u32(bytes + 4), 5u32]);
            let data = e.mem.u32(bytes);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1260, crate::dispatch::forward::hk_string_mem_cpy(e,crate::word_as(block),crate::word_as(data),crate::word_as(e.mem.u32(bytes + 4))));
            let mut index = 0i32;
            while index < e.mem.i32(indices.addr() + 4) {
                let ray = e.mem.u32(
                    e.mem
                        .u32(indices.addr())
                        .wrapping_add((index as u32).wrapping_mul(4)),
                );
                let slot = e.mem.u32(offsets.addr()).wrapping_add(ray.wrapping_mul(8));
                let moved = e.mem.u32(slot).wrapping_add(block);
                e.mem.set_u32(slot, moved);
                index += 1;
            }
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(relocations + 4) {
                let entry = e.mem.u32(relocations).wrapping_add(8 * index);
                let value = e.mem.u32(entry + 4).wrapping_add(block);
                let position = e.mem.u32(entry);
                e.mem.set_u32(block.wrapping_add(position), value);
                index += 1;
            }
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(relocations + 0x10) {
                let entry = e.mem.u32(relocations + 0xc).wrapping_add(0x10 * index);
                let first = e.mem.u32(entry);
                let second = e.mem.u32(entry + 4);
                e.vcall(sink.addr(), 0x14, &args![second, first.wrapping_add(block)]);
                index += 1;
            }
        }
        let map_allocator = if total != 0 {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.u32(router + 0x10)
        } else {
            allocator
        };
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e,crate::word_as(map),crate::word_as(map_allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
        typed_call!(FAMILY,0x00e0_28e0, crate::havok::components::hk_relocation_info_destructor(e, Ptr::new(relocations)));
        typed_call!(FAMILY,0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, Ptr::new(stream)));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(bytes + 8);
        e.mem.set_u32(bytes + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(bytes);
            e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
        }
        block
    })
}
