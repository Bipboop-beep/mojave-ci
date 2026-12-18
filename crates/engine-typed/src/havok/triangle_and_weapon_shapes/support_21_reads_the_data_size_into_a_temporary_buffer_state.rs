use crate::havok::actions::enter_scope;
use crate::havok::shape_resources::stream_transfer;
use engine_core::prelude::*;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const READ_FUNCTION: u32 = 8;

const SIZE_SLOT: u32 = 0xa8;

const STREAM_READER: u32 = 0x24c;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00ccc2f0
pub fn reads_the_data_size_into_a_temporary_buffer(e: &mut Engine, this: u32, stream: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let size = e.vcall(this, SIZE_SLOT, &args![]).u32();
    let buffer = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let reader = e.mem.u32(stream + STREAM_READER);
    stream_transfer(e, reader, READ_FUNCTION, buffer, size, None, 0);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
    e.mem.set_u32(word, saved);
    size
}
