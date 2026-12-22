use super::HkpVehicleDefaultTransmission;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
const SLOT_IS_REVERSING: u32 = 0x18;

const SLOT_MAIN_TRANSMITTED_TORQUE: u32 = 0x10;

const SLOT_TRANSMISSION_RPM: u32 = 0x14;

const SLOT_UPDATE_CURRENT_GEAR: u32 = 0x1c;

const SLOT_CURRENT_RATIO: u32 = 0x20;

// Typed from 00e43c80
pub fn calc_transmission(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultTransmission>,
    delta_time: f32,
    instance: Ptr,
    output: Ptr,
) {
    let out = output.addr();
    let flag = e.with_stack(4, |e, scratch| {
        let at = e
            .vcall(
                this.addr(),
                SLOT_IS_REVERSING,
                &args![scratch, instance, output],
            )
            .u32();
        e.mem.u8(at)
    });
    e.mem.set_u8(out + 0xd, flag);
    let torque = e
        .vcall(
            this.addr(),
            SLOT_MAIN_TRANSMITTED_TORQUE,
            &args![instance, output],
        )
        .f32();
    e.mem.set_f32(out + 4, torque);
    let rpm = e
        .vcall(this.addr(), SLOT_TRANSMISSION_RPM, &args![instance, output])
        .f32();
    e.mem.set_f32(out, rpm);
    let mut wheel = 0u32;
    if e.get(
        this,
        HkpVehicleDefaultTransmission::m_wheels_torque_ratio_size,
    ) > 0
    {
        loop {
            let ratios = e
                .get(this, HkpVehicleDefaultTransmission::m_wheels_torque_ratio)
                .addr();
            let ratio = f64::from(x87_quiet(e.mem.f32(ratios.wrapping_add(wheel * 4))));
            let torques = e.mem.u32(out + 8);
            let main = f64::from(e.mem.f32(out + 4));
            e.mem.set_f32(
                torques.wrapping_add(wheel * 4),
                crate::native::to_float(ratio * main),
            );
            wheel += 1;
            if wheel as i32
                >= e.get(
                    this,
                    HkpVehicleDefaultTransmission::m_wheels_torque_ratio_size,
                )
            {
                break;
            }
        }
    }
    let bits = x87_quiet_bits(delta_time.to_bits());
    e.vcall(
        this.addr(),
        SLOT_UPDATE_CURRENT_GEAR,
        &args![bits, instance, output],
    );
}

// Typed from 00e43d40
pub fn calc_transmission_rpm(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultTransmission>,
    instance: Ptr,
    output: Ptr,
) -> f32 {
    let data = e.mem.u32(instance.addr() + 0x1c);
    let wheels = i32::from(e.mem.u8(data + 0x20) as i8);
    let infos = e.mem.u32(instance.addr() + 0x48);
    let ratios = e
        .get(this, HkpVehicleDefaultTransmission::m_wheels_torque_ratio)
        .addr();
    let scale = f64::from_bits(0x3fc4_5f30_6000_0000);
    let mut acc = 0.0f32;
    for wheel in 0..wheels.max(0) as u32 {
        let value = f64::from(x87_quiet(
            e.mem.f32(
                infos
                    .wrapping_add(wheel.wrapping_mul(0xe0))
                    .wrapping_add(0xc0),
            ),
        ));
        let rotation = x87_quiet(((x87_step(value) * 60.0) * scale).single());
        let ratio = f64::from(e.mem.f32(ratios.wrapping_add(wheel.wrapping_mul(4))));
        acc = (x87_step(f64::from(rotation)) * ratio + f64::from(acc)).single();
    }
    let ratio = e
        .vcall(this.addr(), SLOT_CURRENT_RATIO, &args![instance, output])
        .f32();
    let rpm = x87_quiet(crate::native::to_float(
        f64::from(ratio) * f64::from(x87_quiet(acc)),
    ));
    if rpm < 0.0 {
        0.0
    } else {
        rpm
    }
}
