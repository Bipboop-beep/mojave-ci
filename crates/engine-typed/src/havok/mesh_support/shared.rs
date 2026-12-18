use crate::havok::FAMILY;
use engine_core::x87::rsqrt_estimate;
pub(super) const ADD_REFERENCE: u32 = 0x00c9_0510;
pub(super) const CAPACITY_MASK: u32 = 0x3fff_ffff;
pub(super) const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
pub(super) const HALF: u32 = 0x0101_6248;
pub(super) const LANE_THREE: u32 = 0x0101_1d78;
pub(super) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
pub(super) const THREE: u32 = 0x0101_7718;
pub(super) const ZERO: u32 = 0x0101_1d78;
use engine_core::prelude::*;
type Vec4 = [f32; 4];

pub(super) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
pub(super) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
pub(super) fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
pub(super) fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
pub(super) fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
pub(super) fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
pub(super) fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
pub(super) fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
pub(super) fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let alloc = allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
pub(super) fn high_mask(shift: u32) -> u32 {
    1u32.wrapping_shl(0x20u32.wrapping_sub(shift))
        .wrapping_sub(1)
}
pub(super) fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
pub(super) fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
pub(super) fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
    std::array::from_fn(|row| {
        load_vec(
            e,
            source.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
        )
    })
}
pub(super) fn store_rows(e: &mut Engine, target: u32, rows: &[Vec4; 4]) {
    for (row, vector) in rows.iter().enumerate() {
        store_vec(
            e,
            target.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
            *vector,
        );
    }
}
pub(super) fn cross(first: Vec4, second: Vec4) -> Vec4 {
    let plus = zip_with(yzx(first), zxy(second), |a, b| a * b);
    let minus = zip_with(zxy(first), yzx(second), |a, b| a * b);
    zip_with(plus, minus, |a, b| a - b)
}
pub(super) fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
pub(super) fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
pub(super) fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
pub(super) fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
pub(super) fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
pub(super) fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
pub(super) fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
pub(super) fn add_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
}
pub(super) fn assign_object(e: &mut Engine, target: u32, source: u32) {
    if target == source {
        return;
    }
    let object = e.mem.u32(source);
    add_reference(e, object);
    let old = e.mem.u32(target);
    remove_reference(e, old);
    e.mem.set_u32(target, object);
}
pub(super) fn heap_entry(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(12))
        .wrapping_sub(12)
}
pub(super) fn remove_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
}
pub(super) fn scaled_offset(e: &Engine, parts: [f32; 3], scale: f32, base: u32) -> Vec4 {
    let lane_three = f32::from_bits(e.mem.u32(LANE_THREE));
    let packed = [parts[0], parts[1], parts[2], lane_three];
    let scaled = mulps(packed, [scale; 4]);
    addps(scaled, load_vec(e, base))
}
pub(super) fn quantised_parts(e: &Engine, address: u32) -> [f32; 3] {
    [
        f32::from(e.mem.u16(address)),
        f32::from(e.mem.u16(address.wrapping_add(2))),
        f32::from(e.mem.u16(address.wrapping_add(4))),
    ]
}
pub(super) fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
pub(super) fn first_triangle_that_is_not_degenerate(
    e: &mut Engine,
    this: u32,
    start: i32,
    flag_offset: u32,
) -> i32 {
    let mut index = start;
    while index < e.mem.u32(this + 0x18) as i32 {
        let records = e.mem.u32(this + 0x14);
        let record = records.wrapping_add((index as u32).wrapping_shl(4));
        let vertices = e.mem.u32(this + 8);
        let corner = |e: &Engine, field: u32| {
            e.mem
                .u32(record + field)
                .wrapping_shl(4)
                .wrapping_add(vertices)
        };
        let (first, second, third) = (corner(e, 0), corner(e, 4), corner(e, 8));
        let tolerance = x87_quiet_bits(e.mem.u32(DEGENERATE_TOLERANCE));
        let flag = e.with_stack(4, |e, temporary| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_b8d0, crate::havok::transform_and_triangle::hkptriangleutil_scene::hkp_triangle_util_is_degenerate(e,crate::word_as(Ptr::<()>::new(temporary.addr() + flag_offset)),crate::word_as(Ptr::<()>::new(first)),crate::word_as(Ptr::<()>::new(second)),crate::word_as(Ptr::<()>::new(third)),crate::word_as(f32::from_bits(tolerance))); registers Ptr::<()>::new(temporary.addr() + flag_offset),
                    Ptr::<()>::new(first),
                    Ptr::<()>::new(second),
                    Ptr::<()>::new(third),
                    f32::from_bits(tolerance))
            .ptr::<()>()
            .addr()
        });
        if e.mem.u8(flag) == 0 {
            return index;
        }
        index = index.wrapping_add(1);
    }
    -1
}
