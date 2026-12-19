use engine_core::prelude::*;
const SIGN_BITS: u32 = 0x010c_44d0;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::ld;

fn mulps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x * y)
}

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::refined_reciprocal;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::st;

fn subps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x - y)
}

fn xorps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] ^ b[i])
}

type Lanes = [u32; 4];

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::lanewise;

// Typed from 00dd2fd0
pub fn reciprocal_pair_gives_the_fractions(e: &mut Engine, a: u32, out: u32, b: u32, result: u32) {
    let b_vec = ld(e, b);
    let a_vec = ld(e, a);
    let r = refined_reciprocal(subps(b_vec, a_vec));
    st(e, result, mulps(b_vec, r));
    let a_again = ld(e, a);
    let product = mulps(a_again, r);
    st(e, out, product);
    let sign = ld(e, SIGN_BITS);
    st(e, out, xorps(product, sign));
}
