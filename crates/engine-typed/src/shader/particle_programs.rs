//! BSShader: particle programs.
use super::FAMILY;
use engine_core::prelude::*;

const EMPTY_STRING_01011584: u32 = 0x0101_1584;

crate::image! {
    /// `NiAdditionalGeometryData` (Xbox PDB), using PC field offsets.
    pub struct NiAdditionalGeometryData / NiAdditionalGeometryDataImage: 0x2c {
        0x00 bytes_00: [u8; 8],
        0x08 m_uiRevID: u32,
        0x0c m_usVertexCount: u16,
        0x0e bytes_0e: [u8; 2],
        0x10 m_uiDataStreamCount: u32,
        0x14 m_pkDataStreamEntries: u32,
        0x18 m_uiD3DStream: u32,
        0x1c m_aDataBlocks: u32,
        0x20 bytes_20: [u8; 12],
    }
}

const PARTICLE_VTABLE_010B80A8: u32 = 0x010b_80a8;

const SHARED_POINTER_012003F4: u32 = 0x0120_03f4;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const PARTICLE_RENDER_STATES: [(u32, u32); 9] = [
    (0xa8, 0xf),
    (0x1b, 1),
    (0x13, 5),
    (0x14, 6),
    (0xf, 0),
    (0x34, 0),
    (7, 1),
    (0x17, 4),
    (0xe, 0),
];

const ADDITIONAL_GEOMETRY_VTABLE_0102E274: u32 = 0x0102_e274;

const DATA_BLOCK_ARRAY_VTABLE_0102E474: u32 = 0x0102_e474;

const STREAM_CONSTRUCT_00639940: u32 = 0x0063_9940;

const NAME_WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const NAME_WIND_010B8234: u32 = 0x010b_8234;

const NAME_COLOR1_010AFF68: u32 = 0x010a_ff68;

const NAME_COLOR2_010AFF60: u32 = 0x010a_ff60;

const NAME_COLOR3_010B822C: u32 = 0x010b_822c;

const NAME_VELOCITY_010B8220: u32 = 0x010b_8220;

const NAME_ACCELERATION_010B8210: u32 = 0x010b_8210;

const NAME_SCALE_ADJUSTMENT_010B81FC: u32 = 0x010b_81fc;

const NAME_FVARS_010AF454: u32 = 0x010a_f454;

const NAME_PARTICLE_DATA_010B81EC: u32 = 0x010b_81ec;

const SCALE_ADJUSTMENT_011ADCCC: u32 = 0x011a_dccc;

const PARTICLE_COUNT_012003EC: u32 = 0x0120_03ec;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const ACCUMULATOR_011F91E0: u32 = 0x011f_91e0;

const FALLBACK_011F4288: u32 = 0x011f_4288;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const STARTED_012003F0: u32 = 0x0120_03f0;

const RADIUS_010231A0: u32 = 0x0102_31a0;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::bs_shader::stage_release;

use super::effect_passes::allocate_array;

use super::property::make_constant_map;

fn particle_pass(e: &mut Engine, this: u32, pass: u32, stage_local: u32) {
    super::bolt::set_up_pass(
        e,
        pass,
        stage_local,
        this + 0x7c,
        this + 0x80,
        &PARTICLE_RENDER_STATES,
    );
}

fn particle_property(e: &Engine, geometry: u32) -> u32 {
    let property = e.mem.u32(geometry + 0xc);
    if property != 0 && e.mem.u32(property + 0x1c) == 0x11 {
        property
    } else {
        0
    }
}

use super::effect_passes::element_count as particle_count;

fn copy_floats(e: &mut Engine, from: u32, to: u32, pairs: &[(u32, u32)]) {
    for (source, target) in pairs {
        let word = x87_quiet_bits(e.mem.u32(from + source));
        e.mem.set_u32(to + target, word);
    }
}

fn child_particle_property(e: &mut Engine, child: u32) -> u32 {
    if child == 0 {
        return 0;
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(child), crate::word_as(3u32))
    );
    if property != 0 && e.mem.u32(property + 0x1c) == 0x11 {
        property
    } else {
        0
    }
}

// Typed from 00ba5740
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PARTICLE_VTABLE_010B80A8);
    super::bs_shader::clear_pointer(e, SHARED_POINTER_012003F4);
    let block = e.mem.u32(base + 0x70);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    e.mem.set_u32(base + 0x70, 0);
    pass_pointer_clear(e, base + 0x74);
    pass_pointer_clear(e, base + 0x78);
    super::bs_shader::clear_pointer(e, base + 0x7c);
    super::bs_shader::clear_pointer(e, base + 0x80);
    for offset in [0x80u32, 0x7c] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            super::bs_shader::release_reference(e, object);
        }
    }
    for offset in [0x78u32, 0x74] {
        let pass = e.mem.u32(base + offset);
        super::bs_shader::release_pass(e, pass);
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00ba59e0
pub fn setup_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        let first = e.mem.u32(base + 0x74);
        let mut pass = first;
        super::decal::hold_pass(e, pass);
        particle_pass(e, base, pass, local);
        if pass != e.mem.u32(base + 0x78) {
            super::bs_shader::release_held_pass(e, pass);
            let second = e.mem.u32(base + 0x78);
            pass = second;
            super::decal::hold_pass(e, pass);
        }
        particle_pass(e, base, pass, local);
        let stage = e.mem.u32(local);
        stage_release(e, stage);
        super::bs_shader::release_held_pass(e, pass);
    });
}

// Typed from 00ba5de0
pub fn setup_geometry(e: &mut Engine, _this: Ptr, geometry: Ptr, _unused_1: u32) {
    let property = particle_property(e, geometry.addr());
    let index = e.mem.u32(property.wrapping_add(0x114));
    let word = e.with_stack(0x20, |e, local| {
        for (i, word) in [7u32, 1, 2, 3, 4, 5, 6, 0].iter().enumerate() {
            e.mem
                .set_u32(local.addr() + 4 * u32::try_from(i).unwrap(), *word);
        }
        e.mem.u32(
            local
                .addr()
                .wrapping_add(index.wrapping_mul(4))
                .wrapping_sub(4),
        )
    });
    typed_call!(
        FAMILY,
        0x00b9_7e80,
        crate::shader::state::set_z_function(e, crate::word_as(word), 0)
    );
}

// Typed from 00ba5e60
pub fn bind(e: &mut Engine, _this: Ptr, geometry: Ptr) {
    let property = particle_property(e, geometry.addr());
    typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(1u32), 0); words 1u32, 0u32);
    if property != 0 {
        let second = e.mem.u32(property + 0x10c);
        let second = typed_call!(
            FAMILY,
            0x00ba_5060,
            crate::shader::effect_passes::map_index(e, crate::word_as(second))
        );
        let first = e.mem.u32(property + 0x108);
        let first = typed_call!(
            FAMILY,
            0x00ba_5060,
            crate::shader::effect_passes::map_index(e, crate::word_as(first))
        );
        typed_call!(
            FAMILY,
            0x00b9_7ff0,
            crate::shader::state::set_blend(e, crate::word_as(first), crate::word_as(second), 0)
        );
    } else {
        typed_call!(
            FAMILY,
            0x00b9_7ff0,
            crate::shader::state::set_blend(e, 6, 7, 0)
        );
    }
}

// Typed from 00ba5ee0
pub fn update(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    let accumulator = e.mem.u32(e.global::<u32>(ACCUMULATOR_011F91E0));
    let space = accumulator + 0x68;
    let member = e.mem.u32(base + 0x18);
    typed_call!(FAMILY, 0x00e6_fbb0, crate::shader::accumulator::set_world_transform(e, crate::word_as(member), crate::word_as(space), crate::word_as(0u32)); words member, space, 0u32);
    let property = particle_property(e, geometry.addr());
    if property != 0 {
        copy_floats(
            e,
            property,
            base,
            &[(0x104, 0x84), (0x7c, 0x88), (0x84, 0x8c), (0x8c, 0x90)],
        );
        for index in 0..6u32 {
            let word = e.mem.u32(property + 0x90 + 4 * index);
            e.mem.set_u32(base + 0xd4 + 4 * index, word);
        }
        let local_point = e.mem.u8(property + 0x6c) != 0;
        let point = e.with_stack(0x58, |e, frame| {
            let point = frame.addr();
            for index in 0..3u32 {
                let word = e.mem.u32(property + 0x13c + 4 * index);
                e.mem.set_u32(point + 4 * index, word);
            }
            if !local_point {
                let inverse = point + 0x18;
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4880,
                    crate::dispatch::math::invert_non_uniform(
                        e,
                        crate::word_as(space),
                        crate::word_as(inverse)
                    )
                );
                let out = typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c40,
                    crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                        e,
                        crate::word_as(inverse),
                        crate::word_as(point + 0xc),
                        crate::word_as(point)
                    )
                )
                .addr();
                for index in 0..3u32 {
                    let word = e.mem.u32(out + 4 * index);
                    e.mem.set_u32(point + 4 * index, word);
                }
            }
            [0u32, 4, 8].map(|offset| e.mem.u32(point + offset))
        });
        for (index, word) in point.iter().enumerate() {
            e.mem.set_u32(
                base + 0xec + 4 * u32::try_from(index).unwrap(),
                x87_quiet_bits(*word),
            );
        }
        copy_floats(e, property, base, &[(0x148, 0xf8)]);
        for index in 0..12u32 {
            let word = e.mem.u32(property + 0xc4 + 4 * index);
            e.mem.set_u32(base + 0xfc + 4 * index, word);
        }
        copy_floats(
            e,
            property,
            base,
            &[
                (0xb8, 0x94),
                (0xbc, 0x98),
                (0xc0, 0x9c),
                (0xf4, 0xa4),
                (0xf8, 0xa8),
                (0xfc, 0xac),
                (0x100, 0xb0),
            ],
        );
        if e.mem.u8(property + 0x6c) != 0 {
            copy_floats(
                e,
                accumulator,
                base,
                &[(0x8c, 0xb4), (0x90, 0xb8), (0x94, 0xbc)],
            );
        } else {
            for offset in [0xb4u32, 0xb8, 0xbc] {
                e.mem.set_u32(base + offset, 0);
            }
        }
        copy_floats(e, property, base, &[(0x130, 0xc0)]);
        let size = x87_load32(e.mem.u32(property + 0x134));
        e.mem.set_u32(base + 0xc4, x87_store32(x87_div(1.0, size)));
        let rate = x87_div(1.0, x87_m32(e.mem.u32(property + 0x138)));
        e.mem.set_u32(base + 0xc8, x87_store32(rate));
        let count = particle_count(e);
        let records = e.mem.u32(property + 0x60);
        let block = e.mem.u32(base + 0x70);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(block),
                crate::word_as(records),
                crate::word_as(count.wrapping_mul(3).wrapping_shl(4))
            )
        );
    }
    let mut object = e.mem.u32(accumulator + 0x20);
    if object == 0 {
        object = FALLBACK_011F4288;
    }
    let word_34 = e.mem.u32(e.mem.u32(accumulator + 0xb8) + 0x34);
    let word_bc = e.mem.u32(accumulator + 0xbc);
    for (map_offset, pass_offset) in [(0x30u32, 0x44u32), (0x34, 0x5c)] {
        let map = e.mem.u32(base + map_offset);
        if map == 0 {
            continue;
        }
        let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
        let shader = e.mem.u32(pass + pass_offset);
        if shader == 0 {
            continue;
        }
        e.vcall(
            map,
            0x78,
            &args![
                shader,
                accumulator,
                word_bc,
                0u32,
                word_34,
                geometry,
                0u32,
                space,
                object,
                0u32,
                1u32
            ],
        );
    }
}

// Typed from 00ba6240
pub fn clear(e: &mut Engine, _this: Ptr, geometry: Ptr) {
    let property = particle_property(e, geometry.addr());
    if property == 0 {
        return;
    }
    let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
    let stage = e.mem.u32(e.mem.u32(pass + 0x24));
    let texture = e.mem.u32(property + 0x118);
    e.mem.set_u32(stage + 8, texture);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), 3)
    );
    typed_call!(crate::render::FAMILY, 0x00e7_eb00, crate::render::stage::bind(e, crate::word_as(stage), crate::word_as(0u32)); words stage, 0u32);
}

// Typed from 00ba6290
pub fn stop(e: &mut Engine, owner: u32, property: u32) {
    if owner == 0 {
        return;
    }
    let node = e.vcall(owner, 0xc, &args![]).u32();
    if node == 0 || property == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa6)) {
        let child = e.mem.u32(e.mem.u32(node + 0xa0).wrapping_add(4 * index));
        let found = child_particle_property(e, child);
        if found != 0 && found == property {
            e.vcall(node, 0xf0, &args![index]);
        }
        index += 1;
    }
    let started = e.global::<u32>(STARTED_012003F0).wrapping_sub(1);
    e.set_global(STARTED_012003F0, started);
    if started.cast_signed() <= 0 {
        let shared = e.global::<u32>(SHARED_POINTER_012003F4);
        if shared != 0 {
            super::bs_shader::release_reference(e, shared);
            e.set_global(SHARED_POINTER_012003F4, 0u32);
        }
        e.set_global(STARTED_012003F0, 0u32);
    }
}

// Typed from 00ba63a0
pub fn load_pass(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    for offset in [0x74u32, 0x78] {
        if e.mem.u32(base + offset) == 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e8_04d0,
                crate::shader::decal_passes::new_pass(e, crate::word_as(base + offset))
            );
        }
    }
    typed_call!(FAMILY, 0x00ba_59e0, setup_pass(e, this));
    true
}

// Typed from 00ba63e0
pub fn additional_data(
    e: &mut Engine,
    this: Ptr<NiAdditionalGeometryData>,
    vertex_count: u16,
    stream_count: u32,
) -> Ptr<NiAdditionalGeometryData> {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, ADDITIONAL_GEOMETRY_VTABLE_0102E274);
    e.mem.set_u16(base + 0x24, 0);
    e.mem.set_u16(base + 0x2a, 1);
    e.mem.set_u16(base + 0x26, 0);
    e.mem.set_u16(base + 0x28, 0);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x1c, DATA_BLOCK_ARRAY_VTABLE_0102E474);
    e.set(
        this,
        NiAdditionalGeometryData::m_usVertexCount,
        vertex_count,
    );
    e.set(this, NiAdditionalGeometryData::m_uiRevID, 0u32);
    e.set(
        this,
        NiAdditionalGeometryData::m_uiDataStreamCount,
        stream_count,
    );
    let block = allocate_array(e, stream_count, 0x1c);
    let entries = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                0x1c,
                crate::word_as(stream_count),
                crate::word_as(STREAM_CONSTRUCT_00639940)
            )
        );
        block
    } else {
        0
    };
    e.set(
        this,
        NiAdditionalGeometryData::m_pkDataStreamEntries,
        entries,
    );
    let mut index = 0u16;
    while index < e.mem.u16(base + 0x26) {
        let elements = e.mem.u32(base + 0x20);
        e.mem.set_u32(elements + 4 * u32::from(index), 0);
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(base + 0x28, 0);
    e.mem.set_u16(base + 0x26, 0);
    e.set(this, NiAdditionalGeometryData::m_uiD3DStream, 0u32);
    this
}

// Typed from 00ba64e0
pub fn geometry(e: &mut Engine) -> u32 {
    if e.global::<u32>(SHADER_MODEL_011F91C0) == 0 {
        return 0;
    }
    let shared = e.global::<u32>(SHARED_POINTER_012003F4);
    if shared != 0 {
        return shared;
    }
    let count = particle_count(e) & 0xffff;
    let triangles = count.wrapping_mul(2) & 0xffff;
    let vertices = count.wrapping_mul(4) & 0xffff;
    let allocate =
        |e: &mut Engine, size: u32| e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    let index_bytes = triangles.wrapping_mul(3).checked_mul(2).unwrap_or(u32::MAX);
    let indices = allocate(e, index_bytes);
    let positions = allocate(e, vertices.checked_mul(0xc).unwrap_or(u32::MAX));
    let uvs = allocate(e, vertices.checked_mul(8).unwrap_or(u32::MAX));
    if count != 0 {
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE_01012054));
        let one = 0x3f80_0000u32;
        let quad = [
            minus_one, minus_one, 0, one, minus_one, 0, one, one, 0, minus_one, one, 0,
        ];
        let coordinates = [0u32, 0, one, 0, one, one, 0, one];
        let mut vertex = 0u32;
        let mut cursor = indices;
        for _ in 0..count {
            let first = vertex & 0xffff;
            for (index, word) in quad.iter().enumerate() {
                e.mem.set_u32(
                    positions.wrapping_add(first * 0xc + 4 * u32::try_from(index).unwrap()),
                    *word,
                );
            }
            for (index, word) in coordinates.iter().enumerate() {
                e.mem.set_u32(
                    uvs.wrapping_add(first * 8 + 4 * u32::try_from(index).unwrap()),
                    *word,
                );
            }
            let v = u16::try_from(vertex & 0xffff).unwrap();
            let words = [
                v,
                v.wrapping_add(1),
                v.wrapping_add(2),
                v.wrapping_add(3),
                v,
                v.wrapping_add(2),
            ];
            for (index, word) in words.iter().enumerate() {
                e.mem
                    .set_u16(cursor + 2 * u32::try_from(index).unwrap(), *word);
            }
            vertex = vertex.wrapping_add(4);
            cursor = cursor.wrapping_add(0xc);
        }
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x58)
    );
    let data = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_b630,
            crate::nimain::tri_shape_data::construct_with_arrays(
                e,
                crate::word_as(block),
                crate::word_as(vertices),
                crate::word_as(positions),
                0,
                0,
                crate::word_as(uvs),
                1,
                0,
                crate::word_as(triangles),
                crate::word_as(indices)
            )
        )
        .addr()
    } else {
        0
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x2c)
    );
    let extra = if block != 0 {
        typed_call!(
            FAMILY,
            0x00ba_63e0,
            additional_data(e, Ptr::new(block), u16::try_from(vertices).unwrap(), 1)
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_2ca0,
        crate::nimain::additional_geometry_data::set_data_block_count(e, crate::word_as(extra), 1)
    );
    let bytes = vertices.wrapping_mul(4);
    let instance = typed_call!(FAMILY, 0x00ba_73a0, crate::shader::particle_data::instance_index(e); words bytes, 1u32);
    typed_call!(crate::nimain::FAMILY, 0x00a7_2bb0, crate::nimain::additional_geometry_data::set_data_block(e, crate::word_as(extra), 0, crate::word_as(instance), crate::word_as(bytes), crate::word_as(1u32)); words extra, 0u32, instance, bytes, 1u32);
    typed_call!(crate::nimain::FAMILY, 0x00a7_26a0, crate::nimain::additional_geometry_data::set_data_stream(e, crate::word_as(extra), 0, 0, 0, 1, crate::word_as(vertices), 4, 4); words extra, 0u32, 0u32, 0u32, 1u32, vertices, 4u32, 4u32);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7260,
        crate::nimain::geometry_data::set_additional_data(
            e,
            crate::word_as(data),
            crate::word_as(extra)
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let shape = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4480,
            crate::nimain::tri_shape::construct_with_data(
                e,
                crate::word_as(block),
                crate::word_as(data)
            )
        )
        .addr()
    } else {
        0
    };
    let bound = e.mem.u32(shape.wrapping_add(0xb8));
    let center = [0x10u32, 0x14, 0x18].map(|offset| e.mem.u32(bound + offset));
    let radius = x87_quiet_bits(e.global::<u32>(RADIUS_010231A0));
    e.mem.set_u32(bound + 0x1c, radius);
    for (offset, word) in [0x10u32, 0x14, 0x18].iter().zip(center) {
        e.mem.set_u32(bound + offset, word);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14c)
    );
    let property = if block != 0 {
        typed_call!(
            FAMILY,
            0x00ba_7f70,
            crate::shader::particle_data::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(shape),
            crate::word_as(property)
        )
    );
    let old = e.global::<u32>(SHARED_POINTER_012003F4);
    if old != shape {
        if old != 0 {
            super::bs_shader::release_reference(e, old);
        }
        e.set_global(SHARED_POINTER_012003F4, shape);
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![shape.wrapping_add(4)]);
    }
    e.global::<u32>(SHARED_POINTER_012003F4)
}

// Typed from 00ba68d0
pub fn start(e: &mut Engine, owner: u32, holder: u32) -> u32 {
    if owner == 0 {
        return 0;
    }
    let node = e.vcall(owner, 0xc, &args![]).u32();
    if node == 0 {
        return 0;
    }
    let geometry = typed_call!(
        FAMILY,
        0x00ba_64e0,
        crate::shader::particle_programs::geometry(e)
    );
    let clone = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d680,
        crate::nimain::object::clone_default(e, crate::word_as(geometry))
    )
    .addr();
    let bound = e.mem.u32(clone + 0xb8);
    let center = [0x10u32, 0x14, 0x18].map(|offset| e.mem.u32(bound + offset));
    let radius_bits = e.mem.u32(bound + 0x1c);
    let mut camera = e.mem.u32(holder + 0x20);
    if camera == 0 {
        camera = FALLBACK_011F4288;
    }
    let value = x87_load32(e.mem.u32(camera + 0xc));
    let doubled_bits = x87_store32(x87_add(value, value));
    let radius = x87_load32(radius_bits);
    let doubled = x87_load32(doubled_bits);
    let chosen = if doubled < radius { radius } else { doubled };
    e.mem.set_u32(bound + 0x10, center[0]);
    let chosen_bits = x87_quiet_bits(x87_store32(chosen));
    e.mem.set_u32(bound + 0x14, center[1]);
    e.mem.set_u32(bound + 0x1c, chosen_bits);
    e.mem.set_u32(bound + 0x18, center[2]);
    e.vcall(node, 0xdc, &args![clone, 1u32]);
    e.with_stack(0xc, |e, record| {
        e.mem.set_u32(record.addr(), x87_store32(0.0));
        for offset in 4..9u32 {
            e.mem.set_u8(record.addr() + offset, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(record))
        );
    });
    typed_call!(FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(clone), crate::word_as(0u32), crate::word_as(0u32)); words clone, 0u32, 0u32);
    let found = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(clone), crate::word_as(3u32))
    );
    let property = if found != 0 && e.mem.u32(found + 0x1c) == 0x11 {
        found
    } else {
        0
    };
    if property != 0 {
        e.vcall(property, 0x9c, &args![clone]);
        typed_call!(
            FAMILY,
            0x00ba_64e0,
            crate::shader::particle_programs::geometry(e)
        );
        let started = e.global::<u32>(STARTED_012003F0).wrapping_add(1);
        e.set_global(STARTED_012003F0, started);
    }
    property
}

// Typed from 00ba69f0
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let vertex_map = base + 0x34;
    if e.mem.u32(vertex_map) == 0 {
        make_constant_map(e, base, 0x34, 0);
        e.vcall(
            e.mem.u32(vertex_map),
            0x68,
            &[
                NAME_WORLD_VIEW_PROJ_TRANSPOSE_010A1E50,
                0x2000_0009,
                0,
                EMPTY_STRING_01011584,
                0,
                0,
                0,
                0,
            ],
        );
        for (name, register, size, data) in [
            (NAME_WIND_010B8234, 0xfu32, 0x10u32, base + 0xec),
            (NAME_COLOR1_010AFF68, 9, 0x10, base + 0xfc),
            (NAME_COLOR2_010AFF60, 0xa, 0x10, base + 0x10c),
            (NAME_COLOR3_010B822C, 0xb, 0x10, base + 0x11c),
            (NAME_VELOCITY_010B8220, 0xc, 0xc, base + 0xd4),
            (NAME_ACCELERATION_010B8210, 0xd, 0xc, base + 0xe0),
            (
                NAME_SCALE_ADJUSTMENT_010B81FC,
                0xe,
                0x10,
                SCALE_ADJUSTMENT_011ADCCC,
            ),
        ] {
            super::property::add_constant_entry(
                e,
                base,
                0x34,
                [
                    name,
                    0x1000_0007,
                    0,
                    register,
                    1,
                    EMPTY_STRING_01011584,
                    size,
                    4,
                    data,
                    0,
                ],
            );
        }
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_FVARS_010AF454,
                0x1000_0009,
                0,
                4,
                5,
                EMPTY_STRING_01011584,
                0x50,
                4,
                base + 0x84,
                0,
            ],
        );
        if e.global::<u32>(PARTICLE_COUNT_012003EC) == 0 {
            let count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
                0x1a
            } else {
                0x4e
            };
            e.set_global::<u32>(PARTICLE_COUNT_012003EC, count);
        }
        let count = e.global::<u32>(PARTICLE_COUNT_012003EC);
        let data = e.mem.u32(base + 0x70);
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_PARTICLE_DATA_010B81EC,
                0x1000_0009,
                0,
                0x12,
                count.wrapping_mul(3),
                EMPTY_STRING_01011584,
                count.wrapping_mul(3).wrapping_shl(4),
                4,
                data,
                0,
            ],
        );
    }
    let pixel_map = base + 0x30;
    if e.mem.u32(pixel_map) == 0 {
        make_constant_map(e, base, 0x30, 2);
    }
}
