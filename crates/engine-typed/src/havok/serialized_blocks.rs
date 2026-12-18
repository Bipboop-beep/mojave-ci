//! Serialized string tables, class upgrades, tree storage and block matrix arithmetic.
use super::{
    character_proxy::allocator, components::component_release_array_2 as release_array, FAMILY,
};
use engine_core::prelude::*;
use engine_core::typed_call;

const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn reciprocal(bits: u32) -> u32 {
    let x = 1.0 / x87_load32(bits);
    let value = if crate::native::float_precision() {
        crate::native::round_to_24_bits(x)
    } else {
        x
    };
    crate::native::to_float(value).to_bits()
}

// Typed from 00e02f30
pub fn read_padded_string(e: &mut Engine, base: u32, cursor: Ptr) -> u32 {
    let offset = e.mem.u32(cursor.addr());
    let string = base.wrapping_add(offset);
    let mut length: u32 = 0;
    while e.mem.u8(string.wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length = length.wrapping_add(1);
    while length & 3 != 0 {
        length = length.wrapping_add(1);
    }
    e.mem.set_u32(cursor.addr(), offset.wrapping_add(length));
    string
}

fn collect_strings(e: &mut Engine, this: u32, start: u32, shift: u32, array: u32) {
    let first = e.mem.u32(this + start);
    let size = e.mem.u32(this + start + 4).wrapping_sub(first) as i32;
    let table = first.wrapping_add(shift);
    if size <= 0 {
        return;
    }
    e.with_stack(4, |e, cursor_slot| {
        e.mem.set_u32(cursor_slot.addr(), 0);
        loop {
            let value = typed_call!(
                FAMILY,
                0x00e0_30c0,
                super::components::get_step(e, table, cursor_slot)
            );
            if value == u32::MAX {
                break;
            }
            let string = typed_call!(
                FAMILY,
                0x00e0_2f30,
                read_padded_string(e, table, cursor_slot)
            );
            let heap = allocator(e);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            if e.mem.u32(array + 4) == capacity {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    super::world::reserve_more(e, Ptr::new(heap), Ptr::new(array), 8i32)
                );
            }
            let count = e.mem.u32(array + 4);
            let slot = e.mem.u32(array).wrapping_add(count.wrapping_mul(8));
            e.mem.set_u32(array + 4, count.wrapping_add(1));
            e.mem.set_u32(slot, string);
            e.mem.set_u32(slot + 4, value.wrapping_add(shift));
            let cursor = e.mem.u32(cursor_slot.addr());
            let first = e.mem.u32(this + start);
            let remaining = e.mem.u32(this + start + 4).wrapping_sub(first) as i32;
            if (cursor as i32) >= remaining {
                break;
            }
        }
    });
}

// Typed from 00e02f60
pub fn collect_first_table(e: &mut Engine, this: Ptr, shift: u32, array: Ptr) {
    collect_strings(e, this.addr(), 0x24, shift, array.addr());
}

// Typed from 00e03010
pub fn collect_second_table(e: &mut Engine, this: Ptr, shift: u32, array: Ptr) {
    collect_strings(e, this.addr(), 0x28, shift, array.addr());
}

// Typed from 00e04a80
pub fn upgrade_member_flags(e: &mut Engine, record: Ptr) {
    let at = record.addr();
    let flags = at.wrapping_add(0x10);
    if e.mem.u8(at.wrapping_add(0xc)) == 0x13 {
        let next = e.mem.u8(at.wrapping_add(0xd));
        e.mem.set_u8(at.wrapping_add(0xc), next);
        e.mem.set_u8(at.wrapping_add(0xd), 0);
        let word = e.mem.u16(flags) | 0x400;
        e.mem.set_u16(flags, word);
    }
    let kind = e.mem.u8(at.wrapping_add(0xc));
    if kind == 0x18 || kind == 0x1f {
        if e.mem.u8(flags) & 8 != 0 {
            e.mem.set_u8(at.wrapping_add(0xd), 4);
            let word = e.mem.u16(flags) & 0xfff7;
            e.mem.set_u16(flags, word);
        }
        if e.mem.u8(flags) & 0x10 != 0 {
            e.mem.set_u8(at.wrapping_add(0xd), 6);
            let word = e.mem.u16(flags) & 0xffef;
            e.mem.set_u16(flags, word);
        }
        if e.mem.u8(flags) & 0x20 != 0 {
            e.mem.set_u8(at.wrapping_add(0xd), 8);
            let word = e.mem.u16(flags) & 0xffdf;
            e.mem.set_u16(flags, word);
        }
    }
}

// Typed from 00e04d90
pub fn update_class_list(e: &mut Engine, classes: Ptr, version: u32) {
    e.with_stack(12, |e, map| {
        e.mem.set_u32(map.addr(), 0);
        e.mem.set_u32(map.addr() + 4, 0);
        e.mem.set_u32(map.addr() + 8, 0xffff_ffff);
        let heap = allocator(e);
        e.call(0x00cb_1fe0, &args![map, heap, 0u32]);
        let mut index = 0u32;
        let mut class = e.mem.u32(classes.addr());
        while class != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_4d30, crate::havok::operations::hk_class_update_metadata_inplace(e,crate::word_as(class),crate::word_as(map),crate::word_as(version)));
            class = e.mem.u32(classes.addr() + index * 4 + 4);
            index += 1;
        }
        let heap = allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e,crate::word_as(map),crate::word_as(heap)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
}

// Typed from 00e05c20
pub fn release_tree(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if (e.mem.u32(base + 8) as i32) >= 0 {
        let mut index = 0u32;
        while (index as i32) < (e.mem.u32(base + 4) as i32) {
            let element = e.mem.u32(e.mem.u32(base) + index * 4);
            if element != 0 {
                let heap = allocator(e);
                e.vcall(heap, 8, &args![element, 0x200u32]);
            }
            index += 1;
        }
    }
    if (e.mem.u32(base + 0x14) as i32) >= 0 {
        let mut index = 0u32;
        while (index as i32) < (e.mem.u32(base + 0x10) as i32) {
            let element = e.mem.u32(e.mem.u32(base + 0xc) + index * 4);
            if element != 0 {
                typed_call!(FAMILY, 0x00e0_5c20, release_tree(e, Ptr::new(element)));
                let heap = allocator(e);
                e.vcall(heap, 8, &args![element, 0x20u32]);
            }
            index += 1;
        }
    }
    release_array(e, base + 0xc, 4);
    release_array(e, base, 4);
}

fn record_address(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(0x14))
}

fn swap_records(e: &mut Engine, first: u32, second: u32) {
    let first_words: [u32; 5] = std::array::from_fn(|word| e.mem.u32(first + 4 * index_word(word)));
    let second_words: [u32; 5] =
        std::array::from_fn(|word| e.mem.u32(second + 4 * index_word(word)));
    for (word, (from_first, from_second)) in first_words.into_iter().zip(second_words).enumerate() {
        let at = 4 * index_word(word);
        e.mem.set_u32(first + at, from_second);
        e.mem.set_u32(second + at, from_first);
    }
}

// Typed from 00e0ab60
pub fn sort_records(e: &mut Engine, array: u32, lo: i32, hi: i32, extra: u32) {
    let mut lo = lo;
    loop {
        let middle = lo.wrapping_add(hi) >> 1;
        let pivot = x87_load32(e.mem.u32(record_address(array, middle) + 8));
        let mut i = lo;
        let mut j = hi;
        loop {
            while x87_load32(e.mem.u32(record_address(array, i) + 8)) < pivot {
                i = i.wrapping_add(1);
            }
            while pivot < x87_load32(e.mem.u32(record_address(array, j) + 8)) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                swap_records(e, record_address(array, j), record_address(array, i));
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if lo < j {
            typed_call!(FAMILY, 0x00e0_ab60, sort_records(e, array, lo, j, extra));
        }
        lo = i;
        if i >= hi {
            return;
        }
    }
}

type Lanes = [u32; 4];

fn is_nan_bits(bits: u32) -> bool {
    bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0
}

fn sse_nan(first: u32, second: u32) -> Option<u32> {
    if is_nan_bits(first) {
        Some(x87_quiet_bits(first))
    } else if is_nan_bits(second) {
        Some(x87_quiet_bits(second))
    } else {
        None
    }
}

fn lane_add(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) + f32::from_bits(second)).to_bits())
}

fn lane_sub(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) - f32::from_bits(second)).to_bits())
}

fn lane_mul(first: u32, second: u32) -> u32 {
    sse_nan(first, second)
        .unwrap_or_else(|| (f32::from_bits(first) * f32::from_bits(second)).to_bits())
}

fn add_ps(first: Lanes, second: Lanes) -> Lanes {
    std::array::from_fn(|lane| lane_add(first[lane], second[lane]))
}

fn sub_ps(first: Lanes, second: Lanes) -> Lanes {
    std::array::from_fn(|lane| lane_sub(first[lane], second[lane]))
}

fn mul_ps(first: Lanes, second: Lanes) -> Lanes {
    std::array::from_fn(|lane| lane_mul(first[lane], second[lane]))
}

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

fn load_lanes(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| e.mem.u32(at + 4 * index_word(lane)))
}

fn store_lanes(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, bits) in v.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * index_word(lane), bits);
    }
}

// Typed from 00e29910
pub fn current_time(e: &mut Engine) -> u64 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_adda,
        crate::crt::runtime::time64(e, crate::word_as(0u32))
    )
}

// Typed from 00e29290
pub fn add_blocks(e: &mut Engine, target: Ptr, source: Ptr) {
    for vector in 0..12u32 {
        let own = load_lanes(e, target.addr() + 0x10 * vector);
        let other = load_lanes(e, source.addr() + 0x10 * vector);
        let sum = if vector == 0 || vector == 3 {
            add_ps(own, other)
        } else {
            add_ps(other, own)
        };
        store_lanes(e, target.addr() + 0x10 * vector, sum);
    }
}

// Typed from 00e29380
pub fn subtract_blocks(e: &mut Engine, target: Ptr, source: Ptr) {
    for vector in 0..12u32 {
        let own = load_lanes(e, target.addr() + 0x10 * vector);
        let other = load_lanes(e, source.addr() + 0x10 * vector);
        store_lanes(e, target.addr() + 0x10 * vector, sub_ps(own, other));
    }
}

// Typed from 00e29470
pub fn multiply_blocks(e: &mut Engine, target: Ptr, a: Ptr, b: Ptr) {
    let mut block = target.addr();
    for row in 0..2u32 {
        let left = a.addr() + 0x60 * row;
        for column in 0..2u32 {
            let right = b.addr() + 0x30 * column;
            e.with_stack(0x30, |e, temporary| {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_5530,
                    crate::havok::operations::hk_matrix3_set_mul_mat3_mat3(
                        e,
                        crate::word_as(temporary),
                        crate::word_as(left),
                        crate::word_as(right)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_5530,
                    crate::havok::operations::hk_matrix3_set_mul_mat3_mat3(
                        e,
                        crate::word_as(block),
                        crate::word_as(left + 0x30),
                        crate::word_as(right + 0x60)
                    )
                );
                for vector in 0..3u32 {
                    let own = load_lanes(e, block + 0x10 * vector);
                    let extra = load_lanes(e, temporary.addr() + 0x10 * vector);
                    let sum = if vector == 2 {
                        add_ps(extra, own)
                    } else {
                        add_ps(own, extra)
                    };
                    store_lanes(e, block + 0x10 * vector, sum);
                }
            });
            block += 0x30;
        }
    }
}

// Typed from 00e29510
pub fn transform_pair(e: &mut Engine, target: Ptr, a: Ptr, b: Ptr) {
    let (target, a, b) = (target.addr(), a.addr(), b.addr());
    // Dot of the vector `v` with the three vectors at `a + 0x10 * k`.
    let combine = |e: &Engine, v: Lanes, k: u32| {
        let first = mul_ps(splat(v, 1), load_lanes(e, a + 0x10 * (k + 1)));
        let second = mul_ps(splat(v, 0), load_lanes(e, a + 0x10 * k));
        let third = mul_ps(splat(v, 2), load_lanes(e, a + 0x10 * (k + 2)));
        add_ps(add_ps(first, second), third)
    };
    let b_first = load_lanes(e, b);
    let sum_a = combine(e, b_first, 0);
    let b_second = load_lanes(e, b + 0x10);
    let sum_b = combine(e, b_second, 3);
    store_lanes(e, target, sum_b);
    let b_first = load_lanes(e, b);
    let sum_c = combine(e, b_first, 6);
    let b_second = load_lanes(e, b + 0x10);
    let sum_d = combine(e, b_second, 9);
    let first = load_lanes(e, target);
    store_lanes(e, target, add_ps(first, sum_a));
    store_lanes(e, target + 0x10, sum_d);
    let second = load_lanes(e, target + 0x10);
    store_lanes(e, target + 0x10, add_ps(second, sum_c));
}

// Typed from 00e29620
pub fn invert_blocks(e: &mut Engine, this: Ptr, source: Ptr) {
    let inverse = this.addr();
    let mut work: [Lanes; 12] =
        std::array::from_fn(|vector| load_lanes(e, source.addr() + 16 * index_word(vector)));
    for word in 0..48u32 {
        e.mem.set_u32(inverse + 4 * word, 0);
    }
    for (vector, component) in [(0u32, 0u32), (1, 1), (2, 2), (9, 0), (10, 1), (11, 2)] {
        e.mem
            .set_u32(inverse + 16 * vector + 4 * component, 0x3f80_0000);
    }
    for b in 0..2usize {
        for c in 0..3usize {
            let u = 3 * b + c;
            let reciprocal = reciprocal(work[9 * b + c][c]);
            let scale = [reciprocal; 4];
            work[u] = mul_ps(scale, work[u]);
            work[6 + u] = mul_ps(scale, work[6 + u]);
            for vector in [index_word(u), 6 + index_word(u)] {
                let row = load_lanes(e, inverse + 16 * vector);
                store_lanes(e, inverse + 16 * vector, mul_ps(scale, row));
            }
            for block_row in 0..2usize {
                for r in 0..3usize {
                    if block_row == b && r == c {
                        continue;
                    }
                    let factor = x87_quiet_bits(work[r + 3 * (block_row + 2 * b)][c]) ^ 0x8000_0000;
                    let factor = [factor; 4];
                    let target = 3 * block_row + r;
                    work[target] = add_ps(mul_ps(factor, work[u]), work[target]);
                    work[6 + target] = add_ps(mul_ps(factor, work[6 + u]), work[6 + target]);
                    for (from, to) in [(u, target), (6 + u, 6 + target)] {
                        let pivot_row = load_lanes(e, inverse + 16 * index_word(from));
                        let old = load_lanes(e, inverse + 16 * index_word(to));
                        store_lanes(
                            e,
                            inverse + 16 * index_word(to),
                            add_ps(mul_ps(factor, pivot_row), old),
                        );
                    }
                }
            }
        }
    }
}

fn index_word(index: usize) -> u32 {
    u32::try_from(index).expect("fixed-size matrix or record index")
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e0_2f30, read_padded_string(u32, Ptr) -> u32),
        entry!(0x00e0_2f60, collect_first_table(Ptr, u32, Ptr)),
        entry!(0x00e0_3010, collect_second_table(Ptr, u32, Ptr)),
        entry!(0x00e0_4a80, upgrade_member_flags(Ptr)),
        entry!(0x00e0_4d90, update_class_list(Ptr, u32)),
        entry!(0x00e0_5c20, release_tree(Ptr)),
        entry!(0x00e0_ab60, sort_records(u32, i32, i32, u32)),
        entry!(0x00e2_9290, add_blocks(Ptr, Ptr)),
        entry!(0x00e2_9380, subtract_blocks(Ptr, Ptr)),
        entry!(0x00e2_9470, multiply_blocks(Ptr, Ptr, Ptr)),
        entry!(0x00e2_9510, transform_pair(Ptr, Ptr, Ptr)),
        entry!(0x00e2_9620, invert_blocks(Ptr, Ptr)),
        entry!(0x00e2_9910, current_time() -> u64),
    ]
}
