use super::sdk::{add4, load4, max4, min4, mul4, store4, sub4, Lanes};
use engine_core::prelude::*;

const TWOS: u32 = 0x010c_71e0;
const ABS_MASK: u32 = 0x0101_7d10;
const ANGULAR_VELOCITY: u32 = 0xe0;
const BASIS: u32 = 0x60;
const CENTER_OF_MASS: u32 = 0x60;
const CENTRE: u32 = 0x20;
const CENTRE_OF_MASS: u32 = 0x60;
const HALF_EXTENTS: u32 = 0x30;
const HALF_FLOAT: u32 = 0x0101_6248;
const HALVES: u32 = 0x010c_71d0;
const INERTIA_AND_MASS_INV: u32 = 0xc0;
const INVERSE_INERTIA: u32 = 0xc0;
const LINEAR_VELOCITY: u32 = 0xd0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MOTION_ROTATION: u32 = 0x10;
const NORMAL_ROW: u32 = 0xa2;
const ONES: u32 = 0x010e_c7f0;
const PIVOT_A: u32 = 0x50;
const PIVOT_B: u32 = 0x90;
const PLANE: u32 = 0x10;
const PLANE_ROTATION: u32 = 0x20;
const PLANE_SHAPE_VTABLE: u32 = 0x010d_0e18;
const PLANE_TOLERANCE: u32 = 0x0104_ffb8;
const QUARTER_SCALAR: u32 = 0x0101_622c;
const THIRD_SCALAR: u32 = 0x0106_c2e0;
const THREE_FLOAT: u32 = 0x0101_7718;
const THREE_LANES: u32 = 0x010c_71c0;
const TOLERANCE: u32 = 0x0104_da4c;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const ZERO_VECTOR: u32 = 0x010c_7160;

fn add_low_with_payload(dest: Lanes, source: Lanes) -> Lanes {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}

fn add_with_payload(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}

fn below_zero_mask(v: Lanes) -> u32 {
    (0..3).fold(0, |mask, i| mask | (u32::from(v[i] < 0.0) << i))
}

fn broadcast(x: f32) -> Lanes {
    [x; 4]
}

fn cmpltps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| f32::from_bits(if a[lane] < b[lane] { u32::MAX } else { 0 }))
}

fn combine_lanes(a: Lanes, b: Lanes, f: impl Fn(f32, f32) -> f32) -> Lanes {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn complete_basis(e: &mut Engine, data: u32, index: u32) -> u32 {
    let normal = data + BASIS + 0x10 * index;
    let quiet: [f32; 3] = [0, 1, 2].map(|lane| x87_quiet(e.mem.f32(normal + 4 * lane)));
    let magnitude = quiet.map(f32::abs);
    let greater = |a: f32, b: f32| a.partial_cmp(&b) == Some(Ordering::Greater);
    let (smallest, mut chosen, other) = if greater(magnitude[0], magnitude[1]) {
        (magnitude[1], 1usize, 0usize)
    } else {
        (magnitude[0], 0usize, 1usize)
    };

    if !greater(smallest, magnitude[2]) {
        chosen = 2;
    }
    let row = data + BASIS + 0x10 * ((index + 1) % 3);
    let mut perpendicular = [0.0f32; 4];
    perpendicular[other] = quiet[chosen];
    perpendicular[chosen] = -quiet[other];
    store4(e, row, perpendicular);
    let inverse = reciprocal_length(
        e,
        sum_xyz(combine_lanes(perpendicular, perpendicular, |a, b| a * b)),
    );
    let unit = combine_lanes([inverse; 4], perpendicular, |a, b| a * b);
    store4(e, row, unit);
    let normal_vector = load4(e, normal);
    let unit = load4(e, row);
    store4(
        e,
        data + BASIS + 0x10 * ((index + 2) % 3),
        cross_yzx(normal_vector, unit),
    );
    (index + 2) / 3
}

fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn cross_product(a: Lanes, b: Lanes) -> Lanes {
    sub4(
        mul4(rotate_c9(a), rotate_d2(b)),
        mul4(rotate_d2(a), rotate_c9(b)),
    )
}

fn cross_sse(r: Lanes, v: Lanes) -> Lanes {
    use engine_core::sse::{mulps, subps};
    let minus = mulps(shuffle_lanes(v, v, 0xc9), shuffle_lanes(r, r, 0xd2));
    let plus = mulps(shuffle_lanes(v, v, 0xd2), shuffle_lanes(r, r, 0xc9));
    subps(plus, minus)
}

fn cross_yzx(a: Lanes, b: Lanes) -> Lanes {
    let plus = combine_lanes(
        shuffle_lanes(a, a, 0xc9),
        shuffle_lanes(b, b, 0xd2),
        |x, y| x * y,
    );
    let minus = combine_lanes(
        shuffle_lanes(a, a, 0xd2),
        shuffle_lanes(b, b, 0xc9),
        |x, y| x * y,
    );
    combine_lanes(plus, minus, |x, y| x - y)
}

fn dot_xyz(a: Lanes, b: Lanes) -> f32 {
    sum_xyz(combine_lanes(a, b, |x, y| x * y))
}

fn dot_xyz_sse(a: Lanes, b: Lanes) -> f32 {
    use engine_core::sse::{add, mulps};
    let p = mulps(a, b);
    add(p[2], add(p[1], p[0]))
}

fn edge_function(a: Lanes, s: [Lanes; 3], b: Lanes, n: Lanes) -> Lanes {
    std::array::from_fn(|lane| {
        let d = [a[0] - s[0][lane], a[1] - s[1][lane], a[2] - s[2][lane]];
        let v = [b[0] - s[0][lane], b[1] - s[1][lane], b[2] - s[2][lane]];
        let c1 = v[2] * d[1] - d[2] * v[1];
        let c2 = d[2] * v[0] - v[2] * d[0];
        let c3 = v[1] * d[0] - d[1] * v[0];
        n[2] * c3 + ((n[1] * c2) + ((n[0] * c1) + 0.0))
    })
}

fn edge_term(x: Lanes, y: Lanes, normal: Lanes) -> f32 {
    sum_xyz(mul4(
        sub4(
            mul4(rotate_d2(x), rotate_c9(y)),
            mul4(rotate_c9(x), rotate_d2(y)),
        ),
        normal,
    ))
}

fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}

fn feature_byte(mask: u32, flags: u32) -> u8 {
    (((mask & 7) << 4) | ((flags >> 0x1c) & 8)) as u8
}

fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}

fn inverse_mass(e: &Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr() + INERTIA_AND_MASS_INV + 0xc)
}

fn lane_bits(v: Lanes) -> [u32; 4] {
    v.map(f32::to_bits)
}

fn lane_sums(u: Lanes, v: Lanes, w: Lanes) -> Lanes {
    let low = unpcklps(u, v);
    let high = unpckhps(u, v);
    let first = movlhps(low, w);
    let second = shuffle_lanes(movhlps(first, low), w, 0xd4);
    let third = shuffle_lanes(high, w, 0xe4);
    add4(third, add4(second, first))
}

fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}

fn load_point(e: &Engine, at: Ptr) -> Lanes {
    let at = at.addr();
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}

fn load_wrapped(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| e.mem.f32(address.wrapping_add(4 * lane as u32)))
}

fn movhlps(dst: Lanes, src: Lanes) -> Lanes {
    [src[2], src[3], dst[2], dst[3]]
}

fn movlhps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[0], dst[1], src[0], src[1]]
}

fn movmskps(v: Lanes) -> u32 {
    lane_bits(v)
        .iter()
        .enumerate()
        .fold(0, |mask, (lane, bits)| mask | (bits >> 31) << lane)
}

fn multiply_with_payload(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}

fn normalised(e: &Engine, v: Lanes) -> Lanes {
    let inverse = reciprocal_length(e, dot_xyz(v, v));
    v.map(|lane| inverse * lane)
}

fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}

fn perpendicular(e: &Engine, vector: u32) -> [u32; 4] {
    let lane = |index: u32| x87_quiet_bits(e.mem.u32(vector + 4 * index));
    let absolute = |index: u32| f32::from_bits(lane(index) & 0x7fff_ffff);
    let (a0, a1, a2) = (absolute(0), absolute(1), absolute(2));
    let (low, high, smallest) = if a0 > a1 { (0, 1, a1) } else { (1, 0, a0) };
    let second = if smallest > a2 { high } else { 2 };
    let mut result = [0u32; 4];
    result[low] = lane(second as u32);
    result[second] = lane(low as u32) ^ 0x8000_0000;
    result
}

fn reciprocal_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_FLOAT);
    let three: f32 = e.global(THREE_FLOAT);
    let half: f32 = e.global(HALF_FLOAT);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

fn reciprocal_length_from_memory(e: &Engine, squared: f32) -> f32 {
    let zero = f32::from_bits(e.mem.u32(ZERO_FLOAT));
    let half = f32::from_bits(e.mem.u32(HALF_FLOAT));
    let three = f32::from_bits(e.mem.u32(THREE_FLOAT));
    refined_inverse_length(squared, zero, half, three)
}

fn refined_inverse_length(squared: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = engine_core::x87::rsqrt_estimate(squared);
    let step = three - (squared * estimate) * estimate;
    let value = (half * estimate) * step;
    if squared == zero {
        0.0
    } else {
        value
    }
}

fn refined_rsqrt(e: &Engine, x: f32) -> f32 {
    let zero = e.mem.f32(ZERO_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let r = engine_core::x87::rsqrt_estimate(x);
    let value = (half * r) * (three - (x * r) * r);
    if x == zero {
        0.0
    } else {
        value
    }
}

fn replicate_axis(v: Lanes, lane: u8) -> Lanes {
    shuffle_lanes(v, v, 0x55 * lane)
}

fn replicate_component(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

fn reset_rotation(e: &mut Engine, data: u32) {
    for row in 0..3 {
        store4(e, data + PLANE_ROTATION + 0x10 * row, [0.0; 4]);
        e.mem
            .set_f32(data + PLANE_ROTATION + 0x10 * row + 4 * row, 1.0);
    }
}

fn rotate_by_quaternion(
    e: &Engine,
    quaternion: Lanes,
    vector: Lanes,
    cross: Lanes,
    products: Lanes,
) -> Lanes {
    let mut y_sum = replicate_component(products, 1);
    y_sum[0] = engine_core::sse::add(y_sum[0], products[0]);
    let mut dot = replicate_component(products, 2);
    dot[0] = engine_core::sse::add(dot[0], y_sum[0]);
    let w = shuffle_lanes(quaternion, quaternion, 0xff);
    let cross_w = engine_core::sse::mulps(cross, w);
    let w_squared = engine_core::sse::mulps(w, w);
    let half_offsets = load4(e, TWOS);
    let biased = engine_core::sse::addps(w_squared, half_offsets);
    let along = engine_core::sse::mulps(biased, vector);
    let dot_q = engine_core::sse::mulps(replicate_component(dot, 0), quaternion);
    let combined = engine_core::sse::addps(along, dot_q);
    let sum = engine_core::sse::addps(cross_w, combined);
    engine_core::sse::addps(sum, sum)
}

fn rotate_c9(v: Lanes) -> Lanes {
    shuffle_lanes(v, v, 0xc9)
}

fn rotate_d2(v: Lanes) -> Lanes {
    shuffle_lanes(v, v, 0xd2)
}

fn rotation(e: &Engine, motion: u32) -> (Lanes, Lanes, Lanes) {
    (
        load4(e, motion + MOTION_ROTATION),
        load4(e, motion + MOTION_ROTATION + 0x10),
        load4(e, motion + MOTION_ROTATION + 0x20),
    )
}

fn rows_times_sse(v: Lanes, r0: Lanes, r1: Lanes, r2: Lanes, z_lane_first: bool) -> Lanes {
    use engine_core::sse::{addps, mulps};
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let column_x = movlhps(low, r2);
    let column_y = shuffle_lanes(movhlps(column_x, low), r2, 0xd4);
    let column_z = shuffle_lanes(high, r2, 0xe4);
    let part_y = mulps(replicate_axis(v, 1), column_y);
    let part_x = mulps(replicate_axis(v, 0), column_x);
    let part_z = if z_lane_first {
        mulps(replicate_axis(v, 2), column_z)
    } else {
        mulps(column_z, replicate_axis(v, 2))
    };
    addps(addps(part_y, part_x), part_z)
}

fn rows_weighted(s: Lanes, r0: Lanes, r1: Lanes, r2: Lanes, old: Lanes) -> Lanes {
    use engine_core::sse::{addps, mulps};
    let part_y = mulps(replicate_axis(s, 1), r1);
    let part_x = mulps(replicate_axis(s, 0), r0);
    let part_z = mulps(replicate_axis(s, 2), r2);
    addps(addps(addps(part_y, part_x), part_z), old)
}

fn scaled_add(scale: f32, direction: Lanes, base: Lanes) -> Lanes {
    engine_core::sse::addps(engine_core::sse::mulps([scale; 4], direction), base)
}

fn set_centres_of_mass_sse(e: &mut Engine, state: u32, transform: u32, translation: Lanes) {
    use engine_core::sse::{addps, mulps};
    let time = x87_quiet_bits(e.mem.u32(state + 0x4c));
    let v = load4(e, state + 0x80);
    let c0 = load4(e, transform);
    let c1 = load4(e, transform + 0x10);
    let c2 = load4(e, transform + 0x20);
    let mixed = addps(mulps(broadcast(v[1]), c1), mulps(broadcast(v[0]), c0));
    let rotated = addps(mixed, mulps(broadcast(v[2]), c2));
    let centre = addps(rotated, translation);
    store4(e, state + 0x40, centre);
    store4(e, state + 0x50, centre);
    e.mem.set_u32(state + 0x4c, time);
    e.mem.set_f32(state + 0x5c, 0.0);
}

fn shuffle_c9(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}

fn shuffle_d2(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}

fn shuffle_lanes(dest: Lanes, src: Lanes, imm: u8) -> Lanes {
    let pick = |v: Lanes, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dest, 0), pick(dest, 2), pick(src, 4), pick(src, 6)]
}

fn splat_at(e: &Engine, at: u32) -> Lanes {
    [e.mem.f32(at); 4]
}

fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}

fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}

fn store_wrapped(e: &mut Engine, address: u32, value: Lanes) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(address.wrapping_add(4 * lane as u32), *part);
    }
}

fn subtract_with_payload(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}

fn sum_of_products(p: Lanes) -> f32 {
    engine_core::sse::add(p[2], engine_core::sse::add(p[1], p[0]))
}

fn sum_xyz(v: Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}

fn sum_xyzw(x: Lanes) -> f32 {
    (x[3] + x[1]) + (x[2] + x[0])
}

fn transform_point(e: &Engine, columns_address: u32, v: Lanes) -> Lanes {
    let c1 = load_wrapped(e, columns_address.wrapping_add(0x10));
    let c0 = load_wrapped(e, columns_address);
    let by_y = multiply_with_payload(shuffle_lanes(v, v, 0x55), c1);
    let by_x = multiply_with_payload(shuffle_lanes(v, v, 0x00), c0);
    let sum = add_with_payload(by_y, by_x);
    let c2 = load_wrapped(e, columns_address.wrapping_add(0x20));
    let by_z = multiply_with_payload(shuffle_lanes(v, v, 0xaa), c2);
    let translation = load_wrapped(e, columns_address.wrapping_add(0x30));
    let tail = add_with_payload(by_z, translation);
    add_with_payload(sum, tail)
}

fn triangle_normal(ab: Lanes, ac: Lanes) -> Lanes {
    sub4(
        mul4(rotate_d2(ac), rotate_c9(ab)),
        mul4(rotate_c9(ac), rotate_d2(ab)),
    )
}

fn triangle_numerators(p: Lanes, a: Lanes, b: Lanes, c: Lanes) -> (Lanes, Lanes) {
    let ab = sub4(c, b);
    let ca = sub4(a, c);
    let ba = sub4(b, a);
    let normal = cross_product(ab, ca);
    let first = mul4(cross_product(sub4(p, b), ab), normal);
    let second = mul4(cross_product(sub4(p, c), ca), normal);
    let third = mul4(cross_product(sub4(p, a), ba), normal);
    (lane_sums(first, second, third), normal)
}

fn unpckhps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[2], src[2], dst[3], src[3]]
}

fn unpcklps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[0], src[0], dst[1], src[1]]
}

fn within(e: &Engine, a: Lanes, b: Lanes, epsilon: f32) -> [bool; 4] {
    let mask: [u32; 4] = std::array::from_fn(|lane| e.mem.u32(ABS_MASK + 4 * lane as u32));
    let difference = sub4(a, b);
    std::array::from_fn(|lane| f32::from_bits(difference[lane].to_bits() & mask[lane]) <= epsilon)
}

// Typed from 00c7f690
pub fn set_transformed_inverse_pos(e: &mut Engine, this: Ptr, transform: Ptr, vector: Ptr) {
    let translation = load4(e, transform.addr() + 0x30);
    let v: Lanes = engine_core::sse::subps(load4(e, vector.addr()), translation);
    let c0 = load4(e, transform.addr());
    let c1 = load4(e, transform.addr() + 0x10);
    let c2 = load4(e, transform.addr() + 0x20);
    let row0 = [c0[0], c1[0], c2[0], c2[1]];
    let row1 = [c0[1], c1[1], c2[1], c2[3]];
    let row2 = [c0[2], c1[2], c2[2], c2[3]];
    let by_y = engine_core::sse::mulps(replicate_component(v, 1), row1);
    let by_x = engine_core::sse::mulps(replicate_component(v, 0), row0);

    let by_z = engine_core::sse::mulps(row2, replicate_component(v, 2));
    store4(
        e,
        this.addr(),
        engine_core::sse::addps(engine_core::sse::addps(by_y, by_x), by_z),
    );
}

// Typed from 00c7f7a0
pub fn rotate_scaled_vector(e: &mut Engine, this: Ptr, transform: Ptr, vector: Ptr) {
    let t = transform.addr();
    let quaternion = load4(e, t.wrapping_add(0x10));
    let scale = load4(e, t.wrapping_add(0x20));
    let v = load4(e, vector.addr());
    let scaled = engine_core::sse::mulps(scale, v);
    let products = engine_core::sse::mulps(quaternion, scaled);
    let left = engine_core::sse::mulps(
        shuffle_lanes(quaternion, quaternion, 0xc9),
        shuffle_lanes(scaled, scaled, 0xd2),
    );
    let right = engine_core::sse::mulps(
        shuffle_lanes(quaternion, quaternion, 0xd2),
        shuffle_lanes(scaled, scaled, 0xc9),
    );
    let cross = engine_core::sse::subps(left, right);
    let rotated = rotate_by_quaternion(e, quaternion, scaled, cross, products);
    store4(e, this.addr(), rotated);
    let translation = load4(e, t);
    store4(
        e,
        this.addr(),
        engine_core::sse::addps(translation, rotated),
    );
}

// Typed from 00cb2700
pub fn perpendicular_unit_vector(e: &mut Engine, this: Ptr, vector: Ptr) {
    let bits = perpendicular(e, vector.addr());
    let u: Lanes = bits.map(f32::from_bits);
    let scale = refined_rsqrt(e, sum_xyz(mul4(u, u)));
    let mut result = mul4([scale; 4], u);
    result[3] = 0.0;
    store4(e, this.addr(), result);
}

// Typed from 00cd51c0
pub fn matrix3_get_determinant(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let base = this.addr();
    let zero = e.mem.f32(ZERO_FLOAT);
    let element = |e: &Engine, offset: u32| e.mem.f32(base + offset);
    let (m04, m14, m24) = (element(e, 0x4), element(e, 0x14), element(e, 0x24));
    let (m08, m18, m28) = (element(e, 0x8), element(e, 0x18), element(e, 0x28));
    let (m00, m10, m20) = (element(e, 0x0), element(e, 0x10), element(e, 0x20));
    let row_y = [m04, m14, m24, zero];
    let row_z = [m08, m18, m28, zero];
    let row_x = [m00, m10, m20, zero];
    let left = engine_core::sse::mulps(
        shuffle_lanes(row_z, row_z, 0xc9),
        shuffle_lanes(row_y, row_y, 0xd2),
    );
    let right = engine_core::sse::mulps(
        shuffle_lanes(row_z, row_z, 0xd2),
        shuffle_lanes(row_y, row_y, 0xc9),
    );
    let products = engine_core::sse::mulps(engine_core::sse::subps(right, left), row_x);
    let sum = sum_of_products(products);
    store4(e, out.addr(), [sum, products[2], products[2], products[2]]);

    out
}

// Typed from 00ce2a50
pub fn normalise_quaternion_pair(e: &mut Engine, first: Ptr, second: Ptr) -> Ptr {
    let (first_at, second_at) = (first.addr(), second.addr());
    let a = load4(e, first_at);
    let b = load4(e, second_at);
    let squared_a = dot_xyz(a, a);
    let squared_b = dot_xyz(b, b);
    let lanes = [squared_a, squared_a, squared_a, squared_b];
    let three = load4(e, THREE_LANES);
    let half = load4(e, HALVES);
    let scale: Lanes = std::array::from_fn(|lane| {
        let estimate = engine_core::x87::rsqrt_estimate(lanes[lane]);
        (three[lane] - (estimate * lanes[lane]) * estimate) * (estimate * half[lane])
    });
    store4(e, first_at, mul4(broadcast(scale[0]), a));
    let b = load4(e, second_at);
    store4(e, second_at, mul4(broadcast(scale[3]), b));
    second
}

// Typed from 00ce5120
pub fn qs_transform_is_approximately_equal(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    other: Ptr,
    epsilon: f32,
) -> Ptr {
    let first = within(e, load4(e, this.addr()), load4(e, other.addr()), epsilon);
    let second = within(
        e,
        load4(e, this.addr() + 0x20),
        load4(e, other.addr() + 0x20),
        epsilon,
    );
    if !(first[..3].iter().all(|lane| *lane) && second[..3].iter().all(|lane| *lane)) {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    let mut quaternion = load4(e, this.addr() + 0x10);
    let target = load4(e, other.addr() + 0x10);
    if sum_xyzw(mul4(quaternion, target)) < 0.0 {
        let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
        quaternion = mul4([minus_one; 4], quaternion);
    }
    let close = within(e, quaternion, target, epsilon);
    e.mem
        .set_u8(out.addr(), u8::from(close.iter().all(|lane| *lane)));
    out
}

// Typed from 00cf20d0
pub fn swept_transform_util_warp_to_position(e: &mut Engine, position: Ptr, motion_state: Ptr) {
    let state = motion_state.addr();
    store4(e, state + 0x90, broadcast(0.0));
    let position_lanes = load4(e, position.addr());
    store4(e, state + 0x30, position_lanes);
    let position_lanes = load4(e, position.addr());
    set_centres_of_mass_sse(e, state, state, position_lanes);
    let rotation = load4(e, state + 0x70);
    store4(e, state + 0x60, rotation);
}

// Typed from 00d1e090
pub fn keyframed_rigid_motion_get_projected_point_velocity(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    velocity: Ptr,
    distance: Ptr,
) {
    let me = this.addr();
    let centre = load4(e, me + 0x60);

    use engine_core::sse::{add, mulps, subps};
    let sum = |v: [f32; 4]| add(v[2], add(v[1], v[0]));
    let yzxw = |v: [f32; 4]| [v[1], v[2], v[0], v[3]];
    let zxyw = |v: [f32; 4]| [v[2], v[0], v[1], v[3]];
    let arm = subps(load4(e, point.addr()), centre);
    let direction = load4(e, normal.addr());
    let linear = mulps(load4(e, me + 0xd0), direction);
    let moment = subps(
        mulps(yzxw(direction), zxyw(arm)),
        mulps(zxyw(direction), yzxw(arm)),
    );
    let angular = mulps(moment, load4(e, me + 0xe0));
    let along = add(sum(angular), sum(linear));
    e.mem.set_f32(velocity.addr(), x87_quiet(along));
    e.mem.set_f32(distance.addr(), 0.0);
}

// Typed from 00d1e4a0
pub fn sphere_motion_apply_angular_impulse(e: &mut Engine, this: Ptr, impulse: Ptr) {
    let base = this.addr();
    let inverse = load4(e, base + INVERSE_INERTIA);
    let change = mul4(inverse, load4(e, impulse.addr()));
    let angular = add4(change, load4(e, base + ANGULAR_VELOCITY));
    store4(e, base + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1e4d0
pub fn sphere_motion_apply_force(e: &mut Engine, this: Ptr, delta_time: f32, force: Ptr) {
    let base = this.addr();
    let scaled = engine_core::sse::mulps([delta_time; 4], load4(e, force.addr()));
    let inverse_mass = replicate_axis(load4(e, base + INVERSE_INERTIA), 3);
    let linear = engine_core::sse::addps(
        engine_core::sse::mulps(inverse_mass, scaled),
        load4(e, base + LINEAR_VELOCITY),
    );
    store4(e, base + LINEAR_VELOCITY, linear);
}

// Typed from 00d1e920
pub fn box_motion_apply_force(e: &mut Engine, this: Ptr, delta_time: f32, force: Ptr) {
    let motion = this.addr();
    let force = load4(e, force.addr());
    let scaled = engine_core::sse::mulps([delta_time; 4], force);
    let inverse = load4(e, motion + INVERSE_INERTIA);
    let change = engine_core::sse::mulps(replicate_axis(inverse, 3), scaled);
    let velocity = load4(e, motion + LINEAR_VELOCITY);
    store4(
        e,
        motion + LINEAR_VELOCITY,
        engine_core::sse::addps(change, velocity),
    );
}

// Typed from 00d1e9f0
pub fn box_motion_apply_point_impulse(e: &mut Engine, this: Ptr, impulse: Ptr, point: Ptr) {
    use engine_core::sse::{addps, mulps, subps};
    let motion = this.addr();
    let inverse = load4(e, motion + INVERSE_INERTIA);
    let impulse = load4(e, impulse.addr());
    let linear = addps(
        mulps(replicate_axis(inverse, 3), impulse),
        load4(e, motion + LINEAR_VELOCITY),
    );
    store4(e, motion + LINEAR_VELOCITY, linear);
    let arm = subps(load4(e, point.addr()), load4(e, motion + CENTRE_OF_MASS));
    let torque = cross_sse(arm, impulse);
    let (r0, r1, r2) = rotation(e, motion);
    let local = mulps(rows_times_sse(torque, r0, r1, r2, false), inverse);
    let angular = rows_weighted(local, r0, r1, r2, load4(e, motion + ANGULAR_VELOCITY));
    store4(e, motion + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1eaf0
pub fn box_motion_apply_angular_impulse(e: &mut Engine, this: Ptr, impulse: Ptr) {
    let motion = this.addr();
    let (r0, r1, r2) = rotation(e, motion);
    let impulse = load4(e, impulse.addr());
    let inverse = load4(e, motion + INVERSE_INERTIA);
    let local = engine_core::sse::mulps(rows_times_sse(impulse, r0, r1, r2, true), inverse);
    let angular = rows_weighted(local, r0, r1, r2, load4(e, motion + ANGULAR_VELOCITY));
    store4(e, motion + ANGULAR_VELOCITY, angular);
}

// Typed from 00d1eec0
pub fn character_motion_apply_point_impulse(e: &mut Engine, this: Ptr, impulse: Ptr, point: Ptr) {
    let me = this.addr();
    let mass_inv = inverse_mass(e, this);
    let j = load4(e, impulse.addr());
    let linear = load4(e, me + LINEAR_VELOCITY);
    store4(
        e,
        me + LINEAR_VELOCITY,
        engine_core::sse::addps(engine_core::sse::mulps([mass_inv; 4], j), linear),
    );

    let centre = load4(e, me + CENTER_OF_MASS);
    let r = engine_core::sse::subps(load4(e, point.addr()), centre);
    let j = load4(e, impulse.addr());
    let first = engine_core::sse::mulps(shuffle_c9(j), shuffle_d2(r));
    let second = engine_core::sse::mulps(shuffle_d2(j), shuffle_c9(r));
    let inertia = load4(e, me + INERTIA_AND_MASS_INV);
    let torque = engine_core::sse::mulps(engine_core::sse::subps(second, first), inertia);
    let angular = load4(e, me + ANGULAR_VELOCITY);
    store4(
        e,
        me + ANGULAR_VELOCITY,
        engine_core::sse::addps(torque, angular),
    );
}

// Typed from 00d1ef80
pub fn character_motion_apply_force(e: &mut Engine, this: Ptr, delta_time: f32, force: Ptr) {
    let me = this.addr();
    let f = load4(e, force.addr());
    let mass_inv = inverse_mass(e, this);
    let linear = load4(e, me + LINEAR_VELOCITY);
    let impulse =
        engine_core::sse::mulps([mass_inv; 4], engine_core::sse::mulps([delta_time; 4], f));
    store4(
        e,
        me + LINEAR_VELOCITY,
        engine_core::sse::addps(impulse, linear),
    );
}

// Typed from 00d1f050
pub fn character_motion_get_projected_point_velocity(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    out_velocity: Ptr,
    out_inverse_mass: Ptr,
) {
    let me = this.addr();
    let centre = load4(e, me + CENTER_OF_MASS);
    let r = engine_core::sse::subps(load4(e, point.addr()), centre);
    let n = load4(e, normal.addr());
    let linear = load4(e, me + LINEAR_VELOCITY);
    let along = engine_core::sse::mulps(linear, n);
    let first = engine_core::sse::mulps(shuffle_c9(n), shuffle_d2(r));
    let second = engine_core::sse::mulps(shuffle_d2(n), shuffle_c9(r));
    let angular = load4(e, me + ANGULAR_VELOCITY);
    let turning = engine_core::sse::mulps(engine_core::sse::subps(first, second), angular);
    let turning_sum =
        engine_core::sse::add(turning[2], engine_core::sse::add(turning[1], turning[0]));
    let along_sum = engine_core::sse::add(along[2], engine_core::sse::add(along[1], along[0]));
    e.mem.set_f32(
        out_velocity.addr(),
        x87_quiet(engine_core::sse::add(turning_sum, along_sum)),
    );
    let mass_inv = x87_quiet(inverse_mass(e, this));
    e.mem.set_f32(out_inverse_mass.addr(), mass_inv);
}

// Typed from 00d1ff80
pub fn triangle_unit_normal(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, out: Ptr) {
    let av = load4(e, a.addr());
    let bv = load4(e, b.addr());
    let cv = load4(e, c.addr());
    let ab = combine_lanes(bv, av, |p, q| p - q);
    let bc = combine_lanes(cv, bv, |p, q| p - q);
    let normal = normalised(e, cross_product(ab, bc));
    store4(e, out.addr(), normal);
}

// Typed from 00d201a0
pub fn triangle_edge_distances(e: &mut Engine, a: Ptr, s: Ptr, b: Ptr, n: Ptr, out: Ptr) {
    let points: [Lanes; 3] = std::array::from_fn(|axis| load4(e, s.addr() + 0x10 * axis as u32));
    let av = load4(e, a.addr());
    let bv = load4(e, b.addr());
    let nv = load4(e, n.addr());
    store4(e, out.addr(), edge_function(av, points, bv, nv));
}

// Typed from 00d230e0
pub fn line_segment_closest_point(e: &mut Engine, point: Ptr, a: Ptr, b: Ptr, out: Ptr) -> u32 {
    let a = load_point(e, a);
    let b = load_point(e, b);
    let p = load_point(e, point);
    let along = engine_core::sse::subps(b, a);
    let projection = dot_xyz_sse(engine_core::sse::subps(p, a), along);
    let length_squared = dot_xyz_sse(along, along);
    if projection <= 0.0 {
        store4(e, out.addr(), a);
        return 8;
    }
    if length_squared <= projection {
        store4(e, out.addr(), b);
        return 4;
    }

    let fraction = f32::from_bits(x87_store32(x87_div(
        x87_load32(projection.to_bits()),
        x87_load32(length_squared.to_bits()),
    )));
    store4(e, out.addr(), scaled_add(fraction, along, a));
    0
}

// Typed from 00d23480
pub fn project_point_onto_plane(e: &mut Engine, result: Ptr, plane: Ptr, point: Ptr) -> Ptr {
    let normal = load4(e, plane.addr());
    let on_plane = load4(e, plane.addr() + 0x10);
    let at = load4(e, point.addr());
    let distance = dot_xyz(sub4(at, on_plane), normal);
    let tolerance = e.mem.f32(PLANE_TOLERANCE);

    let behind = !(tolerance <= distance);
    e.mem.set_u8(result.addr(), u8::from(behind));
    result
}

// Typed from 00d551d0
pub fn plane_from_bounds(e: &mut Engine, this: Ptr, plane: u32, aabb: u32) -> Ptr {
    let shape = this.addr();
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, 0x1c);
    e.mem.set_u32(shape, PLANE_SHAPE_VTABLE);
    e.mem.set_u16(shape + 6, 1);
    let normal = load4(e, plane);
    store4(e, shape + PLANE, normal);
    let min = load4(e, aabb);
    let max = load4(e, aabb + 0x10);
    let half = load4(e, HALVES);

    let sum = engine_core::sse::addps(max, min);
    store4(e, shape + CENTRE, engine_core::sse::mulps(sum, half));
    let min = load4(e, aabb);
    let max = load4(e, aabb + 0x10);
    let half = load4(e, HALVES);

    let difference = engine_core::sse::subps(max, min);
    store4(
        e,
        shape + HALF_EXTENTS,
        engine_core::sse::mulps(difference, half),
    );
    this
}

// Typed from 00d55240
pub fn plane_from_half_extents(
    e: &mut Engine,
    this: Ptr,
    normal: u32,
    centre: u32,
    half_extents: u32,
) -> Ptr {
    let shape = this.addr();
    e.mem.set_u16(shape + 6, 1);
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, 0x1c);
    e.mem.set_u32(shape, PLANE_SHAPE_VTABLE);
    let vector = load4(e, normal);
    store4(e, shape + PLANE, vector);
    let vector = load4(e, normal);
    let centre_vector = load4(e, centre);

    let p = engine_core::sse::mulps(vector, centre_vector);
    let sum = engine_core::sse::add(p[2], engine_core::sse::add(p[1], p[0]));
    e.mem.set_f32(shape + 0x1c, -x87_quiet(sum));
    let centre_vector = load4(e, centre);
    store4(e, shape + CENTRE, centre_vector);
    let half = load4(e, half_extents);
    store4(e, shape + HALF_EXTENTS, half);
    this
}

// Typed from 00d6c320
pub fn transform_contact_points(
    e: &mut Engine,
    owner: u32,
    pair: u32,
    first_destination: u32,
    second_destination: u32,
) {
    let v = load_wrapped(e, pair.wrapping_add(0x10));
    let transform = e.mem.u32(owner.wrapping_add(0x38));
    let result = transform_point(e, transform, v);
    store_wrapped(e, first_destination.wrapping_add(0x30), result);
    let v = load_wrapped(e, pair.wrapping_add(0x20));
    let transform = e.mem.u32(owner.wrapping_add(0x3c));
    let result = transform_point(e, transform, v);
    store_wrapped(e, second_destination.wrapping_add(0x30), result);
}

// Typed from 00d849a0
pub fn point_to_plane_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    normal: u32,
) -> u32 {
    let data = this.addr();
    let a = load4(e, pivot_a);
    store4(e, data + PIVOT_A, a);
    let b = load4(e, pivot_b);
    store4(e, data + PIVOT_B, b);
    reset_rotation(e, data);
    let index = u32::from(e.mem.u8(data + NORMAL_ROW));
    let n = load4(e, normal);
    store4(e, data + BASIS + 0x10 * index, n);
    complete_basis(e, data, index)
}

// Typed from 00da0bd0
pub fn scalar_triple_product(e: &mut Engine, first: u32, second: u32, third: u32) -> f32 {
    let p = load_wrapped(e, first);
    let q = load_wrapped(e, second);
    let q_yzx = shuffle_lanes(q, q, 0xc9);
    let p_zxy = shuffle_lanes(p, p, 0xd2);
    let p_yzx = shuffle_lanes(p, p, 0xc9);
    let first = multiply_with_payload(q_yzx, p_zxy);
    let q_zxy = shuffle_lanes(q, q, 0xd2);
    let second = multiply_with_payload(q_zxy, p_yzx);
    let t = load_wrapped(e, third);
    let cross = multiply_with_payload(subtract_with_payload(second, first), t);
    let sum = add_low_with_payload(shuffle_lanes(cross, cross, 0x55), cross);
    let total = add_low_with_payload(shuffle_lanes(cross, cross, 0xaa), sum);
    f32::from_bits(x87_quiet_bits(total[0].to_bits()))
}

// Typed from 00da82e0
pub fn signed_squared_projection(e: &mut Engine, first: u32, second: u32, weights: u32) -> f32 {
    let p = load_wrapped(e, first);
    let q = load_wrapped(e, second);
    let w = load_wrapped(e, weights);
    let weighted = multiply_with_payload(subtract_with_payload(p, q), w);
    let sum = add_low_with_payload(shuffle_lanes(weighted, weighted, 0x55), weighted);
    let total = add_low_with_payload(shuffle_lanes(weighted, weighted, 0xaa), sum);
    let stored = total[0].to_bits();
    let value = x87_load32(stored);
    let magnitude = f64::from_bits(value.to_bits() & 0x7fff_ffff_ffff_ffff);
    let magnitude_bits = x87_store32(magnitude);
    let product = x87_mul(value, x87_m32(magnitude_bits));
    f32::from_bits(x87_quiet_bits(x87_store32(product)))
}

// Typed from 00da8350
pub fn copy_normal_and_project(
    e: &mut Engine,
    projected: u32,
    first: u32,
    q: u32,
    normal: u32,
    copy: u32,
) {
    let p = load_wrapped(e, first);
    let q = load_wrapped(e, q);
    let difference = subtract_with_payload(p, q);
    let n = load_wrapped(e, normal);
    store_wrapped(e, copy, n);
    let product = multiply_with_payload(n, difference);
    let sum = add_low_with_payload(shuffle_lanes(product, product, 0x55), product);
    let total = add_low_with_payload(shuffle_lanes(product, product, 0xaa), sum);
    store_wrapped(e, projected, total);
}

// Typed from 00db0dc0
pub fn write_box_feature_pair(
    e: &mut Engine,
    vector_b: Ptr,
    out: Ptr,
    vector_a: Ptr,
    axis_a: u32,
    axis_b: u32,
) {
    let mut a = load4(e, vector_a.addr());
    let mut b = load4(e, vector_b.addr());
    a[axis_a as usize] = 1.0;
    let negative_a = movmskps(cmpltps(a, [0.0; 4]));
    b[axis_b as usize] = 1.0;
    let negative_b = movmskps(cmpltps(b, [0.0; 4]));
    let first = (((negative_a as u8) | 0xf8) << 4) | axis_a as u8;
    let second = (((!negative_b) as u8 & 7) << 4).wrapping_add(axis_b as u8);
    e.mem.set_u8(out.addr(), first);
    e.mem.set_u8(out.addr() + 1, second);
}

// Typed from 00db0e50
pub fn box_feature_mask(e: &mut Engine, vector: Ptr, flags: u32) -> u32 {
    let negative = movmskps(cmpltps(load4(e, vector.addr()), [0.0; 4]));
    u32::from(feature_byte(negative, flags))
}

// Typed from 00ddd620
pub fn normalise_edge_cross_product(e: &mut Engine, a: u32, b: u32, c: u32, out: u32) {
    let vb = load4(e, b);
    let va = load4(e, a);
    let ab = sub4(vb, va);
    let vc = load4(e, c);
    let bc = sub4(vc, vb);
    let n = sub4(
        mul4(rotate_c9(ab), rotate_d2(bc)),
        mul4(rotate_d2(ab), rotate_c9(bc)),
    );
    let squared = sum_xyz(mul4(n, n));
    let factor = reciprocal_length_from_memory(e, squared);
    store4(e, out, mul4([factor; 4], n));
}

// Typed from 00de9410
pub fn intersect_segment_and_plane(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, out: Ptr) -> bool {
    let tolerance = x87_load32(e.mem.u32(TOLERANCE));
    let start = load_wrapped(e, a.addr());
    let end = load_wrapped(e, b.addr());
    let plane = load_wrapped(e, c.addr());
    let along = mul4(sub4(end, start), plane);
    let d = sum_xyz(along);
    let squared = d * d;

    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(tolerance < x87_m32(squared.to_bits())) {
        return false;
    }
    let weighted = mul4(plane, start);
    let dot = sum_xyz(weighted) + plane[3];
    let constant = load_wrapped(e, ZERO_VECTOR)[0];
    let parameter = (constant - dot) / d;
    e.mem
        .set_u32(out.addr(), x87_quiet_bits(parameter.to_bits()));
    true
}

// Typed from 00de94b0
pub fn squared_distance_to_line(
    e: &mut Engine,
    point: u32,
    start: u32,
    end: u32,
    fraction: u32,
) -> f32 {
    let a = load4(e, point);
    let b = load4(e, start);
    let c = load4(e, end);
    let w = sub4(b, a);
    let d = sub4(c, b);
    let numerator = e.mem.f32(ZERO_VECTOR) - sum_xyz(mul4(d, w));
    let t = x87_quiet(numerator / sum_xyz(mul4(d, d)));
    e.mem.set_f32(fraction, t);
    if 0.0 > t {
        e.mem.set_f32(fraction, 0.0);
    } else if 1.0 < t {
        e.mem.set_f32(fraction, 1.0);
    }
    let t = e.mem.f32(fraction);
    let moved = add4(mul4([t; 4], d), w);
    x87_quiet(sum_xyz(mul4(moved, moved)))
}

// Typed from 00de9590
pub fn split_longest_axis(e: &mut Engine, bounds: Ptr) {
    let at = bounds.addr();
    let max = load4(e, at + 0x10);
    let min = load4(e, at);
    let halves = load4(e, HALVES);
    let half = mul4(sub4(max, min), halves);
    let sum = add4(min, max);
    let mask = load_bits(e, ABS_MASK);
    let abs = [0, 1, 2, 3].map(|i| f32::from_bits(mask[i] & half[i].to_bits()));
    let centre = mul4(sum, halves);
    let index = if abs[1] > abs[0] {
        if abs[2] > abs[1] {
            2
        } else {
            1
        }
    } else if abs[2] > abs[0] {
        2
    } else {
        0
    };
    let x = x87_quiet(half[index]);
    let offset = [x, x, x, e.mem.f32(ZERO_FLOAT)];
    store4(e, at, sub4(centre, offset));
    store4(e, at + 0x10, add4(centre, offset));
}

// Typed from 00de9b10
pub fn blend_points(e: &mut Engine, out: u32, a: u32, b: u32) {
    let s = splat_at(e, HALF_FLOAT);
    let ones = load4(e, ONES);
    let va = load4(e, a);
    let vb = load4(e, b);
    let result = add4(mul4(sub4(ones, s), va), mul4(vb, s));
    store4(e, out, result);
}

// Typed from 00de9b50
pub fn triangle_centroid(e: &mut Engine, out: u32, a: u32, b: u32, c: u32) {
    let sum = add4(add4(load4(e, a), load4(e, b)), load4(e, c));
    let k = splat_at(e, THIRD_SCALAR);
    store4(e, out, mul4(sum, k));
}

// Typed from 00de9b90
pub fn tetrahedron_centroid(e: &mut Engine, out: u32, a: u32, b: u32, c: u32, d: u32) {
    let first = add4(load4(e, c), load4(e, d));
    let second = add4(load4(e, a), load4(e, b));
    let k = splat_at(e, QUARTER_SCALAR);
    store4(e, out, mul4(add4(first, second), k));
}

// Typed from 00de9e10
pub fn project_origin_onto_segment(
    e: &mut Engine,
    a: u32,
    b: u32,
    c: u32,
    out: u32,
    fraction: u32,
) -> f32 {
    let va = load4(e, a);
    let vb = load4(e, b);
    let vc = load4(e, c);
    let w = sub4(vb, va);
    let d = sub4(vc, vb);
    let numerator = e.mem.f32(ZERO_VECTOR) - sum_xyz(mul4(d, w));
    let t = numerator / sum_xyz(mul4(d, d));
    let loaded = x87_quiet(t);
    let clamped = loaded.clamp(0.0, 1.0);
    let minus_one = [e.mem.f32(MINUS_ONE_FLOAT); 4];
    let moved = add4(mul4([clamped; 4], d), w);
    store4(e, out, mul4(minus_one, moved));
    if fraction != 0 {
        e.mem.set_f32(fraction, x87_quiet(clamped));
    }
    x87_quiet(sum_xyz(mul4(moved, moved)))
}

// Typed from 00dea6b0
pub fn point_in_triangle(e: &mut Engine, point: u32, a: u32, b: u32, c: u32, epsilon: f32) -> bool {
    let va = load4(e, a);
    let vb = load4(e, b);
    let vc = load4(e, c);
    let normal = triangle_normal(sub4(vb, va), sub4(vc, va));
    let vp = load4(e, point);
    let ap = sub4(va, vp);
    let bp = sub4(vb, vp);
    let cp = sub4(vc, vp);
    let epsilon = float_to_x87(epsilon);
    let first = float_to_x87(edge_term(bp, ap, normal));
    if epsilon > first {
        return false;
    }
    let second = float_to_x87(edge_term(cp, bp, normal));
    if second < epsilon {
        return false;
    }
    let third = float_to_x87(edge_term(ap, cp, normal));
    let below = third < epsilon;
    !below
}

// Typed from 00dee640
pub fn nearest_feature_add_leaf(e: &mut Engine, this: Ptr, bounds: u32) -> f32 {
    let at = this.addr();
    let min = load4(e, bounds);
    let max = load4(e, bounds + 0x10);
    let halves = load4(e, HALVES);
    let centre = mul4(add4(max, min), halves);
    let delta = sub4(load4(e, at + 0x10), centre);
    let distance = x87_quiet(sum_xyz(mul4(delta, delta)));
    let best = x87_quiet(e.mem.f32(at + 0x20));
    if best > distance {
        e.mem.set_f32(at + 0x20, distance);
        e.mem.set_u32(at + 0x30, bounds);
    }
    1.0
}

// Typed from 00df3120
pub fn write_tree_vector(e: &mut Engine, array: u32, index: u32, vector: u32) {
    let slot = array.wrapping_add(index << 4);
    copy_vector(e, vector, slot);
}

// Typed from 00df32d0
pub fn copy_tree_vector_and_index(
    e: &mut Engine,
    entries: u32,
    source: u32,
    destination: u32,
    slot: u32,
    index: u32,
) {
    let offset = index << 4;
    copy_vector(
        e,
        source.wrapping_add(offset),
        destination.wrapping_add(offset),
    );
    let entry = entries.wrapping_add(slot.wrapping_mul(8));
    e.mem.set_u32(entry, index & 0x7fff_ffff);
    e.mem.set_u32(entry + 4, 1);
}

// Typed from 00e21d40
pub fn mesh_line_support(e: &mut Engine, this: Ptr, direction: Ptr, out: Ptr) {
    let direction = load4(e, direction.addr());
    let start = load4(e, this.addr() + 0x10);
    let first = sum_xyz(mul4(direction, start));
    let end = load4(e, this.addr() + 0x20);
    let second = sum_xyz(mul4(end, direction));

    let condition = fcom_ah(f64::from(second), f64::from(first));
    if !parity_even(condition & 0x05) {
        store4(e, out.addr(), start);
    } else {
        store4(e, out.addr(), end);
    }
}

// Typed from 00e21dd0
pub fn mesh_line_bounds(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let start = load4(e, this.addr() + 0x10);
    let end = load4(e, this.addr() + 0x20);
    store4(e, out.addr(), min4(start, end));
    store4(e, out.addr() + 0x10, max4(start, end));
    out
}

// Typed from 00e21e60
pub fn mesh_welding_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let low = load4(e, node.addr());
    let scale = e.mem.f32(HALF_FLOAT);
    let high = load4(e, node.addr() + 0x10);
    let centre = mul4(add4(high, low), [scale; 4]);
    let point = load4(e, this.addr() + 0x10);
    let offset = sub4(centre, point);
    let squared = sum_xyz(mul4(offset, offset));
    let best = x87_quiet(e.mem.f32(this.addr() + 0x20));
    let condition = fcom_ah(f64::from(best), f64::from(squared));
    if condition & 0x01 == 0 {
        let leaf = e.mem.u32(node.addr() + 0x20);
        e.mem.set_u32(this.addr() + 0x24, leaf);
    }
    1.0
}

// Typed from 00e29920
pub fn bundle_rays_are_close(
    e: &mut Engine,
    start_a: Ptr,
    end_a: Ptr,
    direction_a: Ptr,
    start_b: Ptr,
    end_b: Ptr,
    direction_b: Ptr,
    cos_limit: f32,
    max_distance: f32,
) -> bool {
    let product = mul4(
        load_wrapped(e, direction_a.addr()),
        load_wrapped(e, direction_b.addr()),
    );
    let dot = sum_xyz(product);
    if cos_limit > dot {
        return false;
    }
    let start_gap = sub4(
        load_wrapped(e, start_b.addr()),
        load_wrapped(e, start_a.addr()),
    );
    let start_distance = sum_xyz(mul4(start_gap, start_gap));
    if max_distance < start_distance {
        return false;
    }
    let end_gap = sub4(load_wrapped(e, end_b.addr()), load_wrapped(e, end_a.addr()));
    let end_distance = sum_xyz(mul4(end_gap, end_gap));

    if max_distance < end_distance {
        return false;
    }
    true
}

// Typed from 00e33610
pub fn sample_linear_spline(
    e: &mut Engine,
    time: f32,
    _unused_1: u32,
    knots: u32,
    points: u32,
    out: u32,
) {
    let time = f64::from(x87_quiet(time));
    let first = f64::from(e.mem.f32(knots));
    let second = f64::from(e.mem.f32(knots + 4));
    let d1 = (time - first) as f32;
    let d2 = (second - time) as f32;
    let t = [d1 / (d2 + d1); 4];
    let first_point = load4(e, points);
    let second_point = load4(e, points + 0x10);
    store4(
        e,
        out,
        add4(mul4(sub4([1.0; 4], t), first_point), mul4(second_point, t)),
    );
}

// Typed from 00e33670
pub fn sample_quadratic_spline(
    e: &mut Engine,
    time: f32,
    _unused_1: u32,
    knots: u32,
    points: u32,
    out: u32,
) {
    let time = f64::from(x87_quiet(time));
    let knot = |e: &Engine, index: u32| f64::from(e.mem.f32(knots + 4 * index));
    let l1 = (time - knot(e, 1)) as f32;
    let r2 = (knot(e, 2) - time) as f32;
    let d = 1.0f32 / (r2 + l1);
    let l0 = (time - knot(e, 0)) as f32;
    let r3 = (knot(e, 3) - time) as f32;
    let a = (0.0f32 + r2 * d) / (r2 + l0);
    let b0 = 0.0f32 + r2 * a;
    let c = (l1 * d) / (r3 + l1);
    let b2 = l1 * c;
    let b1 = l0 * a + r3 * c;
    let p0 = load4(e, points);
    let p1 = load4(e, points + 0x10);
    let p2 = load4(e, points + 0x20);
    let sum = add4(mul4([b1; 4], p1), mul4([b0; 4], p0));
    store4(e, out, add4(sum, mul4([b2; 4], p2)));
}

// Typed from 00e376e0
pub fn accumulate_vehicle_impulse(e: &mut Engine, this: Ptr, factor: f32, output: u32) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x1c);
    let mass = e.mem.f32(data + 0x6c);
    if mass == 0.0 {
        return;
    }
    let scalar = ((f64::from(e.mem.f32(t + 0xbc)) * f64::from(mass)) * f64::from(factor)) as f32;
    let first = load4(e, data + 0x30);
    let second = load4(e, data + 0x180);
    let old = load4(e, output + 0x20);
    store4(
        e,
        output + 0x20,
        add4(mul4(mul4(broadcast(scalar), first), second), old),
    );
}

// Typed from 00e4dc70
pub fn check_triangle_boundaries(
    e: &mut Engine,
    out: u32,
    point: u32,
    triangle: u32,
    _unused: u32,
) -> u32 {
    let a = load4(e, triangle);
    let b = load4(e, triangle + 0x10);
    let c = load4(e, triangle + 0x20);
    let p = load4(e, point);
    let (sums, _) = triangle_numerators(p, a, b, c);
    store4(e, out, sums);
    below_zero_mask(sums)
}

// Typed from 00e62c10
pub fn append_basis_rows(e: &mut Engine, this: Ptr, rows: Ptr) {
    let t = this.addr();
    let index = e.mem.u32(t + 0x6c);
    let offset = index << 4;
    let first = load4(e, rows.addr());
    let array = e.mem.u32(t + 0x68);
    store4(e, array.wrapping_add(offset), first);
    let second = load4(e, rows.addr() + 0x10);
    let array = e.mem.u32(t + 0x60);
    store4(e, array.wrapping_add(offset), second);
    let array = e.mem.u32(t + 0x64);
    let third = load4(e, rows.addr() + 0x20);
    store4(e, array.wrapping_add(offset), third);
    e.mem.set_u32(t + 0x6c, index.wrapping_add(1));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c7_f690, set_transformed_inverse_pos(Ptr, Ptr, Ptr)),
        entry!(0x00c7_f7a0, rotate_scaled_vector(Ptr, Ptr, Ptr)),
        entry!(0x00cb_2700, perpendicular_unit_vector(Ptr, Ptr)),
        entry!(0x00cd_51c0, matrix3_get_determinant(Ptr, Ptr) -> Ptr),
        entry!(0x00ce_2a50, normalise_quaternion_pair(Ptr, Ptr) -> Ptr),
        entry!(0x00ce_5120, qs_transform_is_approximately_equal(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00cf_20d0, swept_transform_util_warp_to_position(Ptr, Ptr)),
        entry!(
            0x00d1_e090,
            keyframed_rigid_motion_get_projected_point_velocity(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00d1_e4a0, sphere_motion_apply_angular_impulse(Ptr, Ptr)),
        entry!(0x00d1_e4d0, sphere_motion_apply_force(Ptr, f32, Ptr)),
        entry!(0x00d1_e920, box_motion_apply_force(Ptr, f32, Ptr)),
        entry!(0x00d1_e9f0, box_motion_apply_point_impulse(Ptr, Ptr, Ptr)),
        entry!(0x00d1_eaf0, box_motion_apply_angular_impulse(Ptr, Ptr)),
        entry!(
            0x00d1_eec0,
            character_motion_apply_point_impulse(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d1_ef80, character_motion_apply_force(Ptr, f32, Ptr)),
        entry!(
            0x00d1_f050,
            character_motion_get_projected_point_velocity(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00d1_ff80, triangle_unit_normal(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00d2_01a0,
            triangle_edge_distances(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00d2_30e0, line_segment_closest_point(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d2_3480, project_point_onto_plane(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d5_51d0, plane_from_bounds(Ptr, u32, u32) -> Ptr),
        entry!(0x00d5_5240, plane_from_half_extents(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00d6_c320, transform_contact_points(u32, u32, u32, u32)),
        entry!(0x00d8_49a0, point_to_plane_set_in_body_space(Ptr, u32, u32, u32) -> u32),
        entry!(0x00da_0bd0, scalar_triple_product(u32, u32, u32) -> f32),
        entry!(0x00da_82e0, signed_squared_projection(u32, u32, u32) -> f32),
        entry!(
            0x00da_8350,
            copy_normal_and_project(u32, u32, u32, u32, u32)
        ),
        entry!(0x00db_0dc0, write_box_feature_pair(Ptr, Ptr, Ptr, u32, u32)),
        entry!(0x00db_0e50, box_feature_mask(Ptr, u32) -> u32),
        entry!(
            0x00dd_d620,
            normalise_edge_cross_product(u32, u32, u32, u32)
        ),
        entry!(0x00de_9410, intersect_segment_and_plane(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00de_94b0, squared_distance_to_line(u32, u32, u32, u32) -> f32),
        entry!(0x00de_9590, split_longest_axis(Ptr)),
        entry!(0x00de_9b10, blend_points(u32, u32, u32)),
        entry!(0x00de_9b50, triangle_centroid(u32, u32, u32, u32)),
        entry!(0x00de_9b90, tetrahedron_centroid(u32, u32, u32, u32, u32)),
        entry!(0x00de_9e10, project_origin_onto_segment(u32, u32, u32, u32, u32) -> f32),
        entry!(0x00de_a6b0, point_in_triangle(u32, u32, u32, u32, f32) -> bool),
        entry!(0x00de_e640, nearest_feature_add_leaf(Ptr, u32) -> f32),
        entry!(0x00df_3120, write_tree_vector(u32, u32, u32)),
        entry!(
            0x00df_32d0,
            copy_tree_vector_and_index(u32, u32, u32, u32, u32)
        ),
        entry!(0x00e2_1d40, mesh_line_support(Ptr, Ptr, Ptr)),
        entry!(0x00e2_1dd0, mesh_line_bounds(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_1e60, mesh_welding_add_leaf(Ptr, Ptr) -> f32),
        entry!(0x00e2_9920, bundle_rays_are_close(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32) -> bool),
        entry!(0x00e3_3610, sample_linear_spline(f32, u32, u32, u32, u32)),
        entry!(
            0x00e3_3670,
            sample_quadratic_spline(f32, u32, u32, u32, u32)
        ),
        entry!(0x00e3_76e0, accumulate_vehicle_impulse(Ptr, f32, u32)),
        entry!(0x00e4_dc70, check_triangle_boundaries(u32, u32, u32, u32) -> u32),
        entry!(0x00e6_2c10, append_basis_rows(Ptr, Ptr)),
    ]
}
