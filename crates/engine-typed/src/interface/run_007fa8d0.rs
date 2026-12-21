use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `FORenderedMenu`'s vtable (`0107841c`).
const FO_RENDERED_MENU_VTABLE: u32 = 0x0107_841c;
/// The `NiPointer` constructor (`00633c90`, thiscall: the pointer),
/// assignment (`0066b0d0`) and destructor (`0045cec0`).
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const COLOR_A_CONSTRUCTOR: u32 = 0x0041_4430;
/// The game time in milliseconds (`00825c00`, thiscall on `011f6394`).
const TIME_GLOBALS: u32 = 0x011f_6394;
const GET_MILLISECONDS: u32 = 0x0082_5c00;
/// `rand` (`00ecadb8`).
const RAND: u32 = 0x00ec_adb8;
/// An integer setting's value (`0043d4d0`) and a float setting's value
/// (`00403e20`) (thiscall on the setting: a pointer to the value).
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
const SETTING_FLOAT_VALUE: u32 = 0x0040_3e20;
/// The settings: the random part of the next distortion time
/// (`011db4f8`) and the distortion duration (`011db4d0`).
const DISTORT_INTERVAL_SETTING: u32 = 0x011d_b4f8;
const DISTORT_DURATION_SETTING: u32 = 0x011d_b4d0;

// Typed from 007faa20
/// The `FORenderedMenu` constructor (no PDB name; vtable `0107841c`):
/// constructs the pointers (+4 .. +0x24, +0xBC, +0xD4) and colours (the
/// light colour +0x2C, the background +0xA8, the tint +0xC0) empty, drops
/// the geometry pointers, clears the menu tile (+0x18), the flags (+0x28,
/// +0x29, +0x2A, +0x4D, +0x60, +0x74, +0x94, +0x95, +0xB8, +0xB9) and the
/// pulse values (+0x8C, +0x90), sets the next distortion time (+0xA4) to
/// the game time plus `rand() %` the setting at `011db4f8` and the
/// distortion duration (+0xA0) to the setting at `011db4d0`, and clears
/// the shadow scene node (+0x20). Returns `this`.
pub fn fn_007faa20(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, FO_RENDERED_MENU_VTABLE);
    for offset in [0x04u32, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x24] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(t + offset),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, t + 0x2c, 0.0f32, 0.0f32, 0.0f32)
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(t + 0xa8),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(t + 0xbc), crate::word_as(0u32))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(t + 0xc0),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(t + 0xd4), crate::word_as(0u32))
    );
    for offset in [0x24u32, 0x04, 0x14, 0x0c, 0x10] {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + offset),
                crate::word_as(0u32)
            )
        );
    }
    e.mem.set_u32(t + 0x18, 0);
    for offset in [0x28u32, 0x29, 0x4d, 0x60, 0x74, 0xb8, 0xb9] {
        e.mem.set_u8(t + offset, 0);
    }
    e.mem.set_f32(t + 0x8c, 0.0);
    e.mem.set_f32(t + 0x90, 0.0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(t + 0x1c), crate::word_as(0u32))
    );
    // A cleared `NiColorA` temporary copied into the background colour.
    e.with_stack(0x10, |e, color| {
        let color = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32)
            )
        )
        .into_ret()
        .u32();
        for i in 0..4 {
            let word = e.mem.u32(color + 4 * i);
            e.mem.set_u32(t + 0xa8 + 4 * i, word);
        }
    });
    e.mem.set_u8(t + 0x2a, 0);
    e.mem.set_u8(t + 0x95, 0);
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIME_GLOBALS))
    )
    .into_ret()
    .u32();
    let now = f64::from(now);
    let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e))
        .into_ret()
        .i32();
    let interval = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(DISTORT_INTERVAL_SETTING))
    )
    .into_ret()
    .u32();
    let part = random % e.mem.i32(interval);
    e.mem
        .set_u32(t + 0xa4, x87_store32(x87_add(f64::from(part), now)));
    let duration = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(DISTORT_DURATION_SETTING))
    )
    .into_ret()
    .u32();
    let duration = x87_quiet_bits(e.mem.u32(duration));
    e.mem.set_u32(t + 0xa0, duration);
    e.mem.set_u8(t + 0x94, 0);
    e.mem.set_u32(t + 0x20, 0);
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007f_aa20, fn_007faa20(Ptr) -> Ptr)]
}
