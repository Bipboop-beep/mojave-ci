//! `NiMaterial`: RTTI, global material map walk, constructor, deleting destructor, and the
//! material map's scalar deleting destructors.

use super::default_av_object_palette;
use super::helpers::{
    empty_fixed_string, name_add_ref, name_release, ni_free, ni_sized_delete,
    INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use super::palette::memory_deallocate;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiMaterial` globals, vtables and sizes.
const NI_MATERIAL_RTTI: u32 = 0x011f_5e38;
const MATERIAL_MAP: u32 = 0x011f_5e34;
const NI_MATERIAL_VTABLE: u32 = 0x0109_f73c;
const MATERIAL_MAP_BASE_VTABLE: u32 = 0x0109_f72c;
const MATERIAL_MAP_VTABLE: u32 = 0x0109_f798;
const NI_MATERIAL_SIZE: u32 = 0xc;
const MATERIAL_NAME_OFFSET: u32 = 0x8;
const MATERIAL_NOTIFY_SLOT: u32 = 0x50;

// Typed from 00a8f860
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_MATERIAL_RTTI)
}

// Typed from 00a8f870
pub fn unload_all_materials(e: &mut Engine) {
    let map = e.mem.u32(MATERIAL_MAP);
    let size = e.mem.u32(map + 4);
    let mut position = 0u32;
    if size > 0 {
        let buckets = e.mem.u32(map + 8);
        let mut index = 0u32;
        loop {
            if e.mem.u32(buckets.wrapping_add(4 * index)) != 0 {
                position = e.mem.u32(buckets.wrapping_add(4 * index));
                break;
            }
            index = index.wrapping_add(1);
            if index >= size {
                break;
            }
        }
    }
    let empty = empty_fixed_string(e);
    e.with_stack(0xc, |e, locals| {
        let value = locals.addr();
        let iterator = value + 4;
        let key = value + 8;
        e.mem.set_u32(iterator, position);
        e.mem.set_u32(value, 0);
        e.mem.set_u32(key, empty);
        if position == 0 {
            return;
        }
        let mut map = map;
        loop {
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                default_av_object_palette::map_get_next(
                    e,
                    Ptr::new(map),
                    Ptr::new(iterator),
                    Ptr::new(key),
                    Ptr::new(value)
                )
            );
            let object = e.mem.u32(value);
            if object != 0 {
                e.vcall(object, MATERIAL_NOTIFY_SLOT, &args![]);
            }
            if e.mem.u32(iterator) == 0 {
                break;
            }
            map = e.mem.u32(MATERIAL_MAP);
        }
        let handle = e.mem.u32(key);
        name_release(e, handle);
    });
}

// Typed from 00a8f910
pub fn map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MATERIAL_MAP_BASE_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, this)
    );
    let buckets = e.mem.u32(this.addr() + 8);
    ni_free(e, buckets);
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

// Typed from 00a8f950
pub fn construct(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let material = this.addr();
    e.mem.set_u32(material, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(material + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(material, NI_MATERIAL_VTABLE);
    let handle = e.mem.u32(name.addr());
    name_add_ref(e, handle);
    let handle = e.mem.u32(name.addr());
    e.mem.set_u32(material + MATERIAL_NAME_OFFSET, handle);
    let map = e.mem.u32(MATERIAL_MAP);
    typed_call!(
        crate::animation::FAMILY,
        0x00a6_e980,
        crate::animation::controller_manager::fixed_string_map_set_at(
            e,
            Ptr::new(map),
            Ptr::new(material + MATERIAL_NAME_OFFSET),
            this
        )
    );
    this
}

// Typed from 00a8f9b0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let material = this.addr();
    e.mem.set_u32(material, NI_MATERIAL_VTABLE);
    let map = e.mem.u32(MATERIAL_MAP);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0250,
        crate::dispatch::unplaced_b_g2::ni_t_map_remove_at(
            e,
            crate::word_as(map),
            crate::word_as(material + MATERIAL_NAME_OFFSET)
        )
    );
    let handle = e.mem.u32(material + MATERIAL_NAME_OFFSET);
    name_release(e, handle);
    e.mem.set_u32(material, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, material, NI_MATERIAL_SIZE);
    }
    this
}

// Typed from 00a8fa10
pub fn map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, MATERIAL_MAP_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, this)
    );
    e.mem.set_u32(base, MATERIAL_MAP_BASE_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, this)
    );
    let buckets = e.mem.u32(base + 8);
    ni_free(e, buckets);
    if flags & 1 != 0 {
        memory_deallocate(e, base);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_f860, get_rtti() -> Ptr),
        entry!(0x00a8_f870, unload_all_materials()),
        entry!(0x00a8_f910, map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_f950, construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_f9b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_fa10, map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
