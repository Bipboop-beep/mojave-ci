use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn add_object_reference(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object + 8).wrapping_add(1);
    e.mem.set_u32(object + 8, count);
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn intern_string(e: &mut Engine, map: u32, name: u32) -> u32 {
    let mut interned = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(map),
            Ptr::new(name),
            0u32
        )
    );
    if interned == 0 {
        interned = typed_call!(
            FAMILY,
            0x00cb_1410,
            crate::havok::entity_simulation::hk_string_str_dup(e, name)
        );
        typed_call!(
            FAMILY,
            0x00d8_74d0,
            crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
                e,
                Ptr::new(map),
                Ptr::new(interned),
                interned
            )
        );
    }
    interned
}

// Typed from 00dc7de0
pub fn hk_data_array_dict_create(
    e: &mut Engine,
    array_type: u32,
    class: u32,
    tuple_size: u32,
) -> u32 {
    visit_hk_data_array_dict_create(e, array_type, class, tuple_size)
}

fn visit_hk_data_array_dict_create(
    e: &mut Engine,
    array_type: u32,
    class: u32,
    tuple_size: u32,
) -> u32 {
    if array_type & 0x20 != 0 {
        let inner = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_7de0, hk_data_array_dict_create(e, array_type & 0xffff_ffdf, class, 0));
        let allocator = router_allocator(e);
        let object = e.vcall(allocator, 4, &args![0x28u32]).u32();
        e.mem.set_u16(object + 4, 0x28);
        e.mem.set_u16(object + 6, 0);
        e.mem.set_u32(object + 8, 0);
        e.mem.set_u32(object, 0x010d_6e4c);
        e.mem.set_u16(object + 0x12, 0);
        e.mem.set_u32(object + 0x14, 0);
        e.mem.set_u32(object + 0xc, 0x010d_6db4);
        e.mem.set_u32(object + 0x20, inner);
        e.mem.set_u32(object + 0x24, tuple_size);
        add_object_reference(e, inner);
        let count = e.mem.u32(object + 0x14).wrapping_add(1);
        e.mem.set_u32(object + 0x14, count);
        e.mem.set_u32(object + 0x18, object);
        return object;
    }
    let kind = (array_type & 0xf).wrapping_sub(1);
    if kind > 9 {
        return 0;
    }
    let size = match kind {
        0..=2 | 9 => 0x18u32,
        3 | 5..=7 => 0x1c,
        8 => 0x20,
        _ => return 0,
    };
    let allocator = router_allocator(e);
    let object = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        object + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    match kind {
        0 => typed_call!(
            FAMILY,
            0x00dc_a1c0,
            crate::havok::hkdataobjectdict_d::byte_array_construct(e, object)
        ),
        1 => typed_call!(
            FAMILY,
            0x00dc_a260,
            crate::havok::hkdataobjectdict_e::int_array_implementation_construct(e, object)
        ),
        2 => typed_call!(
            FAMILY,
            0x00dc_a5a0,
            crate::havok::hkdataobjectdict_e::real_array_implementation_construct(e, object)
        ),
        3 => typed_call!(
            FAMILY,
            0x00dc_9a50,
            crate::havok::hkdataobjectdict_e::vec_array_implementation_construct(e, object, 4i32)
        ),
        5 => typed_call!(
            FAMILY,
            0x00dc_9a50,
            crate::havok::hkdataobjectdict_e::vec_array_implementation_construct(e, object, 0xci32)
        ),
        6 => typed_call!(
            FAMILY,
            0x00dc_9a50,
            crate::havok::hkdataobjectdict_e::vec_array_implementation_construct(
                e, object, 0x10i32
            )
        ),
        7 => typed_call!(
            FAMILY,
            0x00dc_a040,
            crate::havok::hkdataobjectdict_h::pointer_array_implementation_construct(
                e, object, class
            )
        ),
        8 => typed_call!(
            FAMILY,
            0x00dc_aeb0,
            crate::havok::data_objects::struct_array_implementation_construct(e, object, class)
        ),
        _ => typed_call!(
            FAMILY,
            0x00dc_a650,
            crate::havok::hkdataobjectdict_e::cstring_array_implementation_construct(e, object)
        ),
    }
}

// Typed from 00dc8f20
pub fn clear_class_name(e: &mut Engine, this: u32, old_name: u32, new_name: u32) {
    let class = if old_name == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(this + tracker::CLASS_MAP),
                Ptr::new(old_name),
                0u32
            )
        )
    };
    let mut interned = 0;
    if new_name != 0 {
        interned = intern_string(e, this + tracker::INTERNED_NAMES, new_name);
    }
    if old_name != interned {
        let handles = this + tracker::CLASS_HANDLES;
        let record = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(handles),
                Ptr::new(old_name),
                0u32
            )
        );
        typed_call!(
            FAMILY,
            0x00d8_7820,
            crate::havok::data_containers::hk_cached_hash_map_remove(
                e,
                Ptr::new(handles),
                Ptr::new(old_name)
            )
        );
        e.mem.set_u32(record + 8, interned);
        typed_call!(
            FAMILY,
            0x00d8_74d0,
            crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
                e,
                Ptr::new(handles),
                Ptr::new(interned),
                record
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00d8_7820,
        crate::havok::data_containers::hk_cached_hash_map_remove(
            e,
            Ptr::new(this + tracker::CLASS_MAP),
            Ptr::new(old_name)
        )
    );
    typed_call!(
        FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            Ptr::new(this + tracker::CLASS_MAP),
            Ptr::new(interned),
            class
        )
    );
}
pub mod tracker {
    /// `hkCachedHashMap` class name -> class implementation.
    pub const CLASS_MAP: u32 = 0x00;
    /// Multi-map, class -> its derived classes.
    pub const DERIVED_MAP: u32 = 0x10;
    /// Multi-map, class -> the objects of exactly that class.
    pub const OBJECT_MAP: u32 = 0x30;
    /// `hkCachedHashMap` of interned strings (`hkString::strDup` copies, key and value alike).
    pub const INTERNED_NAMES: u32 = 0x4c;
    /// `hkCachedHashMap` name -> small reference-counted record (`internClassNameHandle`).
    pub const CLASS_HANDLES: u32 = 0x5c;
    /// Multi-map, class -> the struct and object arrays of that class.
    pub const ARRAY_MAP: u32 = 0x6c;
}
