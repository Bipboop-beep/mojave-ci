use super::HkpVehicleDefaultAnalogDriverInput;
use super::HkpVehicleDriverInputAnalogStatus;
use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
fn pedal(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
) -> f32 {
    let reversing = e.mem.u8(instance.addr() + 0xcc) != 0;
    let auto = e.get(this, HkpVehicleDefaultAnalogDriverInput::m_auto_reverse) != 0;
    let value = x87_quiet(e.get(status, HkpVehicleDriverInputAnalogStatus::m_position_y));
    if reversing && auto {
        -value
    } else {
        value
    }
}

const SLOT_ACCELERATOR: u32 = 0x10;

const SLOT_BRAKE: u32 = 0x14;

const SLOT_STEERING: u32 = 0x1c;

const SLOT_TRYING_TO_REVERSE: u32 = 0x18;

// Typed from 00e43540
pub fn calc_accelerator_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    _unused_1: u32,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    _unused_4: u32,
) -> f32 {
    let reversing = e.mem.u8(instance.addr() + 0xcc) != 0;
    let value = pedal(e, this, instance, status);
    if e.get(this, HkpVehicleDefaultAnalogDriverInput::m_auto_reverse) == 0 && reversing {
        return 1.0;
    }
    if value > 0.0 {
        return 0.0;
    }
    // `black_box` keeps the multiply (00e4358f `FMUL`): LLVM folds `x * -1.0` into a negation
    // in release builds, which would flip a NaN's sign.
    x87_quiet((x87_step(f64::from(value)) * std::hint::black_box(-1.0)).single())
}

// Typed from 00e435f0
pub fn calc_driver_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    delta_time: f32,
    instance: Ptr,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    output: Ptr,
) {
    let bits = x87_quiet_bits(delta_time.to_bits());
    let out = output.addr();
    for (slot, offset) in [(SLOT_ACCELERATOR, 0), (SLOT_BRAKE, 4)] {
        let value = e
            .vcall(this.addr(), slot, &args![bits, instance, status, output])
            .f32();
        e.mem.set_f32(out + offset, value);
    }
    let steering = e
        .vcall(
            this.addr(),
            SLOT_STEERING,
            &args![bits, instance, status, output],
        )
        .f32();
    e.mem.set_f32(out + 8, steering);
    let handbrake = e.get(
        status,
        HkpVehicleDriverInputAnalogStatus::m_handbrake_enabled,
    );
    e.mem.set_u8(out + 0xc, handbrake);
    let reverse = e.with_stack(4, |e, scratch| {
        let at = e
            .vcall(
                this.addr(),
                SLOT_TRYING_TO_REVERSE,
                &args![scratch, bits, instance, status, output],
            )
            .u32();
        e.mem.u8(at)
    });
    e.mem.set_u8(out + 0xd, reverse);
}

// Typed from 00e436b0
pub fn calc_steering_input(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultAnalogDriverInput>,
    _unused_1: u32,
    _unused_2: u32,
    status: Ptr<HkpVehicleDriverInputAnalogStatus>,
    _unused_4: u32,
) -> f32 {
    let x = x87_quiet(e.get(status, HkpVehicleDriverInputAnalogStatus::m_position_x));
    let a = x.abs();
    let dead_zone = e.get(this, HkpVehicleDefaultAnalogDriverInput::m_dead_zone);
    if a < dead_zone {
        return 0.0;
    }
    let sign = if 0.0 < x { 1.0f32 } else { -1.0f32 };
    let point = e.get(
        this,
        HkpVehicleDefaultAnalogDriverInput::m_slope_change_point_x,
    );
    let slope = e.get(this, HkpVehicleDefaultAnalogDriverInput::m_initial_slope);
    let wide = f64::from;
    // Arithmetic in the exe's operand order with the x87 NaN choice (#199): `FSUB`/`FMUL
    // dword ptr` read the field from memory (`x87_m32`); `FLD` values are quiet.
    let dead_zone_m = x87_m32(dead_zone.to_bits());
    if point > a {
        // FSUB dword deadZone; FMUL dword initialSlope; FSTP/FLD; FMUL dword sign.
        let y = crate::native::to_float(rounded(
            rounded((x87_step(wide(a)) - dead_zone_m).value()) * x87_m32(slope.to_bits()),
        ));
        return x87_quiet(crate::native::to_float(rounded(
            (x87_step(wide(y)) * x87_m32(sign.to_bits())).value(),
        )));
    }
    // FLD point; FSUB dword deadZone; FLD initialSlope; FMUL ST0,ST1 (D8 C9).
    let span = rounded((x87_step(wide(x87_quiet(point))) - dead_zone_m).value());
    let c = crate::native::to_float(rounded(wide(x87_quiet(slope)) * span));
    // FSUBRP ST2 (1 - c); FSUB dword deadZone; FSUBRP ST3; FDIVRP ST2.
    let one_minus_c = rounded((x87_step(1.0) - wide(c)).value());
    let q = crate::native::to_float(rounded(
        one_minus_c / rounded(rounded((x87_step(1.0) - dead_zone_m).value()) - span),
    ));
    // FLD point; FSUBP ST3 (a - point); FMULP ST2; FADDP.
    let z = crate::native::to_float(rounded(
        rounded(rounded((x87_step(wide(a)) - wide(x87_quiet(point))).value()) * wide(q)) + wide(c),
    ));
    x87_quiet(crate::native::to_float(rounded(
        (x87_step(wide(z)) * x87_m32(sign.to_bits())).value(),
    )))
}
