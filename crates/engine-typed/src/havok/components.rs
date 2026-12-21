//! Object fields and shared component operations.

use super::wheel_constraint::bump as component_count_up;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};
fn component_finish_construction(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x010c_4314;
    const SP_WORLD_OBJECT: u32 = 0x10;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const M_U_FLAGS: u32 = 0xc;
    const VALUE: u16 = 0x41;
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(
        this.byte_add(SP_WORLD_OBJECT).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_add(1));
    e.mem.set_u16(this.byte_add(M_U_FLAGS).addr(), VALUE);
    this
}

pub(super) fn component_release_reference(e: &mut Engine, object: u32) {
    const STEP: u32 = 4;
    const SLOT: u32 = 4;
    if (object != 0) && (e.call(0x00fd_f1c4, &args![object.wrapping_add(STEP)]).u32() == 0) {
        e.vcall(object, SLOT, &args![]);
    }
}

fn component_map_destruct(e: &mut Engine, this: u32, vtable: u32) {
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this, vtable);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    let storage = e.mem.u32(this + FIELD_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(storage))
    );
}

fn component_release_reference_2(e: &mut Engine, object: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    if e.call(0x00fd_f1c4, &args![object + FIELD_4]).u32() == 0 {
        e.vcall(object, SLOT, &args![]);
    }
}

fn component_replace_reference(e: &mut Engine, this: u32, key: u32, value: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this + FIELD_4, key);
    let old = e.mem.u32(this + FIELD_8);
    if old != value {
        if old != 0 {
            component_release_reference_2(e, old);
        }
        e.mem.set_u32(this + FIELD_8, value);
        if value != 0 {
            e.call(0x00fd_f1c0, &args![value + FIELD_4]);
        }
    }
    if value != 0 {
        component_release_reference_2(e, value);
    }
}

fn component_derived_map_destruct(e: &mut Engine, this: u32, derived: u32, base: u32) {
    e.mem.set_u32(this, derived);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    component_map_destruct(e, this, base);
}

fn component_map_delete(e: &mut Engine, this: Ptr, vtable: u32, flags: u32) -> Ptr {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    component_map_destruct(e, this.addr(), vtable);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

pub(super) fn component_free_havok_array(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x8000_0000;
    const MASK_2: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let flags = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (flags & MASK) == 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & MASK_2).wrapping_mul(element);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

pub(super) fn component_release_havok_array(e: &mut Engine, array: u32, element: u32) {
    const FIELD_10: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    component_free_havok_array(e, allocator, array, element);
}

fn component_stack_array_destruct(e: &mut Engine, this: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    let saved = e.mem.u32(this + FIELD_C);
    if saved == e.mem.u32(this) {
        e.mem.set_u32(this + FIELD_4, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, saved);
    component_release_havok_array(e, this, ARGUMENT);
}

fn component_lock(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
}

pub(super) fn component_copy_float(e: &mut Engine, destination: u32, source: u32) {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}

fn component_lock_leave(e: &mut Engine, lock: u32) {
    const FIELD_C: u32 = 0xc;
    const LOCK_TLS_INDEX: u32 = 0x0126_81d8;
    const FIELD_18: u32 = 0x18;
    let depth = (i32::from_ne_bytes(e.mem.u32(lock + FIELD_C).to_ne_bytes())).wrapping_sub(1);
    e.mem
        .set_u32(lock + FIELD_C, u32::from_ne_bytes(depth.to_ne_bytes()));
    if depth < 1 {
        let index = e.mem.u32(LOCK_TLS_INDEX);
        e.call(0x00fd_f04c, &args![index, 0u32]);
        e.call(0x00fd_f100, &args![lock + FIELD_18]);
    }
}

fn component_free_if_flagged(e: &mut Engine, object: Ptr, flags: u32) {
    const FIELD_4: u32 = 4;
    if (flags & 1) != 0 {
        let size = u32::from(e.mem.u16(object.addr() + FIELD_4));
        component_deallocate(e, object.addr(), size);
    }
}

fn component_report_array(
    e: &mut Engine,
    collector: u32,
    name: u32,
    data: u32,
    used: u32,
    allocated: u32,
) {
    const SLOT: u32 = 0x14;
    const STATISTICS_ARRAY_KIND: u32 = 3;
    e.vcall(
        collector,
        SLOT,
        &args![STATISTICS_ARRAY_KIND, name, data, used, allocated],
    );
}

fn component_motion_tail(e: &mut Engine, this: Ptr, flag: u32, final_vtable: u32) {
    const MOTION_VTABLE: u32 = 0x010c_59f4;
    const STEP: u32 = 0x11e;
    const VALUE: u16 = 0x3f80;
    let me = this.addr();
    e.mem.set_u32(me, MOTION_VTABLE);
    if flag != 0 {
        e.mem.set_u16(me.wrapping_add(STEP), VALUE);
    }
    e.mem.set_u32(me, final_vtable);
}

pub(super) fn component_big_array_release(e: &mut Engine, array: u32, element_shift: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const MASK_2: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let allocator = component_allocator(e);
    e.mem.set_u32(array + FIELD_4, 0);
    let capacity = e.mem.u32(array + FIELD_8);
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK_2) << element_shift],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

pub(in crate::havok) fn component_increment(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}

fn component_append_hit(e: &mut Engine, hits: Ptr) -> u32 {
    const M_SIZE: u32 = 4;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const HIT_SIZE: u32 = 0x70;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let size = e.mem.i32(hits.byte_add(M_SIZE).addr());
    let capacity = e.mem.u32(hits.byte_add(M_CAPACITY_AND_FLAGS).addr()) & MASK;
    if u32::from_ne_bytes(size.to_ne_bytes()) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(hits),
                crate::word_as(HIT_SIZE)
            )
        );
    }
    let size = e.mem.i32(hits.byte_add(M_SIZE).addr());
    let data = Ptr::<()>::new(e.mem.u32(hits.addr()));
    let slot =
        ((u32::from_ne_bytes(size.to_ne_bytes())).wrapping_mul(HIT_SIZE)).wrapping_add(data.addr());
    e.mem
        .set_i32(hits.byte_add(M_SIZE).addr(), size.wrapping_add(1));
    slot
}

pub(super) fn component_memory_router(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    )
}

fn component_reserve_more_if_full(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let router = component_memory_router(e);
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
}

fn component_push_pointer(e: &mut Engine, array: u32, value: u32) {
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    component_reserve_more_if_full(e, array, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

pub(super) fn component_allocator(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + FIELD_10)
}

pub(in crate::havok) fn component_add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}

fn component_run_pending_operations(e: &mut Engine, world: u32) {
    const WORLD_PENDING_OPERATIONS: u32 = 0x8c;
    const WORLD_PENDING_QUEUE_COUNT: u32 = 0xa4;
    const WORLD_PENDING_BODY_OPERATIONS: u32 = 0x90;
    if e.mem.u32(world + WORLD_PENDING_OPERATIONS) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, crate::word_as(world))
        );
    }
    if (e.mem.u32(world + WORLD_PENDING_QUEUE_COUNT) == 1)
        && (e.mem.u32(world + WORLD_PENDING_BODY_OPERATIONS) != 0)
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, crate::word_as(world))
        );
    }
}

fn component_release_critical_lock(e: &mut Engine, world: u32) {
    const WORLD_LOCK_COUNT: u32 = 0x94;
    const WORLD_BLOCK_PENDING: u32 = 0x9c;
    if (component_add_word(e, world + WORLD_LOCK_COUNT, u32::MAX) == 0)
        && (e.mem.u8(world + WORLD_BLOCK_PENDING) == 0)
    {
        component_run_pending_operations(e, world);
    }
}

fn component_construct_cinfo_holder(e: &mut Engine, this: Ptr, vtable: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    let me = this.addr();
    e.mem.set_u32(me + FIELD_4, 0);
    e.mem.set_u32(me + FIELD_8, 1);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u32(me, vtable);
    this
}

pub(super) fn component_new_limits_data(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xc0;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0xc0;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_f2a0,
        crate::havok::ragdoll::ragdoll_limits_construct(e, crate::word_as(block))
    )
    .addr()
}

fn component_havok_allocate(e: &mut Engine, bytes: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![bytes]).u32()
}

pub(super) fn component_new_constraint_data(e: &mut Engine) -> u32 {
    const DATA_SIZE: u32 = 0x140;
    const FIELD_4: u32 = 4;
    let block = component_havok_allocate(e, DATA_SIZE);
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([DATA_SIZE.to_le_bytes()[0], DATA_SIZE.to_le_bytes()[1]]),
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_f2f0,
        crate::havok::ragdoll::ragdoll_constructor(e, crate::word_as(block))
    )
    .addr()
}

pub(super) fn component_construct_cinfo(e: &mut Engine, block: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const CINFO_VTABLE: u32 = 0x010c_9d60;
    e.mem.set_u32(block + FIELD_4, 0);
    e.mem.set_u32(block + FIELD_8, 1);
    e.mem.set_u32(block + FIELD_C, 0);
    e.mem.set_u32(block + FIELD_10, 0);
    e.mem.set_u32(block, CINFO_VTABLE);
}

fn component_push_word(e: &mut Engine, array: u32, value: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_copy_float_2(e: &mut Engine, source: u32, destination: u32) {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}

fn component_release_overlapping_array(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D0: u32 = 0xd0;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity_word = e.mem.u32(this.addr() + FIELD_D8);
    e.mem.set_u32(this.addr() + FIELD_D4, 0);
    if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(this.addr() + FIELD_D0);
        let bytes = (capacity_word & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(this.addr() + FIELD_D0, 0);
    e.mem.set_u32(this.addr() + FIELD_D8, RECORD);
}

fn component_array_push(e: &mut Engine, array: u32, word: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), word);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_allocated_size(e: &mut Engine, ptr: u32, size: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x2c;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![ptr, size]).u32()
}

fn component_empty_array(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const NO_OWNED_MEMORY: u32 = 0x8000_0000;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    let alloc = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (capacity & NO_OWNED_MEMORY) == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(alloc, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, NO_OWNED_MEMORY);
}

fn component_replace_entry(e: &mut Engine, slot: u32, object: u32) {
    e.call(0x00c9_0510, &args![object]);
    let old = e.mem.u32(slot);
    e.call(0x00c9_05b0, &args![old]);
    e.mem.set_u32(slot, object);
}

fn component_waiting_slot(data: u32, index: i32) -> u32 {
    const STRIDE: u32 = 2;
    const STEP: u32 = 0x22;
    data.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

fn component_decrement_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(u16::MAX);
    e.mem.set_u16(address, value);
}

pub(super) fn component_release_semaphore(e: &mut Engine, semaphore: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_43c0,
        crate::dispatch::forward::forward_semaphore_release(e, crate::word_as(semaphore), 1u32)
    );
}

pub(super) fn component_heap_allocator(e: &mut Engine) -> u32 {
    const STEP: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router.wrapping_add(STEP))
}

fn component_heap_free(e: &mut Engine, block: u32, bytes: u32) {
    const SLOT: u32 = 8;
    let allocator = component_heap_allocator(e);
    e.vcall(allocator, SLOT, &args![block, bytes]);
}

fn component_heap_alloc(e: &mut Engine, bytes: u32) -> u32 {
    const SLOT: u32 = 4;
    let allocator = component_heap_allocator(e);
    e.vcall(allocator, SLOT, &args![bytes]).u32()
}

fn component_array_push_2(e: &mut Engine, array: u32, item: u32) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), item);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_array_release(e: &mut Engine, array: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const DONT_DEALLOCATE: u32 = 0x8000_0000;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (capacity & DONT_DEALLOCATE) == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, DONT_DEALLOCATE);
}

pub(super) fn component_move_small_array(
    e: &mut Engine,
    array: Ptr,
    capacity: u32,
    element_size: u32,
) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_6: u32 = 6;
    const MASK: u32 = 0x8000;
    const MASK_2: u32 = 0x3fff;
    const SLOT_2: u32 = 8;
    const MASK_3: u16 = 0x4000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e
        .vcall(allocator, SLOT, &args![capacity.wrapping_mul(element_size)])
        .u32();
    let data = e.mem.u32(array.addr());
    let size = u32::from(e.mem.u16(array.addr() + FIELD_4));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(block),
            crate::word_as(data),
            crate::word_as(size.wrapping_mul(element_size))
        )
    );
    let old_capacity = u32::from(e.mem.u16(array.addr() + FIELD_6));
    if (old_capacity & MASK) == 0 {
        let bytes = (old_capacity & MASK_2).wrapping_mul(element_size);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT_2, &args![data, bytes]);
    }
    let flags = ((e.mem.u16(array.addr() + FIELD_6)) & MASK_3)
        | u16::from_le_bytes([capacity.to_le_bytes()[0], capacity.to_le_bytes()[1]]);
    e.mem.set_u32(array.addr(), block);
    e.mem.set_u16(array.addr() + FIELD_6, flags);
}

fn component_array_push_3(e: &mut Engine, array: u32, item: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), item);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_report_pointer_array(e: &mut Engine, collector: u32, array: u32, name: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    let capacity = e.mem.u32(array + FIELD_8);
    if ((i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0) || (e.mem.u8(collector + FIELD_10) != 0)
    {
        let data = e.mem.u32(array);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(bytes)
            )
        );
        let data = e.mem.u32(array);
        let used = e.mem.u32(array + FIELD_4).wrapping_mul(STRIDE);
        e.vcall(
            collector,
            SLOT,
            &args![ARGUMENT, name, data, used, allocated],
        );
    }
}

fn component_release_pointer_array(e: &mut Engine, array: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    let allocator = component_allocator(e);
    e.mem.set_u32(array + FIELD_4, 0);
    let capacity = e.mem.u32(array + FIELD_8);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_deleting_with_free(e: &mut Engine, this: Ptr, flags: u8, vtable: u32) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

fn component_array_push_4(e: &mut Engine, array: u32, value: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

pub(super) fn component_empty_array_2(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (capacity & NOT_OWNED) == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, NOT_OWNED);
}

fn component_scalar_deleting_with_operator_delete(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
    vtable: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

fn component_free_pointer_array(e: &mut Engine, array: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn release_u16_array(e: &mut Engine, base: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_28: u32 = 0x28;
    const FIELD_24: u32 = 0x24;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 2;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_2C);
    e.mem.set_u32(base + FIELD_28, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_24);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(base + FIELD_24, 0);
    e.mem.set_u32(base + FIELD_2C, RECORD);
}

pub(super) fn component_allocate_agent(e: &mut Engine, size: u32) -> u32 {
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn component_allocate_agent_block(e: &mut Engine, size: u32) -> u32 {
    const STEP: u32 = 0x10;
    const SLOT: u32 = 4;
    const STEP_2: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP));
    let block = e.vcall(allocator, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(STEP_2),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn component_release_block_array(e: &mut Engine, track: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    let allocator = component_allocator(e);
    let flags = e.mem.u32(track + FIELD_10);
    e.mem.set_u32(track + FIELD_C, 0);
    if (i32::from_ne_bytes(flags.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(track + FIELD_8);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (flags & CAPACITY_MASK).wrapping_mul(STRIDE)],
        );
    }
}

fn component_replace_registry(e: &mut Engine, global: u32, registry: u32) {
    let old = e.mem.u32(global);
    if old != 0 {
        e.call(0x00c9_03b0, &args![old]);
    }
    e.mem.set_u32(global, registry);
}

fn component_make_room_with(e: &mut Engine, array: u32, element_size: u32, allocator_slot: u32) {
    const STEP: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STEP_2: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array.wrapping_add(STEP)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(STEP_2)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(allocator_slot));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
}

pub(super) fn component_push_word_with(
    e: &mut Engine,
    array: u32,
    value: u32,
    allocator_slot: u32,
) {
    const ARGUMENT: u32 = 4;
    const STEP: u32 = 4;
    const STRIDE: u32 = 4;
    component_make_room_with(e, array, ARGUMENT, allocator_slot);
    let size = e.mem.u32(array.wrapping_add(STEP));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem
        .set_u32(array.wrapping_add(STEP), size.wrapping_add(1));
}

pub(super) fn component_push_command(e: &mut Engine, kit: Ptr, command: u32) {
    const STEP: u32 = 4;
    const SCHEME_COMMANDS: u32 = 0x1c;
    const ARGUMENT: u32 = 0x10;
    let scheme = e.mem.u32(kit.addr().wrapping_add(STEP));
    {
        let array = scheme.wrapping_add(SCHEME_COMMANDS);
        component_push_word_with(e, array, command, ARGUMENT)
    };
}

fn component_release_array(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, EMPTY_CAPACITY);
}

pub(super) fn component_child(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const CHILDREN: u32 = 0x44;
    const STRIDE: u32 = 4;
    let list = e.mem.u32(this.byte_add(CHILDREN).addr());
    e.mem.u32(list.wrapping_add(index.wrapping_mul(STRIDE)))
}

fn component_temp_allocator(e: &mut Engine) -> u32 {
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + FIELD_C)
}

fn component_adjusted_listener(this: Ptr) -> u32 {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    if this.addr().wrapping_sub(STEP) != 0 {
        this.addr().wrapping_add(STEP_2)
    } else {
        0
    }
}

fn component_entity_removed(e: &mut Engine, this: Ptr, entity: u32) {
    const LIMIT: u32 = 0x30;
    const STEP: u32 = 4;
    let at = this.addr();
    let listener = if at != LIMIT { at } else { 0u32 };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c670, crate::havok::entity_lifecycle::hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(e,crate::word_as(entity),crate::word_as(listener)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fb0,
        crate::havok::operations::hkmap_query_m_hash_mod(
            e,
            crate::word_as(at.wrapping_add(STEP)),
            crate::word_as(entity)
        )
    );
}

pub(super) fn component_copy_through_x87(e: &mut Engine, to: u32, from: u32) {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

fn component_word_address(e: &Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add(index.wrapping_mul(STRIDE))
}

pub(super) fn component_release_array_2(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let alloc = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_release_u64_map(e: &mut Engine, map: u32) {
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1e40,
        crate::havok::operations::hk_map_base_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
}

fn component_clear_array(e: &mut Engine, array: u32, entry_size: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x8000_0000;
    const MASK_2: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & MASK_2).wrapping_mul(entry_size);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_load_unsupported(e: &mut Engine, result: u32) -> u32 {
    const LOAD_RESULT_UNSUPPORTED: u32 = 7;
    const FIELD_4: u32 = 4;
    const INIT_DEPRECATED_MESSAGE: u32 = 0x010d_6280;
    if result != 0 {
        e.mem.set_u32(result, LOAD_RESULT_UNSUPPORTED);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(result + FIELD_4),
                crate::word_as(INIT_DEPRECATED_MESSAGE)
            )
        );
    }
    0
}

fn component_add_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
}

fn component_remove_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
}

pub(super) fn component_allocate(e: &mut Engine, size: u32) -> u32 {
    const SLOT: u32 = 4;
    let allocator = component_allocator(e);
    e.vcall(allocator, SLOT, &args![size]).u32()
}

fn component_init_ref_counted(e: &mut Engine, object: u32, size: u16, vtable: u32) {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    e.mem.set_u16(object + FIELD_6, 0);
    e.mem.set_u32(object + FIELD_8, 0);
    e.mem.set_u16(object + FIELD_4, size);
    e.mem.set_u32(object, vtable);
}

pub(super) fn component_element_address(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 0x18;
    const DATA: u32 = 0x10;
    let stride = e.mem.u32(this.byte_add(STRIDE).addr());
    let data = (Ptr::<()>::new(e.mem.u32(this.byte_add(DATA).addr()))).addr();
    stride.wrapping_mul(index).wrapping_add(data)
}

pub(super) fn component_map_insert(e: &mut Engine, map: u32, key: u32, value: u32) {
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(key),
            crate::word_as(value)
        )
    );
}

pub(super) fn component_router_allocator_2(e: &mut Engine, field: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + field)
}

fn component_add_object_reference(e: &mut Engine, object: u32) {
    const FIELD_8: u32 = 8;
    let count = e.mem.u32(object + FIELD_8).wrapping_add(1);
    e.mem.set_u32(object + FIELD_8, count);
}

pub(super) fn component_release_object(e: &mut Engine, object: u32) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0;
    let count = e.mem.u32(object + FIELD_8).wrapping_sub(1);
    e.mem.set_u32(object + FIELD_8, count);
    if count == 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
}

fn component_release_object_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        component_release_object(e, object);
    }
}

fn component_array_grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
}

fn component_write_command_word(e: &mut Engine, at: u32, value: u32) {
    const FIELD_1: u32 = 1;
    const SHIFT: u32 = 0x18;
    const FIELD_2: u32 = 2;
    const SHIFT_2: u32 = 0x10;
    const FIELD_3: u32 = 3;
    const SHIFT_3: u32 = 8;
    const FIELD_4: u32 = 4;
    e.mem
        .set_u8(at + FIELD_1, (value >> SHIFT).to_le_bytes()[0]);
    e.mem
        .set_u8(at + FIELD_2, (value >> SHIFT_2).to_le_bytes()[0]);
    e.mem
        .set_u8(at + FIELD_3, (value >> SHIFT_3).to_le_bytes()[0]);
    e.mem.set_u8(at + FIELD_4, value.to_le_bytes()[0]);
}

fn component_heap_allocator_3(e: &mut Engine) -> u32 {
    const FIELD_14: u32 = 0x14;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + FIELD_14)
}

pub(super) fn component_read(e: &mut Engine, this: Ptr, buffer: u32, size: u32, count: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_8fe0,
        crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(size),
            crate::word_as(count)
        )
    );
}

fn component_has_room(e: &mut Engine, this: Ptr) -> bool {
    const M_SIZE: u32 = 0x18;
    const M_CAPACITY_AND_FLAGS: u32 = 0x1c;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const COMMAND_ROOM: i32 = 0x46;
    let size = e.mem.i32(this.byte_add(M_SIZE).addr());
    (i32::from_ne_bytes(
        (e.mem.u32(this.byte_add(M_CAPACITY_AND_FLAGS).addr()) & CAPACITY_MASK).to_ne_bytes(),
    )) > size.wrapping_add(COMMAND_ROOM)
}

fn component_copy_vector_out(e: &mut Engine, from: u32, out: u32) -> Ptr {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    let first = e.mem.u32(from);
    e.mem.set_u32(out, first);
    let second = e.mem.u32(from.wrapping_add(STEP));
    e.mem.set_u32(out.wrapping_add(STEP), second);
    let third = e.mem.u32(from.wrapping_add(STEP_2));
    let fourth = e.mem.u32(from.wrapping_add(STEP_3));
    e.mem.set_u32(out.wrapping_add(STEP_2), third);
    e.mem.set_u32(out.wrapping_add(STEP_3), fourth);
    Ptr::<()>::new(out)
}

fn component_release_array_3(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

pub(super) fn component_clear_array_2(
    e: &mut Engine,
    allocator: u32,
    data_field: u32,
    size_field: u32,
    capacity_field: u32,
    entry_size: u32,
) {
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let capacity = e.mem.u32(capacity_field);
    e.mem.set_u32(size_field, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(data_field);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(entry_size)],
        );
    }
    e.mem.set_u32(data_field, 0);
    e.mem.set_u32(capacity_field, RECORD);
}

pub(super) fn component_release_field(e: &mut Engine, field: u32) {
    let object = e.mem.u32(field);
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
    e.mem.set_u32(field, 0);
}

fn component_release_slot(e: &mut Engine, address: u32) {
    let object = e.mem.u32(address);
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
    e.mem.set_u32(address, 0);
}

fn component_release_array_4(e: &mut Engine, this: Ptr, base: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const MASK_2: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let heap = component_allocator(e);
    let capacity = e.mem.u32((this.addr() + base) + FIELD_8);
    e.mem.set_u32((this.addr() + base) + FIELD_4, 0);
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(this.addr() + base);
        e.vcall(
            heap,
            SLOT,
            &args![data, (capacity & MASK_2).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(this.addr() + base, 0);
    e.mem.set_u32((this.addr() + base) + FIELD_8, RECORD);
}

pub(super) fn component_raise_end(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let position = i32::from_ne_bytes((e.mem.u32(this.addr() + FIELD_8)).to_ne_bytes());
    let end = i32::from_ne_bytes((e.mem.u32(this.addr() + FIELD_C)).to_ne_bytes());
    let larger = if position > end { position } else { end };
    e.mem.set_u32(
        this.addr() + FIELD_C,
        u32::from_ne_bytes(larger.to_ne_bytes()),
    );
}

fn component_map_insert_2(e: &mut Engine, map: u32, class: u32, bits: u32) {
    const FIELD_10: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(class),
            crate::word_as(bits)
        )
    );
}

fn component_set_reference(e: &mut Engine, this: Ptr, offset: u32, value: Ptr) {
    if value.addr() != 0 {
        e.call(0x00c9_0510, &args![value]);
    }
    let old = e.mem.u32(this.addr() + offset);
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(this.addr() + offset, value.addr());
}

pub(super) fn component_swap_bytes(e: &mut Engine, base: u32, first: i32, second: i32) {
    let first = u32::from_ne_bytes(first.to_ne_bytes());
    let second = u32::from_ne_bytes(second.to_ne_bytes());
    let held = e.mem.u8(base.wrapping_add(first));
    let other = e.mem.u8(base.wrapping_add(second));
    e.mem.set_u8(base.wrapping_add(first), other);
    e.mem.set_u8(base.wrapping_add(second), held);
}

fn component_array_free_storage_with_capacity(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    capacity: u32,
    element_bytes: u32,
) {
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & MASK).wrapping_mul(element_bytes);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
}

fn component_array_clear_and_deallocate(e: &mut Engine, array: u32, element_bytes: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    component_array_free_storage_with_capacity(e, allocator, array, capacity, element_bytes);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_scalar_deleting_with_router(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
    vtable: u32,
    size: u32,
) -> Ptr {
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

pub(super) fn component_free_array(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let buffer = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![buffer, (capacity & MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_copy_float_3(e: &mut Engine, from: u32, to: u32) {
    let value = engine_core::x87::x87_quiet(e.mem.f32(from));
    e.mem.set_f32(to, value);
}

pub(super) fn component_allocate_2(e: &mut Engine, size: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![size]).u32()
}

fn component_deallocate(e: &mut Engine, block: u32, size: u32) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![block, size]);
}

fn component_set_working_vtables(e: &mut Engine, this: u32) {
    const RECORD: u32 = 0x010e_88b4;
    const STEP: u32 = 8;
    const RECORD_2: u32 = 0x010e_88a4;
    e.mem.set_u32(this, RECORD);
    e.mem.set_u32(this.wrapping_add(STEP), RECORD_2);
}

fn component_store_array_vtables(e: &mut Engine, this: u32) {
    const RECORD: u32 = 0x010e_90e8;
    const STEP: u32 = 8;
    const RECORD_2: u32 = 0x010e_90dc;
    const STEP_2: u32 = 0xc;
    const RECORD_3: u32 = 0x010e_90c8;
    const STEP_3: u32 = 0x10;
    const RECORD_4: u32 = 0x010e_90bc;
    const STEP_4: u32 = 0x14;
    const RECORD_5: u32 = 0x010e_90b0;
    e.mem.set_u32(this, RECORD);
    e.mem.set_u32(this.wrapping_add(STEP), RECORD_2);
    e.mem.set_u32(this.wrapping_add(STEP_2), RECORD_3);
    e.mem.set_u32(this.wrapping_add(STEP_3), RECORD_4);
    e.mem.set_u32(this.wrapping_add(STEP_4), RECORD_5);
}

fn component_swap_byte_pair(e: &mut Engine, base: u32, first: u32, second: u32) {
    let low = e.mem.u8(base.wrapping_add(first));
    let high = e.mem.u8(base.wrapping_add(second));
    e.mem.set_u8(base.wrapping_add(first), high);
    e.mem.set_u8(base.wrapping_add(second), low);
}

// Typed from 00c672a0
pub fn bhkworld_update_sp_world_object(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 8;
    const STEP_4: u32 = 0x1c;
    const MASK: u32 = 0x7f;
    const SLOT: u32 = 0xc4;
    let world_object =
        (Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()))).addr();
    let new_bits = e.mem.u32(request.addr().wrapping_add(STEP));
    let expected = e.mem.u32(request.addr().wrapping_add(STEP_2));
    let havok_object = e.mem.u32(world_object.wrapping_add(STEP_3));
    let mut word = 0u32;
    if havok_object != 0 {
        let member = havok_object.wrapping_add(STEP);
        if member != 0 {
            word = e.mem.u32(member.wrapping_add(STEP_4));
        }
    }
    let current = word & MASK;
    if new_bits == current {
        return;
    }
    if (expected != 0) && (expected != current) {
        return;
    }
    let updated = ((word ^ new_bits) & MASK) ^ word;
    if havok_object != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words world_object);
        let member = havok_object.wrapping_add(STEP);
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words world_object);
        if member != 0 {
            e.mem.set_u32(member.wrapping_add(STEP_4), updated);
        }
    }
    e.vcall(world_object, SLOT, &args![]);
}

// Typed from 00c68e30
pub fn bhk_world_set_debug_object_color(e: &mut Engine, this: Ptr, object: Ptr, color: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_7C: u32 = 0x7c;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 8;
    const STRIDE: u32 = 8;
    let wrapper = e.mem.u32(object.addr() + FIELD_8);
    let reference = if wrapper != 0 {
        wrapper + FIELD_10
    } else {
        0u32
    };
    let array = this.addr() + FIELD_7C;
    let memory = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(memory + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    if slot != 0 {
        e.mem.set_u32(slot, reference);
        e.mem.set_u32(slot + FIELD_4, color);
    }
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00c6b910
pub fn bhknicollisionobject_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a8_0fa0,
        crate::geometry::nimain_objects::collision_object_construct(e, crate::word_as(this))
    );
    component_finish_construction(e, this)
}

// Typed from 00c6b950
pub fn bhknicollisionobject_construct_2(e: &mut Engine, this: Ptr, scene_object: Ptr) -> Ptr {
    {
        let arg0 = this;
        let arg1 = scene_object;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_10d0, crate::nimain::collision_object::construct(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    component_finish_construction(e, this)
}

// Typed from 00c6c290
pub fn bhknicollisionobject_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_4314;
    const OBJECT_COUNT: u32 = 0x0126_7b60;
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0xa0;
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    let body = Ptr::<()>::new(e.mem.u32(this.byte_add(SP_WORLD_OBJECT).addr()));
    if !body.is_null() {
        e.vcall(body.addr(), SLOT, &args![]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_b980,
        crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
            e,
            this.cast(),
            Ptr::NULL
        )
    );
    let remaining = (Ptr::<()>::new(e.mem.u32(this.byte_add(SP_WORLD_OBJECT).addr()))).addr();
    component_release_reference(e, remaining);
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a8_0fc0,
        crate::geometry::nimain_objects::collision_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c74820
pub fn initialize_offset(e: &mut Engine, this: u32, index: u32, flag: u32) {
    const FIELD_43: u32 = 0x43;
    const FIELD_21D: u32 = 0x21d;
    const FIELD_21E: u32 = 0x21e;
    const STRIDE: u32 = 0x30;
    const STEP: u32 = 0x1bc;
    let flag = flag.to_le_bytes()[0];
    if flag != 0 {
        let value = if e.mem.u8(this + FIELD_43) == 0 {
            u8::from(e.mem.u8(this + FIELD_21D) != 0)
        } else {
            e.mem.u8(this + FIELD_21E)
        };
        e.mem.set_u8(this + FIELD_21E, value);
    }
    if e.mem.u8(this + FIELD_21E) != 0 {
        let slot = this
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        e.mem.set_u8(slot, flag);
    }
}

// Typed from 00c74870
pub fn set_stride(e: &mut Engine, this: u32, index: u32, value: f32) {
    const STRIDE: u32 = 0x30;
    const STEP: u32 = 0x1b4;
    let slot = this
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem
        .set_u32(slot, engine_core::x87::x87_quiet_bits(value.to_bits()));
}

// Typed from 00c74890
pub fn set_stride_2(e: &mut Engine, this: u32, index: u32, value: u32) {
    const STRIDE: u32 = 0x30;
    const STEP: u32 = 0x1b0;
    let slot = this
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem.set_u32(slot, value);
}

// Typed from 00c748d0
pub fn initialize_stride(e: &mut Engine, this: u32, index: u32, first: f32, second: f32) {
    const STRIDE: u32 = 0x50;
    const STEP: u32 = 0x134;
    const STEP_2: u32 = 0x138;
    let base = this.wrapping_add(index.wrapping_mul(STRIDE));
    e.mem.set_u32(
        base.wrapping_add(STEP),
        engine_core::x87::x87_quiet_bits(first.to_bits()),
    );
    e.mem.set_u32(
        base.wrapping_add(STEP_2),
        engine_core::x87::x87_quiet_bits(second.to_bits()),
    );
}

// Typed from 00c75cc0
pub fn bhkragdollcontroller_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4c64;
    component_map_destruct(e, this.addr(), RECORD);
}

// Typed from 00c75ce0
pub fn bhkragdollcontroller_update_in_order(
    e: &mut Engine,
    _this: u32,
    item: Ptr,
    key: u32,
    value: u32,
) {
    component_replace_reference(e, item.addr(), key, value);
}

// Typed from 00c75d90
pub fn bhkragdollcontroller_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4c84;
    const RECORD_2: u32 = 0x010c_4c64;
    component_derived_map_destruct(e, this.addr(), RECORD, RECORD_2);
}

// Typed from 00c75e00
pub fn bhkragdollcontroller_destruct_3(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4ca4;
    component_map_destruct(e, this.addr(), RECORD);
}

// Typed from 00c75e20
pub fn bhkragdollcontroller_update_in_order_2(
    e: &mut Engine,
    _this: u32,
    item: Ptr,
    key: u32,
    value: u32,
) {
    component_replace_reference(e, item.addr(), key, value);
}

// Typed from 00c75ed0
pub fn bhkragdollcontroller_destruct_4(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4cc4;
    const RECORD_2: u32 = 0x010c_4ca4;
    component_derived_map_destruct(e, this.addr(), RECORD, RECORD_2);
}

// Typed from 00c75f80
pub fn bhkragdollcontroller_destruct_5(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4cf8;
    component_map_destruct(e, this.addr(), RECORD);
}

// Typed from 00c75fa0
pub fn bhkragdollcontroller_destruct_6(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4d18;
    const RECORD_2: u32 = 0x010c_4cf8;
    component_derived_map_destruct(e, this.addr(), RECORD, RECORD_2);
}

// Typed from 00c76030
pub fn bhkragdollcontroller_destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const RECORD: u32 = 0x010c_4c64;
    component_map_delete(e, this, RECORD, flags)
}

// Typed from 00c76070
pub fn bhkragdollcontroller_destruct_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const RECORD: u32 = 0x010c_4ca4;
    component_map_delete(e, this, RECORD, flags)
}

// Typed from 00c760b0
pub fn bhkragdollcontroller_destruct_9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const RECORD: u32 = 0x010c_4cf8;
    component_map_delete(e, this, RECORD, flags)
}

// Typed from 00c76220
pub fn bhkragdollcontroller_get_offset(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_20: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_8: u32 = 8;
    let table = e.mem.u32(this.addr() + FIELD_20);
    let slot = e.mem.i32(table.wrapping_add(index.wrapping_mul(STRIDE)));
    if slot < 0 {
        return 0;
    }
    let entries = e.mem.u32(this.addr() + FIELD_8);
    e.mem
        .u32(entries.wrapping_add((u32::from_ne_bytes(slot.to_ne_bytes())).wrapping_mul(STRIDE)))
}

// Typed from 00c762f0
pub fn bhkragdollcontroller_get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_48: u32 = 0x48;
    const FIELD_2B8: u32 = 0x2b8;
    const FIELD_20: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_8: u32 = 8;
    let list = e.mem.u32(this.addr() + FIELD_48);
    if list == 0 {
        return 0;
    }
    let position = e.mem.u32(this.addr() + FIELD_2B8);
    let table = e.mem.u32(list + FIELD_20);
    let slot = e.mem.i32(table.wrapping_add(position.wrapping_mul(STRIDE)));
    if slot < 0 {
        return 0;
    }
    let entries = e.mem.u32(list + FIELD_8);
    e.mem
        .u32(entries.wrapping_add((u32::from_ne_bytes(slot.to_ne_bytes())).wrapping_mul(STRIDE)))
}

// Typed from 00c7b0b0
pub fn bhkragdollcontroller_update_argument(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xd0;
    component_release_havok_array(e, this.addr(), ARGUMENT);
}

// Typed from 00c7b0f0
pub fn bhkragdollcontroller_update_argument_2(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 4;
    component_release_havok_array(e, this.addr(), ARGUMENT);
}

// Typed from 00c7bf10
pub fn bhkragdollcontroller_update_argument_3(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 8;
    component_release_havok_array(e, this.addr(), ARGUMENT);
}

// Typed from 00c7bf50
pub fn bhkragdollcontroller_update_argument_4(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 2;
    component_release_havok_array(e, this.addr(), ARGUMENT);
}

// Typed from 00c7bf90
pub fn bhkragdollcontroller_update_argument_5(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x30;
    component_release_havok_array(e, this.addr(), ARGUMENT);
}

// Typed from 00c7c030
pub fn bhkragdollcontroller_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const ARGUMENT: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x30;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    component_release_havok_array(e, base + FIELD_2C, ARGUMENT);
    component_release_havok_array(e, base + FIELD_1C, ARGUMENT);
    component_release_havok_array(e, base + FIELD_10, ARGUMENT_2);
    component_release_havok_array(e, base + FIELD_4, ARGUMENT_2);
}

// Typed from 00c7c2b0
pub fn bhkragdollcontroller_destruct_10(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const ARGUMENT: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    component_release_havok_array(e, base + FIELD_2C, ARGUMENT);
    component_release_havok_array(e, base + FIELD_20, ARGUMENT);
    component_release_havok_array(e, base + FIELD_14, ARGUMENT);
}

// Typed from 00c7d480
pub fn bhkragdollcontroller_destruct_11(e: &mut Engine, this: Ptr) {
    component_stack_array_destruct(e, this.addr());
}

// Typed from 00c7d520
pub fn bhkragdollcontroller_destruct_12(e: &mut Engine, this: Ptr) {
    component_stack_array_destruct(e, this.addr());
}

// Typed from 00c84e20
pub fn bhk_shape_copy_cinfo(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_8: u32 = 8;
    let mut value = 0u32;
    if this.addr() != 0 {
        let object = e.mem.u32(this.addr() + FIELD_8);
        if object != 0 {
            value = e.mem.u32(object + FIELD_8);
        }
    }
    e.mem.set_u32(out.addr(), value);
}

// Typed from 00c8d170
pub fn bhk_rigid_body_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    const PHK_OBJECT: u32 = 8;
    if this.is_null() {
        return;
    }
    let body = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
    if !body.is_null() {
        component_lock(e, this);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_8800,
            crate::havok::rigid_body::rigid_body_set_position(
                e,
                crate::word_as(body),
                crate::word_as(position)
            )
        );
        component_lock(e, this);
    }
}

// Typed from 00c8d1a0
pub fn bhk_rigid_body_set_rotation(e: &mut Engine, this: Ptr, rotation: Ptr) {
    const PHK_OBJECT: u32 = 8;
    if this.is_null() {
        return;
    }
    let body = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
    if !body.is_null() {
        component_lock(e, this);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_8830,
            crate::havok::rigid_body::rigid_body_set_rotation(
                e,
                crate::word_as(body),
                crate::word_as(rotation)
            )
        );
        component_lock(e, this);
    }
}

// Typed from 00c8f510
pub fn bhk_rigid_body_cinfo_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_1A: u32 = 0x1a;
    const FIELD_20: u32 = 0x20;
    const FIELD_C8: u32 = 0xc8;
    const DEFAULT_CINFO_MAX_LINEAR_VELOCITY: u32 = 0x0102_2958;
    const FIELD_D7: u32 = 0xd7;
    const FIELD_CC: u32 = 0xcc;
    const DEFAULT_CINFO_MAX_ANGULAR_VELOCITY: u32 = 0x010c_60d8;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_u32(base + FIELD_14, RECORD);
    e.mem.set_u8(base + FIELD_8, 1);
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + FIELD_4, 0);
    e.mem.set_u8(base + FIELD_18, 1);
    e.mem.set_u16(base + FIELD_1A, u16::MAX);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_5ea0,
        crate::havok::rigid_body::rigid_body_cinfo_construct(e, crate::word_as(base + FIELD_20))
    );
    component_copy_float(e, base + FIELD_C8, DEFAULT_CINFO_MAX_LINEAR_VELOCITY);
    e.mem.set_u8(base + FIELD_D7, u8::MAX);
    component_copy_float(e, base + FIELD_CC, DEFAULT_CINFO_MAX_ANGULAR_VELOCITY);
    this
}

// Typed from 00c904e0
pub fn hkreferencedobject_initialize_globals(e: &mut Engine) {
    const LOCK_RECORD: u32 = 0x0126_81d4;
    let lock = e.mem.u32(LOCK_RECORD);
    component_lock_leave(e, lock);
}

// Typed from 00c912e0
pub fn register_world_helpers(e: &mut Engine, world: Ptr, registry: Ptr) {
    const ARGUMENT: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0xc;
    const ARGUMENT_2: u32 = 0x14;
    const VALUE_2: u16 = 0x14;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010c_6420;
    const FIELD_E: u32 = 0xe;
    const FIELD_10: u32 = 0x10;
    const VALUE_3: u32 = 3;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x010c_6378;
    const ARGUMENT_3: u32 = 2;
    const ARGUMENT_4: u32 = 3;
    let first = component_allocate_2(e, ARGUMENT);
    e.mem.set_u16(first + FIELD_4, VALUE);
    let first = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_d450,
        crate::havok::lifecycle::hkpsimpleconstraintcontactmgr_construct(
            e,
            crate::word_as(first),
            crate::word_as(world)
        )
    )
    .addr();
    let second = component_allocate_2(e, ARGUMENT);
    e.mem.set_u16(second + FIELD_4, VALUE);
    let second = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_ca20,
        crate::havok::contacts::report_contact_mgr_factory_construct(
            e,
            crate::word_as(second),
            crate::word_as(world)
        )
    )
    .addr();
    let third = component_allocate_2(e, ARGUMENT_2);
    e.mem.set_u16(third + FIELD_4, VALUE_2);
    e.mem.set_u16(third + FIELD_6, 1);
    e.mem.set_u32(third, RECORD);
    e.mem.set_u16(third + FIELD_E, 1);
    e.mem.set_u32(third + FIELD_10, VALUE_3);
    e.mem.set_u32(third + FIELD_8, RECORD_2);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_b240, crate::havok::handle_and_word_helpers::support_91_a_row_and_a_column_are_replaced_dispatch::a_row_and_a_column_are_replaced(e,crate::word_as(registry),crate::word_as(first),crate::word_as(1u32)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_b240, crate::havok::handle_and_word_helpers::support_91_a_row_and_a_column_are_replaced_dispatch::a_row_and_a_column_are_replaced(e,crate::word_as(registry),crate::word_as(second),crate::word_as(ARGUMENT_3)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_b240, crate::havok::handle_and_word_helpers::support_91_a_row_and_a_column_are_replaced_dispatch::a_row_and_a_column_are_replaced(e,crate::word_as(registry),crate::word_as(third),crate::word_as(ARGUMENT_4)));
    e.call(0x00c9_05b0, &args![first]);
    e.call(0x00c9_05b0, &args![second]);
    e.call(0x00c9_05b0, &args![third]);
}

// Typed from 00c929e0
pub fn hkpworld_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x44;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x44;
    let block = component_allocate_2(e, ARGUMENT);
    e.mem.set_u16(block + FIELD_4, VALUE);
    let system = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_65e0,
        crate::havok::lifecycle::physics_system_construct(e, crate::word_as(block))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_27c0,
        super::hkpworld_e::collect_system_bodies(e, system, this)
    );
    super::hkpworld_e::collect_system_members(e, this, system);
    system
}

// Typed from 00c983b0
pub fn hkp_world_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3e50,
        crate::havok::hkpworld_k::destructor(e, crate::word_as(this))
    );
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 00c99ce0
pub fn hkdebugdisplay_update_enter_critical_section(e: &mut Engine, this: Ptr, handler: u32) {
    const LOCK: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const HANDLER_CAPACITY: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const HANDLER_COUNT: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const HANDLERS: u32 = 8;
    const STRIDE: u32 = 4;
    let lock = (Ptr::<()>::new(e.mem.u32(this.byte_add(LOCK).addr()))).addr();
    e.call(0x00fd_f05c, &args![lock]);
    let array = this.addr() + FIELD_8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(this.byte_add(HANDLER_CAPACITY).addr()) & MASK;
    if u32::from_ne_bytes(e.mem.i32(this.byte_add(HANDLER_COUNT).addr()).to_ne_bytes()) == capacity
    {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let count = e.mem.i32(this.byte_add(HANDLER_COUNT).addr());
    let data = (Ptr::<()>::new(e.mem.u32(this.byte_add(HANDLERS).addr()))).addr();
    e.mem.set_u32(
        data.wrapping_add((u32::from_ne_bytes(count.to_ne_bytes())).wrapping_mul(STRIDE)),
        handler,
    );
    e.mem
        .set_i32(this.byte_add(HANDLER_COUNT).addr(), count.wrapping_add(1));
    let lock = (Ptr::<()>::new(e.mem.u32(this.byte_add(LOCK).addr()))).addr();
    e.call(0x00fd_f100, &args![lock]);
}

// Typed from 00c9c400
pub fn hkp_entity_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const ENTITY_SLAVES_SIZE: u32 = 0xb8;
    const SHIFT: u32 = 2;
    const FIELD_BC: u32 = 0xbc;
    const MASK: u32 = 0x3fff_ffff;
    const ENTITY_SLAVES_DATA: u32 = 0xb4;
    const NAME_CONSTRAINTS_SLAVE: u32 = 0x010c_6f4c;
    const ENTITY_CLASS_RECORD: u32 = 0x0126_88c8;
    const FIELD_206: u32 = 0x206;
    const MASK_2: u32 = 0x8000;
    const FIELD_10: u32 = 0x10;
    const FIELD_200: u32 = 0x200;
    const FIELD_204: u32 = 0x204;
    const NAME_COLLISION_LISTENERS: u32 = 0x010c_6f3c;
    const MASK_3: u32 = 0x3fff;
    const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;
    const FIELD_E: u32 = 0xe;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const NAME_ENTITY_LISTENERS: u32 = 0x010c_6f2c;
    const FIELD_6: u32 = 6;
    const FIELD_4: u32 = 4;
    const NAME_ACTIVATION_LISTENERS: u32 = 0x010c_6f18;
    const FIELD_1F8: u32 = 0x1f8;
    const SLOT: u32 = 0xc;
    const NAME_SAVED_MOTION: u32 = 0x010c_6f0c;
    const WORLD_OBJECT_CLASS_RECORD: u32 = 0x0126_8808;
    let me = this.addr();
    let used = e.mem.u32(me + ENTITY_SLAVES_SIZE) << SHIFT;
    let allocated = (e.mem.u32(me + FIELD_BC) & MASK) << SHIFT;
    let data = e.mem.u32(me + ENTITY_SLAVES_DATA);
    component_report_array(e, collector, NAME_CONSTRAINTS_SLAVE, data, used, allocated);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_6580, crate::havok::serialization_and_statistics::hkstatisticscollectorutil_link::hk_statistics_collector_util_add_class_contents(e,crate::word_as(me),crate::word_as(ENTITY_CLASS_RECORD),crate::word_as(collector)));
    let capacity = u32::from(e.mem.u16(me + FIELD_206));
    if ((capacity & MASK_2) == 0) || (e.mem.u8(collector + FIELD_10) != 0) {
        let data = e.mem.u32(me + FIELD_200);
        let used = u32::from(e.mem.u16(me + FIELD_204)) << SHIFT;
        component_report_array(
            e,
            collector,
            NAME_COLLISION_LISTENERS,
            data,
            used,
            (capacity & MASK_3) << SHIFT,
        );
    }
    let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
    if block != 0 {
        let capacity = u32::from(e.mem.u16(block + FIELD_E));
        if ((capacity & MASK_2) == 0) || (e.mem.u8(collector + FIELD_10) != 0) {
            let data = e.mem.u32(block + FIELD_8);
            let used = u32::from(e.mem.u16(block + FIELD_C)) << SHIFT;
            component_report_array(
                e,
                collector,
                NAME_ENTITY_LISTENERS,
                data,
                used,
                (capacity & MASK_3) << SHIFT,
            );
        }
        let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
        let capacity = u32::from(e.mem.u16(block + FIELD_6));
        if ((capacity & MASK_2) == 0) || (e.mem.u8(collector + FIELD_10) != 0) {
            let data = e.mem.u32(block);
            let used = u32::from(e.mem.u16(block + FIELD_4)) << SHIFT;
            component_report_array(
                e,
                collector,
                NAME_ACTIVATION_LISTENERS,
                data,
                used,
                (capacity & MASK_3) << SHIFT,
            );
        }
    }
    let saved_motion = e.mem.u32(me + FIELD_1F8);
    e.vcall(
        collector,
        SLOT,
        &args![NAME_SAVED_MOTION, saved_motion, 0u32],
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2b00,
        crate::havok::methods::hkp_world_object_calc_content_statistics(
            e,
            crate::word_as(me),
            crate::word_as(collector),
            crate::word_as(WORLD_OBJECT_CLASS_RECORD)
        )
    );
}

// Typed from 00c9d100
pub fn hkp_motion_construct(e: &mut Engine, this: Ptr, flag: u32) {
    const RECORD: u32 = 0x010c_6bec;
    component_motion_tail(e, this, flag, RECORD);
}

// Typed from 00c9d130
pub fn hkpentity_construct(e: &mut Engine, this: Ptr, flag: u32) {
    const RECORD: u32 = 0x010c_6cdc;
    component_motion_tail(e, this, flag, RECORD);
}

// Typed from 00c9d190
pub fn hkpentity_construct_2(e: &mut Engine, this: Ptr, flag: u32) {
    const RECORD: u32 = 0x010c_6d54;
    component_motion_tail(e, this, flag, RECORD);
}

// Typed from 00c9d1c0
pub fn hkpentity_construct_3(e: &mut Engine, this: Ptr, flag: u32) {
    const RECORD: u32 = 0x010c_6dc4;
    component_motion_tail(e, this, flag, RECORD);
}

// Typed from 00c9d1f0
pub fn hkpentity_construct_4(e: &mut Engine, this: Ptr, flag: u32) {
    const RECORD: u32 = 0x010c_6e34;
    component_motion_tail(e, this, flag, RECORD);
}

// Typed from 00c9d220
pub fn hkpentity_construct_5(e: &mut Engine, this: Ptr, flag: u32) {
    const RECORD: u32 = 0x010c_6ea4;
    component_motion_tail(e, this, flag, RECORD);
}

// Typed from 00c9d3b0
pub fn hkp_world_object_destruct(e: &mut Engine, this: Ptr) {
    const WORLD_OBJECT_VTABLE: u32 = 0x010c_6f64;
    const FIELD_10: u32 = 0x10;
    const FIELD_84: u32 = 0x84;
    const FIELD_78: u32 = 0x78;
    const ARGUMENT: u32 = 4;
    const FIELD_74: u32 = 0x74;
    const FIELD_60: u32 = 0x60;
    const ARGUMENT_2: u32 = 3;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let me = this.addr();
    e.mem.set_u32(me, WORLD_OBJECT_VTABLE);
    let first = e.mem.u32(me + FIELD_10);
    if first != 0 {
        e.call(0x00c9_05b0, &args![first]);
    }
    let second = e.mem.u32(me + FIELD_84);
    if second != 0 {
        e.call(0x00c9_05b0, &args![second]);
    }
    component_big_array_release(e, me + FIELD_78, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(me + FIELD_74))
    );
    component_big_array_release(e, me + FIELD_60, ARGUMENT_2);
    e.mem.set_u32(me, BASE_OBJECT_VTABLE);
}

// Typed from 00ca4780
pub fn get_m_entries(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    const M_ENTRIES: u32 = 0x88;
    const STEP: u32 = 4;
    const SHIFT: u32 = 0x14;
    const STRIDE: u32 = 8;
    let table = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_ENTRIES).addr()))).addr();
    e.mem.u32(
        table
            .wrapping_add(STEP)
            .wrapping_add((key >> SHIFT).wrapping_mul(STRIDE)),
    )
}

// Typed from 00caa1c0
pub fn bhklimitedhingeconstraint_construct(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const FIELD_C: u32 = 0xc;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const VTABLE_LIMITED_HINGE: u32 = 0x010c_5ce4;
    const COUNT_LIMITED_HINGE: u32 = 0x0126_8318;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + FIELD_C, 0);
    component_increment(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_LIMITED_HINGE);
    component_increment(e, COUNT_LIMITED_HINGE);
    object
}

// Typed from 00caba90
pub fn hkp_all_cd_point_collector_add_root_cd_point(e: &mut Engine, this: Ptr, point: Ptr) -> u32 {
    const M_HITS: u32 = 0x10;
    let hits = this.byte_add(M_HITS);
    let hit = component_append_hit(e, hits);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_12c0,
        crate::havok::camera_caster::root_cd_point_assign(
            e,
            crate::word_as(hit),
            crate::word_as(point)
        )
    )
}

// Typed from 00cabb00
pub fn hk_color_rgb_from_chars(
    _e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    const MASK: u32 = 0xff;
    const SHIFT: u32 = 8;
    let mut packed = (fourth & MASK) << SHIFT;
    packed = packed.wrapping_add(first & MASK) << SHIFT;
    packed = packed.wrapping_add(second & MASK) << SHIFT;
    packed.wrapping_add(third & MASK)
}

// Typed from 00cada30
pub fn hkp_character_proxy_add_character_proxy_listener(e: &mut Engine, this: Ptr, listener: Ptr) {
    const FIELD_80: u32 = 0x80;
    component_push_pointer(e, this.addr() + FIELD_80, listener.addr());
}

// Typed from 00cb0aa0
pub fn str_dup(e: &mut Engine, edi: Ptr) -> Ptr {
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(edi)); registers edi).i32();
    let allocator = component_allocator(e);
    let block = e
        .call(0x00c8_5690, &args![allocator, length.wrapping_add(1)])
        .ptr::<()>();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1090,
        crate::havok::entity_simulation::hk_string_str_cpy(
            e,
            crate::word_as(block),
            crate::word_as(edi)
        )
    );
    block
}

// Typed from 00cb0ad0
pub fn str_ndup(e: &mut Engine, eax: i32, ebx: Ptr) -> Ptr {
    let mut length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(ebx)); registers ebx).i32();
    if length > eax {
        length = eax;
    }
    let allocator = component_allocator(e);
    let block = e
        .call(0x00c8_5690, &args![allocator, length.wrapping_add(1)])
        .ptr::<()>();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_10b0,
        crate::havok::methods::hk_string_str_ncpy(
            e,
            crate::word_as(block),
            crate::word_as(ebx),
            crate::word_as(length)
        )
    );
    e.mem.set_u8(
        block
            .addr()
            .wrapping_add(u32::from_ne_bytes(length.to_ne_bytes())),
        0,
    );
    block
}

// Typed from 00cb0b10
pub fn assign(e: &mut Engine, eax: i32, ecx: Ptr, string_ptr: Ptr) {
    const MASK: u32 = 0xffff_fffe;
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    let old = e.mem.u32(string_ptr.addr());
    if (old & MASK) == ecx.addr() {
        return;
    }
    if (old & 1) != 0 {
        let allocator = component_allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_56c0,
            crate::havok::world_shapes::hk_memory_router_easy_free(
                e,
                crate::word_as(allocator),
                crate::word_as(old.wrapping_sub(1))
            )
        );
    }
    if ecx.is_null() {
        let empty = e.mem.u32(EMPTY_STRING_WORD);
        e.mem.set_u32(string_ptr.addr(), empty);
        return;
    }
    let copy = if eax == (-1) {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0aa0,
            crate::havok::components::str_dup(e, crate::word_as(ecx))
        ))
        .ptr::<()>()
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0ad0,
            crate::havok::components::str_ndup(e, crate::word_as(eax), crate::word_as(ecx))
        ))
        .ptr::<()>()
    };
    e.mem
        .set_u32(string_ptr.addr(), copy.addr().wrapping_add(1));
}

// Typed from 00cb11b0
pub fn hkstring_initialize(e: &mut Engine, text: Ptr, limit: i32, allocator: u32) -> Ptr {
    let mut length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).i32();
    if length > limit {
        length = limit;
    }
    let block = e
        .call(0x00c8_5690, &args![allocator, length.wrapping_add(1)])
        .ptr::<()>();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_10b0,
        crate::havok::methods::hk_string_str_ncpy(
            e,
            crate::word_as(block),
            crate::word_as(text),
            crate::word_as(u32::from_ne_bytes(length.to_ne_bytes()))
        )
    );
    e.mem.set_u8(
        block
            .addr()
            .wrapping_add(u32::from_ne_bytes(length.to_ne_bytes())),
        0,
    );
    block
}

// Typed from 00cb1980
pub fn hk_map_base_u32_get(e: &mut Engine, this: Ptr, key: u32, out: Ptr) -> u32 {
    const M_HASH_MOD: u32 = 8;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    let slot = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(this),crate::word_as(key)); registers this, key).u32();
    if (i32::from_ne_bytes(slot.to_ne_bytes())) <= e.mem.i32(this.byte_add(M_HASH_MOD).addr()) {
        let slots = e.mem.u32(this.addr());
        let value = e
            .mem
            .u32(slots.wrapping_add(slot.wrapping_mul(STRIDE)) + FIELD_4);
        e.mem.set_u32(out.addr(), value);
        return 0;
    }
    1
}

// Typed from 00cb3860
pub fn bhkrigidbodyt_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_WORLD_OBJECT: u32 = 0x0103_0394;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const COUNT_WORLD_OBJECT: u32 = 0x0126_810c;
    const VTABLE_ENTITY: u32 = 0x0103_02bc;
    const COUNT_ENTITY: u32 = 0x0126_81fc;
    const VTABLE_RIGID_BODY: u32 = 0x0103_01b4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const COUNT_RIGID_BODY: u32 = 0x0126_81bc;
    const VTABLE_CLASS: u32 = 0x010c_879c;
    const COUNT_CLASS: u32 = 0x0126_83c0;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me, VTABLE_WORLD_OBJECT);
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u32(me + FIELD_C, 0);
    component_count_up(e, COUNT_WORLD_OBJECT);
    e.mem.set_u32(me, VTABLE_ENTITY);
    component_count_up(e, COUNT_ENTITY);
    e.mem.set_u32(me, VTABLE_RIGID_BODY);
    e.mem.set_u32(me + FIELD_14, 0);
    e.mem.set_u32(me + FIELD_18, 0);
    component_count_up(e, COUNT_RIGID_BODY);
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u32(me, VTABLE_CLASS);
    component_count_up(e, COUNT_CLASS);
    this
}

// Typed from 00cb3ca0
pub fn hkp_world_operation_util_add_constraint_immediately(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
    notify: u32,
) -> Ptr {
    const WORLD_LOCK_COUNT: u32 = 0x94;
    let world_addr = world.addr();
    component_add_word(e, world_addr + WORLD_LOCK_COUNT, 1);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7ac0, crate::havok::world_utilities::hkpworldconstraintutil_agent::hkp_world_constraint_util_add_constraint(e,crate::word_as(world_addr),crate::word_as(constraint.addr())));
    if notify != 0 {
        typed_call!(
            super::FAMILY,
            0x00d0_0960,
            super::listeners::world_constraint_added(e, Ptr::new(world_addr), constraint.addr())
        );
    }
    component_release_critical_lock(e, world_addr);
    constraint
}

// Typed from 00cb99a0
pub fn bhkragdolltemplate_construct(e: &mut Engine, this: Ptr, holder: u32) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const FIELD_4: u32 = 4;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    let adjusted = if holder == 0 { 0u32 } else { holder + FIELD_4 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9dd0,
        crate::havok::bhk_constraint::bhk_constraint_init(
            e,
            crate::word_as(this),
            crate::word_as(adjusted)
        )
    );
    component_count_up(e, COUNT_CONSTRAINT);
    this
}

// Typed from 00cb9a10
pub fn bhkragdolltemplate_construct_2(e: &mut Engine, this: Ptr, holder: u32) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
    const FIELD_4: u32 = 4;
    const COUNT_MALLEABLE: u32 = 0x0126_830c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    component_count_up(e, COUNT_CONSTRAINT);
    e.mem.set_u32(this.addr(), VTABLE_MALLEABLE);
    let adjusted = if holder == 0 { 0u32 } else { holder + FIELD_4 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9dd0,
        crate::havok::bhk_constraint::bhk_constraint_init(
            e,
            crate::word_as(this),
            crate::word_as(adjusted)
        )
    );
    component_count_up(e, COUNT_MALLEABLE);
    this
}

// Typed from 00cb9a90
pub fn bhkragdolltemplate_construct_3(
    e: &mut Engine,
    this: Ptr,
    vertex_a: Ptr,
    vertex_b: Ptr,
    radius: f32,
) -> Ptr {
    const VTABLE_SHAPE: u32 = 0x0103_0bf4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
    const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
    const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
    const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
    const VTABLE_CAPSULE_SHAPE: u32 = 0x0106_6e2c;
    const COUNT_CAPSULE_SHAPE: u32 = 0x0126_8324;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_SHAPE);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    component_count_up(e, COUNT_SHAPE);
    e.mem.set_u32(this.addr(), VTABLE_SPHERE_REP_SHAPE);
    component_count_up(e, COUNT_SPHERE_REP_SHAPE);
    e.mem.set_u32(this.addr(), VTABLE_CONVEX_SHAPE);
    component_count_up(e, COUNT_CONVEX_SHAPE);
    let radius = engine_core::x87::x87_quiet_bits(radius.to_bits());
    e.mem.set_u32(this.addr(), VTABLE_CAPSULE_SHAPE);
    component_count_up(e, COUNT_CAPSULE_SHAPE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_b0e0,
        crate::havok::capsule_shape::bhk_capsule_shape_init(
            e,
            crate::word_as(this),
            crate::word_as(vertex_a),
            crate::word_as(vertex_b),
            crate::word_as(radius)
        )
    );
    this
}

// Typed from 00cb9b30
pub fn bhkragdolltemplate_construct_4(e: &mut Engine, this: Ptr, holder: u32) -> Ptr {
    const VTABLE_BALL_AND_SOCKET: u32 = 0x010c_8b0c;
    const COUNT_BALL_AND_SOCKET: u32 = 0x0126_8648;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_99a0,
        crate::havok::components::bhkragdolltemplate_construct(
            e,
            crate::word_as(this),
            crate::word_as(holder)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_BALL_AND_SOCKET);
    component_count_up(e, COUNT_BALL_AND_SOCKET);
    this
}

// Typed from 00cb9b80
pub fn bhkragdolltemplate_construct_5(e: &mut Engine, this: Ptr, holder: u32) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;
    const FIELD_4: u32 = 4;
    const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr(), VTABLE_CONSTRAINT);
    component_count_up(e, COUNT_CONSTRAINT);
    e.mem.set_u32(this.addr(), VTABLE_RAGDOLL_CONSTRAINT);
    let adjusted = if holder == 0 { 0u32 } else { holder + FIELD_4 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9dd0,
        crate::havok::bhk_constraint::bhk_constraint_init(
            e,
            crate::word_as(this),
            crate::word_as(adjusted)
        )
    );
    component_count_up(e, COUNT_RAGDOLL_CONSTRAINT);
    this
}

// Typed from 00cb9c30
pub fn bhkragdolltemplate_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BALL_AND_SOCKET_CINFO: u32 = 0x010c_8cc8;
    component_construct_cinfo_holder(e, this, VTABLE_BALL_AND_SOCKET_CINFO)
}

// Typed from 00cb9c50
pub fn bhkragdolltemplate_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_RAGDOLL_CINFO: u32 = 0x010c_8ce4;
    component_construct_cinfo_holder(e, this, VTABLE_RAGDOLL_CINFO)
}

// Typed from 00cbb0c0
pub fn bhkragdolltemplate_query_operator_new(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x1c;
    const RAGDOLL_TEMPLATE_NAME: u32 = 0x011f_49e0;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let mut object = Ptr::<()>::NULL;
    if block != 0 {
        object = e
            .call(0x00cb_af20, &args![Ptr::<()>::new(block)])
            .ptr::<()>();
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(RAGDOLL_TEMPLATE_NAME)); registers object, RAGDOLL_TEMPLATE_NAME);
    object
}

// Typed from 00cbb8b0
pub fn hkp_mouse_spring_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_5C: u32 = 0x5c;
    const FIELD_58: u32 = 0x58;
    const FIELD_54: u32 = 0x54;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let base = this.addr();
    let array_allocator = component_allocator(e);
    let capacity_word = e.mem.u32(base + FIELD_5C);
    e.mem.set_u32(base + FIELD_58, 0);
    if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_54);
        e.vcall(
            array_allocator,
            SLOT,
            &args![data, (capacity_word & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(base + FIELD_54, 0);
    e.mem.set_u32(base + FIELD_5C, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b2b0,
        crate::havok::methods::hkp_unary_action_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let block_allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(block_allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00cbf280
pub fn hk_memory_allocator_buf_realloc(
    e: &mut Engine,
    this: Ptr,
    block: Ptr,
    old_bytes: i32,
    size_cell: Ptr,
) -> u32 {
    const SLOT: u32 = 0xc;
    const SLOT_2: u32 = 0x10;
    let new_block = e.vcall(this.addr(), SLOT, &args![size_cell]).u32();
    let mut copied = e.mem.i32(size_cell.addr());
    if old_bytes < copied {
        copied = old_bytes;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d2_caa0,
        crate::dispatch::forward::hk_mem_util_mem_cpy(
            e,
            crate::word_as(new_block),
            crate::word_as(block),
            crate::word_as(copied)
        )
    );
    e.vcall(this.addr(), SLOT_2, &args![block, old_bytes]);
    new_block
}

// Typed from 00cc0500
pub fn hk_ostream_constructor(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const OSTREAM_VTABLE: u32 = 0x010c_9314;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let heap = component_allocator(e);
    let block = e.vcall(heap, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let writer = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_74c0, crate::havok::methods::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(e, crate::word_as(block), crate::word_as(a), crate::word_as(b), crate::word_as(c)); words block, a, b, c).addr();
    e.mem.set_u32(this.addr() + FIELD_8, writer);
    this
}

// Typed from 00cc0550
pub fn hk_ostream_construct(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const OSTREAM_VTABLE: u32 = 0x010c_9314;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x10;
    const TRACK_WRITER_VTABLE: u32 = 0x010c_933c;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let heap = component_allocator(e);
    let block = e.vcall(heap, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, TRACK_WRITER_VTABLE);
    e.mem.set_u32(block + FIELD_8, value);
    e.mem.set_u32(block + FIELD_C, 1);
    e.mem.set_u32(this.addr() + FIELD_8, block);
    this
}

// Typed from 00cc0630
pub fn hk_ostream_constructor_ov2(e: &mut Engine, this: Ptr, array: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const OSTREAM_VTABLE: u32 = 0x010c_9314;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let heap = component_allocator(e);
    let block = e.vcall(heap, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let writer = e
        .call(0x00cc_06f0, &args![Ptr::<()>::new(block), array, 1u32])
        .ptr::<()>();
    e.mem.set_u32(this.addr() + FIELD_8, writer.addr());
    this
}

// Typed from 00cc0690
pub fn hk_memory_track_stream_writer_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const TRACK_WRITER_VTABLE: u32 = 0x010c_933c;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x14;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), TRACK_WRITER_VTABLE);
    if (e.mem.u32(this.addr() + FIELD_C)) == 0 {
        let record = e.mem.u32(this.addr() + FIELD_8);
        if record != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6be0,
                crate::havok::components::destroy_memory_track(e, crate::word_as(record))
            );
            let heap = component_allocator(e);
            e.vcall(heap, SLOT, &args![record, ARGUMENT]);
        }
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if (flags & 1) != 0 {
        let heap = component_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(heap, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00cc06f0
pub fn hk_array_stream_writer_constructor(e: &mut Engine, this: Ptr, array: Ptr, flag: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const ARRAY_WRITER_VTABLE: u32 = 0x010c_9368;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), ARRAY_WRITER_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_8, array.addr());
    let size = e.mem.u32(array.addr() + FIELD_4);
    e.mem.set_u32(this.addr() + FIELD_C, size);
    e.mem.set_u32(this.addr() + FIELD_10, flag);
    let wanted =
        i32::from_ne_bytes(((e.mem.u32(array.addr() + FIELD_4)).wrapping_add(1)).to_ne_bytes());
    let heap = component_allocator(e);
    let capacity = i32::from_ne_bytes(((e.mem.u32(array.addr() + FIELD_8)) & MASK).to_ne_bytes());
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(heap),
                crate::word_as(array),
                crate::word_as(new_capacity),
                crate::word_as(1u32)
            )
        );
    }
    let held = e.mem.u32(this.addr() + FIELD_8);
    let end = e.mem.u32(held).wrapping_add(e.mem.u32(held + FIELD_4));
    e.mem.set_u8(end, 0);
    this
}

// Typed from 00cc0780
pub fn hk_array_stream_writer_destructor(e: &mut Engine, this: Ptr) {
    const ARRAY_WRITER_VTABLE: u32 = 0x010c_9368;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    const SLOT_2: u32 = 8;
    const ARGUMENT: u32 = 0xc;
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), ARRAY_WRITER_VTABLE);
    if (e.mem.u32(this.addr() + FIELD_10)) == 0 {
        let record = e.mem.u32(this.addr() + FIELD_8);
        if record != 0 {
            let heap = component_allocator(e);
            let capacity = e.mem.u32(record + FIELD_8);
            e.mem.set_u32(record + FIELD_4, 0);
            if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
                let data = e.mem.u32(record);
                e.vcall(heap, SLOT, &args![data, capacity & MASK]);
            }
            e.mem.set_u32(record, 0);
            e.mem.set_u32(record + FIELD_8, RECORD);
            let heap = component_allocator(e);
            e.vcall(heap, SLOT_2, &args![record, ARGUMENT]);
        }
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00cc1160
pub fn hkp_world_agent_util_remove_agent_and_its_toi_events(e: &mut Engine, agent: Ptr) {
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 0xcc;
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x28;
    let entity = e.mem.u32(agent.addr() + FIELD_10);
    let offset = u32::from_ne_bytes(i32::from(e.mem.i8(entity + FIELD_10)).to_ne_bytes());
    let holder = e.mem.u32(entity.wrapping_add(offset).wrapping_add(STEP));
    let inner = e.mem.u32(holder + FIELD_18);
    let object = e.mem.u32(inner + FIELD_8);
    e.vcall(object, SLOT, &args![agent]);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_10b0, crate::havok::world_utilities::hkpworldagentutil_computation::hkp_world_agent_util_remove_agent(e,crate::word_as(agent)));
}

// Typed from 00cc6030
pub fn hk_ragdoll_limits_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0xc0;
    if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
        let data = component_new_limits_data(e);
        e.mem.set_u32(this.addr() + FIELD_4, data);
    }
    VALUE
}

// Typed from 00cc6720
pub fn hk_ragdoll_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0x140;
    if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
        let data = component_new_constraint_data(e);
        e.mem.set_u32(this.addr() + FIELD_4, data);
    }
    DATA_SIZE
}

// Typed from 00cc7590
pub fn bhkprismaticconstraint_construct(e: &mut Engine, this: Ptr) -> Ptr {
    component_construct_cinfo(e, this.addr());
    this
}

// Typed from 00cd12e0
pub fn hkvisualdebugger_update_array_reserve_more(e: &mut Engine, this: Ptr, text: u32) -> u32 {
    const FIELD_50: u32 = 0x50;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let array = this.addr() + FIELD_50;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    if entry != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a60,
            crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(entry))
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(entry),
            crate::word_as(text)
        )
    )
    .addr()
}

// Typed from 00cd13c0
pub fn hkvisualdebugger_update_offset(e: &mut Engine, this: Ptr, function: u32, user: u32) {
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    component_push_word(e, this.addr() + FIELD_34, function);
    component_push_word(e, this.addr() + FIELD_40, user);
}

// Typed from 00cdf560
pub fn construct(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_b790;
    const FIELD_C: u32 = 0xc;
    const OBJECT_VTABLE: u32 = 0x010c_b798;
    const RECORD_2: u32 = 0x0108_cb00;
    const FIELD_10: u32 = 0x10;
    const RECORD_3: u32 = 0x0103_0ff0;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const RECORD_4: u32 = 0x3f80_0000;
    const FIELD_20: u32 = 0x20;
    const RECORD_5: u32 = 0x0101_62c0;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u8(base + FIELD_8, 0);
    component_copy_float_2(e, RECORD, base + FIELD_C);
    e.mem.set_u32(base, OBJECT_VTABLE);
    component_copy_float_2(e, RECORD_2, base + FIELD_10);
    e.mem.set_u8(base + FIELD_8, 1);
    component_copy_float_2(e, RECORD_3, base + FIELD_14);
    e.mem.set_u32(base + FIELD_18, RECORD_4);
    e.mem.set_u32(base + FIELD_20, RECORD_4);
    component_copy_float_2(e, RECORD_5, base + FIELD_1C);
    this
}

// Typed from 00ce5f90
#[allow(clippy::too_many_arguments)]
pub fn hka_skeleton_mapper_utils_compute_chain_mapping(
    e: &mut Engine,
    mode: u32,
    bones_a: Ptr,
    index_a: i16,
    bones_b: Ptr,
    index_b: i16,
    out: Ptr,
    tolerance: f32,
    fallback_scale: f32,
) {
    const STRIDE: i32 = 0x30;
    let slot_a = u32::from_ne_bytes(i32::from(index_a).wrapping_mul(STRIDE).to_ne_bytes());
    let slot_b = u32::from_ne_bytes(i32::from(index_b).wrapping_mul(STRIDE).to_ne_bytes());
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5a70, crate::havok::animation_and_ragdoll::hkaskeletonmapperutils_dispatch::hka_skeleton_mapper_utils_compute_mapping_transform(e,crate::word_as(mode),crate::word_as(Ptr::<()>::new(bones_a.addr().wrapping_add(slot_a))),crate::word_as(Ptr::<()>::new(bones_b.addr().wrapping_add(slot_b))),crate::word_as(out),crate::word_as(engine_core::x87::x87_quiet(tolerance)),crate::word_as(engine_core::x87::x87_quiet(fallback_scale))));
}

// Typed from 00cf2b50
pub fn hkp_aabb_phantom_add_overlapping_collidable(e: &mut Engine, this: Ptr, collidable: u32) {
    const FIELD_D0: u32 = 0xd0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_DC: u32 = 0xdc;
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_94c0,
        crate::havok::phantom::hkp_phantom_fire_collidable_added(
            e,
            crate::word_as(this),
            crate::word_as(collidable)
        )
    ) == 0
    {
        let array = this.addr() + FIELD_D0;
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
            let allocator = e.mem.u32(router + FIELD_10);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(ARGUMENT)
                )
            );
        }
        let size = e.mem.u32(array + FIELD_4);
        let data = e.mem.u32(array);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), collidable);
        e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
        e.mem.set_u8(this.addr() + FIELD_DC, 1);
    }
}

// Typed from 00cf2bf0
pub fn hkp_aabb_phantom_destruct(e: &mut Engine, this: Ptr) -> u32 {
    const AABB_PHANTOM_VTABLE: u32 = 0x010c_c004;
    e.mem.set_u32(this.addr(), AABB_PHANTOM_VTABLE);
    component_release_overlapping_array(e, this);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_8130, crate::havok::components::hkp_phantom_destruct(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00cf2c50
pub fn hkp_aabb_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_D4: u32 = 0xd4;
    if (e.mem.u32(this.addr() + FIELD_D4)) == 0 {
        component_release_overlapping_array(e, this);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7e20, crate::havok::components::hkp_phantom_deallocate_internal_arrays(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00cf4e30
pub fn hkp_binary_action_get_entities(e: &mut Engine, this: Ptr, entities: Ptr) {
    const ENTITY_A: u32 = 0x18;
    const ENTITY_B: u32 = 0x1c;
    let action = this.addr();
    let entity_a = e.mem.u32(action + ENTITY_A);
    component_array_push(e, entities.addr(), entity_a);
    let entity_b = e.mem.u32(action + ENTITY_B);
    component_array_push(e, entities.addr(), entity_b);
}

// Typed from 00cf4eb0
pub fn hkp_constraint_chain_instance_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const ACTION_BASE_VTABLE_A: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const ACTION_BASE_VTABLE_B: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), ACTION_BASE_VTABLE_A);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this.addr() + FIELD_14))
    );
    e.mem.set_u32(this.addr(), ACTION_BASE_VTABLE_B);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00cf5070
pub fn hkp_list_shape_get_offset(e: &mut Engine, this: Ptr, key: u32, _unused_1: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SHIFT: u32 = 4;
    let data = e.mem.u32(this.addr() + FIELD_8);
    e.mem.u32(data.wrapping_add(key << SHIFT))
}

// Typed from 00cf6080
pub fn hk_statistics_collector_util_add_array_data(
    e: &mut Engine,
    name: u32,
    data: u32,
    size: i32,
    capacity: i32,
    element_size: i32,
    collector: u32,
) {
    const SLOT: u32 = 0x14;
    const CHUNK_KIND_BLOCK: u32 = 3;
    let bytes = capacity.wrapping_mul(element_size);
    let allocated = component_allocated_size(e, data, u32::from_ne_bytes(bytes.to_ne_bytes()));
    let used = size.wrapping_mul(element_size);
    e.vcall(
        collector,
        SLOT,
        &args![CHUNK_KIND_BLOCK, name, data, used, allocated],
    );
}

// Typed from 00cf75f0
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x14;
    let base = this.addr();
    component_empty_array(e, base + FIELD_1C, ARGUMENT);
    component_empty_array(e, base + FIELD_10, ARGUMENT_2);
    component_empty_array(e, base, ARGUMENT_2);
}

// Typed from 00cfb1f0
pub fn update_offset(e: &mut Engine, this: Ptr, object: u32, first: u32, second: u32) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 8;
    const STRIDE_2: u32 = 4;
    let table = this.addr() + FIELD_C;
    let slot = table.wrapping_add(
        first
            .wrapping_add(second.wrapping_mul(STRIDE))
            .wrapping_mul(STRIDE_2),
    );
    component_replace_entry(e, slot, object);
    let slot = table.wrapping_add(
        second
            .wrapping_add(first.wrapping_mul(STRIDE))
            .wrapping_mul(STRIDE_2),
    );
    component_replace_entry(e, slot, object);
}

// Typed from 00cfd3f0
pub fn hkp_simple_constraint_contact_mgr_get_contact_point(
    e: &mut Engine,
    this: Ptr,
    id: u16,
) -> u32 {
    const FIELD_20: u32 = 0x20;
    const FIELD_3C: u32 = 0x3c;
    const SHIFT: u32 = 5;
    const STEP: u32 = 0x30;
    let ids = e.mem.u32(this.addr() + FIELD_20);
    let index = u32::from(e.mem.u8(ids.wrapping_add(u32::from(id))));
    let atom = e.mem.u32(this.addr() + FIELD_3C);
    ((index << SHIFT).wrapping_add(atom)).wrapping_add(STEP)
}

// Typed from 00d04450
pub fn hkjobqueue_update_offset(e: &mut Engine, this: Ptr, mask: u32) {
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 0x18;
    const FIELD_EA: u32 = 0xea;
    const STRIDE: u32 = 4;
    const FIELD_78: u32 = 0x78;
    let base = this.addr();
    let data = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4400,
        crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
    );
    let shared = e.mem.u32(base + FIELD_18);
    e.mem.set_u32(shared.wrapping_add(STEP), mask);
    let index = i32::from(e.mem.i8(base + FIELD_EA));
    let slot = component_waiting_slot(data, index);
    if e.mem.u16(slot) != 0 {
        component_decrement_u16(e, slot);
        let semaphore = e.mem.u32(
            base.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
                + FIELD_78,
        );
        component_release_semaphore(e, semaphore);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
}

// Typed from 00d04990
pub fn hk_job_queue_release_one_waiting_thread(e: &mut Engine, this: Ptr, index: i32, data: Ptr) {
    const FIELD_8C: u32 = 0x8c;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x78;
    let base = this.addr();
    if index < e.mem.i32(base + FIELD_8C) {
        let slot = component_waiting_slot(data.addr(), index);
        let waiting = e.mem.u16(slot);
        if waiting != 0 {
            e.mem.set_u16(slot, waiting.wrapping_sub(1));
            let semaphore = e.mem.u32(
                base.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
                    .wrapping_add(STEP),
            );
            component_release_semaphore(e, semaphore);
            return;
        }
    }
    typed_call!(
        super::FAMILY,
        0x00d0_48e0,
        super::object_patches::wake_job_queue(e, this, data)
    );
}

// Typed from 00d04a20
pub fn hkjobqueue_update_array_reserve_more(
    e: &mut Engine,
    this: Ptr,
    type_word: u32,
    subtype: u8,
    thread: u32,
) {
    const FIELD_1A0: u32 = 0x1a0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 0xc;
    const STRIDE: u32 = 0xc;
    let base = this.addr();
    let array = base + FIELD_1A0;
    let allocator = component_heap_allocator(e);
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & CAPACITY_MASK) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    let rule = data.wrapping_add(size.wrapping_mul(STRIDE));
    e.mem.set_u32(rule, type_word);
    e.mem.set_u8(rule + FIELD_4, subtype);
    e.mem.set_u32(rule + FIELD_8, thread);
    typed_call!(
        super::FAMILY,
        0x00d0_4590,
        super::object_patches::hk_job_queue_update_job_query_rules(e, this)
    );
}

// Typed from 00d056a0
pub fn hkjobqueue_invoke_offset(e: &mut Engine, ring: Ptr) {
    const FIELD_4: u32 = 4;
    const SHIFT: u32 = 7;
    let capacity = e.mem.u32(ring.addr() + FIELD_4);
    if capacity != 0 {
        let buffer = e.mem.u32(ring.addr());
        component_heap_free(e, buffer, capacity << SHIFT);
    }
}

// Typed from 00d056d0
pub fn hkjobqueue_update_mem_copy(e: &mut Engine, ring: Ptr, wanted: i32) {
    const FIELD_4: u32 = 4;
    const SHIFT: u32 = 7;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let ring = ring.addr();
    let capacity = e.mem.i32(ring + FIELD_4);
    if capacity >= wanted {
        return;
    }
    let doubled = capacity.wrapping_add(capacity);
    let wanted = if doubled >= wanted { doubled } else { wanted };
    let buffer = component_heap_alloc(e, (u32::from_ne_bytes(wanted.to_ne_bytes())) << SHIFT);
    let old = e.mem.u32(ring);
    if old != 0 {
        let count = e.mem.i32(ring + FIELD_10);
        if count != 0 {
            let tail = e.mem.i32(ring + FIELD_C);
            let head = e.mem.i32(ring + FIELD_8);
            let source = ((u32::from_ne_bytes(head.to_ne_bytes())) << SHIFT).wrapping_add(old);
            if tail > head {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(source),
                        crate::word_as((u32::from_ne_bytes(count.to_ne_bytes())) << SHIFT)
                    )
                );
            } else {
                let first = e
                    .mem
                    .u32(ring + FIELD_4)
                    .wrapping_sub(u32::from_ne_bytes(head.to_ne_bytes()))
                    << SHIFT;
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(source),
                        crate::word_as(first)
                    )
                );
                let rest = e.mem.u32(ring);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(first.wrapping_add(buffer)),
                        crate::word_as(rest),
                        crate::word_as((u32::from_ne_bytes(tail.to_ne_bytes())) << SHIFT)
                    )
                );
            }
        }
        e.mem.set_u32(ring + FIELD_8, 0);
        let count = e.mem.u32(ring + FIELD_10);
        e.mem.set_u32(ring + FIELD_C, count);
    }
    let old_capacity = e.mem.u32(ring + FIELD_4);
    if old_capacity != 0 {
        let old = e.mem.u32(ring);
        component_heap_free(e, old, old_capacity << SHIFT);
    }
    e.mem.set_u32(ring, buffer);
    e.mem
        .set_u32(ring + FIELD_4, u32::from_ne_bytes(wanted.to_ne_bytes()));
}

// Typed from 00d064a0
pub fn physics_system_add_rigid_body(e: &mut Engine, this: Ptr, body: u32) {
    const BODIES: u32 = 8;
    if body != 0 {
        e.call(0x00c9_0510, &args![body]);
        component_array_push_2(e, this.addr() + BODIES, body);
    }
}

// Typed from 00d064f0
pub fn physics_system_add_phantom(e: &mut Engine, this: Ptr, phantom: u32) {
    const PHANTOMS: u32 = 0x2c;
    if phantom != 0 {
        e.call(0x00c9_0510, &args![phantom]);
        component_array_push_2(e, this.addr() + PHANTOMS, phantom);
    }
}

// Typed from 00d06540
pub fn physics_system_add_constraint(e: &mut Engine, this: Ptr, constraint: u32) {
    const CONSTRAINTS: u32 = 0x14;
    if constraint != 0 {
        e.call(0x00c9_0510, &args![constraint]);
        component_array_push_2(e, this.addr() + CONSTRAINTS, constraint);
    }
}

// Typed from 00d06590
pub fn physics_system_add_action(e: &mut Engine, this: Ptr, action: u32) {
    const ACTIONS: u32 = 0x20;
    if action != 0 {
        e.call(0x00c9_0510, &args![action]);
        component_array_push_2(e, this.addr() + ACTIONS, action);
    }
}

// Typed from 00d06640
pub fn physics_system_destruct(e: &mut Engine, this: Ptr) {
    const PHYSICS_SYSTEM_VTABLE: u32 = 0x010c_ce28;
    const NAME: u32 = 0x38;
    const PHANTOMS: u32 = 0x2c;
    const ACTIONS: u32 = 0x20;
    const CONSTRAINTS: u32 = 0x14;
    const BODIES: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), PHYSICS_SYSTEM_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6090,
        crate::havok::physics_context::hkpphysicssystem_dispatch::physics_system_remove_all(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this.addr() + NAME))
    );
    component_array_release(e, this.addr() + PHANTOMS);
    component_array_release(e, this.addr() + ACTIONS);
    component_array_release(e, this.addr() + CONSTRAINTS);
    component_array_release(e, this.addr() + BODIES);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00d06c30
pub fn update_in_order(e: &mut Engine, array: Ptr, capacity: u32, element_size: u32) {
    component_move_small_array(e, array, capacity, element_size);
}

// Typed from 00d06fb0
pub fn hk_statistics_collector_add_normal_chunk(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    chunk: u32,
    used_size: i32,
    allocated_size: u32,
) {
    const SLOT: u32 = 0x14;
    let mut allocated_size = allocated_size;
    if (used_size > 0) && (allocated_size == 0) {
        allocated_size = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(chunk),
                crate::word_as(u32::from_ne_bytes(used_size.to_ne_bytes()))
            )
        );
    }
    e.vcall(
        this.addr(),
        SLOT,
        &args![1u32, name, chunk, used_size, allocated_size],
    );
}

// Typed from 00d07470
pub fn hkp_simulation_island_add_action(e: &mut Engine, this: Ptr, action: Ptr) {
    const FIELD_38: u32 = 0x38;
    const ACTION_ISLAND: u32 = 0xc;
    component_array_push_3(e, this.addr() + FIELD_38, action.addr());
    e.mem.set_u32(action.addr() + ACTION_ISLAND, this.addr());
}

// Typed from 00d07cf0
pub fn hkp_phantom_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused: u32,
) {
    const PHANTOM_CLASS_RECORD: u32 = 0x0126_8808;
    const FIELD_8C: u32 = 0x8c;
    const NAME_OVERLAP_LISTENERS: u32 = 0x010c_cf68;
    const FIELD_98: u32 = 0x98;
    const NAME_PHANTOM_LISTENERS: u32 = 0x010c_cf58;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2b00,
        crate::havok::methods::hkp_world_object_calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(PHANTOM_CLASS_RECORD)
        )
    );
    component_report_pointer_array(e, collector, this.addr() + FIELD_8C, NAME_OVERLAP_LISTENERS);
    component_report_pointer_array(e, collector, this.addr() + FIELD_98, NAME_PHANTOM_LISTENERS);
}

// Typed from 00d07da0
pub fn hkpphantom_update_array_reserve_more(e: &mut Engine, this: Ptr, listener: u32) {
    const FIELD_98: u32 = 0x98;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let array = this.addr() + FIELD_98;
    let allocator = component_allocator(e);
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), listener);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00d07de0
pub fn hkp_phantom_add_phantom_overlap_listener(e: &mut Engine, this: Ptr, listener: u32) {
    const FIELD_8C: u32 = 0x8c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let array = this.addr() + FIELD_8C;
    let allocator = component_allocator(e);
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), listener);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00d07e20
pub fn hkp_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    const FIELD_90: u32 = 0x90;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_98: u32 = 0x98;
    let me = this.addr();
    if e.mem.u32(me + FIELD_90) == 0 {
        component_release_pointer_array(e, me + FIELD_8C);
    }
    if e.mem.u32(me + FIELD_9C) == 0 {
        component_release_pointer_array(e, me + FIELD_98);
    }
}

// Typed from 00d08130
pub fn hkp_phantom_destruct(e: &mut Engine, this: Ptr) {
    const PHANTOM_VTABLE: u32 = 0x010c_7214;
    const FIELD_98: u32 = 0x98;
    const FIELD_8C: u32 = 0x8c;
    let me = this.addr();
    e.mem.set_u32(me, PHANTOM_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7910, crate::havok::physics_context::hkpphantom_dispatch::the_unnamed_listener_call_does_not_sweep_nulls(e,crate::word_as(this)));
    component_release_pointer_array(e, me + FIELD_98);
    component_release_pointer_array(e, me + FIELD_8C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_d3b0,
        crate::havok::components::hkp_world_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00d08330
pub fn delete_post_simulation_listener(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_cf7c;
    component_deleting_with_free(e, this, flags, RECORD)
}

// Typed from 00d08350
pub fn delete_kd_tree_cast_collector(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_cf8c;
    component_deleting_with_free(e, this, flags, RECORD)
}

// Typed from 00d08c90
pub fn push_back_to_active_list(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_24: u32 = 0x24;
    const ARGUMENT: u32 = 0xffff;
    const FIELD_44: u32 = 0x44;
    if (e.mem.u8(this.addr() + FIELD_24)) == 0 {
        return;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_8400, crate::havok::methods::hkp_world_object_set_tree_data(e, crate::word_as(object), crate::word_as(ARGUMENT)); words object, ARGUMENT);
    component_array_push_4(e, this.addr() + FIELD_44, object);
}

// Typed from 00d0a130
pub fn delete_aabb_query_collector(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_cfa0;
    component_deleting_with_free(e, this, flags, RECORD)
}

// Typed from 00d0a150
pub fn delete_aabb16_query_collector(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_cfac;
    component_deleting_with_free(e, this, flags, RECORD)
}

// Typed from 00d0a170
pub fn delete_kd_tree_raycaster(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_cf8c;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x18;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00d0b040
pub fn update_world_call_first(e: &mut Engine, world: Ptr) {
    const FIELD_1C0: u32 = 0x1c0;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x4c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x4c;
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x14;
    let world = world.addr();
    let helper = e.mem.u32(world + FIELD_1C0);
    if helper != 0 {
        let count = e.mem.u32(helper + FIELD_10);
        e.mem.set_u32(helper + FIELD_10, count.wrapping_add(1));
        return;
    }
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let made = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_b180,
        crate::havok::lifecycle::construct_8(e, crate::word_as(Ptr::<()>::new(block)))
    )
    .addr();
    e.mem.set_u32(world + FIELD_1C0, made);
    let part = if made != 0 {
        made.wrapping_add(STEP)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3a60,
        crate::havok::hkpworld_b::push_world_deletion_listener(
            e,
            crate::word_as(world),
            crate::word_as(part)
        )
    );
    if made != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_37e0,
            crate::havok::hkpworld_b::push_constraint_listener(
                e,
                crate::word_as(world),
                crate::word_as(made.wrapping_add(STEP_2))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_e250,
            crate::havok::methods::hkp_world_invoke_world_add_post_simulation_listener(
                e,
                crate::word_as(made.wrapping_add(STEP_3)),
                crate::word_as(world)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_37e0,
            crate::havok::hkpworld_b::push_constraint_listener(e, crate::word_as(world), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_e250,
            crate::havok::methods::hkp_world_invoke_world_add_post_simulation_listener(
                e,
                crate::word_as(ARGUMENT_2),
                crate::word_as(world)
            )
        );
    }
}

// Typed from 00d0b0d0
pub fn hk_array_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const ARGUMENT: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_cf7c;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    component_empty_array_2(e, base + FIELD_2C, ARGUMENT);
    component_empty_array_2(e, base + FIELD_20, ARGUMENT_2);
    component_empty_array_2(e, base + FIELD_14, ARGUMENT);
    e.mem.set_u32(base + FIELD_8, RECORD);
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00d0b1e0
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010c_b1c4;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x010c_b1e4;
    const RECORD_3: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_b0d0,
        crate::havok::components::hk_array_destruct(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_14))
        )
    );
    e.mem.set_u32(base + FIELD_C, RECORD);
    e.mem.set_u32(base + FIELD_8, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d0d0d0
pub fn hkp_continuous_simulation_destroy(e: &mut Engine, this: Ptr) {
    const TOI_RESOURCE_MANAGER: u32 = 0x48;
    const SIMULATION_VTABLE: u32 = 0x010c_d45c;
    const SLOT: u32 = 0;
    const SIM_ENTITIES_MAP: u32 = 0x3c;
    const EVENT_CAPACITY: u32 = 0x38;
    const EVENT_COUNT: u32 = 0x34;
    const EVENT_DATA: u32 = 0x30;
    const SLOT_2: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const TOI_EVENT_SIZE: u32 = 0x70;
    const RECORD: u32 = 0x8000_0000;
    let this_address = this.addr();
    let manager = Ptr::<()>::new(e.mem.u32(this.byte_add(TOI_RESOURCE_MANAGER).addr()));
    e.mem.set_u32(this.addr(), SIMULATION_VTABLE);
    if manager.addr() != 0 {
        e.vcall(manager.addr(), SLOT, &args![1u32]);
    }
    let map = this_address + SIM_ENTITIES_MAP;
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(this.byte_add(EVENT_CAPACITY).addr());
    e.mem.set_i32(this.byte_add(EVENT_COUNT).addr(), 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(this.byte_add(EVENT_DATA).addr());
        e.vcall(
            allocator,
            SLOT_2,
            &args![data, (capacity & MASK).wrapping_mul(TOI_EVENT_SIZE)],
        );
    }
    e.mem.set_u32(this.byte_add(EVENT_DATA).addr(), 0);
    e.mem.set_u32(this.byte_add(EVENT_CAPACITY).addr(), RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_86d0,
        crate::havok::fields::install_vtable_3(e, crate::word_as(this))
    );
}

// Typed from 00d10730
pub fn hkp_continuous_simulation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_d0d0,
        crate::havok::components::hkp_continuous_simulation_destroy(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this.addr(), size]);
    }
    this
}

// Typed from 00d10800
pub fn update_add_agent(e: &mut Engine, this: Ptr, pair: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    const FIELD_1A: u32 = 0x1a;
    const FIELD_78: u32 = 0x78;
    const STRIDE: i32 = 5;
    const STRIDE_2: u32 = 2;
    const STEP: u32 = 0x1bb0;
    const SHIFT: u32 = 6;
    const STEP_2: u32 = 0x1c30;
    const FIELD_14: u32 = 0x14;
    let owner = e.mem.u32(this.addr() + FIELD_4);
    let pair = pair.addr();
    let first_handle = e.mem.u32(pair);
    let first = first_handle.wrapping_add(u32::from_ne_bytes(
        i32::from(e.mem.i8(first_handle + FIELD_5)).to_ne_bytes(),
    ));
    let second_handle = e.mem.u32(pair + FIELD_4);
    let second = second_handle.wrapping_add(u32::from_ne_bytes(
        i32::from(e.mem.i8(second_handle + FIELD_5)).to_ne_bytes(),
    ));
    let second_type = i32::from(e.mem.i8(second + FIELD_1A));
    let input = e.mem.u32(owner + FIELD_78);
    let first_type = i32::from(e.mem.i8(first + FIELD_1A));
    let table = e.mem.u32(input);
    let selector = e.mem.u8((((u32::from_ne_bytes(second_type.to_ne_bytes()))
        .wrapping_add(table))
    .wrapping_add(
        (u32::from_ne_bytes(first_type.wrapping_mul(STRIDE).to_ne_bytes())).wrapping_mul(STRIDE_2),
    ))
    .wrapping_add(STEP));
    if selector != 0 {
        let offset = (u32::from_ne_bytes(
            i32::from(i8::from_ne_bytes(selector.to_ne_bytes())).to_ne_bytes(),
        )) << SHIFT;
        let value = e.mem.u32(offset.wrapping_add(table).wrapping_add(STEP_2));
        e.mem.set_u32(input + FIELD_14, value);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0f40,
            crate::havok::world_utilities::hkpworldagentutil_scene::hkp_world_agent_util_add_agent(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(input)
            )
        );
    }
}

// Typed from 00d1ba90
pub fn hkgp_mesh_prism_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010c_d658;
    component_scalar_deleting_with_operator_delete(e, this, flags, RECORD)
}

// Typed from 00d1bab0
pub fn hkgp_mesh_internals_triangle_overlap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010c_d664;
    component_scalar_deleting_with_operator_delete(e, this, flags, RECORD)
}

// Typed from 00d1f780
pub fn hkp_simple_shape_phantom_destructor(e: &mut Engine, this: Ptr) {
    const SIMPLE_SHAPE_PHANTOM_VTABLE: u32 = 0x010c_e15c;
    const FIELD_160: u32 = 0x160;
    let base = this.addr();
    e.mem.set_u32(base, SIMPLE_SHAPE_PHANTOM_VTABLE);
    component_free_pointer_array(e, base + FIELD_160);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8130,
        crate::havok::components::hkp_phantom_destruct(e, crate::word_as(this))
    );
}

// Typed from 00d1f960
pub fn hkp_simple_shape_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    const FIELD_164: u32 = 0x164;
    const FIELD_160: u32 = 0x160;
    let base = this.addr();
    if e.mem.u32(base + FIELD_164) == 0 {
        component_free_pointer_array(e, base + FIELD_160);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c9_e820,
        crate::dispatch::forward::hkp_shape_phantom_deallocate_internal_arrays(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00d26760
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const RECORD: u32 = 0x010c_e390;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_e370;
    const RECORD_3: u32 = 0x010c_6fb0;
    const RECORD_4: u32 = 0x0102_e388;
    let base = this.addr();
    let held = e.mem.u32(base + FIELD_18);
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.call(0x00c9_05b0, &args![held]);
    release_u16_array(e, base);
    e.mem.set_u32(base + FIELD_10, RECORD_3);
    e.mem.set_u32(base, RECORD_4);
}

// Typed from 00d267c0
pub fn destruct_4(e: &mut Engine, this: Ptr, mode: u32) {
    const LIMIT: u32 = 6;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 2;
    const FIELD_24: u32 = 0x24;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 2;
    const FIELD_4: u32 = 4;
    let me = this.addr();
    if mode == LIMIT {
        release_u16_array(e, me);
        return;
    }
    let shape = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_6450,
        crate::havok::height_field::height_field_of(e, crate::word_as(this))
    )
    .addr();
    let depth = e.mem.u32(shape + FIELD_14);
    let width = e.mem.u32(shape + FIELD_10);
    let count = (i32::from_ne_bytes(depth.wrapping_add(depth).wrapping_sub(STEP).to_ne_bytes()))
        .wrapping_mul(i32::from_ne_bytes(width.wrapping_sub(1).to_ne_bytes()));
    let array = me + FIELD_24;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = i32::from_ne_bytes((e.mem.u32(array + FIELD_8) & MASK).to_ne_bytes());
    if capacity < count {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(count),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = i32::from_ne_bytes((e.mem.u32(array + FIELD_8) & MASK).to_ne_bytes());
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(ARGUMENT)
            )
        );
    }
    e.mem.set_i32(array + FIELD_4, count);
}

// Typed from 00d2b2f0
pub fn get_entities(e: &mut Engine, this: Ptr, entities: Ptr) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const M_ENTITY: u32 = 0x18;
    const STRIDE: u32 = 4;
    let array = entities.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    let entity = Ptr::<()>::new(e.mem.u32(this.byte_add(M_ENTITY).addr()));
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), entity.addr());
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00d2b600
pub fn hk_default_error_section_begin(e: &mut Engine, this: Ptr, id: u32, _unused_1: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let array = this.addr() + FIELD_14;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), id);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00d2df50
pub fn hkp_bv_tree_stream_agent_update_argument(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x40;
    let agent = component_allocate_agent(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_def0,
        crate::havok::collision_agents::hkpbvtreestreamagent_construct(
            e,
            crate::word_as(agent),
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(contact_mgr)
        )
    )
    .addr()
}

// Typed from 00d2e680
pub fn hkpbvtreestreamagent_install_table_and_call(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x40;
    const SYMMETRIC_VTABLE: u32 = 0x010c_e874;
    let agent = component_allocate_agent(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_def0,
        crate::havok::collision_agents::hkpbvtreestreamagent_construct(
            e,
            crate::word_as(agent),
            crate::word_as(body_b),
            crate::word_as(body_a),
            crate::word_as(input),
            crate::word_as(contact_mgr)
        )
    );
    e.mem.set_u32(agent, SYMMETRIC_VTABLE);
    agent
}

// Typed from 00d2eae0
pub fn hkp_bv_tree_stream_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const VTABLE: u32 = 0x010c_e838;
    const FIELD_38: u32 = 0x38;
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    let allocator_object = component_allocator(e);
    let capacity = e.mem.u32(at + FIELD_38);
    e.mem.set_u32(at + FIELD_34, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(at + FIELD_30);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator_object, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(at + FIELD_30, 0);
    e.mem.set_u32(at + FIELD_38, EMPTY_CAPACITY);
    e.mem.set_u32(at, BASE_VTABLE);
    if (flags & 1) != 0 {
        let allocator_object = component_allocator(e);
        let size = u32::from(e.mem.u16(at + FIELD_4));
        e.vcall(allocator_object, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00d32110
pub fn hkpheightfieldagent_update_argument(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    contact_manager: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x18;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_2060, crate::havok::gsk_contacts::hkpheightfieldagent_conversion::constructor_sizes_the_id_array_for_the_spheres(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(body_a),crate::word_as(body_b.addr()),crate::word_as(input),crate::word_as(contact_manager)); registers Ptr::<()>::new(agent),
            body_a,
            body_b.addr(),
            input,
            contact_manager)
    .ptr::<()>()
    .addr()
}

// Typed from 00d32190
pub fn hkpheightfieldagent_install_table_and_call(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    contact_manager: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x18;
    const RECORD: u32 = 0x010c_eaf4;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_2060, crate::havok::gsk_contacts::hkpheightfieldagent_conversion::constructor_sizes_the_id_array_for_the_spheres(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(body_b),crate::word_as(body_a.addr()),crate::word_as(input),crate::word_as(contact_manager)));
    e.mem.set_u32(agent, RECORD);
    agent
}

// Typed from 00d36b70
pub fn hkplistagent_update_argument(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x1c;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_6b20,
        crate::havok::lifecycle::hkplistagent_construct(
            e,
            crate::word_as(Ptr::<()>::new(agent)),
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(contact_mgr)
        )
    )
    .addr()
}

// Typed from 00d36be0
pub fn hkplistagent_install_table_and_call(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x1c;
    const RECORD: u32 = 0x010c_ed70;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_6b20,
        crate::havok::lifecycle::hkplistagent_construct(
            e,
            crate::word_as(Ptr::<()>::new(agent)),
            crate::word_as(body_b),
            crate::word_as(body_a),
            crate::word_as(input),
            crate::word_as(contact_mgr)
        )
    );
    e.mem.set_u32(agent, RECORD);
    agent
}

// Typed from 00d37740
pub fn hkpmultirayconvexagent_update_argument(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    owner: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x20;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_76b0, crate::havok::multi_shape::hkpmultirayconvexagent_geometry::the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(body_a),crate::word_as(body_b.addr()),crate::word_as(input),crate::word_as(owner)); registers Ptr::<()>::new(agent), body_a, body_b.addr(), input, owner)
    .ptr::<()>()
    .addr()
}

// Typed from 00d37780
pub fn hkpmultirayconvexagent_install_table_and_call(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    owner: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x20;
    const RECORD: u32 = 0x010c_ee10;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_76b0, crate::havok::multi_shape::hkpmultirayconvexagent_geometry::the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(body_b),crate::word_as(body_a.addr()),crate::word_as(input),crate::word_as(owner)));
    e.mem.set_u32(agent, RECORD);
    agent
}

// Typed from 00d37d30
pub fn hkp_multi_ray_convex_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 2;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let t = this.addr();
    let heap = component_allocator(e);
    let capacity_word = e.mem.u32(t + FIELD_14);
    e.mem.set_u32(t + FIELD_10, 0);
    if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(t + FIELD_C);
        e.vcall(
            heap,
            SLOT,
            &args![data, (capacity_word & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(t + FIELD_C, 0);
    e.mem.set_u32(t + FIELD_14, RECORD);
    e.mem.set_u32(t, BASE_VTABLE);
    if (flags & 1) != 0 {
        let heap = component_allocator(e);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(heap, SLOT_2, &args![t, size]);
    }
    this
}

// Typed from 00d44280
pub fn update_argument(e: &mut Engine, first: u32, second: u32, third: u32, fourth: u32) -> u32 {
    const ARGUMENT: u32 = 0x38;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(first),crate::word_as(second),crate::word_as(third),crate::word_as(fourth)); registers Ptr::<()>::new(agent), first, second, third, fourth)
    .ptr::<()>()
    .addr()
}

// Typed from 00d442c0
pub fn install_table_and_call(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x38;
    const RECORD: u32 = 0x010c_e8b0;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(second),crate::word_as(first),crate::word_as(third),crate::word_as(fourth)));
    e.mem.set_u32(agent, RECORD);
    agent
}

// Typed from 00d44cc0
pub fn hkpmultisphereagent_update_argument(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x38;
    let block = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_4b00, crate::havok::multi_shape::hkpmultisphereagent_geometry::hkp_multi_sphere_agent_construct(e,crate::word_as(block),crate::word_as(first),crate::word_as(second),crate::word_as(third),crate::word_as(fourth)); registers block, first, second, third, fourth)
        .u32()
}

// Typed from 00d44d00
pub fn hkpmultisphereagent_install_table_and_call(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x38;
    const RECORD: u32 = 0x010c_f390;
    let block = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_4b00,
        crate::havok::multi_shape::hkpmultisphereagent_geometry::hkp_multi_sphere_agent_construct(
            e,
            crate::word_as(block),
            crate::word_as(second),
            crate::word_as(first),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
    e.mem.set_u32(block, RECORD);
    block
}

// Typed from 00d45480
pub fn hkpbvagent_update_argument(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x14;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY,0x00d4_53d0,crate::havok::collision_builders::hkpbvagent_agent::constructor_makes_the_first_agent_for_the_bounding_volume(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(contact_mgr)))
    .addr()
}

// Typed from 00d45f30
pub fn hkpbvagent_install_table_and_call(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const RECORD: u32 = 0x010c_f428;
    let agent = component_allocate_agent_block(e, ARGUMENT);
    engine_core::typed_call!(crate::havok::FAMILY,0x00d4_53d0,crate::havok::collision_builders::hkpbvagent_agent::constructor_makes_the_first_agent_for_the_bounding_volume(e,crate::word_as(Ptr::<()>::new(agent)),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(contact_mgr)));
    e.mem.set_u32(agent, RECORD);
    agent
}

// Typed from 00d46be0
pub fn destroy_memory_track(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_69e0,
        crate::havok::animation_and_ragdoll::hkarraystreamwriter_dispatch::memory_track_clear(
            e,
            crate::word_as(this)
        )
    );
    component_release_block_array(e, t);
    e.mem.set_u32(t + FIELD_10, NOT_OWNED);
    e.mem.set_u32(t + FIELD_8, 0);
}

// Typed from 00d46c30
pub fn destroy_array_stream_writer(e: &mut Engine, this: Ptr) {
    const WRITER_VTABLE: u32 = 0x010c_f734;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x14;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let w = this.addr();
    e.mem.set_u32(w, WRITER_VTABLE);
    if e.mem.u32(w + FIELD_10) == 1 {
        let track = e.mem.u32(w + FIELD_8);
        if track != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6be0,
                crate::havok::components::destroy_memory_track(
                    e,
                    crate::word_as(Ptr::<()>::new(track))
                )
            );
            let allocator = component_allocator(e);
            e.vcall(allocator, SLOT, &args![track, ARGUMENT]);
        }
    }
    e.mem.set_u32(w, BASE_VTABLE);
}

// Typed from 00d47b30
pub fn delete_dynamic_class_name_registry(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(t + FIELD_C))
    );
    e.mem.set_u32(t, BASE_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d47b70
pub fn delete_type_info_registry(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(t + FIELD_8))
    );
    e.mem.set_u32(t, BASE_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d47c60
pub fn hk_vtable_class_registry_register_vtable(
    e: &mut Engine,
    this: Ptr,
    vtable: u32,
    class: u32,
) {
    const FIELD_8: u32 = 8;
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(allocator),
            crate::word_as(vtable),
            crate::word_as(class)
        )
    );
}

// Typed from 00d47c90
pub fn hk_command_router_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_8: u32 = 8;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let map = this.addr() + FIELD_8;
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d47d70
pub fn hk_default_builtin_type_registry_reinitialize(e: &mut Engine, this: Ptr) {
    const MASK: u32 = 0xffff_ff00;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x20;
    const FIELD_6: u32 = 6;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x20;
    const VTABLE_CLASS_NAMES_FIRST: u32 = 0x010c_f7d4;
    const FIELD_8: u32 = 8;
    const VTABLE_CLASS_NAMES_AUX: u32 = 0x010c_f830;
    const FIELD_C: u32 = 0xc;
    const VTABLE_CLASS_NAMES: u32 = 0x010c_f804;
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    const ARGUMENT_2: u32 = 0x1c;
    const VALUE_2: u16 = 0x1c;
    const VTABLE_TYPE_INFOS: u32 = 0x010c_f7b0;
    const FIELD_18: u32 = 0x18;
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    const ARGUMENT_3: u32 = 0x14;
    const VALUE_3: u16 = 0x14;
    const VTABLE_VTABLE_CLASSES: u32 = 0x010c_f844;
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    let ignored = this.addr() & MASK;
    let allocator = component_allocator(e);
    let names = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(names + FIELD_6, 1);
    e.mem.set_u16(names + FIELD_4, VALUE);
    e.mem.set_u32(names, VTABLE_CLASS_NAMES_FIRST);
    e.mem.set_u32(names + FIELD_8, VTABLE_CLASS_NAMES_AUX);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(names + FIELD_C),
            crate::word_as(ignored)
        )
    );
    e.mem.set_u32(names, VTABLE_CLASS_NAMES);
    component_replace_registry(e, CLASS_NAME_REGISTRY, names);
    let allocator = component_allocator(e);
    let type_infos = e.vcall(allocator, SLOT, &args![ARGUMENT_2]).u32();
    e.mem.set_u16(type_infos + FIELD_6, 1);
    e.mem.set_u16(type_infos + FIELD_4, VALUE_2);
    e.mem.set_u32(type_infos, VTABLE_TYPE_INFOS);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(type_infos + FIELD_8),
            crate::word_as(ignored)
        )
    );
    e.mem.set_u32(type_infos + FIELD_18, 1);
    component_replace_registry(e, TYPE_INFO_REGISTRY, type_infos);
    let allocator = component_allocator(e);
    let vtable_classes = e.vcall(allocator, SLOT, &args![ARGUMENT_3]).u32();
    e.mem.set_u16(vtable_classes + FIELD_4, VALUE_3);
    e.mem.set_u16(vtable_classes + FIELD_6, 1);
    e.mem.set_u32(vtable_classes, VTABLE_VTABLE_CLASSES);
    let map = vtable_classes + FIELD_8;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + FIELD_4, 0);
    e.mem.set_u32(map + FIELD_8, u32::MAX);
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    component_replace_registry(e, VTABLE_CLASS_REGISTRY, vtable_classes);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7860,
        crate::havok::inertia_vectors::hk_default_builtin_type_registry_init(e)
    );
}

// Typed from 00d51e50
pub fn update_argument_2(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xa;
    const STEP: u32 = 0x16;
    component_push_command(e, this, ARGUMENT);
    e.mem.set_u8(this.addr().wrapping_add(STEP), 1);
}

// Typed from 00d51ea0
pub fn update_argument_3(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xb;
    const STEP: u32 = 0x17;
    component_push_command(e, this, ARGUMENT);
    e.mem.set_u8(this.addr().wrapping_add(STEP), 1);
}

// Typed from 00d52ba0
pub fn update_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 8;
    const ARGUMENT: u32 = 0x17;
    let value = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem
        .set_u32(this.addr().wrapping_add(STEP), value.wrapping_sub(1));
    component_push_command(e, this, ARGUMENT);
}

// Typed from 00d52be0
pub fn update_argument_4(e: &mut Engine, this: Ptr, word: u32, command: u32) {
    const ARGUMENT: u32 = 0x18;
    const STEP: u32 = 4;
    const SCHEME_WORDS: u32 = 0x28;
    const ARGUMENT_2: u32 = 0x10;
    component_push_command(e, this, ARGUMENT);
    let scheme = e.mem.u32(this.addr().wrapping_add(STEP));
    {
        let array = scheme.wrapping_add(SCHEME_WORDS);
        component_push_word_with(e, array, word, ARGUMENT_2)
    };
    component_push_command(e, this, command);
}

// Typed from 00d52ca0
pub fn update_in_order_2(e: &mut Engine, this: Ptr) {
    component_push_command(e, this, 0);
}

// Typed from 00d59870
pub fn hkpconvexverticesshape_destruct(e: &mut Engine, this: Ptr) {
    const SHAPE_VTABLE: u32 = 0x010d_0fc4;
    const FIELD_60: u32 = 0x60;
    const PLANE_EQUATIONS: u32 = 0x54;
    const ARGUMENT: u32 = 0x10;
    const ROTATED_VERTICES: u32 = 0x40;
    const FOUR_VECTORS: u32 = 0x30;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let me = this.addr();
    e.mem.set_u32(me, SHAPE_VTABLE);
    let held = e.mem.u32(me + FIELD_60);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    component_release_array(e, me + PLANE_EQUATIONS, ARGUMENT);
    component_release_array(e, me + ROTATED_VERTICES, FOUR_VECTORS);
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00d5e180
pub fn set_slot(e: &mut Engine, this: Ptr, out: Ptr) {
    const SLOT: u32 = 0x34;
    let first = component_child(e, this, 0);
    e.vcall(first, SLOT, &args![out]);
}

// Typed from 00d5e2f0
pub fn get_offset(e: &mut Engine, this: Ptr, index: u32, _unused_2: u32) -> u32 {
    const FIELD_30: u32 = 0x30;
    const STRIDE: u32 = 4;
    let data = e.mem.u32(this.addr() + FIELD_30);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 00d5f2d0
pub fn hk_leak_detect_allocator_buf_realloc(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    old_bytes: i32,
    size_cell: Ptr,
) -> u32 {
    let wanted = e.mem.u32(size_cell.addr());
    let new_block = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_f0a0,
        crate::havok::collision_agents::hk_leak_detect_allocator_checked_alloc(
            e,
            crate::word_as(this),
            crate::word_as(1u32),
            crate::word_as(wanted)
        )
    );
    let mut copied = e.mem.i32(size_cell.addr());
    if old_bytes < copied {
        copied = old_bytes;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d2_caa0,
        crate::dispatch::forward::hk_mem_util_mem_cpy(
            e,
            crate::word_as(new_block),
            crate::word_as(block),
            crate::word_as(copied)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_f150, crate::havok::kdtree_and_streams::hkleakdetectallocator_allocation_checks::hk_leak_detect_allocator_checked_free(e,crate::word_as(this),crate::word_as(1u32),crate::word_as(block),crate::word_as(u32::from_ne_bytes(old_bytes.to_ne_bytes()))));
    new_block
}

// Typed from 00d5fc40
pub fn hk_free_list_allocator_can_alloc_total(e: &mut Engine, this: Ptr, size: u32) -> bool {
    const FIELD_E8: u32 = 0xe8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_A94: u32 = 0xa94;
    let base = this.addr();
    let in_use = e
        .mem
        .u32(base + FIELD_E8)
        .wrapping_sub(e.mem.u32(base + FIELD_1C));
    let mut peak = e.mem.u32(base + FIELD_20);
    if in_use > peak {
        peak = in_use;
    }
    e.mem.set_u32(base + FIELD_20, peak);
    in_use < e.mem.u32(base + FIELD_A94).wrapping_sub(size)
}

// Typed from 00d60bb0
pub fn hk_process_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const PROCESS_VTABLE: u32 = 0x010d_1508;
    component_deleting_with_free(e, this, flags, PROCESS_VTABLE)
}

// Typed from 00d60bd0
pub fn hk_process_handler_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const PROCESS_HANDLER_VTABLE: u32 = 0x010d_1528;
    component_deleting_with_free(e, this, flags, PROCESS_HANDLER_VTABLE)
}

// Typed from 00d61df0
pub fn hkstringbuf_query_str_len(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    const M_SIZE: u32 = 4;
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).i32();
    let size = e.mem.i32(this.byte_add(M_SIZE).addr());
    let allocator = component_temp_allocator(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d6_2630,
        crate::dispatch::forward::hkstringbuf_forward_array_splice(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(size.wrapping_sub(1)),
            crate::word_as(text),
            crate::word_as(length)
        )
    );
    this
}

// Typed from 00d61f30
#[allow(clippy::too_many_arguments)]
pub fn hk_string_buf_invoke_string_clear(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1cc0, crate::havok::streams_and_strings::hkstringbuf_object::reserves_one_byte_only_for_a_zero_capacity(e,crate::word_as(this)));
    e.call(
        0x00d6_1e30,
        &args![this, first, second, third, fourth, fifth, sixth],
    );
}

// Typed from 00d62650
pub fn invoke_add_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = component_adjusted_listener(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d62680
pub fn invoke_remove_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = component_adjusted_listener(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d62f20
pub fn update_argument_5(e: &mut Engine, contexts: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    const STEP: u32 = 8;
    let block = component_allocate_agent_block(e, ARGUMENT);
    let viewer = e
        .call(0x00d6_2ef0, &args![Ptr::<()>::new(block), contexts, 0u8])
        .ptr::<()>();
    if viewer.is_null() {
        return 0;
    }
    viewer.addr().wrapping_add(STEP)
}

// Typed from 00d62f60
pub fn update_argument_6(e: &mut Engine, contexts: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    const STEP: u32 = 8;
    let block = component_allocate_agent_block(e, ARGUMENT);
    let viewer = e
        .call(0x00d6_2ef0, &args![Ptr::<()>::new(block), contexts, 1u8])
        .ptr::<()>();
    if viewer.is_null() {
        return 0;
    }
    viewer.addr().wrapping_add(STEP)
}

// Typed from 00d649f0
pub fn invoke_world_add_post_simulation_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = component_adjusted_listener(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d64a20
pub fn invoke_world_remove_post_simulation_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = component_adjusted_listener(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d67b90
pub fn invoke_in_order(e: &mut Engine, this: Ptr, entity: u32) {
    component_entity_removed(e, this, entity);
}

// Typed from 00d67bc0
pub fn invoke_in_order_2(e: &mut Engine, this: Ptr, entity: u32) {
    component_entity_removed(e, this, entity);
}

// Typed from 00d6a220
pub fn hkp_midphase_viewer_invoke_add_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = component_adjusted_listener(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d6a250
pub fn invoke_remove_listener_2(e: &mut Engine, this: Ptr, world: Ptr) {
    let listener = component_adjusted_listener(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d74d40
pub fn hkgp_convex_hull_build_config_build_config(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const BUILD_CONFIG_DEFAULT_FLOAT: u32 = 0x0106_ea1c;
    const FIELD_8: u32 = 8;
    const FIELD_9: u32 = 9;
    const FIELD_A: u32 = 0xa;
    const FIELD_B: u32 = 0xb;
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    let at = this.addr();
    component_copy_through_x87(e, at + FIELD_4, BUILD_CONFIG_DEFAULT_FLOAT);
    e.mem.set_u8(at, 0);
    e.mem.set_u8(at + FIELD_8, 0);
    e.mem.set_u8(at + FIELD_9, 1);
    e.mem.set_u8(at + FIELD_A, 0);
    e.mem.set_u8(at + FIELD_B, 1);
    e.mem.set_u8(at + FIELD_C, 0);
    e.mem.set_u8(at + FIELD_D, 0);
    this
}

// Typed from 00d74d90
pub fn hkgpconvexhull_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const SECOND_CONFIG_DEFAULT_FLOAT: u32 = 0x0104_da4c;
    let at = this.addr();
    component_copy_through_x87(e, at + FIELD_4, SECOND_CONFIG_DEFAULT_FLOAT);
    e.mem.set_u32(at, 1);
    this
}

// Typed from 00d752c0
pub fn hkgpconvexhull_get_step(e: &mut Engine, node: Ptr, index: u32) -> u32 {
    const STEP: u32 = 8;
    const STRIDE: u32 = 4;
    e.mem.u32(
        node.addr()
            .wrapping_add(STEP)
            .wrapping_add(index.wrapping_mul(STRIDE)),
    )
}

// Typed from 00d87430
pub fn hk_cached_hash_map_get_key(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const M_HASH_MOD: u32 = 8;
    let word = e
        .mem
        .i32(this.byte_add(M_HASH_MOD).addr())
        .wrapping_add(index)
        .wrapping_add(1);
    e.mem.u32(component_word_address(
        e,
        this,
        u32::from_ne_bytes(word.to_ne_bytes()),
    ))
}

// Typed from 00d87440
pub fn hk_cached_hash_map_get_value(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const M_HASH_MOD: u32 = 8;
    const STRIDE: i32 = 2;
    const STEP: i32 = 2;
    let hash_mod = e.mem.i32(this.byte_add(M_HASH_MOD).addr());
    let word = index
        .wrapping_add(hash_mod.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem.u32(component_word_address(
        e,
        this,
        u32::from_ne_bytes(word.to_ne_bytes()),
    ))
}

// Typed from 00d87790
pub fn hk_cached_hash_map_hk_cached_hash_map(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xc0;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x40;
    const M_NUM_ELEMS: u32 = 4;
    const M_HASH_MOD: u32 = 8;
    const VALUE: i32 = 0xf;
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u32(this.addr(), block);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1280,
        crate::dispatch::forward::hk_string_mem_set(
            e,
            crate::word_as(block),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_i32(this.byte_add(M_NUM_ELEMS).addr(), 0);
    e.mem.set_i32(this.byte_add(M_HASH_MOD).addr(), VALUE);
    this
}

// Typed from 00d877d0
pub fn hk_cached_hash_map_dtor(e: &mut Engine, this: Ptr) {
    const M_HASH_MOD: u32 = 8;
    const SLOT: u32 = 8;
    const SLOT_BYTES: u32 = 0xc;
    let allocator = component_allocator(e);
    let slots = e.mem.i32(this.byte_add(M_HASH_MOD).addr()).wrapping_add(1);
    let elem = e.mem.u32(this.addr());
    e.vcall(
        allocator,
        SLOT,
        &args![
            elem,
            slots.wrapping_mul(i32::from_ne_bytes(SLOT_BYTES.to_ne_bytes()))
        ],
    );
}

// Typed from 00d92200
#[allow(clippy::too_many_arguments)]
pub fn get_slot(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    first: u32,
    second: u32,
    third: u32,
    _unused_5: u32,
    fourth: u32,
) -> u32 {
    const SLOT: u32 = 0x20;
    let object = e.mem.u32(holder.addr());
    e.vcall(object, SLOT, &args![first, second, third, fourth])
        .u32()
}

// Typed from 00d92740
pub fn hkp_simple_contact_constraint_atom_util_optimize_capacity(
    e: &mut Engine,
    atom: Ptr,
    extra: i32,
    replaced: Ptr,
) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_4: u32 = 4;
    const STRIDE: i32 = 2;
    const FIELD_C: u32 = 0xc;
    const FIELD_9: u32 = 9;
    const FIELD_8: u32 = 8;
    const FIELD_2: u32 = 2;
    const SLOT: u32 = 8;
    let old = atom.addr();
    let reserved = u32::from(e.mem.u16(old + FIELD_6));
    let count = i32::from(e.mem.u16(old + FIELD_4));
    if count.wrapping_add(extra).wrapping_mul(STRIDE) > i32::from_ne_bytes(reserved.to_ne_bytes()) {
        return atom;
    }
    let maximum = u32::from(e.mem.u16(old + FIELD_C));
    let user_datas_b = u32::from(e.mem.u8(old + FIELD_9));
    let user_datas_a = u32::from(e.mem.u8(old + FIELD_8));
    let shrunk = e
        .call(
            0x00d9_2510,
            &args![reserved >> 1, user_datas_a, user_datas_b, maximum],
        )
        .ptr::<()>();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_25b0, crate::havok::collision_utilities::hkpconstraintatomutil_dispatch::hkp_simple_contact_constraint_atom_util_copy_contents(e,crate::word_as(shrunk),crate::word_as(atom)));
    let size = i32::from(e.mem.u16(old + FIELD_2));
    let rounded = engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_2440, crate::havok::collision_utilities::hkpconstraintatomutil_dispatch::atom_size_round_up(e,crate::word_as(size)); registers size).i32();
    let allocator = component_allocator(e);
    e.vcall(allocator, SLOT, &args![old, rounded]);
    e.mem.set_u8(replaced.addr(), 1);
    shrunk
}

// Typed from 00d9bef0
pub fn hkaabbtree_update_array_reserve_more(e: &mut Engine, this: Ptr, value: u16) {
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 2;
    const STRIDE: u32 = 2;
    let list = this.addr() + FIELD_C;
    let alloc = component_allocator(e);
    if e.mem.u32(list + FIELD_4) == (e.mem.u32(list + FIELD_8) & CAPACITY_MASK) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(alloc),
                crate::word_as(list),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + FIELD_4);
    e.mem
        .set_u16(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(list + FIELD_4, size.wrapping_add(1));
}

// Typed from 00d9c010
pub fn hk_aabb_tree_aabb_uint_node_manager_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 0x30;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_C, ARGUMENT);
    component_release_array_2(e, me, ARGUMENT_2);
}

// Typed from 00d9c090
pub fn hkaabbtree_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 0x14;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_C, ARGUMENT);
    component_release_array_2(e, me, ARGUMENT_2);
}

// Typed from 00d9c2e0
pub fn hk_aabb_tree_aabb_uint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const WIDE_TREE_VTABLE: u32 = 0x010d_40a4;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x80;
    let me = this.addr();
    e.mem.set_u32(me, WIDE_TREE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_be30,
        crate::havok::operations::hk_aabb_tree_aabb_uint_clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_c010,
        crate::havok::components::hk_aabb_tree_aabb_uint_node_manager_destruct(
            e,
            crate::word_as(Ptr::<()>::new(me + FIELD_1C))
        )
    );
    if (flags & 1) != 0 {
        let alloc = component_allocator(e);
        e.vcall(alloc, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00d9c320
pub fn hk_aabb_tree_aabb16_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const NARROW_TREE_VTABLE: u32 = 0x010d_40ac;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x80;
    let me = this.addr();
    e.mem.set_u32(me, NARROW_TREE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_bed0,
        crate::havok::operations::hkaabbtree_clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_c090,
        crate::havok::components::hkaabbtree_destruct(
            e,
            crate::word_as(Ptr::<()>::new(me + FIELD_1C))
        )
    );
    if (flags & 1) != 0 {
        let alloc = component_allocator(e);
        e.vcall(alloc, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00d9d800
pub fn hk_kd_tree_building_utils_allocate_buffers(e: &mut Engine, buffers: Ptr, count: i32) {
    const SHIFT: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let bytes = (u32::from_ne_bytes(count.to_ne_bytes())) << SHIFT;
    let allocator = component_heap_allocator(e);
    let first = e.vcall(allocator, SLOT, &args![bytes]).u32();
    e.mem.set_u32(buffers.addr(), first);
    let allocator = component_heap_allocator(e);
    let second = e.vcall(allocator, SLOT, &args![bytes]).u32();
    e.mem.set_u32(buffers.addr() + FIELD_4, second);
}

// Typed from 00d9d840
pub fn hk_kd_tree_building_utils_deallocate_buffers(e: &mut Engine, buffers: Ptr, count: i32) {
    const FIELD_4: u32 = 4;
    const SHIFT: u32 = 4;
    const SLOT: u32 = 8;
    if count > 0 {
        let second = e.mem.u32(buffers.addr() + FIELD_4);
        let bytes = (u32::from_ne_bytes(count.to_ne_bytes())) << SHIFT;
        let allocator = component_heap_allocator(e);
        e.vcall(allocator, SLOT, &args![second, bytes]);
        let first = e.mem.u32(buffers.addr());
        let allocator = component_heap_allocator(e);
        e.vcall(allocator, SLOT, &args![first, bytes]);
    }
}

// Typed from 00d9e010
pub fn hkp_collidable_mediator_get_primitive_id(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 4;
    let list = e.mem.u32(this.addr() + FIELD_8);
    let data = e.mem.u32(list);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 00db7960
pub fn hk_array_install_table_and_call(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const STEP: u32 = 6;
    const RECORD: u32 = 0x010c_f844;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 4;
    const STEP_4: u32 = 0x10;
    let object = component_allocate_agent_block(e, ARGUMENT);
    e.mem.set_u16(object.wrapping_add(STEP), 1);
    e.mem.set_u32(object, RECORD);
    let array = object.wrapping_add(STEP_2);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(STEP_3), 0);
    e.mem.set_u32(array.wrapping_add(STEP_2), u32::MAX);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP_4));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(array),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    object
}

// Typed from 00db79c0
pub fn install_table_and_call_2(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x20;
    const STEP: u32 = 6;
    const RECORD: u32 = 0x010c_f7d4;
    const STEP_2: u32 = 8;
    const RECORD_2: u32 = 0x010c_f830;
    const STEP_3: u32 = 0xc;
    const RECORD_3: u32 = 0x010c_f804;
    let object = component_allocate_agent_block(e, ARGUMENT);
    e.mem.set_u16(object.wrapping_add(STEP), 1);
    e.mem.set_u32(object, RECORD);
    e.mem.set_u32(object.wrapping_add(STEP_2), RECORD_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(object.wrapping_add(STEP_3)),
            0u32
        )
    );
    e.mem.set_u32(object, RECORD_3);
    object
}

// Typed from 00db7a20
pub fn construct_2(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x1c;
    const STEP: u32 = 6;
    const RECORD: u32 = 0x010c_f7b0;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0x18;
    let object = component_allocate_agent_block(e, ARGUMENT);
    e.mem.set_u16(object.wrapping_add(STEP), 1);
    e.mem.set_u32(object, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(object.wrapping_add(STEP_2)),
            0u32
        )
    );
    e.mem.set_u32(object.wrapping_add(STEP_3), 1);
    object
}

// Typed from 00db7cf0
pub fn get_offset_2(e: &mut Engine, this: u32, index: u32, _unused_1: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 4;
    let array = e.mem.u32(this + FIELD_10);
    e.mem.u32(array.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 00db7d00
pub fn hkversionpatchmanager_query_string_map_get_with_default(
    e: &mut Engine,
    this: Ptr,
    text: u32,
) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    if text == 0 {
        return 0;
    }
    let map = this.addr() + FIELD_1C;
    let mut interned = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            crate::word_as(map),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
    if interned == 0 {
        interned = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1410,
            crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(text))
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(map),crate::word_as(interned),crate::word_as(interned)));
    }
    interned
}

// Typed from 00db85e0
pub fn hk_version_patch_manager_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010d_6138;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_2: u32 = 4;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    let cache = e.mem.u32(base + FIELD_8);
    e.mem.set_u32(base, RECORD);
    if cache != 0 {
        typed_call!(
            super::FAMILY,
            0x00db_7f50,
            super::object_patches::hk_version_patch_manager_uid_from_class_version_destructor(
                e,
                Ptr::new(cache)
            )
        );
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT, &args![cache, ARGUMENT]);
    }
    component_release_u64_map(e, base + FIELD_18);
    component_clear_array(e, base + FIELD_C, ARGUMENT_2);
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00dba3d0
pub fn hk_serialize_multi_map_u64_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 8;
    component_release_u64_map(e, this.addr() + FIELD_C);
    component_clear_array(e, this.addr(), ARGUMENT);
}

// Typed from 00dba430
pub fn hk_serialize_multi_map_char_ptr_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 8;
    let map = this.addr() + FIELD_C;
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    component_clear_array(e, this.addr(), ARGUMENT);
}

// Typed from 00dba490
pub fn hkversionpatchmanager_release(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 0x10;
    component_clear_array(e, this.addr() + FIELD_C, ARGUMENT);
}

// Typed from 00dba5d0
pub fn hk_serialize_deprecated_load_old_packfile(
    e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    result: u32,
) -> u32 {
    component_load_unsupported(e, result)
}

// Typed from 00dba5f0
pub fn hk_serialize_deprecated_load_old_packfile_on_heap(
    e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    result: u32,
) -> u32 {
    component_load_unsupported(e, result)
}

// Typed from 00dbb490
pub fn hk_data_world_native_set_class_registry(e: &mut Engine, this: Ptr, registry: u32) {
    const CLASS_REGISTRY: u32 = 8;
    component_add_reference_if_set(e, registry);
    let held = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS_REGISTRY).addr()))).addr();
    component_remove_reference_if_set(e, held);
    e.mem.set_u32(
        this.byte_add(CLASS_REGISTRY).addr(),
        (Ptr::<()>::new(registry)).addr(),
    );
}

// Typed from 00dbb520
pub fn hk_data_world_native_find_class(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const CLASS_REGISTRY: u32 = 8;
    const SLOT: u32 = 0x10;
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u16 = 0x14;
    const CLASS_VTABLE: u32 = 0x010d_62fc;
    const CLASS: u32 = 0xc;
    const WORLD: u32 = 0x10;
    let me = this.addr();
    let mut class = 0u32;
    if name != 0 {
        let map = me + FIELD_10;
        let found = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                crate::word_as(map),
                crate::word_as(name),
                crate::word_as(0u32)
            )
        );
        if found != 0 {
            return Ptr::<()>::new(found);
        }
        let registry = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS_REGISTRY).addr()))).addr();
        class = e.vcall(registry, SLOT, &args![name]).u32();
    }
    let object = component_allocate(e, ARGUMENT);
    component_init_ref_counted(e, object, ARGUMENT_2, CLASS_VTABLE);
    let created = Ptr::<()>::new(object);
    e.mem.set_u32(
        created.byte_add(CLASS).addr(),
        (Ptr::<()>::new(class)).addr(),
    );
    e.mem.set_u32(created.byte_add(WORLD).addr(), this.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(me + FIELD_10),
            crate::word_as(name),
            crate::word_as(object)
        )
    );
    created
}

// Typed from 00dbb5a0
pub fn hk_data_world_native_find_object(e: &mut Engine, this: Ptr, out: Ptr, handle: u32) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u16 = 0x18;
    const OBJECT_VTABLE: u32 = 0x010d_6334;
    const FIELD_4: u32 = 4;
    const INSTANCE_REGISTRY: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let object = component_allocate(e, ARGUMENT);
    component_init_ref_counted(e, object, ARGUMENT_2, OBJECT_VTABLE);
    let mut class = e.mem.u32(handle + FIELD_4);
    if class == 0 {
        let registry = (Ptr::<()>::new(e.mem.u32(this.byte_add(INSTANCE_REGISTRY).addr()))).addr();
        let instance = e.mem.u32(handle);
        class = e.vcall(registry, SLOT, &args![instance]).u32();
    }
    let instance = e.mem.u32(handle);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_73b0,
        crate::havok::lifecycle::hkclassmemberaccessor_initialize_field_4(
            e,
            crate::word_as(object + FIELD_C),
            crate::word_as(instance),
            crate::word_as(class)
        )
    );
    e.mem.set_u32(object + FIELD_14, this.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a760,
        crate::havok::hkdataobject_a::hk_data_object_constructor(
            e,
            crate::word_as(out),
            crate::word_as(object)
        )
    );
    out
}

// Typed from 00dbb620
pub fn hk_data_world_native_get_contents(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u16 = 0x18;
    const OBJECT_VTABLE: u32 = 0x010d_6334;
    const FIELD_C: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    let me = this.addr();
    let object = component_allocate(e, ARGUMENT);
    component_init_ref_counted(e, object, ARGUMENT_2, OBJECT_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_73d0,
        crate::havok::lifecycle::hk_class_accessor_construct(
            e,
            crate::word_as(object + FIELD_C),
            crate::word_as(me + FIELD_20)
        )
    );
    e.mem.set_u32(object + FIELD_14, me);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a760,
        crate::havok::hkdataobject_a::hk_data_object_constructor(
            e,
            crate::word_as(out),
            crate::word_as(object)
        )
    );
    out
}

// Typed from 00dbbc50
pub fn hk_data_array_native_as_vec(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    component_element_address(e, this, index)
}

// Typed from 00dbbd90
pub fn hk_data_array_native_as_array(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const TUPLE_SIZE: u32 = 0x28;
    const WORLD: u32 = 0xc;
    const MEMBER_TYPE: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x2c;
    const CLASS: u32 = 0x20;
    let element = component_element_address(e, this, index);
    let tuple_size = e.mem.u32(this.byte_add(TUPLE_SIZE).addr());
    let world = Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()));
    if tuple_size != 0 {
        let member_type = e.mem.u32(this.byte_add(MEMBER_TYPE).addr());
        let properties = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_68a0,
            crate::havok::methods::hk_class_member_get_class_member_type_properties(
                e,
                crate::word_as(member_type)
            )
        );
        let size = u32::from_ne_bytes(i32::from(e.mem.i16(properties + FIELD_8)).to_ne_bytes());
        let array = component_allocate(e, ARGUMENT);
        e.mem.set_u16(array + FIELD_4, VALUE);
        let member_type = e.mem.u32(this.byte_add(MEMBER_TYPE).addr());
        let class = Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_bb90, crate::havok::native_data_objects::hkdataobjectnative_query::hk_data_array_native_constructor(e,crate::word_as(Ptr::<()>::new(array)),crate::word_as(world),crate::word_as(Ptr::<()>::new(element)),crate::word_as(tuple_size),crate::word_as(size),crate::word_as(member_type),crate::word_as(class),crate::word_as(0u32)); registers Ptr::<()>::new(array),
                world,
                Ptr::<()>::new(element),
                tuple_size,
                size,
                member_type,
                class,
                0u32)
        .ptr::<()>()
    } else {
        let array = component_allocate(e, ARGUMENT);
        e.mem.set_u16(array + FIELD_4, VALUE);
        let data = e.mem.u32(element);
        let count = e.mem.u32(element + FIELD_4);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_bb90, crate::havok::native_data_objects::hkdataobjectnative_query::hk_data_array_native_constructor(e,crate::word_as(Ptr::<()>::new(array)),crate::word_as(world),crate::word_as(Ptr::<()>::new(data)),crate::word_as(count),crate::word_as(0u32),crate::word_as(0u32),crate::word_as(Ptr::<()>::NULL),crate::word_as(0u32)); registers Ptr::<()>::new(array),
                world,
                Ptr::<()>::new(data),
                count,
                0u32,
                0u32,
                Ptr::<()>::NULL,
                0u32)
        .ptr::<()>()
    }
}

// Typed from 00dbbe50
pub fn hk_data_ref_counted_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const REF_COUNTED_VTABLE: u32 = 0x010d_62f4;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), REF_COUNTED_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00dbc0c0
pub fn hk_data_array_native_swizzle_object_member(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    const CLASS: u32 = 0x20;
    const FIELD_12: u32 = 0x12;
    const FIELD_C: u32 = 0xc;
    const DATA: u32 = 0x10;
    const LIMIT: u8 = 0x18;
    const LIMIT_2: u8 = 0x1f;
    const FIELD_D: u32 = 0xd;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x2c;
    const WORLD: u32 = 0xc;
    const COUNT: u32 = 0x14;
    const STRIDE: u32 = 0x18;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(class),crate::word_as(name)); registers class, name).u32();
    let offset = u32::from(e.mem.u16(member + FIELD_12));
    let member_type = e.mem.u8(member + FIELD_C);
    let data = offset.wrapping_add((Ptr::<()>::new(e.mem.u32(this.byte_add(DATA).addr()))).addr());
    let element_type = if (member_type == LIMIT) || (member_type == LIMIT_2) {
        u32::from(e.mem.u8(member + FIELD_D))
    } else {
        u32::from(member_type)
    };
    let array = component_allocate(e, ARGUMENT);
    e.mem.set_u16(array + FIELD_4, VALUE);
    let tuple_size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6940,
        crate::havok::methods::hk_class_member_get_cstyle_array_size(e, crate::word_as(member))
    ))
    .u32();
    let member_class = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member))
    );
    let world = Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()));
    let count = e.mem.u32(this.byte_add(COUNT).addr());
    let stride = e.mem.u32(this.byte_add(STRIDE).addr());
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_bb90, crate::havok::native_data_objects::hkdataobjectnative_query::hk_data_array_native_constructor(e,crate::word_as(Ptr::<()>::new(array)),crate::word_as(world),crate::word_as(Ptr::<()>::new(data)),crate::word_as(count),crate::word_as(stride),crate::word_as(element_type),crate::word_as(Ptr::<()>::new(member_class)),crate::word_as(tuple_size)); registers Ptr::<()>::new(array),
            world,
            Ptr::<()>::new(data),
            count,
            stride,
            element_type,
            Ptr::<()>::new(member_class),
            tuple_size)
    .ptr::<()>()
}

// Typed from 00dbda80
pub fn hkp_packfile_writer_add_import(e: &mut Engine, this: Ptr, object: u32, name: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 0x18;
    const STEP: u32 = 0x10;
    const RECORD: u32 = 0xffff_fffe;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(base + FIELD_14),crate::word_as(object),crate::word_as(u32::MAX)); registers base + FIELD_14, object, u32::MAX)
        .i32();
    if index >= 0 {
        let writes = e.mem.u32(base + FIELD_8);
        let slot = writes
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        e.mem.set_u32(slot, RECORD);
    }
    component_map_insert(e, base + FIELD_14, object, RECORD);
    component_map_insert(e, base + FIELD_20, object, name);
}

// Typed from 00dbdae0
pub fn hkp_packfile_writer_add_export(e: &mut Engine, this: Ptr, object: u32, name: u32) {
    const FIELD_2C: u32 = 0x2c;
    component_map_insert(e, this.addr() + FIELD_2C, object, name);
}

// Typed from 00dbdf00
pub fn hkp_packfile_writer_set_section_for_pointer(
    e: &mut Engine,
    this: Ptr,
    pointer: u32,
    tag: u32,
) {
    const FIELD_9C: u32 = 0x9c;
    let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_dd40, crate::havok::packfile_agents::hkpackfilewriter_agent::hkp_packfile_writer_section_tag_to_index(e,crate::word_as(this),crate::word_as(tag)); registers this, tag).u32();
    component_map_insert(e, this.addr() + FIELD_9C, pointer, index);
}

// Typed from 00dbe710
pub fn hk_serialize_multi_map_u64_get_free_index(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 8;
    let base = this.addr();
    let head = e.mem.i32(base + FIELD_18);
    if head != (-1) {
        let data = e.mem.u32(base);
        let next = e.mem.u32(
            data.wrapping_add((u32::from_ne_bytes(head.to_ne_bytes())).wrapping_mul(STRIDE))
                + FIELD_4,
        );
        e.mem.set_u32(base + FIELD_18, next);
        return head;
    }
    let index = e.mem.i32(base + FIELD_4);
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(base + FIELD_8) & MASK;
    if e.mem.u32(base + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(this),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(base + FIELD_4);
    e.mem.set_u32(base + FIELD_4, size.wrapping_add(1));
    index
}

// Typed from 00dc0380
pub fn hkbinarytagfilewriter_listener_cache(e: &mut Engine, this: Ptr, listener: Ptr) -> Ptr {
    const HANDLES: u32 = 4;
    const M_NUM_ELEMS: u32 = 4;
    const M_HASH_MOD: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const OBJECTS: u32 = 0x10;
    const M_SIZE: u32 = 4;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    e.mem.set_u32(this.addr(), listener.addr());
    let handles = this.byte_add(HANDLES);
    e.mem.set_u32(handles.addr(), 0);
    e.mem.set_u32(handles.byte_add(M_NUM_ELEMS).addr(), 0);
    e.mem.set_i32(handles.byte_add(M_HASH_MOD).addr(), -1);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_edb0,
        crate::havok::data_containers::hkbinarytagfilewriter_invoke(
            e,
            crate::word_as(handles),
            crate::word_as(allocator),
            crate::word_as(0i32)
        )
    );
    let objects = this.byte_add(OBJECTS);
    e.mem.set_u32(objects.addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_i32(objects.byte_add(M_SIZE).addr(), 0);
    e.mem
        .set_u32(objects.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    this
}

// Typed from 00dc0460
pub fn writer_destructor(e: &mut Engine, this: Ptr) {
    const CACHE: u32 = 0x58;
    const RECORDS: u32 = 0x4c;
    const ARGUMENT: u32 = 0xc;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const M_SIZE: u32 = 4;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 0x18;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FLAG_BYTES: u32 = 0x40;
    const ARGUMENT_2: u32 = 0x10;
    const OBJECT_INDICES: u32 = 0x34;
    const CLASSES: u32 = 0x20;
    const STRINGS: u32 = 0x10;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_03d0, crate::havok::binary_serialization::hkbinarytagfilewriter_traversal::writer_listener_cache_destructor(e,crate::word_as(this.byte_add(CACHE))));
    let records = this.byte_add(RECORDS);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    let capacity = e.mem.u32(records.byte_add(M_CAPACITY_AND_FLAGS).addr());
    e.mem.set_i32(records.byte_add(M_SIZE).addr(), 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = Ptr::<()>::new(e.mem.u32(records.addr()));
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(records.addr(), (Ptr::<()>::NULL).addr());
    e.mem
        .set_u32(records.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    let bytes = this.byte_add(FLAG_BYTES);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    let capacity = e.mem.u32(bytes.byte_add(M_CAPACITY_AND_FLAGS).addr());
    e.mem.set_i32(bytes.byte_add(M_SIZE).addr(), 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = Ptr::<()>::new(e.mem.u32(bytes.addr()));
        e.vcall(allocator, SLOT, &args![data, capacity & CAPACITY_MASK]);
    }
    e.mem.set_u32(bytes.addr(), (Ptr::<()>::NULL).addr());
    e.mem
        .set_u32(bytes.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    let allocator = component_router_allocator_2(e, ARGUMENT_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_e950,
        crate::havok::operations::hkbinarytagfilewriter_invoke_m_num_elems(
            e,
            crate::word_as(this.byte_add(OBJECT_INDICES)),
            crate::word_as(Ptr::<()>::new(allocator))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(
            e,
            crate::word_as(this.byte_add(CLASSES))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(
            e,
            crate::word_as(this.byte_add(STRINGS))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0590,
        crate::havok::lifecycle::hk_oarchive_destructor(e, crate::word_as(this))
    );
}

// Typed from 00dc0500
pub fn writer_constructor(e: &mut Engine, this: Ptr, stream: Ptr, listener: Ptr) -> Ptr {
    const MASK: u32 = 0xffff_ff00;
    const STRINGS: u32 = 0x10;
    const CLASSES: u32 = 0x20;
    const NEXT_OBJECT_NUMBER: u32 = 0x30;
    const OBJECT_INDICES: u32 = 0x34;
    const M_NUM_ELEMS: u32 = 4;
    const M_HASH_MOD: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const FLAG_BYTES: u32 = 0x40;
    const M_SIZE: u32 = 4;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    const RECORDS: u32 = 0x4c;
    const CACHE: u32 = 0x58;
    const EMPTY_STRING: u32 = 0x0101_1584;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0830, crate::havok::lifecycle::hk_oarchive_constructor(e, crate::word_as(this), crate::word_as(stream), crate::word_as(this.addr() & MASK)); words this, stream, this.addr() & MASK);
    let ignored = stream.addr() & MASK;
    let strings = this.byte_add(STRINGS);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(strings),
            crate::word_as(ignored)
        )
    );
    let classes = this.byte_add(CLASSES);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(classes),
            crate::word_as(ignored)
        )
    );
    e.mem.set_u32(this.byte_add(NEXT_OBJECT_NUMBER).addr(), 0);
    let object_indices = this.byte_add(OBJECT_INDICES);
    e.mem.set_u32(object_indices.addr(), 0);
    e.mem
        .set_u32(object_indices.byte_add(M_NUM_ELEMS).addr(), 0);
    e.mem
        .set_i32(object_indices.byte_add(M_HASH_MOD).addr(), -1);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_edb0,
        crate::havok::data_containers::hkbinarytagfilewriter_invoke(
            e,
            crate::word_as(object_indices),
            crate::word_as(allocator),
            crate::word_as(0i32)
        )
    );
    let bytes = this.byte_add(FLAG_BYTES);
    e.mem.set_u32(bytes.addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_i32(bytes.byte_add(M_SIZE).addr(), 0);
    e.mem
        .set_u32(bytes.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    let records = this.byte_add(RECORDS);
    e.mem.set_u32(records.addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_i32(records.byte_add(M_SIZE).addr(), 0);
    e.mem
        .set_u32(records.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_0380,
        crate::havok::components::hkbinarytagfilewriter_listener_cache(
            e,
            crate::word_as(this.byte_add(CACHE)),
            crate::word_as(listener)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(classes),
            crate::word_as(EMPTY_STRING),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(strings),
            crate::word_as(EMPTY_STRING),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 00dc3ce0
pub fn hk_packfile_data_add_chunk(e: &mut Engine, this: Ptr, pointer: u32, size: u32, kind: u32) {
    const STEP: u32 = 0x40;
    const ARGUMENT: u32 = 0x10;
    const M_SIZE: u32 = 4;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const ARGUMENT_2: u32 = 0xc;
    const STRIDE: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let chunks = Ptr::<()>::new(this.addr().wrapping_add(STEP));
    let allocator = component_router_allocator_2(e, ARGUMENT);
    let count = e.mem.i32(chunks.byte_add(M_SIZE).addr());
    let capacity = e.mem.u32(chunks.byte_add(M_CAPACITY_AND_FLAGS).addr()) & CAPACITY_MASK;
    if u32::from_ne_bytes(count.to_ne_bytes()) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(chunks),
                crate::word_as(ARGUMENT_2)
            )
        );
    }
    let count = e.mem.i32(chunks.byte_add(M_SIZE).addr());
    let data = (Ptr::<()>::new(e.mem.u32(chunks.addr()))).addr();
    let record = data.wrapping_add((u32::from_ne_bytes(count.to_ne_bytes())).wrapping_mul(STRIDE));
    if record != 0 {
        e.mem.set_u32(record, pointer);
        e.mem.set_u32(record + FIELD_4, size);
        e.mem.set_u32(record + FIELD_8, kind);
    }
    e.mem
        .set_i32(chunks.byte_add(M_SIZE).addr(), count.wrapping_add(1));
}

// Typed from 00dc43a0
pub fn copier_destructor(e: &mut Engine, this: Ptr) {
    const IN_PROGRESS: u32 = 0x24;
    const ARGUMENT: u32 = 0x10;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const M_SIZE: u32 = 4;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    const OBJECTS: u32 = 0x18;
    const NATIVE_REFERENCES: u32 = 0xc;
    const PACKFILE: u32 = 4;
    let in_progress = this.byte_add(IN_PROGRESS);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    let capacity = e.mem.u32(in_progress.byte_add(M_CAPACITY_AND_FLAGS).addr());
    e.mem.set_i32(in_progress.byte_add(M_SIZE).addr(), 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = Ptr::<()>::new(e.mem.u32(in_progress.addr()));
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(in_progress.addr(), (Ptr::<()>::NULL).addr());
    e.mem
        .set_u32(in_progress.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_3b60,
        crate::havok::operations::hkdataobjectutil_invoke_m_num_elems(
            e,
            crate::word_as(this.byte_add(OBJECTS)),
            crate::word_as(Ptr::<()>::new(allocator))
        )
    );
    let allocator = component_router_allocator_2(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(this.byte_add(NATIVE_REFERENCES)),
            crate::word_as(allocator)
        )
    );
    let packfile = Ptr::<()>::new(e.mem.u32(this.byte_add(PACKFILE).addr()));
    if packfile.addr() != 0 {
        e.call(0x00c9_05b0, &args![packfile]);
    }
    e.mem
        .set_u32(this.byte_add(PACKFILE).addr(), (Ptr::<()>::NULL).addr());
    let registry = Ptr::<()>::new(e.mem.u32(this.addr()));
    if registry.addr() != 0 {
        e.call(0x00c9_05b0, &args![registry]);
    }
    e.mem.set_u32(this.addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 00dc4f20
pub fn copier_constructor(e: &mut Engine, this: Ptr, registry: Ptr, flag: u32) -> Ptr {
    const PACKFILE: u32 = 4;
    const FLAG: u32 = 8;
    const NATIVE_REFERENCES: u32 = 0xc;
    const M_NUM_ELEMS: u32 = 4;
    const M_HASH_MOD: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const OBJECTS: u32 = 0x18;
    const IN_PROGRESS: u32 = 0x24;
    const M_SIZE: u32 = 4;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    if registry.addr() != 0 {
        e.call(0x00c9_0510, &args![registry]);
    }
    e.mem.set_u32(this.addr(), registry.addr());
    e.mem
        .set_u32(this.byte_add(PACKFILE).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(this.byte_add(FLAG).addr(), flag);
    let references = this.byte_add(NATIVE_REFERENCES);
    e.mem.set_u32(references.addr(), 0);
    e.mem.set_u32(references.byte_add(M_NUM_ELEMS).addr(), 0);
    e.mem.set_i32(references.byte_add(M_HASH_MOD).addr(), -1);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(references),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    let objects = this.byte_add(OBJECTS);
    e.mem.set_u32(objects.addr(), 0);
    e.mem.set_u32(objects.byte_add(M_NUM_ELEMS).addr(), 0);
    e.mem.set_i32(objects.byte_add(M_HASH_MOD).addr(), -1);
    let allocator = component_router_allocator_2(e, ARGUMENT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_3cc0,
        crate::havok::data_containers::hkdataobjectutil_invoke_2(
            e,
            crate::word_as(objects),
            crate::word_as(allocator),
            crate::word_as(0i32)
        )
    );
    let in_progress = this.byte_add(IN_PROGRESS);
    e.mem.set_u32(in_progress.addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_i32(in_progress.byte_add(M_SIZE).addr(), 0);
    e.mem
        .set_u32(in_progress.byte_add(M_CAPACITY_AND_FLAGS).addr(), NOT_OWNED);
    this
}

// Typed from 00dc7cc0
pub fn hk_data_world_dict_set_class_parent(
    e: &mut Engine,
    this: Ptr,
    class_handle: u32,
    parent_handle: u32,
) {
    const SLOT: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const TRACKER: u32 = 8;
    let class_address = e.mem.u32(class_handle);
    let answer = e.vcall(class_address, SLOT, &args![]).u32();
    let class_address = e.mem.u32(class_handle);
    let parent = e.mem.u32(parent_handle);
    let parent_field = class_address + FIELD_18;
    if parent != 0 {
        component_add_object_reference(e, parent);
    }
    let old_parent = e.mem.u32(parent_field);
    component_release_object_if_set(e, old_parent);
    e.mem.set_u32(parent_field, parent);
    let tracker_address = (Ptr::<()>::new(e.mem.u32(this.byte_add(TRACKER).addr()))).addr();
    let class_address = e.mem.u32(class_handle);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_aaf0,
        crate::havok::dictionary_operations::hkdataobjectdict_dictionary::reparent_class(
            e,
            crate::word_as(tracker_address),
            crate::word_as(answer),
            crate::word_as(class_address)
        )
    );
}

// Typed from 00dc8030
pub fn hk_data_world_dict_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const KIND: u32 = 6;
    const RECORD: u32 = 0x010d_7510;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x88;
    const TRACKER: u32 = 8;
    e.mem.set_u16(this.byte_add(KIND).addr(), 1);
    e.mem.set_u32(this.addr(), RECORD);
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    let tracker_ptr = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_7fd0,
            crate::havok::data_objects::initialize_reference_tracker(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem
        .set_u32(this.byte_add(TRACKER).addr(), tracker_ptr.addr());
    this
}

// Typed from 00dc8cd0
pub fn array_of_tuples_implementation_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const ELEMENTS: u32 = 0x20;
    const RECORD: u32 = 0x010d_6e4c;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010d_62f4;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let address = this.addr();
    let elements = (Ptr::<()>::new(e.mem.u32(this.byte_add(ELEMENTS).addr()))).addr();
    e.mem.set_u32(address, RECORD);
    component_release_object(e, elements);
    e.mem.set_u32(address + FIELD_C, RECORD_2);
    e.mem.set_u32(address, RECORD_2);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(address + FIELD_4));
        e.vcall(allocator, SLOT, &args![address, size]);
    }
    this
}

// Typed from 00dc8d20
pub fn hk_version_patch_manager_uid_from_class_version_cache(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    text: u32,
) -> Ptr {
    const FIELD_4C: u32 = 0x4c;
    if text == 0 {
        e.mem.set_u32(out.addr(), 0);
        return out;
    }
    let map = this.addr() + FIELD_4C;
    let mut interned = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            crate::word_as(map),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
    if interned == 0 {
        interned = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1410,
            crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(text))
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(map),crate::word_as(interned),crate::word_as(interned)));
    }
    e.mem.set_u32(out.addr(), interned);
    out
}

// Typed from 00dc9ec0
pub fn hk_serialize_multi_map_char_ptr_insert(e: &mut Engine, this: Ptr, key: u32, value: Ptr) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    let head = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(base + FIELD_C),crate::word_as(key),crate::word_as(u32::MAX)); registers base + FIELD_C, key, u32::MAX)
        .u32();
    let index = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_e710,
        crate::havok::components::hk_serialize_multi_map_u64_get_free_index(
            e,
            crate::word_as(this)
        )
    );
    let entry = e
        .mem
        .u32(base)
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    let item = e.mem.u32(value.addr());
    e.mem.set_u32(entry, item);
    e.mem.set_u32(entry + FIELD_4, head);
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(base + FIELD_C),
            crate::word_as(allocator),
            crate::word_as(key),
            crate::word_as(index)
        )
    );
}

// Typed from 00dc9f20
pub fn hk_data_class_dict_add_member(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    member_type: u32,
    handle: u32,
    extra: u32,
) {
    const DEFAULT_CLASS_HANDLE: u32 = 0x011b_7c00;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    e.call(0x00c9_0510, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(handle);
    if held != 0 {
        e.call(0x00c9_0510, &args![held]);
    }
    e.call(0x00c9_05b0, &args![DEFAULT_CLASS_HANDLE]);
    let held = e.mem.u32(handle);
    let array = this.addr() + FIELD_28;
    component_array_grow_if_full(e, array, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    let record = data.wrapping_add(size.wrapping_mul(STRIDE));
    if record != 0 {
        e.mem.set_u32(record, name);
        if held != 0 {
            e.call(0x00c9_0510, &args![held]);
        }
        e.mem.set_u32(record + FIELD_4, held);
        e.mem.set_u32(record + FIELD_8, 0);
        e.mem.set_u32(record + FIELD_C, 0);
        e.mem.set_u32(record + FIELD_10, member_type);
        e.mem.set_u32(record + FIELD_14, extra);
    }
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
}

// Typed from 00dca2d0
pub fn int_array_implementation_set_int64(
    e: &mut Engine,
    this: u32,
    index: i32,
    low: u32,
    high: u32,
) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    let data = e.mem.u32(this + FIELD_C);
    let element = data.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    e.mem.set_u32(element, low);
    e.mem.set_u32(element + FIELD_4, high);
}

// Typed from 00dca670
pub fn cstring_array_implementation_set_string(e: &mut Engine, this: u32, index: i32, text: u32) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 4;
    let data = e.mem.u32(this + FIELD_C);
    let old = e
        .mem
        .u32(data.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_13c0,
        crate::havok::operations::hk_string_str_free(e, crate::word_as(old))
    );
    let copy = if text != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1410,
            crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(text))
        )
    } else {
        0u32
    };
    let data = e.mem.u32(this + FIELD_C);
    e.mem.set_u32(
        data.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
        copy,
    );
}

// Typed from 00dce8f0
pub fn entity_selector_listed_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const STEP: u32 = 4;
    const ENTITY_SELECTOR_VTABLE: u32 = 0x010d_77b4;
    let map = this.addr().wrapping_add(STEP);
    let allocator_object = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator_object)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    e.mem.set_u32(this.addr(), ENTITY_SELECTOR_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00dcec70
pub fn hkpphysicssystemwithcontacts_update_add_reference(e: &mut Engine, this: Ptr, object: u32) {
    const CONTACTS: u32 = 0x44;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let me = this.addr();
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
        let array = me + CONTACTS;
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
            let allocator = e.mem.u32(router + FIELD_10);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(ARGUMENT)
                )
            );
        }
        let size = e.mem.u32(array + FIELD_4);
        let data = e.mem.u32(array);
        e.mem
            .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), object);
        e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    }
}

// Typed from 00dd0530
pub fn hk_string_ptr_construct(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    const CHAIN_INSTANCE_VTABLE: u32 = 0x010d_79e8;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_6: u32 = 6;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const ACTION_BASE_VTABLE_A: u32 = 0x010c_c2fc;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const CHAIN_ACTION_VTABLE: u32 = 0x010d_79c4;
    const FIELD_44: u32 = 0x44;
    let at = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_3f40, crate::havok::lifecycle::construct_empty_instance(e, crate::word_as(this), 1u8); words this, 1u32);
    e.mem.set_u32(at, CHAIN_INSTANCE_VTABLE);
    e.mem.set_u32(at + FIELD_38, 0);
    e.mem.set_u32(at + FIELD_3C, 0);
    e.mem.set_u32(at + FIELD_40, RECORD);
    e.mem.set_u32(at + FIELD_C, data.addr());
    e.call(0x00c9_0510, &args![data]);
    e.mem.set_u32(at + FIELD_14, 0);
    e.mem.set_u32(at + FIELD_18, 0);
    let allocator = component_allocator(e);
    let action = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(action + FIELD_6, 1);
    e.mem.set_u16(action + FIELD_4, VALUE);
    e.mem.set_u32(action, ACTION_BASE_VTABLE_A);
    e.mem.set_u32(action + FIELD_8, 0);
    e.mem.set_u32(action + FIELD_C, 0);
    e.mem.set_u32(action + FIELD_10, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(action + FIELD_14))
    );
    e.mem.set_u32(action + FIELD_18, at);
    e.mem.set_u32(action, CHAIN_ACTION_VTABLE);
    e.mem.set_u32(at + FIELD_44, action);
    this
}

// Typed from 00dd4bd0
pub fn hkpmoppcompiler_initialize(e: &mut Engine, this: Ptr, value: u32) {
    component_write_command_word(e, this.addr(), value);
}

// Typed from 00dd6ec0
pub fn update_offset_2(e: &mut Engine, this: u32) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE_2: u32 = 0x48;
    let keys = e.mem.u32(this);
    if keys != 0 {
        let count = e.mem.u32(this + FIELD_8);
        let allocator = component_heap_allocator_3(e);
        e.vcall(allocator, SLOT, &args![keys, count.wrapping_mul(STRIDE)]);
        let count = e.mem.u32(this + FIELD_8);
        let records = e.mem.u32(this + FIELD_4);
        let allocator = component_heap_allocator_3(e);
        e.vcall(
            allocator,
            SLOT,
            &args![records, count.wrapping_mul(STRIDE_2)],
        );
    }
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + FIELD_4, 0);
    e.mem.set_u32(this + FIELD_8, 0);
}

// Typed from 00dd83c0
pub fn hklargeblockallocator_get_offset(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_10: u32 = 0x10;
    const FIELD_C0: u32 = 0xc0;
    const STEP: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 3;
    let base = this.addr();
    let top_size = ({
        let address = base + FIELD_14;
        e.mem.u32(address)
    })
    .wrapping_sub(size);
    {
        let address = base + FIELD_14;
        e.mem.set_u32(address, top_size)
    };
    let handed = ({
        let address = base + FIELD_BC;
        e.mem.u32(address)
    })
    .wrapping_add(size);
    {
        let address = base + FIELD_BC;
        e.mem.set_u32(address, handed)
    };
    let chunk = {
        let address = base + FIELD_10;
        e.mem.u32(address)
    };
    let payload = ({
        let address = base + FIELD_C0;
        e.mem.u32(address)
    })
    .wrapping_add(size.wrapping_sub(STEP));
    {
        let address = base + FIELD_C0;
        e.mem.set_u32(address, payload)
    };
    let top_size = {
        let address = base + FIELD_14;
        e.mem.u32(address)
    };
    let new_top = chunk.wrapping_add(size);
    {
        let address = base + FIELD_10;
        e.mem.set_u32(address, new_top)
    };
    e.mem.set_u32(new_top, size);
    {
        let address = new_top + FIELD_4;
        let value = top_size | 1;
        e.mem.set_u32(address, value)
    };
    {
        let address = chunk + FIELD_4;
        let value = size | MASK;
        e.mem.set_u32(address, value)
    };
    chunk + FIELD_10
}

// Typed from 00dd8b60
pub fn hklargeblockallocator_get_offset_2(e: &mut Engine, this: Ptr, out: Ptr, walk: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0xffff_fffc;
    const FIELD_8: u32 = 8;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const STEP: u32 = 0x10;
    let result = out.addr();
    let walk = walk.addr();
    let chunk = e.mem.u32(walk);
    if chunk == 0 {
        e.mem.set_u8(result, 0);
        return result;
    }
    let chunk = chunk.wrapping_add(
        ({
            let address = chunk + FIELD_4;
            e.mem.u32(address)
        }) & MASK,
    );
    e.mem.set_u32(walk, chunk);
    if chunk
        == ({
            let address = walk + FIELD_8;
            e.mem.u32(address)
        })
    {
        let segment = {
            let address = ({
                let address = walk + FIELD_4;
                e.mem.u32(address)
            }) + FIELD_4;
            e.mem.u32(address)
        };
        if segment == (this.addr() + FIELD_A4) {
            e.mem.set_u32(walk, 0);
            e.mem.set_u8(result, 0);
            return result;
        }
        {
            let address = walk + FIELD_4;
            e.mem.set_u32(address, segment)
        };
        let first = {
            let address = segment + FIELD_10;
            e.mem.u32(address)
        };
        e.mem.set_u32(walk, first);
        let end = ({
            let address = segment + FIELD_14;
            e.mem.u32(address)
        })
        .wrapping_sub(STEP);
        {
            let address = walk + FIELD_8;
            e.mem.set_u32(address, end)
        };
    }
    e.mem.set_u8(result, 1);
    result
}

// Typed from 00dd9240
pub fn query_enter_critical_section(e: &mut Engine, this: u32, index: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 0xc;
    const MASK: u32 = 0xffff_fffe;
    let section = e.mem.u32(this + FIELD_18);
    e.call(0x00fd_f05c, &args![section]);
    let table = e.mem.u32(this + FIELD_C);
    let word = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
    let section = e.mem.u32(this + FIELD_18);
    e.call(0x00fd_f100, &args![section]);
    word & MASK
}

// Typed from 00ddac60
pub fn hk_display_serialize_i_stream_read_quad_vector4(e: &mut Engine, this: Ptr, out: Ptr) {
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 3;
    const FIELD_C: u32 = 0xc;
    component_read(e, this, out.addr(), ARGUMENT, ARGUMENT_2);
    e.mem.set_u32(out.addr() + FIELD_C, 0);
}

// Typed from 00ddeff0
pub fn hk_monitor_stream_analyzer_node_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const SLOT: u32 = 8;
    const NODE_SIZE: u32 = 0x58;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_d0a0, crate::havok::monitor_analysis::hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(e,crate::word_as(this)));
    if ((flags & 1) != 0) && (!this.is_null()) {
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT, &args![this, NODE_SIZE]);
    }
    this
}

// Typed from 00ddf240
pub fn hk_stream_statistics_collector_dtor(e: &mut Engine, this: Ptr) {
    const COLLECTOR_VTABLE: u32 = 0x010d_8040;
    const STEP: u32 = 0x20;
    const M_CAPACITY_AND_FLAGS: u32 = 0x1c;
    const M_SIZE: u32 = 0x18;
    const M_DATA: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;
    e.mem.set_u32(this.addr(), COLLECTOR_VTABLE);
    let map = this.addr().wrapping_add(STEP);
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    let allocator = component_allocator(e);
    let capacity_word = e.mem.u32(this.byte_add(M_CAPACITY_AND_FLAGS).addr());
    e.mem.set_i32(this.byte_add(M_SIZE).addr(), 0);
    if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
        let data = Ptr::<()>::new(e.mem.u32(this.byte_add(M_DATA).addr()));
        e.vcall(allocator, SLOT, &args![data, capacity_word & CAPACITY_MASK]);
    }
    e.mem
        .set_u32(this.byte_add(M_DATA).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(
        this.byte_add(M_CAPACITY_AND_FLAGS).addr(),
        EMPTY_ARRAY_CAPACITY,
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6f70,
        crate::havok::lifecycle::hk_base_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00ddf640
pub fn hk_stream_statistics_collector_pop_dir(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x14;
    const COMMAND_POP: u8 = 0x70;
    const STEP_2: u32 = 2;
    const STEP_3: u32 = 4;
    if !component_has_room(e, this) {
        return;
    }
    let command = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_f370, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::new_command(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(STEP))),crate::word_as(0i32)); registers Ptr::<()>::new(this.addr().wrapping_add(STEP)), 0i32)
        .u32();
    e.mem.set_u8(command, COMMAND_POP);
    e.mem.set_u8(command.wrapping_add(1), 0);
    e.mem.set_u16(command.wrapping_add(STEP_2), 0);
    e.mem.set_u16(command.wrapping_add(STEP_3), 0);
}

// Typed from 00de10e0
pub fn hkp_user_convex_radius_builder_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 3;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let this = this.addr();
    let allocator = component_allocator(e);
    e.mem.set_u32(this + FIELD_C, 0);
    let capacity = e.mem.u32(this + FIELD_10);
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(this + FIELD_8);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK) << SHIFT],
        );
    }
    e.mem.set_u32(this + FIELD_8, 0);
    e.mem.set_u32(this + FIELD_10, EMPTY_CAPACITY);
    e.mem.set_u32(this, BASE_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(this + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    Ptr::<()>::new(this)
}

// Typed from 00de48a0
pub fn initialize_step(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 0x60;
    component_copy_vector_out(e, this.addr().wrapping_add(STEP), out.addr())
}

// Typed from 00de48c0
pub fn initialize_step_2(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 0x70;
    component_copy_vector_out(e, this.addr().wrapping_add(STEP), out.addr())
}

// Typed from 00de4920
pub fn initialize_step_3(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 0x80;
    component_copy_vector_out(e, this.addr().wrapping_add(STEP), out.addr())
}

// Typed from 00de5300
pub fn initialize_step_4(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 0x60;
    component_copy_vector_out(e, this.addr().wrapping_add(STEP), out.addr())
}

// Typed from 00de5320
pub fn initialize_step_5(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 0x70;
    component_copy_vector_out(e, this.addr().wrapping_add(STEP), out.addr())
}

// Typed from 00df32a0
pub fn hkkdtreebuilder_initialize_stride(e: &mut Engine, array: u32, index: u32) {
    const STRIDE: u32 = 8;
    const RECORD: u32 = 0x7fff_ffff;
    const FIELD_4: u32 = 4;
    let entry = array.wrapping_add(index.wrapping_mul(STRIDE));
    e.mem.set_u32(entry, RECORD);
    e.mem.set_u32(entry + FIELD_4, 0);
}

// Typed from 00df6690
pub fn hk_simple_localframe_get_child_frame(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_50: u32 = 0x50;
    const STRIDE: u32 = 4;
    let children = e.mem.u32(this.addr() + FIELD_50);
    e.mem
        .u32(children.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)))
}

// Typed from 00df7a60
pub fn interlocked_exchange_add_query_interlocked_exchange_add(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x1c;
    const STEP_2: u32 = 0x10;
    let mut eax = e.mem.u32(this.addr().wrapping_add(STEP));
    if eax != 0 {
        eax = e.call(0x00fd_f1ec, &args![eax, 1u32]).u32();
    }
    let semaphore = e.mem.u32(this.addr().wrapping_add(STEP_2));
    if semaphore != 0 {
        eax = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d0_43c0,
            crate::dispatch::forward::forward_semaphore_release(e, crate::word_as(semaphore), 1u32)
        );
    }
    eax
}

// Typed from 00df9840
pub fn interlocked_exchange_add_query_interlocked_exchange_add_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x18;
    const STEP_2: u32 = 0x10;
    let mut eax = e.mem.u32(this.addr().wrapping_add(STEP));
    if eax != 0 {
        eax = e.call(0x00fd_f1ec, &args![eax, 1u32]).u32();
    }
    let semaphore = e.mem.u32(this.addr().wrapping_add(STEP_2));
    if semaphore != 0 {
        eax = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d0_43c0,
            crate::dispatch::forward::forward_semaphore_release(e, crate::word_as(semaphore), 1u32)
        );
    }
    eax
}

// Typed from 00dfb7e0
pub fn hka_wavelet_compressed_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_6C: u32 = 0x6c;
    const FIELD_68: u32 = 0x68;
    const FIELD_64: u32 = 0x64;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let object = this.addr();
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(object + FIELD_6C);
    e.mem.set_u32(object + FIELD_68, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(object + FIELD_64);
        e.vcall(allocator, SLOT, &args![data, capacity & CAPACITY_MASK]);
    }
    e.mem.set_u32(object + FIELD_64, 0);
    e.mem.set_u32(object + FIELD_6C, NOT_OWNED);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_b720, crate::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query::hka_animation_destructor(e,crate::word_as(this)));
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(object + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00dfbf70
pub fn hkpvehicledefaultsuspensionclass_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const ARGUMENT: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const ARGUMENT_2: u32 = 0x30;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    component_release_array_3(e, this.addr() + FIELD_14, ARGUMENT);
    component_release_array_3(e, this.addr() + FIELD_8, ARGUMENT_2);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00dfc150
pub fn hkpvehicledataclass_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_98: u32 = 0x98;
    const FIELD_8C: u32 = 0x8c;
    const ARGUMENT: u32 = 0x28;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    component_release_array_3(e, this.addr() + FIELD_98, 1);
    component_release_array_3(e, this.addr() + FIELD_8C, ARGUMENT);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00dfdb90
pub fn hkx_sparsely_animated_int_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_14,
        base + FIELD_18,
        base + FIELD_1C,
        ARGUMENT,
    );
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_8,
        base + FIELD_C,
        base + FIELD_10,
        ARGUMENT,
    );
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00dfdcb0
pub fn hkx_sparsely_animated_enum_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    component_release_field(e, base + FIELD_20);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00df_db90,
        crate::havok::components::hkx_sparsely_animated_int_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00dfed30
pub fn hkpvehicledefaulttransmissionclass_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    component_release_array_3(e, this.addr() + FIELD_28, ARGUMENT);
    component_release_array_3(e, this.addr() + FIELD_1C, ARGUMENT);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00dff640
pub fn hkp_display_binding_data_rigid_body_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let me = this.addr();
    component_release_slot(e, me + FIELD_C);
    component_release_slot(e, me + FIELD_8);
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e01a50
pub fn hkxsparselyanimatedboolclass_clear(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_14,
        base + FIELD_18,
        base + FIELD_1C,
        ARGUMENT,
    );
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_8,
        base + FIELD_C,
        base + FIELD_10,
        1,
    );
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e01ef0
pub fn hkx_mesh_user_channel_info_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_14))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x00e3_eaa0,
        super::vehicle_meshes::hkx_attribute_holder_destructor(e, this)
    );
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e022d0
pub fn hkx_material_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_10,
        base + FIELD_14,
        base + FIELD_18,
        1,
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_8))
    );
    e.mem.set_u32(base, BASE_VTABLE);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e023c0
pub fn hkxindexbufferclass_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT_2: u32 = 2;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_18,
        base + FIELD_1C,
        base + FIELD_20,
        ARGUMENT,
    );
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_C,
        base + FIELD_10,
        base + FIELD_14,
        ARGUMENT_2,
    );
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e028e0
pub fn hk_relocation_info_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x24;
    const ARGUMENT_3: u32 = 8;
    const ARGUMENT_4: u32 = 0x18;
    const ARGUMENT_5: u32 = 0xc;
    let map = e.mem.u32(this.addr() + FIELD_30);
    if map != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_29d0,
            crate::havok::world_utilities::hkrelocationinfo_dispatch::hk_storage_string_map_clear(
                e,
                crate::word_as(Ptr::<()>::new(map))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_77d0,
            crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(map))
        );
        let heap = component_allocator(e);
        e.vcall(heap, SLOT, &args![map, ARGUMENT]);
    }
    component_release_array_4(e, this, ARGUMENT_2, ARGUMENT_3);
    component_release_array_4(e, this, ARGUMENT_4, ARGUMENT_3);
    component_release_array_4(e, this, ARGUMENT_5, ARGUMENT);
    component_release_array_4(e, this, 0, ARGUMENT_3);
}

// Typed from 00e02c70
pub fn hk_platform_object_writer_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const WRITER_VTABLE: u32 = 0x010e_a370;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x24;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let me = this.addr();
    let converter = e.mem.u32(me + FIELD_8);
    e.mem.set_u32(me, WRITER_VTABLE);
    e.call(0x00c9_05b0, &args![converter]);
    let cache = e.mem.u32(me + FIELD_C);
    if cache != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_2d40, crate::havok::linear_casting::hkplatformobjectwriter_scene::hk_platform_object_writer_cache_destruct(e,crate::word_as(Ptr::<()>::new(cache))));
        let pool = component_allocator(e);
        e.vcall(pool, SLOT, &args![cache, ARGUMENT]);
    }
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00e02e70
pub fn hk_offset_only_stream_writer_write(
    e: &mut Engine,
    this: Ptr,
    _unused_1: Ptr,
    length: u32,
) -> u32 {
    const FIELD_8: u32 = 8;
    let position = (e.mem.u32(this.addr() + FIELD_8)).wrapping_add(length);
    e.mem.set_u32(this.addr() + FIELD_8, position);
    component_raise_end(e, this);
    length
}

// Typed from 00e030c0
pub fn get_step(e: &mut Engine, base: u32, cursor: Ptr) -> u32 {
    const STEP: u32 = 4;
    let offset = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), offset.wrapping_add(STEP));
    e.mem.u32(offset.wrapping_add(base))
}

// Typed from 00e03e20
pub fn save_cstring(e: &mut Engine, archive: Ptr, array: Ptr, text: Ptr, offset: u32) -> u32 {
    const ARGUMENT_1: u32 = 2;
    const SLOT: u32 = 0x20;
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let writer = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, crate::word_as(archive))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_3360,
        crate::havok::memory_and_packfiles::hkobjectcopier_agent::pad_up(
            e,
            crate::word_as(ARGUMENT_1),
            crate::word_as(Ptr::<()>::new(writer))
        )
    );
    let writer = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, crate::word_as(archive))
    );
    let position = e.vcall(writer, SLOT, &args![]).u32();
    component_array_grow_if_full(e, array.addr(), ARGUMENT);
    let size = e.mem.u32(array.addr() + FIELD_4);
    let slot = e
        .mem
        .u32(array.addr())
        .wrapping_add(size.wrapping_mul(STRIDE));
    e.mem.set_u32(slot, offset);
    e.mem.set_u32(slot + FIELD_4, position);
    let size = e.mem.u32(array.addr() + FIELD_4);
    e.mem.set_u32(array.addr() + FIELD_4, size.wrapping_add(1));
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_07b0,
        crate::havok::methods::hk_oarchive_write_raw(
            e,
            crate::word_as(archive),
            crate::word_as(text),
            crate::word_as(length.wrapping_add(1))
        )
    );
    0
}

// Typed from 00e04cc0
pub fn update_constraint_instance300(e: &mut Engine, class: u32, map: u32) {
    const MASK: u32 = 4;
    const NAME_CONSTRAINT_INSTANCE: u32 = 0x010d_27bc;
    const ARGUMENT: i32 = 2;
    const MEMBER_RECORD_CLASS: u32 = 0x0126_ca58;
    const ARGUMENT_2: i32 = 4;
    const FIELD_12: u32 = 0x12;
    const VALUE: u8 = 0x19;
    let bits = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(class),crate::word_as(0u32)); registers map, class, 0u32).u32();
    if (bits & MASK) != 0 {
        return;
    }
    component_map_insert_2(e, map, class, bits | MASK);
    let name = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
    );
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(name),crate::word_as(NAME_CONSTRAINT_INSTANCE)); registers name, NAME_CONSTRAINT_INSTANCE)
        .i32()
        != 0
    {
        return;
    }
    let member = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6f80,
        crate::havok::methods::hk_class_get_declared_member(
            e,
            crate::word_as(class),
            crate::word_as(ARGUMENT)
        )
    );
    let described = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(MEMBER_RECORD_CLASS),crate::word_as(ARGUMENT_2)); registers MEMBER_RECORD_CLASS, ARGUMENT_2)
        .u32();
    let offset = u32::from(e.mem.u16(described + FIELD_12));
    e.mem.set_u8(offset.wrapping_add(member), VALUE);
}

// Typed from 00e04eb0
pub fn hkobjectresource_update_argument(e: &mut Engine, this: Ptr, value: Ptr) {
    const ARGUMENT: u32 = 0x10;
    component_set_reference(e, this, ARGUMENT, value);
}

// Typed from 00e04ee0
pub fn hkobjectresource_update_argument_2(e: &mut Engine, this: Ptr, value: Ptr) {
    const ARGUMENT: u32 = 0x14;
    component_set_reference(e, this, ARGUMENT, value);
}

// Typed from 00e05110
pub fn hkp_packfile_data_set_name(e: &mut Engine, this: Ptr, name: u32) {
    const FIELD_C: u32 = 0xc;
    let old = e.mem.u32(this.addr() + FIELD_C);
    let allocator = component_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_56c0,
        crate::havok::world_shapes::hk_memory_router_easy_free(
            e,
            crate::word_as(allocator),
            crate::word_as(old)
        )
    );
    let copy = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1410,
        crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(name))
    );
    e.mem.set_u32(this.addr() + FIELD_C, copy);
}

// Typed from 00e05e20
pub fn hkpsavecontactpointsendianutil_update_swap_four_dwords(e: &mut Engine, block: Ptr) {
    const ARGUMENT: i32 = 0x18;
    const ARGUMENT_2: i32 = 0x1b;
    const ARGUMENT_3: i32 = 0x19;
    const ARGUMENT_4: i32 = 0x1a;
    const STEP: u32 = 0x20;
    let block = block.addr();
    component_swap_bytes(e, block, ARGUMENT, ARGUMENT_2);
    component_swap_bytes(e, block, ARGUMENT_3, ARGUMENT_4);
    engine_core::typed_call!(
        super::FAMILY,
        0x00e0_5de0,
        super::vehicle_meshes::initialize_count_9(e, Ptr::new(block.wrapping_add(STEP)))
    );
}

// Typed from 00e11480
pub fn hkgp_mesh_iconvex_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010e_acf4;
    component_scalar_deleting_with_operator_delete(e, this, flags, RECORD)
}

// Typed from 00e18a50
pub fn hkgp_mesh_destructor(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010e_b000;
    const FIELD_D8: u32 = 0xd8;
    const ARGUMENT: u32 = 4;
    const FIELD_CC: u32 = 0xcc;
    const ARGUMENT_2: u32 = 0x10;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_40: u32 = 0x40;
    const RECORD_2: u32 = 0x010d_40a4;
    const FIELD_1C: u32 = 0x1c;
    const RECORD_3: u32 = 0x010e_af50;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    const MESH_VERTEX_POOL: u32 = 8;
    const RECORD_4: u32 = 0x0102_e388;
    let t = this.addr();
    e.mem.set_u32(t, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_57f0,
        crate::havok::geometry_vectors::mesh_reset(e, crate::word_as(this))
    );
    component_array_clear_and_deallocate(e, t + FIELD_D8, ARGUMENT);
    component_array_clear_and_deallocate(e, t + FIELD_CC, ARGUMENT_2);
    component_array_clear_and_deallocate(e, t + FIELD_C0, ARGUMENT_2);
    e.mem.set_u32(t + FIELD_40, RECORD_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_be30,
        crate::havok::operations::hk_aabb_tree_aabb_uint_clear(e, crate::word_as(t + FIELD_40))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_c010,
        crate::havok::components::hk_aabb_tree_aabb_uint_node_manager_destruct(
            e,
            crate::word_as((t + FIELD_40) + FIELD_1C)
        )
    );
    e.mem.set_u32(t, RECORD_3);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_34e0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_TRIANGLE_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3860,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_TRIANGLE_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_34e0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_VERTEX_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3860,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_VERTEX_POOL))
        )
    );
    e.mem.set_u32(t, RECORD_4);
}

// Typed from 00e21e00
pub fn hkgp_mesh_line_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010e_acf4;
    const ARGUMENT: u32 = 0x30;
    component_scalar_deleting_with_router(e, this, flags, RECORD, ARGUMENT)
}

// Typed from 00e21e30
pub fn hkgp_mesh_triangle_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010e_acf4;
    const ARGUMENT: u32 = 8;
    component_scalar_deleting_with_router(e, this, flags, RECORD, ARGUMENT)
}

// Typed from 00e22450
pub fn hk_gsk_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010e_adfc;
    component_scalar_deleting_with_operator_delete(e, this, flags, RECORD)
}

// Typed from 00e22500
pub fn hkgp_mesh_iconvex_overlap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010e_ad08;
    component_scalar_deleting_with_operator_delete(e, this, flags, RECORD)
}

// Typed from 00e22d50
pub fn hkgp_mesh_welding_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010c_d664;
    const ARGUMENT: u32 = 0x30;
    component_scalar_deleting_with_router(e, this, flags, RECORD, ARGUMENT)
}

// Typed from 00e22d80
pub fn hkgp_mesh_collide_shape_triangle_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010c_d664;
    const ARGUMENT: u32 = 0x14;
    component_scalar_deleting_with_router(e, this, flags, RECORD, ARGUMENT)
}

// Typed from 00e22db0
pub fn hkgp_mesh_nearest_feature_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010c_d664;
    const ARGUMENT: u32 = 0x60;
    component_scalar_deleting_with_router(e, this, flags, RECORD, ARGUMENT)
}

// Typed from 00e23800
pub fn hkgp_mesh_internals_simple_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const RECORD_2: u32 = 0x010c_d664;
    let t = this.addr();
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(t + FIELD_C);
    e.mem.set_u32(t + FIELD_8, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(t + FIELD_4);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(t + FIELD_4, 0);
    e.mem.set_u32(t + FIELD_C, RECORD);
    e.mem.set_u32(t, RECORD_2);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00e23af0
pub fn hkgpmesh_destruct(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 6;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const SLOT_2: u32 = 8;
    const ARGUMENT: u32 = 0xc;
    let t = this.addr();
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(t + FIELD_8);
    e.mem.set_u32(t + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(t);
        let bytes = (capacity & MASK) << SHIFT;
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + FIELD_8, RECORD);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT_2, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00e23b50
pub fn hkgp_abstract_mesh_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010e_af50;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    const MESH_VERTEX_POOL: u32 = 8;
    const RECORD_2: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let t = this.addr();
    e.mem.set_u32(t, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_34e0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_TRIANGLE_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3860,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_TRIANGLE_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_34e0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_VERTEX_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3860,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_VERTEX_POOL))
        )
    );
    e.mem.set_u32(t, RECORD_2);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e24760
pub fn hk_array_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let t = this.addr();
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(t + FIELD_C);
    e.mem.set_u32(t + FIELD_8, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(t + FIELD_4);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(t + FIELD_C, RECORD);
    e.mem.set_u32(t + FIELD_4, 0);
}

// Typed from 00e24de0
pub fn hkgp_abstract_mesh_triangulator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010e_b088;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    const MESH_VERTEX_POOL: u32 = 8;
    const RECORD_2: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let t = this.addr();
    e.mem.set_u32(t, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3a10,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0x488_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_TRIANGLE_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3d70,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0x488_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_TRIANGLE_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_39c0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0x288_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_VERTEX_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3cf0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0x288_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + MESH_VERTEX_POOL))
        )
    );
    e.mem.set_u32(t, RECORD_2);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e27400
pub fn hkgpmesh_destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_24C: u32 = 0x24c;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    let t = this.addr();
    if e.mem.u32(t + FIELD_24C) == 0 {
        return;
    }
    let allocator = component_allocator(e);
    let object = e.mem.u32(t + FIELD_24C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_5f00,
        crate::havok::mesh_pools::delete_edge_record_array(e, Ptr::<()>::new(object), 0u8)
    );
    let object = e.mem.u32(t + FIELD_24C);
    e.vcall(allocator, SLOT, &args![object, ARGUMENT]);
    e.mem.set_u32(t + FIELD_24C, 0);
}

// Typed from 00e27df0
pub fn hkgp_triangulator_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010e_b0e0;
    const FIELD_250: u32 = 0x250;
    const FIELD_48: u32 = 0x48;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 8;
    const SLOT: u32 = 0x10;
    const RECORD_2: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const RECORD_3: u32 = 0x010e_b088;
    const FIELD_28: u32 = 0x28;
    const FIELD_10: u32 = 0x10;
    const RECORD_4: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let t = this.addr();
    e.mem.set_u32(t, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_75d0,
        crate::havok::mesh_pools::triangulator_reset(e, this, 1u8)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3c70,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0x388_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_250))
        )
    );
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(t + FIELD_48);
    e.mem.set_u32(t + FIELD_44, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(t + FIELD_40);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(t + FIELD_40, 0);
    e.mem.set_u32(t + FIELD_48, RECORD_2);
    e.mem.set_u32(t + FIELD_8, RECORD_3);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3a10,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0x488_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_28))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3d70,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0x488_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_28))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_39c0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0x288_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_10))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3cf0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::destroys_a_0x288_pool(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_10))
        )
    );
    e.mem.set_u32(t + FIELD_8, RECORD_4);
    e.mem.set_u32(t, RECORD_4);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00e2e040
pub fn hk_memory_resource_handle_add_external_link(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let array = this.addr() + FIELD_10;
    component_array_grow_if_full(e, array, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    if slot != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a60,
            crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(slot))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a60,
            crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(slot + FIELD_4))
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(slot),
            crate::word_as(a)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(slot + FIELD_4),
            crate::word_as(b)
        )
    );
}

// Typed from 00e2ed00
pub fn hk_memory_resource_container_create_resource(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    object: u32,
    class: u32,
) -> Ptr {
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const SLOT_2: u32 = 0x14;
    const SLOT_3: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT_2: u32 = 4;
    const STRIDE: u32 = 4;
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let handle = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_e9e0,
        crate::havok::lifecycle::hk_memory_resource_handle_constructor(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    )
    .addr();
    e.vcall(handle, SLOT_2, &args![name]);
    e.vcall(handle, SLOT_3, &args![object, class]);
    e.call(0x00c9_0510, &args![handle]);
    let array = this.addr() + FIELD_10;
    component_array_grow_if_full(e, array, ARGUMENT_2);
    let size = e.mem.u32(array + FIELD_4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    if slot != 0 {
        e.call(0x00c9_0510, &args![handle]);
        e.mem.set_u32(slot, handle);
    }
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    e.call(0x00c9_05b0, &args![handle]);
    e.call(0x00c9_05b0, &args![handle]);
    Ptr::<()>::new(handle)
}

// Typed from 00e2fa60
pub fn hkawaveletcompressedanimation_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    out: u32,
) {
    const FIELD_64: u32 = 0x64;
    const FIELD_54: u32 = 0x54;
    const STRIDE: u32 = 4;
    const FIELD_5C: u32 = 0x5c;
    const MASK: u8 = 0xf;
    const MASK_2: u32 = 0xffff_fff0;
    const FIELD_8: u32 = 8;
    const FIELD_58: u32 = 0x58;
    const FIELD_60: u32 = 0x60;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 0xf;
    let t = this.addr();
    let data = e.mem.u32(t + FIELD_64);
    let table = e.mem.u32(t + FIELD_54).wrapping_add(data);
    let entry = table.wrapping_add(index.wrapping_mul(STRIDE));
    let address = e
        .mem
        .u32(t + FIELD_5C)
        .wrapping_add(data)
        .wrapping_add(e.mem.u32(entry));
    let misalignment = (address.to_le_bytes()[0]) & MASK;
    e.mem.set_u32(out, address & MASK_2);
    e.mem.set_u8(out + FIELD_8, misalignment);
    let last = e.mem.u32(t + FIELD_58).wrapping_sub(1);
    if index == last {
        let size = e.mem.u32(t + FIELD_60).wrapping_sub(e.mem.u32(entry));
        e.mem.set_u32(out + FIELD_4, size);
    } else {
        let size = e.mem.u32(entry + FIELD_4).wrapping_sub(e.mem.u32(entry));
        e.mem.set_u32(out + FIELD_4, size);
    }
    let size = e.mem.u32(out + FIELD_4);
    e.mem.set_u32(
        out + FIELD_4,
        u32::from(misalignment)
            .wrapping_add(size)
            .wrapping_add(STEP)
            & MASK_2,
    );
}

// Typed from 00e33dc0
#[allow(clippy::too_many_arguments)]
pub fn hka_spline_compressed_animation_read_nurbs_quaternion(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    const FIELD_40: u32 = 0x40;
    const STEP: u32 = 3;
    const MASK: u32 = 0xffff_fffc;
    let scale = engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_40));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_3960, crate::havok::spline_and_track_analysis::hkasplinecompressedanimation_vector::reads_an_animated_curve_a_static_element_or_the_identity(e,crate::word_as(cursor),crate::word_as(key),crate::word_as(scale),crate::word_as(engine_core::x87::x87_quiet(time)),crate::word_as(mask),crate::word_as(kind),crate::word_as(out)));
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, at.wrapping_add(STEP) & MASK);
}

// Typed from 00e39400
pub fn hkpvehicleinstance_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 4;
    component_free_array(e, this.addr() + FIELD_C, 1);
    component_free_array(e, this.addr(), ARGUMENT);
}

// Typed from 00e3b8f0
pub fn powered_chain_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const POWERED_CHAIN_VTABLE: u32 = 0x010e_b9d4;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const DONT_DEALLOCATE: u32 = 0x8000_0000;
    const DEFAULT_TAU: u32 = 0x0101_8180;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const DEFAULT_DAMPING: u32 = 0x010d_0c80;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const FIELD_38: u32 = 0x38;
    const DEFAULT_MAX_ERROR: u32 = 0x0101_e2bc;
    const FIELD_3C: u32 = 0x3c;
    let data = this.addr();
    e.mem.set_u16(data + FIELD_6, 1);
    e.mem.set_u32(data + FIELD_8, 0);
    e.mem.set_u32(data, POWERED_CHAIN_VTABLE);
    e.mem.set_u16(data + FIELD_C, 1);
    e.mem.set_u32(data + FIELD_18, 0);
    e.mem.set_u32(data + FIELD_1C, 0);
    e.mem.set_u32(data + FIELD_20, DONT_DEALLOCATE);
    component_copy_float_3(e, DEFAULT_TAU, data + FIELD_24);
    e.mem.set_f32(data + FIELD_28, 1.0f32);
    component_copy_float_3(e, DEFAULT_DAMPING, data + FIELD_2C);
    component_copy_float_3(e, DEFAULT_DAMPING, data + FIELD_34);
    e.mem.set_f32(data + FIELD_30, 1.0f32);
    e.mem.set_f32(data + FIELD_38, 1.0f32);
    component_copy_float_3(e, DEFAULT_MAX_ERROR, data + FIELD_3C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(data + FIELD_C),
            crate::word_as(data)
        )
    );
    this
}

// Typed from 00e3e760
pub fn hkxvertexbuffer_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_64: u32 = 0x64;
    const FIELD_60: u32 = 0x60;
    const FIELD_5C: u32 = 0x5c;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(base + FIELD_64);
    e.mem.set_u32(base + FIELD_60, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(base + FIELD_5C);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(base + FIELD_5C, 0);
    e.mem.set_u32(base + FIELD_64, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00df_d680,
        crate::havok::allocator_tables::hk_array_release_4(e, Ptr::<()>::new(base + FIELD_8))
    );
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e42610
pub fn hkp_vehicle_ray_cast_wheel_collide_get_phantoms(e: &mut Engine, this: Ptr, array: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let phantom = e.mem.u32(this.addr() + FIELD_10);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), phantom);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00e426f0
pub fn add_vehicle(e: &mut Engine, this: Ptr, vehicle: Ptr) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    e.call(0x00c9_0510, &args![vehicle]);
    let array = this.addr() + FIELD_8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), vehicle.addr());
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

// Typed from 00e44f30
#[allow(clippy::too_many_arguments)]
pub fn hkp_projectile_gun_on_update(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_4de0,
        crate::havok::allocator_tables::hkpprojectilegun_invoke_offset(
            e,
            this,
            engine_core::x87::x87_quiet(step)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_4e10,
        crate::havok::allocator_tables::hkpprojectilegun_clear_offset(e, this)
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_4ef0, crate::havok::path_and_plane_constraints::hkpprojectilegun_link::finished_projectiles_are_released_by_moving_the_last_into_their_place(e,crate::word_as(this)));
}

// Typed from 00e45460
pub fn hk_queue_hkp_rigid_body_p_set_capacity(e: &mut Engine, this: Ptr, capacity: i32) {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let queue = this.addr();
    let current = e.mem.i32(queue + FIELD_4);
    if current >= capacity {
        return;
    }
    let doubled = current.wrapping_add(current);
    let capacity = if doubled < capacity {
        capacity
    } else {
        doubled
    };
    let block = component_allocate_2(
        e,
        (u32::from_ne_bytes(capacity.to_ne_bytes())).wrapping_mul(STRIDE),
    );
    let old = e.mem.u32(queue);
    if old != 0 {
        let count = e.mem.u32(queue + FIELD_10);
        if count != 0 {
            let tail = e.mem.i32(queue + FIELD_C);
            let head = e.mem.i32(queue + FIELD_8);
            let from =
                old.wrapping_add((u32::from_ne_bytes(head.to_ne_bytes())).wrapping_mul(STRIDE));
            if tail > head {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(block),
                        crate::word_as(from),
                        crate::word_as(count.wrapping_mul(STRIDE))
                    )
                );
            } else {
                let first = (u32::from_ne_bytes(
                    e.mem.i32(queue + FIELD_4).wrapping_sub(head).to_ne_bytes(),
                ))
                .wrapping_mul(STRIDE);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(block),
                        crate::word_as(from),
                        crate::word_as(first)
                    )
                );
                let start = e.mem.u32(queue);
                let second = (u32::from_ne_bytes(tail.to_ne_bytes())).wrapping_mul(STRIDE);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(first.wrapping_add(block)),
                        crate::word_as(start),
                        crate::word_as(second)
                    )
                );
            }
        }
        e.mem.set_u32(queue + FIELD_8, 0);
        let count = e.mem.u32(queue + FIELD_10);
        e.mem.set_u32(queue + FIELD_C, count);
    }
    let old_capacity = e.mem.u32(queue + FIELD_4);
    if old_capacity != 0 {
        let data = e.mem.u32(queue);
        component_deallocate(e, data, old_capacity.wrapping_mul(STRIDE));
    }
    e.mem.set_u32(queue, block);
    e.mem
        .set_u32(queue + FIELD_4, u32::from_ne_bytes(capacity.to_ne_bytes()));
}

// Typed from 00e45910
#[allow(clippy::too_many_arguments)]
pub fn query_slot(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    first_object: u32,
    second_object: u32,
    first_argument: u32,
    second_argument: u32,
) -> u32 {
    const SLOT: u32 = 0x10;
    const STEP: u32 = 0xc;
    let layers = e.vcall(first_object, SLOT, &args![first_argument]).u32();
    let against = e.vcall(second_object, SLOT, &args![second_argument]).u32();
    engine_core::typed_call!(
        super::FAMILY,
        0x00e4_55f0,
        super::vehicle_meshes::get_step(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP)),
            out,
            layers,
            against
        )
    );
    out
}

// Typed from 00e46f20
pub fn hkpballgun_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const BALL_GUN_VTABLE: u32 = 0x010e_c174;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 0x14;
    const QUEUE: u32 = 0x50;
    const MAX_BULLETS: u32 = 0x30;
    let gun = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_66a0,
        crate::havok::methods::hk_string_ptr_construct(
            e,
            crate::word_as(this),
            crate::word_as(flag)
        )
    );
    e.mem.set_u32(gun, BALL_GUN_VTABLE);
    if flag != 0 {
        e.mem.set_u8(gun + FIELD_8, 1);
        let block = component_allocate_2(e, ARGUMENT);
        let queue = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_6e80,
                super::vehicle_meshes::clear_count_2(e, Ptr::new(block))
            )
        } else {
            0u32
        };
        e.mem.set_u32(gun + QUEUE, queue);
        let capacity = e.mem.u32(gun + MAX_BULLETS);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e4_5460,
            crate::havok::components::hk_queue_hkp_rigid_body_p_set_capacity(
                e,
                crate::word_as(queue),
                crate::word_as(capacity)
            )
        );
    }
    this
}

// Typed from 00e47390
pub fn queue_release_storage(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    let queue = this.addr();
    let capacity = e.mem.u32(queue + FIELD_4);
    if capacity != 0 {
        let data = e.mem.u32(queue);
        component_deallocate(e, data, capacity.wrapping_mul(STRIDE));
    }
}

// Typed from 00e48550
pub fn get_step_2(e: &mut Engine, this: Ptr, out: u32, index: i32, _unused_3: u32) -> u32 {
    const STEP: u32 = 0x14;
    const SHIFT: i32 = 5;
    const STRIDE: i32 = 4;
    let holder = e.mem.u32(this.addr().wrapping_add(STEP));
    let data = e.mem.u32(holder);
    let word_address = data.wrapping_add(u32::from_ne_bytes(
        ((index >> SHIFT).wrapping_mul(STRIDE)).to_ne_bytes(),
    ));
    let word = e.mem.u32(word_address);
    let bit = word.wrapping_shr(u32::from_ne_bytes(index.to_ne_bytes()));
    e.mem.set_u8(out, (!(bit.to_le_bytes()[0])) & 1);
    out
}

// Typed from 00e48740
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0x14;
    const STEP_3: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const STEP_4: u32 = 8;
    const RECORD_2: u32 = 0x010e_8894;
    const RECORD_3: u32 = 0x0102_e388;
    let this = this.addr();
    component_set_working_vtables(e, this);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP));
    let flags = e.mem.u32(this.wrapping_add(STEP_2));
    e.mem.set_u32(this.wrapping_add(STEP), 0);
    if (i32::from_ne_bytes(flags.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(this.wrapping_add(STEP_3));
        e.vcall(
            allocator,
            SLOT,
            &args![data, (flags & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(this.wrapping_add(STEP_3), 0);
    e.mem.set_u32(this.wrapping_add(STEP_2), RECORD);
    e.mem.set_u32(this.wrapping_add(STEP_4), RECORD_2);
    e.mem.set_u32(this, RECORD_3);
}

// Typed from 00e49fe0
pub fn hk_array_construct(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x30;
    const STEP_2: u32 = 0x34;
    const STEP_3: u32 = 0x38;
    const RECORD: u32 = 0x8000_0000;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_fba0,
        crate::havok::lifecycle::construct_2(e, crate::word_as(this))
    );
    component_store_array_vtables(e, this);
    e.mem.set_u32(this.wrapping_add(STEP), 0);
    e.mem.set_u32(this.wrapping_add(STEP_2), 0);
    e.mem.set_u32(this.wrapping_add(STEP_3), RECORD);
    this
}

// Typed from 00e52fe0
pub fn initialize(e: &mut Engine, bytes: Ptr) {
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 2;
    let base = bytes.addr();
    component_swap_byte_pair(e, base, 0, ARGUMENT);
    component_swap_byte_pair(e, base, 1, ARGUMENT_2);
}

// Typed from 00e53000
pub fn initialize_2(e: &mut Engine, bytes: Ptr) {
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 5;
    let base = bytes.addr();
    component_swap_byte_pair(e, base, 0, 1);
    component_swap_byte_pair(e, base, ARGUMENT, ARGUMENT_2);
    component_swap_byte_pair(e, base, ARGUMENT_3, ARGUMENT_4);
}

// Typed from 00e53030
pub fn initialize_3(e: &mut Engine, bytes: Ptr) {
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 7;
    const ARGUMENT_5: u32 = 5;
    const ARGUMENT_6: u32 = 6;
    const ARGUMENT_7: u32 = 8;
    const ARGUMENT_8: u32 = 0xb;
    const ARGUMENT_9: u32 = 9;
    const ARGUMENT_10: u32 = 0xa;
    let base = bytes.addr();
    component_swap_byte_pair(e, base, 0, ARGUMENT);
    component_swap_byte_pair(e, base, 1, ARGUMENT_2);
    component_swap_byte_pair(e, base, ARGUMENT_3, ARGUMENT_4);
    component_swap_byte_pair(e, base, ARGUMENT_5, ARGUMENT_6);
    component_swap_byte_pair(e, base, ARGUMENT_7, ARGUMENT_8);
    component_swap_byte_pair(e, base, ARGUMENT_9, ARGUMENT_10);
}

// Typed from 00e53580
pub fn get_stride(e: &mut Engine, this: Ptr, index: i32) -> f32 {
    const STRIDE: u32 = 4;
    let bits = e.mem.u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    );
    f32::from_bits(engine_core::x87::x87_quiet_bits(bits))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_72a0, bhkworld_update_sp_world_object(Ptr, Ptr)),
        entry!(0x00c6_8e30, bhk_world_set_debug_object_color(Ptr, Ptr, u32)),
        entry!(0x00c6_b910, bhknicollisionobject_construct(Ptr) -> Ptr),
        entry!(0x00c6_b950, bhknicollisionobject_construct_2(Ptr, Ptr) -> Ptr),
        entry!(0x00c6_c290, bhknicollisionobject_destruct(Ptr)),
        entry!(0x00c7_4820, initialize_offset(u32, u32, u32)),
        entry!(0x00c7_4870, set_stride(u32, u32, f32)),
        entry!(0x00c7_4890, set_stride_2(u32, u32, u32)),
        entry!(0x00c7_48d0, initialize_stride(u32, u32, f32, f32)),
        entry!(0x00c7_5cc0, bhkragdollcontroller_destruct(Ptr)),
        entry!(
            0x00c7_5ce0,
            bhkragdollcontroller_update_in_order(u32, Ptr, u32, u32)
        ),
        entry!(0x00c7_5d90, bhkragdollcontroller_destruct_2(Ptr)),
        entry!(0x00c7_5e00, bhkragdollcontroller_destruct_3(Ptr)),
        entry!(
            0x00c7_5e20,
            bhkragdollcontroller_update_in_order_2(u32, Ptr, u32, u32)
        ),
        entry!(0x00c7_5ed0, bhkragdollcontroller_destruct_4(Ptr)),
        entry!(0x00c7_5f80, bhkragdollcontroller_destruct_5(Ptr)),
        entry!(0x00c7_5fa0, bhkragdollcontroller_destruct_6(Ptr)),
        entry!(0x00c7_6030, bhkragdollcontroller_destruct_7(Ptr, u32) -> Ptr),
        entry!(0x00c7_6070, bhkragdollcontroller_destruct_8(Ptr, u32) -> Ptr),
        entry!(0x00c7_60b0, bhkragdollcontroller_destruct_9(Ptr, u32) -> Ptr),
        entry!(0x00c7_6220, bhkragdollcontroller_get_offset(Ptr, u32) -> u32),
        entry!(0x00c7_62f0, bhkragdollcontroller_get_offset_2(Ptr) -> u32),
        entry!(0x00c7_b0b0, bhkragdollcontroller_update_argument(Ptr)),
        entry!(0x00c7_b0f0, bhkragdollcontroller_update_argument_2(Ptr)),
        entry!(0x00c7_bf10, bhkragdollcontroller_update_argument_3(Ptr)),
        entry!(0x00c7_bf50, bhkragdollcontroller_update_argument_4(Ptr)),
        entry!(0x00c7_bf90, bhkragdollcontroller_update_argument_5(Ptr)),
        entry!(0x00c7_c030, bhkragdollcontroller_update_offset(Ptr)),
        entry!(0x00c7_c2b0, bhkragdollcontroller_destruct_10(Ptr)),
        entry!(0x00c7_d480, bhkragdollcontroller_destruct_11(Ptr)),
        entry!(0x00c7_d520, bhkragdollcontroller_destruct_12(Ptr)),
        entry!(0x00c8_4e20, bhk_shape_copy_cinfo(Ptr, Ptr)),
        entry!(0x00c8_d170, bhk_rigid_body_set_position(Ptr, Ptr)),
        entry!(0x00c8_d1a0, bhk_rigid_body_set_rotation(Ptr, Ptr)),
        entry!(0x00c8_f510, bhk_rigid_body_cinfo_construct(Ptr) -> Ptr),
        entry!(0x00c9_04e0, hkreferencedobject_initialize_globals()),
        entry!(0x00c9_12e0, register_world_helpers(Ptr, Ptr)),
        entry!(0x00c9_29e0, hkpworld_initialize(Ptr) -> Ptr),
        entry!(0x00c9_83b0, hkp_world_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00c9_9ce0,
            hkdebugdisplay_update_enter_critical_section(Ptr, u32)
        ),
        entry!(
            0x00c9_c400,
            hkp_entity_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00c9_d100, hkp_motion_construct(Ptr, u32)),
        entry!(0x00c9_d130, hkpentity_construct(Ptr, u32)),
        entry!(0x00c9_d190, hkpentity_construct_2(Ptr, u32)),
        entry!(0x00c9_d1c0, hkpentity_construct_3(Ptr, u32)),
        entry!(0x00c9_d1f0, hkpentity_construct_4(Ptr, u32)),
        entry!(0x00c9_d220, hkpentity_construct_5(Ptr, u32)),
        entry!(0x00c9_d3b0, hkp_world_object_destruct(Ptr)),
        entry!(0x00ca_4780, get_m_entries(Ptr, u32) -> u32),
        entry!(0x00ca_a1c0, bhklimitedhingeconstraint_construct() -> u32),
        entry!(0x00ca_ba90, hkp_all_cd_point_collector_add_root_cd_point(Ptr, Ptr) -> u32),
        entry!(0x00ca_bb00, hk_color_rgb_from_chars(u32, u32, u32, u32) -> u32),
        entry!(
            0x00ca_da30,
            hkp_character_proxy_add_character_proxy_listener(Ptr, Ptr)
        ),
        entry!(0x00cb_0aa0, str_dup(Ptr) -> Ptr),
        entry!(0x00cb_0ad0, str_ndup(i32, Ptr) -> Ptr),
        entry!(0x00cb_0b10, assign(i32, Ptr, Ptr)),
        entry!(0x00cb_11b0, hkstring_initialize(Ptr, i32, u32) -> Ptr),
        entry!(0x00cb_1980, hk_map_base_u32_get(Ptr, u32, Ptr) -> u32),
        entry!(0x00cb_3860, bhkrigidbodyt_construct(Ptr) -> Ptr),
        entry!(0x00cb_3ca0, hkp_world_operation_util_add_constraint_immediately(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cb_99a0, bhkragdolltemplate_construct(Ptr, u32) -> Ptr),
        entry!(0x00cb_9a10, bhkragdolltemplate_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00cb_9a90, bhkragdolltemplate_construct_3(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00cb_9b30, bhkragdolltemplate_construct_4(Ptr, u32) -> Ptr),
        entry!(0x00cb_9b80, bhkragdolltemplate_construct_5(Ptr, u32) -> Ptr),
        entry!(0x00cb_9c30, bhkragdolltemplate_construct_6(Ptr) -> Ptr),
        entry!(0x00cb_9c50, bhkragdolltemplate_construct_7(Ptr) -> Ptr),
        entry!(0x00cb_b0c0, bhkragdolltemplate_query_operator_new() -> Ptr),
        entry!(0x00cb_b8b0, hkp_mouse_spring_action_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00cb_f280, hk_memory_allocator_buf_realloc(Ptr, Ptr, i32, Ptr) -> u32),
        entry!(0x00cc_0500, hk_ostream_constructor(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00cc_0550, hk_ostream_construct(Ptr, u32) -> Ptr),
        entry!(0x00cc_0630, hk_ostream_constructor_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_0690, hk_memory_track_stream_writer_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00cc_06f0, hk_array_stream_writer_constructor(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cc_0780, hk_array_stream_writer_destructor(Ptr)),
        entry!(
            0x00cc_1160,
            hkp_world_agent_util_remove_agent_and_its_toi_events(Ptr)
        ),
        entry!(0x00cc_6030, hk_ragdoll_limits_constraint_cinfo_create_data(Ptr) -> u32),
        entry!(0x00cc_6720, hk_ragdoll_constraint_cinfo_create_data(Ptr) -> u32),
        entry!(0x00cc_7590, bhkprismaticconstraint_construct(Ptr) -> Ptr),
        entry!(0x00cd_12e0, hkvisualdebugger_update_array_reserve_more(Ptr, u32) -> u32),
        entry!(0x00cd_13c0, hkvisualdebugger_update_offset(Ptr, u32, u32)),
        entry!(0x00cd_f560, construct(Ptr, u32) -> Ptr),
        entry!(
            0x00ce_5f90,
            hka_skeleton_mapper_utils_compute_chain_mapping(u32, Ptr, i16, Ptr, i16, Ptr, f32, f32)
        ),
        entry!(
            0x00cf_2b50,
            hkp_aabb_phantom_add_overlapping_collidable(Ptr, u32)
        ),
        entry!(0x00cf_2bf0, hkp_aabb_phantom_destruct(Ptr) -> u32),
        entry!(0x00cf_2c50, hkp_aabb_phantom_deallocate_internal_arrays(Ptr) -> u32),
        entry!(0x00cf_4e30, hkp_binary_action_get_entities(Ptr, Ptr)),
        entry!(0x00cf_4eb0, hkp_constraint_chain_instance_action_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00cf_5070, hkp_list_shape_get_offset(Ptr, u32, u32) -> u32),
        entry!(
            0x00cf_6080,
            hk_statistics_collector_util_add_array_data(u32, u32, i32, i32, i32, u32)
        ),
        entry!(0x00cf_75f0, destruct(Ptr)),
        entry!(0x00cf_b1f0, update_offset(Ptr, u32, u32, u32)),
        entry!(0x00cf_d3f0, hkp_simple_constraint_contact_mgr_get_contact_point(Ptr, u16) -> u32),
        entry!(0x00d0_4450, hkjobqueue_update_offset(Ptr, u32)),
        entry!(
            0x00d0_4990,
            hk_job_queue_release_one_waiting_thread(Ptr, i32, Ptr)
        ),
        entry!(
            0x00d0_4a20,
            hkjobqueue_update_array_reserve_more(Ptr, u32, u8, u32)
        ),
        entry!(0x00d0_56a0, hkjobqueue_invoke_offset(Ptr)),
        entry!(0x00d0_56d0, hkjobqueue_update_mem_copy(Ptr, i32)),
        entry!(0x00d0_64a0, physics_system_add_rigid_body(Ptr, u32)),
        entry!(0x00d0_64f0, physics_system_add_phantom(Ptr, u32)),
        entry!(0x00d0_6540, physics_system_add_constraint(Ptr, u32)),
        entry!(0x00d0_6590, physics_system_add_action(Ptr, u32)),
        entry!(0x00d0_6640, physics_system_destruct(Ptr)),
        entry!(0x00d0_6c30, update_in_order(Ptr, u32, u32)),
        entry!(
            0x00d0_6fb0,
            hk_statistics_collector_add_normal_chunk(Ptr, u32, u32, i32, u32)
        ),
        entry!(0x00d0_7470, hkp_simulation_island_add_action(Ptr, Ptr)),
        entry!(
            0x00d0_7cf0,
            hkp_phantom_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00d0_7da0, hkpphantom_update_array_reserve_more(Ptr, u32)),
        entry!(
            0x00d0_7de0,
            hkp_phantom_add_phantom_overlap_listener(Ptr, u32)
        ),
        entry!(0x00d0_7e20, hkp_phantom_deallocate_internal_arrays(Ptr)),
        entry!(0x00d0_8130, hkp_phantom_destruct(Ptr)),
        entry!(0x00d0_8330, delete_post_simulation_listener(Ptr, u8) -> Ptr),
        entry!(0x00d0_8350, delete_kd_tree_cast_collector(Ptr, u8) -> Ptr),
        entry!(0x00d0_8c90, push_back_to_active_list(Ptr, u32)),
        entry!(0x00d0_a130, delete_aabb_query_collector(Ptr, u8) -> Ptr),
        entry!(0x00d0_a150, delete_aabb16_query_collector(Ptr, u8) -> Ptr),
        entry!(0x00d0_a170, delete_kd_tree_raycaster(Ptr, u8) -> Ptr),
        entry!(0x00d0_b040, update_world_call_first(Ptr)),
        entry!(0x00d0_b0d0, hk_array_destruct(Ptr)),
        entry!(0x00d0_b1e0, destruct_2(Ptr, u8) -> Ptr),
        entry!(0x00d0_d0d0, hkp_continuous_simulation_destroy(Ptr)),
        entry!(0x00d1_0730, hkp_continuous_simulation_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00d1_0800, update_add_agent(Ptr, Ptr)),
        entry!(0x00d1_ba90, hkgp_mesh_prism_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d1_bab0, hkgp_mesh_internals_triangle_overlap_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d1_f780, hkp_simple_shape_phantom_destructor(Ptr)),
        entry!(
            0x00d1_f960,
            hkp_simple_shape_phantom_deallocate_internal_arrays(Ptr)
        ),
        entry!(0x00d2_6760, destruct_3(Ptr)),
        entry!(0x00d2_67c0, destruct_4(Ptr, u32)),
        entry!(0x00d2_b2f0, get_entities(Ptr, Ptr)),
        entry!(0x00d2_b600, hk_default_error_section_begin(Ptr, u32, u32)),
        entry!(0x00d2_df50, hkp_bv_tree_stream_agent_update_argument(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00d2_e680, hkpbvtreestreamagent_install_table_and_call(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00d2_eae0, hkp_bv_tree_stream_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d3_2110, hkpheightfieldagent_update_argument(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00d3_2190, hkpheightfieldagent_install_table_and_call(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00d3_6b70, hkplistagent_update_argument(u32, u32, Ptr, u32) -> u32),
        entry!(0x00d3_6be0, hkplistagent_install_table_and_call(u32, u32, Ptr, u32) -> u32),
        entry!(0x00d3_7740, hkpmultirayconvexagent_update_argument(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00d3_7780, hkpmultirayconvexagent_install_table_and_call(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00d3_7d30, hkp_multi_ray_convex_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d4_4280, update_argument(u32, u32, u32, u32) -> u32),
        entry!(0x00d4_42c0, install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d4_4cc0, hkpmultisphereagent_update_argument(u32, u32, u32, u32) -> u32),
        entry!(0x00d4_4d00, hkpmultisphereagent_install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d4_5480, hkpbvagent_update_argument(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00d4_5f30, hkpbvagent_install_table_and_call(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00d4_6be0, destroy_memory_track(Ptr)),
        entry!(0x00d4_6c30, destroy_array_stream_writer(Ptr)),
        entry!(0x00d4_7b30, delete_dynamic_class_name_registry(Ptr, u8) -> Ptr),
        entry!(0x00d4_7b70, delete_type_info_registry(Ptr, u8) -> Ptr),
        entry!(
            0x00d4_7c60,
            hk_vtable_class_registry_register_vtable(Ptr, u32, u32)
        ),
        entry!(0x00d4_7c90, hk_command_router_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(
            0x00d4_7d70,
            hk_default_builtin_type_registry_reinitialize(Ptr)
        ),
        entry!(0x00d5_1e50, update_argument_2(Ptr)),
        entry!(0x00d5_1ea0, update_argument_3(Ptr)),
        entry!(0x00d5_2ba0, update_step(Ptr)),
        entry!(0x00d5_2be0, update_argument_4(Ptr, u32, u32)),
        entry!(0x00d5_2ca0, update_in_order_2(Ptr)),
        entry!(0x00d5_9870, hkpconvexverticesshape_destruct(Ptr)),
        entry!(0x00d5_e180, set_slot(Ptr, Ptr)),
        entry!(0x00d5_e2f0, get_offset(Ptr, u32, u32) -> u32),
        entry!(0x00d5_f2d0, hk_leak_detect_allocator_buf_realloc(Ptr, u32, i32, Ptr) -> u32),
        entry!(0x00d5_fc40, hk_free_list_allocator_can_alloc_total(Ptr, u32) -> bool),
        entry!(0x00d6_0bb0, hk_process_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d6_0bd0, hk_process_handler_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d6_1df0, hkstringbuf_query_str_len(Ptr, Ptr) -> Ptr),
        entry!(
            0x00d6_1f30,
            hk_string_buf_invoke_string_clear(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00d6_2650, invoke_add_listener(Ptr, Ptr)),
        entry!(0x00d6_2680, invoke_remove_listener(Ptr, Ptr)),
        entry!(0x00d6_2f20, update_argument_5(Ptr) -> u32),
        entry!(0x00d6_2f60, update_argument_6(Ptr) -> u32),
        entry!(
            0x00d6_49f0,
            invoke_world_add_post_simulation_listener(Ptr, Ptr)
        ),
        entry!(
            0x00d6_4a20,
            invoke_world_remove_post_simulation_listener(Ptr, Ptr)
        ),
        entry!(0x00d6_7b90, invoke_in_order(Ptr, u32)),
        entry!(0x00d6_7bc0, invoke_in_order_2(Ptr, u32)),
        entry!(
            0x00d6_a220,
            hkp_midphase_viewer_invoke_add_listener(Ptr, Ptr)
        ),
        entry!(0x00d6_a250, invoke_remove_listener_2(Ptr, Ptr)),
        entry!(0x00d7_4d40, hkgp_convex_hull_build_config_build_config(Ptr) -> Ptr),
        entry!(0x00d7_4d90, hkgpconvexhull_construct(Ptr) -> Ptr),
        entry!(0x00d7_52c0, hkgpconvexhull_get_step(Ptr, u32) -> u32),
        entry!(0x00d8_7430, hk_cached_hash_map_get_key(Ptr, i32) -> u32),
        entry!(0x00d8_7440, hk_cached_hash_map_get_value(Ptr, i32) -> u32),
        entry!(0x00d8_7790, hk_cached_hash_map_hk_cached_hash_map(Ptr, u32) -> Ptr),
        entry!(0x00d8_77d0, hk_cached_hash_map_dtor(Ptr)),
        entry!(0x00d9_2200, get_slot(u32, Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00d9_2740, hkp_simple_contact_constraint_atom_util_optimize_capacity(Ptr, i32, Ptr) -> Ptr),
        entry!(0x00d9_bef0, hkaabbtree_update_array_reserve_more(Ptr, u16)),
        entry!(
            0x00d9_c010,
            hk_aabb_tree_aabb_uint_node_manager_destruct(Ptr)
        ),
        entry!(0x00d9_c090, hkaabbtree_destruct(Ptr)),
        entry!(0x00d9_c2e0, hk_aabb_tree_aabb_uint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00d9_c320, hk_aabb_tree_aabb16_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00d9_d800,
            hk_kd_tree_building_utils_allocate_buffers(Ptr, i32)
        ),
        entry!(
            0x00d9_d840,
            hk_kd_tree_building_utils_deallocate_buffers(Ptr, i32)
        ),
        entry!(0x00d9_e010, hkp_collidable_mediator_get_primitive_id(Ptr, u32) -> u32),
        entry!(0x00db_7960, hk_array_install_table_and_call() -> u32),
        entry!(0x00db_79c0, install_table_and_call_2() -> u32),
        entry!(0x00db_7a20, construct_2() -> u32),
        entry!(0x00db_7cf0, get_offset_2(u32, u32, u32) -> u32),
        entry!(0x00db_7d00, hkversionpatchmanager_query_string_map_get_with_default(Ptr, u32) -> u32),
        entry!(0x00db_85e0, hk_version_patch_manager_destructor(Ptr)),
        entry!(0x00db_a3d0, hk_serialize_multi_map_u64_destructor(Ptr)),
        entry!(0x00db_a430, hk_serialize_multi_map_char_ptr_destructor(Ptr)),
        entry!(0x00db_a490, hkversionpatchmanager_release(Ptr)),
        entry!(0x00db_a5d0, hk_serialize_deprecated_load_old_packfile(u32, u32, u32, u32) -> u32),
        entry!(0x00db_a5f0, hk_serialize_deprecated_load_old_packfile_on_heap(u32, u32, u32, u32) -> u32),
        entry!(
            0x00db_b490,
            hk_data_world_native_set_class_registry(Ptr, u32)
        ),
        entry!(0x00db_b520, hk_data_world_native_find_class(Ptr, u32) -> Ptr),
        entry!(0x00db_b5a0, hk_data_world_native_find_object(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_b620, hk_data_world_native_get_contents(Ptr, Ptr) -> Ptr),
        entry!(0x00db_bc50, hk_data_array_native_as_vec(Ptr, u32) -> u32),
        entry!(0x00db_bd90, hk_data_array_native_as_array(Ptr, u32) -> Ptr),
        entry!(0x00db_be50, hk_data_ref_counted_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00db_c0c0, hk_data_array_native_swizzle_object_member(Ptr, u32) -> Ptr),
        entry!(0x00db_da80, hkp_packfile_writer_add_import(Ptr, u32, u32)),
        entry!(0x00db_dae0, hkp_packfile_writer_add_export(Ptr, u32, u32)),
        entry!(
            0x00db_df00,
            hkp_packfile_writer_set_section_for_pointer(Ptr, u32, u32)
        ),
        entry!(0x00db_e710, hk_serialize_multi_map_u64_get_free_index(Ptr) -> i32),
        entry!(0x00dc_0380, hkbinarytagfilewriter_listener_cache(Ptr, Ptr) -> Ptr),
        entry!(0x00dc_0460, writer_destructor(Ptr)),
        entry!(0x00dc_0500, writer_constructor(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00dc_3ce0, hk_packfile_data_add_chunk(Ptr, u32, u32, u32)),
        entry!(0x00dc_43a0, copier_destructor(Ptr)),
        entry!(0x00dc_4f20, copier_constructor(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00dc_7cc0,
            hk_data_world_dict_set_class_parent(Ptr, u32, u32)
        ),
        entry!(0x00dc_8030, hk_data_world_dict_construct(Ptr) -> Ptr),
        entry!(0x00dc_8cd0, array_of_tuples_implementation_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00dc_8d20, hk_version_patch_manager_uid_from_class_version_cache(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00dc_9ec0,
            hk_serialize_multi_map_char_ptr_insert(Ptr, u32, Ptr)
        ),
        entry!(
            0x00dc_9f20,
            hk_data_class_dict_add_member(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00dc_a2d0,
            int_array_implementation_set_int64(u32, i32, u32, u32)
        ),
        entry!(
            0x00dc_a670,
            cstring_array_implementation_set_string(u32, i32, u32)
        ),
        entry!(0x00dc_e8f0, entity_selector_listed_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(
            0x00dc_ec70,
            hkpphysicssystemwithcontacts_update_add_reference(Ptr, u32)
        ),
        entry!(0x00dd_0530, hk_string_ptr_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00dd_4bd0, hkpmoppcompiler_initialize(Ptr, u32)),
        entry!(0x00dd_6ec0, update_offset_2(u32)),
        entry!(0x00dd_83c0, hklargeblockallocator_get_offset(Ptr, u32) -> u32),
        entry!(0x00dd_8b60, hklargeblockallocator_get_offset_2(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00dd_9240, query_enter_critical_section(u32, u32) -> u32),
        entry!(
            0x00dd_ac60,
            hk_display_serialize_i_stream_read_quad_vector4(Ptr, Ptr)
        ),
        entry!(0x00dd_eff0, hk_monitor_stream_analyzer_node_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00dd_f240, hk_stream_statistics_collector_dtor(Ptr)),
        entry!(0x00dd_f640, hk_stream_statistics_collector_pop_dir(Ptr)),
        entry!(0x00de_10e0, hkp_user_convex_radius_builder_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00de_48a0, initialize_step(Ptr, Ptr) -> Ptr),
        entry!(0x00de_48c0, initialize_step_2(Ptr, Ptr) -> Ptr),
        entry!(0x00de_4920, initialize_step_3(Ptr, Ptr) -> Ptr),
        entry!(0x00de_5300, initialize_step_4(Ptr, Ptr) -> Ptr),
        entry!(0x00de_5320, initialize_step_5(Ptr, Ptr) -> Ptr),
        entry!(0x00df_32a0, hkkdtreebuilder_initialize_stride(u32, u32)),
        entry!(0x00df_6690, hk_simple_localframe_get_child_frame(Ptr, i32) -> u32),
        entry!(0x00df_7a60, interlocked_exchange_add_query_interlocked_exchange_add(Ptr) -> u32),
        entry!(0x00df_9840, interlocked_exchange_add_query_interlocked_exchange_add_2(Ptr) -> u32),
        entry!(0x00df_b7e0, hka_wavelet_compressed_animation_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_bf70, hkpvehicledefaultsuspensionclass_destruct(Ptr)),
        entry!(0x00df_c150, hkpvehicledataclass_destruct(Ptr)),
        entry!(0x00df_db90, hkx_sparsely_animated_int_destructor(Ptr)),
        entry!(0x00df_dcb0, hkx_sparsely_animated_enum_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(
            0x00df_ed30,
            hkpvehicledefaulttransmissionclass_destruct(Ptr)
        ),
        entry!(0x00df_f640, hkp_display_binding_data_rigid_body_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_1a50, hkxsparselyanimatedboolclass_clear(Ptr)),
        entry!(0x00e0_1ef0, hkx_mesh_user_channel_info_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_22d0, hkx_material_effect_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_23c0, hkxindexbufferclass_destruct(Ptr)),
        entry!(0x00e0_28e0, hk_relocation_info_destructor(Ptr)),
        entry!(0x00e0_2c70, hk_platform_object_writer_destruct(Ptr)),
        entry!(0x00e0_2e70, hk_offset_only_stream_writer_write(Ptr, Ptr, u32) -> u32),
        entry!(0x00e0_30c0, get_step(u32, Ptr) -> u32),
        entry!(0x00e0_3e20, save_cstring(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00e0_4cc0, update_constraint_instance300(u32, u32)),
        entry!(0x00e0_4eb0, hkobjectresource_update_argument(Ptr, Ptr)),
        entry!(0x00e0_4ee0, hkobjectresource_update_argument_2(Ptr, Ptr)),
        entry!(0x00e0_5110, hkp_packfile_data_set_name(Ptr, u32)),
        entry!(
            0x00e0_5e20,
            hkpsavecontactpointsendianutil_update_swap_four_dwords(Ptr)
        ),
        entry!(0x00e1_1480, hkgp_mesh_iconvex_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e1_8a50, hkgp_mesh_destructor(Ptr)),
        entry!(0x00e2_1e00, hkgp_mesh_line_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_1e30, hkgp_mesh_triangle_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_2450, hk_gsk_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_2500, hkgp_mesh_iconvex_overlap_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_2d50, hkgp_mesh_welding_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_2d80, hkgp_mesh_collide_shape_triangle_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_2db0, hkgp_mesh_nearest_feature_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_3800, hkgp_mesh_internals_simple_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_3af0, hkgpmesh_destruct(Ptr, u8) -> Ptr),
        entry!(0x00e2_3b50, hkgp_abstract_mesh_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_4760, hk_array_update_offset(Ptr)),
        entry!(0x00e2_4de0, hkgp_abstract_mesh_triangulator_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_7400, hkgpmesh_destruct_2(Ptr)),
        entry!(0x00e2_7df0, hkgp_triangulator_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(
            0x00e2_e040,
            hk_memory_resource_handle_add_external_link(Ptr, u32, u32)
        ),
        entry!(0x00e2_ed00, hk_memory_resource_container_create_resource(Ptr, u32, u32, u32) -> Ptr),
        entry!(
            0x00e2_fa60,
            hkawaveletcompressedanimation_initialize_offset(Ptr, u32, u32)
        ),
        entry!(
            0x00e3_3dc0,
            hka_spline_compressed_animation_read_nurbs_quaternion(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ),
        entry!(0x00e3_9400, hkpvehicleinstance_destruct(Ptr)),
        entry!(0x00e3_b8f0, powered_chain_construct(Ptr) -> Ptr),
        entry!(0x00e3_e760, hkxvertexbuffer_destruct(Ptr)),
        entry!(
            0x00e4_2610,
            hkp_vehicle_ray_cast_wheel_collide_get_phantoms(Ptr, u32)
        ),
        entry!(0x00e4_26f0, add_vehicle(Ptr, Ptr)),
        entry!(
            0x00e4_4f30,
            hkp_projectile_gun_on_update(Ptr, f32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e4_5460,
            hk_queue_hkp_rigid_body_p_set_capacity(Ptr, i32)
        ),
        entry!(0x00e4_5910, query_slot(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_6f20, hkpballgun_construct(Ptr, u32) -> Ptr),
        entry!(0x00e4_7390, queue_release_storage(Ptr)),
        entry!(0x00e4_8550, get_step_2(Ptr, u32, i32, u32) -> u32),
        entry!(0x00e4_8740, destruct_5(Ptr)),
        entry!(0x00e4_9fe0, hk_array_construct(Ptr) -> u32),
        entry!(0x00e5_2fe0, initialize(Ptr)),
        entry!(0x00e5_3000, initialize_2(Ptr)),
        entry!(0x00e5_3030, initialize_3(Ptr)),
        entry!(0x00e5_3580, get_stride(Ptr, i32) -> f32),
    ]
}
