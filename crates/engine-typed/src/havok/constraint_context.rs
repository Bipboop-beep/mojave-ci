use super::components::{
    component_allocate_agent, component_allocator, component_construct_cinfo,
    component_copy_through_x87, component_increment, component_push_command,
    component_push_word_with, component_release_array_2, component_release_reference,
};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_havok_allocate(e: &mut Engine, size: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

pub(super) fn component_create_cinfo_block(
    e: &mut Engine,
    this: Ptr,
    created: u32,
    size: u32,
    vtable: u32,
) -> u32 {
    const FIELD_C: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let (word, saved) = super::actions::enter_scope(e);
    let object = this.addr();
    let missing = e.mem.u32(object + FIELD_C) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, size]).u32();
        let cinfo = if block != 0 {
            e.mem.set_u32(block + FIELD_8, 1);
            e.mem.set_u32(block + FIELD_C, 0);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block, vtable);
            e.mem.set_u32(block + FIELD_4, 0);
            block + FIELD_4
        } else {
            0u32
        };
        e.mem.set_u32(object + FIELD_C, cinfo);
        if e.mem.u32(object + FIELD_8) != 0 {
            let start = if cinfo == 0 { 0u32 } else { cinfo - STEP };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(start)
                )
            );
        }
    }
    let result = e.mem.u32(object + FIELD_C);
    e.mem.set_u32(word, saved);
    result
}

pub(super) fn component_construct_in_place_7(e: &mut Engine, object: u32) {
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const FIELD_C: u32 = 0xc;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
    const COUNT_STIFF_SPRING: u32 = 0x0126_85f4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + FIELD_C, 0);
    component_increment(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_STIFF_SPRING);
    component_increment(e, COUNT_STIFF_SPRING);
}

fn component_construct_in_place_8(e: &mut Engine, object: u32) {
    const VTABLE_SHAPE: u32 = 0x0103_0bf4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    const VTABLE_BV_TREE: u32 = 0x0104_dbac;
    const COUNT_BV_TREE: u32 = 0x0126_82cc;
    const VTABLE_MOPP: u32 = 0x010c_a24c;
    const COUNT_MOPP: u32 = 0x0126_8654;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + FIELD_C, 0);
    e.mem.set_u32(object + FIELD_10, 0);
    component_increment(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_BV_TREE);
    component_increment(e, COUNT_BV_TREE);
    e.mem.set_u32(object, VTABLE_MOPP);
    component_increment(e, COUNT_MOPP);
}

fn component_handle_object(e: &Engine, handle: u32) -> u32 {
    const FIELD_5: u32 = 5;
    const FIELD_10: u32 = 0x10;
    let owner = handle.wrapping_add({
        let addr = handle + FIELD_5;
        u32::from_ne_bytes(i32::from(e.mem.i8(addr)).to_ne_bytes())
    });
    owner.wrapping_add({
        let addr = owner + FIELD_10;
        u32::from_ne_bytes(i32::from(e.mem.i8(addr)).to_ne_bytes())
    })
}

fn component_next_slot(e: &mut Engine, array: u32, element_size: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    let alloc = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(alloc),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    e.mem
        .u32(array)
        .wrapping_add(size.wrapping_mul(element_size))
}

fn component_record(this: u32, index: u32) -> u32 {
    const RECORDS: u32 = 8;
    const RECORD_SIZE: u32 = 0x30;
    this.wrapping_add(RECORDS)
        .wrapping_add(index.wrapping_mul(RECORD_SIZE))
}

fn component_allocate_block(e: &mut Engine, size: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let heap = e.mem.u32(router + FIELD_10);
    let block = e.vcall(heap, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn component_end_of_block(e: &mut Engine, block: u32) -> u32 {
    const CACHE: u32 = 0xc;
    const FIELD_1: u32 = 1;
    const FIELD_2: u32 = 2;
    const STEP: u32 = 4;
    const STEP_2: u32 = 2;
    const FIELD_1F: u32 = 0x1f;
    const MASK: u32 = 0xffff_fff0;
    let first = u32::from(e.mem.u8(block + CACHE));
    let second = u32::from(e.mem.u8((block + CACHE) + FIELD_1));
    let third = u32::from(e.mem.u8((block + CACHE) + FIELD_2));
    (((((second + (third * STEP)) + first) * STEP_2) + FIELD_1F) & MASK).wrapping_add(block)
}

fn component_reserve_at_least(e: &mut Engine, array: u32, needed: i32) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    let allocator = component_allocator(e);
    let capacity = i32::from_ne_bytes((e.mem.u32(array + FIELD_8) & CAPACITY_MASK).to_ne_bytes());
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if needed >= doubled { needed } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(u32::from_ne_bytes(wanted.to_ne_bytes())),
                crate::word_as(1u32)
            )
        );
    }
}

fn component_release_storage(e: &mut Engine, allocator: u32, array: u32, scale: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & MASK).wrapping_mul(scale);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_push_command_pair(e: &mut Engine, kit: Ptr, first: u32, second: u32) {
    const STEP: u32 = 4;
    const SCHEME_COMMANDS: u32 = 0x1c;
    const ARGUMENT: u32 = 0x10;
    let scheme = e.mem.u32(kit.addr().wrapping_add(STEP));
    {
        let array = scheme.wrapping_add(SCHEME_COMMANDS);
        component_push_word_with(e, array, first, ARGUMENT)
    };
    let scheme = e.mem.u32(kit.addr().wrapping_add(STEP));
    {
        let array = scheme.wrapping_add(SCHEME_COMMANDS);
        component_push_word_with(e, array, second, ARGUMENT)
    };
}

pub(in crate::havok) fn component_add_to(e: &mut Engine, address: u32, amount: u32) {
    let value = e.mem.u32(address);
    e.mem.set_u32(address, value.wrapping_add(amount));
}

fn component_add_costs(e: &mut Engine, scheme: u32, size: u32, a: u32, b: u32) {
    const SCHEME_SIZE: u32 = 4;
    const SCHEME_COUNT_A: u32 = 8;
    const SCHEME_COUNT_B: u32 = 0xc;
    component_add_to(e, scheme.wrapping_add(SCHEME_SIZE), size);
    component_add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), a);
    component_add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), b);
}

fn component_size_table_entry(base: u32, size: u32) -> u32 {
    const STEP: u32 = 0xf;
    const SHIFT: i32 = 4;
    const STRIDE: u32 = 4;
    const SIZE_TABLE: u32 = 0xec;
    let index = (i32::from_ne_bytes(size.wrapping_add(STEP).to_ne_bytes())) >> SHIFT;
    base.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(SIZE_TABLE)
}

fn component_add_freed_bytes(e: &mut Engine, base: u32, list: u32, before: u32) {
    const FIELD_28: u32 = 0x28;
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    let bytes = e
        .mem
        .u32(list + FIELD_28)
        .wrapping_sub(before)
        .wrapping_mul(e.mem.u32(list + FIELD_4));
    let freed = e.mem.u32(base + FIELD_1C).wrapping_add(bytes);
    e.mem.set_u32(base + FIELD_1C, freed);
}

fn component_note_memory_in_use(e: &mut Engine, base: u32) {
    const FIELD_E8: u32 = 0xe8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_A94: u32 = 0xa94;
    let in_use = e
        .mem
        .u32(base + FIELD_E8)
        .wrapping_sub(e.mem.u32(base + FIELD_1C));
    let mut peak = e.mem.u32(base + FIELD_20);
    if in_use > peak {
        peak = in_use;
    }
    e.mem.set_u32(base + FIELD_20, peak);
    if in_use >= e.mem.u32(base + FIELD_A94) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_8040,
            crate::havok::fields::hk_set_out_of_memory_state(e, 1u32)
        );
    }
}

// Typed from 00cc5b90
pub fn bhk_stiff_spring_constraint_create_clone(
    e: &mut Engine,
    this: Ptr,
    process_info: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block != 0 {
        component_construct_in_place_7(e, block);
        block
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc5c70
pub fn bhk_stiff_spring_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    const CINFO_SIZE: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_CINFO: u32 = 0x010c_5398;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let empty = e.mem.u32(me + FIELD_C) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(0x00aa_3e40, &args![POOL_OBJECT, CINFO_SIZE]).u32();
        let mut info = 0u32;
        if block != 0 {
            e.mem.set_u32(block + FIELD_8, 1);
            e.mem.set_u32(block + FIELD_C, 0);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block, VTABLE_CINFO);
            e.mem.set_u32(block + FIELD_4, 0);
            info = block + FIELD_4;
        }
        e.mem.set_u32(me + FIELD_C, info);
        if e.mem.u32(me + FIELD_8) != 0 {
            let cinfo = if info != 0 { info - STEP } else { 0u32 };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(cinfo)
                )
            );
        }
    }
    let info = e.mem.u32(me + FIELD_C);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cc5ee0
pub fn bhk_ragdoll_constraint_kill_cinfo(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 4;
    const SLOT: u32 = 0;
    if flag == 0 {
        return;
    }
    let cinfo = e.mem.u32(this.addr() + FIELD_C);
    if cinfo != 0 {
        let object = cinfo.wrapping_sub(STEP);
        if object != 0 {
            e.vcall(object, SLOT, &args![1u32]);
        }
    }
    e.mem.set_u32(this.addr() + FIELD_C, 0);
}

// Typed from 00cc6310
pub fn bhk_ragdoll_limits_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_CINFO_BLOCK: u32 = 0x010c_9be8;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let (word, saved) = super::actions::enter_scope(e);
    let missing = (e.mem.u32(this.addr() + FIELD_C)) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
        let cinfo = if block == 0 {
            0u32
        } else {
            e.mem.set_u32(block + FIELD_8, 1);
            e.mem.set_u32(block + FIELD_C, 0);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block, VTABLE_CINFO_BLOCK);
            e.mem.set_u32(block + FIELD_4, 0);
            block + FIELD_4
        };
        e.mem.set_u32(this.addr() + FIELD_C, cinfo);
        if (e.mem.u32(this.addr() + FIELD_8)) != 0 {
            let argument = if cinfo == 0 { 0u32 } else { cinfo - STEP };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(argument)
                )
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + FIELD_C);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00cc6ab0
pub fn bhk_ragdoll_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_CINFO_BLOCK: u32 = 0x010c_8ce4;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let (word, saved) = super::actions::enter_scope(e);
    let missing = (e.mem.u32(this.addr() + FIELD_C)) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
        let holder = if block != 0 {
            e.mem.set_u32(block + FIELD_8, 1);
            e.mem.set_u32(block + FIELD_C, 0);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block, VTABLE_CINFO_BLOCK);
            e.mem.set_u32(block + FIELD_4, 0);
            block + FIELD_4
        } else {
            0u32
        };
        e.mem.set_u32(this.addr() + FIELD_C, holder);
        if (e.mem.u32(this.addr() + FIELD_8)) != 0 {
            let argument = if holder != 0 { holder - STEP } else { 0u32 };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(argument)
                )
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + FIELD_C);
    e.mem.set_u32(word, saved);
    Ptr::<()>::new(cinfo)
}

// Typed from 00cc77e0
pub fn bhk_prismatic_constraint_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const DATA: u32 = 4;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xd0;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0xd0;
    const VALUE_2: u32 = 0xd0;
    let (word, saved) = super::actions::enter_scope(e);
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(DATA).addr()))).is_null() {
        let allocator = component_allocator(e);
        let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
        e.mem.set_u16(block + FIELD_4, VALUE);
        let data = e
            .call(0x00d4_fe80, &engine_core::args![block])
            .ptr::<()>()
            .addr();
        e.mem
            .set_u32(this.byte_add(DATA).addr(), (Ptr::<()>::new(data)).addr());
    }
    e.mem.set_u32(word, saved);
    VALUE_2
}

// Typed from 00cc7890
pub fn bhk_prismatic_constraint_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_7500,
        crate::havok::operations::bhkprismaticconstraint_construct(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc7970
pub fn bhk_prismatic_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> Ptr {
    const P_INFO: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const PHK_OBJECT: u32 = 8;
    const STEP: u32 = 4;
    let (word, saved) = super::actions::enter_scope(e);
    let empty = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()))).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
        let info = if block == 0 {
            0u32
        } else {
            component_construct_cinfo(e, block);
            block + FIELD_4
        };
        e.mem
            .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::new(info)).addr());
        if !((Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))).is_null()) {
            let argument = if info == 0 { 0u32 } else { info - STEP };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(argument)
                )
            );
        }
    }
    let info = Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()));
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cc7d00
pub fn bhk_fixed_constraint_destruct(e: &mut Engine, this: Ptr) {
    const FIXED_VTABLE: u32 = 0x010c_9d7c;
    const FIXED_COUNT: u32 = 0x0126_8624;
    e.mem.set_u32(this.addr(), FIXED_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(FIXED_COUNT);
    e.mem.set_u32(FIXED_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_0020,
        crate::havok::constraint_context::bhk_generic_constraint_destruct(e, crate::word_as(this))
    );
}

// Typed from 00cc7f10
pub fn bhkfixedconstraint_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const GENERIC_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f38;
    let block = this.addr();
    e.mem.set_u32(block + FIELD_4, 0);
    e.mem.set_u32(block + FIELD_8, 1);
    e.mem.set_u32(block + FIELD_C, 0);
    e.mem.set_u32(block + FIELD_10, 0);
    e.mem.set_u32(block, GENERIC_CINFO_BLOCK_VTABLE);
    this
}

// Typed from 00cc83b0
pub fn bhk_fixed_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const ARGUMENT: u32 = 0x1c;
    const FIXED_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f54;
    component_create_cinfo_block(e, this, created, ARGUMENT, FIXED_CINFO_BLOCK_VTABLE)
}

// Typed from 00cc8480
pub fn bhk_hinge_limits_constraint_destruct(e: &mut Engine, this: Ptr) {
    const LIMITS_VTABLE: u32 = 0x010c_9f74;
    const LIMITS_COUNT: u32 = 0x0126_8630;
    e.mem.set_u32(this.addr(), LIMITS_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(LIMITS_COUNT);
    e.mem.set_u32(LIMITS_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc8850
pub fn bhk_hinge_limits_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const LIMITS_CINFO_BLOCK_VTABLE: u32 = 0x010c_a050;
    component_create_cinfo_block(e, this, created, ARGUMENT, LIMITS_CINFO_BLOCK_VTABLE)
}

// Typed from 00cc9e60
pub fn bhkmoppbvtreeshape_construct(e: &mut Engine) -> u32 {
    const SHAPE_SIZE: u32 = 0x14;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(SHAPE_SIZE))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place_8(e, object);
    object
}

// Typed from 00cc9f10
pub fn bhk_mopp_bv_tree_shape_copy_members(
    e: &mut Engine,
    this: Ptr,
    clone: u32,
    process_info: u32,
) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let me = this.addr();
    let info = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(me, SLOT, &args![created]).u32()
    });
    let scale = engine_core::x87::x87_quiet_bits(e.mem.u32(process_info + FIELD_10));
    let current = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_C));
    let product =
        (x87_step(f64::from(f32::from_bits(scale))) * f64::from(f32::from_bits(current))).value();
    e.mem
        .set_u32(info + FIELD_C, (crate::native::to_float(product)).to_bits());
    let object = e.mem.u32(info + FIELD_8);
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4e50,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
}

// Typed from 00cca1b0
pub fn bhk_mopp_bv_tree_shape_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const SHAPE_SIZE: u32 = 0x14;
    const SLOT: u32 = 0xc4;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(SHAPE_SIZE))
    );
    let clone = if block == 0 {
        0u32
    } else {
        component_construct_in_place_8(e, block);
        block
    };
    e.vcall(this.addr(), SLOT, &args![clone, process_info]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cca2a0
pub fn bhk_mopp_bv_tree_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    const INFO_SIZE: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let (word, saved) = super::actions::enter_scope(e);
    let me = this.addr();
    let was_empty = e.mem.u32(me + FIELD_C) == 0;
    e.mem.set_u8(created, u8::from(was_empty));
    if was_empty {
        let block = e.call(0x00aa_3e40, &args![POOL_OBJECT, INFO_SIZE]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u32(block + FIELD_C, 1.0f32.to_bits());
            e.mem.set_u32(block + FIELD_4, 0);
            e.mem.set_u32(block + FIELD_8, 0);
        }
        let has_shape = e.mem.u32(me + FIELD_8) != 0;
        e.mem.set_u32(me + FIELD_C, block);
        if has_shape {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_9df0,
                crate::havok::inertia_vectors::bhk_mopp_bv_tree_shape_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(block)
                )
            );
        }
    }
    e.mem.set_u32(word, saved);
    e.mem.u32(me + FIELD_C)
}

// Typed from 00cca450
pub fn bhk_mopp_bv_tree_shape_post_init(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_8: u32 = 8;
    let (word, saved) = super::actions::enter_scope(e);
    let object = e.mem.u32(info + FIELD_8);
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76d0,
        crate::dispatch::forward::bhk_serializable_post_init(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    e.mem.set_u32(word, saved);
}

// Typed from 00ccb2b0
pub fn bhk_plane_shape_copy_members(e: &mut Engine, this: Ptr, destination: Ptr, process: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 4;
    let cinfo = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(this.addr(), SLOT, &args![created]).u32()
    });
    let scale = engine_core::x87::x87_quiet(e.mem.f32(process.addr() + FIELD_10));
    if scale != 1.0f32 {
        for index in 0..COUNT {
            let address = (cinfo + FIELD_20) + VALUE * index;
            let value = e.mem.f32(address);
            e.mem.set_f32(address, scale * value);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(process)
        )
    );
}

// Typed from 00ccb4e0
pub fn bhk_plane_shape_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    const SLOT: u32 = 0xc4;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_b200,
        crate::havok::operations::bhkplaneshape_construct(e)
    ))
    .ptr::<()>();
    e.vcall(this.addr(), SLOT, &args![clone, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ccb9a0
pub fn bhkextendedmeshshape_construct(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const DATA_VTABLE: u32 = 0x010c_a6b4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(block)); registers block);
    e.mem.set_u32(block, DATA_VTABLE);
    e.mem.set_u32(block + FIELD_8, 0);
    e.mem.set_u32(block + FIELD_C, 0);
    block
}

// Typed from 00ccbb50
pub fn update_memory_deallocate(e: &mut Engine, this: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const FIELD_10: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    for offset in [FIELD_4, FIELD_C] {
        let block = e.mem.u32(this + offset);
        if block != 0 {
            e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
        }
    }
    let aligned = e.mem.u32(this + FIELD_10);
    if aligned != 0 {
        let distance = u32::from(e.mem.u8(aligned.wrapping_sub(1)));
        e.call(
            0x00aa_4060,
            &args![MEMORY_MANAGER, aligned.wrapping_sub(distance)],
        );
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc3b0
pub fn ni_pointer_update_stream_get_object_from_link_id(e: &mut Engine, this: Ptr, stream: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_4: u32 = 4;
    let cinfo = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(this.addr(), SLOT, &args![created]).u32()
    });
    let object = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    let old = e.mem.u32(cinfo + FIELD_4);
    if old != object {
        component_release_reference(e, old);
        e.mem.set_u32(cinfo + FIELD_4, object);
        if object != 0 {
            e.call(0x00fd_f1c0, &args![object + FIELD_4]);
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_4cc0,
        crate::dispatch::forward::bhk_shape_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00ccc720
pub fn bhkextendedmeshshape_destruct(e: &mut Engine, this: Ptr) {
    const DATA_VTABLE: u32 = 0x010c_a6b4;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const SUBPART_DESTRUCTOR: u32 = 0x00cc_bb50;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let me = this.addr();
    e.mem.set_u32(me, DATA_VTABLE);
    let (word, saved) = super::actions::enter_scope(e);
    let array = e.mem.u32(me + FIELD_C);
    if array != 0 {
        let count = e.mem.u32(array - STEP);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(array),
                crate::word_as(ARGUMENT),
                crate::word_as(count),
                crate::word_as(SUBPART_DESTRUCTOR)
            )
        );
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, array - STEP]);
    }
    e.mem.set_u32(word, saved);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00cd06d0
pub fn hk_free_list_memory_system_walk_memory(
    e: &mut Engine,
    this: Ptr,
    callback: u32,
    user: u32,
) -> u32 {
    const SUB_OBJECT_1C: u32 = 0x1c;
    const SLOT: u32 = 0x5c;
    e.vcall(this.addr() + SUB_OBJECT_1C, SLOT, &args![callback, user])
        .u32()
}

// Typed from 00cd06e0
pub fn hk_free_list_memory_system_garbage_collect(e: &mut Engine, this: Ptr) {
    const SUB_OBJECT_1C: u32 = 0x1c;
    const SLOT: u32 = 0x40;
    e.vcall(this.addr() + SUB_OBJECT_1C, SLOT, &args![]);
}

// Typed from 00cd07b0
pub fn hk_free_list_memory_system_main_quit(e: &mut Engine, this: Ptr, flags: u32) {
    const MASK: u32 = 2;
    const SOLVER_ALLOCATOR: u32 = 0xb30;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 0x10;
    const MEMORY_ROUTER: u32 = 0xb0c;
    const SUB_OBJECT_1C: u32 = 0x1c;
    const SLOT_3: u32 = 0x40;
    let base = this.addr();
    if (flags & MASK) != 0 {
        let size = (e.mem.u32((base + SOLVER_ALLOCATOR) + FIELD_8))
            .wrapping_sub(e.mem.u32((base + SOLVER_ALLOCATOR) + FIELD_4));
        if size != 0 {
            let allocator = e.mem.u32(base + FIELD_4);
            let buffer = e.mem.u32((base + SOLVER_ALLOCATOR) + FIELD_4);
            e.vcall(allocator, SLOT, &args![buffer, size]);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d5_e960,
                crate::havok::methods::hk_solver_allocator_set_buffer(
                    e,
                    crate::word_as(base + SOLVER_ALLOCATOR),
                    0u32,
                    0u32
                )
            );
        }
    }
    if (flags & 1) != 0 {
        e.vcall(base, SLOT_2, &args![base + MEMORY_ROUTER, flags]);
        e.vcall(base + SUB_OBJECT_1C, SLOT_3, &args![]);
    }
    e.mem.set_u32(base + FIELD_4, 0);
}

// Typed from 00cd0940
pub fn hk_free_list_memory_system_thread_quit(e: &mut Engine, this: Ptr, router: u32, flags: u32) {
    const FIELD_20: u32 = 0x20;
    const THREAD_MEMORY_SIZE: u32 = 0x138;
    const THREAD_MEMORIES: u32 = 0xc6c;
    const MASK: u32 = 2;
    const FIELD_130: u32 = 0x130;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SUB_OBJECT_1C: u32 = 0x1c;
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 0x34;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_128: u32 = 0x128;
    const FIELD_12C: u32 = 0x12c;
    const ARGUMENT: u32 = 0x24;
    let base = this.addr();
    let record = e
        .mem
        .u32(router + FIELD_20)
        .wrapping_mul(THREAD_MEMORY_SIZE)
        .wrapping_add(base)
        .wrapping_add(THREAD_MEMORIES);
    if (flags & MASK) != 0 {
        if e.mem.u32(record + FIELD_130) != 0 {
            let start = e.mem.u32(router + FIELD_4);
            let size = e.mem.u32(router + FIELD_8).wrapping_sub(start);
            if size != 0 {
                e.vcall(base + SUB_OBJECT_1C, SLOT, &args![start, size]);
                e.mem.set_u32(router + FIELD_4, 0);
                e.mem.set_u32(router, 0);
                e.mem.set_u32(router + FIELD_8, 0);
            }
        }
        e.vcall(record, SLOT_2, &args![]);
        e.mem.set_u32(router + FIELD_C, 0);
        e.mem.set_u32(router + FIELD_18, 0);
    }
    if (flags & 1) != 0 {
        e.vcall(record, SLOT_2, &args![]);
        e.mem.set_u32(record + FIELD_128, 0);
        e.mem.set_u8(record + FIELD_12C, 0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d2_cab0,
            crate::dispatch::forward::hk_mem_util_mem_set(
                e,
                crate::word_as(router),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 00cd0e00
pub fn hk_visual_debugger_write_step(e: &mut Engine, this: Ptr, index: u32, step: f32) {
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 5;
    const SLOT_2: u32 = 0x14;
    let clients = e.mem.u32(this.addr() + FIELD_10);
    let entry = clients.wrapping_add(index.wrapping_mul(STRIDE));
    let client = e.mem.u32(entry + FIELD_4);
    if !e.vcall(client + FIELD_C, SLOT, &args![]).bool() {
        return;
    }
    let client = e.mem.u32(entry + FIELD_4);
    let archive = e.mem.u32(client + FIELD_18);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0960,
        crate::havok::display_streams::hk_oarchive_write32u(
            e,
            crate::word_as(archive),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_05d0,
        crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(
            e,
            crate::word_as(archive),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_09c0,
        crate::havok::display_streams::hk_oarchive_write_float32(
            e,
            crate::word_as(archive),
            crate::word_as(engine_core::x87::x87_quiet(step))
        )
    );
    let writer = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, crate::word_as(archive))
    );
    e.vcall(writer, SLOT_2, &args![]);
}

// Typed from 00cd1f60
pub fn hkpphysicscontext_invoke_withdraw_object(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x50;
    let owner = e.mem.u32(this.addr().wrapping_sub(STEP));
    if owner != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_10a0, crate::havok::scene_attributes::hkvisualdebugger_sdk::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e,crate::word_as(owner),crate::word_as(object)));
    }
}

// Typed from 00cd1fa0
pub fn hkpphysicscontext_invoke_withdraw_object_2(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x54;
    let owner = e.mem.u32(this.addr().wrapping_sub(STEP));
    if owner != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_10a0, crate::havok::scene_attributes::hkvisualdebugger_sdk::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e,crate::word_as(owner),crate::word_as(object)));
    }
}

// Typed from 00cd1ff0
pub fn hkpphysicscontext_invoke_withdraw_object_3(e: &mut Engine, this: Ptr, constraint: u32) {
    const STEP: u32 = 0x58;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const LIMIT: u32 = 0xb;
    let me = this.addr();
    if e.mem.u32(me.wrapping_sub(STEP)) == 0 {
        return;
    }
    let data = e.mem.u32(constraint + FIELD_C);
    if data == 0 {
        return;
    }
    if e.vcall(data, SLOT, &args![]).u32() != LIMIT {
        let owner = e.mem.u32(me.wrapping_sub(STEP));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_10a0, crate::havok::scene_attributes::hkvisualdebugger_sdk::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e,crate::word_as(owner),crate::word_as(constraint)));
    }
}

// Typed from 00cd2040
pub fn hkpphysicscontext_invoke_withdraw_object_4(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x5c;
    let owner = e.mem.u32(this.addr().wrapping_sub(STEP));
    if owner != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_10a0, crate::havok::scene_attributes::hkvisualdebugger_sdk::the_key_removal_calls_the_listeners_only_when_it_found_the_key(e,crate::word_as(owner),crate::word_as(object)));
    }
}

// Typed from 00cd27f0
pub fn hkpphysicscontext_destruct(e: &mut Engine, this: Ptr) {
    const PROCESS_CONTEXT_BASE_VTABLE: u32 = 0x010c_b220;
    const DATA_AT: u32 = 0x2c;
    const SIZE_AT: u32 = 0x30;
    const CAPACITY_AT: u32 = 0x34;
    const DATA_AT_2: u32 = 8;
    const SIZE_AT_2: u32 = 0xc;
    const CAPACITY_AT_2: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x8000_0000;
    const MASK_2: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let me = this.addr();
    e.mem.set_u32(me, PROCESS_CONTEXT_BASE_VTABLE);
    for (data_at, size_at, capacity_at) in [
        (DATA_AT, SIZE_AT, CAPACITY_AT),
        (DATA_AT_2, SIZE_AT_2, CAPACITY_AT_2),
    ] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let capacity = e.mem.u32(me + capacity_at);
        e.mem.set_u32(me + size_at, 0);
        if (capacity & MASK) == 0 {
            let data = e.mem.u32(me + data_at);
            let bytes = (capacity & MASK_2).wrapping_mul(STRIDE);
            e.vcall(allocator, SLOT, &args![data, bytes]);
        }
        e.mem.set_u32(me + data_at, 0);
        e.mem.set_u32(me + capacity_at, RECORD);
    }
}

// Typed from 00cd2fd0
pub fn bhk_shape_collection_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const CLASS_RTTI: u32 = 0x0126_86d4;
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_51c0,
        crate::havok::shape_queries_and_streams::bhkshape_object::bhk_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + FIELD_A));
    if size >= u32::from(e.mem.u16(array + FIELD_8)) {
        let grow_by = u32::from(e.mem.u16(array + FIELD_E));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(array),
                crate::word_as(grow_by + size)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}

// Typed from 00cd4af0
pub fn hk_matrix3_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 4;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x10;
    const FIELD_1: u32 = 1;
    e.with_stack(FRAME_BYTES, |e, locals| {
        for column in 0..COUNT {
            let answer = e
                .call(
                    0x00c7_f4e0,
                    &args![
                        this.addr() + VALUE * column,
                        (locals.addr() + FIELD_1) + column
                    ],
                )
                .u32();
            if e.mem.u8(answer) == 0 {
                e.mem.set_u8(out.addr(), 0);
                return out;
            }
        }
        e.mem.set_u8(out.addr(), 1);
        out
    })
}

// Typed from 00cd4b60
pub fn hk_matrix3_transpose(e: &mut Engine, this: Ptr) {
    const FIRST: u32 = 0x10;
    const SECOND: u32 = 4;
    const FIRST_2: u32 = 0x20;
    const SECOND_2: u32 = 8;
    const FIRST_3: u32 = 0x24;
    const SECOND_3: u32 = 0x18;
    let base = this.addr();
    for (first, second) in [(FIRST, SECOND), (FIRST_2, SECOND_2), (FIRST_3, SECOND_3)] {
        let held = engine_core::x87::x87_quiet_bits(e.mem.u32(base + first));
        component_copy_through_x87(e, base + first, base + second);
        e.mem
            .set_u32(base + second, engine_core::x87::x87_quiet_bits(held));
    }
}

// Typed from 00cd4e90
pub fn hkmatrix3_test_frame_bytes(e: &mut Engine, this: Ptr, epsilon: f32) -> bool {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_0: u32 = 0;
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const FIELD_C: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_2C: u32 = 0x2c;
    const DESTINATION: u32 = 4;
    const ORIGIN: u32 = 0x10;
    const DESTINATION_2: u32 = 0x10;
    const ORIGIN_2: u32 = 4;
    const DESTINATION_3: u32 = 8;
    const ORIGIN_3: u32 = 0x20;
    const DESTINATION_4: u32 = 0x20;
    const ORIGIN_4: u32 = 8;
    const DESTINATION_5: u32 = 0x18;
    const ORIGIN_5: u32 = 0x24;
    const DESTINATION_6: u32 = 0x24;
    const ORIGIN_6: u32 = 0x18;
    const FRAME_BYTES_2: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, local| {
        let (to, from) = (local.addr(), this.addr());
        for offset in [FIELD_0, FIELD_14, FIELD_28] {
            component_copy_through_x87(e, to + offset, from + offset);
        }
        for offset in [FIELD_C, FIELD_1C, FIELD_2C] {
            e.mem.set_u32(to + offset, 0);
        }
        for (destination, origin) in [
            (DESTINATION, ORIGIN),
            (DESTINATION_2, ORIGIN_2),
            (DESTINATION_3, ORIGIN_3),
            (DESTINATION_4, ORIGIN_4),
            (DESTINATION_5, ORIGIN_5),
            (DESTINATION_6, ORIGIN_6),
        ] {
            component_copy_through_x87(e, to + destination, from + origin);
        }
        e.with_stack(FRAME_BYTES_2, |e, result| {
            let answer = e
                .call(
                    0x00cd_4e00,
                    &args![this, result, local, engine_core::x87::x87_quiet(epsilon)],
                )
                .ptr::<()>();
            e.mem.u8(answer.addr()) != 0
        })
    })
}

// Typed from 00cd5340
pub fn hkmatrix3_query_x87_sqrt(e: &mut Engine, matrix: Ptr) -> f64 {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    let mut accumulator = 0.0f32.to_bits();
    for row in 0..COUNT {
        let base = matrix.addr() + VALUE * row;
        let x0 = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(base),
        )));
        let x1 = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(base + FIELD_10),
        )));
        let x2 = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(base + FIELD_20),
        )));
        accumulator = crate::native::to_float(
            (crate::native::Main24::narrow(
                (crate::native::Main24::narrow(x0) * crate::native::Main24::narrow(x0)).wide(),
            ) + crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(accumulator),
            ))))
            .wide(),
        )
        .to_bits();
        accumulator = crate::native::to_float(
            (crate::native::Main24::narrow(
                (crate::native::Main24::narrow(x1) * crate::native::Main24::narrow(x1)).wide(),
            ) + crate::native::Main24::narrow(engine_core::x87::x87_m32(accumulator)))
            .wide(),
        )
        .to_bits();
        accumulator = crate::native::to_float(
            (crate::native::Main24::narrow(
                (crate::native::Main24::narrow(x2) * crate::native::Main24::narrow(x2)).wide(),
            ) + crate::native::Main24::narrow(engine_core::x87::x87_m32(accumulator)))
            .wide(),
        )
        .to_bits();
    }
    let root = e
        .call(
            0x00ec_6040,
            &args![f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                accumulator
            )))],
        )
        .f64();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(root).to_bits(),
    )))
}

// Typed from 00cd53a0
pub fn hkmatrix3_query_x87_sqrt_2(e: &mut Engine, matrix: Ptr) -> f64 {
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x10;
    const VALUE_2: u32 = 4;
    let mut accumulator = 0.0f32.to_bits();
    for row in 0..COUNT {
        for column in 0..COUNT {
            if column == row {
                continue;
            }
            let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                e.mem.u32((matrix.addr() + VALUE * column) + VALUE_2 * row),
            )));
            accumulator = crate::native::to_float(
                (crate::native::Main24::narrow(
                    (crate::native::Main24::narrow(value) * crate::native::Main24::narrow(value))
                        .wide(),
                ) + crate::native::Main24::narrow(engine_core::x87::x87_m32(accumulator)))
                .wide(),
            )
            .to_bits();
        }
    }
    let root = e
        .call(
            0x00ec_6040,
            &args![f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                accumulator
            )))],
        )
        .f64();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(root).to_bits(),
    )))
}

// Typed from 00cd5680
pub fn hk_matrix3_mul(e: &mut Engine, this: Ptr, other: Ptr) {
    const FRAME_BYTES: u32 = 0x30;
    const LIMIT: u32 = 0x30;
    const STRIDE: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, temp| {
        e.inline_helper()
            .call(0x00cd_55b0, &args![temp, this, other]);
        for offset in (0..LIMIT).step_by(STRIDE as usize) {
            let word = e.mem.u32(temp.addr() + offset);
            e.mem.set_u32(this.addr() + offset, word);
        }
    });
}

// Typed from 00ce9840
pub fn initialize_step(e: &mut Engine, destination: Ptr, source: Ptr, count: i32) {
    const STEP: u32 = 0x20;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const STEP_2: u32 = 0x30;
    let mut remaining = count;
    if remaining > 0 {
        let mut to = destination.addr().wrapping_add(STEP);
        let mut from = source.addr().wrapping_add(STEP);
        loop {
            for lane in 0..COUNT {
                let word = e.mem.u32(from.wrapping_add(VALUE * lane));
                e.mem.set_u32(to.wrapping_add(VALUE * lane), word);
            }
            to = to.wrapping_add(STEP_2);
            from = from.wrapping_add(STEP_2);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

// Typed from 00cf46e0
pub fn bhk_spring_damper_constraint_motor_get_viewer_strings(
    e: &mut Engine,
    _this: Ptr,
    strings: Ptr,
) {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const CLASS_RTTI: u32 = 0x0126_8740;
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, VALUE);
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + FIELD_A));
    if size >= u32::from(e.mem.u16(array + FIELD_8)) {
        let grow_by = u32::from(e.mem.u16(array + FIELD_E));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(array),
                crate::word_as(grow_by + size)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}

// Typed from 00cf57d0
pub fn destruct(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const STEP: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010c_6fb0;
    const RECORD_2: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let shape = Ptr::<()>::new(this.addr().wrapping_sub(STEP));
    e.mem.set_u32(shape.addr() + FIELD_10, RECORD);
    e.mem.set_u32(shape.addr(), RECORD_2);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(shape.addr() + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![shape, size]);
    }
    shape
}

// Typed from 00cf62b0
pub fn hkstatisticscollectorutil_update_member_get_struct_class(
    e: &mut Engine,
    out: u32,
    member: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SHIFT: u16 = 9;
    const FIELD_C: u32 = 0xc;
    const CASE: u8 = 0x12;
    const CASE_2: u8 = 0x15;
    const CASE_3: u8 = 0x18;
    const CASE_4: u8 = 0x1e;
    const CASE_5: u8 = 0x1f;
    const CASE_6: u8 = 0x20;
    const MEMBER_STRUCT: u8 = 0x19;
    if ((e.mem.u16(member + FIELD_10) >> SHIFT) & 1) != 0 {
        e.mem.set_u8(out, 1);
        return out;
    }
    let member_type = e.mem.u8(member + FIELD_C);
    match member_type {
        1..=CASE | CASE_2 | CASE_3 | CASE_4 | CASE_5 | CASE_6 => e.mem.set_u8(out, 1),
        MEMBER_STRUCT => {
            let class = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, crate::word_as(member))
            );
            e.inline_helper().call(0x00cf_6380, &args![out, class]);
        }
        _ => e.mem.set_u8(out, 0),
    };
    out
}

// Typed from 00cf6330
pub fn hkstatisticscollectorutil_update_class_get_num_declared_members(
    e: &mut Engine,
    out: u32,
    class: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_F: u32 = 0xf;
    const FIELD_1: i32 = 1;
    let count = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, crate::word_as(class))
    );
    let mut index: i32 = 0;
    let simple = e.with_stack(FRAME_BYTES, |e, frame| {
        let scratch = frame.addr() + FIELD_F;
        if count > 0 {
            loop {
                let member = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_6f80,
                    crate::havok::methods::hk_class_get_declared_member(
                        e,
                        crate::word_as(class),
                        crate::word_as(index)
                    )
                );
                let at = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cf_62b0,
                    crate::havok::constraint_context::hkstatisticscollectorutil_update_member_get_struct_class(
                        e,
                        crate::word_as(scratch),
                        crate::word_as(member)
                    ); inline);
                if e.mem.u8(at) == 0 {
                    return false;
                }
                index += FIELD_1;
                if index >= count {
                    break;
                }
            }
        }
        true
    });
    e.mem.set_u8(out, u8::from(simple));
    out
}

// Typed from 00cf86e0
pub fn set_offset(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    let current = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_14),
    )));
    let sum = (crate::native::Main24::narrow(current)
        + crate::native::Main24::narrow(engine_core::x87::x87_m32(value.to_bits())))
    .wide();
    e.mem
        .set_u32(base + FIELD_20, crate::native::to_float(sum).to_bits());
}

// Typed from 00cf86f0
pub fn get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    let first = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_14),
    )));
    let second = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_20),
    )));
    second == first
}

// Typed from 00cfa7d0
pub fn initialize_offset(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const LANE: u32 = 4;
    const LANE_2: u32 = 8;
    const LANE_3: u32 = 0xc;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_6D: u32 = 0x6d;
    const FIELD_70: u32 = 0x70;
    let (to, from) = (this.addr(), source.addr());
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_10, FIELD_14] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [FIELD_20, FIELD_30, FIELD_40] {
        for lane in [0, LANE, LANE_2, LANE_3] {
            let word = e.mem.u32((from + offset) + lane);
            e.mem.set_u32((to + offset) + lane, word);
        }
    }
    for offset in [FIELD_50, FIELD_54, FIELD_58, FIELD_5C, FIELD_60, FIELD_68] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [FIELD_6C, FIELD_6D] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    let word = e.mem.u32(from + FIELD_70);
    e.mem.set_u32(to + FIELD_70, word);
    let word = e.mem.u32(from + FIELD_4);
    e.mem.set_u32(to + FIELD_4, word);
}

// Typed from 00cfccb0
pub fn hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x40;
    e.vcall(
        this.addr() + FIELD_14,
        SLOT,
        &args![word_1, word_2, word_3, word_4, word_5],
    );
}

// Typed from 00cfccc0
#[allow(clippy::too_many_arguments)]
pub fn hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    value: f32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
) {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x44;
    e.vcall(
        this.addr() + FIELD_14,
        SLOT,
        &args![
            word_1,
            engine_core::x87::x87_quiet(value),
            word_3,
            word_4,
            word_5,
            word_6
        ],
    );
}

// Typed from 00d01b40
pub fn initialize_kind(e: &mut Engine, this: Ptr, out: Ptr) {
    const KIND: u32 = 9;
    const KIND_2: u32 = 0x17;
    const KIND_3: u32 = 7;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const LIMIT: i32 = 0x64;
    const LIMIT_2: u32 = 0xf;
    let object = e.mem.u32(this.addr());
    if object == 0 {
        e.mem.set_u8(out.addr(), 0);
        return;
    }
    let mut flag = 1u8;
    for kind in [KIND, KIND_2, KIND_3] {
        let object = e.mem.u32(this.addr());
        if e.mem.u32(object + FIELD_C) == kind {
            let count = e.vcall(object + FIELD_10, SLOT, &args![]).i32();
            if count > LIMIT {
                flag = 0;
            }
        }
    }
    let object = e.mem.u32(this.addr());
    if e.mem.u32(object + FIELD_C) == LIMIT_2 {
        flag = 0;
    }
    e.mem.set_u8(out.addr(), flag);
}

// Typed from 00d02160
pub fn hkpmultithreadedsimulation_get_offset(e: &mut Engine, left: u32, right: u32) -> bool {
    const FIELD_D4: u32 = 0xd4;
    const FIELD_4: u32 = 4;
    let (left_first, right_first) = (e.mem.u32(left), e.mem.u32(right));
    let (a, b) = (
        e.mem.i32(component_handle_object(e, left_first) + FIELD_D4),
        e.mem
            .i32(component_handle_object(e, right_first) + FIELD_D4),
    );
    if a < b {
        return true;
    }
    if a != b {
        return false;
    }
    let (left_second, right_second) = (e.mem.u32(left + FIELD_4), e.mem.u32(right + FIELD_4));
    (e.mem
        .i32(component_handle_object(e, left_second) + FIELD_D4))
        < (e.mem
            .i32(component_handle_object(e, right_second) + FIELD_D4))
}

// Typed from 00d07720
pub fn hkpsimulationisland_destruct(e: &mut Engine, this: Ptr) {
    const ISLAND_VTABLE: u32 = 0x010c_cf28;
    const DATA: u32 = 0x5c;
    const SIZE: u32 = 0x60;
    const CAPACITY: u32 = 0x64;
    const DATA_2: u32 = 0x48;
    const SIZE_2: u32 = 0x4c;
    const CAPACITY_2: u32 = 0x50;
    const DATA_3: u32 = 0x38;
    const SIZE_3: u32 = 0x3c;
    const CAPACITY_3: u32 = 0x40;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, ISLAND_VTABLE);
    for (data, size, capacity) in [
        (DATA, SIZE, CAPACITY),
        (DATA_2, SIZE_2, CAPACITY_2),
        (DATA_3, SIZE_3, CAPACITY_3),
    ] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let capacity_word = e.mem.u32(base + capacity);
        e.mem.set_u32(base + size, 0);
        if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
            let block = e.mem.u32(base + data);
            e.vcall(
                allocator,
                SLOT,
                &args![block, (capacity_word & MASK).wrapping_mul(STRIDE)],
            );
        }
        e.mem.set_u32(base + data, 0);
        e.mem.set_u32(base + capacity, RECORD);
    }
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00d0b570
pub fn hkp_broad_phase_border_deactivate(e: &mut Engine, this: Ptr) {
    const WORLD: u32 = 0x14;
    const PHANTOMS: u32 = 0x18;
    const ARGUMENT: u32 = 6;
    const COUNT: u32 = 6;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    let border = this.addr();
    let world = e.mem.u32(border + WORLD);
    if world == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_5800,
        crate::havok::hkpworld_l::remove_phantom_batch(
            e,
            crate::word_as(world),
            crate::word_as(border + PHANTOMS),
            crate::word_as(ARGUMENT)
        )
    );
    for slot in 0..COUNT {
        let at = (border + PHANTOMS) + VALUE * slot;
        let phantom = e.mem.u32(at);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7c80, crate::havok::physics_context::hkpphantom_sdk::hkp_phantom_remove_phantom_overlap_listener(e,crate::word_as(phantom),crate::word_as(border + FIELD_C)));
        let phantom = e.mem.u32(at);
        e.call(0x00c9_05b0, &args![phantom]);
        e.mem.set_u32(at, 0);
    }
    let world = e.mem.u32(border + WORLD);
    e.vcall(border + FIELD_8, SLOT, &args![world]);
    e.mem.set_u32(border + WORLD, 0);
}

// Typed from 00d0b5f0
pub fn hkp_broad_phase_border_max_position_exceeded_callback(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    const ON_EXIT_ACTION: u32 = 0x30;
    const ARGUMENT: u32 = 5;
    const CASE: u32 = 2;
    const WORLD: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    let border = this.addr();
    match e.mem.u32(border + ON_EXIT_ACTION) {
        0 | 1 => {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_8420,
                crate::havok::rigid_body::rigid_body_set_motion_type(
                    e,
                    crate::word_as(entity),
                    crate::word_as(ARGUMENT),
                    1u32,
                    0u32
                )
            );
        }
        CASE => {
            let world = e.mem.u32(border + WORLD);
            if (e.mem.u32(entity.addr() + FIELD_8)) == world {
                e.with_stack(FRAME_BYTES, |e, result| {
                    e.mem.set_u32(result.addr(), entity.addr());
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_1620,
                        crate::havok::hkpworld_i::remove_entity(
                            e,
                            crate::word_as(world),
                            crate::word_as(result),
                            crate::word_as(entity)
                        )
                    );
                });
            }
        }
        _ => {}
    };
}

// Typed from 00d0bd00
pub fn hkp_continuous_simulation_warp_time(e: &mut Engine, this: Ptr, delta: f32) {
    const WORLD: u32 = 0xc;
    const WORLD_SIMULATION: u32 = 8;
    const EVENT_COUNT: u32 = 0x34;
    const EVENT_DATA: u32 = 0x30;
    const TOI_EVENT_SIZE: u32 = 0x70;
    const EVENT_TIME: u32 = 0;
    let world = (Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()))).addr();
    let simulation = Ptr::<()>::new(e.mem.u32(world + WORLD_SIMULATION));
    let count = e.mem.i32(simulation.byte_add(EVENT_COUNT).addr());
    for i in 0..count {
        let events = e.mem.u32(simulation.byte_add(EVENT_DATA).addr());
        let time_address =
            (events + u32::from_ne_bytes(i.to_ne_bytes()) * TOI_EVENT_SIZE) + EVENT_TIME;
        let time = e.mem.f32(time_address);
        e.mem.set_f32(
            time_address,
            crate::native::to_float(f64::from(time) + f64::from(delta)),
        );
    }
}

// Typed from 00d1bcb0
pub fn hk_aabb_tree_query_utils_pair_collector_add_hit(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> bool {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 8;
    let array = e.mem.u32(this.addr() + FIELD_4);
    let slot = component_next_slot(e, array, ARGUMENT);
    if slot != 0 {
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + FIELD_4, second);
    }
    let size = e.mem.u32(array + FIELD_4);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    false
}

// Typed from 00d1e320
pub fn hkp_sphere_motion_set_inertia_inv_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const COUNT: u32 = 3;
    const INVERSE_INERTIA: u32 = 0xc0;
    const VALUE: u32 = 4;
    let first = engine_core::x87::x87_quiet(e.mem.f32(inertia.addr()));
    let second = engine_core::x87::x87_quiet(e.mem.f32(inertia.addr() + FIELD_14));
    let smaller = if second > first { first } else { second };
    let third = engine_core::x87::x87_quiet(e.mem.f32(inertia.addr() + FIELD_28));
    let smallest = if third > smaller { smaller } else { third };
    for lane in 0..COUNT {
        e.mem
            .set_f32((this.addr() + INVERSE_INERTIA) + VALUE * lane, smallest);
    }
}

// Typed from 00d1e670
pub fn hkp_box_motion_set_mass(e: &mut Engine, this: Ptr, mass: f32) {
    const SLOT: u32 = 0x10;
    let inverse = f32::from_bits(engine_core::x87::x87_store32(engine_core::x87::x87_div(
        1.0f64,
        engine_core::x87::x87_load32(mass.to_bits()),
    )));
    e.vcall(this.addr(), SLOT, &args![inverse]);
}

// Typed from 00d1e750
pub fn hkp_box_motion_set_inertia_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    const INVERSE_INERTIA: u32 = 0xc0;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let motion = this.addr();
    let matrix = inertia.addr();
    let inverse_mass = e.mem.u32((motion + INVERSE_INERTIA) + FIELD_C);
    let x = engine_core::x87::x87_store32(engine_core::x87::x87_div(
        1.0f64,
        engine_core::x87::x87_load32(e.mem.u32(matrix)),
    ));
    let y = engine_core::x87::x87_store32(engine_core::x87::x87_div(
        1.0f64,
        engine_core::x87::x87_load32(e.mem.u32(matrix + FIELD_14)),
    ));
    let z = engine_core::x87::x87_store32(engine_core::x87::x87_div(
        1.0f64,
        engine_core::x87::x87_m32(e.mem.u32(matrix + FIELD_28)),
    ));
    e.mem.set_u32(motion + INVERSE_INERTIA, x);
    e.mem.set_u32((motion + INVERSE_INERTIA) + FIELD_4, y);
    e.mem.set_u32((motion + INVERSE_INERTIA) + FIELD_8, z);
    e.mem
        .set_u32((motion + INVERSE_INERTIA) + FIELD_C, inverse_mass);
}

// Typed from 00d1ed40
pub fn hkp_character_motion_set_inertia_local(e: &mut Engine, this: Ptr, matrix: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const COUNT: u32 = 3;
    const INERTIA_AND_MASS_INV: u32 = 0xc0;
    const VALUE: u32 = 4;
    let x = engine_core::x87::x87_quiet(e.mem.f32(matrix.addr()));
    let y = engine_core::x87::x87_quiet(e.mem.f32(matrix.addr() + FIELD_14));
    let larger = if y < x { x } else { y };
    let z = engine_core::x87::x87_quiet(e.mem.f32(matrix.addr() + FIELD_28));
    let largest = if z < larger { larger } else { z };
    let inverse = if largest > 0.0f32 {
        crate::native::to_float(1.0f64 / f64::from(largest))
    } else {
        0.0f32
    };
    let inverse = engine_core::x87::x87_quiet(inverse);
    for lane in 0..COUNT {
        e.mem
            .set_f32((this.addr() + INERTIA_AND_MASS_INV) + VALUE * lane, inverse);
    }
}

// Typed from 00d1edd0
pub fn hkp_character_motion_set_inertia_inv_local(e: &mut Engine, this: Ptr, matrix: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const COUNT: u32 = 3;
    const INERTIA_AND_MASS_INV: u32 = 0xc0;
    const VALUE: u32 = 4;
    let x = engine_core::x87::x87_quiet(e.mem.f32(matrix.addr()));
    let y = engine_core::x87::x87_quiet(e.mem.f32(matrix.addr() + FIELD_14));
    let smaller = if y > x { x } else { y };
    let z = engine_core::x87::x87_quiet(e.mem.f32(matrix.addr() + FIELD_28));
    let smallest = if z > smaller { smaller } else { z };
    let smallest = engine_core::x87::x87_quiet(smallest);
    for lane in 0..COUNT {
        e.mem.set_f32(
            (this.addr() + INERTIA_AND_MASS_INV) + VALUE * lane,
            smallest,
        );
    }
}

// Typed from 00d1fe70
pub fn hka_detect_ragdoll_penetration_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 4;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_18, ARGUMENT);
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let alloc = component_allocator(e);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(alloc, SLOT, &args![me, size]);
    }
    this
}

// Typed from 00d26120
pub fn hk_sampled_height_field_shape_cast_sphere(
    e: &mut Engine,
    this: Ptr,
    input: Ptr,
    extra: u32,
    hits: Ptr,
) {
    const FIELD_30: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    const MASK: u32 = 0x8000_0000;
    const FIELD_34: u32 = 0x34;
    const FRAME_BYTES: u32 = 0x30;
    const COUNT: u32 = 0xc;
    const VALUE: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    let mut radius = engine_core::x87::x87_quiet_bits(e.mem.u32(input.addr() + FIELD_30));
    if 0.0f32 < (e.mem.f32(this.addr() + FIELD_24)) {
        radius ^= MASK;
    }
    let radius = f32::from_bits(radius);
    let fraction = engine_core::x87::x87_quiet_bits(e.mem.u32(input.addr() + FIELD_34));
    e.with_stack(FRAME_BYTES, |e, copy| {
        let copy = copy.addr();
        for word in 0..COUNT {
            let value = e.mem.u32(input.addr() + VALUE * word);
            e.mem.set_u32(copy + VALUE * word, value);
        }
        let second = crate::native::to_float(
            f64::from(radius) + f64::from(engine_core::x87::x87_quiet(e.mem.f32(copy + FIELD_4))),
        );
        e.mem.set_f32(copy + FIELD_4, second);
        let sixth =
            crate::native::to_float(f64::from(radius) + f64::from(e.mem.f32(copy + FIELD_14)));
        e.mem.set_f32(copy + FIELD_14, sixth);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_4b50,
            crate::havok::contact_storage::terrain_cast_havok::cast(
                e,
                crate::word_as(this),
                crate::word_as(copy),
                crate::word_as(extra),
                crate::word_as(1u32),
                crate::word_as(fraction),
                crate::word_as(hits)
            )
        );
    });
}

// Typed from 00d261b0
pub fn nearest_hit_collector_add_ray_hit(e: &mut Engine, this: Ptr, _unused_1: u32, hit: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_40: u32 = 0x40;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x20;
    const FIELD_8: u32 = 8;
    let this = this.addr();
    let hit = hit.addr();
    let fraction = e.mem.f32(hit + FIELD_10);
    if fraction < e.mem.f32(this + FIELD_4) {
        e.mem.set_u32(
            this + FIELD_4,
            engine_core::x87::x87_quiet_bits(fraction.to_bits()),
        );
        let record = e.mem.u32(this + FIELD_C);
        for word in 0..COUNT {
            let value = e.mem.u32(hit + VALUE * word);
            e.mem.set_u32(record + VALUE * word, value);
        }
        let record = e.mem.u32(this + FIELD_C);
        let quieted = engine_core::x87::x87_quiet_bits(e.mem.u32(hit + FIELD_10));
        e.mem.set_u32(record + FIELD_10, quieted);
        let record = e.mem.u32(this + FIELD_C);
        let extra = e.mem.u32(hit + FIELD_14);
        e.mem.set_u32(record + FIELD_14, extra);
        let record = e.mem.u32(this + FIELD_C);
        let index = e.mem.u32(record + FIELD_40);
        let entry = record
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        e.mem.set_u32(entry, u32::MAX);
        e.mem.set_u8(this + FIELD_8, 1);
    }
}

// Typed from 00d27380
pub fn hk_buffered_stream_writer_seek(e: &mut Engine, this: Ptr, offset: u32, mode: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const CASE: u32 = 2;
    const FIELD_14: u32 = 0x14;
    let t = this.addr();
    let stream = e.mem.u32(t + FIELD_8);
    if stream != 0 {
        e.inline_helper()
            .call(0x00d2_7210, &engine_core::args![this])
            .u32();
        let stream = e.mem.u32(t + FIELD_8);
        return e.vcall(stream, SLOT, &args![offset, mode]).u32();
    }
    let position = e.mem.u32(t + FIELD_10);
    let mut target = match mode {
        0 => i32::from_ne_bytes(offset.to_ne_bytes()),
        1 => i32::from_ne_bytes(position.wrapping_add(offset).to_ne_bytes()),
        CASE => i32::from_ne_bytes(position.wrapping_sub(offset).to_ne_bytes()),
        _ => -1,
    };
    if target < 0 {
        e.mem.set_u32(t + FIELD_10, 0);
        return 1;
    }
    let limit = i32::from_ne_bytes(e.mem.u32(t + FIELD_14).to_ne_bytes());
    let mut answer = 0u32;
    if target > limit {
        target = limit;
        answer = 1;
    }
    e.mem
        .set_u32(t + FIELD_10, u32::from_ne_bytes(target.to_ne_bytes()));
    answer
}

// Typed from 00d2bad0
pub fn hk_buffered_stream_reader_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xc;
    const FIELD_3: u32 = 3;
    let t = this.addr();
    let buffered = e.mem.u32(t + FIELD_10) != e.mem.u32(t + FIELD_14);
    let ok = buffered
        || ({
            let stream = e.mem.u32(t + FIELD_8);
            let byte = e.with_stack(FRAME_BYTES, |e, local| {
                let result = e.vcall(stream, SLOT, &args![local.addr() + FIELD_3]).u32();
                e.mem.u8(result)
            });
            byte != 0
        });
    e.mem.set_u8(out, u8::from(ok));
    out
}

// Typed from 00d2c960
pub fn hk_liquid_action_apply_action(e: &mut Engine, this: u32, info: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES: u32 = 0x10;
    const COUNT: u32 = 4;
    const FIELD_120: u32 = 0x120;
    const VALUE: u32 = 4;
    const FIELD_E0: u32 = 0xe0;
    const SLOT: u32 = 0x58;
    const FIELD_20: u32 = 0x20;
    let step = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_8));
    let body = e.mem.u32(this + FIELD_18);
    e.with_stack(FRAME_BYTES, |e, copy| {
        for lane in 0..COUNT {
            let value = e.mem.u32((body + FIELD_120) + VALUE * lane);
            e.mem.set_u32(copy.addr() + VALUE * lane, value);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, crate::word_as(body))
        );
        e.vcall(
            body + FIELD_E0,
            SLOT,
            &args![step, this + FIELD_20, copy.addr()],
        );
    });
}

// Typed from 00d2cde0
pub fn hk_cpu_job_thread_pool_process_all_jobs(
    e: &mut Engine,
    this: Ptr,
    job_queue: u32,
    _unused_1: u32,
) {
    const SHARED: u32 = 0x128;
    const PROCESSING: u32 = 0x13c;
    const THREAD_COUNT: u32 = 0x130;
    const FIELD_24: u32 = 0x24;
    let pool = this.addr();
    e.mem.set_u32(pool + SHARED, job_queue);
    e.mem.set_u8(pool + PROCESSING, 1);
    let mut index = e.mem.i32(pool + THREAD_COUNT).wrapping_sub(1);
    while index >= 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_4390,
            crate::havok::lifecycle::hk_semaphore_release(
                e,
                crate::word_as(
                    component_record(pool, u32::from_ne_bytes(index.to_ne_bytes())) + FIELD_24
                ),
                1u32
            )
        );
        index -= 1;
    }
}

// Typed from 00d2e5a0
pub fn hkpbvtreestreamagent_install_table_and_call(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x40;
    const SYMMETRIC_VTABLE: u32 = 0x010c_e874;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x38;
    const CASE: u32 = 2;
    if contact_mgr == 0 {
        let agent = component_allocate_agent(e, ARGUMENT);
        e.inline_helper()
            .call(
                0x00d2_def0,
                &engine_core::args![
                    Ptr::<()>::new(agent),
                    body_b.addr(),
                    body_a.addr(),
                    input,
                    0u32
                ],
            )
            .ptr::<()>();
        e.mem.set_u32(agent, SYMMETRIC_VTABLE);
        return agent;
    }
    let mediator = e.mem.u32(input.addr() + FIELD_10);
    let kind = e.vcall(mediator, SLOT, &args![body_a, body_b, input]).u32();
    match kind {
        1 => {
            let agent = component_allocate_agent(e, ARGUMENT_2);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(agent),crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(contact_mgr)); registers agent, body_a, body_b, input, contact_mgr)
            .u32()
        }
        0 | CASE => {
            let agent = component_allocate_agent(e, ARGUMENT);
            engine_core::abi::RetVal::into_ret(
                e.inline_helper()
                    .call(
                        0x00d2_def0,
                        &engine_core::args![
                            Ptr::<()>::new(agent),
                            body_a.addr(),
                            body_b.addr(),
                            input,
                            contact_mgr
                        ],
                    )
                    .ptr::<()>(),
            )
            .ptr::<()>()
            .addr()
        }
        _ => 0,
    }
}

// Typed from 00d2e7f0
pub fn hkpbvtreestreamagent_install_table_and_call_2(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    contact_mgr: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x40;
    const SYMMETRIC_VTABLE: u32 = 0x010c_e874;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x38;
    const RECORD: u32 = 0x010c_e8b0;
    const CASE: u32 = 2;
    if contact_mgr == 0 {
        let agent = component_allocate_agent(e, ARGUMENT);
        e.inline_helper()
            .call(
                0x00d2_def0,
                &engine_core::args![
                    Ptr::<()>::new(agent),
                    body_b.addr(),
                    body_a.addr(),
                    input,
                    0u32
                ],
            )
            .ptr::<()>();
        e.mem.set_u32(agent, SYMMETRIC_VTABLE);
        return agent;
    }
    let mediator = e.mem.u32(input.addr() + FIELD_10);
    let kind = e.vcall(mediator, SLOT, &args![body_b, body_a, input]).u32();
    match kind {
        1 => {
            let agent = component_allocate_agent(e, ARGUMENT_2);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(agent),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(contact_mgr)));
            e.mem.set_u32(agent, RECORD);
            agent
        }
        0 | CASE => {
            let agent = component_allocate_agent(e, ARGUMENT);
            e.inline_helper()
                .call(
                    0x00d2_def0,
                    &engine_core::args![
                        Ptr::<()>::new(agent),
                        body_b.addr(),
                        body_a.addr(),
                        input,
                        contact_mgr
                    ],
                )
                .ptr::<()>();
            e.mem.set_u32(agent, SYMMETRIC_VTABLE);
            agent
        }
        _ => 0,
    }
}

// Typed from 00d33140
pub fn fill_agent_table(e: &mut Engine, table: Ptr) {
    const FIELD_0: u32 = 0;
    const FUNCTION: u32 = 0x00d3_2b70;
    const FIELD_2C: u32 = 0x2c;
    const FUNCTION_2: u32 = 0x00d3_2cd0;
    const FIELD_28: u32 = 0x28;
    const FUNCTION_3: u32 = 0x00d3_2ca0;
    const FIELD_8: u32 = 8;
    const FUNCTION_4: u32 = 0x00d3_2bd0;
    const FIELD_C: u32 = 0xc;
    const FUNCTION_5: u32 = 0x00d3_2be0;
    const FIELD_10: u32 = 0x10;
    const FUNCTION_6: u32 = 0x00d3_2c00;
    const FIELD_14: u32 = 0x14;
    const FUNCTION_7: u32 = 0x00d3_2c20;
    const FIELD_18: u32 = 0x18;
    const FUNCTION_8: u32 = 0x00d3_2c40;
    const FIELD_1C: u32 = 0x1c;
    const FUNCTION_9: u32 = 0x00d3_2ae0;
    const FIELD_20: u32 = 0x20;
    const FUNCTION_10: u32 = 0x00d3_2b20;
    const FIELD_24: u32 = 0x24;
    const FUNCTION_11: u32 = 0x00d3_2b40;
    const FIELD_4: u32 = 4;
    const FUNCTION_12: u32 = 0x00d3_2ba0;
    const FIELD_30: u32 = 0x30;
    let table = table.addr();
    for (offset, function) in [
        (FIELD_0, FUNCTION),
        (FIELD_2C, FUNCTION_2),
        (FIELD_28, FUNCTION_3),
        (FIELD_8, FUNCTION_4),
        (FIELD_C, FUNCTION_5),
        (FIELD_10, FUNCTION_6),
        (FIELD_14, FUNCTION_7),
        (FIELD_18, FUNCTION_8),
        (FIELD_1C, FUNCTION_9),
        (FIELD_20, FUNCTION_10),
        (FIELD_24, FUNCTION_11),
        (FIELD_4, FUNCTION_12),
    ] {
        e.mem.set_u32(table + offset, function);
    }
    e.mem.set_u8(table + FIELD_30, 1);
}

// Typed from 00d33330
pub fn copy_convex_list_record(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const COUNT_2: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    let (to, from) = (this.addr(), source.addr());
    for offset in [FIELD_0, FIELD_10] {
        for word in 0..COUNT {
            let value = e.mem.u32((from + offset) + VALUE * word);
            e.mem.set_u32((to + offset) + VALUE * word, value);
        }
    }
    for offset in [FIELD_20, FIELD_24, FIELD_30, FIELD_34, FIELD_38, FIELD_3C] {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    for word in 0..COUNT_2 {
        let value = e.mem.u32((from + FIELD_40) + VALUE * word);
        e.mem.set_u32((to + FIELD_40) + VALUE * word, value);
    }
    this
}

// Typed from 00d33600
pub fn update_copy_bytes(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    target: Ptr,
    notifier: Ptr,
) {
    const FIELD_3030: u32 = 0x3030;
    const FIELD_1030: u32 = 0x1030;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x20;
    const FIELD_3050: u32 = 0x3050;
    const FIELD_3010: u32 = 0x3010;
    const FIELD_1010: u32 = 0x1010;
    const FIELD_3080: u32 = 0x3080;
    const ARGUMENT: u32 = 0x1008;
    let me = this.addr();
    let record = target.addr();
    let theirs = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(record + FIELD_3030),
    )));
    let ours = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(me + FIELD_1030),
    )));
    if ours != theirs {
        let key = e.mem.u32(record + FIELD_4);
        e.vcall(notifier.addr(), SLOT, &args![key, record + FIELD_3050]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_3330,
            crate::havok::constraint_context::copy_convex_list_record(
                e,
                crate::word_as(record + FIELD_3010),
                crate::word_as(me + FIELD_1010)
            )
        );
    }
    let head = e.mem.u32(me);
    e.mem.set_u32(record, head);
    let buffer = e.mem.u32(record + FIELD_3080);
    if buffer != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(buffer),
                crate::word_as(me + FIELD_4),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 00d33670
pub fn initialize_2(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const GLOBAL: u32 = 0x0104_da48;
    const FIELD_1030: u32 = 0x1030;
    const FIELD_1050: u32 = 0x1050;
    const FIELD_1054: u32 = 0x1054;
    const SOURCE_OFFSET: u32 = 0x3010;
    const OUR_OFFSET: u32 = 0x1010;
    const SOURCE_OFFSET_2: u32 = 0x3020;
    const OUR_OFFSET_2: u32 = 0x1020;
    const COUNT: u32 = 4;
    const STEP: u32 = 4;
    const SOURCE_OFFSET_3: u32 = 0x3030;
    const OUR_OFFSET_3: u32 = 0x1030;
    const SOURCE_OFFSET_4: u32 = 0x3034;
    const OUR_OFFSET_4: u32 = 0x1034;
    const SOURCE_OFFSET_5: u32 = 0x3040;
    const OUR_OFFSET_5: u32 = 0x1040;
    const SOURCE_OFFSET_6: u32 = 0x3044;
    const OUR_OFFSET_6: u32 = 0x1044;
    const SOURCE_OFFSET_7: u32 = 0x3048;
    const OUR_OFFSET_7: u32 = 0x1048;
    const SOURCE_OFFSET_8: u32 = 0x304c;
    const OUR_OFFSET_8: u32 = 0x104c;
    const COUNT_2: u32 = 0xc;
    const FIELD_3050: u32 = 0x3050;
    const FIELD_3080: u32 = 0x3080;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x1008;
    let me = this.addr();
    let from = source.addr();
    let head = e.mem.u32(from);
    let large = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
    e.mem.set_u32(me + FIELD_1030, large);
    e.mem.set_u32(me, head);
    e.mem.set_u32(me + FIELD_1050, 0);
    e.mem.set_u32(me + FIELD_1054, 0);
    for (source_offset, our_offset) in
        [(SOURCE_OFFSET, OUR_OFFSET), (SOURCE_OFFSET_2, OUR_OFFSET_2)]
    {
        for lane in 0..COUNT {
            let value = e.mem.u32((from + source_offset) + lane * STEP);
            e.mem.set_u32((me + our_offset) + lane * STEP, value);
        }
    }
    for (source_offset, our_offset) in [
        (SOURCE_OFFSET_3, OUR_OFFSET_3),
        (SOURCE_OFFSET_4, OUR_OFFSET_4),
        (SOURCE_OFFSET_5, OUR_OFFSET_5),
        (SOURCE_OFFSET_6, OUR_OFFSET_6),
        (SOURCE_OFFSET_7, OUR_OFFSET_7),
        (SOURCE_OFFSET_8, OUR_OFFSET_8),
    ] {
        let value = e.mem.u32(from + source_offset);
        e.mem.set_u32(me + our_offset, value);
    }
    for word in 0..COUNT_2 {
        let value = e.mem.u32((from + FIELD_3050) + word * STEP);
        e.mem.set_u32((me + FIELD_1050) + word * STEP, value);
    }
    let buffer = e.mem.u32(from + FIELD_3080);
    if buffer != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(me + FIELD_4),
                crate::word_as(buffer),
                crate::word_as(ARGUMENT)
            )
        );
    }
    this
}

// Typed from 00d33dd0
pub fn hkpconvexlistagent_construct(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x38;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x90;
    const CONVEX_LIST_FACTORY_VTABLE: u32 = 0x010c_ec68;
    const CASE: u32 = 2;
    const ARGUMENT_3: u32 = 0x80;
    const GSKF_AGENT_VTABLE: u32 = 0x010c_eb94;
    let (a1, a2, a3) = (first.addr(), second.addr(), third.addr());
    if fourth == 0 {
        let block = component_allocate_block(e, ARGUMENT);
        return engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a1),crate::word_as(a2),crate::word_as(a3),crate::word_as(0u32)); registers block, a1, a2, a3, 0u32)
            .ptr::<()>();
    }
    let owner = e.mem.u32(a3 + FIELD_10);
    match e.vcall(owner, SLOT, &args![a1, a2, a3]).u32() {
        0 => {
            let block = component_allocate_block(e, ARGUMENT_2);
            e.inline_helper()
                .call(
                    0x00d3_3940,
                    &engine_core::args![Ptr::<()>::new(block), second, first, third, fourth],
                )
                .ptr::<()>();
            e.mem.set_u32(block, CONVEX_LIST_FACTORY_VTABLE);
            Ptr::<()>::new(block)
        }
        1 => {
            let block = component_allocate_block(e, ARGUMENT);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a1),crate::word_as(a2),crate::word_as(a3),crate::word_as(fourth)); registers block, a1, a2, a3, fourth)
                .ptr::<()>()
        }
        CASE => {
            let block = component_allocate_block(e, ARGUMENT_3);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00da_cbd0,
                crate::havok::lifecycle::hkp_gskf_agent_construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(a1),
                    crate::word_as(a2),
                    crate::word_as(fourth)
                )
            );
            e.mem.set_u32(block, GSKF_AGENT_VTABLE);
            Ptr::<()>::new(block)
        }
        _ => Ptr::<()>::new(0),
    }
}

// Typed from 00d343f0
pub fn hkpconvexlistagent_construct_2(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x38;
    const SIMPLE_AGENT_VTABLE: u32 = 0x010c_e8b0;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x90;
    const CASE: u32 = 2;
    const ARGUMENT_3: u32 = 0x80;
    const GSKF_AGENT_VTABLE: u32 = 0x010c_eb94;
    let (a1, a2, a3) = (first.addr(), second.addr(), third.addr());
    if fourth == 0 {
        let block = component_allocate_block(e, ARGUMENT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a2),crate::word_as(a1),crate::word_as(a3),crate::word_as(0u32)));
        e.mem.set_u32(block, SIMPLE_AGENT_VTABLE);
        return Ptr::<()>::new(block);
    }
    let owner = e.mem.u32(a3 + FIELD_10);
    match e.vcall(owner, SLOT, &args![a2, a1, a3]).u32() {
        0 => {
            let block = component_allocate_block(e, ARGUMENT_2);
            engine_core::abi::RetVal::into_ret(
                e.inline_helper()
                    .call(
                        0x00d3_3940,
                        &engine_core::args![Ptr::<()>::new(block), first, second, third, fourth],
                    )
                    .ptr::<()>(),
            )
            .ptr::<()>()
        }
        1 => {
            let block = component_allocate_block(e, ARGUMENT);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a2),crate::word_as(a1),crate::word_as(a3),crate::word_as(fourth)));
            e.mem.set_u32(block, SIMPLE_AGENT_VTABLE);
            Ptr::<()>::new(block)
        }
        CASE => {
            let block = component_allocate_block(e, ARGUMENT_3);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00da_cbd0,
                crate::havok::lifecycle::hkp_gskf_agent_construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(a1),
                    crate::word_as(a2),
                    crate::word_as(fourth)
                )
            );
            e.mem.set_u32(block, GSKF_AGENT_VTABLE);
            Ptr::<()>::new(block)
        }
        _ => Ptr::<()>::new(0),
    }
}

// Typed from 00d34510
pub fn hkpconvexlistagent_construct_3(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x38;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x90;
    const CONVEX_LIST_FACTORY_VTABLE: u32 = 0x010c_ec68;
    const CASE: u32 = 2;
    const SIMPLE_AGENT_VTABLE: u32 = 0x010c_e8b0;
    const ARGUMENT_3: u32 = 0x80;
    const GSKF_AGENT_VTABLE: u32 = 0x010c_eb94;
    let (a1, a2, a3) = (first.addr(), second.addr(), third.addr());
    if fourth == 0 {
        let block = component_allocate_block(e, ARGUMENT);
        return engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a1),crate::word_as(a2),crate::word_as(a3),crate::word_as(0u32)); registers block, a1, a2, a3, 0u32)
            .ptr::<()>();
    }
    let owner = e.mem.u32(a3 + FIELD_10);
    match e.vcall(owner, SLOT, &args![a1, a2, a3]).u32() {
        0 => {
            let block = component_allocate_block(e, ARGUMENT_2);
            e.inline_helper()
                .call(
                    0x00d3_3940,
                    &engine_core::args![Ptr::<()>::new(block), second, first, third, fourth],
                )
                .ptr::<()>();
            e.mem.set_u32(block, CONVEX_LIST_FACTORY_VTABLE);
            Ptr::<()>::new(block)
        }
        1 => {
            let block = component_allocate_block(e, ARGUMENT);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a1),crate::word_as(a2),crate::word_as(a3),crate::word_as(fourth)); registers block, a1, a2, a3, fourth)
                .ptr::<()>()
        }
        CASE => {
            let owner = e.mem.u32(a3 + FIELD_10);
            match e.vcall(owner, SLOT, &args![a2, a1, a3]).u32() {
                0 => {
                    let block = component_allocate_block(e, ARGUMENT_2);
                    engine_core::abi::RetVal::into_ret(
                        e.inline_helper()
                            .call(
                                0x00d3_3940,
                                &engine_core::args![
                                    Ptr::<()>::new(block),
                                    first,
                                    second,
                                    third,
                                    fourth
                                ],
                            )
                            .ptr::<()>(),
                    )
                    .ptr::<()>()
                }
                1 => {
                    let block = component_allocate_block(e, ARGUMENT);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_40f0, crate::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(e,crate::word_as(block),crate::word_as(a2),crate::word_as(a1),crate::word_as(a3),crate::word_as(fourth)));
                    e.mem.set_u32(block, SIMPLE_AGENT_VTABLE);
                    Ptr::<()>::new(block)
                }
                CASE => {
                    let block = component_allocate_block(e, ARGUMENT_3);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00da_cbd0,
                        crate::havok::lifecycle::hkp_gskf_agent_construct(
                            e,
                            crate::word_as(block),
                            crate::word_as(a1),
                            crate::word_as(a2),
                            crate::word_as(fourth)
                        )
                    );
                    e.mem.set_u32(block, GSKF_AGENT_VTABLE);
                    Ptr::<()>::new(block)
                }
                _ => Ptr::<()>::new(0),
            }
        }
        _ => Ptr::<()>::new(0),
    }
}

// Typed from 00d36270
pub fn hkpcollectioncollectionagent3_initialize_offset(e: &mut Engine, entry: Ptr) {
    const FIELD_0: u32 = 0;
    const WORD: u32 = 0x00da_6fa0;
    const FIELD_2C: u32 = 0x2c;
    const WORD_2: u32 = 0x00d3_5770;
    const FIELD_28: u32 = 0x28;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const WORD_3: u32 = 0x00d3_4db0;
    const FIELD_1C: u32 = 0x1c;
    const WORD_4: u32 = 0x00d3_4d30;
    const FIELD_20: u32 = 0x20;
    const WORD_5: u32 = 0x00d3_4d60;
    const FIELD_24: u32 = 0x24;
    const WORD_6: u32 = 0x00d3_4d80;
    const FIELD_4: u32 = 4;
    const WORD_7: u32 = 0x00da_6dc0;
    const FIELD_30: u32 = 0x30;
    let entry = entry.addr();
    for (offset, word) in [
        (FIELD_0, WORD),
        (FIELD_2C, WORD_2),
        (FIELD_28, 0),
        (FIELD_8, 0),
        (FIELD_C, 0),
        (FIELD_10, 0),
        (FIELD_14, 0),
        (FIELD_18, WORD_3),
        (FIELD_1C, WORD_4),
        (FIELD_20, WORD_5),
        (FIELD_24, WORD_6),
        (FIELD_4, WORD_7),
    ] {
        e.mem.set_u32(entry + offset, word);
    }
    e.mem.set_u8(entry + FIELD_30, 1);
}

// Typed from 00d362c0
pub fn hkpcollectioncollectionagent3_update_register_agent3(e: &mut Engine, dispatcher: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const ARGUMENT: u32 = 8;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const TYPE_A: u32 = 7;
    const TYPE_B: u32 = 8;
    const TYPE_A_2: u32 = 8;
    const TYPE_B_2: u32 = 7;
    const DISPATCHER_AGENT3: u32 = 0x1e22;
    const AGENT3_READY: u32 = 0x0126_8ad5;
    e.with_stack(FRAME_BYTES, |e, entry| {
        let entry = entry.addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_6270,
            crate::havok::constraint_context::hkpcollectioncollectionagent3_initialize_offset(
                e,
                crate::word_as(Ptr::<()>::new(entry))
            ); inline);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(dispatcher),
                crate::word_as(entry),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT)
            )
        );
        e.mem.set_u8(entry + FIELD_31, 1);
        e.mem.set_u8(entry + FIELD_32, 1);
        for (type_a, type_b) in [(TYPE_A, TYPE_B), (TYPE_A_2, TYPE_B_2), (TYPE_A, TYPE_B_2)] {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bd60,
                crate::havok::collision_manifolds::register_symmetric_agent(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(entry),
                    crate::word_as(type_a),
                    crate::word_as(type_b)
                )
            );
        }
    });
    e.mem.set_u8(dispatcher.addr() + DISPATCHER_AGENT3, 1);
    e.mem.set_u8(AGENT3_READY, 1);
}

// Typed from 00d39840
pub fn update_frame_bytes(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const FIELD_0: u32 = 0;
    const FUNCTION: u32 = 0x00d3_90a0;
    const FIELD_2C: u32 = 0x2c;
    const FUNCTION_2: u32 = 0x00d3_9390;
    const FIELD_28: u32 = 0x28;
    const FUNCTION_3: u32 = 0x00d3_9150;
    const FIELD_8: u32 = 8;
    const FUNCTION_4: u32 = 0x00d3_90e0;
    const FIELD_C: u32 = 0xc;
    const FUNCTION_5: u32 = 0x00d3_9030;
    const FIELD_10: u32 = 0x10;
    const FUNCTION_6: u32 = 0x00d3_9060;
    const FIELD_14: u32 = 0x14;
    const FUNCTION_7: u32 = 0x00d3_9090;
    const FIELD_4: u32 = 4;
    const FUNCTION_8: u32 = 0x00d3_9130;
    const ARGUMENT: u32 = 5;
    const ARGUMENT_2: u32 = 3;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_31, 0);
        e.mem.set_u8(r + FIELD_32, 0);
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24] {
            e.mem.set_u32(r + offset, 0);
        }
        e.mem.set_u8(r + FIELD_30, 0);
        for (offset, function) in [
            (FIELD_0, FUNCTION),
            (FIELD_2C, FUNCTION_2),
            (FIELD_28, FUNCTION_3),
            (FIELD_8, FUNCTION_4),
            (FIELD_C, FUNCTION_5),
            (FIELD_10, FUNCTION_6),
            (FIELD_14, FUNCTION_7),
            (FIELD_4, FUNCTION_8),
        ] {
            e.mem.set_u32(r + offset, function);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT_2)
            )
        );
    });
}

// Typed from 00d3cef0
pub fn hkpsphereboxagent_update_register_agent(e: &mut Engine, registry: u32) {
    const FRAME_BYTES: u32 = 0x18;
    const CREATE_AGENT: u32 = 0x00d3_c400;
    const SYMMETRIC_PENETRATIONS: u32 = 0x00d3_cfc0;
    const SYMMETRIC_CLOSEST_POINTS: u32 = 0x00d3_d040;
    const SYMMETRIC_IS_PENETRATING: u32 = 0x00d3_ac80;
    const VALUE_3: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const ARGUMENT: u32 = 4;
    const CREATE_BRIDGE_AGENT: u32 = 0x00d3_c380;
    const STATIC_PENETRATIONS: u32 = 0x00d3_c440;
    const STATIC_CLOSEST_POINTS: u32 = 0x00d3_cc00;
    const BRIDGE_IS_PENETRATING: u32 = 0x00da_f8e0;
    e.with_stack(FRAME_BYTES, |e, entry| {
        let base = entry.addr();
        for (slot, target) in (0u32..).zip([
            CREATE_AGENT,
            SYMMETRIC_PENETRATIONS,
            SYMMETRIC_CLOSEST_POINTS,
            SYMMETRIC_IS_PENETRATING,
        ]) {
            e.mem.set_u32(base + VALUE_3 * slot, target);
        }
        e.mem.set_u8(base + FIELD_10, 1);
        e.mem.set_u8(base + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(registry),
                crate::word_as(entry),
                crate::word_as(ARGUMENT),
                crate::word_as(1u32)
            )
        );
        for (slot, target) in (0u32..).zip([
            CREATE_BRIDGE_AGENT,
            STATIC_PENETRATIONS,
            STATIC_CLOSEST_POINTS,
            BRIDGE_IS_PENETRATING,
        ]) {
            e.mem.set_u32(base + VALUE_3 * slot, target);
        }
        e.mem.set_u8(base + FIELD_10, 0);
        e.mem.set_u8(base + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(registry),
                crate::word_as(entry),
                crate::word_as(1u32),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d41710
pub fn update_frame_bytes_2(e: &mut Engine, queue: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_32: u32 = 0x32;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_0: u32 = 0;
    const FUNCTION: u32 = 0x00d4_0b90;
    const FIELD_2C: u32 = 0x2c;
    const FUNCTION_2: u32 = 0x00d4_0d80;
    const FIELD_28: u32 = 0x28;
    const FUNCTION_3: u32 = 0x00d4_1930;
    const FIELD_8: u32 = 8;
    const FUNCTION_4: u32 = 0x00d4_1860;
    const FIELD_C: u32 = 0xc;
    const FUNCTION_5: u32 = 0x00d4_17b0;
    const FIELD_10: u32 = 0x10;
    const FUNCTION_6: u32 = 0x00d4_17f0;
    const FIELD_14: u32 = 0x14;
    const FUNCTION_7: u32 = 0x00d4_1830;
    const FIELD_4: u32 = 4;
    const FUNCTION_8: u32 = 0x00d4_18b0;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 0x12;
    e.with_stack(FRAME_BYTES, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + FIELD_32, 0);
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24] {
            e.mem.set_u32(r + offset, 0);
        }
        for (offset, function) in [
            (FIELD_0, FUNCTION),
            (FIELD_2C, FUNCTION_2),
            (FIELD_28, FUNCTION_3),
            (FIELD_8, FUNCTION_4),
            (FIELD_C, FUNCTION_5),
            (FIELD_10, FUNCTION_6),
            (FIELD_14, FUNCTION_7),
            (FIELD_4, FUNCTION_8),
        ] {
            e.mem.set_u32(r + offset, function);
        }
        e.mem.set_u8(r + FIELD_30, 1);
        e.mem.set_u8(r + FIELD_31, 1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT_2)
            )
        );
        e.mem.set_u8(r + FIELD_32, 1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(queue),
                crate::word_as(record),
                crate::word_as(ARGUMENT_2),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00d41860
pub fn hkp_pred_gsk_agent3_cleanup(e: &mut Engine, entry: Ptr, data: Ptr, a: u32, b: u32) -> u32 {
    const CACHE: u32 = 0xc;
    const FIELD_2: u32 = 2;
    let (entry, data) = (entry.addr(), data.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_d640,
        crate::havok::gsk_contacts::hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(
            e,
            crate::word_as(data + CACHE),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
    let next = component_end_of_block(e, data);
    e.mem.set_u8(entry + FIELD_2, 0);
    next
}

// Typed from 00d426b0
pub fn hkp_phantom_agent_cleanup(e: &mut Engine, this: Ptr, _unused: u32) {
    const FIELD_1C: u32 = 0x1c;
    const PHANTOM_CALLBACK_TYPE: u32 = 0x1d;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const SLOT_2: u32 = 0;
    let me = this.addr();
    if e.mem.u32(me + FIELD_1C) == PHANTOM_CALLBACK_TYPE {
        let target = e.mem.u32(me + FIELD_14);
        let (first, second) = (e.mem.u32(me + FIELD_C), e.mem.u32(me + FIELD_10));
        e.vcall(target, SLOT, &args![first, second]);
    }
    if e.mem.u32(me + FIELD_20) == PHANTOM_CALLBACK_TYPE {
        let target = e.mem.u32(me + FIELD_18);
        let (first, second) = (e.mem.u32(me + FIELD_C), e.mem.u32(me + FIELD_10));
        e.vcall(target, SLOT, &args![second, first]);
    }
    e.vcall(me, SLOT_2, &args![1u32]);
}

// Typed from 00d46410
pub fn invoke_second(e: &mut Engine, table: Ptr) {
    const SECOND: u32 = 0x12;
    const FIRST: u32 = 3;
    const FIRST_2: u32 = 4;
    const FIRST_3: u32 = 5;
    const FIRST_4: u32 = 2;
    const FIRST_5: u32 = 6;
    const FIRST_6: u32 = 0xb;
    const FIRST_7: u32 = 0xc;
    const FIRST_8: u32 = 0x14;
    const FIRST_9: u32 = 0x17;
    const SECOND_2: u32 = 7;
    const FIRST_10: u32 = 9;
    const FIRST_11: u32 = 0xe;
    const FIRST_12: u32 = 0x10;
    const FIRST_13: u32 = 0x1e;
    const FIRST_14: u32 = 0x1f;
    const FIRST_15: u32 = 0xa;
    const SECOND_3: u32 = 8;
    const FIRST_16: u32 = 0x12;
    const SECOND_4: u32 = 0x1a;
    const FIRST_17: u32 = 0x1c;
    const SECOND_5: u32 = 0x19;
    const FIRST_18: u32 = 0xd;
    for (first, second) in [
        (1, SECOND),
        (FIRST, SECOND),
        (FIRST_2, SECOND),
        (FIRST_3, SECOND),
        (FIRST_4, SECOND),
        (FIRST_5, SECOND),
        (FIRST_6, SECOND),
        (FIRST_7, SECOND),
        (FIRST_8, SECOND),
        (FIRST_9, SECOND_2),
        (FIRST_10, SECOND_2),
        (FIRST_11, SECOND_2),
        (FIRST_12, SECOND_2),
        (FIRST_13, SECOND_2),
        (FIRST_14, SECOND_2),
        (FIRST_15, SECOND_3),
        (FIRST_16, SECOND_4),
        (FIRST_17, SECOND_5),
        (FIRST_18, SECOND_5),
    ] {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bf60,
            crate::havok::collision_manifolds::register_alternate_shape(
                e,
                crate::word_as(table),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
}

// Typed from 00d46920
pub fn array_stream_writer_write(e: &mut Engine, this: Ptr, source: u32, count: i32) -> i32 {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    let w = this.addr();
    let array = e.mem.u32(w + FIELD_8);
    let size = e.mem.u32(array + FIELD_4);
    let remaining = i32::from_ne_bytes(size.wrapping_sub(e.mem.u32(w + FIELD_C)).to_ne_bytes());
    if count > remaining {
        let end = size
            .wrapping_sub(u32::from_ne_bytes(remaining.to_ne_bytes()))
            .wrapping_add(u32::from_ne_bytes(count.to_ne_bytes()));
        component_reserve_at_least(
            e,
            array,
            i32::from_ne_bytes(end.wrapping_add(1).to_ne_bytes()),
        );
        let array = e.mem.u32(w + FIELD_8);
        e.mem.set_u32(array + FIELD_4, end);
        let data = e.mem.u32(e.mem.u32(w + FIELD_8));
        e.mem.set_u8(end.wrapping_add(data), 0);
    } else {
        let capacity =
            i32::from_ne_bytes((e.mem.u32(array + FIELD_8) & CAPACITY_MASK).to_ne_bytes());
        if capacity > i32::from_ne_bytes(size.to_ne_bytes()) {
            let data = e.mem.u32(array);
            e.mem.set_u8(size.wrapping_add(data), 0);
        }
    }
    let destination = e
        .mem
        .u32(e.mem.u32(w + FIELD_8))
        .wrapping_add(e.mem.u32(w + FIELD_C));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(u32::from_ne_bytes(count.to_ne_bytes()))
        )
    );
    e.mem.set_u32(
        w + FIELD_C,
        e.mem
            .u32(w + FIELD_C)
            .wrapping_add(u32::from_ne_bytes(count.to_ne_bytes())),
    );
    count
}

// Typed from 00d46b30
pub fn array_stream_writer_seek(e: &mut Engine, this: Ptr, offset: i32, whence: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const CASE: u32 = 2;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let w = this.addr();
    let mut target = i32::from_ne_bytes(e.mem.u32(w + FIELD_C).to_ne_bytes());
    match whence {
        0 => target = offset,
        1 => target = target.wrapping_add(offset),
        CASE => {
            let array = e.mem.u32(w + FIELD_8);
            target =
                (i32::from_ne_bytes(e.mem.u32(array + FIELD_4).to_ne_bytes())).wrapping_sub(offset);
        }
        _ => {}
    };
    if target < 0 {
        return 1;
    }
    let array = e.mem.u32(w + FIELD_8);
    if target > i32::from_ne_bytes(e.mem.u32(array + FIELD_4).to_ne_bytes()) {
        let needed = target.wrapping_add(1);
        component_reserve_at_least(e, array, needed);
        let size = e.mem.u32(array + FIELD_4);
        let data = e.mem.u32(array);
        let extra = i32::from_ne_bytes(
            ((u32::from_ne_bytes(needed.to_ne_bytes())).wrapping_sub(size)).to_ne_bytes(),
        );
        if extra > 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(data.wrapping_add(size)),
                    0u32,
                    crate::word_as(u32::from_ne_bytes(extra.to_ne_bytes()))
                )
            );
        }
        e.mem
            .set_u32(array + FIELD_4, u32::from_ne_bytes(needed.to_ne_bytes()));
        let array = e.mem.u32(w + FIELD_8);
        e.mem
            .set_u32(array + FIELD_4, u32::from_ne_bytes(target.to_ne_bytes()));
    }
    e.mem
        .set_u32(w + FIELD_C, u32::from_ne_bytes(target.to_ne_bytes()));
    0
}

// Typed from 00d471c0
pub fn hk_class_get_default(e: &mut Engine, this: Ptr, index: i32, writer: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let default_slot = frame;
        let member_slot = frame.byte_add(FIELD_4);
        let failed = e
            .inline_helper()
            .call(0x00d4_7130, &args![this, index, default_slot, member_slot])
            .u32();
        if failed != 0 {
            return failed;
        }
        let member = e.mem.u32(member_slot.addr());
        let default_address = e.mem.u32(default_slot.addr());
        let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(member)); registers member).u32();
        e.vcall(writer.addr(), SLOT, &args![default_address, size]);
        0
    })
}

// Typed from 00d49600
pub fn sample_stored_height(e: &mut Engine, this: Ptr, x: u32, z: u32) -> f32 {
    const FIELD_68: u32 = 0x68;
    const FIELD_60: u32 = 0x60;
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 2;
    const STRIDE_2: u32 = 4;
    const STEP: u32 = 8;
    const FIELD_6C: u32 = 0x6c;
    let object = this.addr();
    let rows = e.mem.u32(object + FIELD_68);
    let samples = e.mem.u32(object + FIELD_60);
    let columns = e.mem.u32(object + FIELD_10);
    let index = rows.wrapping_sub(z).wrapping_mul(columns).wrapping_add(x);
    let entry = index.wrapping_add(index.wrapping_mul(STRIDE));
    let at = samples
        .wrapping_add(entry.wrapping_mul(STRIDE_2))
        .wrapping_add(STEP);
    let sum =
        (x87_step(f64::from(e.mem.f32(at))) + f64::from(e.mem.f32(object + FIELD_6C))).value();
    crate::native::to_float(sum)
}

// Typed from 00d49c20
pub fn hkpstorageextendedmeshshape_get_step(_e: &mut Engine, count: u32, units: u32) -> u32 {
    const STEP: u32 = 2;
    const STRIDE: u32 = 2;
    const STRIDE_2: u32 = 4;
    match units.wrapping_sub(1) {
        0 => count.wrapping_add(STEP),
        1 => count.wrapping_mul(STRIDE).wrapping_add(1),
        _ => count.wrapping_mul(STRIDE_2),
    }
}

// Typed from 00d4ac70
pub fn hkpstorageextendedmeshshape_destruct(e: &mut Engine, this: Ptr) {
    const SHAPES_STORAGE_VTABLE: u32 = 0x010c_fd10;
    const ARRAY: u32 = 0x20;
    const SCALE: u32 = 2;
    const ARRAY_2: u32 = 0x14;
    const SCALE_2: u32 = 0xc;
    const ARRAY_3: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let object = this.addr();
    e.mem.set_u32(object, SHAPES_STORAGE_VTABLE);
    for (array, scale) in [(ARRAY, SCALE), (ARRAY_2, SCALE_2), (ARRAY_3, 1)] {
        let allocator = component_allocator(e);
        component_release_storage(e, allocator, object + array, scale);
    }
    e.mem.set_u32(object, BASE_VTABLE);
}

// Typed from 00d4b390
pub fn get_step(_e: &mut Engine, kind: u32, count: u32) -> u32 {
    const STEP: u32 = 2;
    const CASE: u32 = 2;
    const STRIDE: u32 = 2;
    match kind {
        1 => count.wrapping_add(STEP),
        CASE => count.wrapping_add(count).wrapping_add(1),
        _ => count.wrapping_add(count.wrapping_mul(STRIDE)),
    }
}

// Typed from 00d4bc00
pub fn hkpstoragemeshshape_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010d_052c;
    const SIZE: u32 = 0x48;
    const ELEMENT: u32 = 2;
    const SIZE_2: u32 = 0x3c;
    const ELEMENT_2: u32 = 4;
    const SIZE_3: u32 = 0x30;
    const SIZE_4: u32 = 0x24;
    const SIZE_5: u32 = 0x18;
    const SIZE_6: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x8000_0000;
    const STEP: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK_2: u32 = 0x3fff_ffff;
    const RECORD_2: u32 = 0x8000_0000;
    const RECORD_3: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    for (size, element) in [
        (SIZE, ELEMENT),
        (SIZE_2, ELEMENT_2),
        (SIZE_3, 1),
        (SIZE_4, ELEMENT_2),
        (SIZE_5, ELEMENT),
        (SIZE_6, ELEMENT_2),
    ] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let capacity = e.mem.u32((base + size) + FIELD_4);
        e.mem.set_u32(base + size, 0);
        if (capacity & MASK) == 0 {
            let data = e.mem.u32((base + size) - STEP);
            e.vcall(
                allocator,
                SLOT,
                &args![data, (capacity & MASK_2).wrapping_mul(element)],
            );
        }
        e.mem.set_u32((base + size) - STEP, 0);
        e.mem.set_u32((base + size) + FIELD_4, RECORD_2);
    }
    e.mem.set_u32(base, RECORD_3);
}

// Typed from 00d4f0c0
pub fn hkp_stiff_spring_constraint_data_is_valid(e: &mut Engine, this: Ptr, valid: Ptr) -> u32 {
    const FIELD_44: u32 = 0x44;
    let positive = 0.0f32 < (e.mem.f32(this.addr() + FIELD_44));
    e.mem.set_u8(valid.addr(), u8::from(positive));
    valid.addr()
}

// Typed from 00d4f7f0
pub fn initialize_from(e: &mut Engine, this: Ptr, out: Ptr) {
    const FROM: u32 = 0x20;
    const FROM_2: u32 = 0x30;
    const TO: u32 = 0x10;
    const FROM_3: u32 = 0x40;
    const TO_2: u32 = 0x20;
    const COUNT: u32 = 4;
    const STEP: u32 = 4;
    for (from, to) in [(FROM, 0), (FROM_2, TO), (FROM_3, TO_2)] {
        for lane in 0..COUNT {
            let bits = e.mem.u32((this.addr() + from) + lane * STEP);
            e.mem.set_u32((out.addr() + to) + lane * STEP, bits);
        }
    }
}

// Typed from 00d4f820
pub fn initialize_from_2(e: &mut Engine, this: Ptr, out: Ptr) {
    const FROM: u32 = 0x50;
    const FROM_2: u32 = 0x60;
    const TO: u32 = 0x10;
    const FROM_3: u32 = 0x70;
    const TO_2: u32 = 0x20;
    const COUNT: u32 = 4;
    const STEP: u32 = 4;
    for (from, to) in [(FROM, 0), (FROM_2, TO), (FROM_3, TO_2)] {
        for lane in 0..COUNT {
            let bits = e.mem.u32((this.addr() + from) + lane * STEP);
            e.mem.set_u32((out.addr() + to) + lane * STEP, bits);
        }
    }
}

// Typed from 00d50000
pub fn hk_generic_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    )
}

// Typed from 00d50010
pub fn hk_generic_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    )
}

// Typed from 00d50020
pub fn bhk_generic_constraint_destruct(e: &mut Engine, this: Ptr) {
    const GENERIC_VTABLE: u32 = 0x010c_9e5c;
    const GENERIC_COUNT: u32 = 0x0126_8f74;
    e.mem.set_u32(this.addr(), GENERIC_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(GENERIC_COUNT);
    e.mem.set_u32(GENERIC_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00d50090
pub fn hk_generic_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
) -> u32 {
    const GENERIC_DATA_SIZE: u32 = 0x58;
    {
        let clone_generic_data_data = data;
        let (word, saved) = super::actions::enter_scope(e);
        let data = if clone_generic_data_data == 0 {
            let block = component_havok_allocate(e, GENERIC_DATA_SIZE);
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d5_0c90,
                crate::havok::collision_agents::hkp_generic_constraint_data(
                    e,
                    crate::word_as(block)
                )
            ))
            .ptr::<()>()
            .addr()
        } else {
            clone_generic_data_data
        };
        let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a1b0, crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(e, crate::word_as(this), crate::word_as(data), crate::word_as(context)); registers this, data, context).u32();
        e.mem.set_u32(word, saved);
        result
    }
}

// Typed from 00d502d0
pub fn bhk_generic_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const GENERIC_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f38;
    component_create_cinfo_block(e, this, created, ARGUMENT, GENERIC_CINFO_BLOCK_VTABLE)
}

// Typed from 00d51620
pub fn hkpgenericconstraintdata_update_memory_router(e: &mut Engine, this: Ptr) {
    const ARRAY: u32 = 0x34;
    const SHIFT: u32 = 2;
    const ARRAY_2: u32 = 0x28;
    const ARRAY_3: u32 = 0x1c;
    const ARRAY_4: u32 = 0x10;
    const SHIFT_2: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const MASK_2: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let t = this.addr();
    for (array, shift) in [
        (ARRAY, SHIFT),
        (ARRAY_2, SHIFT),
        (ARRAY_3, SHIFT),
        (ARRAY_4, SHIFT_2),
    ] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let capacity = e.mem.u32((t + array) + FIELD_8);
        e.mem.set_u32((t + array) + FIELD_4, 0);
        if (capacity & MASK) == 0 {
            let block = e.mem.u32(t + array);
            e.vcall(allocator, SLOT, &args![block, (capacity & MASK_2) << shift]);
        }
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32((t + array) + FIELD_8, RECORD);
    }
}

// Typed from 00d51b30
pub fn update_argument(e: &mut Engine, this: Ptr, value: u32) {
    const ARGUMENT: u32 = 6;
    const STEP: u32 = 4;
    const SCHEME_COUNT_A: u32 = 8;
    const SCHEME_COUNT_B: u32 = 0xc;
    const SCHEME_SIZE: u32 = 4;
    const ARGUMENT_2: u32 = 0x30;
    component_push_command_pair(e, this, ARGUMENT, value);
    let scheme = e.mem.u32(this.addr().wrapping_add(STEP));
    component_add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), 1);
    component_add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), 1);
    component_add_to(e, scheme.wrapping_add(SCHEME_SIZE), ARGUMENT_2);
}

// Typed from 00d51bc0
pub fn update_argument_2(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 7;
    const COUNT: u32 = 3;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0x30;
    component_push_command(e, this, ARGUMENT);
    for _ in 0..COUNT {
        let scheme = e.mem.u32(this.addr().wrapping_add(STEP));
        component_add_costs(e, scheme, ARGUMENT_2, 1, 1);
    }
}

// Typed from 00d51ef0
pub fn update_argument_3(e: &mut Engine, this: Ptr, value: u32) {
    const ARGUMENT: u32 = 0xc;
    const COUNT: u32 = 2;
    const STEP: u32 = 4;
    const SCHEME_COUNT_A: u32 = 8;
    const SCHEME_COUNT_B: u32 = 0xc;
    const SCHEME_SIZE: u32 = 4;
    const ARGUMENT_2: u32 = 0x30;
    component_push_command_pair(e, this, ARGUMENT, value);
    for _ in 0..COUNT {
        let scheme = e.mem.u32(this.addr().wrapping_add(STEP));
        component_add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), 1);
        component_add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), 1);
        component_add_to(e, scheme.wrapping_add(SCHEME_SIZE), ARGUMENT_2);
    }
}

// Typed from 00d51f90
pub fn update_argument_4(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xd;
    const COUNT: u32 = 3;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0x30;
    component_push_command(e, this, ARGUMENT);
    for _ in 0..COUNT {
        let scheme = e.mem.u32(this.addr().wrapping_add(STEP));
        component_add_costs(e, scheme, ARGUMENT_2, 1, 1);
    }
}

// Typed from 00d52140
pub fn update_set_transformed_inverse_pos(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    point: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 0xf0;
    const STEP_2: u32 = 0x18;
    const STEP_3: u32 = 0x19;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let (first_local, second_local) = (frame, frame.byte_add(FIELD_10));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                crate::word_as(first_local),
                crate::word_as(first.addr().wrapping_add(STEP)),
                crate::word_as(point)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                crate::word_as(second_local),
                crate::word_as(second.addr().wrapping_add(STEP)),
                crate::word_as(point)
            )
        );
        let old = e
            .inline_helper()
            .call(0x00d5_2000, &args![this, first_local])
            .u32();
        e.inline_helper()
            .call(0x00d5_20a0, &args![this, second_local]);
        e.mem.set_u8(this.addr().wrapping_add(STEP_2), 1);
        e.mem.set_u8(this.addr().wrapping_add(STEP_3), 1);
        old
    })
}

// Typed from 00d52f50
pub fn hkp_hinge_limits_data_is_valid(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
    const FRAME_BYTES: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const FIELD_50: u32 = 0x50;
    const FIELD_1: u32 = 1;
    let tolerance = engine_core::x87::x87_quiet_bits(e.mem.u32(ORTHONORMAL_TOLERANCE));
    let valid = e.with_stack(FRAME_BYTES, |e, results| {
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(this.addr() + FIELD_20),crate::word_as(results.addr()),crate::word_as(tolerance)); registers this.addr() + FIELD_20, results.addr(), tolerance)
            .u32();
        if e.mem.u8(first) == 0 {
            return false;
        }
        let tolerance = engine_core::x87::x87_quiet_bits(e.mem.u32(ORTHONORMAL_TOLERANCE));
        let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(this.addr() + FIELD_50),crate::word_as(results.addr() + FIELD_1),crate::word_as(tolerance)); registers this.addr() + FIELD_50, results.addr() + FIELD_1, tolerance)
            .u32();
        e.mem.u8(second) != 0
    });
    e.mem.set_u8(out.addr(), u8::from(valid));
    out
}

// Typed from 00d53ca0
pub fn hkp_ball_socket_chain_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const VALUE_2: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 2;
    const STRIDE_2: u32 = 0x134;
    const STEP: u32 = 0x33;
    const MASK: u32 = 0xffff_fff0;
    const STEP_2: u32 = 0x10;
    let (this, info) = (this.addr(), info.addr());
    e.mem.set_u32(info + FIELD_10, this + FIELD_C);
    e.mem.set_u32(info + FIELD_8, 0);
    e.mem.set_u32(info + FIELD_C, 0);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + FIELD_4, VALUE);
    e.mem.set_u32(info + FIELD_14, VALUE_2);
    let count = e.mem.u32(this + FIELD_1C);
    let triple = count.wrapping_add(count.wrapping_mul(STRIDE));
    let size = (count.wrapping_mul(STRIDE_2).wrapping_add(STEP) & MASK).wrapping_add(STEP_2);
    e.mem.set_u32(info + FIELD_4, size);
    e.mem.set_u32(info + FIELD_8, triple);
    e.mem.set_u32(info + FIELD_C, triple);
}

// Typed from 00d54ed0
pub fn bhk_height_field_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const CLASS_NAME_POINTER: u32 = 0x0126_8f90;
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_51c0,
        crate::havok::shape_queries_and_streams::bhkshape_object::bhk_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(CLASS_NAME_POINTER);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    let size = u32::from(e.mem.u16(strings.addr() + FIELD_A));
    let capacity = u32::from(e.mem.u16(strings.addr() + FIELD_8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings.addr() + FIELD_E));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + size)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
    e.mem.set_u32(word, saved);
}

// Typed from 00d555d0
pub fn hkpextendedmeshshape_query_step(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    const STEP: u32 = 0x10;
    const M_DEFAULT_COLLISION_FILTER_INFO: u32 = 0xdc;
    let shape = Ptr::<()>::new(this.addr().wrapping_sub(STEP));
    let material = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_5530,
        crate::havok::mesh_geometry::get_mesh_material(
            e,
            crate::word_as(shape),
            crate::word_as(key)
        )
    ))
    .u32();
    if material != 0 {
        e.mem.u32(material)
    } else {
        e.mem
            .u32(shape.byte_add(M_DEFAULT_COLLISION_FILTER_INFO).addr())
    }
}

// Typed from 00d573e0
pub fn hkpcylindershape_initialize_cylinder_radius(e: &mut Engine, this: Ptr, radius: f32) {
    const CYLINDER_RADIUS: u32 = 0x14;
    const CONVEX_RADIUS: u32 = 0x10;
    const VERTEX_A: u32 = 0x20;
    const FIELD_C: u32 = 0xc;
    const VERTEX_B: u32 = 0x30;
    let me = this.addr();
    let radius = engine_core::x87::x87_quiet(radius);
    e.mem.set_f32(me + CYLINDER_RADIUS, radius);
    let convex = e.mem.u32(me + CONVEX_RADIUS);
    let sum = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(convex),
    ))) + crate::native::Main24::narrow(f64::from(radius)))
    .wide();
    e.mem.set_u32(
        (me + VERTEX_A) + FIELD_C,
        crate::native::to_float(sum).to_bits(),
    );
    let sum = (crate::native::Main24::narrow(f64::from(radius))
        + crate::native::Main24::narrow(engine_core::x87::x87_m32(convex)))
    .wide();
    e.mem.set_u32(
        (me + VERTEX_B) + FIELD_C,
        crate::native::to_float(sum).to_bits(),
    );
}

// Typed from 00d5d660
pub fn initialize_two_pow_minus_32(e: &mut Engine, this: Ptr, out: Ptr) {
    const TWO_POW_MINUS_32: u32 = 0x0102_29c0;
    const COUNT: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x0019_660d;
    const STEP: u32 = 0x3c6e_f35f;
    const TWO_POW_32: u32 = 0x0109_9378;
    const STEP_2: u32 = 4;
    let scale = e.mem.f64(TWO_POW_MINUS_32);
    for lane in 0..COUNT {
        let seed = ((e.mem.u32(this.addr() + FIELD_4)).wrapping_mul(STRIDE)).wrapping_add(STEP);
        e.mem.set_u32(this.addr() + FIELD_4, seed);
        let mut value = f64::from(i32::from_ne_bytes(seed.to_ne_bytes()));
        if (i32::from_ne_bytes(seed.to_ne_bytes())) < 0 {
            value = (crate::native::Main24::narrow(value)
                + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(TWO_POW_32))))
            .wide();
        }
        let product =
            (crate::native::Main24::narrow(value) * crate::native::Main24::narrow(scale)).wide();
        e.mem.set_u32(
            out.addr() + lane * STEP_2,
            crate::native::to_float(product).to_bits(),
        );
    }
}

// Typed from 00d5f910
pub fn hk_free_list_allocator_get_allocated_size(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    size: u32,
) -> u32 {
    const LIMIT: i32 = 0x280;
    const FIELD_4: u32 = 4;
    const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
    const SLOT: u32 = 0x10;
    let base = this.addr();
    if (i32::from_ne_bytes(size.to_ne_bytes())) <= LIMIT {
        if size == 0 {
            return 0;
        }
        let list = e.mem.u32(component_size_table_entry(base, size));
        if list != 0 {
            return e.mem.u32(list + FIELD_4);
        }
    }
    e.vcall(base + LARGE_BLOCK_ALLOCATOR, SLOT, &args![block, size])
        .u32()
}

// Typed from 00d5f980
pub fn hk_free_list_allocator_block_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    const FIELD_4: u32 = 4;
    const LIMIT: i32 = 0x280;
    const FIELD_28: u32 = 0x28;
    const FIELD_1C: u32 = 0x1c;
    const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
    const SLOT: u32 = 8;
    let base = this.addr();
    if block == 0 {
        return;
    }
    let section = base + FIELD_4;
    e.call(0x00fd_f05c, &args![section]);
    if (i32::from_ne_bytes(size.to_ne_bytes())) <= LIMIT {
        let list = e.mem.u32(component_size_table_entry(base, size));
        let count = e.mem.u32(list + FIELD_28);
        e.mem.set_u32(list + FIELD_28, count.wrapping_add(1));
        let head = e.mem.u32(list);
        e.mem.set_u32(block, head);
        let grown = e.mem.u32(list + FIELD_28).wrapping_sub(count);
        let bytes = grown.wrapping_mul(e.mem.u32(list + FIELD_4));
        e.mem.set_u32(list, block);
        let freed = e.mem.u32(base + FIELD_1C).wrapping_add(bytes);
        e.mem.set_u32(base + FIELD_1C, freed);
    } else {
        e.vcall(base + LARGE_BLOCK_ALLOCATOR, SLOT, &args![block]);
    }
    e.call(0x00fd_f100, &args![section]);
}

// Typed from 00d5fca0
pub fn hk_free_list_allocator_buf_alloc(e: &mut Engine, this: Ptr, size: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const LIMIT: i32 = 0x280;
    const FIELD_28: u32 = 0x28;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;
    const SLOT: u32 = 4;
    let base = this.addr();
    let requested = e.mem.u32(size.addr());
    let section = base + FIELD_4;
    e.call(0x00fd_f05c, &args![section]);
    let block = if (i32::from_ne_bytes(requested.to_ne_bytes())) <= LIMIT {
        let list = e.mem.u32(component_size_table_entry(base, requested));
        let mut taken = e.mem.u32(list);
        let count = e.mem.u32(list + FIELD_28);
        if taken != 0 {
            e.mem.set_u32(list + FIELD_28, count.wrapping_sub(1));
            let next = e.mem.u32(taken);
            e.mem.set_u32(list, next);
        } else {
            taken = e.mem.u32(list + FIELD_20);
            if taken >= e.mem.u32(list + FIELD_24) {
                taken = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_7540, crate::havok::command_and_memory_ops::hkfreelist_service::hk_free_list_add_space(e,crate::word_as(list)); registers list).u32();
            } else {
                let next = e.mem.u32(list + FIELD_4).wrapping_add(taken);
                e.mem.set_u32(list + FIELD_28, count.wrapping_sub(1));
                e.mem.set_u32(list + FIELD_20, next);
            }
        }
        component_add_freed_bytes(e, base, list, count);
        let rounded = e.mem.u32(list + FIELD_4);
        e.mem.set_u32(size.addr(), rounded);
        taken
    } else {
        e.vcall(base + LARGE_BLOCK_ALLOCATOR, SLOT, &args![requested])
            .u32()
    };
    component_note_memory_in_use(e, base);
    e.call(0x00fd_f100, &args![section]);
    block
}

// Typed from 00d66e10
pub fn hkp_mouse_picking_viewer_consume_command(e: &mut Engine, this: Ptr, command: u8) {
    const STEP: u32 = 8;
    const CASE: u8 = 0xb0;
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_8: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FIELD_14: u32 = 0x14;
    const FIELD_F: u32 = 0xf;
    const CASE_2: u8 = 0xb1;
    const FIELD_D: u32 = 0xd;
    const CASE_3: u8 = 0xb2;
    let interface = this.addr();
    let viewer = interface.wrapping_sub(STEP);
    match command {
        CASE => {
            e.with_stack(FRAME_BYTES, |e, frame| {
                let f = frame.addr();
                let stream = e.mem.u32(interface + FIELD_8);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dd_ac60,
                    crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(
                        e,
                        crate::word_as(stream),
                        crate::word_as(f + FIELD_20)
                    )
                );
                let stream = e.mem.u32(interface + FIELD_8);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(stream),crate::word_as(f + FIELD_10),crate::word_as(ARGUMENT),crate::word_as(1u32)));
                let stream = e.mem.u32(interface + FIELD_8);
                let ok = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dd_90e0,
                    crate::havok::methods::hk_i_archive_is_ok(
                        e,
                        crate::word_as(stream),
                        crate::word_as(f + FIELD_E)
                    )
                )
                .addr();
                if e.mem.u8(ok) != 0 {
                    let first = e.mem.u32(f + FIELD_10);
                    let second = e.mem.u32(f + FIELD_14);
                    e.inline_helper().call(
                        0x00d6_6d00,
                        &args![
                            Ptr::<()>::new(viewer),
                            Ptr::<()>::new(f + FIELD_F),
                            first,
                            second,
                            Ptr::<()>::new(f + FIELD_20)
                        ],
                    );
                }
            });
        }
        CASE_2 => {
            e.with_stack(FRAME_BYTES, |e, frame| {
                let f = frame.addr();
                let stream = e.mem.u32(interface + FIELD_8);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dd_ac60,
                    crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(
                        e,
                        crate::word_as(stream),
                        crate::word_as(f + FIELD_10)
                    )
                );
                let stream = e.mem.u32(interface + FIELD_8);
                let ok = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dd_90e0,
                    crate::havok::methods::hk_i_archive_is_ok(
                        e,
                        crate::word_as(stream),
                        crate::word_as(f + FIELD_D)
                    )
                )
                .addr();
                if e.mem.u8(ok) != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00d6_6bf0,
                        crate::havok::methods::hkp_mouse_spring_action_set_mouse_position(
                            e,
                            crate::word_as(viewer),
                            crate::word_as(f + FIELD_10)
                        )
                    );
                }
            });
        }
        CASE_3 => {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d6_6c10,
                crate::havok::methods::hkp_mouse_picking_viewer_release_object(
                    e,
                    crate::word_as(Ptr::<()>::new(viewer))
                )
            );
        }
        _ => {}
    };
}

// Typed from 00d671b0
pub fn update_step(e: &mut Engine, this: Ptr, entity: u32) {
    const STEP: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    component_push_word_with(e, this.addr().wrapping_add(STEP), entity, ARGUMENT);
}

// Typed from 00d68670
pub fn hkptoicontactpointviewer_invoke_offset(e: &mut Engine, this: Ptr, event: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 0x10;
    const PROCESS_TAG: u32 = 0x0126_9004;
    const ARROW_COLOR: u32 = 0xffff_0000;
    let event = event.addr();
    if (i32::from_ne_bytes(e.mem.u32(event + FIELD_10).to_ne_bytes())) > 0 {
        return;
    }
    let contact = e.mem.u32(event + FIELD_14);
    let id = e.mem.u32(event + FIELD_4).wrapping_add(STEP);
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_TAG);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_83b0, crate::havok::springs_and_storage::hkptoicontactpointviewer_scene::hk_toi_contact_point_viewer_display_arrow(e,crate::word_as(handler),crate::word_as(contact.wrapping_add(STEP)),crate::word_as(contact),crate::word_as(ARROW_COLOR),crate::word_as(id),crate::word_as(tag)));
}

// Typed from 00d68940
pub fn set_contact_point_tag(e: &mut Engine, this: Ptr, contact: u32) {
    const CONTACT_POINT_TAG: u32 = 0x0126_9010;
    const STEP: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const STEP_2: u32 = 0xf0;
    const STEP_3: u32 = 0x13;
    let tag = e.mem.u32(CONTACT_POINT_TAG);
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    e.vcall(
        handler,
        SLOT,
        &args![
            contact.wrapping_add(STEP_2),
            contact.wrapping_add(STEP_3),
            tag
        ],
    );
}

// Typed from 00d6c5a0
pub fn build_jacobian_from_viscous_surface_modifier(
    e: &mut Engine,
    source: Ptr,
    atom: Ptr,
    cursor: Ptr,
) {
    const STEP: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x80;
    const COUNT: u32 = 0x20;
    const VALUE: u32 = 4;
    const FIELD_12: u32 = 0x12;
    const FIELD_14: u32 = 0x14;
    const LIMIT: u16 = 0x17;
    const FIELD_10: u32 = 0x10;
    const LIMIT_2: u16 = 0x16;
    let position = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), position.wrapping_sub(STEP));
    e.with_stack(FRAME_BYTES, |e, copy| {
        for word in 0..COUNT {
            let value = e.mem.u32(source.addr() + VALUE * word);
            e.mem.set_u32(copy.addr() + VALUE * word, value);
        }
        let id = u32::from(e.mem.u16(atom.addr() + FIELD_12));
        let mut node = atom.addr();
        loop {
            node = e.mem.u32(node + FIELD_14);
            if e.mem.u16(node) < LIMIT {
                break;
            }
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2090, crate::havok::lifecycle::hk_simple_contact_constraint_data_add_a_little_surface_viscosity(e, crate::word_as(node + FIELD_10)));
        let next = e.mem.u32(atom.addr() + FIELD_14);
        if e.mem.u16(next) == LIMIT_2 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2190, crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(e,crate::word_as(next),crate::word_as(copy),crate::word_as(1u32),crate::word_as(cursor)));
        } else {
            engine_core::typed_call!(crate::havok::FAMILY,0x00d6_f460,crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(e,crate::word_as(next),crate::word_as(id),crate::word_as(copy),crate::word_as(cursor)));
        }
    });
}

// Typed from 00d72030
pub fn initialize_step_2(e: &mut Engine, this: Ptr, source: Ptr) {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const LIMIT: u32 = 0x10;
    const LIMIT_2: u32 = 0x80;
    const STRIDE: u32 = 0x10;
    const STRIDE_2: u32 = 4;
    let to = this.addr();
    let from = source.addr();
    let byte = e.mem.u8(from);
    e.mem.set_u8(to, byte);
    let word = e.mem.u32(from.wrapping_add(STEP));
    e.mem.set_u32(to.wrapping_add(STEP), word);
    let float = engine_core::x87::x87_quiet_bits(e.mem.u32(from.wrapping_add(STEP_2)));
    e.mem.set_u32(to.wrapping_add(STEP_2), float);
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        for lane in (0..LIMIT).step_by(STRIDE_2 as usize) {
            let word = e.mem.u32(from.wrapping_add(offset + lane));
            e.mem.set_u32(to.wrapping_add(offset + lane), word);
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00cc_5b90, bhk_stiff_spring_constraint_create_clone(Ptr, u32) -> u32),
        entry!(0x00cc_5c70, bhk_stiff_spring_constraint_create_cinfo(Ptr, Ptr) -> u32),
        entry!(0x00cc_5ee0, bhk_ragdoll_constraint_kill_cinfo(Ptr, u8)),
        entry!(0x00cc_6310, bhk_ragdoll_limits_constraint_create_cinfo(Ptr, Ptr) -> u32),
        entry!(0x00cc_6ab0, bhk_ragdoll_constraint_create_cinfo(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_77e0, bhk_prismatic_constraint_create_data(Ptr) -> u32),
        entry!(0x00cc_7890, bhk_prismatic_constraint_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_7970, bhk_prismatic_constraint_create_cinfo(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_7d00, bhk_fixed_constraint_destruct(Ptr)),
        entry!(0x00cc_7f10, bhkfixedconstraint_construct(Ptr) -> Ptr),
        entry!(0x00cc_83b0, bhk_fixed_constraint_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00cc_8480, bhk_hinge_limits_constraint_destruct(Ptr)),
        entry!(0x00cc_8850, bhk_hinge_limits_constraint_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00cc_9e60, bhkmoppbvtreeshape_construct() -> u32),
        entry!(
            0x00cc_9f10,
            bhk_mopp_bv_tree_shape_copy_members(Ptr, u32, u32)
        ),
        entry!(0x00cc_a1b0, bhk_mopp_bv_tree_shape_create_clone(Ptr, u32) -> u32),
        entry!(0x00cc_a2a0, bhk_mopp_bv_tree_shape_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00cc_a450, bhk_mopp_bv_tree_shape_post_init(Ptr, u32)),
        entry!(0x00cc_b2b0, bhk_plane_shape_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00cc_b4e0, bhk_plane_shape_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_b9a0, bhkextendedmeshshape_construct() -> u32),
        entry!(0x00cc_bb50, update_memory_deallocate(u32)),
        entry!(
            0x00cc_c3b0,
            ni_pointer_update_stream_get_object_from_link_id(Ptr, Ptr)
        ),
        entry!(0x00cc_c720, bhkextendedmeshshape_destruct(Ptr)),
        entry!(0x00cd_06d0, hk_free_list_memory_system_walk_memory(Ptr, u32, u32) -> u32),
        entry!(0x00cd_06e0, hk_free_list_memory_system_garbage_collect(Ptr)),
        entry!(0x00cd_07b0, hk_free_list_memory_system_main_quit(Ptr, u32)),
        entry!(
            0x00cd_0940,
            hk_free_list_memory_system_thread_quit(Ptr, u32, u32)
        ),
        entry!(0x00cd_0e00, hk_visual_debugger_write_step(Ptr, u32, f32)),
        entry!(
            0x00cd_1f60,
            hkpphysicscontext_invoke_withdraw_object(Ptr, u32)
        ),
        entry!(
            0x00cd_1fa0,
            hkpphysicscontext_invoke_withdraw_object_2(Ptr, u32)
        ),
        entry!(
            0x00cd_1ff0,
            hkpphysicscontext_invoke_withdraw_object_3(Ptr, u32)
        ),
        entry!(
            0x00cd_2040,
            hkpphysicscontext_invoke_withdraw_object_4(Ptr, u32)
        ),
        entry!(0x00cd_27f0, hkpphysicscontext_destruct(Ptr)),
        entry!(
            0x00cd_2fd0,
            bhk_shape_collection_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00cd_4af0, hk_matrix3_is_ok(Ptr, Ptr) -> Ptr),
        entry!(0x00cd_4b60, hk_matrix3_transpose(Ptr)),
        entry!(0x00cd_4e90, hkmatrix3_test_frame_bytes(Ptr, f32) -> bool),
        entry!(0x00cd_5340, hkmatrix3_query_x87_sqrt(Ptr) -> f64),
        entry!(0x00cd_53a0, hkmatrix3_query_x87_sqrt_2(Ptr) -> f64),
        entry!(0x00cd_5680, hk_matrix3_mul(Ptr, Ptr)),
        entry!(0x00ce_9840, initialize_step(Ptr, Ptr, i32)),
        entry!(
            0x00cf_46e0,
            bhk_spring_damper_constraint_motor_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00cf_57d0, destruct(Ptr, u8) -> Ptr),
        entry!(0x00cf_62b0, hkstatisticscollectorutil_update_member_get_struct_class(u32, u32) -> u32),
        entry!(0x00cf_6330, hkstatisticscollectorutil_update_class_get_num_declared_members(u32, u32) -> u32),
        entry!(0x00cf_86e0, set_offset(Ptr, f32)),
        entry!(0x00cf_86f0, get_offset(Ptr) -> bool),
        entry!(0x00cf_a7d0, initialize_offset(Ptr, Ptr)),
        entry!(
            0x00cf_ccb0,
            hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback(
                Ptr, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00cf_ccc0,
            hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback(
                Ptr, u32, f32, u32, u32, u32, u32
            )
        ),
        entry!(0x00d0_1b40, initialize_kind(Ptr, Ptr)),
        entry!(0x00d0_2160, hkpmultithreadedsimulation_get_offset(u32, u32) -> bool),
        entry!(0x00d0_7720, hkpsimulationisland_destruct(Ptr)),
        entry!(0x00d0_b570, hkp_broad_phase_border_deactivate(Ptr)),
        entry!(
            0x00d0_b5f0,
            hkp_broad_phase_border_max_position_exceeded_callback(Ptr, Ptr)
        ),
        entry!(0x00d0_bd00, hkp_continuous_simulation_warp_time(Ptr, f32)),
        entry!(0x00d1_bcb0, hk_aabb_tree_query_utils_pair_collector_add_hit(Ptr, u32, u32) -> bool),
        entry!(
            0x00d1_e320,
            hkp_sphere_motion_set_inertia_inv_local(Ptr, Ptr)
        ),
        entry!(0x00d1_e670, hkp_box_motion_set_mass(Ptr, f32)),
        entry!(0x00d1_e750, hkp_box_motion_set_inertia_local(Ptr, Ptr)),
        entry!(
            0x00d1_ed40,
            hkp_character_motion_set_inertia_local(Ptr, Ptr)
        ),
        entry!(
            0x00d1_edd0,
            hkp_character_motion_set_inertia_inv_local(Ptr, Ptr)
        ),
        entry!(0x00d1_fe70, hka_detect_ragdoll_penetration_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(
            0x00d2_6120,
            hk_sampled_height_field_shape_cast_sphere(Ptr, Ptr, u32, Ptr)
        ),
        entry!(
            0x00d2_61b0,
            nearest_hit_collector_add_ray_hit(Ptr, u32, Ptr)
        ),
        entry!(0x00d2_7380, hk_buffered_stream_writer_seek(Ptr, u32, u32) -> u32),
        entry!(0x00d2_bad0, hk_buffered_stream_reader_is_ok(Ptr, u32) -> u32),
        entry!(0x00d2_c960, hk_liquid_action_apply_action(u32, u32)),
        entry!(
            0x00d2_cde0,
            hk_cpu_job_thread_pool_process_all_jobs(Ptr, u32, u32)
        ),
        entry!(0x00d2_e5a0, hkpbvtreestreamagent_install_table_and_call(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00d2_e7f0, hkpbvtreestreamagent_install_table_and_call_2(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00d3_3140, fill_agent_table(Ptr)),
        entry!(0x00d3_3330, copy_convex_list_record(Ptr, Ptr) -> Ptr),
        entry!(0x00d3_3600, update_copy_bytes(Ptr, u32, u32, Ptr, Ptr)),
        entry!(0x00d3_3670, initialize_2(Ptr, Ptr) -> Ptr),
        entry!(0x00d3_3dd0, hkpconvexlistagent_construct(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d3_43f0, hkpconvexlistagent_construct_2(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d3_4510, hkpconvexlistagent_construct_3(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00d3_6270,
            hkpcollectioncollectionagent3_initialize_offset(Ptr)
        ),
        entry!(
            0x00d3_62c0,
            hkpcollectioncollectionagent3_update_register_agent3(Ptr)
        ),
        entry!(0x00d3_9840, update_frame_bytes(Ptr)),
        entry!(0x00d3_cef0, hkpsphereboxagent_update_register_agent(u32)),
        entry!(0x00d4_1710, update_frame_bytes_2(Ptr)),
        entry!(0x00d4_1860, hkp_pred_gsk_agent3_cleanup(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00d4_26b0, hkp_phantom_agent_cleanup(Ptr, u32)),
        entry!(0x00d4_6410, invoke_second(Ptr)),
        entry!(0x00d4_6920, array_stream_writer_write(Ptr, u32, i32) -> i32),
        entry!(0x00d4_6b30, array_stream_writer_seek(Ptr, i32, u32) -> u32),
        entry!(0x00d4_71c0, hk_class_get_default(Ptr, i32, Ptr) -> u32),
        entry!(0x00d4_9600, sample_stored_height(Ptr, u32, u32) -> f32),
        entry!(0x00d4_9c20, hkpstorageextendedmeshshape_get_step(u32, u32) -> u32),
        entry!(0x00d4_ac70, hkpstorageextendedmeshshape_destruct(Ptr)),
        entry!(0x00d4_b390, get_step(u32, u32) -> u32),
        entry!(0x00d4_bc00, hkpstoragemeshshape_destruct(Ptr)),
        entry!(0x00d4_f0c0, hkp_stiff_spring_constraint_data_is_valid(Ptr, Ptr) -> u32),
        entry!(0x00d4_f7f0, initialize_from(Ptr, Ptr)),
        entry!(0x00d4_f820, initialize_from_2(Ptr, Ptr)),
        entry!(0x00d5_0000, hk_generic_constraint_cinfo_load_binary(Ptr, u32) -> u32),
        entry!(0x00d5_0010, hk_generic_constraint_cinfo_save_binary(Ptr, u32) -> u32),
        entry!(0x00d5_0020, bhk_generic_constraint_destruct(Ptr)),
        entry!(0x00d5_0090, hk_generic_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32),
        entry!(0x00d5_02d0, bhk_generic_constraint_create_cinfo(Ptr, u32) -> u32),
        entry!(
            0x00d5_1620,
            hkpgenericconstraintdata_update_memory_router(Ptr)
        ),
        entry!(0x00d5_1b30, update_argument(Ptr, u32)),
        entry!(0x00d5_1bc0, update_argument_2(Ptr)),
        entry!(0x00d5_1ef0, update_argument_3(Ptr, u32)),
        entry!(0x00d5_1f90, update_argument_4(Ptr)),
        entry!(0x00d5_2140, update_set_transformed_inverse_pos(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d5_2f50, hkp_hinge_limits_data_is_valid(Ptr, Ptr) -> Ptr),
        entry!(
            0x00d5_3ca0,
            hkp_ball_socket_chain_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(
            0x00d5_4ed0,
            bhk_height_field_shape_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00d5_55d0, hkpextendedmeshshape_query_step(Ptr, u32) -> u32),
        entry!(
            0x00d5_73e0,
            hkpcylindershape_initialize_cylinder_radius(Ptr, f32)
        ),
        entry!(0x00d5_d660, initialize_two_pow_minus_32(Ptr, Ptr)),
        entry!(0x00d5_f910, hk_free_list_allocator_get_allocated_size(Ptr, u32, u32) -> u32),
        entry!(
            0x00d5_f980,
            hk_free_list_allocator_block_free(Ptr, u32, u32)
        ),
        entry!(0x00d5_fca0, hk_free_list_allocator_buf_alloc(Ptr, Ptr) -> u32),
        entry!(
            0x00d6_6e10,
            hkp_mouse_picking_viewer_consume_command(Ptr, u8)
        ),
        entry!(0x00d6_71b0, update_step(Ptr, u32)),
        entry!(
            0x00d6_8670,
            hkptoicontactpointviewer_invoke_offset(Ptr, Ptr)
        ),
        entry!(0x00d6_8940, set_contact_point_tag(Ptr, u32)),
        entry!(
            0x00d6_c5a0,
            build_jacobian_from_viscous_surface_modifier(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d7_2030, initialize_step_2(Ptr, Ptr)),
    ]
}
