use crate::havok::sdk::add4 as lanes_add;
use crate::havok::sdk::sub4 as lanes_sub;
use crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::load_lanes;
use crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::set_centres_of_mass;
use crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::store_lanes;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Lanes = [f32; 4];

const XYZ_MASK: u32 = 0x010c_bfc0;

fn splat(value: f32) -> Lanes {
    [value; 4]
}

// Typed from 00cf14a0
pub fn hk_swept_transform_util_set_centre_of_rotation_local(
    e: &mut Engine,
    centre: Ptr,
    motion_state: Ptr,
) {
    let state = motion_state.addr();
    let new_centre = load_lanes(e, centre.addr());
    let old_centre = load_lanes(e, state + 0x80);
    let delta = lanes_sub(new_centre, old_centre);
    e.with_stack(0x20, |e, vectors| {
        let delta_address = vectors.addr();
        let rotated_address = vectors.addr() + 0x10;
        store_lanes(e, delta_address, delta);
        store_lanes(e, state + 0x80, new_centre);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(rotated_address),
                motion_state,
                Ptr::new(delta_address)
            )
        );
        let rotated = load_lanes(e, rotated_address);
        let masked: Lanes = std::array::from_fn(|lane| {
            f32::from_bits(
                e.mem
                    .u32(XYZ_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
                    & rotated[lane].to_bits(),
            )
        });
        let first = lanes_add(load_lanes(e, state + 0x40), masked);
        store_lanes(e, state + 0x40, first);
        let second = lanes_add(load_lanes(e, state + 0x50), masked);
        store_lanes(e, state + 0x50, second);
    });
}

// Typed from 00cf2020
pub fn hk_swept_transform_util_warp_to_ov2(e: &mut Engine, transform: Ptr, motion_state: Ptr) {
    let state = motion_state.addr();
    let source = transform.addr();
    store_lanes(e, state + 0x90, splat(0.0));
    let quaternion = e.with_stack(0x10, |e, quaternion| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_26e0,
            crate::havok::operations::hk_quaternion_set(
                e,
                crate::word_as(quaternion),
                crate::word_as(transform)
            )
        );
        load_lanes(e, quaternion.addr())
    });
    for column in 0..4u32 {
        let lanes = load_lanes(e, source + 0x10 * column);
        store_lanes(e, state + 0x10 * column, lanes);
    }
    store_lanes(e, state + 0x60, quaternion);
    store_lanes(e, state + 0x70, quaternion);
    let translation = load_lanes(e, source + 0x30);
    set_centres_of_mass(e, state, source, translation);
}
