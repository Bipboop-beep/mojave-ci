use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
fn construct_shape(e: &mut Engine, block: u32) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::lifecycle::construct(e, Ptr::new(block)));
    e.mem.set_u32(block, SHAPE_BASE_VTABLE_A);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    bump(e, COUNT_BASE_A);
    e.mem.set_u32(block, SHAPE_BASE_VTABLE_B);
    bump(e, COUNT_BASE_B);
    e.mem.set_u32(block, SHAPE_VTABLE);
    e.mem.set_u32(block + 0x14, 0);
    bump(e, COUNT_SHAPE);
    block
}

const COUNT_BASE_A: u32 = 0x0126_80f8;

const COUNT_BASE_B: u32 = 0x0126_86d0;

const COUNT_SHAPE: u32 = 0x0126_8678;

const SHAPE_BASE_VTABLE_A: u32 = 0x0103_0bf4;

const SHAPE_BASE_VTABLE_B: u32 = 0x010c_44e4;

const SHAPE_VTABLE: u32 = 0x010c_a744;

const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}

const CLONE_LOCK: u32 = 0x00c8_76f0;

const CLONE_UNLOCK: u32 = 0x00c8_7700;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

const SCOPE_WORD: u32 = 0x2b4;

// Typed from 00ccbd70
pub fn factory_builds_a_shape_or_nothing(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    construct_shape(e, block)
}

// Typed from 00ccbe10
pub fn bhk_extended_mesh_shape_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    let clone = construct_shape(e, block);
    e.vcall(this.addr(), 0xc4, &args![clone, context]);
    e.call(CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}
