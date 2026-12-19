use engine_core::prelude::*;
const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;

const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;

fn load_columns(e: &Engine, addr: u32) -> [Lanes; 3] {
    [
        load_lanes(e, addr),
        load_lanes(e, addr + 0x10),
        load_lanes(e, addr + 0x20),
    ]
}

fn mulps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::mulps(dst, src)
}

fn shufps(dst: Lanes, src: Lanes, imm: u8) -> Lanes {
    let pick = |v: Lanes, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}

fn subps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::subps(dst, src)
}

fn sum_of_products(p: Lanes) -> f32 {
    engine_core::sse::add(p[2], engine_core::sse::add(p[1], p[0]))
}

type Lanes = [f32; 4];

fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

const ONE_F64: u32 = 0x0101_2070;

// Typed from 00cd5050
pub fn hk_matrix3_invert_symmetric(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let [c0, c1, c2] = load_columns(e, base);
    let c1_d2 = shufps(c1, c1, 0xd2);
    let c1_c9 = shufps(c1, c1, 0xc9);
    let c2_c9 = shufps(c2, c2, 0xc9);
    let c2_d2 = shufps(c2, c2, 0xd2);
    let c0_d2 = shufps(c0, c0, 0xd2);
    let c0_c9 = shufps(c0, c0, 0xc9);
    let cofactor0 = subps(mulps(c1_c9, c2_d2), mulps(c1_d2, c2_c9));
    let cofactor1 = subps(mulps(c2_c9, c0_d2), mulps(c2_d2, c0_c9));
    let cofactor2 = subps(mulps(c1_d2, c0_c9), mulps(c1_c9, c0_d2));
    let sum = sum_of_products(mulps(c0, cofactor0));
    let mut stored = x87_quiet_bits(sum.to_bits());
    if x87_load32(stored) < e.mem.f64(DETERMINANT_FLOOR_F64) {
        stored = x87_quiet_bits(e.mem.u32(DETERMINANT_FLOOR_F32));
    }
    let reciprocal = store_float(rounded(1.0 / x87_load32(stored)));
    let factor = [f32::from_bits(reciprocal); 4];
    store_lanes(e, base, mulps(factor, cofactor0));
    store_lanes(e, base + 0x10, mulps(factor, cofactor1));
    store_lanes(e, base + 0x20, mulps(factor, cofactor2));
}

// Typed from 00cd5270
pub fn jacobi_rotation_of_a_nonzero_element(
    e: &mut Engine,
    col: u32,
    row: u32,
    matrix: Ptr,
    out: Ptr,
) {
    let element = matrix
        .addr()
        .wrapping_add(col.wrapping_mul(16).wrapping_add(row.wrapping_mul(4)));
    e.mem.set_u32(out.addr() + 8, row);
    e.mem.set_u32(out.addr() + 0xc, col);
    let a_bits = e.mem.u32(element);
    // FCOM float [element] against 0.0: equal only when ordered and equal.
    if x87_m32(a_bits) == 0.0 {
        e.mem.set_u32(out.addr(), 1.0f32.to_bits());
        e.mem.set_u32(out.addr() + 4, 0);
        return;
    }
    let diagonal = x87_load32(
        e.mem
            .u32(matrix.addr().wrapping_add(col.wrapping_mul(0x14))),
    );
    let other_diagonal = x87_m32(
        e.mem
            .u32(matrix.addr().wrapping_add(row.wrapping_mul(0x14))),
    );
    let difference = rounded(diagonal - other_diagonal);
    let twice = rounded(x87_load32(a_bits) + x87_load32(a_bits));
    let theta_bits = store_float(rounded(difference / twice));
    let theta = x87_load32(theta_bits);
    let square = rounded(rounded(theta * theta) + e.mem.f64(ONE_F64));
    let root_input = x87_load32(store_float(square));
    let root_bits = x87_quiet_bits(store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,root_input); registers root_input).f64()));
    let root = x87_m32(root_bits);
    // FCOM sets bit 0 of the status word for "below" and for unordered.
    let x = if theta.is_nan() || theta < 0.0 {
        rounded(theta - root)
    } else {
        rounded(theta + root)
    };
    let t_bits = store_float(rounded(1.0 / x));
    let t = x87_load32(t_bits);
    let sum = rounded(1.0 + rounded(t * t));
    let sum_root_input = x87_load32(store_float(sum));
    let sum_root_bits = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,sum_root_input); registers sum_root_input).f64());
    let c_bits = store_float(rounded(1.0 / x87_load32(sum_root_bits)));
    let c = x87_load32(c_bits);
    e.mem.set_u32(out.addr(), x87_quiet_bits(c_bits));
    let s_bits = store_float(rounded(c * x87_m32(t_bits)));
    e.mem.set_u32(out.addr() + 4, s_bits);
}

// Typed from 00cd54d0
pub fn rotation_matrix_from_a_record(e: &mut Engine, record: Ptr, out: Ptr) {
    let (base, record) = (out.addr(), record.addr());
    for column in 0..3u32 {
        store_lanes(e, base + 0x10 * column, [0.0; 4]);
    }
    for offset in [0, 0x14, 0x28] {
        e.mem.set_u32(base + offset, 1.0f32.to_bits());
    }
    let p = e.mem.u32(record + 8);
    let c_bits = x87_quiet_bits(e.mem.u32(record));
    let diagonal = p.wrapping_mul(5).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(diagonal), c_bits);
    let p = e.mem.u32(record + 8);
    let q = e.mem.u32(record + 0xc);
    let s_bits = x87_quiet_bits(e.mem.u32(record + 4));
    let above = p.wrapping_add(q.wrapping_mul(4)).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(above), s_bits);
    let q = e.mem.u32(record + 0xc);
    let negated = x87_quiet_bits(e.mem.u32(record + 4)) ^ 0x8000_0000;
    let p = e.mem.u32(record + 8);
    let below = q.wrapping_add(p.wrapping_mul(4)).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(below), negated);
    let q = e.mem.u32(record + 0xc);
    let c_bits = x87_quiet_bits(e.mem.u32(record));
    let diagonal = q.wrapping_mul(5).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(diagonal), c_bits);
}

// Typed from 00cd55b0
pub fn hk_matrix3_set_mul_ov2(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let columns = [
        load_lanes(e, a.addr()),
        load_lanes(e, a.addr() + 0x10),
        load_lanes(e, a.addr() + 0x20),
    ];
    for column in (0..3u32).rev() {
        let v = load_lanes(e, b.addr() + 0x10 * column);
        let result: Lanes = std::array::from_fn(|lane| {
            (v[0] * columns[0][lane] + v[1] * columns[1][lane]) + v[2] * columns[2][lane]
        });
        store_lanes(e, this.addr() + 0x10 * column, result);
    }
}

fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
