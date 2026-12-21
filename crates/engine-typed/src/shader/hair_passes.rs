//! BSShader: hair passes.
use super::FAMILY;
use engine_core::prelude::*;

const TLS_CONTEXT: u32 = 0x2b4;

const CONTEXT_HAIR: u32 = 0x28;

const DEFAULT_BOUND: u32 = 0x011f_4288;
fn set_light_bit(e: &mut Engine, this: u32, bit: u32) {
    if e.mem.u32(this + 0x24) & bit == 0 {
        e.mem.set_u32(this + 0x38, 0);
    }
    let flags = e.mem.u32(this + 0x24);
    e.mem.set_u32(this + 0x24, flags | bit);
}

fn clear_light_bit(e: &mut Engine, this: u32, bit: u32) {
    if e.mem.u32(this + 0x24) & bit != 0 {
        e.mem.set_u32(this + 0x38, 0);
    }
    let flags = e.mem.u32(this + 0x24);
    e.mem.set_u32(this + 0x24, flags & !bit);
}

fn light_luminance(e: &mut Engine, light: u32) -> f64 {
    let data = e.mem.u32(light + 0xf8);
    e.with_stack(0xc, |e, color| {
        for k in 0..3u32 {
            let v = e.mem.u32(data + 0xd4 + 4 * k);
            e.mem.set_u32(color.addr() + 4 * k, v);
        }
        f64::from(typed_call!(
            FAMILY,
            0x00b7_19e0,
            crate::shader::pass_settings::intensity(e, crate::word_as(color))
        ))
    })
}

#[allow(clippy::too_many_arguments)]
fn render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass_flags: u32,
    counter: u32,
    mode: u32,
    accumulator: u32,
    pass_count: u32,
) -> u32 {
    let base = this.addr();
    let flags0 = e.mem.u32(base + 0x20);
    if flags0 & 0x8000 != 0 || flags0 & 0x1_0000 != 0 {
        return typed_call!(
            crate::render::FAMILY,
            0x00b6_7be0,
            crate::render::passes::render_passes(
                e,
                crate::word_as(this),
                crate::word_as(geometry),
                crate::word_as(pass_flags),
                crate::word_as(counter),
                crate::word_as(mode),
                crate::word_as(accumulator),
                crate::word_as(pass_count)
            )
        );
    }
    let key = mode << 8 | pass_flags;
    if mode == 7 {
        return e.mem.u32(base + 0x40);
    }
    if mode == 8 {
        return e.mem.u32(base + 0x44);
    }
    if mode == 9 {
        let skinned = u32::from(e.mem.u32(geometry.wrapping_add(0xbc)) != 0);
        typed_call!(FAMILY, 0x00bd_e170, crate::shader::passes_2x::add_local_map_pass(e, crate::word_as(this), crate::word_as(geometry), crate::word_as(skinned), crate::word_as(0u32)); words this, geometry, skinned, 0u32);
        return e.mem.u32(base + 0x48);
    }
    let count = super::low8(pass_count);
    let made = e.mem.u32(base + 0x38) == key && count != 0;
    if !made {
        if count == 1 {
            typed_call!(
                FAMILY,
                0x00ba_95e0,
                crate::shader::accumulator::check_create_pass_array(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            let list = e.mem.u32(base + 0x3c);
            e.mem.set_u32(list + 0x10, 0);
            e.mem.set_u32(base + 0x38, key);
        } else {
            e.mem.set_u16(counter, 0);
        }
        let shader_accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        let sun = e.mem.u32(
            e.mem
                .u32(shader_accumulator.wrapping_add(0x194))
                .wrapping_add(0xe0),
        );
        let lights = typed_call!(
            crate::draw::FAMILY,
            0x00b7_07d0,
            crate::draw::lights::active_non_shadow_light_count(e, crate::word_as(this))
        ) & 0xffff;
        if lights == 0 {
            if count == 1 {
                let list = e.mem.u32(base + 0x3c);
                typed_call!(
                    FAMILY,
                    0x00ba_9ee0,
                    crate::shader::pass_list::add(
                        e,
                        crate::word_as(list),
                        crate::word_as(geometry),
                        0xc1,
                        1,
                        1,
                        crate::word_as(sun),
                        0,
                        0,
                        0
                    )
                );
                clear_light_bit(e, base, 0x80);
                clear_light_bit(e, base, 0x100);
                clear_light_bit(e, base, 0x200);
            } else {
                let n = e.mem.u16(counter);
                e.mem.set_u16(counter, n.wrapping_add(1));
            }
        } else {
            let (first, second, third) = e.with_stack(4, |e, iterator| {
                let iterator = iterator.addr();
                e.mem.set_u32(iterator, 0);
                let light = typed_call!(crate::draw::FAMILY, 0x00b7_0600, crate::draw::lights::first_active_non_shadow_light(e, crate::word_as(this), crate::word_as(iterator)));
                let sun_luminance = x87_store32(light_luminance(e, sun));
                let mut bound = e.mem.u32(geometry.wrapping_add(0x20));
                if bound == 0 {
                    bound = DEFAULT_BOUND;
                }
                let data = e.mem.u32(light + 0xf8);
                let distance = e.with_stack(0xc, |e, offset| {
                    for k in 0..3u32 {
                        let d = x87_sub(
                            x87_m32(e.mem.u32(data + 0x8c + 4 * k)),
                            x87_m32(e.mem.u32(bound + 4 * k)),
                        );
                        e.mem.set_u32(offset.addr() + 4 * k, x87_store32(d));
                    }
                    let length = f64::from(typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(offset))));
                    x87_store32(x87_sub(length, x87_m32(e.mem.u32(bound + 0xc))))
                });
                let larger = f64::from(typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_store32(0.0)), crate::word_as(x87_quiet_bits(distance)))));
                let distance = x87_store32(larger);
                let luminance = light_luminance(e, light);
                let d = x87_load32(distance);
                let inverse = x87_div(1.0, d);
                let attenuated = x87_store32(x87_mul(luminance, x87_mul(d, inverse)));
                let sun_luminance_64 = x87_load32(sun_luminance);
                if x87_load32(attenuated) < sun_luminance_64 {
                    clear_light_bit(e, base, 0x80);
                    clear_light_bit(e, base, 0x100);
                    clear_light_bit(e, base, 0x200);
                    set_light_bit(e, base, 0x100);
                    let next = typed_call!(crate::draw::FAMILY, 0x00b7_0700, crate::draw::lights::next_active_non_shadow_light(e, crate::word_as(this), crate::word_as(iterator)));
                    if next != 0 {
                        set_light_bit(e, base, 0x200);
                    }
                    (sun, light, next)
                } else {
                    set_light_bit(e, base, 0x80);
                    if 0.0 < x87_m32(sun_luminance) {
                        let next = typed_call!(crate::draw::FAMILY, 0x00b7_0700, crate::draw::lights::next_active_non_shadow_light(e, crate::word_as(this), crate::word_as(iterator)));
                        if next != 0 {
                            set_light_bit(e, base, 0x100);
                            set_light_bit(e, base, 0x200);
                            (light, sun, next)
                        } else {
                            set_light_bit(e, base, 0x100);
                            clear_light_bit(e, base, 0x200);
                            (light, sun, 0)
                        }
                    } else {
                        let next = typed_call!(crate::draw::FAMILY, 0x00b7_0700, crate::draw::lights::next_active_non_shadow_light(e, crate::word_as(this), crate::word_as(iterator)));
                        if next != 0 {
                            let third = typed_call!(crate::draw::FAMILY, 0x00b7_0700, crate::draw::lights::next_active_non_shadow_light(e, crate::word_as(this), crate::word_as(iterator)));
                            set_light_bit(e, base, 0x100);
                            typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(this), 0x29, crate::word_as(u32::from(third != 0))); words this, 0x29u32, u32::from(third != 0));
                            (light, next, third)
                        } else {
                            clear_light_bit(e, base, 0x100);
                            clear_light_bit(e, base, 0x200);
                            (light, 0, 0)
                        }
                    }
                }
            });
            if count == 1 {
                let list = e.mem.u32(base + 0x3c);
                typed_call!(
                    FAMILY,
                    0x00ba_9ee0,
                    crate::shader::pass_list::add(
                        e,
                        crate::word_as(list),
                        crate::word_as(geometry),
                        0xc2,
                        1,
                        3,
                        crate::word_as(first),
                        crate::word_as(second),
                        crate::word_as(third),
                        0
                    )
                );
            } else {
                let n = e.mem.u16(counter);
                e.mem.set_u16(counter, n.wrapping_add(1));
            }
        }
        if typed_call!(crate::scripts::FAMILY, 0x005b_f7b0, crate::scripts::methods::tesscriptfunctions_read_global_2(e); registers ).u8() != 0 && count != 0 {
            let mut alpha = typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(geometry), crate::word_as(0u32)));
            if alpha == 0 {
                alpha = e.mem.u32(geometry.wrapping_add(0x9c));
            }
            let tested = alpha != 0 && (e.mem.u16(alpha + 0x18) >> 9) & 1 != 0;

            let word = (geometry & 0xffff_ff00) | u32::from(tested);
            let skinned = u32::from(e.mem.u32(geometry.wrapping_add(0xbc)) != 0);
            typed_call!(FAMILY, 0x00bd_f650, crate::shader::passes_2x::add_depth_map_pass(e, crate::word_as(this), crate::word_as(geometry), crate::word_as(skinned), crate::word_as(word), crate::word_as(accumulator)));
        }
    }
    if e.mem.u32(base + 0xdc) != 0 {
        e.with_stack(4, |e, first| {
            e.mem.set_u32(first.addr(), (geometry & 0xffff_ff00) | 1);
            typed_call!(FAMILY, 0x00bd_9d00, crate::shader::passes_1x::add_texture_effect(e, crate::word_as(this), crate::word_as(geometry), crate::word_as(counter), crate::word_as(pass_count), crate::word_as(first), crate::word_as(0u32)); words this, geometry, counter, pass_count, first, 0u32);
        });
    }
    e.mem.u32(base + 0x3c)
}
// Typed from 00bc3e40
#[allow(clippy::too_many_arguments)]
pub fn passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass_flags: u32,
    counter: u32,
    mode: u32,
    accumulator: u32,
    pass_count: u32,
) -> u32 {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, CONTEXT_HAIR);
    let result = render_passes(
        e,
        this,
        geometry,
        pass_flags,
        counter,
        mode,
        accumulator,
        pass_count,
    );
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
    result
}
