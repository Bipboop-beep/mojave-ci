//! BSShader: lighting textures.
use super::FAMILY;
use engine_core::prelude::*;

const MEMORY_FREE: u32 = 0x00aa_4060;

const TEXTURE_POINTER_CONSTRUCT_006694E0: u32 = 0x0066_94e0;

const TEXTURE_POINTER_DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const RENDERER_011F4748: u32 = 0x011f_4748;

const SHADER_LEVEL_011F91C0: u32 = 0x011f_91c0;

const VTABLE_010AE0C0: u32 = 0x010a_e0c0;

const VTABLE_0101DCE4: u32 = 0x0101_dce4;

const OBJECT_COUNT_011F4400: u32 = 0x011f_4400;

const VTABLE_010AE0D0: u32 = 0x010a_e0d0;

const DEFAULT_FLAG_011FA00C: u32 = 0x011f_a00c;

const INITIAL_E8_0102918C: u32 = 0x0102_918c;

const RTTI_011F4AAC: u32 = 0x011f_4aac;

const EMPTY_TEXTURE_011F9528: u32 = 0x011f_9528;

const WARN_005B5E40: u32 = 0x005b_5e40;

const FORMAT_010AE238: u32 = 0x010a_e238;

const FORMAT_010AE1F0: u32 = 0x010a_e1f0;

const LIST_012007B0: u32 = 0x0120_07b0;

const LIST_011F3728: u32 = 0x011f_3728;

const SWITCH_011F94A6: u32 = 0x011f_94a6;

const SWITCH_011F9422: u32 = 0x011f_9422;

const DEFAULT_TEXTURE_011F9510: u32 = 0x011f_9510;

const STREAM_STEP_00A645B0: u32 = 0x00a6_45b0;

const LOWER_LIMIT_01012060: u32 = 0x0101_2060;

const EXTRA_DATA_NAME_011F94BC: u32 = 0x011f_94bc;

const VTABLE_010AE0C8: u32 = 0x010a_e0c8;

const SLOT_IS_TRI_BASED_GEOM: u32 = 0x1c;

const SLOT_IS_NODE: u32 = 0x0c;

const BYTE_SWITCH_011F9427: u32 = 0x011f_9427;

const SWITCH_011F95E4: u32 = 0x011f_95e4;

const SHADER_FLAGS_011F91D8: u32 = 0x011f_91d8;

const PASS_FLAGS_010A91D8: u32 = 0x010a_91d8;

const PASS_FLAGS_010A91D4: u32 = 0x010a_91d4;

const CLASS_RTTI_011FA010: u32 = 0x011f_a010;

const LABEL_BASE_DIFF: u32 = 0x010a_e428;

const LABEL_BASE_NORMAL: u32 = 0x010a_e41c;

const LABEL_MULTI_DIFF: u32 = 0x010a_e410;

const LABEL_MULTI_NORMAL: u32 = 0x010a_e400;

const LABEL_LANDSCAPE_TEXTURING: u32 = 0x010a_e3ec;

const LABEL_LANDSCAPE_TEXTURES: u32 = 0x010a_e3d8;

const LABEL_BASE_TEX: u32 = 0x010a_e3cc;

const LABEL_NORMAL_MAP: u32 = 0x010a_e3c0;

const LABEL_SPECULAR: u32 = 0x010a_e3b4;

const LABEL_GLOW_MAP: u32 = 0x010a_e3a8;

const LABEL_HEIGHTMAP: u32 = 0x010a_e394;

const LABEL_GLOW_SKIN_HAIR: u32 = 0x010a_e370;

const LABEL_ENVMAP: u32 = 0x010a_e360;

const LABEL_ENVMAP_MASK: u32 = 0x010a_e34c;

const LABEL_CLAMP: u32 = 0x010a_e344;

const LABEL_REFRACTION_POWER: u32 = 0x010a_e330;

const LABEL_REFRACTION_PERIOD: u32 = 0x010a_e31c;

const LABEL_SPECULAR_LOD: u32 = 0x010a_e30c;

const LABEL_ENVMAP_LOD: u32 = 0x010a_e300;

const LABEL_TEX_EFFECT_DATA: u32 = 0x010a_e2f0;

const TEX_EFFECT_LINES: [(u32, u32); 9] = [
    (0xc, 0x010a_e2e0),
    (0x10, 0x010a_e2d0),
    (0x14, 0x010a_e2e0),
    (0x18, 0x010a_e2c0),
    (0x1c, 0x010a_e2b0),
    (0x20, 0x010a_e2a0),
    (0x24, 0x010a_e2b0),
    (0x28, 0x010a_e290),
    (0x54, 0x010a_e280),
];
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

fn set_flag(e: &mut Engine, this: u32, offset: u32, bit: u32) {
    if e.mem.u32(this + offset) & bit == 0 {
        e.mem.set_u32(this + 0x38, 0);
    }
    let flags = e.mem.u32(this + offset) | bit;
    e.mem.set_u32(this + offset, flags);
}

fn clear_flag(e: &mut Engine, this: u32, offset: u32, bit: u32) {
    if e.mem.u32(this + offset) & bit != 0 {
        e.mem.set_u32(this + 0x38, 0);
    }
    let flags = e.mem.u32(this + offset) & !bit;
    e.mem.set_u32(this + offset, flags);
}

fn assign_from(e: &mut Engine, dest: u32, source: u32) {
    let old = e.mem.u32(dest);
    if old == e.mem.u32(source) {
        return;
    }
    if old != 0 {
        super::bs_shader::release_reference(e, old);
    }
    let object = e.mem.u32(source);
    e.mem.set_u32(dest, object);
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object + 4]);
    }
}

fn new_texture_array(e: &mut Engine, size: u32, count: u32) -> u32 {
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            block + 4,
            4u32,
            count,
            TEXTURE_POINTER_CONSTRUCT_006694E0,
            TEXTURE_POINTER_DESTRUCT_0045CEC0
        ],
    );
    block + 4
}

fn texture_array_size(count: u32) -> u32 {
    count
        .checked_mul(4)
        .unwrap_or(u32::MAX)
        .checked_add(4)
        .unwrap_or(u32::MAX)
}

fn delete_texture_array(e: &mut Engine, array: u32) {
    if array == 0 {
        return;
    }
    let count = e.mem.u32(array - 4);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(array),
            4,
            crate::word_as(count),
            crate::word_as(TEXTURE_POINTER_DESTRUCT_0045CEC0)
        )
    );
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, array - 4]);
}

fn memory_free(e: &mut Engine, block: u32) {
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]);
}

fn texture_kind_flag(e: &Engine, texture: u32) -> Option<u8> {
    if texture == 0 {
        return None;
    }
    let data = e.mem.u32(texture + 0x24);
    if data == 0 || data.wrapping_add(0x14) == 0 {
        return None;
    }
    let kind = e.mem.u32(data.wrapping_add(0x18));
    Some(u8::from(kind == 5 || kind == 6 || kind == 1))
}

fn make_skin_property(e: &mut Engine, this: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x108)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00bb_4540,
        crate::shader::pp_lighting::construct_with_object(
            e,
            crate::word_as(block),
            crate::word_as(this)
        )
    )
    .addr()
}

fn stream_read(e: &mut Engine, stream: u32, dest: u32, size: u32, count: u32) {
    let reader = e.mem.u32(stream + 0x24c);
    let read = e.mem.u32(reader + 8);
    let done = e.call(read, &args![reader, dest, size, count, 1u32]).u32();
    let total = e.mem.u32(reader + 4).wrapping_add(done);
    e.mem.set_u32(reader + 4, total);
}

fn stream_write_word(e: &mut Engine, stream: u32, buffer: u32) {
    let file = e.mem.u32(stream.wrapping_add(0x250));
    let write = e.mem.u32(file.wrapping_add(0xc));
    let n = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(write, &args![file, buffer, 4u32, size, 1u32]).u32()
    });
    let position = e.mem.u32(file.wrapping_add(4));
    e.mem
        .set_u32(file.wrapping_add(4), position.wrapping_add(n));
}

fn texture_line(e: &mut Engine, this: u32, offset: u32, index: u32, label: u32) -> u32 {
    let slot = |e: &Engine| {
        e.mem
            .u32(this.wrapping_add(offset))
            .wrapping_add(index.wrapping_mul(4))
    };
    let texture = e.mem.u32(slot(e));
    let name = typed_call!(
        crate::geometry::FAMILY,
        0x00c4_bb40,
        crate::geometry::utilities::texture_name(e, crate::word_as(texture))
    );
    if name != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_d5e0,
            crate::nimain::viewer_strings::str_value(
                e,
                crate::word_as(label),
                crate::word_as(name)
            )
        )
        .addr()
    } else {
        let texture = e.mem.u32(slot(e));
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_d5a0,
            crate::nimain::viewer_strings::ptr_value(
                e,
                crate::word_as(label),
                crate::word_as(texture)
            )
        )
        .addr()
    }
}

fn texture_at(e: &Engine, this: u32, offset: u32, index: u32) -> u32 {
    let array = e.mem.u32(this.wrapping_add(offset));
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

fn strings_append(e: &mut Engine, strings: u32, string: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), string);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(
                e,
                crate::word_as(strings),
                crate::word_as(local)
            )
        );
    });
}

fn float_line(e: &mut Engine, strings: u32, label: u32, bits: u32) {
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d550,
        crate::nimain::viewer_strings::f32_value(
            e,
            crate::word_as(label),
            crate::word_as(x87_quiet_bits(bits))
        )
    )
    .addr();
    super::property::add_viewer_string(e, strings, text);
}
// Typed from 00b66850
pub fn destroy_arrays(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010AE0C0);
    for offset in [0xcu32, 0x10] {
        if e.mem.u8(base + 8) != 0 {
            let block = e.mem.u32(base + offset);
            if block != 0 {
                memory_free(e, block);
            }
        }
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base, VTABLE_0101DCE4);
    e.call(IMPORT_INTERLOCKED_DECREMENT, &args![OBJECT_COUNT_011F4400]);
}

// Typed from 00b669f0
pub fn destroy_effect_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010AE0C8);
    super::bs_shader::clear_pointer(e, base + 8);
    super::bs_shader::clear_pointer(e, base + 0x6c);
    let member = e.mem.u32(base + 0x6c);
    if member != 0 {
        super::bs_shader::release_reference(e, member);
    }
    let member = e.mem.u32(base + 8);
    if member != 0 {
        super::bs_shader::release_reference(e, member);
    }
    e.mem.set_u32(base, VTABLE_0101DCE4);
    e.call(IMPORT_INTERLOCKED_DECREMENT, &args![OBJECT_COUNT_011F4400]);
}

// Typed from 00b66ad0
pub fn load_texture_set(e: &mut Engine, this: Ptr, _unused_1: u32, texture_set: u32) {
    let base = this.addr();
    let set = if texture_set != 0 {
        texture_set
    } else {
        e.mem.u32(base + 0xa4)
    };
    let arrays = base + 0xac;
    for kind in 0..6u32 {
        let array = e.mem.u32(arrays + kind * 4);
        let texture = e.mem.u32(array);
        if texture != 0 {
            super::bs_shader::release_reference(e, texture);
            e.mem.set_u32(array, 0);
        }
    }

    if arrays == 0 || set == 0 {
        return;
    }
    for kind in 0..6u32 {
        let array = e.mem.u32(arrays + kind * 4);
        e.vcall(set, 0x90, &args![kind, array]);
    }
    let first = e.mem.u32(arrays);
    if e.mem.u32(first) != 0 {
        e.vcall(set, 0x8c, &args![0u32]);
    }
}

// Typed from 00b66db0
pub fn release_textures(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let renderer = e.global::<u32>(RENDERER_011F4748);
    for kind in 0..6u32 {
        let mut index = 0u32;
        let count = e.vcall(base, 0xe8, &args![]).u16();
        if count == 0 {
            continue;
        }
        loop {
            let texture = e.vcall(base, 0xf4, &args![kind, index]).u32();
            if texture != 0 {
                e.vcall(renderer, 0xe0, &args![texture, 0u32, 0u32]);
            }
            index += 1;
            let count = e.vcall(base, 0xe8, &args![]).u16();
            if index.cast_signed() >= i32::from(count) {
                break;
            }
        }
    }
}

// Typed from 00b66e20
pub fn depth_pass(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    if e.mem.u32(base + 0x100) == 0 {
        let flags = e.mem.u32(base + 0x20);
        let kind = if flags & 2 != 0 {
            0x1e8u32
        } else if flags & 0x1000 != 0 {
            0x1e9
        } else {
            0x1e7
        };
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
            .u32();
        let pass = if block != 0 {
            typed_call!(FAMILY, 0x00ba_8ec0, crate::shader::pass_list::construct_pass(e, crate::word_as(block), crate::word_as(geometry), crate::word_as(kind), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words block, geometry, kind, 1u32, 0u32, 0u32).addr()
        } else {
            0
        };
        e.mem.set_u32(base + 0x100, pass);
    }
    e.mem.u32(base + 0x100)
}

// Typed from 00b66f20
pub fn destroy_pointer(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr());
    if object != 0 {
        super::bs_shader::release_reference(e, object);
    }
}

// Typed from 00b66f50
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b7_1720,
        crate::scene_node::property::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010AE0D0);
    for offset in (0x84u32..=0xa0).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0xa4, 0);
    e.mem.set_u32(base + 0xd0, 0);
    e.mem.set_u32(base + 0xdc, 0);
    e.mem.set_u16(base + 0xa8, 2);
    for kind in 0..6u32 {
        let count = u32::from(e.mem.u16(base + 0xa8));
        let array = new_texture_array(e, texture_array_size(count), count);
        let slot = base + 0xac + kind * 4;
        e.mem.set_u32(slot, array);
        if e.mem.u16(base + 0xa8) == 0 {
            continue;
        }
        let mut index = 0u32;
        loop {
            let element = e.mem.u32(slot).wrapping_add(index.wrapping_mul(4));
            let texture = e.mem.u32(element);
            if texture != 0 {
                super::bs_shader::release_reference(e, texture);
                e.mem.set_u32(element, 0);
            }
            index += 1;
            if index.cast_signed() >= i32::from(e.mem.u16(base + 0xa8)) {
                break;
            }
        }
    }
    let bytes = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 2u32]).u32();
    e.mem.set_u32(base + 0xcc, bytes);
    e.mem.set_u8(bytes, 0);
    let bytes = e.mem.u32(base + 0xcc);
    e.mem.set_u8(bytes + 1, 0);
    let bytes = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 2u32]).u32();
    e.mem.set_u32(base + 0xc4, bytes);
    e.mem.set_u8(bytes, 0x1e);
    let bytes = e.mem.u32(base + 0xc4);
    e.mem.set_u8(bytes + 1, 0x1e);
    super::bs_shader::clear_pointer(e, base + 0xd0);
    super::bs_shader::clear_pointer(e, base + 0xdc);
    e.mem.set_u32(base + 0xe4, 0);
    e.mem.set_f32(base + 0xe0, 0.0);
    e.mem.set_u32(base + 0xd8, 3);
    e.mem.set_u32(base + 0xd4, 0);
    if e.global::<u8>(DEFAULT_FLAG_011FA00C) != 0 {
        set_flag(e, base, 0x20, 0x2000);
    }
    e.mem.set_u32(base + 0x100, 0);
    let value = e.global::<u32>(INITIAL_E8_0102918C);
    e.mem.set_u32(base + 0xe8, x87_quiet_bits(value));
    e.mem.set_u32(base + 0x1c, 8);
    e.mem.set_f32(base + 0xec, 1.0);
    this
}

// Typed from 00b67200
pub fn set_texture(e: &mut Engine, this: Ptr, kind: u32, index: u32, texture: u32) {
    let array = e.mem.u32(
        this.addr()
            .wrapping_add(kind.wrapping_mul(4))
            .wrapping_add(0xac),
    );
    super::bs_shader::assign_pointer(e, array.wrapping_add(index.wrapping_mul(4)), texture);
}

// Typed from 00b67290
pub fn set_diffuse(e: &mut Engine, this: Ptr, index: u32, texture: u32) {
    let array = e.mem.u32(this.addr() + 0xac);
    super::bs_shader::assign_pointer(e, array.wrapping_add(index.wrapping_mul(4)), texture);
}

// Typed from 00b672e0
pub fn set_normal(e: &mut Engine, this: Ptr, index: u32, texture: u32) {
    let array = e.mem.u32(this.addr() + 0xb0);
    super::bs_shader::assign_pointer(e, array.wrapping_add(index.wrapping_mul(4)), texture);
}

// Typed from 00b67330
pub fn set_glow(e: &mut Engine, this: Ptr, index: u32, texture: u32) {
    let array = e.mem.u32(this.addr() + 0xb4);
    super::bs_shader::assign_pointer(e, array.wrapping_add(index.wrapping_mul(4)), texture);
}

// Typed from 00b67380
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010AE0D0);
    let arrays = base + 0xac;
    if e.mem.u32(arrays) != 0 {
        let mut index = 0u32;
        for kind in 0..6u32 {
            let slot = arrays + kind * 4;
            if e.mem.u16(base + 0xa8) != 0 {
                loop {
                    let element = e.mem.u32(slot).wrapping_add(index.wrapping_mul(4));
                    let texture = e.mem.u32(element);
                    if texture != 0 {
                        super::bs_shader::release_reference(e, texture);
                        e.mem.set_u32(element, 0);
                    }
                    index += 1;
                    if index.cast_signed() >= i32::from(e.mem.u16(base + 0xa8)) {
                        break;
                    }
                }
            }
            let array = e.mem.u32(slot);
            index = 0;
            delete_texture_array(e, array);
        }
        let bytes = e.mem.u32(base + 0xcc);
        memory_free(e, bytes);
        let bytes = e.mem.u32(base + 0xc4);
        memory_free(e, bytes);
    }
    super::bs_shader::clear_pointer(e, base + 0xdc);
    e.mem.set_u32(base + 0xd4, 0);
    e.mem.set_f32(base + 0xe0, 0.0);
    super::bs_shader::clear_pointer(e, base + 0xd0);
    let pass = e.mem.u32(base + 0x100);
    if pass != 0 {
        typed_call!(
            FAMILY,
            0x00ba_8cd0,
            crate::shader::pass_list::destroy_pass(e, crate::word_as(pass))
        );
        memory_free(e, pass);
    }
    for offset in [0xdcu32, 0xd0, 0xa4] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            super::bs_shader::release_reference(e, object);
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_1410,
        crate::dispatch::lifecycle::destruct_8(e, crate::word_as(base))
    );
}

// Typed from 00b675c0
pub fn set_effect_data(e: &mut Engine, this: Ptr, data: u32) {
    super::bs_shader::assign_pointer(e, this.addr() + 0xdc, data);
    e.mem.set_u32(this.addr() + 0x38, 0);
}

// Typed from 00b67610
pub fn clone_property(e: &mut Engine, this: Ptr, clone_map: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x104)
    );
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00b6_6f50, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00b7_02b0,
        crate::shader::lod_stream::copy(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(clone_map)
        )
    );
    e.vcall(this.addr(), 0xd0, &args![clone]);
    clone
}

// Typed from 00b676a0
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr) {
    let source = this.addr();
    let dest = dest.addr();
    if e.mem.u16(dest + 0xa8) != e.mem.u16(source + 0xa8) {
        for kind in 0..6u32 {
            let slot = dest + 0xac + kind * 4;
            let array = e.mem.u32(slot);
            delete_texture_array(e, array);
            let count = u32::from(e.mem.u16(source + 0xa8));
            let array = new_texture_array(e, texture_array_size(count), count);
            e.mem.set_u32(slot, array);
        }
        let bytes = e.mem.u32(dest + 0xcc);
        memory_free(e, bytes);
        let bytes = e.mem.u32(dest + 0xc4);
        memory_free(e, bytes);
        let count = u32::from(e.mem.u16(source + 0xa8));
        let bytes = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, count]).u32();
        e.mem.set_u32(dest + 0xcc, bytes);
        let count = u32::from(e.mem.u16(source + 0xa8));
        let bytes = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, count]).u32();
        e.mem.set_u32(dest + 0xc4, bytes);
        let count = e.mem.u16(source + 0xa8);
        e.mem.set_u16(dest + 0xa8, count);
    }
    if e.mem.u16(source + 0xa8) != 0 {
        let mut index = 0u32;
        loop {
            for kind in 0..6u32 {
                let offset = 0xac + kind * 4;
                let dest_slot = e.mem.u32(dest + offset).wrapping_add(index.wrapping_mul(4));
                let source_slot = e
                    .mem
                    .u32(source + offset)
                    .wrapping_add(index.wrapping_mul(4));
                assign_from(e, dest_slot, source_slot);
            }
            let byte = e.mem.u8(e.mem.u32(source + 0xcc).wrapping_add(index));
            let at = e.mem.u32(dest + 0xcc).wrapping_add(index);
            e.mem.set_u8(at, byte);
            let byte = e.mem.u8(e.mem.u32(source + 0xc4).wrapping_add(index));
            let at = e.mem.u32(dest + 0xc4).wrapping_add(index);
            e.mem.set_u8(at, byte);
            index += 1;
            if index.cast_signed() >= i32::from(e.mem.u16(source + 0xa8)) {
                break;
            }
        }
    }
    assign_from(e, dest + 0xd0, source + 0xd0);
    let word = e.mem.u16(source + 0xc8);
    e.mem.set_u16(dest + 0xc8, word);
    let word = e.mem.u32(source + 0xd8);
    e.mem.set_u32(dest + 0xd8, word);
    assign_from(e, dest + 0xdc, source + 0xdc);
    let float = x87_quiet_bits(e.mem.u32(source + 0xe0));
    e.mem.set_u32(dest + 0xe0, float);
    for offset in [0xe4u32, 0xd4, 0x84, 0x88, 0x8c, 0x90] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(dest + offset, word);
    }
    for offset in [0x30u32, 0xe8, 0xec] {
        let float = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(dest + offset, float);
    }
    assign_from(e, dest + 0xa4, source + 0xa4);
}

// Typed from 00b67a40
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    let base = this.addr();
    if geometry.wrapping_add(0x9c) == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(geometry))
        );
    }
    let data = e.mem.u32(geometry + 0xb8);
    let already = e.mem.u32(base + 0x24) & 0x20 != 0;
    if e.mem.u32(data.wrapping_add(0x28)) != 0 || already {
        set_flag(e, base, 0x24, 0x20);
    } else {
        if already {
            e.mem.set_u32(base + 0x38, 0);
        }
        let flags = e.mem.u32(base + 0x24) & !0x20;
        e.mem.set_u32(base + 0x24, flags);
    }
    let data = e.mem.u32(geometry + 0xb8);
    if data != 0 && e.mem.u32(base + 0xd0) == 0 && e.mem.u32(base + 0x20) & 0x1000 == 0 {
        let skin = e.mem.u32(data + 0x30);
        let excluded = skin != 0 && e.vcall(skin, 8, &args![]).u32() == RTTI_011F4AAC;
        if !excluded && e.mem.u16(data + 0xc) & 0xf000 == 0 {
            let tangents = typed_call!(
                crate::geometry::FAMILY,
                0x00b5_4b60,
                crate::geometry::tangent::create_tangent_space(e, crate::word_as(geometry))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0xd0),
                    crate::word_as(tangents)
                )
            );
        }
    }
    if e.mem.u32(base + 0x20) & 0x0010_0000 != 0 {
        let first = e.mem.u32(base + 0xac);
        let empty = e.global::<u32>(EMPTY_TEXTURE_011F9528);
        super::bs_shader::assign_pointer(e, first, empty);
        e.vcall(base, 0xe4, &args![3u32]);
    }
    if e.mem.u32(base + 0x20) & 0x0004_0000 != 0 {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(geometry),
                crate::word_as(0u32)
            )
        );
        if property != 0 && e.global::<i32>(SHADER_LEVEL_011F91C0) < 5 {
            let bits = e.mem.u16(property + 0x18) & 0xfffe;
            e.mem.set_u16(property + 0x18, bits);
            e.mem.set_u8(property + 0x1a, 0x80);
        }
    }
    e.vcall(base, 0x108, &args![]);
    let flags = e.mem.u32(base + 0x20);
    let blended = flags & 0x800;
    if blended == 0 && flags & 0x1000_0000 == 0 {
        let second = e.mem.u32(base + 0xb8);
        if e.mem.u32(second) != 0 {
            let name = e.mem.u32(geometry + 8);
            e.call(WARN_005B5E40, &args![FORMAT_010AE238, name]);
            return true;
        }
    }
    if flags & 0x1000_0000 != 0 || blended != 0 {
        let second = e.mem.u32(base + 0xb8);
        if e.mem.u32(second) == 0 {
            let name = e.mem.u32(geometry + 8);
            e.call(WARN_005B5E40, &args![FORMAT_010AE1F0, name]);
        }
    }
    true
}

// Typed from 00b683e0
pub fn pass_count(e: &mut Engine, this: Ptr, geometry: u32) -> u16 {
    let allowed = e.mem.u8(BYTE_SWITCH_011F9427) == 0
        && e.mem.u32(SWITCH_011F95E4) != 0
        && e.mem.u8(SHADER_FLAGS_011F91D8) & 0x20 != 0
        && e.mem.i32(SHADER_LEVEL_011F91C0) >= 2;
    let flags = if allowed {
        e.mem.u32(PASS_FLAGS_010A91D8)
    } else {
        e.mem.u32(PASS_FLAGS_010A91D4)
    };
    e.with_stack(4, |e, local| {
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        e.vcall(
            this.addr(),
            0xa0,
            &args![geometry, flags, local, 0u32, accumulator, 0u32],
        );
        e.mem.u16(local.addr())
    })
}

// Typed from 00b68450
pub fn grow(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u16(base + 0xa8) >= 0xa {
        return;
    }
    let mut fresh = [0u32; 6];
    for slot in fresh.iter_mut() {
        let array = new_texture_array(e, 0x2c, 0xa);
        *slot = array;
        if e.mem.u16(base + 0xa8) != 0 {
            let mut element = array;
            let mut index = 0u32;
            loop {
                let texture = e.mem.u32(element);
                if texture != 0 {
                    super::bs_shader::release_reference(e, texture);
                    e.mem.set_u32(element, 0);
                }
                index += 1;
                element = element.wrapping_add(4);
                if index.cast_signed() >= i32::from(e.mem.u16(base + 0xa8)) {
                    break;
                }
            }
        }
    }
    for (kind, array) in fresh.iter().enumerate() {
        let slot = base + 0xac + u32::try_from(kind).unwrap() * 4;
        if e.mem.u16(base + 0xa8) != 0 {
            let mut index = 0u32;
            loop {
                let dest = array.wrapping_add(index * 4);
                let source = e.mem.u32(slot).wrapping_add(index * 4);
                assign_from(e, dest, source);
                index += 1;
                if index.cast_signed() >= i32::from(e.mem.u16(base + 0xa8)) {
                    break;
                }
            }
        }
        let old = e.mem.u32(slot);
        delete_texture_array(e, old);
        e.mem.set_u32(slot, *array);
    }
    let bytes = e.mem.u32(base + 0xcc);
    memory_free(e, bytes);
    let bytes = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xau32])
        .u32();
    let old = e.mem.u32(base + 0xc4);
    e.mem.set_u32(base + 0xcc, bytes);
    memory_free(e, old);
    let bytes = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xau32])
        .u32();
    e.mem.set_u32(base + 0xc4, bytes);
    e.mem.set_u16(base + 0xa8, 0xa);
}

// Typed from 00b68660
pub fn load_set_at(e: &mut Engine, this: Ptr, index: u32, texture_set: u32) {
    let base = this.addr();
    if e.mem.u16(base + 0xa8) < 0xa {
        typed_call!(FAMILY, 0x00b6_8450, grow(e, this));
    }
    let bytes = e.mem.u32(base + 0xcc);
    e.mem.set_u8(index.wrapping_add(bytes), 0);
    let bytes = e.mem.u32(base + 0xc4);
    e.mem.set_u8(index.wrapping_add(bytes), 0);
    for kind in 0..6u32 {
        let element = e
            .mem
            .u32(base + 0xac + kind * 4)
            .wrapping_add(index.wrapping_mul(4));
        if texture_set != 0 {
            e.vcall(texture_set, 0x90, &args![kind, element]);
        } else {
            super::bs_shader::clear_pointer(e, element);
        }
        if kind == 1 {
            let array = e.mem.u32(base + 0xac + kind * 4);
            let texture = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
            if let Some(flag) = texture_kind_flag(e, texture) {
                let bytes = e.mem.u32(base + 0xcc);
                e.mem.set_u8(index.wrapping_add(bytes), flag);
            }
        }
    }
    let first = e.mem.u32(base + 0xac);
    let mut leading = 0u16;
    loop {
        if e.mem.u32(first.wrapping_add(u32::from(leading) * 4)) == 0 {
            break;
        }
        leading += 1;
        if leading >= 9 {
            break;
        }
    }
    let last = if leading > 0 { leading - 1 } else { 0 };
    e.mem.set_u16(base + 0xc8, last);
}

// Typed from 00b68770
pub fn set_refraction(
    e: &mut Engine,
    object: u32,
    flag: u32,
    power: u32,
    fire: u32,
    period: u32,
    second: u32,
) {
    if object == 0 {
        return;
    }
    if e.vcall(object, SLOT_IS_TRI_BASED_GEOM, &args![]).u32() != 0 {
        let property = e.mem.u32(object.wrapping_add(0xa8));
        if property == 0 {
            return;
        }
        let kind = e.mem.i32(property.wrapping_add(0x1c));
        if !(8..=0xc).contains(&kind) {
            return;
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(property), 0xf, crate::word_as(flag)); words property, 0xfu32, flag);
        let both = u32::from(super::low8(flag) != 0 && super::low8(fire) != 0);
        typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(property), 0x10, crate::word_as(both)); words property, 0x10u32, both);
        let both = u32::from(super::low8(flag) != 0 && super::low8(second) != 0);
        typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(property), 0x24, crate::word_as(both)); words property, 0x24u32, both);
        typed_call!(
            FAMILY,
            0x00b6_6700,
            crate::shader::lighting_slots::set_strength(
                e,
                crate::word_as(property),
                crate::word_as(x87_quiet_bits(power))
            )
        );
        if super::low8(fire) != 0 {
            let whole = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(period)); registers x87_load32(period)).u32();
            e.mem.set_u32(property.wrapping_add(0xe4), whole);
        }
        return;
    }
    let node = e.vcall(object, SLOT_IS_NODE, &args![]).u32();
    if node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node.wrapping_add(0xa6)));
    let mut index = 0u32;
    while index < count {
        let buffer = e.mem.u32(node.wrapping_add(0xa0));
        let child = e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            typed_call!(
                FAMILY,
                0x00b6_8770,
                set_refraction(
                    e,
                    child,
                    flag,
                    x87_quiet_bits(power),
                    fire,
                    x87_quiet_bits(period),
                    second
                )
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00b68880
pub fn choose_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    let base = this.addr();
    let has = |e: &mut Engine, number: u32| {
        typed_call!(crate::render::FAMILY, 0x004a_2020, crate::render::passes::has_flag(e, crate::word_as(base), crate::word_as(number)); registers base, number).u8() != 0
    };
    if geometry == 0 || e.vcall(geometry, 0x30, &args![]).u32() != 0 {
        e.mem.set_u32(base + 0x58, 0);
        return 0;
    }
    if geometry.wrapping_add(0x9c) == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(geometry))
        );
    }
    if e.mem.u32(base + 0x24) & 2 != 0 || e.mem.u32(base + 0x20) & 0x4000 != 0 {
        e.mem.set_u32(base + 0x58, 1);
        return 0;
    }
    if e.mem.u32(base + 0x20) & 0x800 != 0 {
        if e.global::<u8>(SWITCH_011F94A6) != 0
            && (has(e, 0x1c)
                || typed_call!(crate::multibound::FAMILY, 0x0045_bad0, crate::multibound::getters::is_exactly(e, crate::word_as(LIST_012007B0), crate::word_as(base)); registers LIST_012007B0, base).u8() != 0
                || e.global::<u8>(SWITCH_011F9422) != 0)
        {
            return make_skin_property(e, base);
        }
        e.mem.set_u32(base + 0x58, 0xf);
        if has(e, 0x1a) || has(e, 0x1b) {
            set_flag(e, base, 0x20, 0x20);
        }
        return 0;
    }
    if has(e, 0x12) {
        return make_skin_property(e, base);
    }
    let wants = has(e, 0x13);
    let mut property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(0u32)
        )
    );
    let mut skip_to_end = false;
    if property == 0 {
        if !wants {
            skip_to_end = true;
        } else {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x1c)
            );
            property = if block != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_91c0,
                    crate::cell_refs::operations::ni_alpha_property_construct(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            } else {
                0
            };
            let bits = e.mem.u16(property.wrapping_add(0x18)) & 0xfffe;
            e.mem.set_u16(property.wrapping_add(0x18), bits);
        }
    }
    if !skip_to_end {
        if e.mem.u8(property + 0x18) & 1 != 0 || has(e, 0x1a) || has(e, 0x1b) {
            set_flag(e, base, 0x20, 0x20);
        }
        if e.mem.u8(property + 0x18) & 1 != 0 && e.global::<u8>(SWITCH_011F9422) != 0 {
            return make_skin_property(e, base);
        }
    }
    if has(e, 0x1a) || has(e, 0x1b) {
        if e.global::<u8>(SWITCH_011F9422) != 0 {
            return make_skin_property(e, base);
        }
        set_flag(e, base, 0x20, 0x20);
    }
    if e.global::<u8>(SWITCH_011F94A6) != 0 {
        let mut controller = e.mem.u32(geometry + 0xc);
        while controller != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x0045_bad0,
                crate::multibound::getters::is_exactly(
                    e,
                    crate::word_as(LIST_011F3728),
                    crate::word_as(controller)
                )
            );
            controller = e.mem.u32(controller + 0x30);
        }
    }
    0
}

// Typed from 00b68b10
pub fn update_flags(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x20) & 0x0002_0000 == 0 {
        let mut wanted = u8::from(e.mem.u32(base + 0x20) & 0x80 != 0);
        let first = e.mem.u32(e.mem.u32(base + 0xb0));
        if let Some(flag) = texture_kind_flag(e, first) {
            wanted |= flag;
        }
        if wanted != 0 {
            set_flag(e, base, 0x20, 1);
        } else {
            clear_flag(e, base, 0x20, 1);
        }
        let second = e.mem.u32(base + 0xb0);
        let _ = e.mem.u32(second + 4);
        if e.mem.u16(base + 0xa8) != 0 {
            let mut index = 0u32;
            loop {
                let texture = e.mem.u32(e.mem.u32(base + 0xb0).wrapping_add(index * 4));
                if let Some(flag) = texture_kind_flag(e, texture) {
                    let bytes = e.mem.u32(base + 0xcc);
                    e.mem.set_u8(index.wrapping_add(bytes), flag);
                }
                index += 1;
                if index.cast_signed() >= i32::from(e.mem.u16(base + 0xa8)) {
                    break;
                }
            }
        }
    }
    clear_flag(e, base, 0x20, 0x100);
}

// Typed from 00b68c10
pub fn passes(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    let refraction = f32::from_bits(e.mem.u32(base + 0xe0));
    if 0.0 < refraction {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00ba_97b0,
        crate::shader::pass_list::ensure_water_fog(e, crate::word_as(this), 1)
    );
    let list = e.mem.u32(base + 0x50);
    if e.mem.u32(list.wrapping_add(0x10)) != 0 {
        return e.mem.u32(base + 0x50);
    }
    let state = e.mem.u32(geometry.wrapping_add(0x9c));
    let skinned = state != 0 && (e.mem.u16(state.wrapping_add(0x18)) >> 9) & 1 != 0;
    let second = e.mem.u8(base + 0x24) & 0x20 != 0;
    let pass_enum: u32 = if e.mem.u8(base + 0x20) & 2 != 0 {
        match (second, skinned) {
            (true, true) => 0x2eb,
            (true, false) => 0x2e5,
            (false, true) => 0x2df,
            (false, false) => 0x2d9,
        }
    } else {
        match (second, skinned) {
            (true, true) => 0x2ea,
            (true, false) => 0x2e4,
            (false, true) => 0x2de,
            (false, false) => 0x2d8,
        }
    };
    typed_call!(
        FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(list),
            crate::word_as(geometry),
            crate::word_as(pass_enum),
            1,
            0,
            0,
            0,
            0,
            0
        )
    );
    e.mem.u32(base + 0x50)
}

// Typed from 00b68d30
pub fn load_normal(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let second = e.mem.u32(base + 0xb0);
    if e.mem.u32(second) == 0 {
        let texture = e.global::<u32>(DEFAULT_TEXTURE_011F9510);
        e.vcall(base, 0x100, &args![0u32, texture]);
    }
}

// Typed from 00b68d50
pub fn create(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x104)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00b6_6f50, construct(e, Ptr::new(block))).addr()
}

// Typed from 00b68dc0
pub fn load(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b7_0260,
        crate::shader::lod_stream::load(e, crate::word_as(base), crate::word_as(stream))
    );
    e.with_stack(8, |e, frame| {
        let slot = frame.addr();
        let local = slot + 4;
        e.mem.set_u32(slot, stream);
        e.mem.set_u32(slot, 4);
        stream_read(e, stream, base + 0xd8, 4, slot);
        e.call(STREAM_STEP_00A645B0, &args![stream]);
        if e.mem.u32(stream + 4) < 0x17 {
            e.mem.set_u32(local, 1);
            stream_read(e, stream, slot, 1, local);
        }
        for offset in [0xe0u32, 0xe4, 0xe8, 0xec] {
            e.mem.set_u32(slot, 4);
            stream_read(e, stream, base + offset, 4, slot);
        }
    });
}

// Typed from 00b68ed0
pub fn save(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00bb_7160,
        crate::shader::misc::shader_property_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    stream_write_word(e, stream, base + 0xd8);
    let set = e.mem.u32(base + 0xa4);
    e.vcall(stream, 0x30, &args![set]);
    for offset in [0xe0u32, 0xe4, 0xe8, 0xec] {
        stream_write_word(e, stream, base + offset);
    }
}

// Typed from 00b68fe0
pub fn post_link(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8be0,
        crate::shader::base_property::post_link(e, crate::word_as(base), crate::word_as(stream))
    );
    if e.mem.u32(base + 0x20) & 0x0100_0000 == 0 {
        if e.mem.u32(base + 0xa4) == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x38)
            );
            let set = if block != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0051_d0d0,
                    crate::forms::operations::bs_shader_texture_set_bs_shader_texture_set(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0xa4),
                    crate::word_as(set)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00b6_6ad0,
            load_texture_set(e, this, stream + 0xe0, 0)
        );
    }
    let value = x87_quiet_bits(e.mem.u32(base + 0xe0));
    let limit = e.global::<f64>(LOWER_LIMIT_01012060);
    let kept = if f64::from(f32::from_bits(value)) < limit {
        0.0f32.to_bits()
    } else if 1.0 > f32::from_bits(value) {
        value
    } else {
        1.0f32.to_bits()
    };
    e.mem.set_u32(base + 0xe0, kept);
}

// Typed from 00b690d0
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b7_1450,
        crate::shader::unlit::lighting_strings(e, crate::word_as(this), crate::word_as(strings))
    );
    let class_name = e.mem.u32(CLASS_RTTI_011FA010);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d330,
        crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name))
    )
    .addr();
    super::property::add_viewer_string(e, strings, text);
    if e.mem.u32(base + 0x20) & 0x4000 == 0 {
        let text = texture_line(e, base, 0xac, 0, LABEL_BASE_DIFF);
        super::property::add_viewer_string(e, strings, text);
        let text = texture_line(e, base, 0xb0, 0, LABEL_BASE_NORMAL);
        super::property::add_viewer_string(e, strings, text);
        if texture_at(e, base, 0xac, 1) != 0 {
            let text = texture_line(e, base, 0xac, 1, LABEL_MULTI_DIFF);
            strings_append(e, strings, text);
        }
        if texture_at(e, base, 0xb0, 1) != 0 {
            let text = texture_line(e, base, 0xb0, 1, LABEL_MULTI_NORMAL);
            strings_append(e, strings, text);
        }
    } else {
        let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(LABEL_LANDSCAPE_TEXTURING), crate::word_as(1u32)); words LABEL_LANDSCAPE_TEXTURING, 1u32).addr();
        super::property::add_viewer_string(e, strings, text);
        let count = u32::from(e.mem.u16(base + 0xa8));
        let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d490, crate::nimain::viewer_strings::u16_value(e, crate::word_as(LABEL_LANDSCAPE_TEXTURES), crate::word_as(count)); words LABEL_LANDSCAPE_TEXTURES, count).addr();
        super::property::add_viewer_string(e, strings, text);
        for layer in 0..9u32 {
            if texture_at(e, base, 0xac, layer) == 0 {
                continue;
            }
            let text = texture_line(e, base, 0xac, layer, LABEL_BASE_TEX);
            super::property::add_viewer_string(e, strings, text);
            if texture_at(e, base, 0xb0, layer) != 0 {
                let text = texture_line(e, base, 0xb0, layer, LABEL_NORMAL_MAP);
                strings_append(e, strings, text);
            }
            let speculars = e.mem.u32(base + 0xcc);
            if e.mem.u8(speculars.wrapping_add(layer)) != 0 {
                let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(LABEL_SPECULAR), crate::word_as(1u32)); words LABEL_SPECULAR, 1u32).addr();
                super::property::add_viewer_string(e, strings, text);
            }
            if texture_at(e, base, 0xb4, layer) != 0 {
                let text = texture_line(e, base, 0xb4, layer, LABEL_GLOW_MAP);
                strings_append(e, strings, text);
            }
        }
    }
    for (offset, label) in [
        (0xb8u32, LABEL_HEIGHTMAP),
        (0xb4, LABEL_GLOW_SKIN_HAIR),
        (0xbc, LABEL_ENVMAP),
        (0xc0, LABEL_ENVMAP_MASK),
    ] {
        if texture_at(e, base, offset, 0) != 0 {
            let text = texture_line(e, base, offset, 0, label);
            super::property::add_viewer_string(e, strings, text);
        }
    }
    if e.vcall(base, 0xe0, &args![]).u32() == 0 {
        let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(LABEL_CLAMP), crate::word_as(1u32)); words LABEL_CLAMP, 1u32).addr();
        super::property::add_viewer_string(e, strings, text);
    }
    let flags = e.mem.u32(base + 0x20);
    if flags & 0x8000 != 0 {
        let power = e.mem.u32(base + 0xe0);
        float_line(e, strings, LABEL_REFRACTION_POWER, power);
    } else if flags & 0x10000 != 0 {
        let power = e.mem.u32(base + 0xe0);
        float_line(e, strings, LABEL_REFRACTION_POWER, power);
        let period = e.mem.u32(base + 0xe4);
        let text = typed_call!(
            crate::nimain::FAMILY,
            0x00a7_d4d0,
            crate::nimain::viewer_strings::i32_value(
                e,
                crate::word_as(LABEL_REFRACTION_PERIOD),
                crate::word_as(period)
            )
        )
        .addr();
        super::property::add_viewer_string(e, strings, text);
    }
    if e.mem.u8(base + 0x20) & 1 != 0 {
        let lod = e.vcall(base, 0x10c, &args![]).f64();
        float_line(e, strings, LABEL_SPECULAR_LOD, x87_store32(lod));
    }
    if e.mem.u32(base + 0x20) & 0x80 != 0 {
        let lod = e.vcall(base, 0x110, &args![]).f64();
        float_line(e, strings, LABEL_ENVMAP_LOD, x87_store32(lod));
    }
    let data = e.mem.u32(base + 0xdc);
    if data == 0 {
        return;
    }
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d5a0,
        crate::nimain::viewer_strings::ptr_value(
            e,
            crate::word_as(LABEL_TEX_EFFECT_DATA),
            crate::word_as(data)
        )
    )
    .addr();
    super::property::add_viewer_string(e, strings, text);
    for (offset, label) in TEX_EFFECT_LINES {
        let data = e.mem.u32(base + 0xdc);
        let value = e.mem.u32(data.wrapping_add(offset));
        float_line(e, strings, label, value);
    }
}

// Typed from 00b69be0
pub fn create_renderer_property(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    let data = e.mem.u32(geometry + 0xb8);
    let vertices = u32::from(e.mem.u16(data + 8));
    let tangents = e.mem.u32(base + 0xd0);
    if tangents != 0
        && e.mem.u32(tangents + 0xc) != 0
        && e.mem.u32(tangents + 0x10) != 0
        && e.mem.u16(data + 0xc) & 0xf000 == 0
    {
        let size = (vertices * 3).checked_mul(0xc).unwrap_or(u32::MAX);
        let buffer = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        let first_array = e.mem.u32(data + 0x24);
        let tangents = e.mem.u32(base + 0xd0);
        let binormals = e.mem.u32(tangents + 0x10);
        let tangent_list = e.mem.u32(tangents + 0xc);
        let part = vertices * 12;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(buffer),
                crate::word_as(first_array),
                crate::word_as(part)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(buffer + part),
                crate::word_as(binormals),
                crate::word_as(part)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(buffer + vertices * 24),
                crate::word_as(tangent_list),
                crate::word_as(part)
            )
        );
        memory_free(e, first_array);
        let keep = u32::from(e.mem.u16(data + 0xc) & 1);
        let (word_2c, word_28, word_20) = (
            e.mem.u32(data + 0x2c),
            e.mem.u32(data + 0x28),
            e.mem.u32(data + 0x20),
        );
        typed_call!(
            crate::geometry::FAMILY,
            0x00a6_6bb0,
            crate::geometry::data::replace_data(
                e,
                crate::word_as(data),
                crate::word_as(vertices),
                crate::word_as(word_20),
                crate::word_as(buffer),
                crate::word_as(word_28),
                crate::word_as(word_2c),
                crate::word_as(keep),
                0x1000
            )
        );
    }
    let extra = e.mem.u32(geometry + 0x18);
    if extra == 0 {
        return 0;
    }
    let name = e.global::<u32>(EXTRA_DATA_NAME_011F94BC);
    let entry = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(extra), crate::word_as(name))
    )
    .addr();
    if entry == 0 {
        return 0;
    }
    let block_data = e.mem.u32(entry + 0xc);
    e.mem.set_u32(base + 0xd4, block_data);
    if block_data != 0 {
        set_flag(e, base, 0x20, 0x4000);
    } else {
        clear_flag(e, base, 0x20, 0x4000);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x2c)
    );
    let added = if block != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0053_7bf0, crate::cell_refs::tesland::ni_additional_geometry_data_ni_additional_geometry_data(e, crate::word_as(block), crate::word_as(vertices)); words block, vertices)
    } else {
        0
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_2ca0,
        crate::nimain::additional_geometry_data::set_data_block_count(e, crate::word_as(added), 2)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_30e0,
        crate::nimain::additional_geometry_data::set_data_stream_count(e, crate::word_as(added), 2)
    );
    let block_data = e.mem.u32(base + 0xd4);
    typed_call!(crate::nimain::FAMILY, 0x00a7_2bb0, crate::nimain::additional_geometry_data::set_data_block(e, crate::word_as(added), 1, crate::word_as(block_data), crate::word_as(vertices << 5), crate::word_as(0u32)); words added, 1u32, block_data, vertices << 5, 0u32);
    typed_call!(crate::nimain::FAMILY, 0x00a7_26a0, crate::nimain::additional_geometry_data::set_data_stream(e, crate::word_as(added), 0, 1, 0, 4, crate::word_as(vertices), 0x10, 0x20); words added, 0u32, 1u32, 0u32, 4u32, vertices, 0x10u32, 0x20u32);
    typed_call!(crate::nimain::FAMILY, 0x00a7_26a0, crate::nimain::additional_geometry_data::set_data_stream(e, crate::word_as(added), 1, 1, 0x10, 4, crate::word_as(vertices), 0x10, 0x20); words added, 1u32, 1u32, 0x10u32, 4u32, vertices, 0x10u32, 0x20u32);
    e.mem.set_u32(entry + 0x10, 0);
    e.mem.set_u32(entry + 0xc, 0);
    let name = e.global::<u32>(EXTRA_DATA_NAME_011F94BC);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_be90,
        crate::nimain::object_net::remove_extra_data(
            e,
            crate::word_as(geometry),
            crate::word_as(name)
        )
    );
    added
}
