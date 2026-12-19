use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NODE_NAME: u32 = 0x4c;

const CHILDREN: u32 = 0x30;

fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}

fn child_count(e: &Engine, node: u32) -> i32 {
    e.mem.i32(node + CHILDREN + 4)
}

const NOT_OWNED: u32 = 0x8000_0000;

fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00e0c690
pub fn the_child_search_tries_the_hint_first_and_then_every_child(
    e: &mut Engine,
    node: u32,
    name: u32,
    index: Ptr,
) -> bool {
    let hint = e.mem.i32(index.addr());
    if e.mem.i32(node + CHILDREN + 4) > hint {
        let data = e.mem.u32(node + CHILDREN);
        let child = e.mem.u32(data.wrapping_add((hint as u32).wrapping_mul(4)));
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(
                e,
                Ptr::new(child_name),
                Ptr::new(name)
            )
        ) as u32
            == 0
        {
            return true;
        }
    }
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(
                e,
                Ptr::new(child_name),
                Ptr::new(name)
            )
        ) as u32
            == 0
        {
            e.mem.set_u32(index.addr(), at);
            return true;
        }
        at += 1;
    }
    false
}

// Typed from 00e0cb80
pub fn the_named_child_lookup_can_fall_back_to_the_first_child(
    e: &mut Engine,
    node: u32,
    name: u32,
    first_if_none: u8,
) -> u32 {
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(child_name)
            )
        ) as u32
            == 0
        {
            return child;
        }
        at += 1;
    }
    if first_if_none != 0 && child_count(e, node) > 0 {
        return child_at(e, node, 0);
    }
    0
}

// Typed from 00e0cbe0
pub fn the_next_named_child_lookup_starts_after_the_given_child(
    e: &mut Engine,
    node: u32,
    after: u32,
    name: u32,
) -> u32 {
    let count = e.mem.i32(node + CHILDREN + 4);
    let mut index = 0i32;
    if count > 0 {
        let data = e.mem.u32(node + CHILDREN);
        while e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) != after {
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    index += 1;
    while index < count {
        let child = child_at(e, node, index as u32);
        let child_name = e.mem.u32(child + NODE_NAME);
        if typed_call!(
            FAMILY,
            0x00cb_0fa0,
            crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(
                e,
                Ptr::new(name),
                Ptr::new(child_name)
            )
        ) as u32
            == 0
        {
            return child;
        }
        index += 1;
        if index >= e.mem.i32(node + CHILDREN + 4) {
            break;
        }
    }
    0
}

// Typed from 00e0ccf0
pub fn the_hint_clearer_zeroes_one_word_of_each_element_and_the_word_at_0x10(
    e: &mut Engine,
    this: Ptr,
) {
    let this = this.addr();
    e.mem.set_u32(this + 0x10, 0);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 4) {
        let data = e.mem.u32(this);
        e.mem
            .set_u32(data.wrapping_add(index.wrapping_mul(12)) + 4, 0);
        index += 1;
    }
}

// Typed from 00e0d0a0
pub fn hk_monitor_stream_analyzer_node_destructor(e: &mut Engine, this: Ptr) {
    let node = this.addr();
    let mut at = 0u32;
    while (at as i32) < child_count(e, node) {
        let child = child_at(e, node, at);
        if child != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_eff0, crate::havok::components::hk_monitor_stream_analyzer_node_scalar_deleting_destructor(e,crate::word_as(child),crate::word_as(1u32)));
        }
        at += 1;
    }
    e.mem.set_u32(node + CHILDREN + 4, 0);
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(node + CHILDREN + 8);
    e.mem.set_u32(node + CHILDREN + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(node + CHILDREN);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
    e.mem.set_u32(node + CHILDREN, 0);
}
