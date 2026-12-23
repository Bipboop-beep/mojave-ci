use super::HkgpConvexHullImpl;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
fn fld(value: f32) -> f64 {
    f64::from(super::quiet(value))
}

fn squared_distance(vector: Vec4, centre: Vec4) -> f32 {
    let difference = sub(vector, centre);
    sum3(mul(difference, difference))
}

fn store_bits_at(e: &mut Engine, at: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;

type Vec4 = [f32; 4];

use crate::havok::maths::sum3;

use crate::havok::bv_tree_agent3::zip_with;

const SORT_NEGATIVE_ONE: u32 = 0x0101_a6b0;

use crate::havok::convex_hulls::assert_indices;

fn grid_coordinate(e: &mut Engine, limits: &GridLimits, value: f32) -> i32 {
    let quiet = super::quiet(value);
    let m = if fld(quiet) > limits.top_double {
        super::quiet(limits.top_float)
    } else {
        quiet
    };
    let (rounding, base) = if fld(m) < limits.bottom_double {
        (
            super::quiet(limits.round_down),
            super::quiet(limits.bottom_float),
        )
    } else if fld(m) < 0.0 {
        (super::quiet(limits.round_down), m)
    } else {
        (super::quiet(e.mem.f32(HALF_FLOAT)), m)
    };
    let sum = (x87_step(fld(rounding)) + fld(base)).value();
    engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,sum); registers sum).i32()
}

use crate::havok::convex_hulls::grid_limits;

fn product_64(e: &mut Engine, first: i32, second: i32) -> i64 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_c300,
        crate::crt::math::allmul(e, first as i64 as u64, second as i64 as u64)
    ) as i64
}

use crate::havok::convex_hulls::GridLimits;

const HALF_FLOAT: u32 = 0x0101_6248;

// Typed from 00d7a420
pub fn sort_node_pointers(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    visit_sort_node_pointers(e, data, low, high, centre)
}

fn visit_sort_node_pointers(e: &mut Engine, data: u32, low: i32, high: i32, _centre: Ptr) {
    let key = |e: &Engine, index: i32| -> i32 {
        let node = e.mem.u32(data.wrapping_add(4 * index as u32));
        e.mem.i32(node + 0x38)
    };
    let mut low = low;
    loop {
        let middle = (low.wrapping_add(high)) >> 1;
        let pivot = e.mem.u32(data.wrapping_add(4 * middle as u32));
        let mut left = low;
        let mut right = high;
        loop {
            let pivot_key = e.mem.i32(pivot + 0x38);
            while key(e, left) < pivot_key {
                left += 1;
            }
            while pivot_key < key(e, right) {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let at_left = data.wrapping_add(4 * left as u32);
                let at_right = data.wrapping_add(4 * right as u32);
                let a = e.mem.u32(at_left);
                let b = e.mem.u32(at_right);
                e.mem.set_u32(at_right, a);
                e.mem.set_u32(at_left, b);
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_a420,
                sort_node_pointers(e, data, low, right, _centre)
            );
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7aaf0
pub fn sort_by_distance(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    visit_sort_by_distance(e, data, low, high, centre)
}

fn visit_sort_by_distance(e: &mut Engine, data: u32, low: i32, high: i32, centre: Ptr) {
    let element = |index: i32| data.wrapping_add((index as u32).wrapping_shl(4));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = load_vec(e, element(middle));
        let mut left = low;
        let mut right = high;
        loop {
            let centre_vector = load_vec(e, centre.addr());
            let pivot_distance = squared_distance(pivot, centre_vector);
            while fld(pivot_distance)
                > fld(squared_distance(load_vec(e, element(left)), centre_vector))
            {
                left += 1;
            }
            while fld(squared_distance(load_vec(e, element(right)), centre_vector))
                > fld(pivot_distance)
            {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let from_right = load_bits(e, element(right));
                let from_left = load_bits(e, element(left));
                store_bits_at(e, element(right), from_left);
                store_bits_at(e, element(left), from_right);
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_aaf0,
                sort_by_distance(e, data, low, right, centre)
            );
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7af90
pub fn sort_grid_records(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    visit_sort_grid_records(e, data, low, high, extra)
}

fn visit_sort_grid_records(e: &mut Engine, data: u32, low: i32, high: i32, _extra: u32) {
    let record = |index: i32| data.wrapping_add((index as u32).wrapping_shl(6));
    let key = |e: &Engine, index: i32| -> [i32; 3] {
        let at = record(index);
        [
            e.mem.i32(at + 0x20),
            e.mem.i32(at + 0x24),
            e.mem.i32(at + 0x28),
        ]
    };
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = key(e, middle);
        let mut left = low;
        let mut right = high;
        loop {
            while key(e, left) < pivot {
                left += 1;
            }
            while pivot < key(e, right) {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let (from_right, from_left) = (record(right), record(left));
                let mut saved = [0u32; 10];
                for (word, slot) in saved.iter_mut().enumerate() {
                    *slot = e.mem.u32(
                        from_right
                            + 0x10
                            + 4 * u32::try_from(word).expect("index fits in a game word"),
                    );
                }
                saved[7] = super::quiet_bits(saved[7]);
                for word in 0..10u32 {
                    let value = e.mem.u32(from_left + 0x10 + 4 * word);
                    let value = if word == 7 {
                        super::quiet_bits(value)
                    } else {
                        value
                    };
                    e.mem.set_u32(from_right + 0x10 + 4 * word, value);
                }
                for (word, value) in saved.iter().enumerate() {
                    e.mem.set_u32(
                        from_left
                            + 0x10
                            + 4 * u32::try_from(word).expect("index fits in a game word"),
                        *value,
                    );
                }
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_af90,
                sort_grid_records(e, data, low, right, _extra)
            );
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7b160
pub fn sort_weights(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    visit_sort_weights(e, data, low, high, extra)
}

fn visit_sort_weights(e: &mut Engine, data: u32, low: i32, high: i32, _extra: u32) {
    let minus_one: f64 = e.global(SORT_NEGATIVE_ONE);
    let record = |index: i32| data.wrapping_add((index as u32).wrapping_mul(12));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = fld(e.mem.f32(record(middle) + 8));
        let mut left = low;
        let mut right = high;
        loop {
            while ((x87_step(fld(e.mem.f32(record(left) + 8))) - pivot) * minus_one).value() > 0.0 {
                left += 1;
            }
            while ((x87_step(pivot) - fld(e.mem.f32(record(right) + 8))) * minus_one).value() > 0.0
            {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                for word in 0..3u32 {
                    let a = e.mem.u32(record(right) + 4 * word);
                    let b = e.mem.u32(record(left) + 4 * word);
                    e.mem.set_u32(record(right) + 4 * word, b);
                    e.mem.set_u32(record(left) + 4 * word, a);
                }
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_b160,
                sort_weights(e, data, low, right, _extra)
            );
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7b270
pub fn sort_scores(e: &mut Engine, data: u32, low: i32, high: i32, extra: u32) {
    visit_sort_scores(e, data, low, high, extra)
}

fn visit_sort_scores(e: &mut Engine, data: u32, low: i32, high: i32, _extra: u32) {
    let record = |index: i32| data.wrapping_add((index as u32).wrapping_shl(3));
    let mut low = low;
    loop {
        let middle = low.wrapping_add(high) >> 1;
        let pivot = fld(e.mem.f32(record(middle) + 4));
        let mut left = low;
        let mut right = high;
        loop {
            while (x87_step(fld(e.mem.f32(record(left) + 4))) - pivot).value() > 0.0 {
                left += 1;
            }
            while (x87_step(pivot) - fld(e.mem.f32(record(right) + 4))).value() > 0.0 {
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                for word in 0..2u32 {
                    let a = e.mem.u32(record(right) + 4 * word);
                    let b = e.mem.u32(record(left) + 4 * word);
                    e.mem.set_u32(record(right) + 4 * word, b);
                    e.mem.set_u32(record(left) + 4 * word, a);
                }
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_b270,
                sort_scores(e, data, low, right, _extra)
            );
        }
        if left >= high {
            return;
        }
        low = left;
    }
}

// Typed from 00d7b330
pub fn contains_hull_point(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    point: Ptr,
    exact: u8,
    tolerance: f32,
) -> bool {
    let at = this.addr();
    if exact == 0 {
        let limits = grid_limits(e);
        let cell: Vec4 =
            std::array::from_fn(|lane| {
                f32::from_bits(e.mem.u32(
                    point.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                ))
            });
        let offset = load_vec(e, at + 0xf0);
        let scale = load_vec(e, at + 0x100);
        let q = mul(sub(cell, offset), scale);
        let mut outside = false;
        let mut integers = [0i32; 3];
        for (lane, integer) in integers.iter_mut().enumerate() {
            let high = fld(q[lane]) > limits.top_double;
            let low = !high && fld(limits.bottom_float) > fld(q[lane]);
            outside |= high || low;
            *integer = grid_coordinate(e, &limits, q[lane]);
        }
        if outside {
            return false;
        }
        let mut node = e.mem.u32(at + 0x3c);
        while node != 0 {
            let normal_z = e.mem.i32(node + 0x28);
            let product_2 = product_64(e, normal_z, integers[2]);
            let normal_y = e.mem.i32(node + 0x24);
            let product_1 = product_64(e, normal_y, integers[1]);
            let sum = product_2.wrapping_add(product_1);
            let normal_x = e.mem.i32(node + 0x20);
            let product_0 = product_64(e, normal_x, integers[0]);
            let constant =
                i64::from(e.mem.u32(node + 0x30)) | i64::from(e.mem.i32(node + 0x34)) << 32;
            let total = sum.wrapping_add(product_0).wrapping_add(constant);
            if total > 0 {
                return false;
            }
            node = e.mem.u32(node);
        }
        true
    } else {
        assert_indices(e, this, 0x00d7_b57d);
        let count = e.mem.i32(at + 0x58);
        if count <= 0 {
            return true;
        }
        let limit = fld(tolerance);
        let planes = e.mem.u32(at + 0x54);
        let vector = load_vec(e, point.addr());
        let mut plane = planes;
        let mut index = 0;
        loop {
            let values = load_vec(e, plane);
            let products = mul(values, vector);
            let distance = super::quiet(sum3(products) + values[3]);
            if fld(distance) > limit {
                return false;
            }
            index += 1;
            plane = plane.wrapping_add(0x10);
            if index >= count {
                break;
            }
        }
        true
    }
}
