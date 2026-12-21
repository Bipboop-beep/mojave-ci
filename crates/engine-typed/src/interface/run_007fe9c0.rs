use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `00507e10` (`thiscall`): the float at +0x8c, in ST0.
const FLOAT_8C_00507E10: u32 = 0x0050_7e10;
/// `00403e20` (`thiscall`): the address of a `Setting`'s value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The `Setting`s at `011db520`, `011db464` and `011db5b4`.
const SETTING_011DB520: u32 = 0x011d_b520;
const SETTING_011DB464: u32 = 0x011d_b464;
const SETTING_011DB5B4: u32 = 0x011d_b5b4;
/// `0043d4d0` (`thiscall`) on the `Setting` at `011db4f8`: the address of its integer.
const SETTING_INT_0043D4D0: u32 = 0x0043_d4d0;
const SETTING_011DB4F8: u32 = 0x011d_b4f8;
/// `007feb40` (`thiscall`, one word: the result): a colour of the menu (four words).
const COLOR_007FEB40: u32 = 0x007f_eb40;
/// `00414430` (`thiscall`, four `float`s): builds a colour, answers its address.
const MAKE_COLOR_00414430: u32 = 0x0041_4430;
/// The shader constants written: three floats and a colour, and three more floats.
const CONSTANT_011AE600: u32 = 0x011a_e600;
const CONSTANT_0120081C: u32 = 0x0120_081c;
const CONSTANT_011AE604: u32 = 0x011a_e604;
const CONSTANT_01200820: u32 = 0x0120_0820;
const CONSTANT_0120082C: u32 = 0x0120_082c;
const CONSTANT_01200824: u32 = 0x0120_0824;
const CONSTANT_011AE608: u32 = 0x011a_e608;
const CONSTANT_01200828: u32 = 0x0120_0828;
/// `-1.0` (`float`, `01012054`), `0.001` (`double`, `01016978`), `1.0` (`double`,
/// `01012070`).
const MINUS_ONE: u32 = 0x0101_2054;
const THOUSANDTH: u32 = 0x0101_6978;
const ONE: u32 = 0x0101_2070;
/// `0043c4b0` and `004e3270` (no words): two singletons (the second the image-space
/// manager `00b97550` runs on).
const OBJECT_0043C4B0: u32 = 0x0043_c4b0;
const IMAGE_SPACE_MANAGER_004E3270: u32 = 0x004e_3270;
/// `00b97550` (`imagespacemanager.cpp`, `thiscall`, six words).
const RENDER_EFFECT_00B97550: u32 = 0x00b9_7550;
/// `_rand` (`00ecadb8`).
const RAND: u32 = 0x00ec_adb8;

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

/// Copies the four words at `source` to `CONSTANT_0120082C`.
fn store_color(e: &mut Engine, source: u32) {
    for i in 0..4 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(CONSTANT_0120082C + 4 * i, word);
    }
}

// Typed from 007fe9c0
/// Unnamed in the engine map (`thiscall`, `RET 0xc`: two words passed on, an unread word).
/// A local flag the code sets to 1 and at once to 0 chooses the shader constants: with it
/// (never, as compiled) they come from the menu (`00507e10`, the `Setting`s at `011db520`
/// and `011db464`, the float +0x154, the colour of `007feb40`); without it they are 0.0,
/// 0.0, -1.0 (`01012054`), 1.0 and the colour (1, 1, 1, 1) (`00414430`). A second set comes
/// from the settings and +0x160 when the byte +0x158 and the flag are set, else 0.0, 0.0,
/// -1.0. Then the image-space manager (`004e3270`) runs `00b97550` with 0x1e, the object of
/// `0043c4b0`, the two words, 0 and 1.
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
            e.mem.set_u32(CONSTANT_011AE600, x87_store32(value));
            let bits = setting_bits(e, SETTING_011DB520);
            e.mem.set_u32(CONSTANT_0120081C, bits);
            let bits = setting_bits(e, SETTING_011DB464);
            e.mem.set_u32(CONSTANT_011AE604, bits);
            let bits = x87_quiet_bits(e.mem.u32(this.addr() + 0x154));
            e.mem.set_u32(CONSTANT_01200820, bits);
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
            e.mem.set_u32(CONSTANT_0120081C, 0);
            e.mem.set_u32(CONSTANT_011AE604, 0);
            let bits = x87_quiet_bits(e.mem.u32(MINUS_ONE));
            e.mem.set_u32(CONSTANT_01200820, bits);
            e.mem.set_f32(CONSTANT_011AE600, 1.0);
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
        let bits = setting_bits(e, SETTING_011DB520);
        e.mem.set_u32(CONSTANT_01200824, bits);
        let bits = setting_bits(e, SETTING_011DB464);
        e.mem.set_u32(CONSTANT_011AE608, bits);
        let bits = x87_quiet_bits(e.mem.u32(this.addr() + 0x160));
        e.mem.set_u32(CONSTANT_01200828, bits);
    } else {
        e.mem.set_u32(CONSTANT_01200824, 0);
        e.mem.set_u32(CONSTANT_011AE608, 0);
        let bits = x87_quiet_bits(e.mem.u32(MINUS_ONE));
        e.mem.set_u32(CONSTANT_01200828, bits);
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
/// Unnamed in the engine map (`thiscall`, `RET 4`: the time). When more than the value of
/// the `Setting` at `011db5b4` has passed since +0x150 (not when NaN), +0x150 takes the time
/// and +0x154 a random `rand() % 1000 * 0.001`. While the byte +0x158 is set the menu's
/// slot +0x54 gets the time; otherwise, once the time passes +0x168, the fade starts
/// ([`fn_007fecc0`]).
pub fn fn_007feb80(e: &mut Engine, this: Ptr, time: u32) {
    let base = this.addr();
    let elapsed = x87_sub(x87_load32(time), x87_m32(e.mem.u32(base + 0x150)));
    let interval = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_011DB5B4))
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
/// Unnamed in the engine map (`thiscall`, `RET 4`: the time): the fade (+0x160) is the
/// time since its start (+0x15c) over its length (+0x164). Once it passes the value of the
/// `Setting` at `011db520` plus 1.0 (`01012070`; not when NaN), the fade ends (+0x158
/// cleared) and the next one is due at the time plus `rand() %` the integer of the
/// `Setting` at `011db4f8` (+0x168).
pub fn fn_007fec30(e: &mut Engine, this: Ptr, time: u32) {
    let base = this.addr();
    let since = x87_store32(x87_sub(x87_load32(time), x87_m32(e.mem.u32(base + 0x15c))));
    let fade = x87_store32(x87_div(x87_load32(since), x87_m32(e.mem.u32(base + 0x164))));
    e.mem.set_u32(base + 0x160, fade);
    let limit = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_011DB520))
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
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING_011DB4F8))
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
