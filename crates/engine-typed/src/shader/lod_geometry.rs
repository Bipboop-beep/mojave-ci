//! BSShader: lod geometry.
use super::FAMILY;
use engine_core::prelude::*;

const SHADER_MODEL: u32 = 0x011f_91c0;

const BS_STREAM_VTABLE: u32 = 0x0101_6904;

const RTTI_STRIPS: u32 = 0x011f_4a20;

const RTTI_SHAPE_DATA: u32 = 0x011f_4a88;

const RTTI_STRIPS_DATA: u32 = 0x011f_4a70;

const RTTI_MARKED_ROOT: u32 = 0x011f_4aa0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const COLOR_CONSTRUCT: u32 = 0x004a_7800;

const ALPHA_PROPERTY_VTABLE: u32 = 0x0101_62dc;

const ALPHA_DEFAULT_FLAGS: u16 = 0xec;

const CACHED_BASE_VTABLE: u32 = 0x0101_dce4;

const OBJECT_COUNT: u32 = 0x011f_4400;

const CACHED_VTABLE: u32 = 0x010a_dbc8;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const MISSING_FORMAT: u32 = 0x010a_dbd0;

const FRAME_SIZE: u32 = 0x730;
use super::bs_shader::release_reference as release;

fn assign(e: &mut Engine, field: u32, object: u32, null_checked: bool) {
    let old = e.mem.u32(field);
    if old == object {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(field, object);
    if !null_checked || object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

use super::effect_passes::allocate_array as allocate;

fn new_alpha_property(e: &mut Engine) -> u32 {
    let property = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1c)
    );
    if property == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c200,
        crate::nimain::object_net::construct(e, crate::word_as(property))
    );
    e.mem.set_u32(property, ALPHA_PROPERTY_VTABLE);
    e.mem.set_u16(property + 0x18, ALPHA_DEFAULT_FLAGS);
    e.mem.set_u8(property + 0x1a, 0);
    property
}

struct Copies {
    data: u32,
    strips: bool,
    copy_numbers: u32,
    vertex_count: u32,
    copies: u32,
    word: u16,
}

struct Source {
    vertices: u32,
    normals: u32,
    colors: u32,
    texture: u32,
}

fn cut(limit: u32, per_copy: u32) -> u32 {
    let most = 0xffff / per_copy;
    if limit & 0xffff >= most & 0xffff {
        most & 0xffff
    } else {
        limit
    }
}

fn copy_shape(e: &mut Engine, data: u32, limit: u32) -> Copies {
    let shape = if data == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(data), crate::word_as(RTTI_SHAPE_DATA))
        )
        .addr()
    };
    let source = Source {
        vertices: e.mem.u32(shape.wrapping_add(0x20)),
        normals: e.mem.u32(shape.wrapping_add(0x24)),
        colors: e.mem.u32(shape.wrapping_add(0x28)),
        texture: e.mem.u32(shape.wrapping_add(0x2c)),
    };
    let vertex_count = u32::from(e.mem.u16(shape.wrapping_add(8)));
    let list_length = e.mem.u32(shape.wrapping_add(0x44));
    let triangle_list = typed_call!(
        crate::scene::FAMILY,
        0x00a7_b850,
        crate::scene::helpers::tri_list(e, crate::word_as(shape))
    );
    let limit = cut(limit, vertex_count);
    let index_count = list_length & 0xffff;
    let limit = cut(limit, index_count);
    let copies = limit & 0xffff;
    let total = copies.wrapping_mul(vertex_count);
    let vertices = allocate(e, total, 0xc);
    let normals = allocate(e, total, 0xc);
    let block = allocate(e, total, 0x10);
    let colors = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                0x10,
                crate::word_as(total),
                crate::word_as(COLOR_CONSTRUCT)
            )
        );
        block
    } else {
        0
    };
    let texture = allocate(e, total, 8);
    let copy_numbers = allocate(e, total, 4);
    let indices = allocate(e, index_count.wrapping_mul(copies), 2);
    let mut written = 0u32;
    for copy in 0..copies {
        let first = copy.wrapping_mul(vertex_count);
        if vertex_count > 0 {
            let number = x87_store32(f64::from(copy));
            for k in 0..vertex_count {
                let at = first.wrapping_add(k);
                for w in 0..3u32 {
                    let v = e.mem.u32(source.vertices.wrapping_add(k * 0xc + 4 * w));
                    e.mem
                        .set_u32(vertices.wrapping_add(at.wrapping_mul(0xc) + 4 * w), v);
                }
                for w in 0..3u32 {
                    let v = e.mem.u32(source.normals.wrapping_add(k * 0xc + 4 * w));
                    e.mem
                        .set_u32(normals.wrapping_add(at.wrapping_mul(0xc) + 4 * w), v);
                }
                for w in 0..4u32 {
                    let v = e.mem.u32(source.colors.wrapping_add(k * 0x10 + 4 * w));
                    e.mem
                        .set_u32(colors.wrapping_add(at.wrapping_mul(0x10) + 4 * w), v);
                }
                for w in 0..2u32 {
                    let v = e.mem.u32(source.texture.wrapping_add(k * 8 + 4 * w));
                    e.mem
                        .set_u32(texture.wrapping_add(at.wrapping_mul(8) + 4 * w), v);
                }
                e.mem
                    .set_u32(copy_numbers.wrapping_add(at.wrapping_mul(4)), number);
            }
        }
        for j in 0..index_count {
            let index = e
                .mem
                .u16(triangle_list.wrapping_add(j * 2))
                .wrapping_add(u16::try_from(first & 0xffff).unwrap());
            e.mem
                .set_u16(indices.wrapping_add(written.wrapping_mul(2)), index);
            written = written.wrapping_add(1);
        }
    }
    let triangles = index_count / 3;
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x5c)
    );
    let made = if object == 0 {
        0
    } else {
        let active = copies.wrapping_mul(vertex_count);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_16a0,
            crate::nimain::tri_shape_dynamic_data::construct(
                e,
                crate::word_as(object),
                crate::word_as(active),
                crate::word_as(vertices),
                crate::word_as(normals),
                crate::word_as(colors),
                crate::word_as(texture),
                1,
                0,
                crate::word_as(triangles.wrapping_mul(copies)),
                crate::word_as(indices),
                crate::word_as(active),
                0
            )
        )
        .addr()
    };
    Copies {
        data: made,
        strips: false,
        copy_numbers,
        vertex_count,
        copies,
        word: u16::try_from(triangles & 0xffff).unwrap(),
    }
}

fn copy_strips(e: &mut Engine, data: u32, limit: u32) -> Copies {
    let strips = if data == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(data), crate::word_as(RTTI_STRIPS_DATA))
        )
        .addr()
    };
    let source = Source {
        vertices: e.mem.u32(strips.wrapping_add(0x20)),
        normals: e.mem.u32(strips.wrapping_add(0x24)),
        colors: e.mem.u32(strips.wrapping_add(0x28)),
        texture: e.mem.u32(strips.wrapping_add(0x2c)),
    };
    let vertex_count = u32::from(e.mem.u16(strips.wrapping_add(8)));
    let lengths = e.mem.u32(strips.wrapping_add(0x48));
    let strip_list = typed_call!(
        crate::draw::FAMILY,
        0x00a7_5f10,
        crate::draw::shapes::strip_lists(e, crate::word_as(strips))
    );
    let limit = cut(limit, vertex_count);
    let length = u32::from(e.mem.u16(lengths));
    let limit = cut(limit, length + 2 + (length & 1));
    let copies = limit & 0xffff;
    let total = copies.wrapping_mul(vertex_count);
    let vertices = allocate(e, total, 0xc);
    let normals = allocate(e, total, 0xc);
    let block = allocate(e, total, 0x10);
    let colors = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                0x10,
                crate::word_as(total),
                crate::word_as(COLOR_CONSTRUCT)
            )
        );
        block
    } else {
        0
    };
    let texture = allocate(e, total, 8);
    let copy_numbers = allocate(e, total, 4);
    let length = e.mem.u16(lengths);

    let stride = u32::from(length.wrapping_add(2 + (length & 1)));
    let index_total = copies
        .wrapping_sub(1)
        .wrapping_mul(stride)
        .wrapping_add(u32::from(length));
    let indices = allocate(e, index_total, 2);
    let mut written = 0u32;
    let last = copies.wrapping_sub(1);
    for copy in 0..copies {
        let first = copy.wrapping_mul(vertex_count);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(vertices.wrapping_add(first.wrapping_mul(0xc))),
                crate::word_as(source.vertices),
                crate::word_as(vertex_count * 0xc)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(normals.wrapping_add(first.wrapping_mul(0xc))),
                crate::word_as(source.normals),
                crate::word_as(vertex_count * 0xc)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(colors.wrapping_add(first.wrapping_mul(0x10))),
                crate::word_as(source.colors),
                crate::word_as(vertex_count * 0x10)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(texture.wrapping_add(first.wrapping_mul(8))),
                crate::word_as(source.texture),
                crate::word_as(vertex_count * 8)
            )
        );
        if vertex_count > 0 {
            let number = x87_store32(f64::from(copy));
            for k in 0..vertex_count {
                let at = first.wrapping_add(k);
                e.mem
                    .set_u32(copy_numbers.wrapping_add(at.wrapping_mul(4)), number);
            }
        }
        if e.mem.u16(lengths) != 0 {
            let shift = u16::try_from(copy.wrapping_mul(vertex_count) & 0xffff).unwrap();
            let mut j = 0u32;
            loop {
                let index = e
                    .mem
                    .u16(strip_list.wrapping_add(j * 2))
                    .wrapping_add(shift);
                e.mem
                    .set_u16(indices.wrapping_add(written.wrapping_mul(2)), index);
                j += 1;
                written = written.wrapping_add(1);
                if j >= u32::from(e.mem.u16(lengths)) {
                    break;
                }
            }
        }
        if copy < last {
            let length = u32::from(e.mem.u16(lengths));
            let this_shift = (copy & 0xffff).wrapping_mul(vertex_count);
            let tail = e
                .mem
                .u16(strip_list.wrapping_add(length * 2).wrapping_sub(2));
            e.mem.set_u16(
                indices.wrapping_add(written.wrapping_mul(2)),
                (u16::try_from(this_shift & 0xffff).unwrap()).wrapping_add(tail),
            );
            written = written.wrapping_add(1);
            let next_shift =
                u16::try_from(((copy & 0xffff) + 1).wrapping_mul(vertex_count) & 0xffff).unwrap();
            let head = e.mem.u16(strip_list).wrapping_add(next_shift);
            e.mem
                .set_u16(indices.wrapping_add(written.wrapping_mul(2)), head);
            written = written.wrapping_add(1);
            if e.mem.u16(lengths) & 1 == 1 {
                let head = e.mem.u16(strip_list).wrapping_add(next_shift);
                e.mem
                    .set_u16(indices.wrapping_add(written.wrapping_mul(2)), head);
                written = written.wrapping_add(1);
            }
        }
    }
    let strip_lengths = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 2u32]).u32();
    e.mem
        .set_u16(strip_lengths, u16::try_from(written & 0xffff).unwrap());
    let length = e.mem.u16(lengths);
    let word = if length & 1 == 1 {
        length.wrapping_add(3)
    } else {
        length.wrapping_add(2)
    };
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x54)
    );
    let made = if object == 0 {
        0
    } else {
        let active = copies.wrapping_mul(vertex_count);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a9_2340,
            crate::dispatch::unplaced_b_g2::tri_strips_dynamic_data_construct(
                e,
                crate::word_as(object),
                active,
                vertices,
                normals,
                colors,
                texture,
                1u32,
                0u32,
                written.wrapping_sub(2),
                1u32,
                strip_lengths,
                indices,
                crate::word_as(active),
                0u16,
            ); words object, active, vertices, normals, colors, texture,
                1u32, 0u32, written.wrapping_sub(2), 1u32, strip_lengths, indices, active, 0u32)
        .addr()
    };
    Copies {
        data: made,
        strips: true,
        copy_numbers,
        vertex_count,
        copies,
        word,
    }
}

fn make_cached(
    e: &mut Engine,
    request: u32,
    geometry: u32,
    copies: &Copies,
    held_slot: u32,
    bound_copy: u32,
) -> u32 {
    let mut clone = 0u32;
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(3u32)
        )
    ) != 0
    {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(geometry),
                crate::word_as(3u32)
            )
        );
        if e.mem.u32(property.wrapping_add(0x1c)) == 0xb {
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(3u32)
                )
            );
            if property != 0 {
                let made = e.vcall(property, 0xf4, &args![0u32, 0u32]).u32();
                if made != 0 {
                    clone = made;
                    e.call(INTERLOCKED_INCREMENT, &args![made.wrapping_add(4)]);
                }
            }
        }
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b230,
        crate::nimain::av_object::remove_property_discard(
            e,
            crate::word_as(geometry),
            crate::word_as(0u32)
        )
    );
    let first_alpha = new_alpha_property(e);
    let flags = e.mem.u16(first_alpha.wrapping_add(0x18)) & 0xf3ff | 0x1201;
    e.mem.set_u8(first_alpha.wrapping_add(0x1a), 0);
    e.mem.set_u16(first_alpha.wrapping_add(0x18), flags);
    let second_alpha = new_alpha_property(e);
    let flags = e.mem.u16(second_alpha.wrapping_add(0x18)) & 0xf3fe | 0x1200;
    e.mem.set_u16(second_alpha.wrapping_add(0x18), flags);
    e.mem.set_u8(second_alpha.wrapping_add(0x1a), 0);
    let texturing = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(4u32)
        )
    );
    let bound = e.mem.u32(geometry.wrapping_add(0xb8));
    for k in 0..4u32 {
        let v = e.mem.u32(bound.wrapping_add(0x10 + 4 * k));
        e.mem.set_u32(bound_copy + 4 * k, v);
    }
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x34)
    );
    let mut cached = 0u32;
    if object != 0 {
        e.mem.set_u32(object, CACHED_BASE_VTABLE);
        e.mem.set_u32(object + 4, 0);
        e.call(INTERLOCKED_INCREMENT, &args![OBJECT_COUNT]);
        e.mem.set_u32(object, CACHED_VTABLE);
        for field in [0x8u32, 0x18, 0x1c, 0x20, 0x24] {
            e.mem.set_u32(object + field, 0);
        }
        cached = object;
    }
    assign(e, held_slot, cached, true);
    let held = e.mem.u32(held_slot);
    e.mem
        .set_u8(held.wrapping_add(0xc), u8::from(copies.strips));
    assign(e, held.wrapping_add(8), copies.data, true);
    e.mem.set_u32(held.wrapping_add(0x10), copies.copy_numbers);
    e.mem.set_u32(held.wrapping_add(0x14), copies.vertex_count);
    assign(e, held.wrapping_add(0x18), clone, true);
    assign(e, held.wrapping_add(0x20), second_alpha, false);
    assign(e, held.wrapping_add(0x1c), first_alpha, false);
    assign(e, held.wrapping_add(0x24), texturing, true);
    let radius = x87_store32(x87_load32(e.mem.u32(bound_copy + 0xc)));
    e.mem.set_u32(held.wrapping_add(0x28), radius);
    e.mem.set_u32(held.wrapping_add(0x2c), copies.copies);
    e.mem.set_u16(held.wrapping_add(0x32), copies.word);
    e.mem.set_u8(held.wrapping_add(0x30), 0);
    let root = e.mem.u32(request + 4);
    if root != 0 {
        let mut rtti = e.vcall(root, 8, &args![]).u32();
        let mut marked = false;
        while rtti != 0 {
            if rtti == RTTI_MARKED_ROOT {
                marked = true;
                break;
            }
            rtti = e.mem.u32(rtti + 4);
        }
        if marked {
            e.mem.set_u8(held.wrapping_add(0x30), 1);
        }
    }

    e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_add(4)]);
    let key = e.mem.u32(request + 8);
    let cache = typed_call!(FAMILY, 0x00b5_8670, crate::shader::distant::shared_map(e));
    typed_call!(
        FAMILY,
        0x00b5_82b0,
        crate::shader::distant::set_shared(
            e,
            crate::word_as(cache),
            crate::word_as(key),
            crate::word_as(held)
        )
    );
    if clone != 0 {
        release(e, clone);
    }
    held
}
// Typed from 00b587c0
pub fn cached_geometry(e: &mut Engine, request: Ptr) -> u32 {
    let request = request.addr();
    if e.mem.u32(SHADER_MODEL) == 0 {
        return 0;
    }
    e.with_stack(FRAME_SIZE, |e, frame| {

        let at = |offset: u32| frame.addr() + FRAME_SIZE + 0xc - offset;
        let stream = at(0x6a4);
        let held_slot = at(0x6f0);
        let text = at(0xd8);
        typed_call!( crate::nimain::FAMILY, 0x00a6_6150, crate::nimain::stream::construct(e, Ptr::new(stream)));
        e.mem.set_u32(stream, BS_STREAM_VTABLE);
        e.mem.set_u32(at(0xdc), 0);
        e.mem.set_u32(at(0xe0), 0);
        let key = e.mem.u32(request + 8);
        if key == 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0043_d090, crate::cell_refs::operations::bs_stream_destructor(e, crate::word_as(stream)));
            return 0;
        }
        e.mem.set_u32(held_slot, 0);
        let cache = typed_call!(FAMILY, 0x00b5_8670, crate::shader::distant::shared_map(e));
        let found = typed_call!(FAMILY, 0x00e9_2760, crate::shader::d3d_shader_factory::pointer_map_get_at_ref(e, crate::word_as(cache), crate::word_as(key), crate::word_as(held_slot)); registers cache, key, held_slot).u8();
        let mut result = e.mem.u32(held_slot);
        if found == 0 {
            if e.mem.u32(request + 4) == 0 {
                let name = e.mem.u32(request);
                if name != 0 {
                    let loaded = typed_call!(crate::nimain::FAMILY, 0x00c3_a8a0, crate::nimain::bs_stream::load(e, crate::word_as(stream), crate::word_as(name), 0));
                    if loaded != 0 {
                        let top = e.mem.u32(e.mem.u32(at(0x484)));
                        if top != 0 {
                            let root = e.vcall(top, 0xc, &args![]).u32();
                            e.mem.set_u32(request + 4, root);
                        }
                    }
                }
            }
            let root = e.mem.u32(request + 4);
            result = e.mem.u32(held_slot);
            if root != 0 {
                let mut geometry = 0u32;
                let kind = loop {
                    if root == 0 {
                        if geometry != 0 {
                            break typed_call!(crate::dispatch::FAMILY, 0x0065_3290, crate::dispatch::scene::cast(e, crate::word_as(geometry), crate::word_as(RTTI_STRIPS))).addr();
                        }
                        break 0;
                    }
                    let mut index = 0u32;
                    if e.mem.u16(root + 0xa6) != 0 {
                        loop {
                            let children = e.mem.u32(root + 0xa0);
                            let child = e.mem.u32(children.wrapping_add(index * 4));
                            if child != 0 {
                                geometry = e.vcall(child, 0x18, &args![]).u32();
                                if geometry != 0 {
                                    break;
                                }
                            }
                            index += 1;
                            if index >= u32::from(e.mem.u16(root + 0xa6)) {
                                break;
                            }
                        }
                    }
                    if geometry != 0 {
                        break typed_call!(crate::dispatch::FAMILY, 0x0065_3290, crate::dispatch::scene::cast(e, crate::word_as(geometry), crate::word_as(RTTI_STRIPS))).addr();
                    }
                };
                let data = e.mem.u32(geometry.wrapping_add(0xb8));
                let limit = if (e.mem.i32(SHADER_MODEL)) < 2 {
                    0x50
                } else {
                    0xe4
                };
                let copies = if kind == 0 {
                    copy_shape(e, data, limit)
                } else {
                    copy_strips(e, data, limit)
                };
                result = make_cached(e, request, geometry, &copies, held_slot, at(0x6b4));
            }
        }
        if result == 0 {
            let name = e.mem.u32(request);
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![text, 0xc8u32, MISSING_FORMAT, name]); words text, 0xc8u32, MISSING_FORMAT, name);
        }
        if result != 0 {
            release(e, result);
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0043_d090, crate::cell_refs::operations::bs_stream_destructor(e, crate::word_as(stream)));
        result
    })
}
