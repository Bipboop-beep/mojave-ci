use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::simple_contacts::hkpsimpleworldraycaster_dispatch::begin_cast;
use engine_core::prelude::*;
const PROFILE_BEGIN_CAST_RAY: u32 = 0x010c_c658;

const PROFILE_END: u32 = 0x010c_41f8;

const PROFILE_BEGIN_CAST_RAYS_FROM_SINGLE_POINT: u32 = 0x010c_c688;

// Typed from 00cfaa40
pub fn hkp_simple_world_ray_caster_cast_ray(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    input: Ptr,
    collision_filter: u32,
    output: u32,
) {
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    begin_cast(
        e,
        this,
        broad_phase,
        input,
        collision_filter,
        output,
        [1, 0x10, 0],
    );
    profile_record(e, PROFILE_END);
}

// Typed from 00cfad60
#[allow(clippy::too_many_arguments)]
pub fn hkp_simple_world_ray_caster_cast_rays_from_single_point(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    input: Ptr,
    ray_count: u32,
    collision_filter: u32,
    extra_word: u32,
    outputs: u32,
) {
    profile_record(e, PROFILE_BEGIN_CAST_RAYS_FROM_SINGLE_POINT);
    begin_cast(
        e,
        this,
        broad_phase,
        input,
        collision_filter,
        outputs,
        [ray_count, 0x30, extra_word],
    );
    profile_record(e, PROFILE_END);
}
