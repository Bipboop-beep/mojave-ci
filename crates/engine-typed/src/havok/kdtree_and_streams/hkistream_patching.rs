use engine_core::prelude::*;
const ISTREAM_VTABLE: u32 = 0x010d_7540;

const STREAM_READER_CONSTRUCTOR: u32 = 0x00d4_66e0;

use crate::havok::kdtree_and_streams::hkistream_object::make_reader;

// Typed from 00dcc6f0
pub fn the_constructors_build_their_readers(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), ISTREAM_VTABLE);
    let reader = make_reader(e, 0x14, STREAM_READER_CONSTRUCTOR, &[source, 2]);
    e.mem.set_u32(this.addr() + 8, reader);
    this
}
