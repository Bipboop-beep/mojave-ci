//! Camera shake attenuation and the controller pulse that accompanies it.
use crate::game_update::readers;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_div, x87_mul, x87_mul_store32, x87_quiet, x87_store32, x87_sub,
};
const STRENGTH: u32 = 0x011d_fed4;
const DURATION: u32 = 0x011d_fed8;

fn setting(e: &mut Engine, id: u32) -> f32 {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        readers::setting_float(e, id)
    );
    e.mem.f32(at)
}

fn product(x: f32, y: f32) -> f32 {
    f32::from_bits(x87_mul_store32(x.to_bits(), y.to_bits()))
}

fn motor(e: &mut Engine) -> u32 {
    let scale = setting(e, 0x011d_0b3c);
    x87_mul_store32(e.mem.u32(STRENGTH), scale.to_bits())
}

// Typed from 008d1960
/// The model still shakes in menus. Only the rumble depends on menu mode.
pub fn shake(e: &mut Engine, mut strength: f32, source: u32) {
    let zero = e.global::<f64>(0x0101_2060);
    if e.global::<u32>(0x011d_fecc) == 0 || strength.is_nan() || f64::from(strength) <= zero {
        return;
    }
    e.with_stack(24, |e, frame| {
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            readers::world_root(e)
        );
        let child = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            readers::first_child(e, root)
        );
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, Ptr::new(child))
        );
        for offset in [0, 4, 8] {
            e.mem
                .set_u32(frame.addr() + offset, e.mem.u32(position.addr() + offset));
        }
        let delta = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                frame.cast(),
                Ptr::new(frame.addr() + 12),
                Ptr::new(source)
            )
        );
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, delta)
        );
        let mut radius = product(setting(e, 0x011d_0a48), strength);
        let fade = product(setting(e, 0x011d_1434), strength);
        if setting(e, 0x011d_0d80) > radius {
            radius = x87_quiet(setting(e, 0x011d_0d80));
        }
        let end = x87_add(f64::from(radius), f64::from(fade));
        if f64::from(distance).partial_cmp(&end) != Some(std::cmp::Ordering::Less) {
            return;
        }
        if distance > radius {
            let excess = x87_sub(f64::from(distance), f64::from(radius));
            let factor = x87_sub(1.0, x87_div(excess, f64::from(fade)));
            strength = f32::from_bits(x87_store32(x87_mul(factor, f64::from(strength))));
        }
        if f64::from(strength) > e.global::<f64>(0x0101_2070) {
            strength = 1.0;
        } else if setting(e, 0x011d_09dc) > strength {
            strength = x87_quiet(setting(e, 0x011d_09dc));
        }
        e.set_global(STRENGTH, x87_quiet(strength));
        let duration = x87_quiet(setting(e, 0x011d_0df8));
        e.set_global(DURATION, duration);
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_2360,
            crate::interface::interface_cpp::interface_is_in_menu_mode(e)
        ) {
            return;
        }
        let main = e.global::<u32>(0x011d_ea0c);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            readers::controls(e, main)
        );
        let ms = x87_mul(
            f64::from(e.global::<f32>(DURATION)),
            e.global::<f64>(0x0101_7b70),
        );
        let scaled = x87_mul(f64::from(setting(e, 0x011d_064c)), ms);
        let ticks = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, scaled)
        );
        let [a, b, c, d, ..] = ticks.to_le_bytes();
        let duration = u32::from_le_bytes([a, b, c, d]);
        let right = motor(e);
        let left = motor(e);
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_55b0,
            crate::bs_core::xcontrols::controls_rumble(
                e,
                crate::word_as(controls),
                crate::word_as(left),
                crate::word_as(right),
                crate::word_as(duration),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008d_1960, shake(f32, u32))]
}
