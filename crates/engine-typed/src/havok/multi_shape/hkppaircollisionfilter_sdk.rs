use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MAP: u32 = 0x30;

fn count_of(e: &mut Engine, map: u32, key: u64) -> u64 {
    let (low, high) = halves(key);
    let value = e.call(MAP_GET_WITH_DEFAULT, &args![map, low, high, 0u32, 0u32]);
    (u64::from(value.edx) << 32) | u64::from(value.eax)
}

fn halves(value: u64) -> (u32, u32) {
    (
        u32::from_le_bytes(value.to_le_bytes()[..4].try_into().unwrap()),
        (value >> 32) as u32,
    )
}

fn pair_key(a: u32, b: u32) -> u64 {
    let first = i64::from(a as i32) as u64;
    let second = i64::from(b as i32) as u64;
    if first < second {
        (first << 32).wrapping_add(second)
    } else {
        (second << 32).wrapping_add(first)
    }
}

fn store_count(e: &mut Engine, map: u32, key: u64, value: u64) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let (low, high) = halves(key);
    let (value_low, value_high) = halves(value);
    e.call(
        MAP_INSERT,
        &args![map, allocator, low, high, value_low, value_high],
    );
}

const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

const MAP_INSERT: u32 = 0x00cb_1bc0;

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
