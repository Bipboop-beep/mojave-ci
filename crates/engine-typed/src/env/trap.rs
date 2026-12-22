//! Trap broad-phase listeners, trigger links and their event queues.
use super::FAMILY;
use crate::{cell_refs, havok};
use engine_core::prelude::*;

// Typed from 0062db40
pub fn find_trigger(e: &mut Engine, head: Ptr, key: u32) -> Ptr {
    Ptr::new(typed_call!(
        havok::FAMILY,
        0x0062_0810,
        havok::zone_target::find_link(e, head, key)
    ))
}
// Typed from 0062df60
pub fn find_reference(e: &mut Engine, head: Ptr, id: u32) -> Ptr {
    Ptr::new(typed_call!(
        cell_refs::FAMILY,
        0x0057_c400,
        cell_refs::reference_updates::tesobjectrefr_get(e, head, id)
    ))
}
// Typed from 0062d6f0
pub fn construct_phantom_listener(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0104_e3d0);
    this
}
// Typed from 0062d680
pub fn construct_bhk_listener(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0061_f4d0,
        crate::havok::unplaced_a_006::bhk_entity_listener_construct(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let phantom = this.addr().wrapping_add(0x14);
    typed_call!(FAMILY,0x0062_d6f0,construct_phantom_listener(e,Ptr::new(phantom)); inline);
    e.mem.set_u32(this.addr(), 0x0104_e3a4);
    e.mem.set_u32(phantom, 0x0104_e38c);
    this
}
// Typed from 0062d5c0
pub fn construct_trap_listener(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        havok::FAMILY,
        0x0061_ffb0,
        havok::zone_target::listener_construct(e, this)
    );
    let base = this.addr();
    typed_call!(FAMILY,0x0062_d680,construct_bhk_listener(e,Ptr::new(base.wrapping_add(8))); inline);
    for (offset, table) in [
        (0, 0x0104_e37c),
        (8, 0x0104_e350),
        (0x1c, 0x0104_e338),
        (0x20, 0),
    ] {
        e.mem.set_u32(base.wrapping_add(offset), table);
    }
    this
}
// Typed from 0062d990
pub fn next_trigger(e: &mut Engine, link: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, link))
}
// Typed from 0062d2f0
pub fn embedded_shape(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x160))
}
// Typed from 0062e150
pub fn element_address(e: &mut Engine, array: Ptr, index: u32) -> u32 {
    e.mem.u32(array.addr()).wrapping_add(index.wrapping_mul(16))
}
// Typed from 0062e120
pub fn store_empty(e: &mut Engine, array: Ptr, out: Ptr) -> Ptr {
    let empty = u8::from(e.mem.u32(array.addr().wrapping_add(4)) == 0);
    typed_call!(
        havok::FAMILY,
        0x0062_2570,
        havok::cell_mopp::construct_bool(e, out, empty)
    );
    out
}
// Typed from 0062dfa0
pub fn construct_queue_base(e: &mut Engine, this: Ptr) -> Ptr {
    for (offset, value) in [(0, 0x0104_e3f4), (12, 0), (4, 0), (8, 0)] {
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    this
}
// Typed from 0062c750
pub fn construct_pointer_queue(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY,0x0062_dfa0,construct_queue_base(e,this); inline);
    e.mem.set_u32(this.addr(), 0x0104_e308);
    this
}
// Typed from 0062c6e0
pub fn construct_event_queue(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY,0x0062_c750,construct_pointer_queue(e,this); inline);
    e.mem.set_u32(this.addr(), 0x0104_e2f8);
    this
}
// Typed from 0062c640
pub fn construct_reference_list(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY,0x0062_c6e0,construct_event_queue(e,Ptr::new(base.wrapping_add(12))); inline);
    const CAPACITY: u32 = 20;
    e.mem.set_u32(base.wrapping_add(8), CAPACITY);
    e.mem.set_u32(base.wrapping_add(4), 0);
    let storage = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, CAPACITY * 8)
    )
    .addr();
    e.mem.set_u32(base, storage);
    this
}
// Typed from 0062dc50
pub fn construct_trigger(e: &mut Engine, this: Ptr, source: u32, key: u32) -> Ptr {
    typed_call!(
        havok::FAMILY,
        0x0062_0720,
        havok::zone_target::initialize_link(e, this, source, key)
    );
    typed_call!(FAMILY,0x0062_c640,construct_reference_list(e,Ptr::new(this.addr().wrapping_add(16))); inline);
    this
}
// Typed from 0062e2f0
pub fn append_event(e: &mut Engine, queue: Ptr, node: Ptr) {
    let tail_slot = queue.addr().wrapping_add(8);
    e.mem.set_u32(node.addr(), 0);
    let previous = e.mem.u32(tail_slot);
    e.mem.set_u32(node.addr().wrapping_add(4), previous);
    let tail = e.mem.u32(tail_slot);
    let link = if tail == 0 {
        queue.addr().wrapping_add(4)
    } else {
        tail
    };
    e.mem.set_u32(link, node.addr());
    e.mem.set_u32(tail_slot, node.addr());
    let count = queue.addr().wrapping_add(12);
    e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
}
// Typed from 0062e060
pub fn enqueue_event(e: &mut Engine, queue: Ptr, value: Ptr) {
    let node = e.vcall(queue.addr(), 4, &[]).u32();
    let payload = e.mem.u32(value.addr());
    e.mem.set_u32(node.wrapping_add(8), payload);
    typed_call!(FAMILY,0x0062_e2f0,append_event(e,queue,Ptr::new(node));inline);
}
// Typed from 0062e0a0
pub fn remove_front(e: &mut Engine, queue: Ptr) -> u32 {
    let base = queue.addr();
    let head = base.wrapping_add(4);
    let node = e.mem.u32(head);
    let next = e.mem.u32(node);
    e.mem.set_u32(head, next);
    let back_link = if next == 0 {
        base.wrapping_add(8)
    } else {
        next.wrapping_add(4)
    };
    e.mem.set_u32(back_link, 0);
    let item = e.mem.u32(node.wrapping_add(8));
    e.vcall(base, 8, &args![node]);
    let count = base.wrapping_add(12);
    e.mem.set_u32(count, e.mem.u32(count).wrapping_sub(1));
    item
}
// Typed from 0062cb60
pub fn poll_event(e: &mut Engine, list: Ptr) -> u32 {
    let queue = Ptr::new(list.addr().wrapping_add(12));
    if typed_call!(
        crate::pathing::FAMILY,
        0x0069_b080,
        crate::pathing::vertex_map::map_is_empty(e, queue)
    ) {
        return 0;
    }
    typed_call!(FAMILY,0x0062_e0a0,remove_front(e,queue);inline)
}
// Typed from 0062d570
pub fn contains_reference(e: &mut Engine, list: Ptr, reference: Ptr) -> bool {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let count = e.mem.i32(list.addr().wrapping_add(4));
    (0..count).any(|i| {
        let entry = e
            .mem
            .u32(list.addr())
            .wrapping_add((i as u32).wrapping_mul(8));
        e.mem.u32(entry) == id
    })
}
// Typed from 0062d550
pub fn trigger_contains(e: &mut Engine, trigger: Ptr, reference: Ptr) -> bool {
    let list = Ptr::new(trigger.addr().wrapping_add(16));
    typed_call!(FAMILY,0x0062_d570,contains_reference(e,list,reference);inline)
}
// Typed from 0062df20
pub fn listener_contains(e: &mut Engine, listener: Ptr, reference: Ptr, key: u32) -> bool {
    let chain = Ptr::new(e.mem.u32(listener.addr().wrapping_add(32)));
    let trigger = typed_call!(FAMILY,0x0062_df60,find_reference(e,chain,key);inline);
    !trigger.is_null()
        && typed_call!(FAMILY,0x0062_d550,trigger_contains(e,trigger,reference);inline)
}
const REFERENCE_STRIDE: u32 = 8;

fn reference_slot(e: &Engine, list: Ptr, index: u32) -> u32 {
    e.mem
        .u32(list.addr())
        .wrapping_add(index.wrapping_mul(REFERENCE_STRIDE))
}

// The padding in each slot is left alone, including during reallocation.
fn copy_reference(e: &mut Engine, from: u32, to: u32) {
    let id = e.mem.u32(from);
    e.mem.set_u32(to, id);
    let flag = e.mem.u8(from.wrapping_add(4));
    e.mem.set_u8(to.wrapping_add(4), flag);
}

fn emit_event(e: &mut Engine, list: Ptr, id: u32, kind: u32) {
    let event = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    e.mem.set_u32(event.wrapping_add(4), kind);
    e.mem.set_u32(event, id);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), event);
        let queue = Ptr::new(list.addr().wrapping_add(12));
        typed_call!(FAMILY,0x0062_e060,enqueue_event(e,queue,slot);inline);
    });
}

// Typed from 0062cb90
/// Retire unseen contacts. A shifted entry still needs to be examined.
pub fn finish_contacts(e: &mut Engine, list: Ptr) {
    let count = list.addr().wrapping_add(4);
    let mut index = 0i32;
    while index < e.mem.i32(count) {
        let entry = reference_slot(e, list, index as u32);
        let flag = entry.wrapping_add(4);
        if e.mem.u8(flag) != 0 {
            e.mem.set_u8(flag, 0);
            index += 1;
            continue;
        }
        let id = e.mem.u32(entry);
        emit_event(e, list, id, 2);
        let mut dst = index;
        while dst < e.mem.i32(count).wrapping_sub(1) {
            let from = reference_slot(e, list, dst as u32 + 1);
            let to = reference_slot(e, list, dst as u32);
            copy_reference(e, from, to);
            dst += 1;
        }
        e.mem.set_i32(count, e.mem.i32(count).wrapping_sub(1));
    }
}

fn grow_contacts(e: &mut Engine, list: Ptr) {
    let capacity = list.addr().wrapping_add(8);
    let doubled = e.mem.u32(capacity).wrapping_mul(2);
    let bytes = doubled.saturating_mul(REFERENCE_STRIDE);
    let fresh = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, bytes)
    )
    .addr();
    let mut i = 0i32;
    while i < e.mem.i32(capacity) {
        let from = reference_slot(e, list, i as u32);
        copy_reference(
            e,
            from,
            fresh.wrapping_add((i as u32).wrapping_mul(REFERENCE_STRIDE)),
        );
        i += 1;
    }
    e.mem.set_u32(capacity, doubled);
    let old = Ptr::new(e.mem.u32(list.addr()));
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, old)
    );
    e.mem.set_u32(list.addr(), fresh);
}

// Typed from 0062c9d0
/// Only the first observation of an existing contact returns true.
pub fn mark_contact(e: &mut Engine, list: Ptr, reference: Ptr) -> bool {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let count = list.addr().wrapping_add(4);
    for i in 0..e.mem.i32(count) {
        let entry = reference_slot(e, list, i as u32);
        if e.mem.u32(entry) == id {
            let flag = entry.wrapping_add(4);
            if e.mem.u8(flag) != 0 {
                return false;
            }
            e.mem.set_u8(flag, 1);
            return true;
        }
    }
    if e.mem.u32(count) == e.mem.u32(list.addr().wrapping_add(8)) {
        grow_contacts(e, list);
    }
    let slot = reference_slot(e, list, e.mem.u32(count));
    e.mem.set_u32(slot, id);
    let flag = reference_slot(e, list, e.mem.u32(count)).wrapping_add(4);
    e.mem.set_u8(flag, 1);
    e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
    emit_event(e, list, id, 1);
    false
}
fn release_block(e: &mut Engine, address: u32) {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(address))
    );
}
fn drain_events(e: &mut Engine, queue: Ptr) {
    while !typed_call!(
        crate::pathing::FAMILY,
        0x0069_b080,
        crate::pathing::vertex_map::map_is_empty(e, queue)
    ) {
        let event = typed_call!(FAMILY,0x0062_e0a0,remove_front(e,queue);inline);
        release_block(e, event);
    }
}
// Typed from 0062c980
pub fn reset_contacts(e: &mut Engine, list: Ptr) {
    e.mem.set_u32(list.addr().wrapping_add(4), 0);
    drain_events(e, Ptr::new(list.addr().wrapping_add(12)));
}
// Typed from 0062e040
pub fn destroy_queue_base(e: &mut Engine, queue: Ptr) {
    e.mem.set_u32(queue.addr(), 0x0104_e3f4);
}
// Typed from 0062e290
pub fn clear_queue(e: &mut Engine, queue: Ptr) {
    let base = queue.addr();
    let mut node = e.mem.u32(base + 4);
    while node != 0 {
        // A virtual release may overwrite the link in the freed node.
        let next = e.mem.u32(node);
        e.vcall(base, 8, &args![node]);
        node = next;
    }
    e.mem.set_u32(base + 12, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
}

// Typed from 0062dfe0
pub fn destroy_pointer_queue(e: &mut Engine, queue: Ptr) {
    e.mem.set_u32(queue.addr(), 0x0104_e308);
    typed_call!(FAMILY, 0x0062_e290, clear_queue(e, queue));
    typed_call!(FAMILY,0x0062_e040,destroy_queue_base(e,queue);inline);
}
// Typed from 0062c700
pub fn destroy_event_queue(e: &mut Engine, queue: Ptr) {
    typed_call!(FAMILY,0x0062_dfe0,destroy_pointer_queue(e,queue);inline);
}
// Typed from 0062c7a0
pub fn destroy_reference_list(e: &mut Engine, list: Ptr) {
    let base = list.addr();
    e.mem.set_u32(base.wrapping_add(4), 0);
    let storage = e.mem.u32(base);
    if storage != 0 {
        release_block(e, storage);
    }
    e.mem.set_u32(base, 0);
    let queue = Ptr::new(base.wrapping_add(12));
    drain_events(e, queue);
    typed_call!(FAMILY,0x0062_c700,destroy_event_queue(e,queue);inline);
}
// Typed from 0062d9e0
pub fn destroy_trigger(e: &mut Engine, trigger: Ptr) {
    let list = Ptr::new(trigger.addr().wrapping_add(16));
    typed_call!(FAMILY,0x0062_c7a0,destroy_reference_list(e,list);inline);
}
// Typed from 0062d9b0
pub fn delete_trigger(e: &mut Engine, trigger: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_d9e0,destroy_trigger(e,trigger);inline);
    if flags & 1 != 0 {
        release_block(e, trigger.addr());
    }
    trigger
}
// Typed from 0062d920
pub fn clear_triggers(e: &mut Engine, listener: Ptr) {
    let head = listener.addr().wrapping_add(32);
    let mut link = e.mem.u32(head);
    while link != 0 {
        let current = Ptr::new(link);
        link = typed_call!(FAMILY,0x0062_d990,next_trigger(e,current);inline);
        typed_call!(FAMILY,0x0062_d9b0,delete_trigger(e,current,1u32);inline);
    }
    e.mem.set_u32(head, 0);
}
// Typed from 0062d740
pub fn destroy_phantom(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0104_e3d0);
}
// Typed from 0062d760
pub fn destroy_bhk(e: &mut Engine, this: Ptr) {
    let phantom = Ptr::new(this.addr().wrapping_add(20));
    typed_call!(FAMILY,0x0062_d740,destroy_phantom(e,phantom);inline);
    typed_call!(
        cell_refs::FAMILY,
        0x0055_45f0,
        cell_refs::lifecycle::tesobjectcell_destruct_2(e, this)
    );
}
// Typed from 0062d8a0
pub fn destroy_listener(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x0104_e37c);
    e.mem.set_u32(base.wrapping_add(8), 0x0104_e350);
    e.mem.set_u32(base.wrapping_add(28), 0x0104_e338);
    typed_call!(FAMILY,0x0062_d920,clear_triggers(e,this);inline);
    let bhk = Ptr::new(base.wrapping_add(8));
    typed_call!(FAMILY,0x0062_d760,destroy_bhk(e,bhk);inline);
    typed_call!(
        havok::FAMILY,
        0x0062_0110,
        havok::zone_target::listener_destructor_body(e, this)
    );
}
// Typed from 0062d870
pub fn delete_listener(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_d8a0,destroy_listener(e,this);inline);
    if flags & 1 != 0 {
        release_block(e, this.addr());
    }
    this
}
// Typed from 0062d6c0
pub fn delete_bhk(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_d760,destroy_bhk(e,this);inline);
    if flags & 1 != 0 {
        release_block(e, this.addr());
    }
    this
}
// Typed from 0062d710
pub fn delete_phantom(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_d740,destroy_phantom(e,this);inline);
    if flags & 1 != 0 {
        release_block(e, this.addr());
    }
    this
}
// Typed from 0062d330
pub fn reset_pair(e: &mut Engine, this: Ptr) {
    let flag = Ptr::new(this.addr().wrapping_add(4));
    typed_call!(
        havok::FAMILY,
        0x0062_2570,
        havok::cell_mopp::construct_bool(e, flag, 0u8)
    );
}
// Typed from 0062d3c0
pub fn construct_pair(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0104_e328);
    let flag = this.addr().wrapping_add(4);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, flag));
    typed_call!(FAMILY,0x0062_d330,reset_pair(e,this);inline);
    this
}
// Typed from 0062e1d0
pub fn initialize_hits(e: &mut Engine, array: Ptr, count: u32) -> Ptr {
    let buffer = array.addr().wrapping_add(12);
    typed_call!(
        FAMILY,
        0x0062_e230,
        borrow_hit_storage(e, array, buffer, count, 16u32)
    );
    array
}
// Typed from 0062d310
pub fn reset_all_pairs(e: &mut Engine, this: Ptr) {
    let hits = Ptr::new(this.addr().wrapping_add(8));
    typed_call!(
        havok::FAMILY,
        0x0062_6870,
        havok::bodies::clear_count(e, hits)
    );
    typed_call!(FAMILY,0x0062_d330,reset_pair(e,this);inline);
}
// Typed from 0062d350
pub fn construct_all_pairs(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY,0x0062_d3c0,construct_pair(e,this);inline);
    e.mem.set_u32(this.addr(), 0x0104_e318);
    let hits = Ptr::new(this.addr().wrapping_add(8));
    typed_call!(FAMILY,0x0062_e1d0,initialize_hits(e,hits,0u32);inline);
    typed_call!(FAMILY,0x0062_d310,reset_all_pairs(e,this);inline);
    this
}
// Typed from 0062e260
pub fn release_hit_buffer(e: &mut Engine, array: Ptr) {
    e.with_stack(4, |e, tag| {
        e.mem.set_u8(tag.addr(), 0);
        let allocator = typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(e, tag, array.addr())
        );
        typed_call!(
            FAMILY,
            0x0062_e350,
            release_hit_array(e, array, Ptr::new(allocator))
        );
    });
}
// Typed from 0062e170
pub fn destroy_hit_storage(e: &mut Engine, array: Ptr) {
    typed_call!(FAMILY,0x0062_e260,release_hit_buffer(e,array);inline);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, array.addr())
    );
}
// Typed from 0062df80
pub fn destroy_hits(e: &mut Engine, array: Ptr) {
    typed_call!(FAMILY,0x0062_e170,destroy_hit_storage(e,array);inline);
}
// Typed from 0062d420
pub fn destroy_pair(e: &mut Engine, collector: Ptr) {
    e.mem.set_u32(collector.addr(), 0x0104_e328);
}
// Typed from 0062d4b0
pub fn destroy_all_pairs(e: &mut Engine, collector: Ptr) {
    e.mem.set_u32(collector.addr(), 0x0104_e318);
    let array = Ptr::new(collector.addr().wrapping_add(8));
    typed_call!(FAMILY,0x0062_df80,destroy_hits(e,array);inline);
    typed_call!(FAMILY,0x0062_d420,destroy_pair(e,collector);inline);
}
// Typed from 0062d470
pub fn free_all_pairs(e: &mut Engine, block: u32) {
    if block == 0 {
        return;
    }
    let router = typed_call!(havok::FAMILY, 0x00c8_5750, havok::agents::memory_router(e));
    let allocator = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, Ptr::new(router))
    );
    e.vcall(allocator, 8, &args![block, 0x114u32]);
}
// Typed from 0062c720
pub fn delete_event_queue(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_c700,destroy_event_queue(e,this);inline);
    if flags & 1 != 0 {
        release_block(e, this.addr());
    }
    this
}
// Typed from 0062c770
pub fn delete_pointer_queue(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_dfe0,destroy_pointer_queue(e,this);inline);
    if flags & 1 != 0 {
        release_block(e, this.addr());
    }
    this
}
// Typed from 0062e200
pub fn delete_queue_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_e040,destroy_queue_base(e,this);inline);
    if flags & 1 != 0 {
        release_block(e, this.addr());
    }
    this
}
// Typed from 0062d3f0
pub fn delete_pair(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_d420,destroy_pair(e,this);inline);
    if flags & 1 != 0 {
        typed_call!(
            havok::FAMILY,
            0x0062_10d0,
            havok::camera_caster::cd_point_collector_free(e, this.addr())
        );
    }
    this
}
// Typed from 0062d440
pub fn delete_all_pairs(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_d4b0,destroy_all_pairs(e,this);inline);
    if flags & 1 != 0 {
        typed_call!(FAMILY,0x0062_d470,free_all_pairs(e,this.addr());inline);
    }
    this
}
// Typed from 0062c5a0
pub fn run_targets(e: &mut Engine, trap: Ptr) {
    let mut target = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, trap)
    );
    while target != 0 {
        e.vcall(target, 0, &args![trap]);
        let link = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, target.wrapping_add(16))
        );
        if link == 0 {
            break;
        }
        target = link.wrapping_sub(16);
    }
}
// Typed from 0062c600
pub fn run_target(e: &mut Engine, entry: Ptr, trap: u32) {
    let target = typed_call!(
        leaf::FAMILY,
        0x0084_e3a0,
        leaf::word_at_c(e, entry.addr().wrapping_add(16))
    );
    e.vcall(target, 0x18c, &args![trap, entry]);
}
// Typed from 0062d640
pub fn phantom_changed(e: &mut Engine, this: Ptr, phantom: u32) {
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, phantom)) != 0 {
        for slot in [8, 4] {
            e.vcall(this.addr(), slot, &args![phantom]);
        }
    }
}
// Typed from 0062d7c0
pub fn create_zone(e: &mut Engine, _listener: Ptr, key: u32, value: u32) -> u32 {
    let storage = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 24u32)
    );
    if storage.is_null() {
        return 0;
    }
    typed_call!(FAMILY,0x0062_d840,construct_zone(e,storage,key,value);inline).addr()
}
// Typed from 0062d840
pub fn construct_zone(e: &mut Engine, entry: Ptr, key: u32, value: u32) -> Ptr {
    typed_call!(
        havok::FAMILY,
        0x0061_fc10,
        havok::run_0061fba0::zone_entry_construct(e, entry, key, value)
    );
    e.mem.set_u32(entry.addr(), 0x0104_e3e8);
    entry
}
fn qualifying_pair(e: &mut Engine, pair: u32) -> Option<(u32, u32)> {
    let resolve = |e: &mut Engine, offset: u32| {
        let collidable = e.mem.u32(pair.wrapping_add(offset));
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b4e0,
            crate::env::shape::collidable_reference(e, crate::word_as(collidable))
        )
        .addr()
    };
    let first = resolve(e, 0x48);
    let second = resolve(e, 0x20);
    if first == 0 || second == 0 || !e.vcall(second, 0x100, &[]).bool() {
        return None;
    }
    Some((first, second))
}
// Typed from 0062dc80
pub fn begin_pair(e: &mut Engine, this: Ptr, pair: u32) -> bool {
    let Some((first, second)) = qualifying_pair(e, pair) else {
        return false;
    };
    let listener = Ptr::new(this.addr().wrapping_sub(8));
    typed_call!(
        havok::FAMILY,
        0x0062_0340,
        havok::zone_target::register_contact(
            e,
            listener,
            Ptr::new(pair),
            first,
            second,
            0u32,
            true
        )
    ) != 0
}
// Typed from 0062dd20
pub fn end_pair(e: &mut Engine, this: Ptr, pair: u32) -> bool {
    let Some((_, second)) = qualifying_pair(e, pair) else {
        return false;
    };
    let key = e.mem.u32(pair.wrapping_add(0x48));
    let listener = Ptr::new(this.addr().wrapping_sub(8));
    typed_call!(
        havok::FAMILY,
        0x0062_0680,
        havok::zone_target::detach_by_key(e, listener, key, second)
    );
    true
}
// Typed from 0062ddb0
pub fn object_listener(e: &mut Engine, object: Ptr) -> u32 {
    if object.is_null() {
        return 0;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, object.addr())
    );
    if cell == 0 {
        return 0;
    }
    let world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, cell)
    );
    if world == 0 {
        return 0;
    }
    let listener = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, world));
    if listener == 0 {
        0
    } else {
        listener.wrapping_sub(8)
    }
}
fn trigger_by_key(e: &mut Engine, this: Ptr, key: u32) -> Option<Ptr> {
    let mut node = e.mem.u32(this.addr().wrapping_add(32));
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, node)) == key {
            return Some(Ptr::new(node));
        }
        node = typed_call!(FAMILY,0x0062_d990,next_trigger(e,Ptr::new(node));inline);
    }
    None
}
// Typed from 0062dee0
pub fn has_trigger(e: &mut Engine, this: Ptr, key: u32) -> bool {
    trigger_by_key(e, this, key).is_some()
}
fn script_word(e: &mut Engine, owner: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, owner)
    )
}
fn lookup(e: &mut Engine, id: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, id)
    )
}
fn signal(e: &mut Engine, form: u32, word: u32, flag: u32) -> u8 {
    // SetActionFlag can be replaced by an extension. Preserve its low return byte.
    e.call(0x005a_c750, &args![form, word, flag]).u8()
}
fn notify_owner(e: &mut Engine, owner: Ptr, form: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0057_2e10,
        cell_refs::components::tesobjectrefr_invoke_in_order(e, owner, form)
    );
}
// Typed from 0062c860
/// Snapshot the IDs before any callback can modify the contact list.
pub fn force_leave(e: &mut Engine, list: Ptr, trigger: Ptr) {
    let size = list.addr().wrapping_add(4);
    let length = e.mem.u32(size);
    if length == 0 {
        return;
    }
    let bytes = length.saturating_mul(4);
    let ids = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, bytes)
    )
    .addr();
    let count = e.mem.u32(size);
    let mut index = 0i32;
    while index < e.mem.i32(size) {
        let id = e.mem.u32(reference_slot(e, list, index as u32));
        e.mem
            .set_u32(ids.wrapping_add((index as u32).wrapping_mul(4)), id);
        index += 1;
    }
    let word = script_word(e, trigger.addr());
    for index in 0..count {
        let id = e.mem.u32(ids.wrapping_add(index.wrapping_mul(4)));
        let form = lookup(e, id);
        if form != 0 && e.vcall(form, 0xf0, &[]).bool() {
            signal(e, form, word, 0x4000_0000);
            notify_owner(e, trigger, form);
            typed_call!(
                crate::game_update::FAMILY,
                0x0056_5870,
                crate::game_update::scripts::reference_run_script(e, trigger.addr())
            );
        }
    }
    release_block(e, ids);
}
// Typed from 0062d510
pub fn clear_entry(e: &mut Engine, entry: Ptr) {
    let state = e.mem.u32(0x011d_df38);
    let list = Ptr::new(entry.addr().wrapping_add(16));
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, state)
    ) {
        let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry));
        typed_call!(FAMILY,0x0062_c860,force_leave(e,list,Ptr::new(owner));inline);
    }
    typed_call!(FAMILY,0x0062_c980,reset_contacts(e,list);inline);
}
// Typed from 0062de90
pub fn clear_current(e: &mut Engine, listener: Ptr, key: u32) {
    if let Some(entry) = trigger_by_key(e, listener, key) {
        typed_call!(FAMILY,0x0062_d510,clear_entry(e,entry);inline);
    }
}

fn collision_layer(e: &mut Engine, source: u32, require_chain: Option<u32>) -> Option<(u32, u32)> {
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, Ptr::new(source))
    );
    e.with_stack(4, |e, slot| {
        let filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, object)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, slot, filter)
        );
        if require_chain.is_some_and(|head| e.mem.u32(head) == 0) {
            return None;
        }
        let layer = typed_call!(havok::FAMILY, 0x0043_b4d0, havok::filter::layer_of(e, slot));
        Some((object.addr(), layer))
    })
}
// Typed from 0062db60
pub fn add_phantom(e: &mut Engine, this: Ptr, source: u32) {
    let Some((object, 0xc | 0x16 | 0x18)) = collision_layer(e, source, None) else {
        return;
    };
    let reference = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b4e0,
        crate::env::shape::collidable_reference(e, crate::word_as(object))
    )
    .addr();
    if reference == 0 {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 44u32)
    );
    let entry = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY,0x0062_dc50,construct_trigger(e,block,reference,object);inline)
    };
    let slot = this.addr().wrapping_add(4);
    let head = e.mem.u32(slot);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, entry, head)
    );
    e.mem.set_u32(slot, entry.addr());
}
// Typed from 0062da90
pub fn remove_phantom(e: &mut Engine, this: Ptr, source: u32) {
    let slot = this.addr().wrapping_add(4);
    let Some((object, 0xc | 0x16 | 0x18)) = collision_layer(e, source, Some(slot)) else {
        return;
    };
    let head = Ptr::new(e.mem.u32(slot));
    let entry = typed_call!(FAMILY,0x0062_db40,find_trigger(e,head,object);inline);
    if entry.is_null() {
        return;
    }
    let old = e.mem.u32(slot);
    let new_head = typed_call!(
        havok::FAMILY,
        0x0062_07a0,
        havok::zone_target::unlink_target(e, entry, old)
    );
    e.mem.set_u32(slot, new_head);
    typed_call!(FAMILY,0x0062_d9b0,delete_trigger(e,entry,1u32);inline);
}
// Typed from 0062da00
pub fn remove_body(e: &mut Engine, this: Ptr, source: u32) {
    let Some((object, layer @ (0xe | 0x10 | 0x1e))) = collision_layer(e, source, None) else {
        return;
    };
    let reference = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b4e0,
        crate::env::shape::collidable_reference(e, crate::word_as(object))
    )
    .addr();
    if reference == 0 {
        return;
    }
    let owner = Ptr::new(this.addr().wrapping_sub(8));
    if layer == 0x1e {
        typed_call!(
            havok::FAMILY,
            0x0062_0130,
            havok::zone_target::remove_target(e, owner, Ptr::new(reference))
        );
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x0057_6800,
            cell_refs::operations::tesobjectrefr_invoke_in_order(e, owner, reference)
        );
    }
}
fn body_contact(e: &mut Engine, entry: Ptr, body: u32) -> u8 {
    if body == 0 {
        return 0;
    }
    let reference = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b4e0,
        crate::env::shape::collidable_reference(e, crate::word_as(body))
    )
    .addr();
    if reference == 0 {
        return 0;
    }
    let ignored = e.vcall(reference, 0x100, &[]).bool()
        && typed_call!(
            crate::forms::FAMILY,
            0x004b_59f0,
            crate::forms::operations::globalfunc_query_in_order(e, Ptr::new(body))
        ) != 0;
    let forced =
        e.vcall(reference, 0x22c, &args![0u32]).bool() || e.vcall(reference, 0x230, &[]).bool();
    if ignored && !forced {
        return 0;
    }
    let list = Ptr::new(entry.addr().wrapping_add(16));
    if !typed_call!(FAMILY,0x0062_c9d0,mark_contact(e,list,Ptr::new(reference));inline) {
        return 0;
    }
    let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry));
    let word = script_word(e, owner);
    signal(e, reference, word, 0x1000_0000)
}

fn array_empty(e: &mut Engine, array: Ptr) -> bool {
    e.with_stack(4, |e, slot| {
        let out = typed_call!(FAMILY,0x0062_e120,store_empty(e,array,slot);inline);
        typed_call!(
            cell_refs::FAMILY,
            0x0056_09f0,
            cell_refs::fields::tesobjectrefr_read_i8(e, out)
        )
    })
}

fn lock_step(e: &mut Engine, lock: u32) {
    if lock != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, lock)
        );
    }
}

fn visit_contacts(e: &mut Engine, entry: Ptr, array: Ptr, pairs: bool) -> u8 {
    if array_empty(e, array) {
        return 0;
    }
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, array)) as i32;
    let mut changed = 0;
    for i in 0..count {
        let slot = if pairs {
            let hit = typed_call!(FAMILY,0x0062_e150,element_address(e,array,i as u32);inline);
            hit.wrapping_add(8)
        } else {
            typed_call!(
                FAMILY,
                0x0062_9ab0,
                super::loadedareabound::fn_00629ab0(e, array, i)
            )
            .addr()
        };
        let body = e.mem.u32(slot);
        changed |= body_contact(e, entry, body);
    }
    changed
}

fn phantom_contacts(e: &mut Engine, entry: Ptr, phantom: u32) -> u8 {
    let lock = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, phantom));
    lock_step(e, lock);
    let kind = e.vcall(phantom, 0x14, &[]).u32();
    lock_step(e, lock);
    if kind == 1 {
        let shape = typed_call!(FAMILY,0x0062_d2f0,embedded_shape(e,Ptr::new(phantom));inline);
        if array_empty(e, shape) {
            return 0;
        }
        e.with_stack(0x11c, |e, collector| {
            typed_call!(FAMILY,0x0062_d350,construct_all_pairs(e,collector);inline);
            typed_call!(FAMILY,0x0062_d310,reset_all_pairs(e,collector);inline);
            lock_step(e, lock);
            e.vcall(phantom, 0x44, &args![collector, 0u32]);
            lock_step(e, lock);
            let hits = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, collector.addr())
            );
            let changed = visit_contacts(e, entry, Ptr::new(hits), true);
            typed_call!(FAMILY,0x0062_d4b0,destroy_all_pairs(e,collector);inline);
            changed
        })
    } else if e.vcall(phantom, 0x14, &[]).u32() == 0 {
        let list = typed_call!(
            cell_refs::FAMILY,
            0x0045_c650,
            cell_refs::tes_p2::fn_0045c650(e, Ptr::new(phantom))
        );
        visit_contacts(e, entry, list, false)
    } else {
        0
    }
}

// Typed from 0062cc90
pub fn update_trigger(e: &mut Engine, entry: Ptr, _elapsed_bits: u32) -> u8 {
    let reference = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry));
    if reference == 0
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
        || e.vcall(reference, 0x1d0, &[]).u32() == 0
    {
        return 0;
    }
    let world = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    let phantom = typed_call!(
        crate::forms::FAMILY,
        0x004b_59d0,
        crate::forms::methods::globalfunc_get_step_2(e, Ptr::new(world))
    );
    let mut changed = phantom_contacts(e, entry, phantom);
    let list = Ptr::new(entry.addr().wrapping_add(16));
    typed_call!(FAMILY,0x0062_cb90,finish_contacts(e,list);inline);
    let event = typed_call!(FAMILY,0x0062_cb60,poll_event(e,list);inline);
    if event != 0 {
        let flag = if e.mem.u32(event.wrapping_add(4)) == 1 {
            0x2000_0000
        } else {
            0x4000_0000
        };
        let id = e.mem.u32(event);
        let form = lookup(e, id);
        release_block(e, event);
        if form != 0 {
            let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry));
            let word = script_word(e, owner);
            changed |= signal(e, form, word, flag);
            let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry));
            notify_owner(e, Ptr::new(owner), form);
        }
    }
    changed
}

// Typed from 0062de20
pub fn update_listener(e: &mut Engine, this: Ptr, seconds: f32) {
    let mut entry = e.mem.u32(this.addr().wrapping_add(24));
    while entry != 0 {
        let elapsed = x87_quiet_bits(seconds.to_bits());
        typed_call!(FAMILY,0x0062_cc90,update_trigger(e,Ptr::new(entry),elapsed);inline);
        entry = typed_call!(FAMILY,0x0062_d990,next_trigger(e,Ptr::new(entry));inline);
    }
    let mut target = e.mem.u32(this.addr().wrapping_sub(4));
    while target != 0 {
        e.vcall(target, 4, &[]);
        target = typed_call!(
            havok::FAMILY,
            0x0062_0180,
            havok::zone_target::next_target(e, Ptr::new(target))
        );
    }
}

// Typed from 0062e350
pub fn release_hit_array(e: &mut Engine, array: Ptr, allocator: Ptr) {
    const BORROWED: u32 = 0x8000_0000;
    typed_call!(
        havok::FAMILY,
        0x0062_6870,
        havok::bodies::clear_count(e, array)
    );
    let flags = array.addr() + 8;
    if e.mem.u32(flags) & BORROWED == 0 {
        let capacity = typed_call!(
            havok::FAMILY,
            0x0062_a100,
            havok::arrays::word_capacity(e, array)
        );
        let data = e.mem.u32(array.addr());
        typed_call!(
            havok::FAMILY,
            0x0066_db70,
            havok::arrays::free_block(e, allocator, data, capacity)
        );
    }
    e.mem.set_u32(array.addr(), 0);
    e.mem.set_u32(flags, BORROWED);
}

// Typed from 0062e3a0
pub fn delete_listener_from_phantom(e: &mut Engine, phantom: Ptr, flags: u32) -> u32 {
    let listener = Ptr::new(phantom.addr().wrapping_sub(0x1c));
    typed_call!(FAMILY, 0x0062_d870, delete_listener(e, listener, flags)).addr()
}

// Typed from 0062e3b0
pub fn delete_listener_from_bhk(e: &mut Engine, bhk: Ptr, flags: u32) -> u32 {
    let listener = Ptr::new(bhk.addr().wrapping_sub(8));
    typed_call!(FAMILY, 0x0062_d870, delete_listener(e, listener, flags)).addr()
}

// Typed from 0062e3c0
pub fn delete_bhk_from_phantom(e: &mut Engine, listener: Ptr, flags: u32) -> u32 {
    let owner = Ptr::new(listener.addr().wrapping_sub(0x14));
    typed_call!(FAMILY, 0x0062_d6c0, delete_bhk(e, owner, flags)).addr()
}

// Typed from 0062e940
pub fn remove_collidable_entity(e: &mut Engine, listener: Ptr, collidable: Ptr) {
    let entity = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, collidable)
    );
    typed_call!(
        havok::FAMILY,
        0x00c9_a520,
        havok::world_shapes::bhk_entity_listener_remove_entity(e, listener, entity)
    );
}

// Typed from 0062e230
pub fn borrow_hit_storage(
    e: &mut Engine,
    array: Ptr,
    storage: u32,
    size: u32,
    capacity: u32,
) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x004a_4960,
        crate::forms::methods::initialize_offset_2(e, array, storage, size, capacity)
    );
    array
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_e230,borrow_hit_storage(Ptr,u32,u32,u32)->Ptr),
        entry!(0x0062_e350, release_hit_array(Ptr, Ptr)),
        entry!(0x0062_e940, remove_collidable_entity(Ptr, Ptr)),
        entry!(0x0062_e3a0,delete_listener_from_phantom(Ptr,u32)->u32),
        entry!(0x0062_e3b0,delete_listener_from_bhk(Ptr,u32)->u32),
        entry!(0x0062_e3c0,delete_bhk_from_phantom(Ptr,u32)->u32),
        entry!(0x0062_db40, find_trigger(Ptr, u32) -> Ptr),
        entry!(0x0062_df60, find_reference(Ptr, u32) -> Ptr),
        entry!(0x0062_d6f0, construct_phantom_listener(Ptr) -> Ptr),
        entry!(0x0062_d680, construct_bhk_listener(Ptr) -> Ptr),
        entry!(0x0062_d5c0, construct_trap_listener(Ptr) -> Ptr),
        entry!(0x0062_d990, next_trigger(Ptr) -> u32),
        entry!(0x0062_d2f0, embedded_shape(Ptr) -> Ptr),
        entry!(0x0062_e150, element_address(Ptr, u32) -> u32),
        entry!(0x0062_e120, store_empty(Ptr, Ptr) -> Ptr),
        entry!(0x0062_dfa0, construct_queue_base(Ptr) -> Ptr),
        entry!(0x0062_c750, construct_pointer_queue(Ptr) -> Ptr),
        entry!(0x0062_c6e0, construct_event_queue(Ptr) -> Ptr),
        entry!(0x0062_c640, construct_reference_list(Ptr) -> Ptr),
        entry!(0x0062_dc50, construct_trigger(Ptr, u32, u32) -> Ptr),
        entry!(0x0062_e2f0, append_event(Ptr, Ptr)),
        entry!(0x0062_e060, enqueue_event(Ptr, Ptr)),
        entry!(0x0062_e0a0, remove_front(Ptr) -> u32),
        entry!(0x0062_cb60, poll_event(Ptr) -> u32),
        entry!(0x0062_d570, contains_reference(Ptr, Ptr) -> bool),
        entry!(0x0062_d550, trigger_contains(Ptr, Ptr) -> bool),
        entry!(0x0062_df20, listener_contains(Ptr, Ptr, u32) -> bool),
        entry!(0x0062_cb90, finish_contacts(Ptr)),
        entry!(0x0062_c9d0, mark_contact(Ptr, Ptr) -> bool),
        entry!(0x0062_c980, reset_contacts(Ptr)),
        entry!(0x0062_e040, destroy_queue_base(Ptr)),
        entry!(0x0062_e290, clear_queue(Ptr)),
        entry!(0x0062_dfe0, destroy_pointer_queue(Ptr)),
        entry!(0x0062_c700, destroy_event_queue(Ptr)),
        entry!(0x0062_c7a0, destroy_reference_list(Ptr)),
        entry!(0x0062_d9e0, destroy_trigger(Ptr)),
        entry!(0x0062_d9b0, delete_trigger(Ptr, u32) -> Ptr),
        entry!(0x0062_d920, clear_triggers(Ptr)),
        entry!(0x0062_d740, destroy_phantom(Ptr)),
        entry!(0x0062_d760, destroy_bhk(Ptr)),
        entry!(0x0062_d8a0, destroy_listener(Ptr)),
        entry!(0x0062_d870, delete_listener(Ptr, u32) -> Ptr),
        entry!(0x0062_d6c0, delete_bhk(Ptr, u32) -> Ptr),
        entry!(0x0062_d710, delete_phantom(Ptr, u32) -> Ptr),
        entry!(0x0062_d330, reset_pair(Ptr)),
        entry!(0x0062_d3c0, construct_pair(Ptr) -> Ptr),
        entry!(0x0062_e1d0, initialize_hits(Ptr, u32) -> Ptr),
        entry!(0x0062_d310, reset_all_pairs(Ptr)),
        entry!(0x0062_d350, construct_all_pairs(Ptr) -> Ptr),
        entry!(0x0062_e260, release_hit_buffer(Ptr)),
        entry!(0x0062_e170, destroy_hit_storage(Ptr)),
        entry!(0x0062_df80, destroy_hits(Ptr)),
        entry!(0x0062_d420, destroy_pair(Ptr)),
        entry!(0x0062_d4b0, destroy_all_pairs(Ptr)),
        entry!(0x0062_d470, free_all_pairs(u32)),
        entry!(0x0062_c720, delete_event_queue(Ptr, u32) -> Ptr),
        entry!(0x0062_c770, delete_pointer_queue(Ptr, u32) -> Ptr),
        entry!(0x0062_e200, delete_queue_base(Ptr, u32) -> Ptr),
        entry!(0x0062_d3f0, delete_pair(Ptr, u32) -> Ptr),
        entry!(0x0062_d440, delete_all_pairs(Ptr, u32) -> Ptr),
        entry!(0x0062_c5a0, run_targets(Ptr)),
        entry!(0x0062_c600, run_target(Ptr, u32)),
        entry!(0x0062_d640, phantom_changed(Ptr, u32)),
        entry!(0x0062_d7c0, create_zone(Ptr, u32, u32) -> u32),
        entry!(0x0062_d840, construct_zone(Ptr, u32, u32) -> Ptr),
        entry!(0x0062_dc80, begin_pair(Ptr, u32) -> bool),
        entry!(0x0062_dd20, end_pair(Ptr, u32) -> bool),
        entry!(0x0062_ddb0, object_listener(Ptr) -> u32),
        entry!(0x0062_dee0, has_trigger(Ptr, u32) -> bool),
        entry!(0x0062_c860, force_leave(Ptr, Ptr)),
        entry!(0x0062_d510, clear_entry(Ptr)),
        entry!(0x0062_de90, clear_current(Ptr, u32)),
        entry!(0x0062_db60, add_phantom(Ptr, u32)),
        entry!(0x0062_da90, remove_phantom(Ptr, u32)),
        entry!(0x0062_da00, remove_body(Ptr, u32)),
        entry!(0x0062_cc90, update_trigger(Ptr, u32) -> u8),
        entry!(0x0062_de20, update_listener(Ptr, f32)),
    ]
}
