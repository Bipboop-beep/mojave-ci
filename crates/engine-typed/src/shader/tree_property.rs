//! Wind vertices and angle buffers shared by SpeedTree branch and leaf properties.

use super::bs_shader::{assign_pointer, clear_pointer};
use super::d3d_shader_factory::release_if_non_null;
use super::FAMILY;
use crate::nimain::{
    additional_geometry_data as geometry,
    helpers::{add_ref, ni_new, ni_sized_delete},
};
use engine_core::{args, entry, ptr::Ptr, typed_call, x87::x87_quiet_bits, AbiFn, Engine};

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const NI_REF_OBJECT_COUNT: u32 = 0x011f_4400;
const MATRIX_TABLE: u32 = 0x0120_0688;
const WIND_VTABLE: u32 = 0x010b_9490;
const BRANCH_VTABLE: u32 = 0x010b_9338;
const TEXTURED_VTABLE: u32 = 0x010b_95c0;
const LEAF_VTABLE: u32 = 0x010b_9700;
const VERTICES_VTABLE: u32 = 0x010b_9488;
const ANGLES_VTABLE: u32 = 0x010b_96f8;
const BRANCH_WIND: u32 = 0x104;
const SHADER_PROPERTY_TYPE: u32 = 0x1c;
const SHADER: u32 = 0x58;
const TEXTURE: u32 = 0x7c;
const CLAMP_MODE: u32 = 0x80;
const WIND: u32 = 0x84;
const ANGLE_DATA: u32 = 0x88;
const LEVEL: u32 = 0x8c;
const LAST_RENDER_PASS_STATE: u32 = 0x38;
const RENDER_PASS_LIST: u32 = 0x3c;
const LOCAL_MAP_RENDER_PASS_LIST: u32 = 0x48;
const REBUILD_PASSES: u32 = 0x74;
const WIND_RTTI: u32 = 0x0120_0790;
const TEXTURED_RTTI: u32 = 0x0120_0798;
const LEAF_RTTI: u32 = 0x0120_07a0;
const BILLBOARD_RTTI: u32 = 0x0120_07a8;
const BILLBOARD_VTABLE: u32 = 0x010b_9828;

// Typed from 00bb2fc0
pub fn translate_wind(e: &mut Engine, index: u32, x: f32, y: f32) -> bool {
    if index >= 4 {
        return false;
    }
    e.with_stack(0x40, |e, matrix| {
        for row in 0..4u32 {
            for column in 0..4u32 {
                let value = if row == column { 1.0f32 } else { 0.0 };
                e.mem
                    .set_f32(matrix.addr() + 0x10 * row + 4 * column, value);
            }
        }
        let x = x87_quiet_bits(x.to_bits());
        let y = x87_quiet_bits(y.to_bits());
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e04,
            crate::dispatch::forward::d3dxmath_forward(e, matrix, x, y, 0u32)
        );
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dd4,
            crate::draw::thunks::matrix_transpose(e, matrix, matrix)
        );
        let bytes = e.mem.bytes(matrix.addr(), 0x40);
        e.mem.write(MATRIX_TABLE + (index << 6), &bytes);
    });
    true
}

// Typed from 00bb3070
pub fn construct_branch(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_3500, construct_wind(e, this, object));
    e.mem.set_u32(this.addr(), BRANCH_VTABLE);
    e.mem.set_u32(this.addr() + SHADER, 4);
    e.mem.set_u32(this.addr() + SHADER_PROPERTY_TYPE, 0xa);
    this
}

// Typed from 00bb30a0
pub fn branch_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(FAMILY, 0x00bb_3380, wind_strings(e, this, strings));
}

// Typed from 00bb30b0
pub fn make_branch(e: &mut Engine, this: Ptr) -> u32 {
    let block = ni_new(e, 0x108);
    if block == 0 {
        return 0;
    }
    let object = e.vcall(this.addr(), 0x11c, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00bb_3500,
        construct_wind(e, Ptr::new(block), object)
    );
    e.mem.set_u32(block, BRANCH_VTABLE);
    e.mem.set_u32(block + SHADER, 4);
    e.mem.set_u32(block + SHADER_PROPERTY_TYPE, 10);
    block
}

// Typed from 00bb3140
pub fn delete_branch(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), BRANCH_VTABLE);
    typed_call!(FAMILY, 0x00bb_35b0, destroy_wind(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x108);
    }
    this
}

// Typed from 00bb3170
pub fn clone_branch(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, 0x108);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        let object = e.vcall(this.addr(), 0x11c, &[]).u32();
        let clone = Ptr::new(block);
        typed_call!(FAMILY, 0x00bb_3500, construct_wind(e, clone, object));
        e.mem.set_u32(block, BRANCH_VTABLE);
        e.mem.set_u32(block + SHADER, 4);
        e.mem.set_u32(block + SHADER_PROPERTY_TYPE, 0xa);
        clone
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_65d0,
        crate::shader::lighting_slots::copy_and_apply(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    clone
}

// Typed from 00bb3210
pub fn branch_wind(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + BRANCH_WIND)
}

fn data_in(e: &Engine, block: u32) -> u32 {
    if block == 0 {
        0
    } else {
        e.mem.u32(block + 8)
    }
}
fn count_in(e: &Engine, block: u32) -> u32 {
    if block == 0 {
        0
    } else {
        u32::from(e.mem.u16(block + 12))
    }
}

// Typed from 00bb3220
pub fn branch_vertices(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr() + BRANCH_WIND);
    data_in(e, object)
}

// Typed from 00bb3240
pub fn branch_count(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr() + BRANCH_WIND);
    count_in(e, object)
}

/// The low half of a word, as the exe stores a `WORD`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low16(value: u32) -> u16 {
    value as u16
}

fn set_block_pair(e: &mut Engine, block: u32, word: u32, half: u32) {
    if block != 0 {
        e.mem.set_u32(block + 8, word);
        e.mem.set_u16(block + 0xc, low16(half));
    }
}

// Typed from 00bb3260
pub fn set_branch_vertices(e: &mut Engine, this: Ptr, word: u32, half: u32) {
    let block = e.mem.u32(this.addr() + BRANCH_WIND);
    set_block_pair(e, block, word, half);
}

fn build_additional_data(e: &mut Engine, this: Ptr, vertices: u32, data_slot: u32) -> u32 {
    let block = ni_new(e, 0x2c);
    let extra = if block == 0 {
        0
    } else {
        engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_63e0, crate::shader::particle_programs::additional_data(e, crate::word_as(block), crate::word_as(vertices), 1); words block, vertices, 1u32).addr()
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_2ca0,
        geometry::set_data_block_count(e, Ptr::new(extra), 1u32)
    );
    let size = vertices << 4;
    let source = e.vcall(this.addr(), data_slot, &[]).u32();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_2bb0,
        geometry::set_data_block(e, Ptr::new(extra), 0u32, source, size, 0u8)
    );
    typed_call!(crate::nimain::FAMILY,0x00a7_26a0,geometry::set_data_stream(e,Ptr::new(extra),0u32,0u32,0u32,4u32,crate::word_as(vertices),16u32,16u32); words extra,0u32,0u32,0u32,4u32,vertices,16u32,16u32);
    extra
}

// Typed from 00bb3280
pub fn branch_stream(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    if geometry == 0 {
        return 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let vertices = e.mem.u16(data + 8);
    let limit = e.vcall(this.addr(), 0x124, &[]).u16();
    if vertices > limit {
        return 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let vertices = u32::from(e.mem.u16(data + 8));
    build_additional_data(e, this, vertices, 0x120)
}

// Typed from 00bb3380
pub fn wind_strings(e: &mut Engine, this: Ptr, strings: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_90d0,
        crate::shader::lighting_textures::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
}

// Typed from 00bb3390
pub fn textured_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(
        FAMILY,
        0x00b7_1450,
        super::unlit::lighting_strings(e, this, strings)
    );
}

// Typed from 00bb33a0
pub fn invert_clamp(e: &mut Engine, this: Ptr, value: u32) {
    let result = if value != 3 { 3 } else { 0 };
    e.mem.set_u32(this.addr() + CLAMP_MODE, result);
}

// Typed from 00bb33c0
pub fn construct_vertices(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(this.addr() + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![NI_REF_OBJECT_COUNT]);
    e.mem.set_u16(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr(), VERTICES_VTABLE);
    e.mem.set_u32(this.addr() + 8, 0);
    this
}

// Typed from 00bb3400
pub fn check_branch_textures(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    if object.wrapping_add(0x9c) == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, Ptr::new(object))
        );
    }
    let first = e.mem.u32(this.addr() + 0xac);
    if e.mem.u32(first) == 0 {
        e.mem.set_u32(this.addr() + SHADER, 0);
        return 0;
    }
    let second = e.mem.u32(this.addr() + 0xb0);
    if e.mem.u32(second) == 0 {
        e.mem.set_u32(this.addr() + SHADER, 0);
    }
    0
}

// Typed from 00bb3440
pub fn check_texture(e: &mut Engine, this: Ptr, geometry: u32, _unused_1: u32, _unused_2: u32) {
    if geometry.wrapping_add(0x9c) == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, Ptr::new(geometry))
        );
    }
    if e.mem.u32(this.addr() + TEXTURE) == 0 {
        e.mem.set_u32(this.addr() + SHADER, 0);
    }
}

// Typed from 00bb3470
pub fn delete_vertices(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VERTICES_VTABLE);
    let buffer = e.mem.u32(this.addr() + 8);
    if buffer != 0 && e.mem.u16(this.addr() + 0xc) != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
    }
    e.mem.set_u32(this.addr(), NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![NI_REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x10);
    }
    this
}

// Typed from 00bb3500
pub fn construct_wind(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6f50,
        crate::shader::lighting_textures::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), WIND_VTABLE);
    e.mem.set_u32(this.addr() + BRANCH_WIND, 0);
    assign_pointer(e, this.addr() + BRANCH_WIND, object);
    this
}

// Typed from 00bb35a0
pub fn wind_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(WIND_RTTI)
}

// Typed from 00bb35b0
pub fn destroy_wind(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WIND_VTABLE);
    clear_pointer(e, this.addr() + BRANCH_WIND);
    let object = e.mem.u32(this.addr() + BRANCH_WIND);
    release_if_non_null(e, object);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_7380,
        crate::shader::lighting_textures::destroy(e, crate::word_as(this))
    );
}

// Typed from 00bb3660
pub fn construct_textured(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b7_1720,
        crate::scene_node::property::construct(e, this)
    );
    e.mem.set_u32(this.addr(), TEXTURED_VTABLE);
    e.mem.set_u32(this.addr() + TEXTURE, 0);
    e.mem.set_u32(this.addr() + CLAMP_MODE, 3);
    e.mem.set_u32(this.addr() + WIND, object);
    if object != 0 {
        add_ref(e, object);
    }
    this
}

// Typed from 00bb36a0
pub fn textured_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(TEXTURED_RTTI)
}

// Typed from 00bb36b0
pub fn set_clamp(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + CLAMP_MODE, value);
}

// Typed from 00bb36c0
pub fn wind(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + WIND)
}

// Typed from 00bb36d0
pub fn vertices(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr() + WIND);
    data_in(e, object)
}

// Typed from 00bb36f0
pub fn vertex_count(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr() + WIND);
    count_in(e, object)
}

// Typed from 00bb3710
pub fn set_vertices(e: &mut Engine, this: Ptr, word: u32, half: u32) {
    let block = e.mem.u32(this.addr() + WIND);
    set_block_pair(e, block, word, half);
}

// Typed from 00bb3730
pub fn texture(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + TEXTURE)
}

// Typed from 00bb3740
pub fn set_texture(e: &mut Engine, this: Ptr, object: u32) {
    assign_pointer(e, this.addr() + TEXTURE, object);
}

// Typed from 00bb3790
pub fn destroy_textured(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TEXTURED_VTABLE);
    clear_pointer(e, this.addr() + WIND);
    clear_pointer(e, this.addr() + TEXTURE);
    let object = e.mem.u32(this.addr() + WIND);
    release_if_non_null(e, object);
    let object = e.mem.u32(this.addr() + TEXTURE);
    release_if_non_null(e, object);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_1410,
        crate::dispatch::lifecycle::destruct_8(e, this)
    );
}

// Typed from 00bb3880
pub fn visit_texture(e: &mut Engine, this: Ptr, callback: u32, word: u32) {
    let base = this.addr();
    let object = e.mem.u32(base + TEXTURE);
    if object == 0 {
        return;
    }
    if !crate::animation::frustum_fov::is_kind_of(e, object, 0x011f_444c) {
        let texture = e.mem.u32(base + TEXTURE);
        crate::animation::frustum_fov::is_kind_of(e, texture, 0x011f_4ac4);
    }
    let texture = e.mem.u32(base + TEXTURE);
    e.call(callback, &args![texture, 0u32, word]);
}

// Typed from 00bb38e0
pub fn delete_wind(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_35b0, destroy_wind(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x108);
    }
    this
}

// Typed from 00bb3910
pub fn delete_textured(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_3790, destroy_textured(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x88);
    }
    this
}

// Typed from 00bb3940
pub fn leaf_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(FAMILY, 0x00bb_3390, textured_strings(e, this, strings));
}

// Typed from 00bb3950
pub fn construct_angles(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(this.addr() + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![NI_REF_OBJECT_COUNT]);
    e.mem.set_u32(this.addr(), ANGLES_VTABLE);
    let buffer = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x300u32])
        .u32();
    e.mem.set_u32(this.addr() + 8, buffer);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, buffer, 0u32, 0x300u32)
    );
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x14, 0);
    this
}

// Typed from 00bb3a50
#[allow(clippy::too_many_arguments)]
pub fn leaf_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    render_mode: u32,
    count: u32,
    kind: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let state = (kind << 8) | render_mode;
    if kind == 9 {
        return e.mem.u32(this.addr() + LOCAL_MAP_RENDER_PASS_LIST);
    }
    if e.mem.u32(this.addr() + LAST_RENDER_PASS_STATE) != render_mode
        || e.mem.u8(this.addr() + REBUILD_PASSES) != 0
    {
        typed_call!(
            FAMILY,
            0x00ba_95e0,
            super::accumulator::check_create_pass_array(e, this.cast(), -1i32)
        );
        let list = e.mem.u32(this.addr() + RENDER_PASS_LIST);
        e.mem.set_u32(list + 0x10, 0);
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        let object = e.mem.u32(accumulator + 0x194);
        let word = e.mem.u32(object + 0xe0);
        let lights = low16(typed_call!(
            crate::draw::FAMILY,
            0x00b7_07d0,
            crate::draw::lights::active_non_shadow_light_count(e, this)
        ));
        if lights == 0 {
            let list = e.mem.u32(this.addr() + RENDER_PASS_LIST);
            typed_call!(
                super::FAMILY,
                0x00ba_9ee0,
                super::pass_list::add(
                    e, list, geometry, 0x3eu32, 1u32, 1u32, word, 0u32, 0u32, 0u32
                )
            );
        } else {
            let light = e.with_stack(4, |e, iterator| {
                typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0600,
                    crate::draw::lights::first_active_non_shadow_light(e, this, iterator)
                )
            });
            let list = e.mem.u32(this.addr() + RENDER_PASS_LIST);
            typed_call!(
                super::FAMILY,
                0x00ba_9ee0,
                super::pass_list::add(
                    e, list, geometry, 0x3fu32, 1u32, 2u32, word, light, 0u32, 0u32
                )
            );
        }
        e.mem.set_u32(this.addr() + LAST_RENDER_PASS_STATE, state);
    }
    e.mem.set_u16(count, 1);
    e.mem.u32(this.addr() + RENDER_PASS_LIST)
}

// Typed from 00bb3b10
pub fn delete_angles(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), ANGLES_VTABLE);
    let buffer = e.mem.u32(this.addr() + 8);
    if buffer != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
    }
    e.mem.set_u32(this.addr(), NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![NI_REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x20);
    }
    this
}

// Typed from 00bb3ba0
pub fn construct_leaf(e: &mut Engine, this: Ptr, value: u16, first: u32, second: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_3660, construct_textured(e, this, first));
    e.mem.set_u32(this.addr(), LEAF_VTABLE);
    e.mem.set_u32(this.addr() + ANGLE_DATA, 0);
    assign_pointer(e, this.addr() + ANGLE_DATA, second);
    e.mem.set_u32(this.addr() + SHADER, 6);
    e.mem.set_u32(this.addr() + SHADER_PROPERTY_TYPE, 6);
    e.mem.set_u16(this.addr() + LEVEL, value);
    this
}

// Typed from 00bb3c60
pub fn leaf_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(LEAF_RTTI)
}

// Typed from 00bb3c70
pub fn level(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + LEVEL)
}

// Typed from 00bb3c80
pub fn leaf_data(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + ANGLE_DATA)
}

// Typed from 00bb3c90
pub fn angles(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr() + ANGLE_DATA);
    data_in(e, object)
}

// Typed from 00bb3cb0
pub fn set_angles(e: &mut Engine, this: Ptr, source: u32, count: u32) {
    let object = e.mem.u32(this.addr() + ANGLE_DATA);
    if object != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00bb_39e0,
            crate::scene::speedtree::set_leaf_angles(e, Ptr::new(object), source, count)
        );
    }
}

// Typed from 00bb3cd0
pub fn destroy_leaf(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LEAF_VTABLE);
    clear_pointer(e, this.addr() + ANGLE_DATA);
    let object = e.mem.u32(this.addr() + ANGLE_DATA);
    release_if_non_null(e, object);
    typed_call!(FAMILY, 0x00bb_3790, destroy_textured(e, this));
}

// Typed from 00bb3d80
pub fn copy_leaf(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_02b0,
        crate::shader::lod_stream::copy(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    let object = e.mem.u32(this.addr() + TEXTURE);
    e.vcall(clone.addr(), 0xdc, &args![object]);
    let source = e.mem.u32(this.addr() + ANGLE_DATA);
    assign_pointer(e, clone.addr() + ANGLE_DATA, source);
    let value = e.mem.u16(this.addr() + LEVEL);
    e.mem.set_u16(clone.addr() + LEVEL, value);
}

// Typed from 00bb3e30
pub fn make_leaf(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = ni_new(e, 0x90);
    let made = if block != 0 {
        let third = e.vcall(base, 0xfc, &args![]).u32();
        let second = e.vcall(base, 0xcc, &args![]).u32();
        let value = e.vcall(base, 0xf8, &args![]).u16();
        typed_call!(
            FAMILY,
            0x00bb_3ba0,
            construct_leaf(e, Ptr::new(block), value, second, third)
        )
        .addr()
    } else {
        0
    };
    let pointer = e.mem.u32(base + TEXTURE);
    e.vcall(made, 0xdc, &args![pointer]);
    made
}

// Typed from 00bb3ee0
pub fn delete_leaf(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_3cd0, destroy_leaf(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x90);
    }
    this
}

// Typed from 00bb3f10
pub fn clone_leaf(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, 0x90);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        let second = e.vcall(this.addr(), 0xfc, &[]).u32();
        let first = e.vcall(this.addr(), 0xcc, &[]).u32();
        let value = e.vcall(this.addr(), 0xf8, &[]).u16();
        typed_call!(
            FAMILY,
            0x00bb_3ba0,
            construct_leaf(e, Ptr::new(block), value, first, second)
        )
    };
    typed_call!(FAMILY, 0x00bb_3d80, copy_leaf(e, this, clone, process));
    clone
}

// Typed from 00bb3fc0
pub fn leaf_stream(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let vertices = e.vcall(this.addr(), 0xd4, &[]).u32();
    build_additional_data(e, this, vertices, 0xd0)
}

// Typed from 00bb4080
pub fn construct_billboard(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b7_1720,
        crate::scene_node::property::construct(e, this)
    );
    e.mem.set_u32(base, BILLBOARD_VTABLE);
    e.mem.set_u32(base + TEXTURE, 0);
    e.mem.set_u32(base + SHADER, 0x10);
    e.mem.set_u32(base + SHADER_PROPERTY_TYPE, 3);
    this
}

// Typed from 00bb40b0
pub fn billboard_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(BILLBOARD_RTTI)
}

// Typed from 00bb40c0
pub fn destroy_billboard(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, BILLBOARD_VTABLE);
    let object = e.mem.u32(base + TEXTURE);
    release_if_non_null(e, object);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_1410,
        crate::dispatch::lifecycle::destruct_8(e, this)
    );
}

// Typed from 00bb4140
pub fn clone_billboard(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    let block = ni_new(e, 0xd4);
    if block != 0 {
        typed_call!(FAMILY, 0x00bb_4080, construct_billboard(e, Ptr::new(block)));
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_02b0,
        crate::shader::lod_stream::copy(
            e,
            crate::word_as(this),
            crate::word_as(block),
            crate::word_as(word)
        )
    );
    block
}

// Typed from 00bb4470
pub fn delete_billboard(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_40c0, destroy_billboard(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0xd4);
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bb_2fc0,translate_wind(u32, f32, f32) -> bool),
        entry!(0x00bb_3070,construct_branch(Ptr, u32) -> Ptr),
        entry!(0x00bb_30a0, branch_strings(Ptr, u32)),
        entry!(0x00bb_30b0,make_branch(Ptr) -> u32),
        entry!(0x00bb_3140,delete_branch(Ptr, u32) -> Ptr),
        entry!(0x00bb_3170,clone_branch(Ptr, Ptr) -> Ptr),
        entry!(0x00bb_3210,branch_wind(Ptr) -> u32),
        entry!(0x00bb_3220,branch_vertices(Ptr) -> u32),
        entry!(0x00bb_3240,branch_count(Ptr) -> u32),
        entry!(0x00bb_3260, set_branch_vertices(Ptr, u32, u32)),
        entry!(0x00bb_3280,branch_stream(Ptr, u32) -> u32),
        entry!(0x00bb_3380, wind_strings(Ptr, u32)),
        entry!(0x00bb_3390, textured_strings(Ptr, u32)),
        entry!(0x00bb_33a0, invert_clamp(Ptr, u32)),
        entry!(0x00bb_33c0,construct_vertices(Ptr) -> Ptr),
        entry!(0x00bb_3400,check_branch_textures(Ptr, u32, u32, u32) -> u32),
        entry!(0x00bb_3440, check_texture(Ptr, u32, u32, u32)),
        entry!(0x00bb_3470,delete_vertices(Ptr, u32) -> Ptr),
        entry!(0x00bb_3500,construct_wind(Ptr, u32) -> Ptr),
        entry!(0x00bb_35a0,wind_rtti(Ptr) -> Ptr),
        entry!(0x00bb_35b0, destroy_wind(Ptr)),
        entry!(0x00bb_3660,construct_textured(Ptr, u32) -> Ptr),
        entry!(0x00bb_36a0,textured_rtti(Ptr) -> Ptr),
        entry!(0x00bb_36b0, set_clamp(Ptr, u32)),
        entry!(0x00bb_36c0,wind(Ptr) -> u32),
        entry!(0x00bb_36d0,vertices(Ptr) -> u32),
        entry!(0x00bb_36f0,vertex_count(Ptr) -> u32),
        entry!(0x00bb_3710, set_vertices(Ptr, u32, u32)),
        entry!(0x00bb_3730,texture(Ptr) -> u32),
        entry!(0x00bb_3740, set_texture(Ptr, u32)),
        entry!(0x00bb_3790, destroy_textured(Ptr)),
        entry!(0x00bb_3880, visit_texture(Ptr, u32, u32)),
        entry!(0x00bb_38e0,delete_wind(Ptr, u32) -> Ptr),
        entry!(0x00bb_3910,delete_textured(Ptr, u32) -> Ptr),
        entry!(0x00bb_3940, leaf_strings(Ptr, u32)),
        entry!(0x00bb_3950,construct_angles(Ptr) -> Ptr),
        entry!(0x00bb_3a50,leaf_passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00bb_3b10,delete_angles(Ptr, u32) -> Ptr),
        entry!(0x00bb_3ba0,construct_leaf(Ptr, u16, u32, u32) -> Ptr),
        entry!(0x00bb_3c60,leaf_rtti(Ptr) -> Ptr),
        entry!(0x00bb_3c70,level(Ptr) -> u16),
        entry!(0x00bb_3c80,leaf_data(Ptr) -> u32),
        entry!(0x00bb_3c90,angles(Ptr) -> u32),
        entry!(0x00bb_3cb0, set_angles(Ptr, u32, u32)),
        entry!(0x00bb_3cd0, destroy_leaf(Ptr)),
        entry!(0x00bb_3d80, copy_leaf(Ptr, Ptr, Ptr)),
        entry!(0x00bb_3e30,make_leaf(Ptr) -> u32),
        entry!(0x00bb_3ee0,delete_leaf(Ptr, u32) -> Ptr),
        entry!(0x00bb_3f10,clone_leaf(Ptr, Ptr) -> Ptr),
        entry!(0x00bb_3fc0,leaf_stream(Ptr, u32) -> u32),
        entry!(0x00bb_4080,construct_billboard(Ptr) -> Ptr),
        entry!(0x00bb_40b0,billboard_rtti(Ptr) -> Ptr),
        entry!(0x00bb_40c0, destroy_billboard(Ptr)),
        entry!(0x00bb_4140,clone_billboard(Ptr, u32) -> u32),
        entry!(0x00bb_4470,delete_billboard(Ptr, u32) -> Ptr),
    ]
}
