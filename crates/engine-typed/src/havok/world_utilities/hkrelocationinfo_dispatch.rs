use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00e029d0
pub fn hk_storage_string_map_clear(e: &mut Engine, this: Ptr) {
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(this.cast::<()>())); registers this.cast::<()>()).i32() as u32;
    e.with_stack(4, |e, valid| {
        typed_call!(FAMILY,0x00d8_74b0, crate::havok::methods::hk_cached_hash_map_is_valid(e, this.cast::<()>(), valid, iterator as i32));
        while e.mem.u8(valid.addr()) != 0 {
            let key = typed_call!(FAMILY,0x00d8_7430, crate::havok::components::hk_cached_hash_map_get_key(e, this.cast::<()>(), iterator as i32));
            let heap = allocator(e);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1190, crate::dispatch::forward::hkstring_forward_easy_free(e,crate::word_as(Ptr::<()>::new(key)),crate::word_as(heap)));
            iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(this.cast::<()>()),crate::word_as(iterator as i32)); registers this.cast::<()>(), iterator as i32).i32() as u32;
            typed_call!(FAMILY,0x00d8_74b0, crate::havok::methods::hk_cached_hash_map_is_valid(e, this.cast::<()>(), valid, iterator as i32));
        }
    });
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7760, crate::havok::strings_and_transforms::hkstringmap_record::hk_cached_hash_map_clear(e,crate::word_as(this.cast::<()>())));
}
