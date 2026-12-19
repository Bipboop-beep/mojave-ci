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

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::mulps;

fn scalar_lanes(value: f32) -> Lanes {
    [value, 0.0, 0.0, 0.0]
}

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::shufps;

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

use crate::havok::convex_geometry::hkpconvexshape_sdk::store_lanes;

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::subps;

use crate::havok::vector_geometry::sum_of_products;

type Lanes = [f32; 4];

use crate::havok::collision_utilities::hkpconstraintatom_contact::load_lanes;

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

use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
