use super::HkpVehicleDefaultSteering;
use engine_core::prelude::*;
// Typed from 00e44010
pub fn calc_steering(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultSteering>,
    delta_time: f32,
    instance: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let bits = x87_quiet_bits(delta_time.to_bits());
    e.vcall(this.addr(), 0x10, &args![bits, instance, input, output]);
    let mut wheel = 0u32;
    if e.get(this, HkpVehicleDefaultSteering::m_does_wheel_steer_size) > 0 {
        loop {
            let flags = e
                .get(this, HkpVehicleDefaultSteering::m_does_wheel_steer)
                .addr();
            let angles = e.mem.u32(output.addr() + 4);
            if e.mem.u8(flags.wrapping_add(wheel)) != 0 {
                let angle = x87_quiet_bits(e.mem.u32(output.addr()));
                e.mem.set_u32(angles.wrapping_add(wheel * 4), angle);
            } else {
                e.mem.set_u32(angles.wrapping_add(wheel * 4), 0);
            }
            wheel += 1;
            if wheel as i32 >= e.get(this, HkpVehicleDefaultSteering::m_does_wheel_steer_size) {
                break;
            }
        }
    }
}
