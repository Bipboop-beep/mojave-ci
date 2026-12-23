//! `NiDefaultAVObjectPalette` and fixed-string map helpers (`gamebryo-024`, 14 functions):
//! streaming, cloning, equality, viewer strings, recursive palette population/removal,
//! map item allocation/iteration/assignment, and teardown.

use super::helpers::{
    append_slot_viewer_text, cstr_equal, empty_fixed_string, name_add_ref, name_release, ni_alloc,
    ni_free, ni_new, store_viewer_string_inline, stream_io_one, viewer_class_name,
};
use super::{av_object_palette, object};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_DEFAULT_AV_OBJECT_PALETTE_VTABLE: u32 = 0x0109_6284;
const NI_DEFAULT_AV_OBJECT_PALETTE_SIZE: u32 = 0x1c;
const FIXED_STRING_MAP_BASE_VTABLE: u32 = 0x0109_6114;
const FIXED_STRING_MAP_VTABLE: u32 = 0x0109_618c;
const LOCAL_MAP_BASE_VTABLE: u32 = 0x0109_ca08;
const LOCAL_MAP_VTABLE: u32 = 0x0109_ca18;

const DEFAULT_HASH_BUCKETS: u32 = 0x25;
const DEFAULT_HASH_BYTES: u32 = DEFAULT_HASH_BUCKETS * 4;
const MAP_ITEM_SIZE: u32 = 0x0c;
const VIEWER_BUFFER_SIZE: u32 = 0x60;

const FIELD_MAP: u32 = 0x08;
const FIELD_HASH_SIZE: u32 = 0x0c;
const FIELD_HASH_TABLE: u32 = 0x10;
const FIELD_MAP_COUNT: u32 = 0x14;
const FIELD_SCENE: u32 = 0x18;

const PALETTE_RTTI_NAME: u32 = 0x011f_4a04;
const FORMAT_SCENE: u32 = 0x0109_ca24;
const TEXT_UNKNOWN: u32 = 0x0101_5890;
const FORMAT_STRING: u32 = 0x0101_9f08;

/// Overridable `MemoryManager` singleton and allocator/deallocator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const FIXED_STRING_FROM_CHARS: u32 = 0x00a5_b690;
const SPRINTF: u32 = 0x00ec_623a;

const SLOT_IS_NODE: u32 = 0x0c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_GET_AV_OBJECT: u32 = 0x8c;
const SLOT_SET_AV_OBJECT: u32 = 0x90;

fn first_bucket_item(e: &Engine, size: u32, table: u32) -> u32 {
    for index in 0..size {
        let item = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        if item != 0 {
            return item;
        }
    }
    0
}

fn init_fixed_string_map(e: &mut Engine, map: u32, base_vtable: u32, vtable: u32) {
    e.mem.set_u32(map, base_vtable);
    e.mem.set_u32(map + 4, DEFAULT_HASH_BUCKETS);
    e.mem.set_u32(map + 0x0c, 0);
    let table = ni_alloc(e, DEFAULT_HASH_BYTES);
    let size = e.mem.u32(map + 4);
    e.mem.set_u32(map + 8, table);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, table, 0, size.wrapping_mul(4))
    );
    e.mem.set_u32(map, vtable);
}

// Typed from 00a6e540
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        crate::animation::FAMILY,
        0x00a8_4c70,
        crate::animation::notes::register_note(e, this, stream)
    )
}

// Typed from 00a6e550
pub fn map_set_item(e: &mut Engine, _this: Ptr, item: Ptr, key: Ptr, value: u32) {
    let handle = e.mem.u32(key.addr());
    let base = item.addr();
    if e.mem.u32(base + 4) != handle {
        name_add_ref(e, handle);
        let old = e.mem.u32(base + 4);
        name_release(e, old);
        e.mem.set_u32(base + 4, handle);
    }
    e.mem.set_u32(base + 8, value);
}

// Typed from 00a6e5b0
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d430,
        object::process_clone(e, this, cloning)
    );
    e.with_stack(0x10, |e, locals| {
        let clone_slot = locals.addr();
        let position = locals.addr() + 4;
        let key = locals.addr() + 8;
        let value = locals.addr() + 0x0c;
        let map = e.mem.u32(cloning.addr());
        e.mem.set_u32(clone_slot, 0);
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(clone_slot)));
        let clone = e.mem.u32(clone_slot);
        let scene = e.mem.u32(base + FIELD_SCENE);
        if scene != 0 {
            let map = e.mem.u32(cloning.addr());
            engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(scene), crate::word_as(clone_slot)));
            let cloned_scene = e.mem.u32(clone_slot);
            e.mem.set_u32(clone + FIELD_SCENE, cloned_scene);
        }
        if e.mem.u32(base + FIELD_MAP_COUNT) == 0 {
            return;
        }
        let first = first_bucket_item(
            e,
            e.mem.u32(base + FIELD_HASH_SIZE),
            e.mem.u32(base + FIELD_HASH_TABLE),
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(key, empty);
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                map_get_next(
                    e,
                    Ptr::new(base + FIELD_MAP),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value)
                )
            );
            let object = e.mem.u32(value);
            if e.mem.u32(key) != 0 && object != 0 {
                let map = e.mem.u32(cloning.addr());
                e.with_stack(4, |e, cloned| {
                    if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(object), crate::word_as(cloned)); registers map, object, cloned).bool() {
                        let cloned_object = e.mem.u32(cloned.addr());
                        e.vcall(clone, SLOT_SET_AV_OBJECT, &args![key, cloned_object]);
                    }
                });
            }
            let handle = e.mem.u32(key);
            name_release(e, handle);
        }
    });
}

// Typed from 00a6e6c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::particles::FAMILY,
        0x00a7_24d0,
        crate::particles::emitter_ctlr_data::link_object(e, this, stream)
    );
    let scene = e.mem.u32(base + FIELD_SCENE);
    e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![scene]);
    e.with_stack(0x10, |e, locals| {
        let position = locals.addr();
        let count = locals.addr() + 4;
        let value = locals.addr() + 8;
        let slot = locals.addr() + 0x0c;
        let items = e.mem.u32(base + FIELD_MAP_COUNT);
        e.mem.set_u32(count, items);
        stream_io_one(e, stream, true, count, 4, slot, 4);
        if e.mem.u32(base + FIELD_MAP_COUNT) == 0 {
            return;
        }
        let first = first_bucket_item(
            e,
            e.mem.u32(base + FIELD_HASH_SIZE),
            e.mem.u32(base + FIELD_HASH_TABLE),
        );
        e.mem.set_u32(position, first);
        if first == 0 {
            return;
        }
        loop {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(slot, empty);
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                map_get_next(
                    e,
                    Ptr::new(base + FIELD_MAP),
                    Ptr::new(position),
                    Ptr::new(slot),
                    Ptr::new(value)
                )
            );
            let key = e.mem.u32(slot);
            typed_call!(
                super::FAMILY,
                0x00a6_4160,
                super::stream::save_c_string(e, stream.cast(), key)
            );
            let object = e.mem.u32(value);
            e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![object]);
            name_release(e, key);
            if e.mem.u32(position) == 0 {
                break;
            }
        }
    });
}

// Typed from 00a6e7b0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base = this.addr();
    if !typed_call!(
        crate::render::FAMILY,
        0x00a8_8a50,
        crate::render::buffer_2d::is_equal(e, this.cast(), other)
    ) {
        return false;
    }
    let count = e.mem.u32(base + FIELD_MAP_COUNT);
    if e.mem.u32(other.addr() + FIELD_MAP_COUNT) != count {
        return false;
    }
    if count == 0 {
        return true;
    }
    let map = base + FIELD_MAP;
    let first = typed_call!(
        super::FAMILY,
        0x00ee_8ac0,
        super::gpu_program_cache::map_get_first_pos(e, Ptr::new(map))
    );
    if first == 0 {
        return true;
    }
    e.with_stack(0x0c, |e, locals| {
        let position = locals.addr();
        let value = locals.addr() + 4;
        let slot = locals.addr() + 8;
        e.mem.set_u32(position, first);
        loop {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(slot, empty);
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                map_get_next(
                    e,
                    Ptr::new(map),
                    Ptr::new(position),
                    Ptr::new(slot),
                    Ptr::new(value)
                )
            );
            let found = e
                .vcall(other.addr(), SLOT_GET_AV_OBJECT, &args![slot])
                .u32();
            let key = e.mem.u32(slot);
            name_release(e, key);
            if found == 0 {
                return false;
            }
            if e.mem.u32(position) == 0 {
                return true;
            }
        }
    })
}

// Typed from 00a6e870
pub fn recurse_and_add_objects(e: &mut Engine, object: Ptr, palette: Ptr) {
    let addr = object.addr();
    if addr == 0 || palette.is_null() {
        return;
    }
    if e.mem.u32(addr + 8) != 0 {
        e.vcall(palette.addr(), SLOT_SET_AV_OBJECT, &args![addr + 8, object]);
    }
    let node = e.vcall(addr, SLOT_IS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa6)) {
        let child = e.mem.u32(e.mem.u32(node + 0xa0) + index * 4);
        typed_call!(
            super::FAMILY,
            0x00a6_e870,
            recurse_and_add_objects(e, Ptr::new(child), palette)
        );
        index += 1;
    }
}

// Typed from 00a6e8e0
pub fn recurse_and_remove_objects(e: &mut Engine, object: Ptr, palette: Ptr) {
    let addr = object.addr();
    if addr == 0 || palette.is_null() {
        return;
    }
    if e.mem.u32(addr + 8) != 0 {
        e.vcall(palette.addr(), SLOT_SET_AV_OBJECT, &args![addr + 8, 0u32]);
    }
    let node = e.vcall(addr, SLOT_IS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa6)) {
        let child = e.mem.u32(e.mem.u32(node + 0xa0) + index * 4);
        typed_call!(
            super::FAMILY,
            0x00a6_e8e0,
            recurse_and_remove_objects(e, Ptr::new(child), palette)
        );
        index += 1;
    }
}

// Typed from 00a6ea40
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a8_8a40,
        crate::animation::forwarding::ni_interpolator_load_binary(e, this, stream)
    );
    let scene = typed_call!(
        super::FAMILY,
        0x00a6_4620,
        super::stream::resolve_link_id(e, stream.cast())
    );
    e.mem.set_u32(this.addr() + FIELD_SCENE, scene);
    e.with_stack(0x0c, |e, locals| {
        let count_word = locals.addr();
        let string = locals.addr() + 4;
        let handle = locals.addr() + 8;
        e.mem.set_u32(count_word, 0);
        stream_io_one(e, stream, false, count_word, 4, handle, 4);
        while e.mem.u32(count_word) != 0 {
            let remaining = e.mem.u32(count_word) - 1;
            e.mem.set_u32(count_word, remaining);
            e.mem.set_u32(string, 0);
            typed_call!(
                super::FAMILY,
                0x00a6_4ce0,
                super::stream::load_c_string(e, stream.cast(), Ptr::new(string))
            );
            let object = typed_call!(
                super::FAMILY,
                0x00a6_4620,
                super::stream::resolve_link_id(e, stream.cast())
            );
            let chars = e.mem.u32(string);
            if chars != 0 && object != 0 {
                let fixed = e.call(FIXED_STRING_FROM_CHARS, &args![chars]).u32();
                e.mem.set_u32(handle, fixed);
                e.vcall(this.addr(), SLOT_SET_AV_OBJECT, &args![handle, object]);
                let fixed = e.mem.u32(handle);
                name_release(e, fixed);
            }
            let chars = e.mem.u32(string);
            ni_free(e, chars);
        }
    });
}

// Typed from 00a6eb20
pub fn fixed_string_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), LOCAL_MAP_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, this)
    );
    e.mem.set_u32(this.addr(), LOCAL_MAP_BASE_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, this)
    );
    let table = e.mem.u32(this.addr() + 8);
    ni_free(e, table);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a6eb60
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::particles::FAMILY,
        0x00a7_24d0,
        crate::particles::emitter_ctlr_data::link_object(e, this, stream)
    );
    e.with_stack(0x20, |e, locals| {
        let local_map = locals.addr();
        let position = local_map + 0x10;
        let key = local_map + 0x14;
        let value = local_map + 0x18;
        let handle = local_map + 0x1c;
        init_fixed_string_map(e, local_map, LOCAL_MAP_BASE_VTABLE, LOCAL_MAP_VTABLE);
        let first = first_bucket_item(
            e,
            e.mem.u32(base + FIELD_HASH_SIZE),
            e.mem.u32(base + FIELD_HASH_TABLE),
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(key, empty);
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                map_get_next(
                    e,
                    Ptr::new(base + FIELD_MAP),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value)
                )
            );
            let old = e.mem.u32(key);
            let object = e.mem.u32(value);
            if old != 0 && object != 0 {
                let name = e.mem.u32(object + 8);
                if name != 0 && !cstr_equal(e, old, name) {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x00a6_e980,
                        crate::animation::controller_manager::fixed_string_map_set_at(
                            e,
                            Ptr::new(local_map),
                            Ptr::new(key),
                            Ptr::new(name)
                        )
                    );
                }
            }
            name_release(e, old);
        }
        let first = first_bucket_item(e, e.mem.u32(local_map + 4), e.mem.u32(local_map + 8));
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(key, empty);
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                map_get_next(
                    e,
                    Ptr::new(local_map),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value)
                )
            );
            let old = e.mem.u32(key);
            let name = e.mem.u32(value);
            if old != 0 && name != 0 {
                let fixed = e.call(FIXED_STRING_FROM_CHARS, &args![name]).u32();
                let bucket = old % e.mem.u32(base + FIELD_HASH_SIZE);
                e.mem.set_u32(handle, fixed);
                let mut item = e.mem.u32(e.mem.u32(base + FIELD_HASH_TABLE) + bucket * 4);
                let mut found = 0u32;
                while item != 0 {
                    if old == e.mem.u32(item + 4) {
                        found = e.mem.u32(item + 8);
                        break;
                    }
                    item = e.mem.u32(item);
                }
                typed_call!(
                    crate::animation::FAMILY,
                    0x00a6_e980,
                    crate::animation::controller_manager::fixed_string_map_set_at(
                        e,
                        Ptr::new(base + FIELD_MAP),
                        Ptr::new(handle),
                        Ptr::new(found)
                    )
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_0250,
                    crate::dispatch::unplaced_b_g2::ni_t_map_remove_at(
                        e,
                        crate::word_as(base + FIELD_MAP),
                        crate::word_as(key)
                    )
                );
                name_release(e, fixed);
            }
            name_release(e, old);
        }
        e.mem.set_u32(local_map, LOCAL_MAP_VTABLE);
        typed_call!(
            crate::animation::FAMILY,
            0x00aa_01f0,
            crate::animation::controller_manager::fixed_string_map_remove_all(
                e,
                Ptr::new(local_map)
            )
        );
        e.mem.set_u32(local_map, LOCAL_MAP_BASE_VTABLE);
        typed_call!(
            crate::animation::FAMILY,
            0x00aa_01f0,
            crate::animation::controller_manager::fixed_string_map_remove_all(
                e,
                Ptr::new(local_map)
            )
        );
        let table = e.mem.u32(local_map + 8);
        ni_free(e, table);
    });
}

// Typed from 00a6ed90
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a8_8a70,
        av_object_palette::get_viewer_strings(e, this, strings)
    );
    e.with_stack(0x10, |e, locals| {
        let position = locals.addr();
        let value = locals.addr() + 4;
        let slot = locals.addr() + 8;
        let class_name = e.global::<u32>(PALETTE_RTTI_NAME);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        let text = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, VIEWER_BUFFER_SIZE])
            .u32();
        let scene = e.mem.u32(base + FIELD_SCENE);
        let mut name = e.mem.u32(scene.wrapping_add(8));
        e.mem.set_u32(slot, text);
        if name == 0 {
            name = TEXT_UNKNOWN;
        }
        e.call(SPRINTF, &args![text, FORMAT_SCENE, name]);
        append_slot_viewer_text(e, strings, slot, text);
        if e.mem.u32(base + FIELD_MAP_COUNT) == 0 {
            return;
        }
        let map = base + FIELD_MAP;
        let first = first_bucket_item(
            e,
            e.mem.u32(base + FIELD_HASH_SIZE),
            e.mem.u32(base + FIELD_HASH_TABLE),
        );
        e.mem.set_u32(position, first);
        if first == 0 {
            return;
        }
        loop {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(slot, empty);
            typed_call!(
                super::FAMILY,
                0x00a8_f770,
                map_get_next(
                    e,
                    Ptr::new(map),
                    Ptr::new(position),
                    Ptr::new(slot),
                    Ptr::new(value)
                )
            );
            let text = e
                .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, VIEWER_BUFFER_SIZE])
                .u32();
            let key = e.mem.u32(slot);
            e.call(SPRINTF, &args![text, FORMAT_STRING, key]);
            store_viewer_string_inline(e, strings.addr(), text);
            name_release(e, key);
            if e.mem.u32(position) == 0 {
                break;
            }
        }
    });
}

// Typed from 00a6ef50
pub fn map_new_item(e: &mut Engine, _this: Ptr) -> u32 {
    let item = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, MAP_ITEM_SIZE])
        .u32();
    e.mem.set_u32(item.wrapping_add(4), 0);
    item
}

// Typed from 00a6ef70
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, NI_DEFAULT_AV_OBJECT_PALETTE_SIZE);
    if block == 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x00aa_1000,
            crate::animation::forwarding::ni_key_based_interpolator_copy_members(
                e,
                this,
                Ptr::NULL,
                cloning
            )
        );
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_DEFAULT_AV_OBJECT_PALETTE_VTABLE);
    init_fixed_string_map(
        e,
        block + FIELD_MAP,
        FIXED_STRING_MAP_BASE_VTABLE,
        FIXED_STRING_MAP_VTABLE,
    );
    e.mem.set_u32(block + FIELD_SCENE, 0);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_1000,
        crate::animation::forwarding::ni_key_based_interpolator_copy_members(
            e,
            this,
            Ptr::new(block),
            cloning
        )
    );
    Ptr::new(block)
}

// Typed from 00a8f770
pub fn map_get_next(e: &mut Engine, this: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let map = this.addr();
    let item = e.mem.u32(position.addr());
    let handle = e.mem.u32(item + 4);
    if e.mem.u32(key.addr()) != handle {
        name_add_ref(e, handle);
        let old = e.mem.u32(key.addr());
        name_release(e, old);
        e.mem.set_u32(key.addr(), handle);
    }
    let item_value = e.mem.u32(item + 8);
    e.mem.set_u32(value.addr(), item_value);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let size = e.mem.u32(map + 4);
    let mut index = e.mem.u32(item + 4) % size + 1;
    while index < size {
        let table = e.mem.u32(map + 8);
        let candidate = e.mem.u32(table + index * 4);
        if candidate != 0 {
            e.mem.set_u32(position.addr(), candidate);
            return;
        }
        index += 1;
    }
    e.mem.set_u32(position.addr(), 0);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_e540, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a6_e550, map_set_item(Ptr, Ptr, Ptr, u32)),
        entry!(0x00a6_e5b0, process_clone(Ptr, Ptr)),
        entry!(0x00a6_e6c0, save_binary(Ptr, Ptr)),
        entry!(0x00a6_e7b0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_e870, recurse_and_add_objects(Ptr, Ptr)),
        entry!(0x00a6_e8e0, recurse_and_remove_objects(Ptr, Ptr)),
        entry!(0x00a6_ea40, load_binary(Ptr, Ptr)),
        entry!(0x00a6_eb20, fixed_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_eb60, link_object(Ptr, Ptr)),
        entry!(0x00a6_ed90, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a6_ef50, map_new_item(Ptr) -> u32),
        entry!(0x00a6_ef70, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_f770, map_get_next(Ptr, Ptr, Ptr, Ptr)),
    ]
}
