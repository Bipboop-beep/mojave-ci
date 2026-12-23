//! BSTextureData holds an array of object links. Copying the array shares the objects.
use super::{
    extra_data,
    helpers::{create_tag, destroy_tag, ni_new, viewer_class_name, viewer_str},
    FAMILY,
};
use crate::{ai, anim_keys, cell_refs, dispatch, extra_data as containers, interface};
use engine_core::prelude::*;

const NAME: u32 = 0x0120_4374;
const VTABLE: u32 = 0x010c_30f4;
const ARRAY: u32 = 0xc;
const DATA: u32 = 4;
const SIZE: u32 = 8;
const CAPACITY: u32 = 12;

// Typed from 00c5f240
pub fn init_name(e: &mut Engine) {
    create_tag(e, NAME, 0x010c_3194);
}

// Typed from 00c5f2e0
pub fn release_name(e: &mut Engine) {
    destroy_tag(e, NAME);
}

// Typed from 00c5ecf0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let name = Ptr::new(e.global::<u32>(NAME));
    typed_call!(
        FAMILY,
        0x00a7_b440,
        extra_data::construct_with_name(e, this, name)
    );
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        interface::FAMILY,
        0x0075_3070,
        interface::caravan_menu::fn_00753070(e, Ptr::new(this.addr() + ARRAY))
    );
    this
}

// Typed from 00c5ed60
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        interface::FAMILY,
        0x0075_30a0,
        interface::caravan_menu::fn_007530a0(e, Ptr::new(this.addr() + ARRAY))
    );
    typed_call!(FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
}

fn allocate_texture(e: &mut Engine) -> Ptr {
    let block = ni_new(e, 0x1c);
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c5_ecf0, construct(e, Ptr::new(block)))
    }
}

// Typed from 00c5eed0
pub fn create(e: &mut Engine) -> Ptr {
    allocate_texture(e)
}

// Typed from 00c5ee00
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let clone = allocate_texture(e);
    typed_call!(FAMILY, 0x00c5_ee90, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c5ee90
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr, cloning: u32) {
    typed_call!(
        FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, target, cloning)
    );
    typed_call!(
        FAMILY,
        0x00c5_f500,
        copy_links(e, this.addr() + ARRAY, target.addr() + ARRAY)
    );
}

// Typed from 00c5f390
pub fn resize_links(e: &mut Engine, array: u32, count: u32, shrink: u8) {
    if count == 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0084_54f0,
            dispatch::refs::array_clear(e, Ptr::new(array), shrink)
        );
        return;
    }
    let capacity = e.mem.u32(array + CAPACITY);
    if count > capacity {
        if capacity == 0 {
            let buffer = e.vcall(array, 4, &args![count]).u32();
            e.mem.set_u32(array + DATA, buffer);
        } else {
            let old = e.mem.u32(array + SIZE);
            typed_call!(
                containers::FAMILY,
                0x0042_fc00,
                containers::arrays::reallocate_buffer(e, array, count, old)
            );
        }
        e.mem.set_u32(array + CAPACITY, count);
    } else if count < e.mem.u32(array + SIZE) {
        let mut removed = 0;
        while removed < e.mem.u32(array + SIZE).wrapping_sub(count) {
            removed += 1;
        }
        e.mem.set_u32(array + SIZE, count);
        if shrink != 0 && count <= e.mem.u32(array + CAPACITY) >> 2 {
            typed_call!(
                containers::FAMILY,
                0x0042_fc00,
                containers::arrays::reallocate_buffer(e, array, count, count)
            );
            e.mem.set_u32(array + CAPACITY, count);
        }
        return;
    }
    // The inlined pointer constructors only advance the cursor. Keep their size reads.
    let mut i = 0;
    while i < count.wrapping_sub(e.mem.u32(array + SIZE)) {
        i += 1;
    }
    e.mem.set_u32(array + SIZE, count);
}

fn each_slot(e: &mut Engine, array: u32, mut visit: impl FnMut(&mut Engine, u32, u32)) {
    let mut index = 0;
    while index < e.mem.u32(array + SIZE) {
        let slot = e.mem.u32(array + DATA).wrapping_add(index.wrapping_mul(4));
        visit(e, slot, index);
        index += 1;
    }
}

// Typed from 00c5f500
pub fn copy_links(e: &mut Engine, source: u32, target: u32) {
    let size = e.mem.u32(source + SIZE);
    typed_call!(FAMILY, 0x00c5_f390, resize_links(e, target, size, 1u8));
    each_slot(e, source, |e, slot, i| {
        let dest = e.mem.u32(target + DATA).wrapping_add(i.wrapping_mul(4));
        e.mem.set_u32(dest, e.mem.u32(slot));
    });
}

// Typed from 00c5ef50
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    let count = e.with_stack(4, |e, word| {
        typed_call!(
            anim_keys::FAMILY,
            0x00a2_6df0,
            anim_keys::key_ops::stream_read_u32(e, stream, word)
        );
        e.mem.i32(word.addr())
    });
    for _ in 0..count {
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
    }
    typed_call!(
        FAMILY,
        0x00c5_f390,
        resize_links(
            e,
            this.addr() + ARRAY,
            u32::from_ne_bytes(count.to_ne_bytes()),
            1u8
        )
    );
}

// Typed from 00c5efb0
pub fn link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a7_b3b0,
        extra_data::link_object(e, this, stream)
    );
    each_slot(e, this.addr() + ARRAY, |e, slot, _| {
        let linked = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        e.mem.set_u32(slot, linked);
    });
}

// Typed from 00c5f010
pub fn register(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00a7_b290,
        extra_data::register_streamables(e, this, stream)
    ) {
        return false;
    }
    each_slot(e, this.addr() + ARRAY, |e, slot, _| {
        let item = e.mem.u32(slot);
        e.vcall(item, 0x54, &args![stream]);
    });
    true
}

// Typed from 00c5f080
pub fn save(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    let array = this.addr() + ARRAY;
    let size = e.mem.u32(array + SIZE);
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), size);
        typed_call!(
            cell_refs::FAMILY,
            0x0044_adf0,
            cell_refs::lifecycle::ni_stream_save_binary_u32(e, stream, word)
        );
    });
    each_slot(e, array, |e, slot, _| {
        let item = e.mem.u32(slot);
        e.vcall(stream.addr(), 0x30, &args![item]);
    });
}

// Typed from 00c5f100
pub fn equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let a = this.addr() + ARRAY;
    if other == 0 || e.mem.u32(a + SIZE) != e.mem.u32(other + ARRAY + SIZE) {
        return false;
    }
    let mut offset = 0u32;
    while offset < e.mem.u32(a + SIZE) {
        let mine = e.mem.u32(a + DATA);
        let theirs = e.mem.u32(other + ARRAY + DATA);
        let bytes = offset.wrapping_mul(4);
        if e.mem.u32(mine.wrapping_add(bytes)) != e.mem.u32(theirs.wrapping_add(bytes)) {
            return false;
        }
        offset += 1;
    }
    true
}

fn append_texture_text(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    e.mem.set_u32(slot, text);
    typed_call!(
        ai::FAMILY,
        0x0096_a610,
        ai::playercharacter_p4::fn_0096a610(e, strings, slot)
    );
}

// Typed from 00c5f190
pub fn viewer(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(8, |e, slots| {
        let name = e.global::<u32>(0x0120_4378);
        let text = viewer_class_name(e, Ptr::new(name));
        append_texture_text(e, strings, slots.addr() + 4, text);
        each_slot(e, this.addr() + ARRAY, |e, slot, _| {
            let name = e.mem.u32(e.mem.u32(slot) + 8);
            let text = viewer_str(e, 0x010c_3188, Ptr::new(name));
            append_texture_text(e, strings, slots.addr(), text);
        });
    });
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c5_f240, init_name()),
        entry!(0x00c5_f2e0, release_name()),
        entry!(0x00c5_ecf0, construct(Ptr) -> Ptr),
        entry!(0x00c5_ed60, destruct(Ptr)),
        entry!(0x00c5_eed0, create() -> Ptr),
        entry!(0x00c5_ee00, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00c5_ee90, copy_members(Ptr, Ptr, u32)),
        entry!(0x00c5_f390, resize_links(u32, u32, u8)),
        entry!(0x00c5_f500, copy_links(u32, u32)),
        entry!(0x00c5_ef50, load(Ptr, Ptr)),
        entry!(0x00c5_efb0, link(Ptr, Ptr)),
        entry!(0x00c5_f010, register(Ptr, Ptr) -> bool),
        entry!(0x00c5_f080, save(Ptr, Ptr)),
        entry!(0x00c5_f100, equal(Ptr, u32) -> bool),
        entry!(0x00c5_f190, viewer(Ptr, Ptr)),
    ]
}
