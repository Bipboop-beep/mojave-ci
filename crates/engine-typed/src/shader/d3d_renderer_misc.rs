//! `NiXenonRendererSDM` (5), `NiPixelFormat::operator==` (1), `NiTexture::RendererData`
//! destructor (1), `NiFile` path/swap helpers (4), shader pointer-array/ctor helpers (5),
//! strip particle vertex builder (1), declaration-table lookup (1), sampler format setup and
//! pointer-map step (2), and array clear pairs (2) (`gamebryo-058`, 22 functions).

use super::d3d_shader_declaration::{array_bytes, bits_to_i32, i32_to_bits};
use crate::nimain::helpers::{
    add_ref, assign_ref_counted, low_u16, ni_alloc, ni_free, ni_sized_delete, release_and_clear,
    release_ref,
};
use crate::nimain::string::cstr_len;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    fistp, x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const CREATOR_VTABLE: u32 = 0x010f_0a68;
const CREATOR_ASM_VTABLE: u32 = 0x010f_0ac0;
const CREATOR_BASE_SIZE: u32 = 0x04;
const CREATOR_HLSL_SIZE: u32 = 0x08;
const CREATOR_OBJ_SIZE: u32 = 0x10;

const TEXTURE_RENDERER_DATA_VTABLE: u32 = 0x010a_080c;
const TEXTURE_RENDERER_DATA_SIZE: u32 = 0x60;
const PIXEL_FORMAT_ANY_HINT: u32 = 0xffff_ffff;
const PIXEL_FORMAT_COMPONENT_COUNT: u32 = 4;
const PIXEL_FORMAT_COMPONENT_STRIDE: u32 = 0x0c;

const FILE_CREATE_HANDLER_SLOT: u32 = 0x011a_c224;
const DEFAULT_FILE_CREATE_HANDLER: u32 = 0x00aa_1b60;
const IS_DIRECTORY_HANDLER_SLOT: u32 = 0x011a_c230;
const MAKE_DIRECTORY_HANDLER_SLOT: u32 = 0x011a_c22c;
const PATH_BUFFER_SIZE: u32 = 0x104;
const FILE_OBJECT_SIZE: u32 = 0x30;
const FILE_CONSTRUCT: u32 = 0x00aa_14d0;

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const SHADER_VTABLE: u32 = 0x010a_f2f8;
const RECIPROCAL_DIVISOR_GLOBAL: u32 = 0x0120_23e0;
const RECIPROCAL_OUTPUT_GLOBAL: u32 = 0x011f_d954;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const NI_POINTER_CONSTRUCT: u32 = 0x00b5_4620;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;

const WRITE_STRIP_VERTEX: u32 = 0x00e6_9b60;
const STRIP_COLOR_SCALE_DOUBLE: u32 = 0x0101_e568;
const STRIP_NO_BYTE_FLOAT: u32 = 0x0101_2054;
const FLOAT_ONE_BITS: u32 = 0x3f80_0000;

const DECLARATION_TABLE_GLOBAL: u32 = 0x0126_f108;
const SLOT_BUILD_DECLARATION: u32 = 0xb4;

const DIRECT3D_GLOBAL: u32 = 0x0126_f0d8;
const SLOT_CHECK_DEVICE_FORMAT: u32 = 0x28;
const SLOT_MAP_HASH: u32 = 0x04;
const PIXEL_FORMAT_COPY_SIZE: u32 = 0x44;
const PIXEL_FORMAT_COPY_WORDS: u32 = PIXEL_FORMAT_COPY_SIZE / 4;
const SAMPLER_FORMAT_ENTRY_COUNT: u32 = 0x16;

fn path_callback(e: &mut Engine, slot: u32, path: u32) -> bool {
    let function = e.mem.u32(slot);
    e.call(function, &args![path]).u8() != 0
}

fn strip_color_channel(e: &Engine, color: u32, offset: u32) -> u32 {
    let scale = x87_load64(e.mem.u64(STRIP_COLOR_SCALE_DOUBLE));
    let scaled = x87_mul(x87_load32(e.mem.u32(color.wrapping_add(offset))), scale);
    let stored = x87_store32(scaled);
    i32_to_bits(fistp(x87_load32(stored)))
}

fn sampler_format_source(entry: u32) -> Option<(u32, u32)> {
    let source = match entry {
        0 => (0x011a_a888, 0),
        1 => (0x011a_a8d0, 1),
        2 | 22 => (0x011a_ab58, entry),
        3 => (0x011a_a960, 3),
        4 => (0x011a_a9f0, 4),
        5 => (0x011a_aac8, 5),
        8 => (0x011a_a498, 8),
        9 => (0x011a_a4e0, 9),
        10 => (0x011a_a528, 0x0a),
        11 => (0x011a_a408, 0x0b),
        12 => (0x011a_ad08, 0x0c),
        13 => (0x011a_a450, 0x0d),
        14 => (0x011a_a720, 0x0e),
        15 => (0x011a_a768, 0x0f),
        16 => (0x011a_a6d8, 0x10),
        17 => (0x011a_a648, 0x11),
        18 => (0x011a_a5b8, 0x12),
        19 => (0x011a_a600, 0x13),
        20 => (0x011a_a690, 0x14),
        21 => (0x011a_a570, 0x15),
        _ => return None,
    };
    Some(source)
}

fn clear_primitive_array(e: &mut Engine, array: u32) {
    let mut index = 0u16;
    while index < e.mem.u16(array.wrapping_add(0x0a)) {
        let elements = e.mem.u32(array.wrapping_add(4));
        e.mem
            .set_u32(elements.wrapping_add(u32::from(index).wrapping_mul(4)), 0);
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(array.wrapping_add(0x0a), 0);
    e.mem.set_u16(array.wrapping_add(0x0c), 0);
}

// Typed from 00a11db0
pub fn pointer_list_add_node_tail(e: &mut Engine, this: Ptr, node: Ptr) {
    let list = this.addr();
    let item = node.addr();
    e.mem.set_u32(item, 0);
    let tail = e.mem.u32(list.wrapping_add(4));
    e.mem.set_u32(item.wrapping_add(4), tail);
    if e.mem.u32(list.wrapping_add(4)) != 0 {
        let tail = e.mem.u32(list.wrapping_add(4));
        e.mem.set_u32(tail, item);
    } else {
        e.mem.set_u32(list, item);
    }
    e.mem.set_u32(list.wrapping_add(4), item);
    let count = e.mem.u32(list.wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(list.wrapping_add(8), count);
}

// Typed from 00a76540
pub fn pixel_format_eq(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let mine = this.addr();
    let theirs = other.addr();
    if e.mem.u32(theirs.wrapping_add(4)) != e.mem.u32(mine.wrapping_add(4))
        || e.mem.u8(theirs) != e.mem.u8(mine)
        || e.mem.u32(theirs.wrapping_add(8)) != e.mem.u32(mine.wrapping_add(8))
        || e.mem.u8(theirs.wrapping_add(1)) != e.mem.u8(mine.wrapping_add(1))
    {
        return false;
    }
    let their_hint = e.mem.u32(theirs.wrapping_add(0x0c));
    let my_hint = e.mem.u32(mine.wrapping_add(0x0c));
    if their_hint != my_hint
        && my_hint != PIXEL_FORMAT_ANY_HINT
        && their_hint != PIXEL_FORMAT_ANY_HINT
    {
        return false;
    }
    for component in 0..PIXEL_FORMAT_COMPONENT_COUNT {
        let at = 0x14 + PIXEL_FORMAT_COMPONENT_STRIDE * component;
        let same = e.mem.u32(theirs.wrapping_add(at)) == e.mem.u32(mine.wrapping_add(at))
            && e.mem.u32(theirs.wrapping_add(at + 4)) == e.mem.u32(mine.wrapping_add(at + 4))
            && e.mem.u8(theirs.wrapping_add(at + 8)) == e.mem.u8(mine.wrapping_add(at + 8))
            && e.mem.u8(theirs.wrapping_add(at + 9)) == e.mem.u8(mine.wrapping_add(at + 9));
        if !same {
            return false;
        }
    }
    true
}

// Typed from 00a981a0
pub fn texture_renderer_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, TEXTURE_RENDERER_DATA_VTABLE);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, TEXTURE_RENDERER_DATA_SIZE);
    }
    this
}

// Typed from 00aa1ad0
pub fn file_write_swapped(
    e: &mut Engine,
    target: u32,
    source: u32,
    size: u32,
    a4: u32,
    a5: u32,
) -> u32 {
    if size == 0 {
        return 0;
    }
    let block = ni_alloc(e, size);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, block, source, size)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1de0,
        crate::crt::ni_system::swap_components(e, Ptr::new(block), size, Ptr::new(a4), a5)
    );
    let result = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1810,
        crate::crt::ni_file::write(e, target, block, size)
    );
    ni_free(e, block);
    result
}

// Typed from 00aa1b60
pub fn file_create_default(e: &mut Engine, a1: u32, a2: u32, a3: u32) -> u32 {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, FILE_OBJECT_SIZE],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.call(FILE_CONSTRUCT, &args![block, a1, a2, a3]).u32()
}

// Typed from 00aa1b90
pub fn file_set_create_handler(e: &mut Engine, handler: u32) {
    e.mem
        .set_u32(FILE_CREATE_HANDLER_SLOT, DEFAULT_FILE_CREATE_HANDLER);
    if handler != 0 {
        e.mem.set_u32(FILE_CREATE_HANDLER_SLOT, handler);
    }
}

// Typed from 00aa1bb0
pub fn create_directory_recursive(e: &mut Engine, path: u32) -> bool {
    if path_callback(e, IS_DIRECTORY_HANDLER_SLOT, path) {
        return true;
    }
    if cstr_len(e, path) > PATH_BUFFER_SIZE {
        return false;
    }
    e.with_stack(PATH_BUFFER_SIZE + 4, |e, buffer| {
        let buffer = buffer.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, Ptr::new(buffer), PATH_BUFFER_SIZE, Ptr::new(path))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2a00,
            crate::crt::ni_path::standardize(e, Ptr::new(buffer))
        );
        let mut index = if e.mem.u8(buffer.wrapping_add(1)) == b':' {
            2u32
        } else {
            0
        };
        loop {
            let c = e.mem.u8(buffer.wrapping_add(index));
            if c != b'\\' && c != b'/' {
                break;
            }
            index += 1;
            if index >= PATH_BUFFER_SIZE {
                break;
            }
        }
        while index < PATH_BUFFER_SIZE {
            let c = e.mem.u8(buffer.wrapping_add(index));
            if c == b'/' || c == b'\\' {
                e.mem.set_u8(buffer.wrapping_add(index), 0);
                if !path_callback(e, IS_DIRECTORY_HANDLER_SLOT, buffer)
                    && !path_callback(e, MAKE_DIRECTORY_HANDLER_SLOT, buffer)
                {
                    return false;
                }
                e.mem.set_u8(buffer.wrapping_add(index), c);
            }
            index += 1;
        }
        path_callback(e, IS_DIRECTORY_HANDLER_SLOT, buffer)
            || path_callback(e, MAKE_DIRECTORY_HANDLER_SLOT, buffer)
    })
}

// Typed from 00aa1d50
pub fn creator_get_shader_creation_flags(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 00b799c0
pub fn pointer_array_remove_all(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u16;
    while index < e.mem.u16(base.wrapping_add(0x0a)) {
        let slot = e
            .mem
            .u32(base.wrapping_add(4))
            .wrapping_add(u32::from(index).wrapping_mul(4));
        release_and_clear(e, slot);
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(base.wrapping_add(0x0a), 0);
    e.mem.set_u16(base.wrapping_add(0x0c), 0);
}

// Typed from 00b79a60
pub fn new_pointer_array(e: &mut Engine, count: u32) -> Ptr {
    let bytes = array_bytes(count, 4).saturating_add(4);
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, bytes],
        )
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    let array = block.wrapping_add(4);
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            array,
            4u32,
            count,
            NI_POINTER_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    Ptr::new(array)
}

// Typed from 00b79b00
pub fn bs_shader_derived_construct(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, SHADER_VTABLE);
    for offset in (0x6cu32..=0x88).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base.wrapping_add(0x68), 1);
    assign_ref_counted(e, base.wrapping_add(0x28), first.addr());
    assign_ref_counted(e, base.wrapping_add(0x6c), first.addr());
    assign_ref_counted(e, base.wrapping_add(0x70), second.addr());
    assign_ref_counted(e, base.wrapping_add(0x74), third.addr());
    assign_ref_counted(e, base.wrapping_add(0x78), fourth.addr());
    for offset in [0x80u32, 0x7c, 0x88, 0x84] {
        release_and_clear(e, base.wrapping_add(offset));
    }
    let divisor = x87_load32(e.global::<u32>(RECIPROCAL_DIVISOR_GLOBAL));
    let reciprocal = x87_store32(x87_div(1.0, divisor));
    e.set_global::<u32>(RECIPROCAL_OUTPUT_GLOBAL, reciprocal);
    for offset in [8u32, 4, 0x0c] {
        e.set_global::<f32>(RECIPROCAL_OUTPUT_GLOBAL.wrapping_add(offset), 0.0);
    }
    e.mem.set_u32(base.wrapping_add(0x60), 0);
    this
}

// Typed from 00b79d70
pub fn get_byte_10(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x10))
}

// Typed from 00b79d80
pub fn set_byte_24(e: &mut Engine, this: Ptr, value: u8) -> bool {
    e.mem.set_u8(this.addr().wrapping_add(0x24), value);
    true
}

// Typed from 00e6d3a0
#[allow(clippy::too_many_arguments)]
pub fn build_strip_particle_vertices(
    e: &mut Engine,
    this: Ptr,
    vertices: u32,
    indices: u32,
    strips: u32,
    vertex_count: u32,
    index_count: u32,
) {
    let strip_bytes = e.mem.u32(strips.wrapping_add(0x64));
    let strip_total = e.mem.u16(strips.wrapping_add(0x50));
    let mut vertex_total = 0u32;
    let mut joins = 0u32;
    let mut running = 0u32;
    let mut started = false;
    let mut write = vertices;
    let mut out = indices;
    let mut put_index = |e: &mut Engine, value: u32| {
        e.mem.set_u16(out, low_u16(value));
        out = out.wrapping_add(2);
    };
    let mut strip = 0u32;
    while low_u16(strip) < strip_total {
        let count = typed_call!(
            crate::particles::FAMILY,
            0x00c2_5db0,
            crate::particles::strip_data::point_count(e, Ptr::new(strips), strip)
        );
        if count >= 2 {
            if started {
                put_index(e, running.wrapping_sub(1));
                put_index(e, running);
                joins = joins.wrapping_add(2);
            } else {
                started = true;
            }
            typed_call!(
                crate::particles::FAMILY,
                0x00c2_5dd0,
                crate::particles::strip_data::max_point_count(e, Ptr::new(strips))
            );
            typed_call!(
                crate::particles::FAMILY,
                0x00c2_5eb0,
                crate::particles::strip_data::highest_point_step(e, Ptr::new(strips), strip)
            );
            let mut u_bits = x87_store32(0.0);
            let step = typed_call!(
                crate::particles::FAMILY,
                0x00c2_5eb0,
                crate::particles::strip_data::highest_point_step(e, Ptr::new(strips), strip)
            );
            let step_bits = x87_store32(step);
            let base = u32::from(low_u16(running.wrapping_add(2)));
            let first = e
                .mem
                .u32(strips.wrapping_add(0x7c))
                .wrapping_add(strip.wrapping_mul(0x20));
            let mut vertex = u32::from(e.mem.u16(first.wrapping_add(0x14)));
            vertex_total = vertex_total.wrapping_add(u32::from(count).wrapping_mul(4));
            for _ in 0..count {
                let positions = typed_call!(
                    crate::particles::FAMILY,
                    0x00c2_5e70,
                    crate::particles::strip_data::point_vertex(e, Ptr::new(strips), strip, vertex)
                );
                let normals = typed_call!(
                    crate::particles::FAMILY,
                    0x00c2_5e90,
                    crate::particles::strip_data::point_normal(e, Ptr::new(strips), strip, vertex)
                );
                let color = typed_call!(
                    crate::particles::FAMILY,
                    0x00c2_6350,
                    crate::particles::strip_data::point_color(e, Ptr::new(strips), strip, vertex)
                );
                let alpha = strip_color_channel(e, color, 0x0c);
                let color = typed_call!(
                    crate::particles::FAMILY,
                    0x00c2_6350,
                    crate::particles::strip_data::point_color(e, Ptr::new(strips), strip, vertex)
                );
                let red = strip_color_channel(e, color, 0);
                let color = typed_call!(
                    crate::particles::FAMILY,
                    0x00c2_6350,
                    crate::particles::strip_data::point_color(e, Ptr::new(strips), strip, vertex)
                );
                let green = strip_color_channel(e, color, 4);
                let color = typed_call!(
                    crate::particles::FAMILY,
                    0x00c2_6350,
                    crate::particles::strip_data::point_color(e, Ptr::new(strips), strip, vertex)
                );
                let blue = strip_color_channel(e, color, 8);
                let packed = (((((alpha << 8) | red) << 8) | green) << 8) | blue;
                let w = if strip_bytes != 0 {
                    f64::from(e.mem.u8(strip_bytes.wrapping_add(strip)))
                } else {
                    x87_load32(e.mem.u32(STRIP_NO_BYTE_FLOAT))
                };
                let w_bits = x87_quiet_bits(x87_store32(w));
                let u_push = x87_quiet_bits(u_bits);
                for (position, normal, v) in [
                    (positions, normals, 0u32),
                    (positions.wrapping_add(0x0c), normals, FLOAT_ONE_BITS),
                    (positions.wrapping_add(0x18), normals.wrapping_add(0x0c), 0),
                    (
                        positions.wrapping_add(0x24),
                        normals.wrapping_add(0x0c),
                        FLOAT_ONE_BITS,
                    ),
                ] {
                    write = e
                        .call(
                            WRITE_STRIP_VERTEX,
                            &args![this, write, position, normal, packed, u_push, v, w_bits],
                        )
                        .u32();
                }
                u_bits = x87_store32(x87_add(x87_load32(step_bits), x87_m32(u_bits)));
                put_index(e, running);
                put_index(e, running.wrapping_add(1));
                running = running.wrapping_add(4);
                let record = e
                    .mem
                    .u32(strips.wrapping_add(0x7c))
                    .wrapping_add(strip.wrapping_mul(0x20));
                let modulus = bits_to_i32(e.mem.u32(record.wrapping_add(0x10)));
                let mut next = bits_to_i32(vertex).wrapping_add(1) % modulus;
                if next < 0 {
                    next = next.wrapping_add(modulus);
                }
                vertex = u32::from(low_u16(i32_to_bits(next)));
            }
            joins = joins.wrapping_add(2);
            put_index(e, running.wrapping_sub(3));
            put_index(e, base);
            let mut base = base;
            for _ in 0..count {
                put_index(e, base);
                put_index(e, base.wrapping_add(1));
                base = base.wrapping_add(4);
            }
        }
        strip = strip.wrapping_add(1);
    }
    e.mem.set_u32(vertex_count, vertex_total);
    e.mem.set_u32(index_count, joins.wrapping_add(vertex_total));
}

// Typed from 00e6d760
pub fn renderer_get_built_declaration(e: &mut Engine, _unused_this: Ptr, index: u32) -> u32 {
    if index == 0 {
        return 0;
    }
    let object = e
        .mem
        .u32(DECLARATION_TABLE_GLOBAL.wrapping_add(index.wrapping_mul(4)));
    e.vcall(object, SLOT_BUILD_DECLARATION, &args![]).u32()
}

// Typed from 00e6dfc0
pub fn renderer_init_sampler_formats(
    e: &mut Engine,
    this: Ptr,
    block: Ptr,
    _unused_2: u32,
    resource: u32,
) {
    let renderer = this.addr();
    let slots = block.addr();
    for entry in 0..SAMPLER_FORMAT_ENTRY_COUNT {
        let Some((source, tag)) = sampler_format_source(entry) else {
            continue;
        };
        let copy = e
            .call(
                MEMORY_MANAGER_ALLOCATE,
                &args![MEMORY_MANAGER_OBJECT, PIXEL_FORMAT_COPY_SIZE],
            )
            .u32();
        if copy != 0 {
            for word in 0..PIXEL_FORMAT_COPY_WORDS {
                let offset = word.wrapping_mul(4);
                let value = e.mem.u32(source.wrapping_add(offset));
                e.mem.set_u32(copy.wrapping_add(offset), value);
            }
        }
        let format = typed_call!(
            super::FAMILY,
            0x00e7_bd20,
            super::d3d_system_desc::d3d_format_from_pixel_format(e, Ptr::new(copy))
        );
        if entry == 2 || entry == 22 {
            e.mem.set_u32(copy.wrapping_add(0x0c), format);
            e.mem.set_u32(copy.wrapping_add(0x10), tag);
        } else {
            e.mem.set_u32(copy.wrapping_add(0x10), tag);
            e.mem.set_u32(copy.wrapping_add(0x0c), format);
        }
        if copy == 0 {
            continue;
        }
        let slot = slots.wrapping_add(entry.wrapping_mul(4));
        let old = e.mem.u32(slot);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, old]);
        let direct3d = e.mem.u32(DIRECT3D_GLOBAL);
        let adapter = e.mem.u32(renderer.wrapping_add(0x5c4));
        let device_type = e.mem.u32(renderer.wrapping_add(0x5c8));
        let adapter_format = e.mem.u32(renderer.wrapping_add(0x5d0));
        let check = e.mem.u32(copy.wrapping_add(0x0c));
        let result = e
            .vcall(
                direct3d,
                SLOT_CHECK_DEVICE_FORMAT,
                &args![adapter, device_type, adapter_format, 0u32, resource, check],
            )
            .u32();
        let kept = if result != 0 {
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, copy]);
            0
        } else {
            copy
        };
        e.mem.set_u32(slot, kept);
    }
}

// Typed from 00e6e630
pub fn pointer_map_get_next_ref(e: &mut Engine, this: Ptr, iterator: Ptr, key: Ptr, value: Ptr) {
    let map = this.addr();
    let item = e.mem.u32(iterator.addr());
    let item_key = e.mem.u32(item.wrapping_add(4));
    e.mem.set_u32(key.addr(), item_key);
    let held = e.mem.u32(value.addr());
    if held != e.mem.u32(item.wrapping_add(8)) {
        if held != 0 {
            release_ref(e, held);
        }
        let item_value = e.mem.u32(item.wrapping_add(8));
        e.mem.set_u32(value.addr(), item_value);
        if item_value != 0 {
            add_ref(e, item_value);
        }
    }
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(iterator.addr(), next);
        return;
    }
    let item_key = e.mem.u32(item.wrapping_add(4));
    let mut bucket = e
        .vcall(map, SLOT_MAP_HASH, &args![item_key])
        .u32()
        .wrapping_add(1);
    let size = e.mem.u32(map.wrapping_add(4));
    if bucket < size {
        let buckets = e.mem.u32(map.wrapping_add(8));
        while bucket < size {
            let first = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
            if first != 0 {
                e.mem.set_u32(iterator.addr(), first);
                return;
            }
            bucket += 1;
        }
    }
    e.mem.set_u32(iterator.addr(), 0);
}

// Typed from 00e6e730
pub fn renderer_clear_arrays_first_pair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    clear_primitive_array(e, base.wrapping_add(0xad4));
    clear_primitive_array(e, base.wrapping_add(0xae4));
}

// Typed from 00e6e7b0
pub fn renderer_clear_arrays_second_pair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    clear_primitive_array(e, base.wrapping_add(0xaf4));
    clear_primitive_array(e, base.wrapping_add(0xb04));
}

// Typed from 00e91be0
pub fn creator_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, CREATOR_VTABLE);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, CREATOR_BASE_SIZE);
    }
    this
}

// Typed from 00e91c10
pub fn creator_hlsl_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, CREATOR_VTABLE);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, CREATOR_HLSL_SIZE);
    }
    this
}

// Typed from 00e91c40
pub fn creator_obj_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let buffer = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(base, CREATOR_ASM_VTABLE);
    ni_free(e, buffer);
    e.mem.set_u32(base, CREATOR_VTABLE);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, CREATOR_OBJ_SIZE);
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_1db0, pointer_list_add_node_tail(Ptr, Ptr)),
        entry!(0x00a7_6540, pixel_format_eq(Ptr, Ptr) -> bool),
        entry!(
            0x00a9_81a0,
            texture_renderer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00aa_1ad0,
            file_write_swapped(u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00aa_1b60, file_create_default(u32, u32, u32) -> u32),
        entry!(0x00aa_1b90, file_set_create_handler(u32)),
        entry!(0x00aa_1bb0, create_directory_recursive(u32) -> bool),
        entry!(0x00aa_1d50, creator_get_shader_creation_flags(Ptr) -> u32),
        entry!(0x00b7_99c0, pointer_array_remove_all(Ptr)),
        entry!(0x00b7_9a60, new_pointer_array(u32) -> Ptr),
        entry!(
            0x00b7_9b00,
            bs_shader_derived_construct(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr
        ),
        entry!(0x00b7_9d70, get_byte_10(Ptr) -> u8),
        entry!(0x00b7_9d80, set_byte_24(Ptr, u8) -> bool),
        entry!(
            0x00e6_d3a0,
            build_strip_particle_vertices(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x00e6_d760, renderer_get_built_declaration(Ptr, u32) -> u32),
        entry!(
            0x00e6_dfc0,
            renderer_init_sampler_formats(Ptr, Ptr, u32, u32)
        ),
        entry!(0x00e6_e630, pointer_map_get_next_ref(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00e6_e730, renderer_clear_arrays_first_pair(Ptr)),
        entry!(0x00e6_e7b0, renderer_clear_arrays_second_pair(Ptr)),
        entry!(
            0x00e9_1be0,
            creator_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_1c10,
            creator_hlsl_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_1c40,
            creator_obj_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
    ]
}
