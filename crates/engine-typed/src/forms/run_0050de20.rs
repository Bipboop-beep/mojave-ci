use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESObjectLIGH` fields the light update reads, at their PC offsets (the
/// Xbox PDB's `data.flags` +0xb8 and `fFade` +0xc4, 0x10 lower as for every
/// form on the PC).
const LIGHT_FLAGS: u32 = 0xa8;
const LIGHT_FADE: u32 = 0xb4;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// The frame timer object and its seconds-passed getter (`0084d030`,
/// `thiscall`, answer in ST0).
const TIMER: u32 = 0x011f_6394;
const SECONDS_PASSED: u32 = 0x0084_d030;
/// The game's random number (`00487f50`, no arguments).
const RANDOM: u32 = 0x0048_7f50;
/// The light node's getters (answers in ST0) and setters (one `float`) of
/// its three phases, `0050c630`/`0050c660`/`0050c690` the setters.
const PHASE_ONE_GET: u32 = 0x004e_4600;
const PHASE_TWO_GET: u32 = 0x0064_47d0;
const PHASE_THREE_GET: u32 = 0x004e_4620;
const PHASE_ONE_SET: u32 = 0x0050_c630;
const PHASE_TWO_SET: u32 = 0x0050_c660;
const PHASE_THREE_SET: u32 = 0x0050_c690;
/// The sine-like function of one `float` (`004e44b0`, cdecl, ST0).
const WAVE: u32 = 0x004e_44b0;
/// The float setting at `011c8fcc` and its value-pointer getter
/// (`00403e20`).
const FLICKER_SETTING: u32 = 0x011c_8fcc;
const FLOAT_SETTING_VALUE: u32 = 0x0040_3e20;
/// The node's colour setter (`004bc1f0`, three floats).
const SET_COLOR: u32 = 0x004b_c1f0;
/// The test whether lights are updated through the manager (`008c7aa0`),
/// the manager (`004537b0`) and its update for a node (`0087ad50`).
const MANAGED: u32 = 0x008c_7aa0;
const MANAGER: u32 = 0x0045_37b0;
const MANAGER_UPDATE: u32 = 0x0087_ad50;
/// The 12-byte point constructor (`0043d410`, three words) and the node's
/// set-point (`00a59c60`).
const POINT_CONSTRUCT: u32 = 0x0043_d410;
const SET_POINT: u32 = 0x00a5_9c60;
/// Clamps (`0040ebd0(limit, value)` and `00404010(limit, value)`, cdecl,
/// answers in ST0).
const CLAMP_HIGH: u32 = 0x0040_ebd0;
const CLAMP_LOW: u32 = 0x0040_4010;
/// The node's dimmer getter (`00644a50`, ST0) and setter (`0050dd20`, one
/// `float`), and `fabs`-like `00408840` (cdecl, ST0).
const DIMMER_GET: u32 = 0x0064_4a50;
const DIMMER_SET: u32 = 0x0050_dd20;
const ABSOLUTE: u32 = 0x0040_8840;
/// `double` constants: 2.0, 2^31 / 6 (357913952), 1.1, 1.2, 2^31 / 9
/// (238609296), 1.3, 2π (as stored), 1.7, 0.5, 0.3, 2.6, 0.0, 3.0, 5.0,
/// 1.0, 0.4, 0.6, 0.01, 0.25 (as the exe stores them).
const TWO: u32 = 0x0101_1590;
const RANDOM_SCALE_ONE: u32 = 0x0102_9100;
const PHASE_ONE_STEP: u32 = 0x0102_90f8;
const PHASE_TWO_STEP: u32 = 0x0102_90f0;
const RANDOM_SCALE_THREE: u32 = 0x0102_90e8;
const PHASE_THREE_STEP: u32 = 0x0102_90e0;
const FULL_TURN: u32 = 0x0101_ff48;
const ONE_POINT_SEVEN: u32 = 0x0102_90d8;
const HALF: u32 = 0x0101_1588;
const ZERO_POINT_THREE: u32 = 0x0102_90d0;
const TWO_POINT_SIX: u32 = 0x0102_90c8;
const ZERO: u32 = 0x0101_2060;
const THREE: u32 = 0x0102_1928;
const FIVE: u32 = 0x0102_0998;
const ONE: u32 = 0x0101_2070;
const ZERO_POINT_FOUR: u32 = 0x0102_90c0;
const ZERO_POINT_SIX: u32 = 0x0102_90b8;
const ONE_HUNDREDTH: u32 = 0x0101_6408;
const QUARTER: u32 = 0x0102_90b0;
/// `float` constants: -1.0, 0.1, 0.05.
const MINUS_ONE_F: u32 = 0x0101_2054;
const DIM_STEP: u32 = 0x0101_e2bc;
const SLOW_DIM_STEP: u32 = 0x0101_81bc;

/// `FSTP float`: the x87 value rounded to a `float`.
fn store32(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// A `float` loaded and stored again (`FLD`/`FSTP`), as pushed bits.
fn copied(value: f32) -> u32 {
    x87_quiet_bits(value.to_bits())
}

// Typed from 0050de60
/// A light's per-frame update of its node (`this` is the `TESObjectLIGH`,
/// by its fields; `node` an `NiPointer` passed by value and released at
/// the end; `fade` points at the current dimmer target; `owner` is the
/// optional object whose `float` at +0xc is tested for 0).
///
/// - Flicker (flag 0x8) or slow flicker (0x40): advances three phases by
///   the frame time (halved for 0x40) scaled by random steps, wraps them
///   at a full turn, stores them in the node, sets the node's colour from
///   the flicker setting and two waves of the phases, updates it through
///   the manager or a zero point, and sets the dimmer from a mix of three
///   waves clamped to [-1, 1].
/// - Otherwise, with pulse (0x80) or slow pulse (0x100), or an owner whose
///   value is 0: moves the dimmer toward `*fade` by 0.1 (0.05 for 0x40 or
///   0x100) per second; once within one step of it, either answers true
///   (an owner with value 0) or picks the next target: a random share of
///   `fFade` for flicker, `fFade` or a quarter of it for pulse.
///
/// Answers whether the owner case finished.
pub fn fn_0050de60(e: &mut Engine, this: Ptr, node: u32, fade: u32, owner: u32) -> bool {
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), node);
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        let mut finished = false;
        let flags = e.mem.u32(this.addr() + LIGHT_FLAGS);
        let fade_of_light = this.addr() + LIGHT_FADE;
        if flags & 0x8 != 0 || flags & 0x40 != 0 {
            let mut step = store32(
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0084_d030,
                    crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
                )
                .into_ret()
                .f64(),
            );
            let mut one = 1.0f32;
            let mut two = 0.0f32;
            let mut three = 0.0f32;
            if node != 0 {
                one = store32(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_4600,
                        crate::cell_refs::records::get_tes_water_form_f_noise_wind_direction2(
                            e,
                            crate::word_as(node)
                        )
                    )
                    .into_ret()
                    .f64(),
                );
                two = store32(
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0064_47d0,
                        crate::forms::fields::combatformulas_read_f32_at_f4(
                            e,
                            crate::word_as(node)
                        )
                    )
                    .into_ret()
                    .f64(),
                );
                three = store32(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_4620,
                        crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(
                            e,
                            crate::word_as(node)
                        )
                    )
                    .into_ret()
                    .f64(),
                );
            }
            if e.mem.u32(this.addr() + LIGHT_FLAGS) & 0x40 != 0 {
                step = store32(x87_div(x87_load32(step.to_bits()), e.global::<f64>(TWO)));
            }
            // `local = -1` (stored, never read).
            let advance = |e: &mut Engine, phase: f32, scale: u32, base: u32| -> f32 {
                let random = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7f50,
                    crate::forms::leveled_list::random_number(e)
                ));
                let share = x87_div(random, e.global::<f64>(scale));
                let factor = x87_add(share, e.global::<f64>(base));
                let moved = x87_mul(factor, x87_m32(step.to_bits()));
                store32(x87_add(moved, x87_m32(phase.to_bits())))
            };
            one = advance(e, one, RANDOM_SCALE_ONE, PHASE_ONE_STEP);
            two = advance(e, two, RANDOM_SCALE_ONE, PHASE_TWO_STEP);
            three = advance(e, three, RANDOM_SCALE_THREE, PHASE_THREE_STEP);
            let full_turn: f64 = e.global(FULL_TURN);
            for phase in [&mut one, &mut two, &mut three] {
                if x87_load32(phase.to_bits()) > full_turn {
                    *phase = store32(x87_sub(x87_load32(phase.to_bits()), full_turn));
                }
            }
            if node != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_c630,
                    crate::forms::components::update_argument(
                        e,
                        crate::word_as(node),
                        crate::word_as(copied(one))
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_c660,
                    crate::forms::components::update_argument_2(
                        e,
                        crate::word_as(node),
                        crate::word_as(copied(two))
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_c690,
                    crate::forms::components::update_argument_3(
                        e,
                        crate::word_as(node),
                        crate::word_as(copied(three))
                    )
                );
            }
            let one_point_seven: f64 = e.global(ONE_POINT_SEVEN);
            let half: f64 = e.global(HALF);
            let zero_point_three: f64 = e.global(ZERO_POINT_THREE);
            let shifted = x87_add(x87_load32(one.to_bits()), one_point_seven);
            let input = store32(x87_add(shifted, shifted));
            let wave_one = store32(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_44b0,
                    crate::cell_refs::operations::teswater_query_3(
                        e,
                        crate::word_as(copied(input))
                    )
                )
                .into_ret()
                .f64(),
            );
            let input = store32(x87_mul(
                x87_add(x87_load32(two.to_bits()), half),
                one_point_seven,
            ));
            let wave_two = store32(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_44b0,
                    crate::cell_refs::operations::teswater_query_3(
                        e,
                        crate::word_as(copied(input))
                    )
                )
                .into_ret()
                .f64(),
            );
            let input = store32(x87_mul(
                x87_add(x87_load32(three.to_bits()), zero_point_three),
                e.global::<f64>(TWO_POINT_SIX),
            ));
            let wave_three = store32(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_44b0,
                    crate::cell_refs::operations::teswater_query_3(
                        e,
                        crate::word_as(copied(input))
                    )
                )
                .into_ret()
                .f64(),
            );
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(FLICKER_SETTING))
            )
            .into_ret()
            .u32();
            let mut level = f32::from_bits(x87_quiet_bits(e.mem.u32(setting)));
            let swing = store32(x87_div(
                x87_mul(
                    x87_mul(x87_load32(level.to_bits()), x87_m32(wave_one.to_bits())),
                    x87_m32(wave_two.to_bits()),
                ),
                e.global::<f64>(TWO),
            ));
            let total = x87_add(x87_load32(level.to_bits()), x87_m32(swing.to_bits()));
            let kept = if total > e.global::<f64>(ZERO) {
                f32::from_bits(copied(swing))
            } else {
                0.0
            };
            level = f32::from_bits(copied(kept));
            let x = store32(x87_mul(
                x87_load32(wave_three.to_bits()),
                x87_m32(level.to_bits()),
            ));
            let y = store32(x87_mul(
                x87_load32(wave_two.to_bits()),
                x87_m32(level.to_bits()),
            ));
            let z = store32(x87_mul(
                x87_load32(wave_one.to_bits()),
                x87_m32(level.to_bits()),
            ));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
            typed_call!(
                crate::forms::FAMILY,
                0x004b_c1f0,
                crate::forms::run_004baf10::fn_004bc1f0(
                    e,
                    crate::word_as(target),
                    crate::word_as(copied(z)),
                    crate::word_as(copied(y)),
                    crate::word_as(copied(x))
                )
            );
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008c_7aa0,
                crate::ai::actor_update::thread_is_special(e)
            ) {
                let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
                let manager = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0045_37b0,
                    crate::ai::actor_update::current_object(e)
                );
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ad50,
                    crate::task_queue::interface::fn_0087ad50(
                        e,
                        crate::word_as(manager),
                        crate::word_as(target)
                    )
                );
            } else {
                e.with_stack(0xc, |e, point| {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            crate::word_as(point),
                            crate::word_as(0.0f32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                    let target =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_9c60,
                        crate::scene::walk::update(
                            e,
                            crate::word_as(target),
                            crate::word_as(point)
                        )
                    );
                });
            }
            let one_constant: f64 = e.global(ONE);
            let three_constant: f64 = e.global(THREE);
            let input = store32(x87_mul(
                x87_add(x87_load32(three.to_bits()), zero_point_three),
                three_constant,
            ));
            let fifth = x87_div(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_44b0,
                    crate::cell_refs::operations::teswater_query_3(
                        e,
                        crate::word_as(copied(input))
                    )
                )
                .into_ret()
                .f64(),
                e.global::<f64>(FIVE),
            );
            let input = store32(x87_mul(
                x87_add(x87_load32(two.to_bits()), half),
                e.global::<f64>(PHASE_THREE_STEP),
            ));
            let halved = x87_div(
                x87_add(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_44b0,
                        crate::cell_refs::operations::teswater_query_3(
                            e,
                            crate::word_as(copied(input))
                        )
                    )
                    .into_ret()
                    .f64(),
                    one_constant,
                ),
                e.global::<f64>(TWO),
            );
            let input = store32(x87_mul(
                x87_add(x87_load32(one.to_bits()), one_point_seven),
                e.global::<f64>(PHASE_ONE_STEP),
            ));
            let mixed = x87_add(
                x87_div(
                    x87_div(
                        x87_mul(
                            x87_add(
                                typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x004e_44b0,
                                    crate::cell_refs::operations::teswater_query_3(
                                        e,
                                        crate::word_as(copied(input))
                                    )
                                )
                                .into_ret()
                                .f64(),
                                one_constant,
                            ),
                            halved,
                        ),
                        e.global::<f64>(TWO),
                    ),
                    three_constant,
                ),
                fifth,
            );
            let mix = store32(mixed);
            let high = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(1.0f32),
                    crate::word_as(copied(mix))
                )
            )
            .into_ret()
            .f64();
            let minus_one = e.mem.u32(MINUS_ONE_F);
            let low = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(x87_quiet_bits(minus_one)),
                    crate::word_as(x87_store32(high))
                )
            )
            .into_ret()
            .f64();
            let mix = store32(low);
            let mix = store32(x87_add(x87_mul(x87_load32(mix.to_bits()), half), half));
            let fade_bits = e.mem.u32(fade_of_light);
            let dimmer = store32(x87_mul(
                x87_add(
                    x87_mul(x87_load32(mix.to_bits()), e.global::<f64>(ZERO_POINT_FOUR)),
                    e.global::<f64>(ZERO_POINT_SIX),
                ),
                x87_m32(fade_bits),
            ));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
            typed_call!(
                crate::forms::FAMILY,
                0x0050_dd20,
                crate::forms::methods::update_after_change(
                    e,
                    crate::word_as(target),
                    crate::word_as(copied(dimmer))
                )
            );
        } else {
            let pulse = flags & 0x80 != 0 || flags & 0x100 != 0;
            if pulse || (owner != 0 && owner_value_is_zero(e, owner)) {
                let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
                let mut dimmer = store32(
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0064_4a50,
                        crate::forms::fields::combatformulas_read_f32_at_c4(
                            e,
                            crate::word_as(target)
                        )
                    )
                    .into_ret()
                    .f64(),
                );
                let seconds = store32(
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0084_d030,
                        crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
                    )
                    .into_ret()
                    .f64(),
                );
                let mut step = f32::from_bits(x87_quiet_bits(e.mem.u32(DIM_STEP)));
                let flags = e.mem.u32(this.addr() + LIGHT_FLAGS);
                if flags & 0x40 != 0 || flags & 0x100 != 0 {
                    step = f32::from_bits(x87_quiet_bits(e.mem.u32(SLOW_DIM_STEP)));
                }
                let change = x87_mul(x87_load32(step.to_bits()), x87_m32(seconds.to_bits()));
                if x87_load32(e.mem.u32(fade)) > x87_load32(dimmer.to_bits()) {
                    dimmer = store32(x87_add(change, x87_m32(dimmer.to_bits())));
                } else {
                    dimmer = store32(x87_sub(x87_m32(dimmer.to_bits()), change));
                }
                let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_dd20,
                    crate::forms::methods::update_after_change(
                        e,
                        crate::word_as(target),
                        crate::word_as(copied(dimmer))
                    )
                );
                let distance = store32(x87_sub(
                    x87_load32(dimmer.to_bits()),
                    x87_m32(e.mem.u32(fade)),
                ));
                let distance = typed_call!(
                    crate::pathing::FAMILY,
                    0x0040_8840,
                    crate::pathing::point::abs(e, crate::word_as(copied(distance)))
                )
                .into_ret()
                .f64();
                if x87_load32(step.to_bits()) > distance {
                    let flags = e.mem.u32(this.addr() + LIGHT_FLAGS);
                    if owner != 0 && owner_value_is_zero(e, owner) {
                        finished = true;
                    } else if flags & 0x8 != 0 || flags & 0x40 != 0 {
                        // Reached only when a callee set these flags since
                        // the start (both were clear there); the exe reads
                        // them again here.
                        let share = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_7f50,
                            crate::forms::leveled_list::random_number(e)
                        ) % 0x4b;
                        let value = x87_mul(
                            x87_add(
                                x87_mul(f64::from(share), e.global::<f64>(ONE_HUNDREDTH)),
                                e.global::<f64>(QUARTER),
                            ),
                            x87_m32(e.mem.u32(fade_of_light)),
                        );
                        e.mem.set_u32(fade, x87_store32(value));
                    } else if flags & 0x80 != 0 || flags & 0x100 != 0 {
                        if x87_load32(e.mem.u32(fade)) > half_of(e) {
                            let value = x87_mul(
                                x87_load32(e.mem.u32(fade_of_light)),
                                e.global::<f64>(QUARTER),
                            );
                            e.mem.set_u32(fade, x87_store32(value));
                        } else {
                            let value = x87_quiet_bits(e.mem.u32(fade_of_light));
                            e.mem.set_u32(fade, value);
                        }
                    }
                }
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(argument))
        );
        finished
    })
}

/// Whether the owner's `float` at +0xc equals 0.0 (`FCOMP`; `TEST AH,0x44;
/// JP`: false for NaN).
fn owner_value_is_zero(e: &Engine, owner: u32) -> bool {
    x87_load32(e.mem.u32(owner.wrapping_add(0xc))) == e.global::<f64>(ZERO)
}

/// The `double` 0.5 (`01011588`).
fn half_of(e: &Engine) -> f64 {
    e.global(HALF)
}

/// The byte `0050e6c0` assembles, and the settings it checks (each tested
/// with `0050e620(1)`).
const LIGHT_MODE_BITS: u32 = 0x011c_8fa0;
const MODE_SETTING_ONE: u32 = 0x011c_9060;
const MODE_SETTING_TWO: u32 = 0x011c_8ff0;
const MODE_SETTING_FOUR: u32 = 0x011c_9028;
/// Integer settings (`0043d4d0` gives the value's address, `0045ce80` sets
/// it) and float settings (`00403e20` gives the value's address,
/// `004ed780` sets it) that `0050e6c0` repairs.
const INT_SETTING_VALUE: u32 = 0x0043_d4d0;
const INT_SETTING_SET: u32 = 0x0045_ce80;
const FLOAT_SETTING_SET: u32 = 0x004e_d780;
const INT_SETTING_A: u32 = 0x011c_9054;
const INT_SETTING_B: u32 = 0x011c_907c;
const FLOAT_SETTING_A: u32 = 0x011c_8fb0;
const FLOAT_SETTING_B: u32 = 0x011c_906c;

// Typed from 0050e6c0
/// Assembles the byte at `011c8fa0` from three settings (bit 0, 1 and 2
/// for those whose byte at +4 is 1; bit 2 when none is), resets the
/// integer setting at `011c9054` to 1 and the one at `011c907c` to 2
/// unless they hold 0, 1 or 2, and sets the float settings at `011c8fb0`
/// and `011c906c` to 1.0 when they are 0. Answers true.
pub fn fn_0050e6c0(e: &mut Engine) -> bool {
    e.mem.set_u8(LIGHT_MODE_BITS, 0);
    for (setting, bit) in [
        (MODE_SETTING_ONE, 1u8),
        (MODE_SETTING_TWO, 2),
        (MODE_SETTING_FOUR, 4),
    ] {
        if typed_call!(
            crate::forms::FAMILY,
            0x0050_e620,
            crate::forms::operations::test_3(
                e,
                crate::word_as(Ptr::<()>::new(setting)),
                crate::word_as(1u8)
            )
        )
        .into_ret()
        .bool()
        {
            let bits = e.mem.u8(LIGHT_MODE_BITS);
            e.mem.set_u8(LIGHT_MODE_BITS, bits | bit);
        }
    }
    if e.mem.u8(LIGHT_MODE_BITS) == 0 {
        let bits = e.mem.u8(LIGHT_MODE_BITS);
        e.mem.set_u8(LIGHT_MODE_BITS, bits | 4);
    }
    for (setting, value) in [(INT_SETTING_A, 1u32), (INT_SETTING_B, 2)] {
        let mut keep = false;
        for allowed in 0..3u32 {
            let at = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(setting))
            )
            .into_ret()
            .u32();
            if e.mem.u32(at) == allowed {
                keep = true;
                break;
            }
        }
        if !keep {
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_ce80,
                crate::game_update::tes_settings::set_word_4_through(
                    e,
                    crate::word_as(setting),
                    crate::word_as(value)
                )
            );
        }
    }
    for setting in [FLOAT_SETTING_A, FLOAT_SETTING_B] {
        let at = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        if x87_load32(e.mem.u32(at)) == e.global::<f64>(ZERO) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_d780,
                crate::cell_refs::lifecycle::teswater_query_setting_store_float(
                    e,
                    crate::word_as(setting),
                    crate::word_as(1.0f32)
                )
            );
        }
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_de60, fn_0050de60(Ptr, u32, u32, u32) -> bool),
        entry!(0x0050_e6c0, fn_0050e6c0() -> bool),
    ]
}
