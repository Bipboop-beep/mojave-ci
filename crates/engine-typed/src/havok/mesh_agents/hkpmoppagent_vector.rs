use super::hkpmidphaseviewer_agent::load_lanes;
use super::hkpmidphaseviewer_agent::store_lanes;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const HALF: u32 = 0x0101_6248;

const LABEL_END: u32 = 0x010c_41f8;

const LABEL_MOPP: u32 = 0x010c_e8e8;

type Lanes = [f32; 4];

const ONES: u32 = 0x010e_c7f0;

// Typed from 00d2f0d0
pub fn hkp_mopp_agent_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
    start_output: u32,
) {
    let (a, b, i) = (body_a.addr(), body_b.addr(), input.addr());
    profile_record(e, LABEL_MOPP);
    e.with_stack(0x100, |e, frame| {
        let transform = frame.addr();
        let low = frame.addr() + 0x40;
        let high = frame.addr() + 0x50;
        let moved = frame.addr() + 0x60;
        let record = frame.addr() + 0x70;
        let machine = frame.addr() + 0xb0;
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(transform),
                Ptr::new(e.mem.u32(b + 8)),
                Ptr::new(e.mem.u32(a + 8))
            )
        );
        let shape = e.mem.u32(a);
        let radius = x87_quiet(e.mem.f32(i + 8));
        e.vcall(shape, 0x1c, &args![transform, radius, low]);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(moved),
                Ptr::new(e.mem.u32(b + 8)),
                Ptr::new(i + 0x50)
            )
        );
        let radius = x87_quiet(e.mem.f32(i + 8));
        let half = e.global::<f32>(HALF);
        let ones = load_lanes(e, ONES);
        let minimum = load_lanes(e, low);
        let maximum = load_lanes(e, high);
        let path = load_lanes(e, moved);
        let center: Lanes =
            std::array::from_fn(|lane| (ones[lane] - half) * minimum[lane] + maximum[lane] * half);
        let far: Lanes = std::array::from_fn(|lane| path[lane] + center[lane]);
        let extent: Lanes =
            std::array::from_fn(|lane| half * (maximum[lane] - minimum[lane]) + radius);
        store_lanes(e, record, center);
        store_lanes(e, record + 0x10, far);
        store_lanes(e, record + 0x20, extent);
        e.mem.set_u32(record + 0x30, i);
        e.mem.set_u32(record + 0x34, a);
        e.mem.set_u32(record + 0x38, b);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_8180, crate::havok::mesh_agents::hkpmoppaabbcastvirtualmachine_box_casts::hkp_mopp_aabb_cast_virtual_machine_aabb_cast(e,crate::word_as(machine),crate::word_as(record),crate::word_as(output),crate::word_as(start_output)));
    });
    profile_record(e, LABEL_END);
}
