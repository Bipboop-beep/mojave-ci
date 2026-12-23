use super::HkStringBuf;
use crate::havok::streams_and_strings::hkstringbuf_dispatch::store_empty;
use engine_core::prelude::*;

// Typed from 00d61cc0
pub fn reserves_one_byte_only_for_a_zero_capacity(e: &mut Engine, this: Ptr<HkStringBuf>) {
    store_empty(e, this);
}
