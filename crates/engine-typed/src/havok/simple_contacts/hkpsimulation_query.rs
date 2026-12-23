use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::simple_contacts::hkpsimulation_dispatch::store_step_info;
use engine_core::prelude::*;

const PROFILE_INTEGRATE: u32 = 0x010c_c568;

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

// Typed from 00cf9340
pub fn hkp_simulation_integrate(e: &mut Engine, this: Ptr, delta_time: f32) -> u32 {
    let base = this.addr();
    profile_record(e, PROFILE_INTEGRATE);
    let delta_time = x87_quiet(delta_time);
    e.mem.set_f32(base + 0x1c, delta_time);
    let start = x87_quiet(e.mem.f32(base + 0x18));
    let end = crate::native::to_float(
        f64::from(delta_time) + f64::from(x87_quiet(e.mem.f32(base + 0x18))),
    );
    let info = make_step_info(start, end);
    let world = e.mem.u32(base + 0xc);
    store_step_info(e, world + 0x1d0, info);
    let collision_input = e.mem.u32(world + 0x78);
    store_step_info(e, collision_input + 0x50, info);
    let result = e.with_stack(0x10, |e, step| {
        store_step_info(e, step.addr(), info);
        let world = e.mem.u32(base + 0xc);
        let object = e.mem.u32(world + 0x4c);
        e.vcall(object, 0x10, &args![world, step]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_8da0, crate::havok::simple_contacts::hkpsimulation_simulation_steps::hkp_simulation_integrate_internal(e,crate::word_as(this),crate::word_as(step)); registers this, step).u32()
    });
    e.mem.set_u32(base + 0x28, result);
    if result == 0 {
        e.mem.set_u8(base + 0x10, 0);
    }
    profile_record(e, PROFILE_END);
    result
}
