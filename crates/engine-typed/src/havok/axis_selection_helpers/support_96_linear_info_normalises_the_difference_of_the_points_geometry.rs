use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_VECTOR: u32 = 0x0126_8370;

const SAME_POINT_DISTANCE: u32 = 0x0104_da4c;

use crate::havok::geometry_support::corner_weights::addss;

use crate::havok::geometry_support::shared::fcom_status;

use crate::havok::geometry_support::shared::mulps;

use crate::havok::geometry_support::corner_weights::shufps;

use crate::havok::vector_geometry::sse_quiet;

use crate::havok::geometry_support::corner_weights::subps;

// Typed from 00d6bf60
pub fn linear_info_normalises_the_difference_of_the_points(
    e: &mut Engine,
    eax: u32,
    ecx: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    let a = load_vec(e, eax.wrapping_add(0x30));
    let b = load_vec(e, ecx.wrapping_add(0x30));
    let difference = subps(a, b);
    let squares = mulps(difference, difference);
    let y_squared = shufps(squares, squares, 0x55);
    let z_squared = shufps(squares, squares, 0xaa);
    let partial = addss(y_squared, squares);
    let total = addss(z_squared, partial);
    // SQRTSS of lane 0: a NaN keeps its payload (quieted), anything else is the square root.
    let root = if total[0].is_nan() {
        sse_quiet(total[0])
    } else {
        total[0].sqrt()
    };
    // FLD / FST: a signalling NaN is quieted on the way through the x87 stack.
    let distance = x87_quiet(root);
    let epsilon = x87_load32(e.mem.u32(SAME_POINT_DISTANCE));
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame + 0x10, a);
        store_vec(e, frame + 0x20, b);
        // FCOMP: `C0` is set when the epsilon is below the distance, or the two are unordered.
        let distance_bits = if fcom_status(epsilon, f64::from(distance)) & 0x01 != 0 {
            store_vec(e, frame + 0x30, difference);
            let inverse = store_float(rounded(1.0 /  f64::from(distance)));
            e.mem.set_u32(frame + 0xc, inverse);
            let scale = [f32::from_bits(e.mem.u32(frame + 0xc)), 0.0, 0.0, 0.0];
            let normal = mulps(shufps(scale, scale, 0x00), difference);
            store_vec(e, frame + 0x30, normal);
            distance.to_bits()
        } else {
            let fallback = load_vec(e, DEFAULT_VECTOR);
            store_vec(e, frame + 0x30, fallback);
            0.0f32.to_bits()
        };
        e.mem.set_u32(frame + 8, distance_bits);
        let rest_length = x87_load32(e.mem.u32(first.wrapping_add(4)));
        let remaining = rounded(rest_length -  x87_m32(distance_bits));
        e.mem.set_u32(frame + 0xc, store_float(remaining));
        let argument = x87_quiet_bits(e.mem.u32(frame + 0xc));
        typed_call!(FAMILY,0x00dc_f5b0, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(e, frame + 0x10, second, third, f32::from_bits(argument)));
    });
}

use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
