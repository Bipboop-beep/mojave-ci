use engine_core::prelude::*;
fn small_array_remove(e: &mut Engine, array: u32, listener: u32) {
    let count = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    if count != 0 {
        for index in 0..count {
            if e.mem.u32(data + index * 4) == listener {
                e.mem.set_u32(data + index * 4, 0);
                return;
            }
        }
    }
    e.mem.set_u32(data.wrapping_sub(4), 0);
}

fn array_slot(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(4))
}

fn constraint_less(e: &mut Engine, a: u32, b: u32, owner: u32) -> bool {
    let key_a = e.mem.u32(a + 0x34);
    let key_b = e.mem.u32(b + 0x34);
    if key_a != key_b {
        return key_a < key_b;
    }
    let other_a = e.mem.u32(a + 0x18) ^ e.mem.u32(a + 0x14) ^ owner;
    let other_b = e.mem.u32(b + 0x18) ^ e.mem.u32(b + 0x14) ^ owner;
    e.mem.u32(other_a + 0xd4) < e.mem.u32(other_b + 0xd4)
}

// Typed from 00c9c140
pub fn listener_removal_nulls_the_first_match_or_the_element_before_the_data(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    small_array_remove(e, this.addr() + 0x200, listener);
}

// Typed from 00c9d250
pub fn hk_algorithm_quick_sort_recursive_cmp_less_constraint(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    owner: u32,
) {
    let mut low = low;
    loop {
        let pivot = e.mem.u32(array_slot(array, (low + high) >> 1));
        let mut left = low;
        let mut right = high;
        loop {
            loop {
                let item = e.mem.u32(array_slot(array, left));
                if !constraint_less(e, item, pivot, owner) {
                    break;
                }
                left += 1;
            }
            loop {
                let item = e.mem.u32(array_slot(array, right));
                if !constraint_less(e, pivot, item, owner) {
                    break;
                }
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let from_right = e.mem.u32(array_slot(array, right));
                let from_left = e.mem.u32(array_slot(array, left));
                e.mem.set_u32(array_slot(array, right), from_left);
                e.mem.set_u32(array_slot(array, left), from_right);
            }
            left += 1;
            right -= 1;
            if left > right {
                break;
            }
        }
        if low < right {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_d250,
                hk_algorithm_quick_sort_recursive_cmp_less_constraint(e, array, low, right, owner)
            );
        }
        low = left;
        if low >= high {
            return;
        }
    }
}
