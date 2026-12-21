use crate::havok::multi_shape::hkppaircollisionfilter_query::pair_key;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP: u32 = 0x30;

fn count_of(e: &mut Engine, map: u32, key: u64) -> u64 {
    let (low, high) = halves(key);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1cb0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(
            e,
            crate::word_as(map),
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
}

fn halves(value: u64) -> (u32, u32) {
    (
        u32::from_le_bytes(value.to_le_bytes()[..4].try_into().unwrap()),
        (value >> 32) as u32,
    )
}

fn store_count(e: &mut Engine, map: u32, key: u64, value: u64) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let (low, high) = halves(key);
    let (value_low, value_high) = halves(value);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1bc0,
        crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(value_low),
            crate::word_as(value_high)
        )
    );
}

// Typed from 00def1e0
pub fn counters_keep_their_high_half(e: &mut Engine, this: Ptr, a: u32, b: u32) -> u32 {
    let map = this.addr() + MAP;
    let key = pair_key(a, b);
    let count = count_of(e, map, key);
    if count == 0 {
        return 0;
    }
    let remaining = count.wrapping_sub(1);
    if remaining != 0 {
        store_count(e, map, key, remaining);
        return u32::from_le_bytes(remaining.to_le_bytes()[..4].try_into().unwrap());
    }
    let (low, high) = halves(key);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2000,
        crate::havok::operations::hkmap_query_m_hash_mod_2(
            e,
            crate::word_as(map),
            crate::word_as(low),
            crate::word_as(high)
        )
    );
    0
}

// Typed from 00def2b0
pub fn counting_a_pair_up_and_down_uses_the_symmetric_key(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
) -> u32 {
    let map = this.addr() + MAP;
    let key = pair_key(a, b);
    let count = count_of(e, map, key).wrapping_add(1);
    store_count(e, map, key, count);
    u32::from_le_bytes(count.to_le_bytes()[..4].try_into().unwrap())
}
