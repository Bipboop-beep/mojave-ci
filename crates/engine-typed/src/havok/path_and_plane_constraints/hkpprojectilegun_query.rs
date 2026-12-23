use engine_core::prelude::*;
use engine_core::x87::x87_step;
// Typed from 00e44bc0
pub fn hkp_projectile_gun_fire_gun(e: &mut Engine, this: Ptr, word_0: u32, word_1: u32) {
    let gun = this.addr();
    let waiting = 0.0 < f64::from(x87_quiet(e.mem.f32(gun + 0x28)));
    if waiting {
        return;
    }
    let reload = x87_quiet_bits(e.mem.u32(gun + 0x24));
    e.mem.set_u32(gun + 0x28, reload);
    e.vcall(gun, 0x24, &args![word_0, word_1]);
}

// Typed from 00e44be0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn hkp_projectile_gun_step_gun(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) {
    let gun = this.addr();
    let step = x87_quiet(step);
    if 0.0 < f64::from(x87_quiet(e.mem.f32(gun + 0x28))) {
        let left =
            (x87_step(f64::from(x87_quiet(e.mem.f32(gun + 0x28)))) - f64::from(step)).value();
        e.mem.set_f32(gun + 0x28, crate::native::to_float(left));
    }
    e.vcall(
        gun,
        0x28,
        &args![step, word_0, word_1, word_2, word_3, word_4],
    );
}
