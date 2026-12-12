//! `hkpCharacterContext`'s deleting destructor: the base destructor, then the block's return
//! to the memory router's allocator with the size kept at `+4` when bit 0 of the flags is set.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The base destructor of the class (`00ca95e0`, by address in the translation too).

// Typed from 00ca9810
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_95e0,
        crate::dispatch::lifecycle::hk_base_object_destruct(e, crate::word_as(this))
    );
    super::deletion::release_storage(e, this, flags)
}
