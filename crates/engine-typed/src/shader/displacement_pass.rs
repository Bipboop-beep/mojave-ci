//! BSShader: displacement pass.
use super::FAMILY;
use engine_core::prelude::*;

const MAKE_FIXED_STRING: u32 = 0x00a5_b690;

const NULL_NAME_0109B220: u32 = 0x0109_b220;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const TIME_STEP_010313D4: u32 = 0x0103_13d4;

const TIME_ADD_011F9410: u32 = 0x011f_9410;

const FIRST_FRAME_011FFFEC: u32 = 0x011f_ffec;

const DISPLACE_011FFFED: u32 = 0x011f_ffed;

const DISPLACEMENTS_011FFFFC: u32 = 0x011f_fffc;

const RENDERING_01200000: u32 = 0x0120_0000;

const CONSTANT_011FFFF4: u32 = 0x011f_fff4;

const POINTS_011ADA00: u32 = 0x011a_da00;

const OLD_POINTS_011ADA10: u32 = 0x011a_da10;

const RECT_HEIGHT_010542A4: u32 = 0x0105_42a4;

const RECT_Y_01013EA4: u32 = 0x0101_3ea4;

const GEOMETRY_NAME_010B7EE8: u32 = 0x010b_7ee8;

const RENDERER_011F9508: u32 = 0x011f_9508;

const IMAGE_SPACE_MANAGER_011F91AC: u32 = 0x011f_91ac;
fn texture_record(e: &mut Engine, at: u32) {
    for k in 0..3u32 {
        e.mem.set_u8(at + k, 0);
    }
    for k in 1..4u32 {
        e.mem.set_u32(at + 4 * k, 0);
    }
}

fn effect_at(e: &Engine, this: u32, index: u32) -> u32 {
    let effect = e.mem.u32(e.mem.u32(this + 0xc).wrapping_add(4 * index));
    if effect != 0 && effect.wrapping_sub(0x6c) != 0 {
        effect
    } else {
        0
    }
}

fn param_at(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem.u32(e.mem.u32(this + 0x1c).wrapping_add(4 * index))
}

fn constant(e: &mut Engine, param: u32, register: u32, values: [u32; 4]) {
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            crate::word_as(register),
            crate::word_as(values[0]),
            crate::word_as(values[1]),
            crate::word_as(values[2]),
            crate::word_as(values[3])
        )
    );
}

fn displacement_constants(e: &mut Engine, this: u32, param: u32) {
    let q = |e: &Engine, at: u32| x87_quiet_bits(e.mem.u32(at));
    let zero = x87_store32(0.0);
    let time = q(e, this + 0x5c);
    constant(e, param, 0, [time, zero, zero, zero]);
    let v = q(e, CONSTANT_011FFFF4);
    constant(e, param, 1, [v, zero, zero, zero]);
    let (a, b) = (q(e, 0x0120_0024), q(e, 0x0120_0028));
    constant(e, param, 2, [a, b, zero, zero]);
    let v = [
        q(e, 0x0120_0004),
        q(e, 0x0120_0008),
        q(e, 0x0120_000c),
        q(e, 0x0120_0010),
    ];
    constant(e, param, 4, v);
    let v = [
        q(e, 0x0120_0014),
        q(e, 0x0120_0018),
        q(e, 0x0120_001c),
        q(e, 0x0120_0020),
    ];
    constant(e, param, 5, v);
}

fn assign(e: &mut Engine, to: u32, from: u32) {
    typed_call!(
        FAMILY,
        0x00ba_3940,
        crate::shader::effect_texture::assign(e, crate::word_as(to), crate::word_as(from))
    );
}

fn make_geometry(e: &mut Engine, this: u32) {
    let slot = this + 0x58;
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70)
    );
    let data = if block != 0 {
        typed_call!(crate::nimain::FAMILY, 0x00a8_81e0, crate::nimain::screen_elements_data::construct(e, crate::word_as(block), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(2u32), crate::word_as(1u32)); words block, 0u32, 0u32, 1u32, 1u32, 1u32, 4u32, 1u32, 2u32, 1u32).addr()
    } else {
        0
    };
    if data != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![data + 4]);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let elements = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_7810,
            crate::nimain::screen_elements::construct(
                e,
                crate::word_as(block),
                crate::word_as(data)
            )
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(elements))
    );
    let elements_data = |e: &Engine| e.mem.u32(e.mem.u32(slot) + 0xb8);
    let target = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7ae0,
        crate::nimain::screen_elements_data::insert(e, crate::word_as(target), 4, 0, 0)
    );
    let height = x87_quiet_bits(e.mem.u32(RECT_HEIGHT_010542A4));
    let target = elements_data(e);
    let y = x87_quiet_bits(e.mem.u32(RECT_Y_01013EA4));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8020,
        crate::nimain::screen_elements_data::set_rectangle(
            e,
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(x87_store32(0.0)),
            crate::word_as(y),
            crate::word_as(x87_store32(1.0)),
            crate::word_as(height)
        )
    );
    let target = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7900,
        crate::nimain::screen_elements_data::update_bound(e, crate::word_as(target))
    );
    let target = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8130,
        crate::nimain::screen_elements_data::set_textures(
            e,
            crate::word_as(target),
            crate::word_as(0u32),
            0,
            crate::word_as(x87_store32(0.0)),
            crate::word_as(x87_store32(0.0)),
            crate::word_as(x87_store32(1.0)),
            crate::word_as(x87_store32(1.0))
        )
    );
    let elements = e.mem.u32(slot);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(elements))
    );
    e.with_stack(0x10, |e, locals| {
        let update = locals.addr();
        let name_slot = update + 0xc;
        e.mem.set_u32(update, x87_store32(0.0));
        for k in 4..9u32 {
            e.mem.set_u8(update + k, 0);
        }
        let elements = e.mem.u32(slot);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(elements), crate::word_as(update))
        );
        let name = e
            .call(MAKE_FIXED_STRING, &args![GEOMETRY_NAME_010B7EE8])
            .u32();
        e.mem.set_u32(name_slot, name);
        let elements = e.mem.u32(slot);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(
                e,
                crate::word_as(elements),
                crate::word_as(name_slot)
            )
        );
        let name = e.mem.u32(name_slot);
        if name != e.mem.u32(NULL_NAME_0109B220) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
    });
    if data != 0 {
        let left = e.call(IMPORT_INTERLOCKED_DECREMENT, &args![data + 4]).u32();
        if left == 0 {
            e.vcall(data, 4, &args![]);
        }
    }
}

fn release_points(e: &mut Engine, list: u32) {
    let array = e.mem.u32(list + 4);
    if array == 0 {
        return;
    }
    e.vcall(list, 8, &args![array]);
    e.mem.set_u32(list + 4, 0);
    e.mem.set_u32(list + 0xc, 0);
    e.mem.set_u32(list + 8, 0);
}

fn displace_point(e: &mut Engine, this: u32, index: u32, effect: u32, param: u32, renderer: u32) {
    let points = e.mem.u32(POINTS_011ADA00 + 4);
    let old = e.mem.u32(OLD_POINTS_011ADA10 + 4);
    let at = |list: u32, k: u32| list.wrapping_add(index.wrapping_mul(8)).wrapping_add(k);
    let x = x87_store32(x87_sub(
        x87_m32(e.mem.u32(at(points, 0))),
        x87_m32(e.mem.u32(at(old, 0))),
    ));
    e.mem.set_u32(0x0120_002c, x);
    let y = x87_store32(x87_sub(
        x87_m32(e.mem.u32(at(points, 4))),
        x87_m32(e.mem.u32(at(old, 4))),
    ));
    e.mem.set_u32(0x0120_003c, y);
    let old_x = x87_quiet_bits(e.mem.u32(at(old, 0)));
    e.mem.set_u32(0x0120_0034, old_x);
    e.with_stack(8, |e, vector| {
        let v = vector.addr();
        let minus_y = x87_store32(-x87_load32(e.mem.u32(0x0120_003c)));
        e.mem.set_u32(v, minus_y);
        let x = x87_quiet_bits(e.mem.u32(0x0120_002c));
        e.mem.set_u32(v + 4, x);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_7560,
            crate::cell_refs::reference_updates::teswater_unitize(e, crate::word_as(v))
        );
        let first = x87_quiet_bits(e.mem.u32(v));
        e.mem.set_u32(0x0120_0030, first);
        let second = x87_quiet_bits(e.mem.u32(v + 4));
        e.mem.set_u32(0x0120_0040, second);
        let old_y = x87_quiet_bits(e.mem.u32(at(old, 4)));
        e.mem.set_u32(0x0120_0044, old_y);
        let q = |e: &Engine, a: u32| x87_quiet_bits(e.mem.u32(a));
        let (c2c, c34, c38) = (q(e, 0x0120_002c), q(e, 0x0120_0034), q(e, 0x0120_0038));
        typed_call!(
            FAMILY,
            0x00b8_a760,
            crate::shader::effect_parameters::set_vertex(
                e,
                crate::word_as(param),
                0,
                crate::word_as(c2c),
                crate::word_as(first),
                crate::word_as(c34),
                crate::word_as(c38)
            )
        );
        let (c3c, c40, c44, c48) = (
            q(e, 0x0120_003c),
            q(e, 0x0120_0040),
            q(e, 0x0120_0044),
            q(e, 0x0120_0048),
        );
        typed_call!(
            FAMILY,
            0x00b8_a760,
            crate::shader::effect_parameters::set_vertex(
                e,
                crate::word_as(param),
                1,
                crate::word_as(c3c),
                crate::word_as(c40),
                crate::word_as(c44),
                crate::word_as(c48)
            )
        );
    });
    let screen = e.mem.u32(this + 0x58);
    e.vcall(effect, 4, &args![screen, renderer, param, 1u32]);
}
// Typed from 00ba0900
pub fn render(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    renderer: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    let base = this.addr();
    let step = x87_quiet_bits(e.mem.u32(TIME_STEP_010313D4));
    e.mem.set_u32(base + 0x6c, step);
    let time = x87_store32(x87_add(
        x87_m32(e.mem.u32(base + 0x5c)),
        x87_m32(e.mem.u32(TIME_ADD_011F9410)),
    ));
    e.mem.set_u32(base + 0x5c, x87_quiet_bits(time));
    let total = x87_store32(x87_add(x87_load32(time), x87_m32(e.mem.u32(base + 0x68))));
    e.mem.set_u32(base + 0x68, total);
    e.with_stack(0x40, |e, locals| {
        let ping = locals.addr();
        let borrowed = ping + 0x10;
        let pong = ping + 0x20;
        let spare = ping + 0x30;
        texture_record(e, ping);
        texture_record(e, borrowed);
        texture_record(e, pong);
        typed_call!(FAMILY, 0x00ba_3840, crate::shader::effect_texture::borrow(e, crate::word_as(borrowed), 8));
        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x40));
        let copy = if block != 0 {
            let textures = e.mem.u32(base + 0x2c);
            let first = e.mem.u32(textures + 4);
            let rendered = typed_call!(crate::scene::FAMILY, 0x00ba_3770, crate::scene::frame::rendered_texture_of(e, crate::word_as(first)));
            let target = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(rendered)));
            let format = e.vcall(target, 0xb4, &args![]).u32();
            let mine = typed_call!(crate::scene::FAMILY, 0x00ba_3770, crate::scene::frame::rendered_texture_of(e, crate::word_as(borrowed)));
            let texture = typed_call!(crate::scene::FAMILY, 0x004b_c320, crate::scene::helpers::rendered_texture(e, crate::word_as(mine), 0));
            typed_call!(FAMILY, 0x00b6_b380, crate::shader::render_targets::construct(e, crate::word_as(block), crate::word_as(texture), crate::word_as(1u32), crate::word_as(format)); words block, texture, 1u32, format).addr()
        } else {
            0
        };
        typed_call!(crate::scene::FAMILY, 0x00ba_37a0, crate::scene::frame::set_texture(e, crate::word_as(pong), crate::word_as(copy)));
        texture_record(e, spare);
        if e.mem.u8(FIRST_FRAME_011FFFEC) != 0 {
            let effect = effect_at(e, base, 0);
            let param = param_at(e, base, 0);
            typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 0, crate::word_as(pong), 0));
            let first = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
            typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 1, crate::word_as(first), 1));
            e.vcall(effect, 4, &args![geometry, renderer, param, 1u32]);
            let first = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
            assign(e, spare, first);
            assign(e, ping, pong);
            assign(e, pong, spare);
            e.mem.set_u8(FIRST_FRAME_011FFFEC, 0);
        }
        if e.mem.u8(DISPLACE_011FFFED) != 0 {
            let effect = effect_at(e, base, 1);
            let param = param_at(e, base, 1);
            displacement_constants(e, base, param);
            typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 0, crate::word_as(pong), 0));
            let first = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
            typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 1, crate::word_as(first), 0));
            e.vcall(effect, 4, &args![geometry, renderer, param, 1u32]);
            if e.mem.u8(DISPLACE_011FFFED) != 0 {
                e.mem.set_u32(DISPLACEMENTS_011FFFFC, 0);
                let point_effect = effect_at(e, base, 2);
                let point_param = param_at(e, base, 2);
                typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(point_effect), 0, crate::word_as(pong), 0));
                if e.mem.u32(POINTS_011ADA00 + 8) != 0 {
                    if e.mem.u32(base + 0x58) == 0 {
                        make_geometry(e, base);
                    }
                    let mut index = 0u32;
                    while (index.cast_signed()) < e.mem.i32(POINTS_011ADA00 + 8) {
                        displace_point(e, base, index, point_effect, point_param, renderer);
                        let n = e.mem.u32(DISPLACEMENTS_011FFFFC);
                        e.mem.set_u32(DISPLACEMENTS_011FFFFC, n.wrapping_add(1));
                        index += 1;
                    }
                    release_points(e, POINTS_011ADA00);
                    release_points(e, OLD_POINTS_011ADA10);
                }
            }
        }
        e.mem.set_u8(RENDERING_01200000, 0);
        let first = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
        assign(e, spare, first);
        assign(e, ping, pong);
        assign(e, pong, spare);
        let mut runs = 0u32;
        let behind = |e: &Engine| {
            let lag = x87_sub(
                x87_m32(e.mem.u32(base + 0x5c)),
                x87_m32(e.mem.u32(base + 0x60)),
            );
            x87_m32(e.mem.u32(base + 0x6c)) < lag
        };
        while behind(e) {
            let caught = x87_store32(x87_add(
                x87_m32(e.mem.u32(base + 0x60)),
                x87_m32(e.mem.u32(base + 0x6c)),
            ));
            e.mem.set_u32(base + 0x60, caught);
            if e.mem.u8(DISPLACE_011FFFED) == 0 {
                continue;
            }
            runs = runs.wrapping_add(1);
            let effect = effect_at(e, base, 4);
            let param = param_at(e, base, 4);
            displacement_constants(e, base, param);
            typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 0, crate::word_as(pong), 0));
            typed_call!(crate::scene::FAMILY, 0x00ba_3cb0, crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 1, crate::word_as(ping), 1));
            e.vcall(effect, 4, &args![geometry, renderer, param, 1u32]);
            e.mem.set_u8(RENDERING_01200000, 1);
            assign(e, spare, ping);
            assign(e, ping, pong);
            assign(e, pong, spare);
        }
        if (runs.cast_signed()) % 2 == 0 {
            let renderer_word = e.mem.u32(RENDERER_011F9508);
            let manager = e.mem.u32(IMAGE_SPACE_MANAGER_011F91AC);
            let second = typed_call!(crate::scene::FAMILY, 0x00ba_3770, crate::scene::frame::rendered_texture_of(e, crate::word_as(pong)));
            let first = typed_call!(crate::scene::FAMILY, 0x00ba_3770, crate::scene::frame::rendered_texture_of(e, crate::word_as(ping)));
            typed_call!(FAMILY, 0x00b9_7550, crate::shader::image_manager::render_indexed(e, crate::word_as(manager), 0x22, crate::word_as(renderer_word), crate::word_as(first), crate::word_as(second), 0, 1));
        }
        if typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(borrowed))) != 0 {
            typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(borrowed)));
        }
        typed_call!(crate::scene::FAMILY, 0x00ba_3a00, crate::scene::frame::image_space_texture_destruct(e, crate::word_as(spare)));
        typed_call!(crate::scene::FAMILY, 0x00ba_3a00, crate::scene::frame::image_space_texture_destruct(e, crate::word_as(pong)));
        typed_call!(crate::scene::FAMILY, 0x00ba_3a00, crate::scene::frame::image_space_texture_destruct(e, crate::word_as(borrowed)));
        typed_call!(crate::scene::FAMILY, 0x00ba_3a00, crate::scene::frame::image_space_texture_destruct(e, crate::word_as(ping)));
    });
}
