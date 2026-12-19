//! Per-thread task slots and the retired nodes waiting for the last reader.
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const MEMORY: u32 = 0x011f_6238;
const THREAD_TABLE: u32 = 0x010c_1844;

pub(super) fn in_task_context<T>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> T) -> T {
    let context = e.tls().wrapping_add(0x2b4);
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, super::SCOPE_CONTEXT);
    let result = body(e);
    let context = e.tls().wrapping_add(0x2b4);
    e.mem.set_u32(context, saved);
    result
}

fn release_held(e: &mut Engine, slot: u32) {
    let held = e.mem.u32(slot);
    if held != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0044_dd60,
            crate::forms::queued_maps::release_task(e, held)
        );
    }
}

fn free(e: &mut Engine, block: u32) {
    e.call(0x00aa_4060, &args![MEMORY, block]);
}

enum Retired {
    Map,
    Queue,
}

fn collect(e: &mut Engine, this: u32, list: Retired) {
    let (hazards, width, head, count, link) = match list {
        Retired::Map => (4, 3, 0x1c, 0x20, 8),
        Retired::Queue => (0x10, 2, 0x10, 0x0c, 4),
    };
    let head = this.wrapping_add(head);
    in_task_context(e, |e| {
        let owner = e.mem.u32(this);
        let threads = e.mem.u32(e.mem.u32(owner.wrapping_add(0x14)));
        let words = threads.wrapping_mul(width);
        let slots = e.mem.u32(owner.wrapping_add(hazards));
        let snapshot = e
            .call(0x00aa_3e40, &args![MEMORY, words.saturating_mul(4)])
            .u32();
        let _: u32 = typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, snapshot, slots, words << 2)
        );
        let mut kept = 0;
        let mut survivors = 0u32;
        while e.mem.u32(head) != 0 {
            let node = e.mem.u32(head);
            let next = node.wrapping_add(link);
            e.mem.set_u32(head, e.mem.u32(next));
            if (0..words).any(|i| e.mem.u32(snapshot.wrapping_add(i << 2)) == node) {
                e.mem.set_u32(next, kept);
                kept = node;
                survivors = survivors.wrapping_add(1);
            } else {
                e.mem.set_u32(next, 0);
                match list {
                    Retired::Map => {
                        let owner = e.mem.u32(this);
                        typed_call!(FAMILY, 0x00c4_1fe0, release_map_node(e, owner, node));
                    }
                    Retired::Queue => {
                        if node != 0 {
                            release_held(e, next);
                            free(e, node);
                        }
                    }
                }
            }
        }
        free(e, snapshot);
        e.mem.set_u32(head, kept);
        e.mem.set_u32(this.wrapping_add(count), survivors);
    });
}

// Typed from 00c41f40
pub fn retire_map_node(e: &mut Engine, this: u32, node: u32) {
    let slot = node.wrapping_add(8);
    if e.mem.u32(slot) != 0 {
        release_held(e, slot);
        e.mem.set_u32(slot, 0);
        let held = e.mem.u32(slot);
        if held != 0 {
            e.call(0x00fd_f1c0, &args![held.wrapping_add(8)]);
        }
    }
    let head = this.wrapping_add(0x1c);
    let count = this.wrapping_add(0x20);
    e.mem.set_u32(slot, e.mem.u32(head));
    e.mem.set_u32(head, node);
    e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
    let limit = e.mem.u32(e.mem.u32(this).wrapping_add(0x10));
    if e.mem.u32(count) == limit {
        typed_call!(FAMILY, 0x00c4_2960, collect_map(e, this));
    }
}

// Typed from 00c41fe0
pub fn release_map_node(e: &mut Engine, this: u32, node: u32) {
    let low = e.mem.u32(node);
    let high = e.mem.u32(node.wrapping_add(4));
    e.vcall(this, 0x28, &args![low, high]);
    if node != 0 {
        release_held(e, node.wrapping_add(8));
        free(e, node);
    }
}

// Typed from 00c42180
pub fn new_slots(e: &mut Engine, this: u32, count: u32) -> u32 {
    in_task_context(e, |e| {
        e.mem.set_u32(this + 12, 0);
        e.mem.set_u32(this, count);
        let count = e.mem.u32(this);
        let entries = e
            .call(0x00aa_3e40, &args![MEMORY, count.saturating_mul(8)])
            .u32();
        if entries != 0 {
            let mut remaining = count as i32;
            let mut entry = entries;
            loop {
                remaining = remaining.wrapping_sub(1);
                if remaining < 0 {
                    break;
                }
                e.mem.set_u32(entry, 0);
                e.mem.set_u32(entry.wrapping_add(4), 0);
                entry = entry.wrapping_add(8);
            }
        }
        e.mem.set_u32(this + 8, entries);
        let index = e.call(0x00fd_f048, &[]).u32();
        e.mem.set_u32(this + 4, index);
        this
    })
}

// Typed from 00c422d0
pub fn drop_slots(e: &mut Engine, this: u32) {
    let mut index = 0u32;
    while index < e.mem.u32(this) {
        let entries = e.mem.u32(this + 8);
        let object = e.mem.u32(entries.wrapping_add(index << 3).wrapping_add(4));
        if object != 0 {
            typed_call!(FAMILY, 0x00c4_2b60, drain_queue(e, object));
            free(e, object);
        }
        index = index.wrapping_add(1);
    }
    let block = e.mem.u32(this + 8);
    free(e, block);
    let index = e.mem.u32(this + 4);
    e.call(0x00fd_f050, &args![index]);
}

// Typed from 00c42960
pub fn collect_map(e: &mut Engine, this: u32) {
    collect(e, this, Retired::Map);
}

// Typed from 00c42b40
pub fn drain_map(e: &mut Engine, this: u32) {
    while e.mem.u32(this.wrapping_add(0x20)) != 0 {
        typed_call!(FAMILY, 0x00c4_2960, collect_map(e, this));
    }
}

// Typed from 00c42b80
pub fn collect_queue(e: &mut Engine, this: u32) {
    collect(e, this, Retired::Queue);
}

// Typed from 00c42b60
pub fn drain_queue(e: &mut Engine, this: u32) {
    while e.mem.u32(this.wrapping_add(0x0c)) != 0 {
        typed_call!(FAMILY, 0x00c4_2b80, collect_queue(e, this));
    }
}

// Typed from 00c42da0
pub fn run_thread(e: &mut Engine, thread: u32) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_0130,
        crate::havok::world_queries::do_thread_setup(e, Ptr::new(thread.wrapping_add(0x24)))
    );
    e.vcall(thread, 4, &[]);
    0
}

// Typed from 00c42dd0
pub fn new_thread(e: &mut Engine, this: u32, _unused: u32, name: u32) -> u32 {
    e.mem.set_u32(this, THREAD_TABLE);
    for (offset, initial, maximum) in [(0x0c, 0, 0x7fff_ffff), (0x18, 1, 1)] {
        let semaphore = this + offset;
        e.mem.set_u32(semaphore, initial);
        e.mem.set_u32(semaphore + 8, maximum);
        let maximum = e.mem.u32(semaphore + 8);
        let initial = e.mem.u32(semaphore);
        let handle = e
            .call(0x00fd_f0b4, &args![0u32, initial, maximum, 0u32])
            .u32();
        e.mem.set_u32(semaphore + 4, handle);
    }
    let handle = e
        .call(
            0x00fd_f124,
            &args![0u32, 0u32, 0x00c4_2da0u32, this, 4u32, this + 8],
        )
        .u32();
    e.mem.set_u32(this + 4, handle);
    if name != 0 {
        let id = e.mem.u32(this + 8);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2740,
            crate::crt::ni_system::set_thread_name(e, id, Ptr::new(name))
        );
    }
    e.mem.set_u32(this + 0x24, 0);
    e.mem.set_u32(this + 0x28, 0);
    e.mem.set_u32(this + 0x2c, e.mem.u32(this + 8));
    this
}

// Typed from 00c42f00
pub fn drop_thread(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, THREAD_TABLE);
    let thread = e.mem.u32(this + 4);
    e.call(0x00fd_f15c, &args![thread]);
    for offset in [4, 0x1c, 0x10] {
        let handle = e.mem.u32(this + offset);
        e.call(0x00fd_f07c, &args![handle]);
    }
}
