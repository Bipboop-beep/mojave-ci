use engine_core::prelude::*;
type Lanes = [u32; 4];

const ONES: u32 = 0x010c_7170;

fn addps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x + y)
}

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::andnps;

fn andps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] & b[i])
}

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::cmpleps;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::cmpltps;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::ld;

fn movmskps(v: Lanes) -> u32 {
    (0..4).fold(0, |mask, i| mask | ((v[i] >> 31) << i))
}

fn mulps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x * y)
}

fn orps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] | b[i])
}

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::shufps;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::lanewise;

// Typed from 00dd3120
pub fn ascending_count_needs_half_of_the_active_rays(
    e: &mut Engine,
    starts: u32,
    mask: u32,
    ends: u32,
) -> u32 {
    let m = ld(e, mask);
    let ends_vec = ld(e, ends);
    let one = ld(e, ONES);
    let starts_vec = ld(e, starts);
    let below = andps(cmpltps(starts_vec, ends_vec), m);
    let zero = [0u32; 4];
    let weight = |v: Lanes| mulps(orps(andnps(v, zero), andps(v, one)), one);
    // Sum the four lanes with the two shuffle-and-add_lanes steps of the code.
    let sum_all = {
        let w = weight(m);
        let pairs = addps(shufps(w, 0x4e), w);
        addps(shufps(pairs, 0xb1), pairs)
    };
    let sum_below = {
        let w = weight(below);
        let pairs = addps(shufps(w, 0x4e), w);
        addps(shufps(pairs, 0xb1), pairs)
    };
    let all = shufps(sum_all, 0);
    let twice_below = {
        let v = shufps(sum_below, 0);
        addps(v, v)
    };
    movmskps(cmpleps(all, twice_below))
}
