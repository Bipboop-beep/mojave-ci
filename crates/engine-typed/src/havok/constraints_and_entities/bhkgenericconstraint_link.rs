use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const GENERIC_COUNT: u32 = 0x0126_8f74;

const GENERIC_VTABLE: u32 = 0x010c_9e5c;

fn clone_generic_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
    complete_clone: impl FnOnce(&mut Engine, Ptr, u32, u32) -> u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let data = if data == 0 {
        let block = havok_allocate(e, GENERIC_DATA_SIZE);
        typed_call!(
            FAMILY,
            0x00d5_0c90,
            crate::havok::collision_agents::hkp_generic_constraint_data(
                e,
                Ptr::new(block)
            )
        )
        .addr()
    } else {
        data
    };
    let result = complete_clone(e, this, data, context);
    e.mem.set_u32(word, saved);
    result
}

const GENERIC_DATA_CONSTRUCT: u32 = 0x00d5_0c90;

const GENERIC_DATA_SIZE: u32 = 0x58;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

const SCOPE_WORD: u32 = 0x2b4;

fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn create_data_block(e: &mut Engine, this: Ptr, size: u32, construct: u32) {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = havok_allocate(e, size);
        let data = e.call(construct, &args![block]).u32();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
}

const GENERIC_CLASSES: &[(u32, u32)] = &[(GENERIC_VTABLE, GENERIC_COUNT)];

fn clone_constraint(e: &mut Engine, this: Ptr, context: u32, classes: &[(u32, u32)]) -> u32 {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c8_76f0, crate::dispatch::forward::bhk_serializable_clone_crit_lock(e));
    let clone = new_constraint(e, classes);
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, context]);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c8_7700, crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e));
    e.mem.set_u32(word, saved);
    clone
}

const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, classes)
}

const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

fn construct_constraint(e: &mut Engine, block: u32, classes: &[(u32, u32)]) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::lifecycle::construct(e, Ptr::new(block)));
    e.mem.set_u32(block, CONSTRAINT_BASE_VTABLE);
    e.mem.set_u32(block + 0xc, 0);
    bump(e, CONSTRAINT_COUNT);
    for &(vtable, counter) in classes {
        e.mem.set_u32(block, vtable);
        bump(e, counter);
    }
    block
}

const CONSTRAINT_BASE_VTABLE: u32 = 0x0108_febc;

const CONSTRAINT_COUNT: u32 = 0x0126_8188;

fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}

// Typed from 00d50140
pub fn create_data_builds_the_block_once(e: &mut Engine, this: Ptr) -> u32 {
    create_data_block(e, this, GENERIC_DATA_SIZE, GENERIC_DATA_CONSTRUCT);
    GENERIC_DATA_SIZE
}

// Typed from 00d501f0
pub fn bhk_generic_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, GENERIC_CLASSES)
}

// Typed from 00cc7f30
pub fn clone_fixed_data(e: &mut Engine, this: Ptr, data: u32, context: u32) -> u32 {
    clone_generic_data(e, this, data, context, |e, obj, block, ctx| {
        typed_call!(
            FAMILY,
            0x00d5_0090,
            crate::havok::constraint_context::hk_generic_constraint_cinfo_clone_data(e, obj, block, ctx)
        )
    })
}
