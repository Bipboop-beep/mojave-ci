//! The task manager's map (`LockFreeMap<int64_t, NiPointer<BSTask<int64_t>>>`, Xbox PDB): the
//! lock-free map with 64-bit keys that `BSTaskManager` keeps its tasks in. Its interface, buckets
//! and marked links are laid out as the 32-bit maps' ([`super::layout::MapInterface`]); a node is
//! 0x10 bytes (the key's two words, the task's holder at +0x08, the next link at +0x0c).
//!
//! - [`search`] (`00c416a0`): the search of one bucket, which the map's find (`00c3fe80`), insert
//!   (`00c3ffb0`), remove (`00c403d0`) and its iterator's step (`00c42560`) all call by address.
//! - [`key_not_below`] (`00c3f6b0`): the map's slot +0x34, the search's compare of each node's key.
//!
//! On the crowded Goodsprings street the search's compare was the second most frequent call by
//! address on main (`NV_CALL_COUNT`, 2026-11-23): about 7,000 a frame, one per node passed. Here
//! the search calls the compare directly when the map's slot +0x34 holds `00c3f6b0` (each of the
//! exe's three vtables for these maps does); any other function there is called through the vtable
//! as the exe calls it.
//!
//! These objects are made by translated code (`00c41610` makes the interfaces), always in guest
//! memory, so they are read there directly, not through the family's store.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, sync_direct, typed_call, Engine};

/// The interface (its fields at the 32-bit maps' offsets): the map, the three referenced-node slots
/// (pointers to this thread's words in the map's `pReferencedNodes`: next, current, previous), the
/// link to the current node, the current and the next node word.
const MAP: u32 = 0x00;
const NEXT_SLOT: u32 = 0x04;
const CURRENT_SLOT: u32 = 0x08;
const PREVIOUS_SLOT: u32 = 0x0c;
const LINK: u32 = 0x10;
const CURRENT: u32 = 0x14;
const NEXT: u32 = 0x18;
/// The map's `pBuckets`.
const BUCKETS: u32 = 0x0c;
/// A node's next link; bit 0 of a link marks the node it leads from as deleted.
const NODE_NEXT: u32 = 0x0c;
const MARK: u32 = 1;
/// The map's virtual compares: +0x34 whether a node's key is not below the key looked for, +0x38
/// the answer for a node it is not below, both `thiscall(map, node key low, node key high, key low,
/// key high)`.
const KEY_NOT_BELOW_SLOT: u32 = 0x34;
const FOUND_SLOT: u32 = 0x38;

// Typed from 00c3f6b0
/// `thiscall(map, a low, a high, b low, b high)`: whether the signed 64-bit `a` is not below `b`
/// (the high words compared signed, then the low words unsigned). `this` is not read.
pub fn key_not_below(
    _e: &mut Engine,
    _this: Ptr,
    a_low: u32,
    a_high: u32,
    b_low: u32,
    b_high: u32,
) -> bool {
    let a = ((u64::from(a_high) << 32) | u64::from(a_low)) as i64;
    let b = ((u64::from(b_high) << 32) | u64::from(b_low)) as i64;
    a >= b
}

/// The map's slot +0x34 on a node's key and the key looked for: [`key_not_below`] directly when the
/// slot holds it, else through the vtable.
#[inline(always)]
fn not_below(e: &mut Engine, map: u32, node_low: u32, node_high: u32, low: u32, high: u32) -> bool {
    if crate::slot_target(e, map, KEY_NOT_BELOW_SLOT) == 0x00c3_f6b0 {
        typed_call!(
            FAMILY,
            0x00c3_f6b0,
            key_not_below(e, Ptr::new(map), node_low, node_high, low, high)
        )
    } else {
        e.vcall(
            map,
            KEY_NOT_BELOW_SLOT,
            &args![node_low, node_high, low, high],
        )
        .u8()
            != 0
    }
}

// Typed from 00c416a0
/// `thiscall(interface, bucket, key low, key high)`: the search of bucket `bucket` for the 64-bit
/// key. From the bucket's head it walks the chain, keeping the link it came from, the current node
/// and the next one in the interface and publishing them in its node slots, and starts again from
/// the head whenever a link it read again has changed. A node whose own link is marked deleted is
/// unlinked (a compare-exchange of the link it came from; a failed one starts again) and retired
/// (`00c41f40`). It stops at the first live node whose key is not below the key (slot +0x34),
/// answering slot +0x38's byte for it; at the end of the chain, false. The slots are left as they
/// are: the caller clears them.
///
/// The same reads and writes in the same order as the exe. Its two copies of a node word through a
/// local (the mark cleared again by `0044e010`) are the words themselves here; the exe's tests that
/// would mark those copies are constant and never do.
pub fn search(e: &mut Engine, this: Ptr, bucket: u32, key_low: u32, key_high: u32) -> bool {
    let this = this.addr();
    let field = |e: &Engine, offset: u32| e.mem.u32(this.wrapping_add(offset));
    let map = field(e, MAP);
    let head = e
        .mem
        .u32(map.wrapping_add(BUCKETS))
        .wrapping_add(bucket.wrapping_mul(4));
    'restart: loop {
        e.mem.set_u32(this.wrapping_add(LINK), head);
        let current = e.mem.u32(field(e, LINK));
        e.mem.set_u32(this.wrapping_add(CURRENT), current);
        e.mem.set_u32(field(e, CURRENT_SLOT), current & !MARK);
        let published = field(e, CURRENT) & !MARK;
        if e.mem.u32(field(e, LINK)) != published {
            continue 'restart;
        }
        loop {
            let node = field(e, CURRENT) & !MARK;
            if node == 0 {
                return false;
            }
            let next = e.mem.u32(node.wrapping_add(NODE_NEXT));
            e.mem.set_u32(this.wrapping_add(NEXT), next);
            e.mem.set_u32(field(e, NEXT_SLOT), field(e, NEXT) & !MARK);
            let node = field(e, CURRENT) & !MARK;
            if field(e, NEXT) != e.mem.u32(node.wrapping_add(NODE_NEXT)) {
                continue 'restart;
            }
            let node = field(e, CURRENT) & !MARK;
            let node_key_low = e.mem.u32(node);
            let node_key_high = e.mem.u32(node.wrapping_add(4));
            let expected = field(e, CURRENT) & !MARK;
            if e.mem.u32(field(e, LINK)) != expected {
                continue 'restart;
            }
            if field(e, NEXT) & MARK == 0 {
                let map = field(e, MAP);
                if not_below(e, map, node_key_low, node_key_high, key_low, key_high) {
                    let map = field(e, MAP);
                    return e
                        .vcall(
                            map,
                            FOUND_SLOT,
                            &args![node_key_low, node_key_high, key_low, key_high],
                        )
                        .u8()
                        != 0;
                }
                let link = (field(e, CURRENT) & !MARK).wrapping_add(NODE_NEXT);
                e.mem.set_u32(this.wrapping_add(LINK), link);
                e.mem
                    .set_u32(field(e, PREVIOUS_SLOT), field(e, CURRENT) & !MARK);
            } else {
                let unlinked = field(e, NEXT) & !MARK;
                let link = field(e, LINK);
                let old = sync_direct::interlocked_compare_exchange(
                    e,
                    link,
                    unlinked as i32,
                    expected as i32,
                ) as u32;
                if old != expected {
                    continue 'restart;
                }
                let node = field(e, CURRENT) & !MARK;
                typed_call!(
                    FAMILY,
                    0x00c4_1f40,
                    super::retirement::retire_map_node(e, this, node)
                );
            }
            let next = field(e, NEXT);
            e.mem.set_u32(this.wrapping_add(CURRENT), next);
            e.mem
                .set_u32(field(e, CURRENT_SLOT), field(e, NEXT) & !MARK);
        }
    }
}

fn task_bucket(e: &mut Engine, interface: u32, low: u32, high: u32) -> u32 {
    let map = e.mem.u32(interface);
    e.vcall(map, 0x24, &args![low, high]).u32()
}

fn with_task_map(e: &mut Engine, this: Ptr, body: impl FnOnce(&mut Engine, u32) -> bool) -> bool {
    let lock = this.byte_add(0x20);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, lock.cast(), 0)
    );
    let interface = engine_core::typed_call!(
        crate::io_tasks::FAMILY, 0x00c3_f750,
        crate::io_tasks::fn_00c3f750(e,
            crate::word_as(this)
        ); registers this
    )
    .u32();
    let result = body(e, interface);
    let count = lock.addr().wrapping_add(4);
    e.mem.set_u32(count, e.mem.u32(count).wrapping_sub(1));
    if e.mem.u32(count) == 0 {
        e.mem.set_u32(lock.addr(), 0);
    }
    result
}

fn find_task_in(e: &mut Engine, interface: u32, low: u32, high: u32, value: u32) -> bool {
    let bucket = task_bucket(e, interface, low, high);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY, 0x00c3_fe80,
        crate::io_tasks::fn_00c3fe80(e,
            crate::word_as(interface),
            crate::word_as(bucket),
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(value)
        ); registers interface, bucket, low, high, value
    )
    .bool()
}

fn insert_task_in(
    e: &mut Engine,
    interface: u32,
    bucket: u32,
    low: u32,
    high: u32,
    value: u32,
    flag: u32,
) -> bool {
    engine_core::typed_call!(
        crate::io_tasks::FAMILY, 0x00c3_ffb0,
        crate::io_tasks::fn_00c3ffb0(e,
            crate::word_as(interface),
            crate::word_as(bucket),
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(value),
            crate::word_as(flag & 0xff)
        ); registers interface, bucket, low, high, value, flag & 0xff
    )
    .bool()
}

// Typed from 00c3f160
pub fn find_task(e: &mut Engine, this: Ptr, low: u32, high: u32, value: u32) -> bool {
    with_task_map(e, this, |e, map| find_task_in(e, map, low, high, value))
}

// Typed from 00c3f1f0
pub fn insert_task(e: &mut Engine, this: Ptr, low: u32, high: u32, value: u32, flag: u32) -> bool {
    with_task_map(e, this, |e, map| {
        let bucket = task_bucket(e, map, low, high);
        insert_task_in(e, map, bucket, low, high, value, flag)
    })
}

// Typed from 00c3f2b0
pub fn remove_task(e: &mut Engine, this: Ptr, low: u32, high: u32) -> bool {
    with_task_map(e, this, |e, map| {
        let bucket = task_bucket(e, map, low, high);
        engine_core::typed_call!(
            crate::io_tasks::FAMILY, 0x00c4_03d0,
            crate::io_tasks::fn_00c403d0(e,
                crate::word_as(map),
                crate::word_as(bucket),
                crate::word_as(low),
                crate::word_as(high)
            ); registers map, bucket, low, high
        )
        .bool()
    })
}

// Typed from 00c3f360
pub fn visit_held_task(e: &mut Engine, this: Ptr, key: u32, object: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), object);
        let result = with_task_map(e, this, |e, map| {
            engine_core::typed_call!(
                crate::io_tasks::FAMILY, 0x00c4_0680,
                crate::io_tasks::fn_00c40680(e,
                    crate::word_as(map),
                    crate::word_as(key),
                    crate::word_as(slot)
                ); registers map, key, slot
            )
            .bool()
        });
        let held = e.mem.u32(slot.addr());
        if held != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0044_dd60,
                crate::forms::queued_maps::release_task(e, held)
            );
        }
        result
    })
}

// Typed from 00c3f430
pub fn insert_task_at(
    e: &mut Engine,
    this: Ptr,
    bucket: u32,
    low: u32,
    high: u32,
    value: u32,
    flag: u32,
) -> bool {
    with_task_map(e, this, |e, map| {
        insert_task_in(e, map, bucket, low, high, value, flag)
    })
}

// Typed from 00c3f4c0
pub fn find_task_unlocked(e: &mut Engine, this: Ptr, low: u32, high: u32, value: u32) -> bool {
    let map = engine_core::typed_call!(
        crate::io_tasks::FAMILY, 0x00c3_f750,
        crate::io_tasks::fn_00c3f750(e,
            crate::word_as(this)
        ); registers this
    )
    .u32();
    find_task_in(e, map, low, high, value)
}

// Typed from 00c3f530
pub fn allocate_task_interface(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    super::retirement::in_task_context(e, |e| {
        let block = e.call(0x00aa_3e40, &args![0x011f_6238u32, 0x24u32]).u32();
        if block != 0 {
            let entries = e.mem.u32(this.addr().wrapping_add(4));
            let triple = entries.wrapping_add(index.wrapping_mul(12));
            engine_core::typed_call!(
                crate::io_tasks::FAMILY, 0x00c3_fe00,
                crate::io_tasks::fn_00c3fe00(e,
                    crate::word_as(block),
                    crate::word_as(this),
                    crate::word_as(triple),
                    crate::word_as(triple.wrapping_add(4)),
                    crate::word_as(triple.wrapping_add(8))
                ); registers block, this, triple, triple.wrapping_add(4), triple.wrapping_add(8)
            )
            .u32()
        } else {
            0
        }
    })
}
