use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_MANAGER: u32 = 0x011f_6238;

fn allocate_aligned(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x50u32])
        .u32();
    let shift = 0x10u8.wrapping_sub(block.to_le_bytes()[0] & 0xf);
    let object = block.wrapping_add(u32::from(shift));
    e.mem.set_u8(object.wrapping_sub(1), shift);
    object
}

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00cb39d0
pub fn allocates_an_aligned_block_and_constructs_it(e: &mut Engine) -> Ptr {
    let object = allocate_aligned(e);
    typed_call!(
        FAMILY,
        0x00cb_3860,
        crate::havok::components::bhkrigidbodyt_construct(e, Ptr::new(object))
    )
    .cast::<()>()
}
