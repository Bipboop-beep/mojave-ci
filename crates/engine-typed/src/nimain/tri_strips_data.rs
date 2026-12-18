//! `NiTriStripsData`: strip data accessors, equality, allocation size, destructor, strip
//! replacement, binary streaming and viewer strings.

use super::helpers::{
    append_slot_viewer_text, low_u16, ni_alloc, ni_free, ni_sized_delete, stream_io_one,
    viewer_class_name, viewer_ptr, viewer_u16,
};
use super::{geometry_data, tri_based_geom_data};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTriStripsData` vtable, RTTI record and size.
const TRI_STRIPS_DATA_VTABLE: u32 = 0x0109_d8ac;
const TRI_STRIPS_DATA_RTTI: u32 = 0x011f_4a70;
const TRI_STRIPS_DATA_SIZE: u32 = 0x50;

/// `NiTriStripsData` field offsets.
const TRIANGLES_OFFSET: u32 = 0x40;
const STRIPS_OFFSET: u32 = 0x44;
const STRIP_LENGTHS_OFFSET: u32 = 0x48;
const STRIP_LISTS_OFFSET: u32 = 0x4c;

/// `NiObjectGroup` layout, size and `NiObject::GetGroup` vtable slot.
const GROUP_FREE_OFFSET: u32 = 0x08;
const GROUP_REF_COUNT_OFFSET: u32 = 0x0c;
const GROUP_SIZE: u32 = 0x10;
const SLOT_GET_GROUP: u32 = 0x80;

/// `NiStream` version offset and threshold adding the strip-lists presence byte.
const STREAM_VERSION_OFFSET: u32 = 0xd8;
const VERSION_HAS_LISTS_FLAG: u32 = 0x0a00_0111;

/// Viewer-string labels.
const TEXT_STRIPS: u32 = 0x0109_d984;
const TEXT_STRIP_LENGTHS: u32 = 0x0109_d970;
const TEXT_STRIP_LISTS: u32 = 0x0109_d960;

fn strip_list_length(e: &Engine, this: u32) -> u16 {
    let strips = e.mem.u16(this + STRIPS_OFFSET);
    strips
        .wrapping_add(strips)
        .wrapping_add(e.mem.u16(this + TRIANGLES_OFFSET))
}

fn release_group_ref(e: &mut Engine, group: u32) {
    let count = e
        .mem
        .u32(group.wrapping_add(GROUP_REF_COUNT_OFFSET))
        .wrapping_sub(1);
    e.mem
        .set_u32(group.wrapping_add(GROUP_REF_COUNT_OFFSET), count);
    if count == 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_a670,
            crate::geometry::nimain_lifecycle::pool_block_free(e, Ptr::new(group))
        );
        ni_sized_delete(e, group, GROUP_SIZE);
    }
}

fn allocate_strip_array(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    if e.vcall(this.addr(), SLOT_GET_GROUP, &args![]).u32() == 0 {
        return ni_alloc(e, size);
    }
    let group = e.vcall(this.addr(), SLOT_GET_GROUP, &args![]).u32();
    let block = e.mem.u32(group.wrapping_add(GROUP_FREE_OFFSET));
    let count = e.mem.u32(group.wrapping_add(GROUP_REF_COUNT_OFFSET));
    e.mem.set_u32(
        group.wrapping_add(GROUP_REF_COUNT_OFFSET),
        count.wrapping_add(1),
    );
    e.mem.set_u32(
        group.wrapping_add(GROUP_FREE_OFFSET),
        block.wrapping_add(size),
    );
    block
}

// Typed from 00a75f40
pub fn get_strip_data(
    e: &mut Engine,
    this: Ptr,
    strips: u32,
    strip_lengths: u32,
    strip_lists: u32,
    list_length: u32,
) {
    let base = this.addr();
    let count = e.mem.u16(base + STRIPS_OFFSET);
    e.mem.set_u16(strips, count);
    let lengths = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
    e.mem.set_u32(strip_lengths, lengths);
    let lists = e.mem.u32(base + STRIP_LISTS_OFFSET);
    e.mem.set_u32(strip_lists, lists);
    let length = strip_list_length(e, base);
    e.mem.set_u32(list_length, u32::from(length));
}

// Typed from 00a75f80
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a8_a9c0,
        tri_based_geom_data::is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    let (mine, theirs) = (this.addr(), other.addr());
    let strips = e.mem.u16(mine + STRIPS_OFFSET);
    if strips != e.mem.u16(theirs + STRIPS_OFFSET) {
        return false;
    }
    let count = u32::from(strips);
    if count != 0 {
        let a = e.mem.u32(mine + STRIP_LENGTHS_OFFSET);
        let b = e.mem.u32(theirs + STRIP_LENGTHS_OFFSET);
        for i in 0..count {
            if e.mem.u16(a.wrapping_add(i * 2)) != e.mem.u16(b.wrapping_add(i * 2)) {
                return false;
            }
        }
    }
    let count = u32::from(strip_list_length(e, mine));
    if count != 0 {
        let a = e.mem.u32(mine + STRIP_LISTS_OFFSET);
        let b = e.mem.u32(theirs + STRIP_LISTS_OFFSET);
        for i in 0..count {
            if e.mem.u16(a.wrapping_add(i * 2)) != e.mem.u16(b.wrapping_add(i * 2)) {
                return false;
            }
        }
    }
    true
}

// Typed from 00a76020
pub fn get_block_allocation_size(e: &mut Engine, this: Ptr) -> u32 {
    let strips = u32::from(e.mem.u16(this.addr() + STRIPS_OFFSET));
    let length = u32::from(strip_list_length(e, this.addr()));
    let own = (length + strips) * 2;
    let base_size = typed_call!(
        super::FAMILY,
        0x00a6_6f90,
        geometry_data::get_block_allocation_size(e, this)
    );
    base_size.wrapping_add(own)
}

// Typed from 00a76040
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, TRI_STRIPS_DATA_VTABLE);
    let group = typed_call!(
        super::FAMILY,
        0x00a6_69c0,
        geometry_data::get_group(e, this)
    );
    if group == 0 {
        let lengths = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
        ni_free(e, lengths);
        let lists = e.mem.u32(base + STRIP_LISTS_OFFSET);
        ni_free(e, lists);
    } else {
        for _ in 0..2 {
            let group = typed_call!(
                super::FAMILY,
                0x00a6_69c0,
                geometry_data::get_group(e, this)
            );
            release_group_ref(e, group);
        }
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_a990,
        crate::geometry::nimain_objects::tri_based_geom_data_destruct(e, this)
    );
}

// Typed from 00a760c0
pub fn replace_strips(e: &mut Engine, this: Ptr, strips: u32, lengths: u32, lists: u32) {
    let base = this.addr();
    if e.vcall(base, SLOT_GET_GROUP, &args![]).u32() != 0 {
        if lengths != e.mem.u32(base + STRIP_LENGTHS_OFFSET) {
            let group = e.vcall(base, SLOT_GET_GROUP, &args![]).u32();
            release_group_ref(e, group);
        }
        if lists != e.mem.u32(base + STRIP_LISTS_OFFSET) {
            let group = e.vcall(base, SLOT_GET_GROUP, &args![]).u32();
            release_group_ref(e, group);
        }
    } else {
        let old = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
        if lengths != old {
            ni_free(e, old);
        }
        let old = e.mem.u32(base + STRIP_LISTS_OFFSET);
        if lists != old {
            ni_free(e, old);
        }
    }
    let strips_u16 = low_u16(strips);
    e.mem.set_u16(base + STRIPS_OFFSET, strips_u16);
    e.mem.set_u32(base + STRIP_LENGTHS_OFFSET, lengths);
    e.mem.set_u32(base + STRIP_LISTS_OFFSET, lists);
    e.mem.set_u16(base + TRIANGLES_OFFSET, 0);
    for i in 0..u32::from(strips_u16) {
        let length = e.mem.u16(lengths.wrapping_add(i * 2)).wrapping_sub(2);
        let triangles = e.mem.u16(base + TRIANGLES_OFFSET).wrapping_add(length);
        e.mem.set_u16(base + TRIANGLES_OFFSET, triangles);
    }
}

// Typed from 00a761a0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a7_6040, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_STRIPS_DATA_SIZE);
    }
    this
}

// Typed from 00a761c0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a8_aa30,
        tri_based_geom_data::load_binary(e, this, stream)
    );
    e.with_stack(8, |e, frame| {
        let argument = frame.addr();
        let local = argument + 4;
        e.mem.set_u32(argument, stream.addr());
        e.mem.set_u32(local, base);
        let strips_at = base + STRIPS_OFFSET;
        stream_io_one(e, stream, false, strips_at, 2, argument, 2);
        if e.mem.u16(strips_at) == 0 {
            return;
        }
        let size = u32::from(e.mem.u16(strips_at)) * 2;
        let lengths = allocate_strip_array(e, this, size);
        e.mem.set_u32(base + STRIP_LENGTHS_OFFSET, lengths);
        let size = u32::from(e.mem.u16(strips_at)) * 2;
        let lengths = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
        stream_io_one(e, stream, false, lengths, size, local, 2);
        if e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET) < VERSION_HAS_LISTS_FLAG {
            e.mem.set_u8(argument, 1);
        } else {
            stream_io_one(e, stream, false, argument, 1, local, 1);
            if e.mem.u8(argument) == 0 {
                return;
            }
        }
        let count = e
            .mem
            .u16(strips_at)
            .wrapping_mul(2)
            .wrapping_add(e.mem.u16(base + TRIANGLES_OFFSET));
        let size = u32::from(count) * 2;
        let lists = allocate_strip_array(e, this, size);
        e.mem.set_u32(base + STRIP_LISTS_OFFSET, lists);
        let lists = e.mem.u32(base + STRIP_LISTS_OFFSET);
        stream_io_one(e, stream, false, lists, size, local, 2);
    });
}

// Typed from 00a76340
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a8_aa70,
        tri_based_geom_data::save_binary(e, this, stream)
    );
    e.with_stack(8, |e, frame| {
        let argument = frame.addr();
        let local = argument + 4;
        e.mem.set_u32(argument, stream.addr());
        e.mem.set_u32(local, base);
        let strips_at = base + STRIPS_OFFSET;
        stream_io_one(e, stream, true, strips_at, 2, argument, 2);
        let strips = e.mem.u16(strips_at);
        if strips == 0 {
            return;
        }
        let lengths = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
        stream_io_one(e, stream, true, lengths, u32::from(strips) * 2, local, 2);
        let has_lists = e.mem.u32(base + STRIP_LISTS_OFFSET) != 0;
        e.mem.set_u8(argument, u8::from(has_lists));
        stream_io_one(e, stream, true, argument, 1, local, 1);
        if e.mem.u8(argument) == 0 {
            return;
        }
        let count = e
            .mem
            .u16(strips_at)
            .wrapping_mul(2)
            .wrapping_add(e.mem.u16(base + TRIANGLES_OFFSET));
        let lists = e.mem.u32(base + STRIP_LISTS_OFFSET);
        stream_io_one(e, stream, true, lists, u32::from(count) * 2, local, 2);
    });
}

// Typed from 00a76430
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_aab0,
        tri_based_geom_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(TRI_STRIPS_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);

        let count = e.mem.u16(this.addr() + STRIPS_OFFSET);
        let text = viewer_u16(e, TEXT_STRIPS, count);
        append_slot_viewer_text(e, strings, slot, text);

        for (name, field) in [
            (TEXT_STRIP_LENGTHS, STRIP_LENGTHS_OFFSET),
            (TEXT_STRIP_LISTS, STRIP_LISTS_OFFSET),
        ] {
            let pointer = e.mem.u32(this.addr() + field);
            let text = viewer_ptr(e, name, pointer);
            append_slot_viewer_text(e, strings, slot, text);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_5f40, get_strip_data(Ptr, u32, u32, u32, u32)),
        entry!(0x00a7_5f80, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_6020, get_block_allocation_size(Ptr) -> u32),
        entry!(0x00a7_6040, destruct(Ptr)),
        entry!(0x00a7_60c0, replace_strips(Ptr, u32, u32, u32)),
        entry!(0x00a7_61a0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_61c0, load_binary(Ptr, Ptr)),
        entry!(0x00a7_6340, save_binary(Ptr, Ptr)),
        entry!(0x00a7_6430, get_viewer_strings(Ptr, Ptr)),
    ]
}
