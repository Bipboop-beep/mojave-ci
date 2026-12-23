//! `fallout/ai/run_008d1b30` (the Xbox PDB's source unit): a timed rotation of the object at
//! `011dfecc`, and the value and time-left globals it answers, with their getters and setter. Runs
//! on main and on the AI threads; its floats are the exe's x87 steps (kept as doubles, stored as
//! floats), so the `engine_core::x87` helpers round each at the running thread's precision.

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// The globals `008d1b30` works on: an object (`011dfecc`) and two `float`s, the value it answers
/// (`011dfed4`) and the time left (`011dfed8`); the `double` 0.0 they are compared with
/// (`01012060`).
const OBJECT: u32 = 0x011d_fecc;
const VALUE: u32 = 0x011d_fed4;
const TIME_LEFT: u32 = 0x011d_fed8;
const ZERO: u32 = 0x0101_2060;
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;
const FRAME_TIME_OWNER: u32 = 0x011f_6394;
const TIME_SETTING: u32 = 0x011d_08b0;

fn global_float(e: &Engine, address: u32) -> f64 {
    x87_load32(e.global::<u32>(address))
}

/// Both globals zeroed (`FLDZ`/`FSTP`), the value answered.
fn clear_and_answer(e: &mut Engine) -> f32 {
    e.set_global(TIME_LEFT, 0.0f32);
    e.set_global(VALUE, 0.0f32);
    f32::from_bits(x87_quiet_bits(e.global::<u32>(VALUE)))
}

// Typed from 008d1b30
/// Updates the timed rotation of the object at `011dfecc` and answers a value: with the object and
/// both globals nonzero, the object is set from its first entry's float and its rotation kept,
/// then set from `angle`; the inverse of the kept rotation times the new one is written to
/// `rotation` (9 words). The time left loses the frame time; below zero both globals become 0 and 0
/// is answered; when the bounding setting's value is greater than the time left,
/// `value * time left / setting` is answered, else the value. Without the object, or with either
/// global zero, both globals become 0 unless both already are; the value is answered.
pub fn timed_rotation(e: &mut Engine, angle: f32, rotation: Ptr) -> f32 {
    let zero = f64::from_bits(e.global::<u64>(ZERO));
    let object = e.global::<u32>(OBJECT);
    if object == 0 || global_float(e, VALUE) == zero || global_float(e, TIME_LEFT) == zero {
        if global_float(e, TIME_LEFT) != zero || global_float(e, VALUE) != zero {
            return clear_and_answer(e);
        }
        return f32::from_bits(x87_quiet_bits(e.global::<u32>(VALUE)));
    }
    e.with_stack(0x98, |e, frame| {
        // The exe's locals from `EBP - 0x98`: the second product +0xC, the inverse +0x30, the
        // kept rotation +0x54, the two 12-byte locals +0x80 and +0x8C.
        let frame = frame.addr();
        let product = frame + 0xc;
        let inverse = frame + 0x30;
        let kept = frame + 0x54;
        let first_local = frame + 0x80;
        let second_local = frame + 0x8c;
        let entry = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(object))
        )
        .addr();
        let entry_value = x87_store32(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_c860,
            crate::forms::actor_base_data::karma(e, crate::word_as(entry))
        )));
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(first_local),
                crate::word_as(entry_value),
                1u8,
                0u8
            )
        );
        let object = e.global::<u32>(OBJECT);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(object), crate::word_as(first_local))
        );
        let object = e.global::<u32>(OBJECT);
        let current = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(object))
        );
        for i in 0..9 {
            let value = e.mem.u32(current + 4 * i);
            e.mem.set_u32(kept + 4 * i, value);
        }
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(second_local),
                crate::word_as(x87_quiet_bits(angle.to_bits())),
                1u8,
                0u8
            )
        );
        let object = e.global::<u32>(OBJECT);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(object), crate::word_as(second_local))
        );
        let object = e.global::<u32>(OBJECT);
        let current = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(object))
        );
        let inverted = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(e, crate::word_as(kept), crate::word_as(inverse))
        )
        .addr();
        let result = e
            .call(MATRIX_PRODUCT, &args![inverted, product, current])
            .u32();
        for i in 0..9 {
            let value = e.mem.u32(result + 4 * i);
            e.mem.set_u32(rotation.addr().wrapping_add(4 * i), value);
        }
    });
    let frame_time = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIME_OWNER))
    );
    let left = x87_store32(x87_sub(x87_m32(e.global::<u32>(TIME_LEFT)), frame_time));
    e.set_global(TIME_LEFT, left);
    let left = global_float(e, TIME_LEFT);
    if left < zero {
        e.set_global(TIME_LEFT, 0.0f32);
        e.set_global(VALUE, 0.0f32);
        return f32::from_bits(x87_quiet_bits(e.global::<u32>(VALUE)));
    }
    let bound = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(TIME_SETTING))
    );
    let bound = x87_load32(e.mem.u32(bound));
    if bound > left {
        let scaled = x87_mul(global_float(e, VALUE), x87_m32(e.global::<u32>(TIME_LEFT)));
        let bound = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(TIME_SETTING))
        );
        let bound = x87_load32(e.mem.u32(bound));
        let answer = x87_store32(x87_div(scaled, bound));
        return f32::from_bits(x87_quiet_bits(answer));
    }
    f32::from_bits(x87_quiet_bits(e.global::<u32>(VALUE)))
}

// Typed from 008d1cf0
/// The `float` at `011dfed4` (the engine map has no name).
pub fn value(e: &mut Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.global::<u32>(VALUE)))
}

// Typed from 008d1d00
/// The `float` at `011dfed8` (the engine map has no name).
pub fn time_left(e: &mut Engine) -> f32 {
    f32::from_bits(x87_quiet_bits(e.global::<u32>(TIME_LEFT)))
}

// Typed from 008d1d10
pub fn set_values(e: &mut Engine, value: f32, time_left: f32) {
    e.mem.set_u32(VALUE, x87_quiet_bits(value.to_bits()));
    e.mem
        .set_u32(TIME_LEFT, x87_quiet_bits(time_left.to_bits()));
}
