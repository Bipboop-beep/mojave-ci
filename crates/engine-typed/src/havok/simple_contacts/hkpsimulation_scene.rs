use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::simple_contacts::hkpsimulation_dispatch::store_step_info;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABORT_FLAG: u32 = 0x0126_9200;

const PROFILE_INTEGRATE: u32 = 0x010c_c568;

const PROFILE_POST_COLLIDE: u32 = 0x010c_c530;

fn make_step_info(start: f32, end: f32) -> [u32; 4] {
    let start = x87_quiet(start);
    let end = x87_quiet(end);
    let delta = crate::native::to_float(f64::from(end) - f64::from(start));
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0f64 / f64::from(delta))
    };
    [
        start.to_bits(),
        end.to_bits(),
        delta.to_bits(),
        inverse.to_bits(),
    ]
}

const PROFILE_END: u32 = 0x010c_41f8;

// Typed from 00cf8bc0
pub fn hkp_simulation_collide(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    profile_record(e, PROFILE_INTEGRATE);
    if e.mem.u32(base + 0x28) != 0 {
        let result = typed_call!(
            FAMILY,
            0x00cf_8820,
            crate::havok::simple_contacts::hkpsimulation_dispatch::hkp_simulation_re_collide_after_step_failure(
                e, this
            )
        );
        profile_record(e, PROFILE_END);
        return result;
    }
    let start = x87_quiet(e.mem.f32(base + 0x18));
    let end = store_float(rounded(
        x87_load32(e.mem.u32(base + 0x18)) + x87_m32(e.mem.u32(base + 0x1c)),
    ));
    let info = make_step_info(start, f32::from_bits(end));
    e.with_stack(0x10, |e, step| {
        store_step_info(e, step.addr(), info);
        e.vcall(base, 0x34, &args![step]);
        if e.global::<u32>(ABORT_FLAG) == 1 {
            e.mem.set_u32(base + 0x28, 2);
            profile_record(e, PROFILE_END);
            return 2;
        }
        let time = store_float(rounded(
            x87_load32(e.mem.u32(base + 0x18)) + x87_m32(e.mem.u32(base + 0x1c)),
        ));
        let world = e.mem.u32(base + 0xc);
        e.mem.set_u32(base + 0x18, time);
        if e.mem.u32(world + 0x180) != 0 {
            profile_record(e, PROFILE_POST_COLLIDE);
            let world = e.mem.u32(base + 0xc);
            typed_call!(
                FAMILY,
                0x00d0_14f0,
                crate::havok::listeners::world_post_collide(e, Ptr::new(world), step.addr())
            );
            profile_record(e, PROFILE_END);
        }
        e.mem.set_u8(base + 0x10, 1);
        e.mem.set_u32(base + 0x28, 0);
        profile_record(e, PROFILE_END);
        0
    })
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
