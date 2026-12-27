//! Queries on the global array of screen faders.
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

layout! {
    pub struct Fader: 0x1c {
        0x00 below_menus: bool,
        0x04 name: u32,
        0x08 fading_in: bool,
        0x0c duration: f32,
        0x10 node: Ptr,
        0x14 opacity: f32,
        0x18 shader: Ptr,
    }
}

fn slot(index: i32) -> Ptr<Fader> {
    Ptr::new(0x011d_8828).index(u32::from_ne_bytes(index.to_ne_bytes()), 0x1c)
}

fn active(e: &Engine, fader: Ptr<Fader>) -> bool {
    !e.get(fader, Fader::node).is_null() && e.get(fader, Fader::fading_in)
}

// Typed from 00701400
pub fn fading_in(e: &mut Engine, _manager: Ptr, index: i32) -> bool {
    let fader = slot(index);
    let full = e.global::<f64>(0x0101_2070);
    active(e, fader) && f64::from(e.get(fader, Fader::opacity)) < full
}

// Typed from 00701450
pub fn opaque(e: &mut Engine, _manager: Ptr, index: i32) -> bool {
    let fader = slot(index);
    let full = e.global::<f64>(0x0101_2070);
    active(e, fader) && f64::from(e.get(fader, Fader::opacity)) == full
}

// Typed from 007014a0
pub fn is_active(e: &mut Engine, _manager: Ptr, index: i32) -> bool {
    active(e, slot(index))
}

// Typed from 007014e0
pub fn alpha(e: &mut Engine, _manager: Ptr, index: i32) -> f32 {
    super::hotkeys_wheel::through_x87(e.get(slot(index), Fader::opacity))
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_0960, create(Ptr, i32, f32, bool)),
        entry!(0x0070_10e0, remove(Ptr, i32, bool)),
        entry!(0x0070_11d0, update(Ptr, u32)),
        entry!(0x0070_1400,fading_in(Ptr,i32)->bool),
        entry!(0x0070_1450,opaque(Ptr,i32)->bool),
        entry!(0x0070_14a0,is_active(Ptr,i32)->bool),
        entry!(0x0070_14e0,alpha(Ptr,i32)->f32),
    ]
}
// Typed from 007010e0
pub fn remove(e: &mut Engine, _manager: Ptr, index: i32, force: bool) {
    let fader = slot(index);
    let node = e.get(fader, Fader::node);
    if node.is_null() {
        return;
    }
    if !force && e.global::<u8>(0x011d_8909) == 0 {
        e.set(fader, Fader::fading_in, false);
        if f64::from(e.get(fader, Fader::opacity)) == e.global::<f64>(0x0101_2070) {
            let alpha = super::hotkeys_wheel::through_x87(e.global(0x0106_ea1c));
            e.set(fader, Fader::opacity, alpha);
        }
        return;
    }
    let parent = parent_of(e, node);
    let child = e.get(fader, Fader::node);
    e.vcall(parent, 0xe8, &args![child]);
    e.set(fader, Fader::node, Ptr::NULL);
    e.set(fader, Fader::opacity, 0.0);
    let shader = Ptr::new(fader.addr().wrapping_add(Fader::shader.off));
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, shader, Ptr::NULL)
    );
    let world = Ptr::new(e.global::<u32>(0x011d_ea10));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7d70,
        crate::cell_refs::tes_p2::fn_00457d70(e, world, 0, Ptr::NULL, 0)
    );
}

fn advance(e: &mut Engine, fader: Ptr<Fader>, increasing: bool, limit: f64) {
    let seconds = typed_call!(
        super::FAMILY,
        0x0070_13e0,
        super::control::fadermanager_get_offset(e, Ptr::new(0x011f_6394)); inline
    );
    let step = (x87_step(f64::from(seconds)) / f64::from(e.get(fader, Fader::duration))).value();
    let opacity = f64::from(e.get(fader, Fader::opacity));
    // Compare after rounding. An unordered result must survive either limit.
    let next = to_float(if increasing {
        (x87_step(opacity) + step).value()
    } else {
        (x87_step(opacity) - step).value()
    });
    e.set(fader, Fader::opacity, next);
    if increasing && f64::from(e.get(fader, Fader::opacity)) > limit {
        e.set(fader, Fader::opacity, 1.0);
    }
}

fn apply_alpha(e: &mut Engine, fader: Ptr<Fader>) {
    let pointer = fader.addr().wrapping_add(Fader::shader.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
        let bits = super::hotkeys_wheel::through_x87(e.get(fader, Fader::opacity)).to_bits();
        let shader = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        typed_call!(
            crate::magic::FAMILY,
            0x0082_1600,
            crate::magic::methods::magicshaderhiteffect_set_step(e, Ptr::new(shader), bits)
        );
    }
}

fn parent_of(e: &mut Engine, node: Ptr) -> u32 {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, node)
    )
}

// Typed from 007011d0
/// The translated profiling scope has no exception unwinding path.
pub fn update(e: &mut Engine, _manager: Ptr, _unused: u32) {
    const WAIT: u32 = 0x011d_8808;
    e.with_stack(0x24, |e, frame| {
        let scope = Ptr::new(frame.addr() + 0x14);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(e, scope, 13, 1, 0x0106_e9b0, 0x10a)
        );
        let full = e.global::<f64>(0x0101_2070);
        let clear = e.global::<f64>(0x0101_2060);
        for fader in (0..3).map(slot) {
            let node = e.get(fader, Fader::node);
            if node.is_null() {
                continue;
            }
            let opacity = f64::from(e.get(fader, Fader::opacity));
            if e.get(fader, Fader::fading_in) {
                if opacity < full {
                    advance(e, fader, true, full);
                    apply_alpha(e, fader);
                }
            } else if opacity <= clear {
                if parent_of(e, node) != 0 {
                    let parent = parent_of(e, node);
                    e.vcall(parent, 0xe8, &args![node]);
                }
                e.set(fader, Fader::node, Ptr::NULL);
                e.set(fader, Fader::opacity, 0.0);
            } else {
                let wait = e.global::<u8>(WAIT);
                if wait == 0 {
                    advance(e, fader, false, clear);
                } else {
                    e.set_global(WAIT, wait - 1);
                }
                if f64::from(e.get(fader, Fader::opacity)) < clear {
                    e.set(fader, Fader::opacity, 0.0);
                }
                apply_alpha(e, fader);
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, scope)
        );
    });
}

use super::screen_quad as screen;
use crate::{cell_refs, dispatch, magic, nimain, scene, shader};

fn screen_mesh(e: &mut Engine, frame: Ptr) -> screen::Quad {
    let vertices = screen::points(e, 12);
    let coordinates = screen::points(e, 8);
    let indices = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, 12)
    );
    let half = e.global::<f64>(0x0101_1588);
    let width = typed_call!(
        cell_refs::FAMILY,
        0x004d_c1f0,
        cell_refs::fields::renderer_read_render_width(e)
    );
    let x = (x87_step(f64::from(width)) * half).single();
    let height = typed_call!(
        cell_refs::FAMILY,
        0x004d_c200,
        cell_refs::fields::renderer_read_render_height(e)
    );
    let z = (x87_step(f64::from(height)) * half).single();
    // The constructors return the point to copy, which can differ from the temporary.
    for (i, (x, z)) in (0..4u32).zip([(-x, z), (-x, -z), (x, z), (x, -z)]) {
        let temp = frame.byte_add(0xb0 - i * 12);
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, temp, x, 0.0f32, z)
        );
        screen::copy_point(e, made, vertices + 12 * i, 12);
    }
    for (i, (u, v)) in (0..4u32).zip([(0., 0.), (0., 1.), (1., 0.), (1., 1.)]) {
        let temp = frame.byte_add(0x84 - i * 8);
        let made = typed_call!(
            dispatch::FAMILY,
            0x0045_2dc0,
            dispatch::math::point2_new(e, temp, u, v)
        );
        screen::copy_point(e, made.addr(), coordinates + 8 * i, 8);
    }
    for (i, index) in (0..6).zip([0u16, 1, 2, 2, 1, 3]) {
        e.mem.set_u16(indices.byte_add(2 * i).addr(), index);
    }
    screen::Quad {
        vertices,
        coordinates,
        indices,
    }
}

fn name_object(e: &mut Engine, temp: Ptr, object: Ptr, text: u32) {
    screen::fixed(e, temp, Ptr::new(text));
    typed_call!(
        nimain::FAMILY,
        0x00a5_b950,
        nimain::object_net::set_name(e, object.cast(), temp)
    );
    screen::release(e, temp);
}

fn load_texture(e: &mut Engine, fader: Ptr<Fader>, frame: Ptr, shape: Ptr) {
    let path = frame.byte_add(0xe4);
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(e, path)
    );
    let name = e.get(fader, Fader::name);
    const FORMAT: u32 = 0x0106_e9f8;
    typed_call!(
        magic::FAMILY,
        0x0040_6f60,
        magic::methods::format_string(e, &args![path, FORMAT, name]); words
        path,
        FORMAT,
        name
    );
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path));
    name_object(e, frame.byte_add(0x4c), shape, text);
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path));
    let file = frame.byte_add(0x48);
    screen::fixed(e, file, Ptr::new(text));
    let texture = typed_call!(
        nimain::FAMILY,
        0x00a5_fd70,
        nimain::source_texture::create(e, file, Ptr::new(0x011a_9598), 1, 0)
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, frame.byte_add(0xd4), texture.cast())
    );
    screen::release(e, file);
}

fn attach_shader(e: &mut Engine, fader: Ptr<Fader>, shape: Ptr, held: Ptr, opacity: f32) {
    let property = screen::tile_shader(e);
    let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held));
    typed_call!(
        shader::FAMILY,
        0x00bb_7a10,
        shader::tile_property::set_texture(e, property.cast(), texture)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008c_c6d0,
        crate::ai::run_008caa70::set_word_8c(e, property, 3)
    );
    typed_call!(
        magic::FAMILY,
        0x0082_1600,
        magic::methods::magicshaderhiteffect_set_step(e, property, opacity.to_bits())
    );
    screen::attach(e, shape, property);
    let pointer = Ptr::new(fader.addr() + Fader::shader.off);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, pointer, property)
    );
    typed_call!(
        shader::FAMILY,
        0x00b5_7e30,
        shader::manager::prepare_object(e, shape.addr(), 0, 0)
    );
}

fn attach_to_root(e: &mut Engine, manager: Ptr, fader: Ptr<Fader>, data: Ptr) {
    let mut root = e.mem.u32(manager.byte_add(4).addr());
    if e.get(fader, Fader::below_menus) {
        root = e.mem.u32(manager.addr());
    }
    let node = e.get(fader, Fader::node);
    e.vcall(root, 0xdc, &args![node, 1u32]);
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(root))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(e, data.addr(), 0.0, 0, 0)
    );
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, Ptr::new(root), data.addr())
    );
}

// Typed from 00700960
/// Reuse an active fade or replace the fading-out node with a textured screen quad.
/// The scope and temporary objects use the translated normal-return cleanup order.
pub fn create(e: &mut Engine, manager: Ptr, index: i32, duration: f32, immediate: bool) {
    e.with_stack(0x11c, |e, frame| {
        let scope = frame.byte_add(0xfc);
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, 13, 1, 0x0106_e9b0, 0x87)
        );
        let fader = slot(index);
        if !e.get(fader, Fader::node).is_null() {
            if e.get(fader, Fader::fading_in) {
                typed_call!(
                    scene::FAMILY,
                    0x0040_4ee0,
                    scene::helpers::scope_leave(e, scope)
                );
                return;
            }
            typed_call!(
                super::FAMILY,
                0x0070_10e0,
                remove(e, manager, index, true); inline
            );
        }
        let mesh = screen_mesh(e, frame);
        let node = screen::new_node(e);
        e.set(fader, Fader::node, node);
        let name = e.get(fader, Fader::name);
        name_object(e, frame.byte_add(0x60), node, name);
        let property = screen::alpha_property(e);
        let node = e.get(fader, Fader::node);
        screen::attach(e, node, property);
        let shape = screen::shape(e, &mesh);
        let node = e.get(fader, Fader::node);
        e.vcall(node.addr(), 0xdc, &args![shape, 1u32]);
        load_texture(e, fader, frame, shape);
        let zero = e.global::<f64>(0x0101_2060);
        let alpha = if immediate || f64::from(duration) == zero {
            e.set_global(0x011d_8808, 3u8);
            1.0
        } else {
            0.0
        };
        let held = frame.byte_add(0xd4);
        attach_shader(e, fader, shape, held, alpha);
        screen::compute_bound(e, shape, &mesh);
        attach_to_root(e, manager, fader, frame.byte_add(0xd8));
        e.set(
            fader,
            Fader::duration,
            super::hotkeys_wheel::through_x87(duration),
        );
        e.set(fader, Fader::fading_in, !immediate);
        e.set(fader, Fader::opacity, alpha);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, held)
        );
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, frame.byte_add(0xe4))
        );
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
    });
}
