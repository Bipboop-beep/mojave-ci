//! The textured image nodes inserted into scrolling credits.
use super::screen_quad::{self as screen, Quad};
use crate::{dispatch, nimain, shader};
use engine_core::prelude::*;

fn quad(e: &mut Engine, width: i32, height: i32) -> Quad {
    let vertices = screen::points(e, 12);
    let coordinates = screen::points(e, 8);
    let indices = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, 12)
    );
    let y = x87_quiet_bits(e.global(0x0101_3ea4));
    let right = x87_store32(f64::from(width));
    let bottom = x87_store32(f64::from(height.wrapping_neg()));
    for (i, (x, z)) in (0..4u32).zip([(0, 0), (0, bottom), (right, 0), (right, bottom)]) {
        e.with_stack(12, |e, temp| {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, temp, x, y, z)
            );
            screen::copy_point(e, made, vertices.wrapping_add(12 * i), 12);
        });
    }
    for (i, (u, v)) in (0..4u32).zip([(0., 0.), (0., 1.), (1., 0.), (1., 1.)]) {
        e.with_stack(8, |e, temp| {
            let made = typed_call!(
                dispatch::FAMILY,
                0x0045_2dc0,
                dispatch::math::point2_new(e, temp, u, v)
            );
            screen::copy_point(e, made.addr(), coordinates.wrapping_add(8 * i), 8);
        });
    }
    for (offset, index) in (0..6).zip([0u16, 1, 2, 2, 1, 3]) {
        e.mem.set_u16(indices.byte_add(2 * offset).addr(), index);
    }
    Quad {
        vertices,
        coordinates,
        indices,
    }
}

fn image_node(e: &mut Engine, menu: Ptr, width: i32) -> Ptr {
    let node = screen::new_node(e);
    let origin = e.mem.i32(menu.byte_add(0x48).addr());
    let offset = match e.mem.i32(menu.byte_add(0x44).addr()) {
        2 => width / 2,
        4 => width,
        _ => 0,
    };
    let x = x87_store32(f64::from(origin.wrapping_sub(offset)));
    let z = x87_store32(f64::from(e.mem.i32(menu.byte_add(0x4c).addr())));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(node),
            crate::word_as(x),
            crate::word_as(0u32),
            crate::word_as(z)
        )
    );
    let property = screen::alpha_property(e);
    screen::attach(e, node, property);
    node
}

fn image_texture(e: &mut Engine, locals: Ptr, shape: Ptr, name: u32) -> u32 {
    let path = locals.byte_add(12);
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
    e.call(0x0040_6d00, &args![path, 0x104u32, 0x0107_24f0u32, text]);
    let first = locals.byte_add(4);
    let label = screen::fixed(e, first, path);
    typed_call!(
        nimain::FAMILY,
        0x00a5_b950,
        nimain::object_net::set_name(e, shape.cast(), label)
    );
    screen::release(e, first);
    let second = locals.byte_add(8);
    let file = screen::fixed(e, second, path);
    let texture = typed_call!(
        nimain::FAMILY,
        0x00a5_fd70,
        nimain::source_texture::create(e, file, Ptr::new(0x011a_9598), 1, 0)
    );
    screen::release(e, second);
    texture.addr()
}

fn surface(e: &mut Engine, shape: Ptr, texture: u32, alpha: f32) {
    let property = screen::tile_shader(e);
    typed_call!(
        shader::FAMILY,
        0x00bb_7a10,
        shader::tile_property::set_texture(e, property.cast(), texture)
    );
    let bits = x87_quiet_bits(alpha.to_bits());
    typed_call!(
        crate::magic::FAMILY,
        0x0082_1600,
        crate::magic::methods::magicshaderhiteffect_set_step(e, property, bits)
    );
    screen::attach(e, shape, property);
    let material = screen::allocated(e, 0x4c, |e, block| {
        typed_call!(
            nimain::FAMILY,
            0x00a7_5650,
            nimain::material_property::construct(e, block)
        )
    });
    const COLOR: u32 = 0x011a_9b7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c450,
        crate::forms::run_004bc3d0::fn_004bc450(e, crate::word_as(material), crate::word_as(COLOR))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, material.addr(), COLOR)
    );
    screen::attach(e, shape, material);
}

// Typed from 00760cf0
/// Build a two-triangle image under a node positioned by the current credits line.
/// Like the translation, this follows the normal fixed-string cleanup path.
pub fn create_image(
    e: &mut Engine,
    menu: Ptr,
    name: u32,
    width: i32,
    height: i32,
    alpha: f32,
) -> u32 {
    let mesh = quad(e, width, height);
    let node = image_node(e, menu, width);
    let shape = screen::shape(e, &mesh);
    e.vcall(node.addr(), 0xdc, &args![shape, 1u32]);
    e.with_stack(0x110, |e, locals| {
        typed_call!(
            super::FAMILY,
            0x0076_13f0,
            super::lifecycle::creditsmenu_initialize_empty_fixed_string(e, locals)
        );
        let texture = image_texture(e, locals, shape, name);
        surface(e, shape, texture, alpha);
        screen::compute_bound(e, shape, &mesh);
        typed_call!(
            shader::FAMILY,
            0x00b5_7e30,
            shader::manager::prepare_object(e, node.addr(), 0, 1)
        );
        screen::release(e, locals);
    });
    node.addr()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0076_0cf0,create_image(Ptr,u32,i32,i32,f32)->u32)]
}
