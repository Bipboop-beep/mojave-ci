use crate::havok::actions::enter_scope;
use crate::havok::character_controller::release_ni_object;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const EXTRA_DATA_RTTI: u32 = 0x0126_8598;

// Typed from 00cc1990
pub fn bhk_extra_data_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let registered = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b290, crate::nimain::extra_data::register_streamables(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u8();
    let count = e.mem.u32(this.addr() + 0x1c);
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        if object != 0 {
            e.vcall(object, 0x54, &args![stream]);
        }
        index += 1;
    }
    registered
}

// Typed from 00cc1b40
pub fn set_size_grows_by_copying_entries_and_adding_references(
    e: &mut Engine,
    this: Ptr,
    new_size: u32,
) {
    let array = this.addr();
    if new_size == e.mem.u32(array + 8) {
        return;
    }
    if new_size < e.mem.u32(array + 0xc) {
        let mut index = new_size;
        loop {
            let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
            let object = e.mem.u32(slot);
            if object != 0 {
                release_ni_object(e, object);
                e.mem.set_u32(slot, 0);
                let count = e.mem.u32(array + 0x10);
                e.mem.set_u32(array + 0x10, count.wrapping_add(0xffff_ffff));
            }
            index += 1;
            if index >= e.mem.u32(array + 0xc) {
                break;
            }
        }
        e.mem.set_u32(array + 0xc, new_size);
    }
    let old_block = e.mem.u32(array + 4);
    e.mem.set_u32(array + 8, new_size);
    if new_size > 0 {
        let block = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(new_size.wrapping_mul(4))); registers new_size.wrapping_mul(4)).u32();
        e.mem.set_u32(array + 4, block);
        if e.mem.u32(array + 0xc) > 0 {
            let mut index = 0u32;
            loop {
                let new_block = e.mem.u32(array + 4);
                let offset = index.wrapping_mul(4);
                let existing = e.mem.u32(new_block.wrapping_add(offset));
                let wanted = e.mem.u32(old_block.wrapping_add(offset));
                if existing != wanted {
                    if existing != 0 {
                        release_ni_object(e, existing);
                    }
                    e.mem.set_u32(new_block.wrapping_add(offset), wanted);
                    if wanted != 0 {
                        e.call(INTERLOCKED_INCREMENT, &args![wanted.wrapping_add(4)]);
                    }
                }
                index += 1;
                if index >= e.mem.u32(array + 0xc) {
                    break;
                }
            }
        }
        let mut index = e.mem.u32(array + 0xc);
        if index < e.mem.u32(array + 8) {
            loop {
                let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
                let object = e.mem.u32(slot);
                if object != 0 {
                    release_ni_object(e, object);
                    e.mem.set_u32(slot, 0);
                }
                index += 1;
                if index >= e.mem.u32(array + 8) {
                    break;
                }
            }
        }
    } else {
        e.mem.set_u32(array + 4, 0);
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_10f0, crate::dispatch::object_callbacks::release(e, crate::word_as(old_block)); words old_block);
}

// Typed from 00cc1cf0
pub fn remove_all_releases_and_clears_every_entry(e: &mut Engine, this: Ptr) {
    let array = this.addr();
    let mut index = 0u32;
    if e.mem.u32(array + 0xc) > 0 {
        loop {
            let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
            let object = e.mem.u32(slot);
            if object != 0 {
                release_ni_object(e, object);
                e.mem.set_u32(slot, 0);
            }
            index += 1;
            if index >= e.mem.u32(array + 0xc) {
                break;
            }
        }
    }
    e.mem.set_u32(array + 0x10, 0);
    e.mem.set_u32(array + 0xc, 0);
}

// Typed from 00cc1f80
pub fn bhk_extra_data_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b580, crate::nimain::extra_data::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.global::<u32>(EXTRA_DATA_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    let count = e.mem.u32(this.addr() + 0x1c);
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        if object != 0 {
            e.vcall(object, 0x60, &args![strings]);
        }
        index += 1;
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc2120
pub fn copy_into_clone_adds_each_entry_clone_and_restores_the_scope(
    e: &mut Engine,
    this: Ptr,
    clone: u32,
    context: u32,
) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b330, crate::nimain::extra_data::copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(context)); words this, clone, context);
    let count = e.mem.u32(this.addr() + 0x1c);
    typed_call!(FAMILY,0x00cc_1b40, crate::havok::constraints_and_entities::bhkextradata_object::set_size_grows_by_copying_entries_and_adding_references(e, Ptr::new(clone + 0xc), count));
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        let copy = if object != 0 {
            e.vcall(object, 0x48, &args![context]).u32()
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x00cc_2080,
            crate::havok::world_shapes::bhkextradata_update_interlocked_increment(
                e,
                Ptr::new(clone),
                copy
            )
        );
        index += 1;
    }
    e.mem.set_u32(word, saved);
}
