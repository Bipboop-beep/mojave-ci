//! BSShaderData: build and attach the shader, material and alpha properties of a mesh.
use super::{
    bs_shader::{assign_pointer, release_reference},
    sky_property, unlit, FAMILY,
};
use crate::{cell_refs, crt, dispatch, magic, nimain, word_as};
use engine_core::prelude::*;
use engine_core::x87::{x87_quiet, x87_quiet_bits};

const DEFAULT_COLOR: u32 = 0x011f_4998;
const SHININESS_DEFAULT: u32 = 0x0101_7b78;
const PARALLAX_PASSES_DEFAULT: u32 = 0x0101_e570;
const SHADER_BY_KIND: u32 = 0x011a_e5a8;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const ALPHA_PROPERTY_VTABLE: u32 = 0x0101_62dc;

fn attach(e: &mut Engine, geometry: u32, property: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9410,
        cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            word_as(geometry),
            word_as(property)
        )
    );
}

fn set_file_name(e: &mut Engine, this: Ptr, property: u32, offset: u32) {
    let set = e.mem.u32(this.addr() + 0xa8);
    let texture = e.vcall(set, 0x8c, &args![0u32]).u32();
    let name = if texture == 0 {
        e.mem.u32(EMPTY_FIXED_STRING)
    } else {
        e.call(0x00a5_b690, &args![texture]).u32()
    };
    typed_call!(
        magic::FAMILY,
        0x0040_37f0,
        magic::effect_processing::bs_string_set(
            e,
            word_as(property.wrapping_add(offset)),
            word_as(name),
            0u32
        )
    );
    if name != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(0x00fd_f1c4, &args![name.wrapping_sub(8)]);
    }
}

fn set_property_flag(e: &mut Engine, property: u32, offset: u32, bit: u32, on: bool) {
    if on {
        unlit::set_flag(e, property, offset, bit);
    } else {
        if e.mem.u32(property + offset) & bit != 0 {
            e.mem.set_u32(property + 0x38, 0);
        }
        let flags = e.mem.u32(property + offset);
        e.mem.set_u32(property + offset, flags & !bit);
    }
}

// Typed from 00baf120
pub fn new_property(e: &mut Engine, this: Ptr) -> u32 {
    let kind = e.mem.u32(this.addr());
    let size = match kind {
        0..=2 => 0x104u32,
        3 => 0x150,
        4 => 0x80,
        5 => 0x70,
        6 => 0x90,
        7 => 0x98,
        8 => 0xb0,
        9 => 0x108,
        _ => return 0,
    };
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, size));
    if block == 0 {
        return 0;
    }
    match kind {
        0..=2 => engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6f50, crate::shader::lighting_textures::construct(e, crate::word_as(block))).addr(),
        3 => engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_abb0, crate::shader::water_init::construct(e, crate::word_as(block))).addr(),
        4 => typed_call!(FAMILY, 0x00b6_fc90, unlit::construct(e, word_as(block))).addr(),
        5 => typed_call!(
            dispatch::FAMILY,
            0x00bc_37b0,
            dispatch::runtime_objects::volumetric_fog_shader_property_construct(e, word_as(block))
        )
        .addr(),
        6 => typed_call!(
            FAMILY,
            0x00ba_eb80,
            sky_property::construct(e, word_as(block))
        )
        .addr(),
        7 => typed_call!(
            FAMILY,
            0x00b6_0cb0,
            super::grass::construct(e, Ptr::new(block))
        )
        .addr(),
        8 => engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr(),
        _ => typed_call!(
            dispatch::FAMILY,
            0x00c0_5880,
            dispatch::methods::ni_rtti_construct(e, word_as(block))
        )
        .addr(),
    }
}

// Typed from 00baf3c0
pub fn construct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [
        0x04u32, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x78, 0x7c, 0x80, 0x98, 0x9c, 0xa0, 0xa4,
    ] {
        e.mem.set_f32(base + offset, 0.0);
    }
    let shininess = x87_quiet(e.global::<f32>(SHININESS_DEFAULT));
    e.mem.set_u32(base, 0);
    for offset in [0x04u32, 0x10] {
        for word in 0..3 {
            let value = e.mem.u32(DEFAULT_COLOR + 4 * word);
            e.mem.set_u32(base + offset + 4 * word, value);
        }
    }
    e.mem.set_f32(base + 0x1c, shininess);
    e.mem.set_f32(base + 0x20, 1.0);
    e.mem.set_f32(base + 0x24, 1.0);
    e.mem.set_u32(base + 0x28, 0);
    e.mem.set_u32(base + 0x2c, 0);
    e.mem.set_f32(base + 0x58, 0.0);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x34, 0);
    e.mem.set_f32(base + 0x70, 1.0);
    e.mem.set_u8(base + 0x38, 0);
    let passes = x87_quiet(e.global::<f32>(PARALLAX_PASSES_DEFAULT));
    e.mem.set_u32(base + 0x3c, 6);
    e.mem.set_f32(base + 0x74, passes);
    e.mem.set_u32(base + 0x40, 7);
    e.mem.set_u8(base + 0x44, 0);
    e.mem.set_u32(base + 0x48, 4);
    for offset in 0x4cu32..=0x54 {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u8(base + 0x55, 1);
    e.mem.set_u8(base + 0x56, 1);
    e.mem.set_u8(base + 0x57, 0);
    e.mem.set_u8(base + 0x5c, 0);
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x64, 0);
    e.mem.set_u32(base + 0x68, 0);
    e.mem.set_u8(base + 0x6c, 0);
    e.mem.set_u8(base + 0x6d, 0);
    for word in 0..3 {
        let value = e.mem.u32(DEFAULT_COLOR + 4 * word);
        e.mem.set_u32(base + 0x78 + 4 * word, value);
    }
    e.mem.set_f32(base + 0x84, shininess);
    e.mem.set_f32(base + 0x8c, 1.0);
    e.mem.set_u8(base + 0x88, 0);
    e.mem.set_u8(base + 0x89, 0);
    e.mem.set_u8(base + 0x8a, 0);
    e.mem.set_u32(base + 0xa8, 0);
    e.mem.set_u32(base + 0xac, 0);
    e.mem.set_u16(base + 0xb0, 0);
    e.mem.set_u32(base + 0xb4, 3);
}

// Typed from 00baf580
pub fn texture_alpha(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0xa8) == 0 {
        return;
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for slot in 0..6u32 {
            e.mem.set_u32(local, 0);
            let set = e.mem.u32(base + 0xa8);
            e.vcall(set, 0x90, &args![slot, local]);
            let texture = e.mem.u32(local);
            if texture != 0 {
                let record = e.mem.u32(texture + 0x24);
                let block = if record != 0 { record + 0x14 } else { 0 };
                let format = e.mem.u32(block + 4);
                if format == 5 || format == 6 {
                    e.mem.set_u8(base + 0xac + slot, 1);
                }
            }
            if texture != 0 {
                release_reference(e, texture);
            }
        }
    });
}

// Typed from 00baf640
pub fn flags(e: &mut Engine, this: Ptr, property: u32, geometry: u32) {
    let base = this.addr();
    let skinned = e.vcall(geometry, 0x18, &args![]).u32() != 0 && e.mem.u32(geometry + 0xbc) != 0;
    set_property_flag(e, property, 0x20, 2, skinned);
    let byte = |e: &Engine, offset: u32| e.mem.u8(base + offset) != 0;
    set_property_flag(e, property, 0x20, 8, byte(e, 0x4d));
    set_property_flag(e, property, 0x20, 0x80, byte(e, 0x88));
    set_property_flag(e, property, 0x20, 0x80000, e.mem.u32(base + 0x30) != 0);
    set_property_flag(e, property, 0x20, 0x100, byte(e, 0xac));
    set_property_flag(e, property, 0x20, 0x400, e.mem.u32(base) == 1);
    for (offset, bit) in [
        (0x6cu32, 0x800u32),
        (0x6d, 0x1000_0000),
        (0x4e, 0x1000),
        (0x57, 0x8000),
        (0x5c, 0x10000),
    ] {
        set_property_flag(e, property, 0x20, bit, byte(e, offset));
    }
    set_property_flag(e, property, 0x20, 0x40000, e.mem.u32(base) == 2);
    for (offset, word, bit) in [
        (0x4fu32, 0x20u32, 0x0200_0000u32),
        (0x50, 0x20, 0x0400_0000),
        (0x50, 0x20, 0x0800_0000),
        (0x56, 0x20, 0x8000_0000),
        (0x55, 0x24, 1),
        (0x52, 0x20, 0x10_0000),
        (0x53, 0x24, 8),
        (0x54, 0x24, 0x8000),
        (0x94, 0x20, 0x40),
        (0xad, 0x20, 1),
        (0x89, 0x20, 0x2_0000),
        (0x8a, 0x20, 0x20_0000),
        (0x51, 0x20, 0x2000_0000),
    ] {
        set_property_flag(e, property, word, bit, byte(e, offset));
    }
    let scale = x87_quiet(e.mem.f32(base + 0x8c));
    e.mem.set_f32(property + 0x30, scale);
}

// Typed from 00bafd50
pub fn sky(e: &mut Engine, this: Ptr, property: u32) {
    let base = this.addr();
    if e.mem.u32(base + 0xa8) == 0 {
        return;
    }
    set_file_name(e, this, property, 0x74);
    let clamp = e.mem.u32(base + 0xb4);
    e.vcall(property, 0xd0, &args![clamp]);
}

// Typed from 00bb0040
pub fn add_shader(e: &mut Engine, this: Ptr, geometry: u32) {
    let base = this.addr();
    let property = typed_call!(FAMILY, 0x00ba_f120, new_property(e, this));
    if property == 0 {
        return;
    }
    typed_call!(FAMILY, 0x00ba_f580, texture_alpha(e, this));
    typed_call!(FAMILY, 0x00ba_f640, flags(e, this, property, geometry));
    let kind = e.mem.i32(property + 0x1c);
    if (8..=12).contains(&kind) {
        typed_call!(FAMILY, 0x00ba_fa80, texture_set(e, this, property));
        typed_call!(FAMILY, 0x00ba_f520, lighting(e, this, property));
    }
    if e.mem.u32(property + 0x1c) == 0x15 {
        typed_call!(FAMILY, 0x00ba_faf0, set_unlit_values(e, this, property));
    }
    if e.mem.u32(property + 0x1c) == 0x16 {
        for word in 0..4 {
            let value = x87_quiet(e.mem.f32(base + 0x78 + 4 * word));
            e.mem.set_f32(property + 0x60 + 4 * word, value);
        }
    }
    if e.mem.u32(property + 0x1c) == 4 {
        typed_call!(FAMILY, 0x00ba_fcb0, water(e, this, property));
    }
    if e.mem.u32(property + 0x1c) == 0xd {
        typed_call!(FAMILY, 0x00ba_fd50, sky(e, this, property));
        let sky = e.mem.u32(base + 0x90);
        e.mem.set_u32(property + 0x8c, sky);
    }
    if e.mem.u32(property + 0x1c) == 0x13 {
        typed_call!(FAMILY, 0x00ba_fc00, tile(e, this, property));
    }
    if e.mem.u32(property + 0x1c) == 7 {
        typed_call!(FAMILY, 0x00ba_fa80, texture_set(e, this, property));
        typed_call!(FAMILY, 0x00ba_f520, lighting(e, this, property));
    }
    let kind = e.mem.u32(base);
    let shader = e.mem.u32(SHADER_BY_KIND.wrapping_add(kind.wrapping_mul(4)));
    e.mem.set_u32(property + 0x58, shader);
    attach(e, geometry, property);
}

// Typed from 00bb0180
pub fn convert_geometry(e: &mut Engine, this: Ptr, geometry: u32, flags: u8) {
    if flags & 1 != 0 {
        typed_call!(FAMILY, 0x00bb_0040, add_shader(e, this, geometry));
    }
    if flags & 2 != 0 {
        typed_call!(FAMILY, 0x00ba_fe10, add_material(e, this, geometry));
    }
    if flags & 4 != 0 {
        typed_call!(FAMILY, 0x00ba_ff20, add_alpha(e, this, geometry));
    }
}

// Typed from 00baf520
pub fn lighting(e: &mut Engine, this: Ptr, property: u32) {
    let base = this.addr();
    let value = x87_quiet_bits(e.mem.u32(base + 0x58));
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6700,
        crate::shader::lighting_slots::set_strength(
            e,
            crate::word_as(property),
            crate::word_as(value)
        )
    );
    let v = e.mem.u32(base + 0x60);
    e.mem.set_u32(property.wrapping_add(0xe4), v);
    let v = x87_quiet_bits(e.mem.u32(base + 0x74));
    e.mem.set_u32(property.wrapping_add(0xe8), v);
    let v = x87_quiet_bits(e.mem.u32(base + 0x70));
    e.mem.set_u32(property.wrapping_add(0xec), v);
    for offset in [0x64u32, 0x68] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            e.vcall(object, 0x98, &args![property]);
        }
    }
}

// Typed from 00bafa80
pub fn texture_set(e: &mut Engine, this: Ptr, property: u32) {
    let set = e.mem.u32(this.addr() + 0xa8);
    assign_pointer(e, property.wrapping_add(0xa4), set);
    let clamp = e.mem.u32(this.addr() + 0xb4);
    e.vcall(property, 0xe4, &args![clamp]);
}

// Typed from 00bafaf0
pub fn set_unlit_values(e: &mut Engine, this: Ptr, property: u32) {
    if e.mem.u32(this.addr() + 0xa8) != 0 {
        set_file_name(e, this, property, 0x64);
        let clamp = e.mem.u32(this.addr() + 0xb4);
        e.vcall(property, 0xd0, &args![clamp]);
    }
    unlit::copy_falloff(e, property, this.addr() + 0x98);
}

// Typed from 00bafc00
pub fn tile(e: &mut Engine, this: Ptr, property: u32) {
    if e.mem.u32(this.addr() + 0xa8) == 0 {
        return;
    }
    set_file_name(e, this, property, 0x94);
    let clamp = e.mem.u32(this.addr() + 0xb4);
    e.mem.set_u32(property.wrapping_add(0x8c), clamp);
}

// Typed from 00bafcb0
pub fn water(e: &mut Engine, this: Ptr, property: u32) {
    if e.mem.u32(this.addr() + 0xa8) == 0 {
        return;
    }
    set_file_name(e, this, property, 0x88);
}

// Typed from 00bafe10
pub fn add_material(e: &mut Engine, this: Ptr, geometry: u32) {
    let base = this.addr();
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x4cu32));
    let material = if block != 0 {
        typed_call!(
            nimain::FAMILY,
            0x00a7_5650,
            nimain::material_property::construct(e, word_as(block))
        )
        .addr()
    } else {
        0
    };
    let mut revision = 0;
    for color in [4u32, 0x10] {
        for component in [0, 4, 8] {
            let value = e.mem.u32(base + color + component);
            if component == 8 {
                if color == 4 {
                    revision = e.mem.u32(material.wrapping_add(0x44));
                }
                revision = revision.wrapping_add(1);
                e.mem.set_u32(material.wrapping_add(0x44), revision);
            }
            e.mem
                .set_u32(material.wrapping_add(0x18 + color + component), value);
        }
    }
    for (source, target) in [(0x1cu32, 0x38u32), (0x20, 0x3c), (0x24, 0x40)] {
        let v = x87_quiet_bits(e.mem.u32(base + source));
        revision = revision.wrapping_add(1);
        e.mem.set_u32(material.wrapping_add(target), v);
        e.mem.set_u32(material.wrapping_add(0x44), revision);
    }
    for offset in [0x28u32, 0x2c, 0x30, 0x34] {
        let controller = e.mem.u32(base + offset);
        if controller != 0 {
            e.vcall(controller, 0x98, &args![material]);
        }
    }
    attach(e, geometry, material);
}

// Typed from 00baff20
pub fn add_alpha(e: &mut Engine, this: Ptr, geometry: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x38) == 0 && e.mem.u8(base + 0x44) == 0 {
        return;
    }
    if e.mem.u8(base + 0x57) != 0 {
        return;
    }
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x1cu32));
    let alpha = if block != 0 {
        typed_call!(
            nimain::FAMILY,
            0x00a5_c200,
            nimain::object_net::construct(e, word_as(block))
        );
        e.mem.set_u32(block, ALPHA_PROPERTY_VTABLE);
        e.mem.set_u16(block + 0x18, 0xec);
        e.mem.set_u8(block + 0x1a, 0);
        block
    } else {
        0
    };
    let flags_at = alpha.wrapping_add(0x18);
    let flags = e.mem.u16(flags_at);
    let flags = if e.mem.u8(base + 0x38) != 0 {
        flags | 1
    } else {
        flags & 0xfffe
    };
    e.mem.set_u16(flags_at, flags);
    let source = e.mem.u16(base + 0x3c).wrapping_add(e.mem.u16(base + 0x3c));
    let flags = source | (e.mem.u16(flags_at) & 0xffe1);
    e.mem.set_u16(flags_at, flags);
    let destination = e.mem.u16(base + 0x40).wrapping_shl(5);
    let flags = destination | (flags & 0xfe1f);
    e.mem.set_u16(flags_at, flags);
    let flags = if e.mem.u8(base + 0x44) != 0 {
        flags | 0x200
    } else {
        flags & 0xfdff
    };
    e.mem.set_u16(flags_at, flags);
    let reference = e.mem.u8(base + 0x4c);
    e.mem.set_u8(alpha.wrapping_add(0x1a), reference);
    let mode = e.mem.u16(base + 0x48).wrapping_shl(0xa);
    let flags = mode | (e.mem.u16(flags_at) & 0xe3ff);
    e.mem.set_u16(flags_at, flags);
    attach(e, geometry, alpha);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ba_f120, new_property(Ptr) -> u32),
        entry!(0x00ba_f3c0, construct(Ptr)),
        entry!(0x00ba_f580, texture_alpha(Ptr)),
        entry!(0x00ba_f640, flags(Ptr, u32, u32)),
        entry!(0x00ba_fd50, sky(Ptr, u32)),
        entry!(0x00bb_0040, add_shader(Ptr, u32)),
        entry!(0x00bb_0180, convert_geometry(Ptr, u32, u8)),
        entry!(0x00ba_f520, lighting(Ptr, u32)),
        entry!(0x00ba_fa80, texture_set(Ptr, u32)),
        entry!(0x00ba_faf0, set_unlit_values(Ptr, u32)),
        entry!(0x00ba_fc00, tile(Ptr, u32)),
        entry!(0x00ba_fcb0, water(Ptr, u32)),
        entry!(0x00ba_fe10, add_material(Ptr, u32)),
        entry!(0x00ba_ff20, add_alpha(Ptr, u32)),
    ]
}
