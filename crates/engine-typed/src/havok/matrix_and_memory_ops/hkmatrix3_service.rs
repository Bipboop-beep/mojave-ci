use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ONE_F32: u32 = 0x0101_2068;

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

fn scalar_lanes(value: f32) -> Lanes {
    [value, 0.0, 0.0, 0.0]
}

fn shufps(dst: Lanes, src: Lanes, imm: u8) -> Lanes {
    let pick = |v: Lanes, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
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

// Typed from 00cd4f10
pub fn hk_matrix3_invert(e: &mut Engine, this: Ptr, epsilon: f32) -> u32 {
    let base = this.addr();
    let [c0, c1, c2] = load_columns(e, base);
    let eps = x87_load32(epsilon.to_bits());
    let c1_d2 = shufps(c1, c1, 0xd2);
    let c1_c9 = shufps(c1, c1, 0xc9);
    let c2_c9 = shufps(c2, c2, 0xc9);
    let c2_d2 = shufps(c2, c2, 0xd2);
    let c0_d2 = shufps(c0, c0, 0xd2);
    let c0_c9 = shufps(c0, c0, 0xc9);
    let cofactor0 = subps(mulps(c2_d2, c1_c9), mulps(c2_c9, c1_d2));
    let determinant = sum_of_products(mulps(c0, cofactor0));
    let absolute = x87_load32(x87_quiet_bits(determinant.to_bits()) & 0x7fff_ffff);
    let limit = rounded(eps * rounded(eps * eps));
    if absolute.partial_cmp(&limit) != Some(std::cmp::Ordering::Greater) {
        return 1;
    }
    let inverse = splat(scalar_lanes(e.mem.f32(ONE_F32) / determinant), 0);
    let m1 = mulps(c2_d2, c0_c9);
    let m3 = mulps(c2_c9, c0_d2);
    let m4 = mulps(c0_d2, c1_c9);
    let m5 = mulps(c0_c9, c1_d2);
    let cofactor1 = subps(m3, m1);
    let cofactor2 = subps(m5, m4);
    store_lanes(e, base, mulps(inverse, cofactor0));
    store_lanes(e, base + 0x10, mulps(cofactor1, inverse));
    store_lanes(e, base + 0x20, mulps(cofactor2, inverse));
    typed_call!(
        FAMILY,
        0x00cd_4b60,
        crate::havok::constraint_context::hk_matrix3_transpose(e, this); inline
    );
    0
}

fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
