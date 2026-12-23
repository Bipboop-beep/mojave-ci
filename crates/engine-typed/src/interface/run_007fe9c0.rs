use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// The `Setting`s at `011db520`, `011db464` and `011db5b4`.
const SETTING_DISTORT_VERTICAL_SCALE: u32 = 0x011d_b520;
const SETTING_DISTORT_HORIZONTAL_SCALE: u32 = 0x011d_b464;
const SETTING_RACE_SEX_MENU_DISTORT_DURATION: u32 = 0x011d_b5b4;
const SETTING_DISTORT_MAX_INTERVAL: u32 = 0x011d_b4f8;
/// The shader constants written: three floats and a colour, and three more floats.
const HORIZONTAL_SCALE: u32 = 0x011a_e600;
const HORIZONTAL_OFFSET: u32 = 0x0120_081c;
const VERTICAL_SCALE: u32 = 0x011a_e604;
const VERTICAL_OFFSET: u32 = 0x0120_0820;
const SHADER_COLOUR: u32 = 0x0120_082c;
const LATER_FIRST: u32 = 0x0120_0824;
const LATER_SECOND: u32 = 0x011a_e608;
const LATER_THIRD: u32 = 0x0120_0828;
/// `-1.0` (`float`, `01012054`), `0.001` (`double`, `01016978`), `1.0` (`double`,
/// `01012070`).
const MINUS_ONE: u32 = 0x0101_2054;
const THOUSANDTH: u32 = 0x0101_6978;
const ONE: u32 = 0x0101_2070;

/// The value of a `Setting` as an `FLD`/`FSTP` copy leaves it.
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    x87_quiet_bits(e.mem.u32(value))
}

/// Copies the four words at `source` to `SHADER_COLOUR`.
fn store_color(e: &mut Engine, source: u32) {
    for i in 0..4 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(SHADER_COLOUR + 4 * i, word);
    }
}

// Typed from 007fe9c0
/// Unnamed in the engine map.
pub fn fn_007fe9c0(e: &mut Engine, this: Ptr, first: u32, second: u32, _unused_3: u32) {
    // MOV byte [EBP-1],1; MOV byte [EBP-1],0: the flag is always clear here, but both
    // branches are kept as the exe has them.
    let flag = std::hint::black_box(false);
    e.with_stack(0x20, |e, colors| {
        if flag {
            let value = typed_call!(
                crate::forms::FAMILY,
                0x0050_7e10,
                crate::forms::fields::read_f32_at_8c(e, crate::word_as(this))
            )
            .into_ret()
            .f64();
            e.mem.set_u32(HORIZONTAL_SCALE, x87_store32(value));
            let bits = setting_bits(e, SETTING_DISTORT_VERTICAL_SCALE);
            e.mem.set_u32(HORIZONTAL_OFFSET, bits);
            let bits = setting_bits(e, SETTING_DISTORT_HORIZONTAL_SCALE);
            e.mem.set_u32(VERTICAL_SCALE, bits);
            let bits = x87_quiet_bits(e.mem.u32(this.addr() + 0x154));
            e.mem.set_u32(VERTICAL_OFFSET, bits);
            let color = typed_call!(
                crate::interface::FAMILY,
                0x007f_eb40,
                crate::interface::framed::get_count(
                    e,
                    crate::word_as(this),
                    crate::word_as(colors.addr() + 0x10)
                )
            )
            .into_ret()
            .u32();
            store_color(e, color);
        } else {
            e.mem.set_u32(HORIZONTAL_OFFSET, 0);
            e.mem.set_u32(VERTICAL_SCALE, 0);
            let bits = x87_quiet_bits(e.mem.u32(MINUS_ONE));
            e.mem.set_u32(VERTICAL_OFFSET, bits);
            e.mem.set_f32(HORIZONTAL_SCALE, 1.0);
            let color = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(colors),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .u32();
            store_color(e, color);
        }
    });
    if e.mem.u8(this.addr() + 0x158) != 0 && flag {
        let bits = setting_bits(e, SETTING_DISTORT_VERTICAL_SCALE);
        e.mem.set_u32(LATER_FIRST, bits);
        let bits = setting_bits(e, SETTING_DISTORT_HORIZONTAL_SCALE);
        e.mem.set_u32(LATER_SECOND, bits);
        let bits = x87_quiet_bits(e.mem.u32(this.addr() + 0x160));
        e.mem.set_u32(LATER_THIRD, bits);
    } else {
        e.mem.set_u32(LATER_FIRST, 0);
        e.mem.set_u32(LATER_SECOND, 0);
        let bits = x87_quiet_bits(e.mem.u32(MINUS_ONE));
        e.mem.set_u32(LATER_THIRD, bits);
    }
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_7550,
        crate::shader::image_manager::render_indexed(
            e,
            crate::word_as(manager),
            crate::word_as(0x1eu32),
            crate::word_as(object),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
}

// Typed from 007feb80
/// Unnamed in the engine map.
pub fn fn_007feb80(e: &mut Engine, this: Ptr, time: u32) {
    let base = this.addr();
    let elapsed = x87_sub(x87_load32(time), x87_m32(e.mem.u32(base + 0x150)));
    let interval = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_RACE_SEX_MENU_DISTORT_DURATION)
        )
    )
    .into_ret()
    .u32();
    let interval = x87_load32(e.mem.u32(interval));
    // FCOMP double; TEST AH,5; JP: goes on only for interval < elapsed.
    if interval < elapsed {
        e.mem.set_u32(base + 0x150, x87_quiet_bits(time));
        let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e))
            .into_ret()
            .i32();
        let remainder = random % 1000;
        let thousandth = e.mem.f64(THOUSANDTH);
        let value = x87_store32(x87_mul(f64::from(remainder), thousandth));
        e.mem.set_u32(base + 0x154, value);
    }
    if e.mem.u8(base + 0x158) != 0 {
        e.vcall(base, 0x54, &args![x87_quiet_bits(time)]);
    } else {
        let start = x87_load32(e.mem.u32(base + 0x168));
        // FLD time; FLD +0x168; FCOMPP; TEST AH,5; JP: only for +0x168 < time.
        if start < x87_load32(time) {
            e.inline_helper()
                .call(0x007f_ecc0, &engine_core::args![this]);
        }
    }
}

// Typed from 007fec30
/// Unnamed in the engine map: the fade is the time since its start over its length.
pub fn fn_007fec30(e: &mut Engine, this: Ptr, time: u32) {
    let base = this.addr();
    let since = x87_store32(x87_sub(x87_load32(time), x87_m32(e.mem.u32(base + 0x15c))));
    let fade = x87_store32(x87_div(x87_load32(since), x87_m32(e.mem.u32(base + 0x164))));
    e.mem.set_u32(base + 0x160, fade);
    let limit = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_DISTORT_VERTICAL_SCALE)
        )
    )
    .into_ret()
    .u32();
    let one = e.mem.f64(ONE);
    let limit = x87_add(x87_load32(e.mem.u32(limit)), one);
    let fade = x87_load32(e.mem.u32(base + 0x160));
    // FCOMPP; TEST AH,0x41; JNZ: goes on only for fade > limit.
    if fade > limit {
        e.mem.set_u8(base + 0x158, 0);
        let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e))
            .into_ret()
            .i32();
        let range = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(
                e,
                crate::word_as(SETTING_DISTORT_MAX_INTERVAL)
            )
        )
        .into_ret()
        .u32();
        let remainder = random % e.mem.i32(range);
        let next = x87_store32(x87_add(f64::from(remainder), x87_m32(time)));
        e.mem.set_u32(base + 0x168, next);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_e9c0, fn_007fe9c0(Ptr, u32, u32, u32)),
        entry!(0x007f_eb80, fn_007feb80(Ptr, u32)),
        entry!(0x007f_ec30, fn_007fec30(Ptr, u32)),
    ]
}
