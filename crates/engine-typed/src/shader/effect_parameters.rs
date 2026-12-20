//! BSShader: effect parameters.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const CONSTANT_GROUP_010AFF90: u32 = 0x010a_ff90;

const EMPTY_STRING_01011584: u32 = 0x0101_1584;

const TWO_TO_32_FLOAT: u32 = 0x0109_9378;

const HALF_DOUBLE: u32 = 0x0101_1588;

const FLAG_011F9440: u32 = 0x011f_9440;

const MEMSET: u32 = 0x00ec_61c0;

const SHADER_PARAM_VTABLE: u32 = 0x010a_ff8c;

const POINTER_DESTRUCT: u32 = 0x0045_cec0;

const FILTER_MODE_ARRAY_VTABLE: u32 = 0x0102_32c4;

const TEXTURE_ARRAY_VTABLE: u32 = 0x0103_d3e8;

const TEXTURE_OBJECT_ARRAY_VTABLE: u32 = 0x0103_d3f0;

const FILTER_MODE_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0102_32cc;

const MAP_BASE_VTABLE: u32 = 0x0106_cf88;

const MAP_VTABLE: u32 = 0x0106_cf68;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

fn make_constant_map(e: &mut Engine, slot: u32, kind: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x44)
    );
    let map = if block != 0 {
        let renderer = e.global::<u32>(RENDERER_011F9508);
        typed_call!(
            FAMILY,
            0x00b7_e330,
            crate::shader::d3d_fragment_shader::constant_map_construct(
                e,
                crate::word_as(block),
                crate::word_as(renderer),
                crate::word_as(kind)
            )
        )
        .addr()
    } else {
        0
    };
    assign_pointer(e, slot, map);
}

fn assign_pointer(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        let left = e.call(IMPORT_INTERLOCKED_DECREMENT, &args![old + 4]).u32();
        if left == 0 {
            e.vcall(old, 4, &args![]);
        }
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object + 4]);
    }
}

fn make_constant_group(e: &mut Engine, base: u32, count: u32, slots: (u32, u32, u32)) {
    let (count_slot, buffer_slot, map_slot) = slots;
    e.mem.set_u32(base + count_slot, count);
    if (count.cast_signed()) <= 0 {
        return;
    }
    let old = e.mem.u32(base + buffer_slot);
    if old != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, old]);
    }
    let elements = e.mem.u32(base + count_slot).wrapping_mul(4);
    let bytes = elements.saturating_mul(4);
    let buffer = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
    let count = e.mem.u32(base + count_slot);
    let map = e.mem.u32(base + map_slot);
    e.mem.set_u32(base + buffer_slot, buffer);
    e.vcall(
        map,
        8,
        &args![
            CONSTANT_GROUP_010AFF90,
            0x1000_0000u32,
            0u32,
            0u32,
            count,
            EMPTY_STRING_01011584,
            count.wrapping_shl(4),
            4u32,
            buffer,
            0u32
        ],
    );
}

fn unsigned_to_x87(e: &Engine, word: u32) -> f64 {
    let value = f64::from(word.cast_signed());
    if (word.cast_signed()) < 0 {
        x87_add(value, x87_m32(e.global::<u32>(TWO_TO_32_FLOAT)))
    } else {
        value
    }
}

fn release_pointer(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0
        && e.call(IMPORT_INTERLOCKED_DECREMENT, &args![object + 4])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}
// Typed from 00b8a6e0
pub fn texel_offset(e: &mut Engine, this: Ptr, index: i32, width: u32, height: u32) {
    if index >= 3 {
        return;
    }
    let (x, y) = if index == 0
        || e.mem.u8(this
            .addr()
            .wrapping_add(index.cast_unsigned())
            .wrapping_add(0x54))
            != 0
    {
        let half: f64 = e.global(HALF_DOUBLE);
        let width = unsigned_to_x87(e, width);
        let x = x87_store32(x87_div(half, width));
        let height = unsigned_to_x87(e, height);
        let y = x87_store32(x87_div(half, height));
        (x, y)
    } else {
        (0.0f32.to_bits(), 0.0f32.to_bits())
    };
    let buffer = e.mem.u32(this.addr() + 0x3c);
    let slot = buffer.wrapping_add((index.cast_unsigned()).wrapping_mul(16));
    e.mem.set_u32(slot, x87_quiet_bits(x));
    e.mem.set_u32(slot + 4, x87_quiet_bits(y));
    e.mem.set_u32(slot + 8, 0.0f32.to_bits());
    e.mem.set_u32(slot + 0xc, 0.0f32.to_bits());
}

// Typed from 00b8a760
pub fn set_vertex(e: &mut Engine, this: Ptr, index: u32, x: f32, y: f32, z: f32, w: f32) {
    let buffer = e.mem.u32(this.addr() + 0x3c);
    let slot = buffer.wrapping_add(index.wrapping_mul(4).wrapping_add(0xc).wrapping_mul(4));
    e.mem.set_u32(slot, x87_quiet_bits(x.to_bits()));
    e.mem
        .set_u32(slot.wrapping_add(4), x87_quiet_bits(y.to_bits()));
    e.mem
        .set_u32(slot.wrapping_add(8), x87_quiet_bits(z.to_bits()));
    e.mem
        .set_u32(slot.wrapping_add(0xc), x87_quiet_bits(w.to_bits()));
}

// Typed from 00b8a790
pub fn set_pixel(e: &mut Engine, this: Ptr, index: u32, x: f32, y: f32, z: f32, w: f32) {
    let buffer = e.mem.u32(this.addr() + 0x44);
    let slot = buffer.wrapping_add(index.wrapping_mul(16));
    e.mem.set_u32(slot, x87_quiet_bits(x.to_bits()));
    e.mem.set_u32(slot + 4, x87_quiet_bits(y.to_bits()));
    e.mem.set_u32(slot + 8, x87_quiet_bits(z.to_bits()));
    e.mem.set_u32(slot + 0xc, x87_quiet_bits(w.to_bits()));
}

// Typed from 00b8a7c0
pub fn select_map(e: &mut Engine, this: Ptr) {
    let value = if e.global::<u8>(FLAG_011F9440) != 0 {
        7
    } else {
        0
    };
    e.mem.set_u32(this.addr() + 0x28, value);
}

// Typed from 00b8a7e0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for slot in [0x4cu32, 0x50] {
        let map = e.mem.u32(base + slot);
        if map != 0 {
            let left = e
                .call(IMPORT_INTERLOCKED_DECREMENT, &args![map.wrapping_add(4)])
                .u32();
            if left == 0 {
                e.vcall(map, 4, &args![]);
            }
            e.mem.set_u32(base + slot, 0);
        }
    }
    for slot in [0x3cu32, 0x44] {
        let buffer = e.mem.u32(base + slot);
        if buffer != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
            e.mem.set_u32(base + slot, 0);
        }
    }
}

// Typed from 00b8a860
pub fn copy_pixel(e: &mut Engine, this: Ptr, index: u32, source: u32) {
    let second = x87_quiet_bits(e.mem.u32(source.wrapping_add(4)));
    let buffer = e.mem.u32(this.addr() + 0x44);
    let third = x87_quiet_bits(e.mem.u32(source.wrapping_add(8)));
    let fourth = x87_quiet_bits(e.mem.u32(source.wrapping_add(0xc)));
    let slot = buffer.wrapping_add(index.wrapping_mul(16));
    let first = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(slot, first);
    e.mem.set_u32(slot.wrapping_add(4), x87_quiet_bits(second));
    e.mem.set_u32(slot.wrapping_add(8), x87_quiet_bits(third));
    e.mem
        .set_u32(slot.wrapping_add(0xc), x87_quiet_bits(fourth));
}

// Typed from 00b8a8b0
pub fn copy_range(e: &mut Engine, this: Ptr, index: u32, source: u32, size: u32) {
    let destination = (index << 4).wrapping_add(e.mem.u32(this.addr() + 0x44));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(size)
        )
    );
}

// Typed from 00b8a8d0
pub fn set_entry(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(this.addr() + 0x78),
            crate::word_as(key),
            crate::word_as(value)
        )
    );
}

// Typed from 00b8a8e0
pub fn delete(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SHADER_PARAM_VTABLE);
    typed_call!(FAMILY, 0x00b8_a7e0, destroy(e, this));
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2150,
        crate::pathing::los_map::ni_t_map_dtor(e, crate::word_as(base + 0x78))
    );
    let filter_modes = e.mem.u32(base + 0x6c);
    e.mem.set_u32(base + 0x68, FILTER_MODE_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(filter_modes))
    );
    let textures = e.mem.u32(base + 0x5c);
    e.mem.set_u32(base + 0x58, TEXTURE_ARRAY_VTABLE);
    if textures != 0 {
        let count = e.mem.u32(textures - 4);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(textures),
                4,
                crate::word_as(count),
                crate::word_as(POINTER_DESTRUCT)
            )
        );
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, textures - 4]);
    }
    release_pointer(e, base + 0x50);
    release_pointer(e, base + 0x4c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_ba90,
        crate::cell_refs::operations::teswater_destruct(e, crate::word_as(base))
    );
}

// Typed from 00b8a9e0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_ba20,
        crate::cell_refs::lifecycle::image_space_effect_param_image_space_effect_param(
            e,
            crate::word_as(base)
        )
    );
    e.mem.set_u32(base, SHADER_PARAM_VTABLE);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u32(base + 0x28, 0);
    for offset in [0x2c, 0x30, 0x34, 0x38] {
        e.mem.set_u32(base + offset, 0.0f32.to_bits());
    }
    for offset in [0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u16(base + 0x60, 0);
    e.mem.set_u16(base + 0x66, 1);
    e.mem.set_u16(base + 0x62, 0);
    e.mem.set_u16(base + 0x64, 0);
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u32(base + 0x58, TEXTURE_OBJECT_ARRAY_VTABLE);
    e.mem.set_u16(base + 0x70, 0);
    e.mem.set_u16(base + 0x76, 1);
    e.mem.set_u16(base + 0x72, 0);
    e.mem.set_u16(base + 0x74, 0);
    e.mem.set_u32(base + 0x6c, 0);
    e.mem
        .set_u32(base + 0x68, FILTER_MODE_PRIMITIVE_ARRAY_VTABLE);
    e.mem.set_u32(base + 0x78, MAP_BASE_VTABLE);
    e.mem.set_u32(base + 0x7c, 0x25);
    e.mem.set_u32(base + 0x84, 0);
    let buckets = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, 0x94)
    )
    .addr();
    e.mem.set_u32(base + 0x80, buckets);
    let size = e.mem.u32(base + 0x7c).wrapping_mul(4);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(buckets), 0, crate::word_as(size))
    );
    e.mem.set_u32(base + 0x78, MAP_VTABLE);
    e.mem.set_u16(base + 0x54, 0);
    e.mem.set_u8(base + 0x56, 0);
    this
}

// Typed from 00b8ab10
pub fn init_map(e: &mut Engine, this: Ptr, vertex_count: u32, pixel_count: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b8_a7e0,
        crate::shader::effect_parameters::destroy(e, crate::word_as(base))
    );
    make_constant_map(e, base + 0x4c, 0);
    make_constant_map(e, base + 0x50, 2);
    make_constant_group(e, base, vertex_count.wrapping_add(3), (0x40, 0x3c, 0x4c));
    make_constant_group(e, base, pixel_count, (0x48, 0x44, 0x50));
}
