use super::shared::addps;
use super::shared::mulps;
use super::shared::subps;

use super::shared::load_vec;
use super::shared::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF_VECTOR: u32 = 0x010c_71d0;

// Typed from 00e3d380
pub fn aabb_call_gets_centre_and_extent(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    scale: f32,
    last: u32,
) {
    let this = this.addr();
    let lower = load_vec(e, this.wrapping_add(0xa0));
    let upper = load_vec(e, this.wrapping_add(0xb0));
    let lower_again = load_vec(e, this.wrapping_add(0xa0));
    let half = load_vec(e, HALF_VECTOR);
    let centre = mulps(addps(upper, lower), half);
    let upper_again = load_vec(e, this.wrapping_add(0xb0));
    let extent = mulps(subps(upper_again, lower_again), half);
    e.with_stack(0x20, |e, local| {
        let local = local.addr();
        store_vec(e, local, centre);
        store_vec(e, local.wrapping_add(0x10), extent);
        typed_call!(
            FAMILY,
            0x00d2_6230,
            crate::havok::bounds::calc_aabb(
                e,
                Ptr::new(first),
                Ptr::new(local.wrapping_add(0x10)),
                Ptr::new(local),
                x87_quiet(scale),
                Ptr::new(last)
            )
        );
    });
}
