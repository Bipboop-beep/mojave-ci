use super::shared::mul4;
use super::shared::store_vec4;
use super::shared::sub4;

use super::shared::add4;
use super::shared::rotate_by_columns;
use super::shared::splat;
use super::shared::xor_mask;

use super::shared::load_vec4;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SIGN_MASK: u32 = 0x010c_44d0;

fn addss(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0] + src[0], dst[1], dst[2], dst[3]]
}

type Vec4 = [f32; 4];

fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if dst[i] > src[i] { dst[i] } else { src[i] })
}

// Typed from 00e625c0
pub fn updates_the_best_direction_only_when_it_is_farther(
    e: &mut Engine,
    first: Ptr,
    transform: Ptr,
    direction: Ptr,
    second: Ptr,
    out: Ptr,
) {
    let s = transform.addr();
    let dir = load_vec4(e, direction.addr());
    let rows = [
        load_vec4(e, s),
        load_vec4(e, s + 0x10),
        load_vec4(e, s + 0x20),
    ];
    let negated = xor_mask(e, dir, SIGN_MASK);
    let rotated = rotate_by_columns(rows, dir);
    e.with_stack(0x4c, |e, frame| {
        let f = frame.addr();
        store_vec4(e, f + 0xc, negated);
        store_vec4(e, f + 0x1c, rotated);
        e.vcall(first.addr(), 4, &args![f + 0xc, f + 0x3c]);
        e.vcall(second.addr(), 4, &args![f + 0x1c, f + 0x2c]);
        let second_point = load_vec4(e, f + 0x2c);
        let row1 = load_vec4(e, s + 0x10);
        let row0 = load_vec4(e, s);
        let first_point = load_vec4(e, f + 0x3c);
        let dir = load_vec4(e, direction.addr());
        let by_y = mul4(splat(second_point, 1), row1);
        let by_x = mul4(splat(second_point, 0), row0);
        let row2 = load_vec4(e, s + 0x20);
        let sum = add4(by_y, by_x);
        let by_z = mul4(splat(second_point, 2), row2);
        let row3 = load_vec4(e, s + 0x30);
        let moved = add4(sum, add4(by_z, row3));
        let o = out.addr();
        let product = mul4(sub4(first_point, moved), dir);
        let low = addss(splat(product, 1), product);
        let distance = splat(product, 2)[0] + low[0];
        let limit = e.mem.f32(o + 0x3c);
        if (limit - distance).to_bits() >> 31 != 0 {
            let quiet = |value: f32| f32::from_bits(x87_quiet_bits(value.to_bits()));
            store_vec4(e, o, first_point);
            store_vec4(e, o + 0x20, second_point);
            store_vec4(e, o + 0x10, moved);
            let record = [dir[0], quiet(dir[1]), quiet(dir[2]), quiet(distance)];
            store_vec4(e, o + 0x30, record);
        }
    });
}

// Typed from 00e62c60
pub fn keeps_the_farther_support_point(
    e: &mut Engine,
    this: Ptr,
    best: Ptr,
    direction: Ptr,
    origin: Ptr,
    vertex: Ptr,
) {
    e.with_stack(0x54, |e, frame| {
        let f = frame.addr();
        let negated = xor_mask(e, load_vec4(e, direction.addr()), SIGN_MASK);
        store_vec4(e, f + 4, negated);
        typed_call!(FAMILY,0x00e6_2b20, crate::havok::geometry_support::referenced_arrays::makes_the_support_point_of_the_difference(e, this, direction, Ptr::<()>::new(f + 0x14)));
        typed_call!(FAMILY,0x00e6_2b20, crate::havok::geometry_support::referenced_arrays::makes_the_support_point_of_the_difference(e, this, Ptr::<()>::new(f + 4), vertex));
        let origin_vec = load_vec4(e, origin.addr());
        let near = load_vec4(e, f + 0x14);
        let direction_vec = load_vec4(e, direction.addr());
        let product = mul4(sub4(near, origin_vec), direction_vec);
        let low = addss(splat(product, 1), product);
        let high = splat(product, 2);
        let far = load_vec4(e, vertex.addr());
        let negated_vec = load_vec4(e, f + 4);
        let product = mul4(sub4(far, origin_vec), negated_vec);
        let low_far = addss(splat(product, 1), product);
        let d2 = addss(splat(product, 2), low_far);
        let d1 = addss(high, low);
        let larger = max_ps(d1, d2);
        let difference = d2[0] - d1[0];
        store_vec4(e, best.addr(), larger);
        if difference.to_bits() >> 31 != 0 {
            let supporting = load_vec4(e, f + 0x24);
            let word = e.mem.u32(f + 0x44);
            store_vec4(e, vertex.addr() + 0x10, supporting);
            store_vec4(e, vertex.addr(), near);
            let second = load_vec4(e, f + 0x34);
            store_vec4(e, vertex.addr() + 0x20, second);
            e.mem.set_u32(vertex.addr() + 0x30, word);
        }
    });
}
