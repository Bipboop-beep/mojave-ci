//! BSShader: pass storage.
use super::FAMILY;
use engine_core::prelude::*;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

const ELEMENT_COUNT: u32 = 0x011f_9ef4;

const COUNTER: u32 = 0x011f_9ef8;

const INSTANCING_LEVEL: u32 = 0x011f_91c0;

const BACKGROUND_LOADING: u32 = 0x011a_d86c;

const LOADER_OWNER: u32 = 0x0120_2d98;

const ENTRY_HOOK: u32 = 0x011f_91e8;

const AV_OBJECT_RTTI: u32 = 0x011f_4280;

const BILLBOARD_NODE_RTTI: u32 = 0x011f_4aa0;

const COLOR_CONSTRUCT: u32 = 0x004a_7800;

const ALPHA_PROPERTY_VTABLE: u32 = 0x0101_62dc;

const SOURCE_FRAME: u32 = 0x790;

const FRAME_ENTRY: u32 = 0x24;

const FRAME_TEXTURE: u32 = 0x28;

const FRAME_TEMPORARY: u32 = 0x38;

const FRAME_OBJECT: u32 = 0x50;

const FRAME_STREAM: u32 = 0xbc;

const FRAME_PATH: u32 = 0x68c;

const RAND_SPAN: u32 = 0x010a_dfa0;

const HALF: u32 = 0x0101_1588;

const RAND_MAX: u32 = 0x0102_9790;

const HUNDRED: u32 = 0x0101_7a40;

const ZERO: u32 = 0x0101_2060;

const SCALE_LIMIT: u32 = 0x0106_682c;
use super::bs_shader::release_reference;

fn array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size)
}
fn low_word(value: u32) -> u16 {
    u16::try_from(value & 0xffff).unwrap()
}

fn allocate(e: &mut Engine, bytes: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32()
}

fn limit_instances(instances: u32, per_instance: u32) -> u32 {
    let limit = u32::from_ne_bytes(
        (0xffff_i32 / i32::from_ne_bytes(per_instance.to_ne_bytes())).to_ne_bytes(),
    ) & 0xffff;
    if (low_word(instances)) < low_word(limit) {
        instances
    } else {
        limit
    }
}

fn assign_counted(e: &mut Engine, member: u32, new: u32, checked: bool) {
    let old = e.mem.u32(member);
    if old == new {
        return;
    }
    if old != 0 {
        release_reference(e, old);
    }
    e.mem.set_u32(member, new);
    if new != 0 || !checked {
        e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
    }
}

fn start_loader(e: &mut Engine, entry: u32, descriptor: u32) {
    let block = allocate(e, 0x600);
    let loader = if block == 0 {
        0
    } else {
        let key = e.mem.u32(descriptor);
        typed_call!(
            FAMILY,
            0x00b6_0640,
            crate::shader::grass::new_loader(e, crate::word_as(block), crate::word_as(key))
        )
        .addr()
    };
    typed_call!(
        FAMILY,
        0x00b6_0280,
        crate::shader::grass::assign_loader(
            e,
            crate::word_as(entry + 0x24),
            crate::word_as(loader)
        )
    );
    let owner = e.mem.u32(LOADER_OWNER);
    let loader = e.mem.u32(entry + 0x24);
    e.vcall(owner, 0x48, &args![loader]);
}

fn find_geometry(e: &mut Engine, root: u32) -> u32 {
    let mut found = 0u32;
    loop {
        if root == 0 {
            return found;
        }
        let mut index = 0u32;
        if 0 < e.mem.u16(root + 0xa6) {
            loop {
                let children = e.mem.u32(root + 0xa0);
                let child = e.mem.u32(children.wrapping_add(4 * index));
                if child != 0 {
                    found = e.vcall(child, 0x18, &[]).u32();
                    if found != 0 {
                        return found;
                    }
                }
                index = index.wrapping_add(1);
                if index >= u32::from(e.mem.u16(root + 0xa6)) {
                    break;
                }
            }
        }
        if found != 0 {
            return found;
        }
    }
}

struct Instanced {
    data: u32,
    instance_numbers: u32,
    vertices: u32,
    instances: u32,
    count: u32,
    strips: u8,
}

struct Arrays {
    positions: u32,
    normals: u32,
    colors: u32,
    uvs: u32,
    numbers: u32,
}

fn allocate_arrays(e: &mut Engine, count: u32) -> Arrays {
    let positions = allocate(e, array_bytes(count, 0xc));
    let normals = allocate(e, array_bytes(count, 0xc));
    let block = allocate(e, array_bytes(count, 0x10));
    let colors = if block == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                0x10,
                crate::word_as(count),
                crate::word_as(COLOR_CONSTRUCT)
            )
        );
        block
    };
    let uvs = allocate(e, array_bytes(count, 8));
    let numbers = allocate(e, array_bytes(count, 4));
    Arrays {
        positions,
        normals,
        colors,
        uvs,
        numbers,
    }
}

fn copy_words(e: &mut Engine, destination: u32, source: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}

fn build_shape(e: &mut Engine, geometry: u32, instances: u32) -> Instanced {
    let data = e.mem.u32(geometry + 0xb8);
    let vertices = u32::from(e.mem.u16(data + 8));
    let source_vertices = e.mem.u32(data + 0x20);
    let index_total = e.mem.u32(data + 0x44);
    let triangles = typed_call!(
        crate::scene::FAMILY,
        0x00a7_b850,
        crate::scene::helpers::tri_list(e, crate::word_as(data))
    );
    let instances = limit_instances(instances, vertices);
    let indices = index_total & 0xffff;
    let instances = limit_instances(instances, indices) & 0xffff;
    let count = instances.wrapping_mul(vertices);
    let arrays = allocate_arrays(e, count);
    let index_buffer = allocate(e, array_bytes(indices.wrapping_mul(instances), 2));
    let source_colors = e.mem.u32(data + 0x28);
    let source_uvs = e.mem.u32(data + 0x2c);
    let source_normals = e.mem.u32(data + 0x24);
    let mut written = 0u32;
    let mut base = 0u32;
    if (i32::from_ne_bytes(instances.to_ne_bytes())) > 0 {
        let mut instance = 0u32;
        let mut at = 0u32;
        loop {
            if (i32::from_ne_bytes(vertices.to_ne_bytes())) > 0 {
                let number = x87_store32(f64::from(i32::from_ne_bytes(instance.to_ne_bytes())));
                for vertex in 0..vertices {
                    let slot = at + vertex;
                    copy_words(
                        e,
                        arrays.positions + 0xc * slot,
                        source_vertices + 0xc * vertex,
                        3,
                    );
                    copy_words(
                        e,
                        arrays.normals + 0xc * slot,
                        source_normals + 0xc * vertex,
                        3,
                    );
                    copy_words(
                        e,
                        arrays.colors + 0x10 * slot,
                        source_colors + 0x10 * vertex,
                        4,
                    );
                    copy_words(e, arrays.uvs + 8 * slot, source_uvs + 8 * vertex, 2);
                    e.mem.set_u32(arrays.numbers + 4 * slot, number);
                }
            }
            let mut index = 0u32;
            while (i32::from_ne_bytes(index.to_ne_bytes()))
                < i32::from_ne_bytes(indices.to_ne_bytes())
            {
                let value = e
                    .mem
                    .u16(triangles + 2 * index)
                    .wrapping_add(low_word(base));
                e.mem.set_u16(index_buffer + 2 * written, value);
                index += 1;
                written += 1;
            }
            at = at.wrapping_add(vertices);
            instance = instance.wrapping_add(1);
            base = base.wrapping_add(vertices);
            if (i32::from_ne_bytes(instance.to_ne_bytes()))
                >= i32::from_ne_bytes(instances.to_ne_bytes())
            {
                break;
            }
        }
    }
    let triangle_count =
        u32::from_ne_bytes((i32::from_ne_bytes(indices.to_ne_bytes()) / 3).to_ne_bytes());
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x5c)
    );
    let shape = if block == 0 {
        0
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_16a0,
            crate::nimain::tri_shape_dynamic_data::construct(
                e,
                crate::word_as(block),
                crate::word_as(count),
                crate::word_as(arrays.positions),
                crate::word_as(arrays.normals),
                crate::word_as(arrays.colors),
                crate::word_as(arrays.uvs),
                1,
                0,
                crate::word_as(triangle_count.wrapping_mul(instances)),
                crate::word_as(index_buffer),
                crate::word_as(count),
                0
            )
        )
        .addr()
    };
    Instanced {
        data: shape,
        instance_numbers: arrays.numbers,
        vertices,
        instances,
        count: triangle_count & 0xffff,
        strips: 0,
    }
}

fn build_strips(e: &mut Engine, geometry: u32, instances: u32) -> Instanced {
    let data = e.mem.u32(geometry + 0xb8);
    let vertices = u32::from(e.mem.u16(data + 8));
    let lengths = e.mem.u32(data + 0x48);
    let source_vertices = e.mem.u32(data + 0x20);
    let strip = typed_call!(
        crate::draw::FAMILY,
        0x00a7_5f10,
        crate::draw::shapes::strip_lists(e, crate::word_as(data))
    );
    let instances = limit_instances(instances, vertices);
    let length = u32::from(e.mem.u16(lengths));

    let span = length + 2 + u32::from(length & 1 != 0);
    let instances = limit_instances(instances, span) & 0xffff;
    let count = instances.wrapping_mul(vertices);
    let arrays = allocate_arrays(e, count);
    let length = e.mem.u16(lengths);
    let stride = u32::from((u16::from(length & 1 != 0) + 2).wrapping_add(length));
    let index_count = instances
        .wrapping_sub(1)
        .wrapping_mul(stride)
        .wrapping_add(u32::from(length));
    let index_buffer = allocate(e, array_bytes(index_count, 2));
    let source_normals = e.mem.u32(data + 0x24);
    let source_colors = e.mem.u32(data + 0x28);
    let source_uvs = e.mem.u32(data + 0x2c);
    let mut written = 0u32;
    if (i32::from_ne_bytes(instances.to_ne_bytes())) > 0 {
        let last = instances - 1;
        let mut instance = 0u32;
        let mut at = 0u32;
        loop {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(
                    e,
                    crate::word_as(arrays.positions + 0xc * at),
                    crate::word_as(source_vertices),
                    crate::word_as(0xc * vertices)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(
                    e,
                    crate::word_as(arrays.normals + 0xc * at),
                    crate::word_as(source_normals),
                    crate::word_as(0xc * vertices)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(
                    e,
                    crate::word_as(arrays.colors + 0x10 * at),
                    crate::word_as(source_colors),
                    crate::word_as(0x10 * vertices)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(
                    e,
                    crate::word_as(arrays.uvs + 8 * at),
                    crate::word_as(source_uvs),
                    crate::word_as(8 * vertices)
                )
            );
            if (i32::from_ne_bytes(vertices.to_ne_bytes())) > 0 {
                let number = x87_store32(f64::from(i32::from_ne_bytes(instance.to_ne_bytes())));
                for vertex in 0..vertices {
                    e.mem.set_u32(arrays.numbers + 4 * (at + vertex), number);
                }
            }
            if 0 < e.mem.u16(lengths) {
                let first = low_word(instance.wrapping_mul(vertices));
                let mut index = 0u32;
                loop {
                    let value = e.mem.u16(strip + 2 * index).wrapping_add(first);
                    e.mem.set_u16(index_buffer + 2 * written, value);
                    index += 1;
                    written += 1;
                    if (i32::from_ne_bytes(index.to_ne_bytes())) >= i32::from(e.mem.u16(lengths)) {
                        break;
                    }
                }
            }
            if (i32::from_ne_bytes(instance.to_ne_bytes())) < i32::from_ne_bytes(last.to_ne_bytes())
            {
                let length = u32::from(e.mem.u16(lengths));
                let here = low_word((instance & 0xffff).wrapping_mul(vertices));
                let closing =
                    here.wrapping_add(e.mem.u16(strip.wrapping_add(2 * length).wrapping_sub(2)));
                written += 1;
                e.mem.set_u16(index_buffer + 2 * written - 2, closing);
                let next = low_word(((instance & 0xffff) + 1).wrapping_mul(vertices));
                let opening = e.mem.u16(strip).wrapping_add(next);
                e.mem.set_u16(index_buffer + 2 * written, opening);
                written += 1;

                if e.mem.u16(lengths) & 1 == 1 {
                    let again = e.mem.u16(strip).wrapping_add(next);
                    e.mem.set_u16(index_buffer + 2 * written, again);
                    written += 1;
                }
            }
            at = at.wrapping_add(vertices);
            instance = instance.wrapping_add(1);
            if (i32::from_ne_bytes(instance.to_ne_bytes()))
                >= i32::from_ne_bytes(instances.to_ne_bytes())
            {
                break;
            }
        }
    }
    let total = allocate(e, 2);
    e.mem.set_u16(total, low_word(written));
    let length = e.mem.u16(lengths);

    let joined = if length & 1 == 1 {
        length.wrapping_add(3)
    } else {
        length.wrapping_add(2)
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x54)
    );
    let strips = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a9_2340,
            crate::dispatch::unplaced_b_g2::tri_strips_dynamic_data_construct(
                e,
                crate::word_as(block),
                count,
                arrays.positions,
                arrays.normals,
                arrays.colors,
                arrays.uvs,
                1u32,
                0u32,
                written.wrapping_sub(2),
                1u32,
                total,
                index_buffer,
                crate::word_as(count),
                0u16,
            ); words block, count, arrays.positions, arrays.normals, arrays.colors, arrays.uvs,
                1u32, 0u32, written.wrapping_sub(2), 1u32, total, index_buffer, count, 0u32)
        .addr()
    };
    Instanced {
        data: strips,
        instance_numbers: arrays.numbers,
        vertices,
        instances,
        count: u32::from(joined),
        strips: 1,
    }
}

fn new_alpha_property(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1c)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c200,
        crate::nimain::object_net::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, ALPHA_PROPERTY_VTABLE);
    e.mem.set_u16(block + 0x18, 0xec);
    e.mem.set_u8(block + 0x1a, 0);
    block
}

fn finish_entry(
    e: &mut Engine,
    frame: u32,
    entry: u32,
    geometry: u32,
    root: u32,
    built: &Instanced,
    descriptor: u32,
) -> u32 {
    let texture_slot = frame + FRAME_TEXTURE;
    e.mem.set_u32(texture_slot, 0);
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
        if e.mem.u32(property + 0x1c) == 4 {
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
                let texture = e.vcall(property, 0xb4, &[]).u32();
                if texture != 0 {
                    e.mem.set_u32(texture_slot, texture);
                    e.call(INTERLOCKED_INCREMENT, &args![texture + 4]);
                }
            }
        }
    }
    let found = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(0u32)
        )
    );
    let mut reference = 0u8;
    let alpha = if found != 0 {
        reference = e.mem.u8(found + 0x1a);
        found
    } else {
        new_alpha_property(e)
    };
    e.mem.set_u8(alpha + 0x1a, reference);
    let flags = (e.mem.u16(alpha + 0x18) & 0xf3ff) | 0x1201;
    e.mem.set_u16(alpha + 0x18, flags);
    let second = new_alpha_property(e);
    e.mem.set_u8(second + 0x1a, reference);
    let flags = (e.mem.u16(second + 0x18) & 0xf3fe) | 0x1200;
    e.mem.set_u16(second + 0x18, flags);
    let material = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(4u32)
        )
    );
    let data = e.mem.u32(geometry + 0xb8);
    let radius = e.mem.u32(data + 0x1c);
    e.mem.set_u8(entry + 0x30, built.strips);
    assign_counted(e, entry + 8, built.data, true);
    e.mem.set_u32(entry + 0xc, built.instance_numbers);
    e.mem.set_u32(entry + 0x10, built.vertices);
    let texture = e.mem.u32(texture_slot);
    assign_counted(e, entry + 0x14, texture, true);
    assign_counted(e, entry + 0x1c, second, false);
    assign_counted(e, entry + 0x18, alpha, false);
    assign_counted(e, entry + 0x20, material, true);
    e.mem.set_u32(entry + 0x28, x87_quiet_bits(radius));
    e.mem.set_u32(entry + 0x2c, built.instances);
    e.mem.set_u16(entry + 0x34, low_word(built.count));
    e.mem.set_u8(entry + 0x31, 0);
    if root != 0 {
        let mut rtti = e.vcall(root, 8, &[]).u32();
        let mut billboard = false;
        while rtti != 0 {
            if rtti == BILLBOARD_NODE_RTTI {
                billboard = true;
                break;
            }
            rtti = e.mem.u32(rtti + 4);
        }
        if billboard && root != 0 {
            e.mem.set_u8(entry + 0x31, 1);
        }
    }
    let hook = e.mem.u32(ENTRY_HOOK);
    let key = e.mem.u32(descriptor);
    if hook != 0 {
        e.call(hook, &args![key]);
    }
    let texture = e.mem.u32(texture_slot);
    if texture != 0 {
        release_reference(e, texture);
    }
    let object = e.mem.u32(frame + FRAME_OBJECT);
    release_reference(e, object);
    release_reference(e, entry);
    entry
}

fn source_failed(e: &mut Engine, frame: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(frame + FRAME_OBJECT))
    );
    typed_call!(
        FAMILY,
        0x00b6_6f20,
        crate::shader::lighting_textures::destroy_pointer(e, crate::word_as(frame + FRAME_ENTRY))
    );
    0
}

fn source_in_frame(e: &mut Engine, frame: u32, descriptor: u32, key: u32) -> u32 {
    let entry_slot = frame + FRAME_ENTRY;
    let object_slot = frame + FRAME_OBJECT;
    e.mem.set_u32(entry_slot, 0);
    let map = typed_call!(FAMILY, 0x00b6_1890, crate::shader::grass::names(e));
    let found = typed_call!(FAMILY, 0x00e9_2760, crate::shader::d3d_shader_factory::pointer_map_get_at_ref(e, crate::word_as(map), crate::word_as(key), crate::word_as(entry_slot)); registers map, key, entry_slot).u8() != 0;
    let entry = if found {
        e.mem.u32(entry_slot)
    } else {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x38)
        );
        let made = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00b6_0b10,
                crate::shader::grass::new_entry(e, crate::word_as(block))
            )
            .addr()
        };
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                crate::word_as(entry_slot),
                crate::word_as(made)
            )
        );
        let entry = e.mem.u32(entry_slot);
        e.mem.set_u8(entry + 0x32, 1);
        let loader = e.mem.u32(entry + 0x24);
        if loader != 0 {
            let left = e.call(INTERLOCKED_DECREMENT, &args![loader + 8]).u32();
            if left == 0 && loader != 0 {
                e.vcall(loader, 0, &args![1u32]);
            }
            e.mem.set_u32(entry + 0x24, 0);
        }

        e.call(INTERLOCKED_INCREMENT, &args![entry + 4]);
        let key = e.mem.u32(descriptor);
        let map = typed_call!(FAMILY, 0x00b6_1890, crate::shader::grass::names(e));
        typed_call!(
            FAMILY,
            0x00b6_1010,
            crate::shader::grass::set_entry(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(entry)
            )
        );
        if e.mem.u8(BACKGROUND_LOADING) != 0 {
            start_loader(e, entry, descriptor);
            typed_call!(
                FAMILY,
                0x00b6_6f20,
                crate::shader::lighting_textures::destroy_pointer(e, crate::word_as(entry_slot))
            );
            return 0;
        }
        entry
    };
    if e.mem.u8(entry + 0x32) == 0 {
        release_reference(e, entry);
        return entry;
    }
    e.mem.set_u32(object_slot, 0);
    let entry = e.mem.u32(entry_slot);
    if e.mem.u8(BACKGROUND_LOADING) != 0 && e.mem.u32(entry + 0x24) == 0 {
        start_loader(e, entry, descriptor);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(object_slot))
        );
        typed_call!(
            FAMILY,
            0x00b6_6f20,
            crate::shader::lighting_textures::destroy_pointer(e, crate::word_as(entry_slot))
        );
        return 0;
    }
    let loader = e.mem.u32(entry + 0x24);
    if loader != 0 {
        if (e.mem.i32(loader + 0xc)) < 4 {
            return source_failed(e, frame);
        }
        let temporary = frame + FRAME_TEMPORARY;
        let first = typed_call!(
            FAMILY,
            0x00b6_0750,
            crate::shader::grass::first_object(
                e,
                crate::word_as(loader),
                crate::word_as(temporary)
            )
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(e, crate::word_as(object_slot), crate::word_as(first))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(temporary))
        );
        typed_call!(
            FAMILY,
            0x00b6_0280,
            crate::shader::grass::assign_loader(e, crate::word_as(entry + 0x24), 0)
        );
    } else {
        let path = frame + FRAME_PATH;
        let stream = frame + FRAME_STREAM;
        let key = e.mem.u32(descriptor);
        typed_call!(
            crate::archives::FAMILY,
            0x00af_4250,
            crate::archives::paths::model_path(e, crate::word_as(key), crate::word_as(path), 0x104)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_cfd0,
            crate::cell_refs::methods::ni_stream_construct(e, crate::word_as(stream))
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00c3_a8a0,
            crate::nimain::bs_stream::load(e, crate::word_as(stream), crate::word_as(path), 0)
        );
        if e.mem.u32(stream + 0x228) != 0 {
            let objects = e.mem.u32(stream + 0x220);
            let first = e.mem.u32(objects);
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(object_slot),
                    crate::word_as(first)
                )
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d090,
            crate::cell_refs::operations::bs_stream_destructor(e, crate::word_as(stream))
        );
    }
    let object = e.mem.u32(object_slot);
    if object == 0 {
        return source_failed(e, frame);
    }
    e.mem.set_u8(entry + 0x32, 0);
    let cast = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(object), crate::word_as(AV_OBJECT_RTTI))
    )
    .addr();
    let root = e.vcall(cast, 0xc, &[]).u32();
    let geometry = find_geometry(e, root);
    let strips = e.vcall(geometry, 0x20, &[]).u32() != 0;
    let instances = if (e.mem.i32(INSTANCING_LEVEL)) < 2 {
        0x50
    } else {
        0xe4
    };
    let built = if strips {
        build_strips(e, geometry, instances)
    } else {
        build_shape(e, geometry, instances)
    };
    finish_entry(e, frame, entry, geometry, root, &built, descriptor)
}
// Typed from 00b61980
pub fn find(e: &mut Engine, descriptor: u32) -> u32 {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_ALLOCATION_CONTEXT);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 0x1c);
    let answer = if e.mem.u32(INSTANCING_LEVEL) == 0 || e.mem.u32(descriptor) == 0 {
        0
    } else {
        let key = e.mem.u32(descriptor);
        e.with_stack(SOURCE_FRAME, |e, frame| {
            source_in_frame(e, frame.addr(), descriptor, key)
        })
    };
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
    answer
}

// Typed from 00b62bd0
pub fn allocate_group(
    e: &mut Engine,
    descriptor: u32,
    first: u32,
    second: u32,
    element: u32,
    owner: u32,
) -> u32 {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_ALLOCATION_CONTEXT);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 0x1c);
    e.mem.set_u32(element, 0);
    let source = typed_call!(FAMILY, 0x00b6_1980, find(e, descriptor));
    if source == 0 {
        e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
        return 0;
    }
    let found = e.with_stack(4, |e, slot| {
        let key = e.mem.u32(descriptor + 4);
        let map = typed_call!(FAMILY, 0x00b6_1170, crate::shader::grass::groups(e));
        if typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(slot)
            )
        ) {
            return e.mem.u32(slot.addr());
        }
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
            .u32();
        e.mem.set_u32(slot.addr(), block);
        let record = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00b6_17f0,
                crate::shader::grass::new_record(e, crate::word_as(block))
            )
            .addr()
        };
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                crate::word_as(record + 0x2c),
                crate::word_as(source)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, crate::word_as(record), crate::word_as(descriptor), 0x20)
        );
        let key = e.mem.u32(descriptor + 4);
        let map = typed_call!(FAMILY, 0x00b6_1170, crate::shader::grass::groups(e));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b5_7ea0,
            crate::dispatch::object_callbacks::set_at_initialize_slot(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(record)
            )
        );
        record
    });
    let list = found + 0x20;
    let mut item = e.mem.u32(found + 0x20);
    let mut current = e.mem.u32(element);
    let mut make = false;
    if current == 0 {
        while item != 0 {
            let candidate = e.mem.u32(item + 8);
            item = e.mem.u32(item);
            if e.mem.u16(candidate + 0x12) != e.mem.u16(candidate + 0x10)
                && first == e.mem.u32(candidate + 0x3c)
                && second == e.mem.u32(candidate + 0x40)
            {
                e.mem.set_u32(element, candidate);
                break;
            }
        }
        current = e.mem.u32(element);
        if current == 0 {
            make = true;
        }
    }
    if !make {
        let room = e
            .mem
            .u16(current + 0x10)
            .wrapping_sub(e.mem.u16(current + 0x12));
        if room == 0 {
            if current != 0 {
                typed_call!(
                    FAMILY,
                    0x00bd_8f90,
                    crate::shader::cube_entries::destroy(e, crate::word_as(current))
                );
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, current]);
            }
            make = true;
        }
    }
    if make {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x48u32])
            .u32();
        let made = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00bd_8ae0, crate::shader::cube_entries::construct(e, crate::word_as(block), crate::word_as(source), crate::word_as(first), crate::word_as(second), crate::word_as(0u32)); words block, source, first, second, 0u32).addr()
        };
        e.mem.set_u32(element, made);
        let count = e.global::<u32>(ELEMENT_COUNT);
        e.set_global(ELEMENT_COUNT, count.wrapping_add(1));
        let made = e.mem.u32(element);
        typed_call!(
            FAMILY,
            0x00bd_86a0,
            crate::shader::cube_entries::set_settings(
                e,
                crate::word_as(made),
                crate::word_as(descriptor)
            )
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_8570,
            crate::scene_node::pointer_list::add_tail(
                e,
                crate::word_as(list),
                crate::word_as(element)
            )
        );
        let made = e.mem.u32(element);
        let word = e.mem.u32(made + 4);
        e.vcall(owner, 0xdc, &args![word, 1u32]);
    }
    let current = e.mem.u32(element);
    let room = e
        .mem
        .u16(current + 0x10)
        .wrapping_sub(e.mem.u16(current + 0x12));
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
    u32::from(room)
}

// Typed from 00b62de0
#[allow(clippy::too_many_arguments)]
pub fn allocate_pass(
    e: &mut Engine,
    key: u32,
    first: u32,
    second: u32,
    owner: u32,
    descriptor: u32,
    points: u32,
    scales: u32,
    count: u32,
) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_ALLOCATION_CONTEXT);
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 0x1c);
    let mut remaining = low_word(count);
    let total = e.global::<u32>(COUNTER).wrapping_add(u32::from(remaining));
    e.set_global(COUNTER, total);
    let completed = e.with_stack(0x14, |e, frame| {
        let slot = frame.addr();
        let copy = frame.addr() + 4;
        let mut index: u32 = 0;
        while remaining > 0 {
            e.mem.set_u32(slot, 0);
            let room = low_word(typed_call!(FAMILY,0x00b6_2bd0,allocate_group(e,descriptor,first,second,slot,owner)));
            if e.mem.u32(slot) == 0 {
                return false;
            }
            let room = i32::from(room);
            let mut added = 0i32;
            while added < room && remaining != 0 {
                let point = points + index * 0xc;
                let seed = typed_call!(crate::forms::FAMILY, 0x0057_ddb0, crate::forms::fallout_shared::point_key(e, crate::word_as(point)));
                typed_call!(crate::crt::FAMILY, 0x00ec_ada6, crate::crt::math::srand(e, crate::word_as(seed)));
                for word in 0..3 {
                    let value = x87_quiet_bits(e.mem.u32(point + 4 * word));
                    e.mem.set_u32(copy + 4 * word, value);
                }
                let draw = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
                let span = f64::from_bits(e.global::<u64>(RAND_SPAN));
                let shifted = x87_store32(x87_sub(x87_div(f64::from(draw), span), 1.0));
                let spread = e.mem.u32(descriptor + 0x10);
                let half = f64::from_bits(e.global::<u64>(HALF));
                let varied = x87_mul(x87_mul(x87_load32(spread), half), x87_m32(shifted));
                let base = x87_sub(1.0, x87_load32(spread));
                let factor = x87_add(base, varied);
                let scale = e.mem.u32(scales + 4 * index);
                let mut scaled = x87_store32(x87_mul(factor, x87_m32(scale)));


                if x87_load32(scaled) >= 1.0 {
                    scaled = x87_quiet_bits(e.global::<u32>(SCALE_LIMIT));
                } else if 0.0 > x87_load32(scaled) {
                    scaled = 0;
                }
                let draw = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
                let maximum = f64::from_bits(e.global::<u64>(RAND_MAX));
                let unit = x87_div(f64::from(draw), maximum);
                let doubled = x87_add(unit, unit);
                let signed = x87_store32(x87_sub(doubled, 1.0));
                let hundred = f64::from_bits(e.global::<u64>(HUNDRED));
                let angle = x87_store32(x87_mul(
                    x87_mul(x87_load32(e.mem.u32(descriptor + 0xc)), x87_m32(signed)),
                    hundred,
                ));
                let angle = x87_load32(angle);
                let whole = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, angle); registers angle).i32();
                let whole = x87_load32(x87_store32(f64::from(whole)));
                let zero = f64::from_bits(e.global::<u64>(ZERO));

                let fraction = x87_sub(angle, whole);
                let floor = if fraction.partial_cmp(&zero) == Some(std::cmp::Ordering::Less) || fraction.is_nan() || zero.is_nan() {
                    x87_sub(whole, 1.0)
                } else {
                    whole
                };
                let floor = x87_store32(floor);
                let fourth = x87_store32(x87_add(x87_load32(floor), x87_m32(scaled)));
                e.mem.set_u32(copy + 0xc, fourth);
                let target = e.mem.u32(slot);
                typed_call!(FAMILY, 0x00bd_8550, crate::shader::cube_entries::append(e, crate::word_as(target), crate::word_as(copy), crate::word_as(key)));
                added += 1;
                remaining = remaining.wrapping_sub(1);
                index += 1;
            }
            let target = e.mem.u32(slot);
            typed_call!(FAMILY, 0x00bd_8750, crate::shader::cube_entries::update_bound(e, crate::word_as(target)));
        }
        true
    });
    if completed {
        e.vcall(owner, 0xbc, &[]);
        e.with_stack(4, |e, slot| {
            let record_key = e.mem.u32(descriptor + 4);
            let map = typed_call!(FAMILY, 0x00b6_1170, crate::shader::grass::groups(e));
            typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(record_key),
                    crate::word_as(slot)
                )
            );
            let record = e.mem.u32(slot.addr());
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b5_7ea0,
                crate::dispatch::object_callbacks::set_at_initialize_slot(
                    e,
                    crate::word_as(record + 0x30),
                    crate::word_as(key),
                    crate::word_as(key)
                )
            );
        });
    }
    e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, saved);
}
