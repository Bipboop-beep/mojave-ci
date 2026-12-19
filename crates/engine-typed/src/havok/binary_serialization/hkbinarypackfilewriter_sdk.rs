use crate::havok::binary_serialization::hkbinarypackfilewriter_group::store_empty_relocation_info;
use engine_core::prelude::*;

// Typed from 00dbd870
pub fn relocation_info_construct(e: &mut Engine, this: Ptr) -> Ptr {
    store_empty_relocation_info(e, this.addr());
    this
}
