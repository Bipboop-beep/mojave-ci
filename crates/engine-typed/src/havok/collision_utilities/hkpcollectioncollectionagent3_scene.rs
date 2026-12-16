use engine_core::prelude::*;
// Typed from 00d36360
pub fn hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    compare: u32,
) {
    let element = |index: i32| array.addr().wrapping_add((index as u32) << 5);
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let key = e.mem.u32(element(middle));
        let (mut i, mut j) = (low, high);
        loop {
            while e.mem.u32(element(i)) < key {
                i = i.wrapping_add(1);
            }
            while key < e.mem.u32(element(j)) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let at_i = e.mem.bytes(element(i), 0x20);
                let at_j = e.mem.bytes(element(j), 0x20);
                e.mem.write(element(i), &at_j);
                e.mem.write(element(j), &at_i);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if low < j {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_6360, hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(e, array, low, j, compare));
        }
        if i >= high {
            return;
        }
        low = i;
    }
}
