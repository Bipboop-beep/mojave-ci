use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `double` 0.0 at `01012060` the comparisons test against.
const ZERO_01012060: u32 = 0x0101_2060;
/// The writable `float` at `011c84f8` that `005081d0` and `00508240` scale their argument by.
const SCALE_011C84F8: u32 = 0x011c_84f8;
/// The `double` at `01026998` (0.33f widened) `005082b0` compares its factor with.
const FACTOR_FLOOR_01026998: u32 = 0x0102_6998;
/// The `float` at `01026994` (0.33) `005082b0` raises its factor to.
const FACTOR_RAISED_01026994: u32 = 0x0102_6994;

/// The high byte of the x87 status word (`FNSTSW AX`, then `AH`) after
/// `FCOM st0, operand`: C0 (`0x01`) when `st0 < operand`, C3 (`0x40`) when
/// equal, nothing when greater, C0 | C2 | C3 (`0x45`) when unordered.
fn fcom(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 < operand {
        0x01
    } else if st0 == operand {
        0x40
    } else {
        0x00
    }
}

/// The parity flag after `TEST AH, mask` (set when the masked byte has an
/// even number of 1 bits), which `JP` / `JNP` test.
fn parity_even(status: u8, mask: u8) -> bool {
    (status & mask).count_ones() % 2 == 0
}

/// The low word `FISTP qword` leaves with the rounding mode set to truncate
/// (`OR 0xc00`): out of range and NaN give the integer indefinite
/// `0x8000_0000_0000_0000`, whose low word is 0.
fn fistp_truncate_low(value: f64) -> u32 {
    let converted = if value.is_finite()
        && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&value)
    {
        value.trunc() as i64
    } else {
        i64::MIN
    };
    converted as u32
}

// Typed from 00507e30
/// Updates the state block `state` (nothing when it is null):
/// - `+0x38` = the blend `00508090` of its old value; the 16 bytes at `+0x2c`
///   are copied to `+0xc`; `+0x18` grows by the factor `00508240(span)` and
///   is clamped through `00404010(0, x)` and `0040ebd0(1, x)`;
/// - the same for `+0x48` (`00508140`), `+0x3c` → `+0x1c` and `+0x28`
///   (`005081d0`);
/// - `+0x4c` and `+0x50` grow by `step` times the floats `00508050` and
///   `00639aa0` return;
/// - `+0x70` is the truncated integer of `004b3ab0` applied to the floats
///   `00507b20`, `004a0d90`, `00508070`, `004e3d00` and a value clamped from
///   `span` through `00404010` and `0040ebd0`.
pub fn fn_00507e30(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    step: f32,
    time: f32,
    span: f32,
    active: bool,
) {
    if state.is_null() {
        return;
    }
    let s = state.addr();
    let step = x87_quiet(step);
    let time = x87_quiet(time);
    let span = x87_quiet(span);

    let old = x87_quiet(e.mem.f32(s + 0x38));
    let blended = typed_call!(
        crate::forms::FAMILY,
        0x0050_8090,
        crate::forms::operations::query_in_order_5(
            e,
            crate::word_as(this),
            crate::word_as(old),
            crate::word_as(step),
            crate::word_as(time),
            crate::word_as(active)
        )
    )
    .into_ret()
    .f32();
    e.mem.set_f32(s + 0x38, blended);
    for i in 0..4 {
        let w = e.mem.u32(s + 0x2c + 4 * i);
        e.mem.set_u32(s + 0xc + 4 * i, w);
    }
    let factor = typed_call!(
        crate::forms::FAMILY,
        0x0050_8240,
        crate::forms::run_00507d80::fn_00508240(e, crate::word_as(this), crate::word_as(span))
    )
    .into_ret()
    .f32();
    let field = e.mem.f32(s + 0x18);
    e.mem.set_f32(
        s + 0x18,
        (x87_step(f64::from(factor)) * f64::from(field) + f64::from(field)).single(),
    );
    clamp_unit(e, s + 0x18);

    let old = x87_quiet(e.mem.f32(s + 0x48));
    let blended = typed_call!(
        crate::forms::FAMILY,
        0x0050_8140,
        crate::forms::operations::query_in_order_6(
            e,
            crate::word_as(this),
            crate::word_as(old),
            crate::word_as(step),
            crate::word_as(time),
            crate::word_as(active)
        )
    )
    .into_ret()
    .f32();
    e.mem.set_f32(s + 0x48, blended);
    for i in 0..4 {
        let w = e.mem.u32(s + 0x3c + 4 * i);
        e.mem.set_u32(s + 0x1c + 4 * i, w);
    }
    let factor = typed_call!(
        crate::forms::FAMILY,
        0x0050_81d0,
        crate::forms::run_00507d80::fn_005081d0(e, crate::word_as(this), crate::word_as(span))
    )
    .into_ret()
    .f32();
    let field = e.mem.f32(s + 0x28);
    e.mem.set_f32(
        s + 0x28,
        (x87_step(f64::from(factor)) * f64::from(field) + f64::from(field)).single(),
    );
    clamp_unit(e, s + 0x28);

    let rate = typed_call!(
        crate::forms::FAMILY,
        0x0050_8050,
        crate::forms::fields::read_f32_at_44(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let field = e.mem.f32(s + 0x4c);
    e.mem.set_f32(
        s + 0x4c,
        (x87_step(f64::from(rate)) * f64::from(step) + f64::from(field)).single(),
    );
    let rate = typed_call!(
        crate::sky::FAMILY,
        0x0063_9aa0,
        crate::sky::precipitation::float_at_48(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    let field = e.mem.f32(s + 0x50);
    e.mem.set_f32(
        s + 0x50,
        (x87_step(rate) * f64::from(step) + f64::from(field)).single(),
    );

    let limit = typed_call!(
        crate::forms::FAMILY,
        0x0050_8070,
        crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let low = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(limit.to_bits()),
            crate::word_as(span.to_bits())
        )
    )
    .into_ret()
    .f32();
    let cap = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3d00,
        crate::cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .f32();
    let clamped = x87_quiet(
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(cap.to_bits()),
                crate::word_as(low.to_bits())
            )
        )
        .into_ret()
        .f32(),
    );
    let fourth = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3d00,
        crate::cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .f32();
    let third = typed_call!(
        crate::forms::FAMILY,
        0x0050_8070,
        crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let second = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0d90,
        crate::cell_refs::fields::bgsdecalmanager_read_f32_at_11c(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let first = typed_call!(
        crate::forms::FAMILY,
        0x0050_7b20,
        crate::forms::fields::teseffectshader_read_f32_at_118(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let mapped = typed_call!(
        crate::scene::FAMILY,
        0x004b_3ab0,
        crate::scene::maths::lerp(
            e,
            crate::word_as(first.to_bits()),
            crate::word_as(second.to_bits()),
            crate::word_as(third.to_bits()),
            crate::word_as(fourth.to_bits()),
            crate::word_as(clamped.to_bits())
        )
    )
    .into_ret()
    .f64();
    e.mem.set_u32(s + 0x70, fistp_truncate_low(mapped));
}

/// `00507e30`'s clamp of the float at `field`: `0040ebd0(1.0, 00404010(0.0, x))`.
fn clamp_unit(e: &mut Engine, field: u32) {
    let value = x87_quiet(e.mem.f32(field));
    let low = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(value.to_bits())
        )
    )
    .into_ret()
    .f32();
    let clamped = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(
            e,
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(low.to_bits())
        )
    )
    .into_ret()
    .f32();
    e.mem.set_f32(field, clamped);
}

/// The shared body of `005081d0` and `00508240`: 1.0 when `gate` is not
/// above 0.0 (NaN included); otherwise
/// `004e44b0((rate * (span * scale)) as f32) * gate`, rounded to `float`.
fn scaled_factor(e: &mut Engine, this: Ptr, span: f32, gate_fn: u32, rate_fn: u32) -> f32 {
    let gate = e.call(gate_fn, &args![this]).f64();
    let zero = e.global::<f64>(ZERO_01012060);
    if fcom(gate, zero) & 0x41 != 0 {
        return 1.0;
    }
    let gate = e.call(gate_fn, &args![this]).f64();
    let scaled = f64::from(span) * f64::from(e.global::<f32>(SCALE_011C84F8));
    let rate = e.call(rate_fn, &args![this]).f64();
    let argument = (rate * scaled) as f32;
    let result = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_44b0,
        crate::cell_refs::operations::teswater_query_3(e, crate::word_as(argument.to_bits()))
    )
    .into_ret()
    .f64();
    x87_quiet((result * gate) as f32)
}

// Typed from 005081d0
/// 1.0 when the float `009cdae0` returns is not above 0.0; otherwise
/// `004e44b0(0069ef80() * span * [011c84f8]) * 009cdae0()`.
pub fn fn_005081d0(e: &mut Engine, this: Ptr, span: f32) -> f32 {
    scaled_factor(e, this, x87_quiet(span), 0x009c_dae0, 0x0069_ef80)
}

// Typed from 00508240
/// 1.0 when the float `00598040` returns is not above 0.0; otherwise
/// `004e44b0(00792760() * span * [011c84f8]) * 00598040()`.
pub fn fn_00508240(e: &mut Engine, this: Ptr, span: f32) -> f32 {
    scaled_factor(e, this, x87_quiet(span), 0x0059_8040, 0x0079_2760)
}

// Typed from 005082b0
/// Moves `value` between `upper` and `lower` by `time` against three spans
/// (`ECX` is not read).
///
/// With `active` set: while `time < first_span + second_span` it only
/// clears `active`; otherwise it lowers `value` by
/// `00ba52d0() * step * factor` (floored at 0 through `00404010`), where
/// `factor` is `00408840(upper - lower) / decay_span` when `decay_span > 0`
/// and `upper != lower`, else 0, and at least the float at `01026994` when
/// below the double at `01026998`. If `active` is still set the result is
/// `value`.
///
/// Otherwise: `time < first_span` raises `value` by
/// `step / first_span * upper` (through `0040ebd0(upper, x)`); then
/// `time - first_span < second_span` gives `upper`; then
/// `time - first_span - second_span < decay_span` lowers `value` by
/// `00408840(upper - lower) * step / decay_span` (through
/// `00404010(lower, x)`); past that, `lower`.
#[allow(clippy::too_many_arguments)]
pub fn fn_005082b0(
    e: &mut Engine,
    _this: Ptr,
    value: f32,
    step: f32,
    time: f32,
    active: bool,
    first_span: f32,
    decay_span: f32,
    second_span: f32,
    upper: f32,
    lower: f32,
) -> f32 {
    let zero = e.global::<f64>(ZERO_01012060);
    let mut value = x87_quiet(value);
    let mut active = active;
    if active {
        let held = (x87_step(f64::from(first_span)) + f64::from(second_span)).value();
        if !parity_even(fcom(f64::from(time), held), 0x05) {
            active = false;
        } else {
            let mut factor = 0.0f32;
            if fcom(f64::from(decay_span), zero) & 0x41 == 0
                && parity_even(
                    fcom(
                        (x87_step(f64::from(upper)) - f64::from(lower)).value(),
                        zero,
                    ),
                    0x44,
                )
            {
                let inverse = (x87_step(1.0) / f64::from(decay_span)).value();
                let range = (f64::from(upper) - f64::from(lower)) as f32;
                let curve = typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(range.to_bits()))
                )
                .into_ret()
                .f64();
                factor = (curve * inverse) as f32;
            }
            if !parity_even(
                fcom(f64::from(factor), e.global::<f64>(FACTOR_FLOOR_01026998)),
                0x05,
            ) {
                factor = x87_quiet(e.global::<f32>(FACTOR_RAISED_01026994));
            }
            let ticks = typed_call!(
                crate::shader::FAMILY,
                0x00ba_52d0,
                crate::shader::effect_passes::element_count(e)
            )
            .into_ret()
            .u32();
            let drop = (x87_step(f64::from(ticks)) * f64::from(step) * f64::from(factor)).single();
            let lowered = (f64::from(value) - f64::from(drop)) as f32;
            value = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(0.0f32.to_bits()),
                    crate::word_as(lowered.to_bits())
                )
            )
            .into_ret()
            .f32();
        }
    }
    if active {
        return x87_quiet(value);
    }
    if fcom(f64::from(first_span), f64::from(time)) & 0x41 == 0 {
        let raised = (x87_step(f64::from(step)) / f64::from(first_span) * f64::from(upper)
            + f64::from(value))
        .single();
        value = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(upper.to_bits()),
                crate::word_as(raised.to_bits())
            )
        )
        .into_ret()
        .f32();
    } else if fcom(
        f64::from(second_span),
        (x87_step(f64::from(time)) - f64::from(first_span)).value(),
    ) & 0x41
        == 0
    {
        value = x87_quiet(upper);
    } else if fcom(
        f64::from(decay_span),
        (x87_step(f64::from(time)) - f64::from(first_span) - f64::from(second_span)).value(),
    ) & 0x41
        == 0
    {
        let rate = (x87_step(f64::from(step)) / f64::from(decay_span)).value();
        let range = (f64::from(upper) - f64::from(lower)) as f32;
        let curve = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(range.to_bits()))
        )
        .into_ret()
        .f64();
        let lowered = (x87_step(f64::from(value)) - x87_step(curve) * rate).single();
        value = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                crate::word_as(lower.to_bits()),
                crate::word_as(lowered.to_bits())
            )
        )
        .into_ret()
        .f32();
    } else {
        value = x87_quiet(lower);
    }
    x87_quiet(value)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_7e30, fn_00507e30(Ptr, Ptr, f32, f32, f32, bool)),
        entry!(0x0050_81d0, fn_005081d0(Ptr, f32) -> f32),
        entry!(0x0050_8240, fn_00508240(Ptr, f32) -> f32),
        entry!(0x0050_82b0, fn_005082b0(Ptr, f32, f32, f32, bool, f32, f32, f32, f32, f32) -> f32),
    ]
}
