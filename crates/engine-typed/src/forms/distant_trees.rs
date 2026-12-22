//! Distant tree billboards and deferred geometry requests.
use super::{inventory_updates, methods, models, operations, tree_records, FAMILY};
use crate::{ai, animation, archives, cell_refs, crt, dispatch, extra_data, nimain, render, scene};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_load32, x87_quiet_bits, x87_store32};

fn scoped<R>(e: &mut Engine, size: u32, line: u32, work: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(size, |e, frame| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, frame, 0x23u32, 1u8, 0x0102_bef0u32, line)
        );
        let result = work(e, frame);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, frame)
        );
        result
    })
}
fn billboard_array(e: &mut Engine, stride: u32, count: u32, constructor: u32) -> u32 {
    let block = models::allocate(e, count.saturating_mul(stride));
    if block != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(
                e,
                block,
                stride,
                crate::crt::signed(count),
                constructor
            )
        );
    }
    block
}
use super::image_modifier::copy_bytes;
fn ni_block(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, bytes))
}
fn init_pointer(e: &mut Engine, slot: Ptr, value: u32) {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, slot, Ptr::new(value))
    );
}
fn corners(e: &mut Engine, tree: Ptr, upright: bool, temp: u32) -> u32 {
    let vertices = billboard_array(e, 12, 4, 0x0068_15c0);
    let mut size = e.mem.u32(tree.addr() + 0x90);
    if x87_load32(size) <= e.global::<f64>(0x0101_2060) {
        size = x87_quiet_bits(e.global(0x0102_beec));
    }
    let half = x87_store32(x87_div(x87_load32(size), e.global::<f64>(0x0101_1590)));
    let left = x87_store32(-x87_load32(half));
    let right = x87_quiet_bits(half);
    let size = x87_quiet_bits(size);
    let (y, z) = if upright { (0, size) } else { (size, 0) };
    for (offset, x, y, z) in [
        (0, left, 0, 0),
        (36, right, 0, 0),
        (12, left, y, z),
        (24, right, y, z),
    ] {
        let at = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, temp, x, y, z)
        );
        super::object::copy_three_words(e, at, vertices + offset);
    }
    vertices
}
fn texture_coordinates(e: &mut Engine, temp: Ptr) -> u32 {
    let coordinates = billboard_array(e, 8, 4, 0x0068_15c0);
    for (offset, u, v) in [
        (0, 1.0f32, 1.0f32),
        (8, 1.0, 0.0),
        (16, 0.0, 0.0),
        (24, 0.0, 1.0),
    ] {
        let at = typed_call!(
            dispatch::FAMILY,
            0x0045_2dc0,
            dispatch::math::point2_new(e, temp, u, v)
        )
        .addr();
        let pair = (e.mem.u32(at), e.mem.u32(at + 4));
        e.mem.set_u32(coordinates + offset, pair.0);
        e.mem.set_u32(coordinates + offset + 4, pair.1);
    }
    coordinates
}
fn vertex_colors(e: &mut Engine, temp: u32) -> u32 {
    let colors = billboard_array(e, 16, 4, 0x004a_7800);
    for index in 0..4 {
        let at = typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, temp, 1.0f32, 1.0f32, 1.0f32, 0.0f32)
        );
        for offset in [0, 4, 8, 12] {
            let word = e.mem.u32(at + offset);
            e.mem.set_u32(colors + 16 * index + offset, word);
        }
    }
    colors
}
// Typed from 0051c490
pub fn billboard_data(e: &mut Engine, tree: Ptr, upright: u8, geometry: u32) {
    scoped(e, 0xc8, 0x199, |e, frame| {
        let held = frame.byte_add(4);
        let temp = frame.byte_add(8);
        let table = frame.addr() + 0x38;
        let minus = x87_quiet_bits(e.global(0x0101_2054));
        let one = 1.0f32.to_bits();
        let mut out = table;
        for axis in [[0, one, 0], [0, 0, minus], [one, 0, 0]] {
            for _ in 0..4 {
                for word in axis {
                    e.mem.set_u32(out, word);
                    out += 4;
                }
            }
        }
        let vertices = corners(e, tree, upright != 0, temp.addr());
        let normals = billboard_array(e, 12, 12, 0x0068_15c0);
        copy_bytes(e, normals, table, 0x90);
        let uv = texture_coordinates(e, temp);
        let colors = vertex_colors(e, temp.addr());
        let triangles = typed_call!(
            dispatch::FAMILY,
            0x00aa_1070,
            dispatch::runtime_objects::allocate_bytes(e, 12u32)
        )
        .addr();
        for (offset, index) in (0u32..).step_by(2).zip([0u16, 2, 1, 0, 3, 2]) {
            e.mem.set_u16(triangles + offset, index);
        }
        let block = ni_block(e, 0x58);
        let data = if block == 0 {
            0
        } else {
            typed_call!(
                nimain::FAMILY,
                0x00a7_b630,
                nimain::tri_shape_data::construct_with_arrays(
                    e,
                    Ptr::new(block),
                    4u32,
                    vertices,
                    normals,
                    colors,
                    uv,
                    1u32,
                    0x1000u32,
                    2u32,
                    triangles
                )
            )
            .addr()
        };
        init_pointer(e, held, data);
        typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(e, Ptr::new(geometry), held)
        );
        super::lights::release(e, held);
    });
}
// Typed from 0051d020
pub fn set_billboard_bits(e: &mut Engine, node: Ptr, value: u16, mask: u16, shift: u16) {
    let at = node.addr().wrapping_add(0xac);
    let shifted = u32::from(value)
        .wrapping_shl(u32::from(shift))
        .to_le_bytes();
    let kept = e.mem.u16(at) & !mask;
    e.mem
        .set_u16(at, kept | u16::from_le_bytes([shifted[0], shifted[1]]));
}
// Typed from 0051d2c0
#[allow(clippy::too_many_arguments)]
pub fn queue_record(
    e: &mut Engine,
    record: Ptr,
    tree: u32,
    first: u32,
    second: u32,
    third: u32,
    count: u32,
    points: u32,
    words: u32,
) -> Ptr {
    let base = record.addr();
    for (offset, value) in [(0, tree), (4, first), (8, second), (12, third), (16, count)] {
        e.mem.set_u32(base + offset, value);
    }
    let count = e.mem.u32(base + 16);
    let vertices = billboard_array(e, 12, count, 0x0068_15c0);
    e.mem.set_u32(base + 20, vertices);
    let bytes = e.mem.u32(base + 16).wrapping_mul(12);
    let vertices = e.mem.u32(base + 20);
    copy_bytes(e, vertices, points, bytes);
    let count = e.mem.u32(base + 16);
    let data = models::allocate(e, count.saturating_mul(4));
    e.mem.set_u32(base + 24, data);
    let bytes = e.mem.u32(base + 16) << 2;
    let data = e.mem.u32(base + 24);
    copy_bytes(e, data, words, bytes);
    record
}
fn has_dimensions(e: &mut Engine, tree: Ptr) -> bool {
    typed_call!(FAMILY,0x0051_d250,inventory_updates::tesobjecttree_get_bnam_lower(e,tree);inline)
}
fn attach_property_to_shape(e: &mut Engine, shape: Ptr, property: Ptr) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9410,
        cell_refs::reference_lifecycle::ni_av_object_attach_property(e, shape, property)
    );
}
fn textured_shape(e: &mut Engine, tree: Ptr, geometry: Ptr, name: Ptr, texture: Ptr) -> Ptr {
    let block = ni_block(e, 0xc4);
    let shape = if block == 0 {
        Ptr::NULL
    } else {
        let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, geometry));
        typed_call!(
            nimain::FAMILY,
            0x00a7_4480,
            nimain::tri_shape::construct_with_data(e, Ptr::new(block), Ptr::new(data))
        )
    };
    let extra = typed_call!(FAMILY, 0x0051_cee0, methods::tesobjecttree_query_object(e));
    if extra != 0 {
        attach_property_to_shape(e, shape, Ptr::new(extra));
    }
    let block = ni_block(e, 0x104);
    let property = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            dispatch::FAMILY,
            0x00ba_8630,
            dispatch::lifecycle::ni_rtti_construct(e, Ptr::new(block))
        )
    };
    attach_property_to_shape(e, shape, property);
    typed_call!(
        FAMILY,
        0x0051_c3b0,
        tree_records::billboard_filename(e, tree, name)
    );
    let block = ni_block(e, 0x38);
    let set = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x0051_d0d0,
            operations::bs_shader_texture_set_bs_shader_texture_set(e, Ptr::new(block))
        )
    };
    e.vcall(set.addr(), 0x94, &args![0u32, name]);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6ad0, crate::shader::lighting_textures::load_texture_set(e, crate::word_as(property), crate::word_as(0x0102_bf34u32), crate::word_as(set)); words property, 0x0102_bf34u32, set);
    e.vcall(property.addr(), 0xe4, &args![0u32]);
    init_pointer(e, texture, 0);
    e.vcall(set.addr(), 0x90, &args![0u32, texture]);
    shape
}
// Typed from 0051cba0
pub fn build_distant_tree(e: &mut Engine, tree: Ptr, upright: u8) -> u32 {
    if !has_dimensions(e, tree) {
        return 0;
    }
    scoped(e, 0x118, 0x1d6, |e, frame| {
        let geometry = frame.byte_add(4);
        let texture = frame.byte_add(8);
        init_pointer(e, geometry, 0);
        typed_call!(
            FAMILY,
            0x0051_c490,
            billboard_data(e, tree, upright, geometry.addr())
        );
        let shape = textured_shape(e, tree, geometry, frame.byte_add(12), texture);
        let empty = typed_call!(
            scene::FAMILY,
            0x0082_2510,
            scene::frame::word_equals(e, texture, 0u32)
        );
        let node = if empty.to_le_bytes()[0] != 0 {
            0
        } else {
            let block = ni_block(e, 0xb4);
            let node = if block == 0 {
                Ptr::NULL
            } else {
                typed_call!(FAMILY,0x0051_cf00,inventory_updates::ni_node_construct(e,Ptr::new(block));inline)
            };
            typed_call!(
                FAMILY,
                0x0051_d000,
                operations::tesobjecttree_invoke_argument_3(e, node, 5u16)
            );
            e.vcall(node.addr(), 0xdc, &args![shape, 1u32]);
            node.addr()
        };
        super::lights::release(e, texture);
        super::lights::release(e, geometry);
        node
    })
}
struct Instances {
    points: u32,
    words: u32,
    count: u32,
    first: u32,
    second: u32,
    third: u32,
}
fn request_geometry(e: &mut Engine, tree: Ptr, path: Ptr, instances: &Instances) {
    let block = models::allocate(e, 0x1c);
    let queued = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0051_d2c0,
            queue_record(
                e,
                Ptr::new(block),
                tree.addr(),
                instances.first,
                instances.second,
                instances.third,
                instances.count,
                instances.points,
                instances.words
            )
        )
        .addr()
    };
    let loader = e.global::<u32>(0x011c_3b3c);
    typed_call!(
        cell_refs::FAMILY,
        0x0044_7980,
        cell_refs::model_requests::begin_queued_file(e, Ptr::new(loader), path.addr(), queued)
    );
}
fn distant_node(e: &mut Engine, tree: Ptr, frame: Ptr, instances: &Instances) -> Option<u32> {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tree));
    if engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_8720, crate::shader::distant::has_shared(e, crate::word_as(id)); registers id).u8() != 0 {
        return Some(0);
    }
    let texture = frame.byte_add(4);
    let name = frame.byte_add(0x14);
    let path = frame.byte_add(0x118);
    typed_call!(
        FAMILY,
        0x0051_c3b0,
        tree_records::billboard_filename(e, tree, name)
    );
    typed_call!(
        archives::FAMILY,
        0x00af_4200,
        archives::paths::data_relative_path(e, name, path, 0x104u32)
    );
    init_pointer(e, texture, 0);
    typed_call!(
        render::FAMILY,
        0x00a6_1b90,
        render::texture_palette::get_texture_by_path(e, path.addr(), texture.addr())
    );
    let node = if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture)) == 0 {
        request_geometry(e, tree, path, instances);
        0
    } else {
        typed_call!(FAMILY, 0x0051_cba0, build_distant_tree(e, tree, 1u8))
    };
    super::lights::release(e, texture);
    (node != 0).then_some(node)
}
// Typed from 0051d440
#[allow(clippy::too_many_arguments)]
pub fn create_distant_tree(
    e: &mut Engine,
    tree: Ptr,
    points: u32,
    _unused2: u32,
    words: u32,
    count: u32,
    first: u32,
    second: u32,
    third: u32,
    _unused8: u32,
) {
    scoped(e, 0x220, 0x228, |e, frame| {
        if third == 0 || points == 0 || words == 0 || count == 0 {
            return;
        }
        if typed_call!(scene::FAMILY, 0x0051_d740, scene::trees::trees_setting(e)) == 0
            || !has_dimensions(e, tree)
        {
            return;
        }
        let instances = Instances {
            points,
            words,
            count,
            first,
            second,
            third,
        };
        let Some(node) = distant_node(e, tree, frame, &instances) else {
            return;
        };
        let record = frame.addr() + 8;
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e70, crate::shader::distant::init_list(e, crate::word_as(record)); words record);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tree));
        e.mem.set_u32(record + 8, id);
        e.mem.set_u32(record + 4, node);
        e.mem.set_u32(record, 0);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_9ae0, crate::shader::projection::append(e, crate::word_as(first), crate::word_as(second), crate::word_as(third), crate::word_as(record), crate::word_as(points), crate::word_as(words), crate::word_as(count & 0xffff)); words first, second, third, record, points, words, count & 0xffff);
        let held = e.mem.u32(record + 4);
        if held != 0 {
            e.vcall(held, 0, &args![1u32]);
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_c490, billboard_data(Ptr, u8, u32)),
        entry!(0x0051_cba0,build_distant_tree(Ptr,u8)->u32),
        entry!(0x0051_d020, set_billboard_bits(Ptr, u16, u16, u16)),
        entry!(0x0051_d2c0,queue_record(Ptr,u32,u32,u32,u32,u32,u32,u32)->Ptr),
        entry!(
            0x0051_d440,
            create_distant_tree(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
    ]
}
