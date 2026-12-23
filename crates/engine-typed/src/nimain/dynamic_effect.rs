//! `NiDynamicEffect`: constructor, destructor, RTTI, equality, node-list draining,
//! streaming and viewer strings.

use super::helpers::{
    append_viewer_class_name, drain_pointer_list_to_pool, enter_spin_lock, leave_spin_lock,
    ni_sized_delete, store_viewer_string_inline, stream_io_one, viewer_ptr, INTERLOCKED_INCREMENT,
    NI_SPRINTF, POOL_FREE_LIST, POOL_LOCK, POOL_LOCK_COUNT,
};
use super::layout::NiTPointerList;
use super::{av_object, geometry};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiDynamicEffect` vtable, size, RTTI record and global index counter.
const DYNAMIC_EFFECT_VTABLE: u32 = 0x0109_c174;
const DYNAMIC_EFFECT_SIZE: u32 = 0xc4;
const DYNAMIC_EFFECT_RTTI: u32 = 0x011f_4988;
const NEXT_INDEX_COUNTER: u32 = 0x011a_9b58;

/// `NiDynamicEffect` PC field offsets (Xbox PDB offsets minus 0x24).
const FIELD_ON: u32 = 0x9c;
const FIELD_EFFECT_TYPE: u32 = 0x9d;
const FIELD_INDEX: u32 = 0xa0;
const FIELD_PUSH_COUNT: u32 = 0xa4;
const FIELD_REV_ID: u32 = 0xa8;
const AFFECTED_NODES: u32 = 0xac;
const UNAFFECTED_NODES: u32 = 0xb8;
const DEFAULT_EFFECT_TYPE: u8 = 0xff;

/// `NiTPointerList` and `NiTListItem` field offsets.
const LIST_TAIL: u32 = 0x04;
const LIST_COUNT: u32 = 0x08;
const NODE_PREV: u32 = 0x04;
const NODE_ITEM: u32 = 0x08;

/// `NiStream` version thresholds and vtable slot.
const STREAM_FILE_VERSION: u32 = 0xd8;
const LEGACY_NODE_COUNT_VERSION: u32 = 0x0401_0000;
const UNAFFECTED_LINKS_VERSION: u32 = 0x0a00_010e;
const ON_FLAG_VERSION: u32 = 0x0a01_0066;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// Callees not yet native and viewer-string format addresses.
const FORMAT_AFFECTED_NODE: u32 = 0x0109_c264;
const FORMAT_UNAFFECTED_NODE: u32 = 0x0109_c250;
const VIEWER_BUFFER_SIZE: u32 = 0x40;

/// Checks whether two pointer lists have non-null items in matching node positions.
fn same_list_item_presence(e: &Engine, mine: u32, theirs: u32) -> bool {
    let mut node = e.mem.u32(mine);
    let mut other = e.mem.u32(theirs);
    while node != 0 {
        let item = e.mem.u32(node + NODE_ITEM);
        let next = e.mem.u32(node);
        let other_item = e.mem.u32(other.wrapping_add(NODE_ITEM));
        other = e.mem.u32(other);
        if (item != 0) != (other_item != 0) {
            return false;
        }
        node = next;
    }
    true
}

/// Allocates a list node from the shared `NiTListItem` pool, refilling if empty, and prepends it
/// to the list at `list`.
fn prepend_pooled_node(e: &mut Engine, list: u32, item: u32) {
    enter_spin_lock(e, POOL_LOCK);
    let mut node = e.global::<u32>(POOL_FREE_LIST);
    if node == 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043a080,
            crate::forms::forms_016::refill(e)
        );
        node = e.global::<u32>(POOL_FREE_LIST);
    }
    let next_free = e.mem.u32(node);
    e.set_global::<u32>(POOL_FREE_LIST, next_free);
    e.mem.set_u32(node + NODE_ITEM, 0);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + NODE_PREV, 0);
    leave_spin_lock(e, POOL_LOCK, POOL_LOCK_COUNT);

    e.mem.set_u32(node + NODE_ITEM, item);
    e.mem.set_u32(node + NODE_PREV, 0);
    let head = e.mem.u32(list);
    e.mem.set_u32(node, head);
    if head != 0 {
        e.mem.set_u32(head + NODE_PREV, node);
    } else {
        e.mem.set_u32(list + LIST_TAIL, node);
    }
    let count = e.mem.u32(list + LIST_COUNT).wrapping_add(1);
    e.mem.set_u32(list + LIST_COUNT, count);
    e.mem.set_u32(list, node);
}

// Typed from 00a68d80
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_a260,
        av_object::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let base = this.addr();
    let other = other.addr();
    for list in [AFFECTED_NODES, UNAFFECTED_NODES] {
        let count = e.mem.u32(base + list + LIST_COUNT);
        if count != e.mem.u32(other.wrapping_add(list + LIST_COUNT)) {
            return false;
        }
        if count != 0 && !same_list_item_presence(e, base + list, other.wrapping_add(list)) {
            return false;
        }
    }
    true
}

// Typed from 00a68e30
pub fn clear_unaffected_nodes(e: &mut Engine, this: Ptr) {
    drain_pointer_list_to_pool(
        e,
        Ptr::<NiTPointerList>::new(this.addr() + UNAFFECTED_NODES),
    );
}

// Typed from 00a68ea0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a510,
        av_object::load_binary(e, this.cast(), stream)
    );
    e.with_stack(12, |e, frame| {
        let count_word = frame.addr();
        let item = count_word + 4;
        let slot = count_word + 8;
        e.mem.set_u32(slot, s);
        if e.mem.u32(s + STREAM_FILE_VERSION) >= ON_FLAG_VERSION {
            stream_io_one(e, stream, false, slot, 1, count_word, 1);
            let on = e.mem.u8(slot) != 0;
            e.mem.set_u8(this.addr() + FIELD_ON, u8::from(on));
        }
        if e.mem.u32(s + STREAM_FILE_VERSION) < LEGACY_NODE_COUNT_VERSION {
            stream_io_one(e, stream, false, slot, 4, count_word, 4);
            let mut index: i32 = 0;
            while index < e.mem.u32(slot) as i32 {
                stream_io_one(e, stream, false, item, 4, count_word, 4);
                index += 1;
            }
        }
    });
    if e.mem.u32(s + STREAM_FILE_VERSION) >= UNAFFECTED_LINKS_VERSION {
        typed_call!(
            super::FAMILY,
            0x00a6_4670,
            super::stream::read_multiple_link_ids(e, stream.cast())
        );
    }
}

// Typed from 00a68f80
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a900,
        av_object::save_binary(e, this.cast(), stream)
    );
    let on = e.mem.u8(base + FIELD_ON);
    let count = e.mem.u32(base + UNAFFECTED_NODES + LIST_COUNT);
    let saved = e.with_stack(0x0c, |e, locals| {
        let word = locals.addr();
        e.mem.set_u8(word, on);
        stream_io_one(e, stream, true, word, 1, word + 8, 1);
        e.mem.set_u32(word + 4, count);
        stream_io_one(e, stream, true, word + 4, 4, word + 8, 4);
        e.mem.u32(word + 4)
    });
    if (saved as i32) <= 0 {
        return;
    }
    let mut node = e.mem.u32(base + UNAFFECTED_NODES + LIST_TAIL);
    while node != 0 {
        let item = e.mem.u32(node + NODE_ITEM);
        node = e.mem.u32(node + NODE_PREV);
        e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![item]);
    }
}

// Typed from 00a69030
pub fn destruct(e: &mut Engine, this: Ptr) {
    destruct_body(e, this);
}

fn destruct_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, DYNAMIC_EFFECT_VTABLE);
    typed_call!(super::FAMILY, 0x00a6_8e30, clear_unaffected_nodes(e, this));
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, base + UNAFFECTED_NODES)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, base + AFFECTED_NODES)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a390,
        crate::scene::node::object_drop(e, this)
    );
}

// Typed from 00a69060
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(DYNAMIC_EFFECT_RTTI)
}

// Typed from 00a69070
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_a7f0,
        av_object::link_object(e, this.cast(), stream)
    );
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < UNAFFECTED_LINKS_VERSION {
        return;
    }
    let mut remaining = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    );
    while remaining != 0 {
        remaining = remaining.wrapping_sub(1);
        let object = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        if object != 0 {
            prepend_pooled_node(e, this.addr() + UNAFFECTED_NODES, object);
        }
    }
}

// Typed from 00a69140
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_ad00,
        av_object::get_viewer_strings(e, this.cast(), strings.cast())
    );
    append_viewer_class_name(e, DYNAMIC_EFFECT_RTTI, strings);
    if e.mem.u32(base + AFFECTED_NODES + LIST_COUNT) == 0 {
        return;
    }
    let mut index = 0u32;
    for (list, format) in [
        (AFFECTED_NODES, FORMAT_AFFECTED_NODE),
        (UNAFFECTED_NODES, FORMAT_UNAFFECTED_NODE),
    ] {
        let mut node = e.mem.u32(base + list);
        while node != 0 {
            let item = e.mem.u32(node + NODE_ITEM);
            node = e.mem.u32(node);
            let text = e.with_stack(VIEWER_BUFFER_SIZE, |e, buffer| {
                e.call(
                    NI_SPRINTF,
                    &args![buffer, VIEWER_BUFFER_SIZE, format, index],
                );
                viewer_ptr(e, buffer.addr(), item)
            });
            store_viewer_string_inline(e, strings.addr(), text);
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 00a69320
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_aa20,
        crate::scene::node::object_new(e, this)
    );
    e.mem.set_u32(base, DYNAMIC_EFFECT_VTABLE);
    e.mem.set_u8(base + FIELD_EFFECT_TYPE, DEFAULT_EFFECT_TYPE);
    e.mem.set_u32(base + FIELD_PUSH_COUNT, 0);
    e.mem.set_u8(base + FIELD_ON, 1);
    e.mem.set_u32(base + FIELD_REV_ID, 1);
    for offset in [
        AFFECTED_NODES + LIST_COUNT,
        AFFECTED_NODES,
        AFFECTED_NODES + LIST_TAIL,
        UNAFFECTED_NODES + LIST_COUNT,
        UNAFFECTED_NODES,
        UNAFFECTED_NODES + LIST_TAIL,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    let index = e
        .call(INTERLOCKED_INCREMENT, &args![NEXT_INDEX_COUNTER])
        .u32();
    e.mem.set_u32(base + FIELD_INDEX, index);
    this
}

// Typed from 00a69390
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), DYNAMIC_EFFECT_SIZE);
    }
    this
}

/// JIP H05 seam: copies all four bytes at +0x9C (including JIP's two light bytes at +0x9E..+0x9F).
const JIP_H05_COPY_WORD_SITE: u32 = 0x00a6_8d6b;

// Typed from 00a68d40
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, cloning: u32) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_ac90,
        geometry::av_object_copy_members(e, this, Ptr::new(clone), Ptr::new(cloning))
    );
    let push_count = e.mem.u32(base + FIELD_PUSH_COUNT);
    e.mem.set_u32(clone + FIELD_PUSH_COUNT, push_count);
    let rev_id = e.mem.u32(base + FIELD_REV_ID);
    e.mem.set_u32(clone + FIELD_REV_ID, rev_id);
    // Preserve JIP H05 seam: copy the full word at +0x9C when JIP is installed and the site answers.
    let copy_word = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(JIP_H05_COPY_WORD_SITE, &[]).is_some();
    if copy_word {
        let word = e.mem.u32(base + FIELD_ON);
        e.mem.set_u32(clone + FIELD_ON, word);
    } else {
        let on = e.mem.u8(base + FIELD_ON);
        e.mem.set_u8(clone + FIELD_ON, on);
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_8d40, copy_members(Ptr, u32, u32)),
        entry!(0x00a6_8d80, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_8e30, clear_unaffected_nodes(Ptr)),
        entry!(0x00a6_8ea0, load_binary(Ptr, Ptr)),
        entry!(0x00a6_8f80, save_binary(Ptr, Ptr)),
        entry!(0x00a6_9030, destruct(Ptr)),
        entry!(0x00a6_9060, get_rtti() -> Ptr),
        entry!(0x00a6_9070, link_object(Ptr, Ptr)),
        entry!(0x00a6_9140, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a6_9320, construct(Ptr) -> Ptr),
        entry!(0x00a6_9390, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
