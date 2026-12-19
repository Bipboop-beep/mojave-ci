use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn iterator_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(map),
                crate::word_as(flag.addr()),
                crate::word_as(iterator)
            )
        );
        e.mem.u8(flag.addr()) != 0
    })
}

fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn next_used_entry(e: &mut Engine, entries: u32, from: i32, mask: i32) -> i32 {
    let mut index = from;
    while index <= mask {
        let key = e
            .mem
            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
        if key != 0xffff_ffff {
            break;
        }
        index += 1;
    }
    index
}

// Typed from 00d47900
pub fn hk_type_info_registry_finish_loaded_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    name: u32,
) -> u32 {
    let t = this.addr();
    let entry = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7800, crate::havok::data_containers::hk_cached_hash_map_get_with_default(e,crate::word_as(t + 8),crate::word_as(name),crate::word_as(0u32)); registers t + 8, name, 0u32)
        .u32();
    if entry == 0 {
        return 0;
    }
    let finish = e.mem.u32(entry + 4);
    if finish != 0 {
        let extra = e.mem.u32(t + 0x18);
        e.call(finish, &args![object, extra]);
    }
    entry
}

// Typed from 00d47940
pub fn hk_type_info_registry_cleanup_loaded_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    name: u32,
) -> u32 {
    let entry = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7800, crate::havok::data_containers::hk_cached_hash_map_get_with_default(e,crate::word_as(this.addr() + 8),crate::word_as(name),crate::word_as(0u32)); registers this.addr() + 8, name, 0u32)
        .u32();
    if entry == 0 {
        return 0;
    }
    let cleanup = e.mem.u32(entry + 8);
    if cleanup != 0 {
        e.call(cleanup, &args![object]);
    }
    entry
}

// Typed from 00d47970
pub fn hk_type_info_registry_merge(e: &mut Engine, this: Ptr, other: u32) {
    let source = other + 8;
    let target = this.addr() + 8;
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(source)); registers source).u32();
    if !iterator_is_valid(e, source, iterator) {
        return;
    }
    loop {
        let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7440, crate::havok::components::hk_cached_hash_map_get_value(e,crate::word_as(source),crate::word_as(iterator)); registers source, iterator).u32();
        let key = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7430, crate::havok::components::hk_cached_hash_map_get_key(e,crate::word_as(source),crate::word_as(iterator)); registers source, iterator).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(target),crate::word_as(key),crate::word_as(value)));
        iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(source),crate::word_as(iterator)); registers source, iterator).u32();
        if !iterator_is_valid(e, source, iterator) {
            break;
        }
    }
}

// Typed from 00d47ad0
pub fn hk_dynamic_class_name_registry_merge(e: &mut Engine, this: Ptr, other: u32) {
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(other)); registers other).u32();
    if !iterator_is_valid(e, other, iterator) {
        return;
    }
    loop {
        let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7440, crate::havok::components::hk_cached_hash_map_get_value(e,crate::word_as(other),crate::word_as(iterator)); registers other, iterator).u32();
        e.vcall(this.addr(), 0x1c, &args![value, 0u32]);
        iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(other),crate::word_as(iterator)); registers other, iterator).u32();
        if !iterator_is_valid(e, other, iterator) {
            break;
        }
    }
}

// Typed from 00d47bb0
pub fn hk_dynamic_class_name_registry_get_classes(e: &mut Engine, this: Ptr, array: u32) {
    let map = this.addr() + 0xc;
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(map)); registers map).u32();
    if !iterator_is_valid(e, map, iterator) {
        return;
    }
    loop {
        let class = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7440, crate::havok::components::hk_cached_hash_map_get_value(e,crate::word_as(map),crate::word_as(iterator)); registers map, iterator).u32();
        array_push_word(e, array, class);
        iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(map),crate::word_as(iterator)); registers map, iterator).u32();
        if !iterator_is_valid(e, map, iterator) {
            break;
        }
    }
}

// Typed from 00d47ce0
pub fn hk_vtable_class_registry_get_classes(e: &mut Engine, this: Ptr, array: u32) {
    let t = this.addr();
    let mask = e.mem.u32(t + 0x10) as i32;
    let entries = e.mem.u32(t + 8);
    let mut index = next_used_entry(e, entries, 0, mask);
    if index > mask {
        return;
    }
    loop {
        let entries = e.mem.u32(t + 8);
        let entry = entries.wrapping_add((index as u32).wrapping_mul(8));
        let class = e.mem.u32(entry + 4);
        array_push_word(e, array, class);
        let mask = e.mem.u32(t + 0x10) as i32;
        let entries = e.mem.u32(t + 8);
        index = next_used_entry(e, entries, index + 1, mask);
        if index > mask {
            break;
        }
    }
}

// Typed from 00d47eb0
pub fn hk_dynamic_class_name_registry_merge_ov2(e: &mut Engine, this: Ptr, other: u32) {
    e.with_stack(12, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        e.vcall(other, 0x14, &args![array]);
        let mut index: i32 = 0;
        while index < e.mem.u32(array + 4) as i32 {
            let data = e.mem.u32(array);
            let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(this.addr(), 0x1c, &args![class, 0u32]);
            index += 1;
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}
