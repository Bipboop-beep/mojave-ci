use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn beside(axis: Vec4) -> Vec4 {
    let [x, y, z] = [0, 1, 2].map(|lane| x87_quiet(axis[lane]).abs());
    let (index_a, index_b, smaller) = if x > y { (0, 1, y) } else { (1, 0, x) };
    let index_c = if smaller > z { index_b } else { 2 };
    let mut v = [0.0f32; 4];
    v[index_a] = x87_quiet(axis[index_c]);
    v[index_c] = -x87_quiet(axis[index_a]);
    v
}

fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let squares = zip_with(v, v, |a, b| a * b);
    scaled(v, inverse_length(e, sum3(squares)))
}

fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}

fn rotate_rows(e: &mut Engine, this: u32, transforms: [Ptr; 2], pivot: Ptr, rows: [u32; 3]) {
    for (offset, transform) in [(0x20, transforms[0]), (0x60, transforms[1])] {
        for (n, row) in rows.into_iter().enumerate() {
            let target =
                this + offset + 0x10 * u32::try_from(n).expect("index fits in a game word");
            typed_call!(
                FAMILY,
                0x004b_4ab0,
                crate::havok::maths::rows_times_vector(
                    e,
                    Ptr::new(target),
                    transform,
                    Ptr::new(row)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(this + offset + 0x30),
                transform,
                pivot
            )
        );
    }
}

type Vec4 = [f32; 4];

fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

const HALF_F32: u32 = 0x0101_6248;

const THREE_F32: u32 = 0x0101_7718;

const ZERO_F32: u32 = 0x0101_1d78;

fn normalised_sse(e: &Engine, v: Vec4) -> Vec4 {
    use engine_core::sse::{add, mulps};
    let squares = mulps(v, v);
    let factor = inverse_length(e, add(squares[2], add(squares[1], squares[0])));
    mulps([factor; 4], v)
}

fn cross_yzx_sse(a: Vec4, b: Vec4, a_first: bool) -> Vec4 {
    use engine_core::sse::{mulps, subps};
    let (a_yzx, a_zxy) = (shufps(a, a, 0xc9), shufps(a, a, 0xd2));
    let (b_yzx, b_zxy) = (shufps(b, b, 0xc9), shufps(b, b, 0xd2));
    if a_first {
        subps(mulps(a_yzx, b_zxy), mulps(a_zxy, b_yzx))
    } else {
        subps(mulps(b_zxy, a_yzx), mulps(b_yzx, a_zxy))
    }
}

// Typed from 00cb8b60
pub fn hkp_limited_hinge_constraint_data_set_in_world_space(
    e: &mut Engine,
    this: Ptr,
    transform_a: Ptr,
    transform_b: Ptr,
    pivot: Ptr,
    axis: Ptr,
) {
    let first = normalised(e, load_vec(e, axis.addr()));
    let second = normalised(e, beside(first));
    let third = cross(first, second);
    e.with_stack(0x30, |e, frame| {
        let rows = [0, 0x10, 0x20].map(|row| frame.addr() + row);
        for (at, row) in rows.into_iter().zip([first, second, third]) {
            store_vec(e, at, row);
        }
        rotate_rows(e, this.addr(), [transform_a, transform_b], pivot, rows);
    });
}

// Typed from 00cb8da0
#[allow(clippy::too_many_arguments)] // Preserve the original call signature.
pub fn hkp_limited_hinge_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    axis_a: Ptr,
    axis_b: Ptr,
    perpendicular_a: Ptr,
    perpendicular_b: Ptr,
) {
    let me = this.addr();
    for (row, axis, perpendicular, pivot_at, pivot) in [
        (0x20, axis_a, perpendicular_a, 0x50, pivot_a),
        (0x60, axis_b, perpendicular_b, 0x90, pivot_b),
    ] {
        // The SSE NaN rules: `MULPS` with the first vector's shuffles as the destinations.
        let first = normalised_sse(e, load_vec(e, axis.addr()));
        store_vec(e, me + row, first);
        let second = normalised_sse(e, load_vec(e, perpendicular.addr()));
        store_vec(e, me + row + 0x10, second);
        store_vec(e, me + row + 0x20, cross_yzx_sse(first, second, true));
        let point = load_vec(e, pivot.addr());
        store_vec(e, me + pivot_at, point);
    }
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
