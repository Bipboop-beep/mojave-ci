//! `NiScreenTexture` (`gamebryo-033`, 12 functions):
//! rect-set management, lifecycle, cloning, equality, linking, and binary streaming.

use super::color;
use super::helpers::{
    add_ref, assign_ref_counted, copy_words, ni_alloc, ni_free, ni_new, ni_sized_delete,
    release_ref, stream_io_one,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SCREEN_TEXTURE_RTTI: u32 = 0x011f_5ee0;
const NI_SCREEN_TEXTURE_VTABLE: u32 = 0x010a_048c;
const NI_SCREEN_TEXTURE_SIZE: u32 = 0x20;
const SCREEN_RECT_SIZE: u32 = 0x1c;
const SCREEN_RECT_WORDS: u32 = SCREEN_RECT_SIZE / 4;

const FIELD_RECTS: u32 = 0x08;
const FIELD_RECTS_USED: u32 = 0x10;
const FIELD_TEX_PROP: u32 = 0x14;
const FIELD_DIRTY_FLAGS: u32 = 0x18;
const FIELD_BUFF_DATA: u32 = 0x1c;

const RENDERER_SINGLETON: u32 = 0x011f_4748;
const RENDERER_PURGE_SCREEN_TEXTURE_SLOT: u32 = 0xfc;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const IS_EQUAL_SLOT: u32 = 0x5c;
const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;

fn append_rect(e: &mut Engine, set: u32, rect: u32) {
    let allocated = e.mem.u32(set + 4);
    if e.mem.u32(set + 8) == allocated {
        let size = if allocated == 0 {
            1
        } else {
            allocated.wrapping_mul(2)
        };
        typed_call!(
            super::FAMILY,
            0x00a9_5520,
            rect_set_realloc(e, Ptr::new(set), size)
        );
    }
    let used = e.mem.u32(set + 8);
    let to = e
        .mem
        .u32(set)
        .wrapping_add(used.wrapping_mul(SCREEN_RECT_SIZE));
    copy_words(e, to, rect, SCREEN_RECT_WORDS);
    e.mem.set_u32(set + 8, used.wrapping_add(1));
}

fn construct_base(e: &mut Engine, block: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_SCREEN_TEXTURE_VTABLE);
    for offset in [8u32, 0x0c, 0x10, 0x14] {
        e.mem.set_u32(block + offset, 0);
    }
}

// Typed from 00a954f0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let property = e.mem.u32(this.addr() + FIELD_TEX_PROP);
    e.vcall(property, REGISTER_STREAMABLES_SLOT, &args![stream]);
    true
}

// Typed from 00a95520
pub fn rect_set_realloc(e: &mut Engine, this: Ptr, size: u32) {
    let set = this.addr();
    if size == e.mem.u32(set + 4) {
        return;
    }
    let array = if size == 0 {
        0
    } else {
        let array = ni_alloc(e, size.wrapping_mul(SCREEN_RECT_SIZE));
        let mut i = 0u32;
        let mut offset = 0u32;
        while i < e.mem.u32(set + 8) {
            let from = e.mem.u32(set).wrapping_add(offset);
            copy_words(e, array.wrapping_add(offset), from, SCREEN_RECT_WORDS);
            i += 1;
            offset = offset.wrapping_add(SCREEN_RECT_SIZE);
        }
        array
    };
    let old = e.mem.u32(set);
    ni_free(e, old);
    e.mem.set_u32(set, array);
    e.mem.set_u32(set + 4, size);
}

// Typed from 00a95590
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NI_SCREEN_TEXTURE_VTABLE);
    let renderer = e.mem.u32(RENDERER_SINGLETON);
    if renderer != 0 {
        e.vcall(renderer, RENDERER_PURGE_SCREEN_TEXTURE_SLOT, &args![this]);
    }
    let property = e.mem.u32(base + FIELD_TEX_PROP);
    if property != 0 {
        release_ref(e, property);
    }
    let rects = e.mem.u32(base + FIELD_RECTS);
    ni_free(e, rects);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a955f0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SCREEN_TEXTURE_RTTI)
}

// Typed from 00a95600
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let property = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(e, this.addr() + FIELD_TEX_PROP, property);
}

// Typed from 00a95660
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let count = e.mem.u32(this.addr() + FIELD_RECTS_USED);
    if count != e.mem.u32(other.addr() + FIELD_RECTS_USED) {
        return false;
    }
    if count != 0 {
        let mine = e.mem.u32(this.addr() + FIELD_RECTS);
        let mut theirs = e.mem.u32(other.addr() + FIELD_RECTS);
        let gap = mine.wrapping_sub(theirs);
        let mut cursor = mine.wrapping_add(4);
        for _ in 0..count {
            let all_differ = e.mem.u16(gap.wrapping_add(theirs)) != e.mem.u16(theirs)
                && e.mem.u16(cursor.wrapping_sub(2)) != e.mem.u16(theirs.wrapping_add(2))
                && e.mem.u16(cursor) != e.mem.u16(theirs.wrapping_add(4))
                && e.mem.u16(cursor.wrapping_add(2)) != e.mem.u16(theirs.wrapping_add(6))
                && e.mem.u16(cursor.wrapping_add(4)) != e.mem.u16(theirs.wrapping_add(8))
                && e.mem.u16(cursor.wrapping_add(6)) != e.mem.u16(theirs.wrapping_add(0x0a));
            if all_differ {
                let differs = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_4c90,
                    crate::cell_refs::operations::bgsprimitive_query(
                        e,
                        Ptr::new(cursor.wrapping_add(8)),
                        Ptr::new(theirs.wrapping_add(0x0c))
                    )
                );
                if differs.to_le_bytes()[0] != 0 {
                    return false;
                }
            }
            cursor = cursor.wrapping_add(SCREEN_RECT_SIZE);
            theirs = theirs.wrapping_add(SCREEN_RECT_SIZE);
        }
    }
    let property = e.mem.u32(this.addr() + FIELD_TEX_PROP);
    let other_property = e.mem.u32(other.addr() + FIELD_TEX_PROP);
    e.vcall(property, IS_EQUAL_SLOT, &args![other_property])
        .bool()
}

// Typed from 00a95740
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a9_5590, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SCREEN_TEXTURE_SIZE);
    }
    this
}

// Typed from 00a95760
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d450,
        object::copy_members(e, this, clone, cloning_process)
    );
    let set = clone.addr().wrapping_add(FIELD_RECTS);
    e.with_stack(SCREEN_RECT_SIZE, |e, rect| {
        let mut i = 0u32;
        let mut offset = 0u32;
        while i < e.mem.u32(this.addr() + FIELD_RECTS_USED) {
            let from = e.mem.u32(this.addr() + FIELD_RECTS).wrapping_add(offset);
            copy_words(e, rect.addr(), from, SCREEN_RECT_WORDS);
            offset = offset.wrapping_add(SCREEN_RECT_SIZE);
            append_rect(e, set, rect.addr());
            i += 1;
        }
    });
    let slot = clone.addr().wrapping_add(FIELD_TEX_PROP);
    let old = e.mem.u32(slot);
    if old != e.mem.u32(this.addr() + FIELD_TEX_PROP) {
        if old != 0 {
            release_ref(e, old);
        }
        let property = e.mem.u32(this.addr() + FIELD_TEX_PROP);
        e.mem.set_u32(slot, property);
        if property != 0 {
            add_ref(e, property);
        }
    }
    let flags = e.mem.u16(this.addr() + FIELD_DIRTY_FLAGS);
    e.mem
        .set_u16(clone.addr().wrapping_add(FIELD_DIRTY_FLAGS), flags);
}

// Typed from 00a958b0
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_SCREEN_TEXTURE_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct_base(e, block);
    e.mem.set_u32(block + FIELD_BUFF_DATA, 0);
    e.mem.set_u16(block + FIELD_DIRTY_FLAGS, 0);
    Ptr::new(block)
}

// Typed from 00a958f0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    e.with_stack(0x28, |e, frame| {
        let count_local = frame.addr();
        let byte_count = count_local + 4;
        let rect = count_local + 8;
        let argument = count_local + 0x24;
        stream_io_one(e, stream, false, count_local, 4, argument, 4);
        let set = this.addr() + FIELD_RECTS;
        let mut i = 0u32;
        while i < e.mem.u32(count_local) {
            for offset in [0x0cu32, 0x10, 0x14, 0x18] {
                e.mem.set_u32(rect + offset, x87_store32(0.0));
            }
            for field in 0..6u32 {
                stream_io_one(e, stream, false, rect + field * 2, 2, byte_count, 2);
            }
            typed_call!(
                super::FAMILY,
                0x00a6_9800,
                color::color_a_load_binary(e, Ptr::new(rect + 0x0c), stream)
            );
            append_rect(e, set, rect);
            i += 1;
        }
    });
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00a95a90
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    e.with_stack(0x24, |e, frame| {
        let count_local = frame.addr();
        let byte_count = count_local + 0x0c;
        let color_slot = count_local + 0x10;
        let argument = count_local + 0x20;
        let used = e.mem.u32(this.addr() + FIELD_RECTS_USED);
        e.mem.set_u32(count_local, used);
        stream_io_one(e, stream, true, count_local, 4, argument, 4);
        let mut i = 0u32;
        let mut offset = 0u32;
        while i < e.mem.u32(count_local) {
            let rect = e.mem.u32(this.addr() + FIELD_RECTS).wrapping_add(offset);
            for field in 0..6u32 {
                stream_io_one(e, stream, true, rect + field * 2, 2, byte_count, 2);
            }
            copy_words(e, color_slot, rect + 0x0c, 4);
            typed_call!(
                super::FAMILY,
                0x00a6_98a0,
                color::color_a_save_binary(e, Ptr::new(color_slot), stream)
            );
            offset = offset.wrapping_add(SCREEN_RECT_SIZE);
            i += 1;
        }
    });
    let property = e.mem.u32(this.addr() + FIELD_TEX_PROP);
    e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![property]);
}

// Typed from 00a95c10
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let block = ni_new(e, NI_SCREEN_TEXTURE_SIZE);
    if block == 0 {
        typed_call!(
            super::FAMILY,
            0x00a9_5760,
            copy_members(e, this, Ptr::NULL, cloning_process)
        );
        return Ptr::NULL;
    }
    construct_base(e, block);
    e.mem.set_u16(block + FIELD_DIRTY_FLAGS, 0);
    e.mem.set_u32(block + FIELD_BUFF_DATA, 0);
    typed_call!(
        super::FAMILY,
        0x00a9_5760,
        copy_members(e, this, Ptr::new(block), cloning_process)
    );
    Ptr::new(block)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_54f0, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_5520, rect_set_realloc(Ptr, u32)),
        entry!(0x00a9_5590, destruct(Ptr)),
        entry!(0x00a9_55f0, get_rtti() -> Ptr),
        entry!(0x00a9_5600, link_object(Ptr, Ptr)),
        entry!(0x00a9_5660, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_5740, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_5760, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a9_58b0, create_object() -> Ptr),
        entry!(0x00a9_58f0, load_binary(Ptr, Ptr)),
        entry!(0x00a9_5a90, save_binary(Ptr, Ptr)),
        entry!(0x00a9_5c10, create_clone(Ptr, Ptr) -> Ptr),
    ]
}
