//! BSShader: bolt.
use super::FAMILY;
use engine_core::prelude::*;

const EMPTY_STRING_01011584: u32 = 0x0101_1584;

const RENDERER_011F9508: u32 = 0x011f_9508;

const BOLT_VTABLE_010BA3B0: u32 = 0x010b_a3b0;

const COLOR_011A9BE0: u32 = 0x011a_9be0;

const SEGMENT_COUNT_01201F50: u32 = 0x0120_1f50;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const QUARTER_010290B0: u32 = 0x0102_90b0;

const SHARED_POINTER_01201F58: u32 = 0x0120_1f58;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const BOLT_RENDER_STATES: [(u32, u32); 10] = [
    (0x16, 1),
    (0xa8, 0xf),
    (0x1b, 1),
    (0x13, 5),
    (0x14, 2),
    (0xf, 0),
    (0x34, 0),
    (7, 1),
    (0x17, 4),
    (0xe, 0),
];

const NAME_WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const NAME_FVARS_010AF454: u32 = 0x010a_f454;

const NAME_EYE_POSITION_010AF5D8: u32 = 0x010a_f5d8;

const NAME_BOLT_DATA_010BA50C: u32 = 0x010b_a50c;

const NAME_CORE_COLOR_010BA500: u32 = 0x010b_a500;

const NAME_GLOW_COLOR_010BA4F4: u32 = 0x010b_a4f4;

const SEGMENT_INDICES_01201F4C: u32 = 0x0120_1f4c;

const SEGMENTS_011AE61C: u32 = 0x011a_e61c;

const STARTED_01201F54: u32 = 0x0120_1f54;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const RADIUS_01018BFC: u32 = 0x0101_8bfc;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::bs_shader::stage_release;

use super::effect_passes::allocate_array;

use super::property::make_constant_map;

fn bolt_count(e: &mut Engine) -> u32 {
    let mut count = e.global::<u32>(SEGMENT_COUNT_01201F50);
    if count == 0 {
        count = if (e.global::<i32>(SHADER_MODEL_011F91C0)) < 2 {
            0x4b
        } else {
            0xeb
        };
        e.set_global(SEGMENT_COUNT_01201F50, count);
    }
    count
}

fn child_bolt_property(e: &mut Engine, child: u32) -> u32 {
    if child == 0 {
        return 0;
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(child), crate::word_as(3u32))
    );
    if property != 0 && e.mem.u32(property + 0x1c) == 0xf {
        property
    } else {
        0
    }
}

fn release_shared(e: &mut Engine, object: u32) {
    let left = e
        .call(IMPORT_INTERLOCKED_DECREMENT, &args![object + 4])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}
// Typed from 00bc0b70
pub fn segment_indices(e: &mut Engine) -> u32 {
    let block = e.global::<u32>(SEGMENT_INDICES_01201F4C);
    if block != 0 {
        return block;
    }
    let count = bolt_count(e).wrapping_mul(e.global::<u32>(SEGMENTS_011AE61C));
    let size = count.wrapping_mul(4).checked_mul(4).unwrap_or(u32::MAX);
    let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.set_global(SEGMENT_INDICES_01201F4C, block);
    let mut index = 0u32;
    while index < count {
        let mut value = f64::from(index.cast_signed());
        if (index.cast_signed()) < 0 {
            value = x87_add(value, x87_m32(e.global::<u32>(TWO_TO_32_01099378)));
        }
        let value_bits = x87_store32(value);
        index += 1;
        let segments_bits = x87_store32(f64::from(e.global::<i32>(SEGMENTS_011AE61C)));
        let value = x87_load32(value_bits);
        let segments = x87_load32(segments_bits);
        let low_bits = x87_store32(x87_div(value, segments));
        let high_bits = x87_store32(x87_div(x87_add(value, 1.0), segments));
        let entry = block.wrapping_add((index - 1).wrapping_mul(0x10));
        let low = x87_quiet_bits(low_bits);
        let high = x87_quiet_bits(high_bits);
        for (offset, word) in [(0u32, low), (4, low), (8, high), (0xc, high)] {
            e.mem.set_u32(entry.wrapping_add(offset), word);
        }
    }
    e.global::<u32>(SEGMENT_INDICES_01201F4C)
}

// Typed from 00bc0c90
pub fn construct(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00be_2200, super::shader_base::construct(e, this));
    e.mem.set_u32(base, BOLT_VTABLE_010BA3B0);
    for offset in [0x118u32, 0x11c, 0x120, 0x124] {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x168, 0);
    for offset in (0x16cu32..=0x188).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x18c, 0);
    e.mem.set_u32(base + 0x190, 0);
    e.mem.set_u32(base + 0x68, 0xf);
    e.mem.set_u8(base + 0x24, 1);
    e.mem.set_u32(base + 0x6c, 0x242);
    pass_pointer_clear(e, base + 0x168);
    super::bs_shader::assign_pointer(e, base + 0x28, declaration.addr());
    super::bs_shader::clear_pointer(e, base + 0x18c);
    super::bs_shader::clear_pointer(e, base + 0x190);
    e.mem.set_f32(base + 0x74, 0.0);
    for offset in [0x118u32, 0x11c, 0x120, 0x124] {
        e.mem.set_f32(base + offset, 0.0);
    }
    for copy in [0x16cu32, 0x17c] {
        for index in 0..4u32 {
            let word = e.global::<u32>(COLOR_011A9BE0 + 4 * index);
            e.mem.set_u32(base + copy + 4 * index, word);
        }
    }
    if e.global::<u32>(SEGMENT_COUNT_01201F50) == 0 {
        let count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
            0x4b
        } else {
            0xeb
        };
        e.set_global::<u32>(SEGMENT_COUNT_01201F50, count);
    }
    let count = e.global::<u32>(SEGMENT_COUNT_01201F50);
    let mut loaded = f64::from(count.cast_signed());
    if (count.cast_signed()) < 0 {
        loaded = x87_add(loaded, x87_m32(e.global::<u32>(TWO_TO_32_01099378)));
    }
    let quarter = f64::from_bits(e.global::<u64>(QUARTER_010290B0));
    let scaled = x87_load32(x87_store32(x87_mul(loaded, quarter)));
    let rounded = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9e10,
        crate::crt::arith::ceil(e, scaled)
    );
    let rounded = x87_load32(x87_store32(rounded));

    let segments = engine_core::x87::fistp_chop64(rounded).cast_unsigned() & 0xffff_ffff;
    let segments = u32::try_from(segments).unwrap();
    let elements = segments.wrapping_mul(4);
    let buffer = allocate_array(e, elements, 0x10);
    e.mem.set_u32(base + 0x70, buffer);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(buffer),
            0,
            crate::word_as(elements.wrapping_shl(4))
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base + 0x128), 0, 0x40)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base + 0x78), 0, 0xa0)
    );
    this
}

// Typed from 00bc0f80
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, BOLT_VTABLE_010BA3B0);
    super::bs_shader::clear_pointer(e, SHARED_POINTER_01201F58);
    let buffer = e.mem.u32(base + 0x70);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
    e.mem.set_u32(base + 0x70, 0);
    pass_pointer_clear(e, base + 0x168);
    super::bs_shader::clear_pointer(e, base + 0x18c);
    super::bs_shader::clear_pointer(e, base + 0x190);
    for offset in [0x190u32, 0x18c] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            super::bs_shader::release_reference(e, object);
        }
    }
    let pass = e.mem.u32(base + 0x168);
    super::bs_shader::release_pass(e, pass);
    typed_call!(FAMILY, 0x00be_0f10, super::shader_base::destroy(e, this));
}

// Typed from 00bc10e0
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            5,
            1
        )
    )
    .addr();
    for entry in [
        [0u32, 0, 0, 2, 0],
        [1, 3, 3, 2, 0],
        [2, 5, 4, 3, 0],
        [3, 7, 5, 1, 0],
    ] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 4u32, 6u32, 0x8000_0000u32, 0u32, 0xau32, 1u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x194)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bc_0c90,
            crate::shader::bolt::construct(e, crate::word_as(block), crate::word_as(declaration))
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x140, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bc1210
pub fn setup_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        let first = e.mem.u32(base + 0x168);
        let pass = first;
        super::decal::hold_pass(e, pass);
        set_up_pass(
            e,
            pass,
            local,
            base + 0x18c,
            base + 0x190,
            &BOLT_RENDER_STATES,
        );
        let stage = e.mem.u32(local);
        stage_release(e, stage);
        super::bs_shader::release_held_pass(e, pass);
    });
}

// Typed from 00bc1470
pub fn stop(e: &mut Engine, node: u32, property: u32) {
    if node == 0 || property == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa8)) {
        let child = e.mem.u32(e.mem.u32(node + 0xa0).wrapping_add(4 * index));
        let found = child_bolt_property(e, child);
        if found != 0 && found == property {
            e.vcall(node, 0xf0, &args![index]);
        }
        index += 1;
    }
    let started = e.global::<u32>(STARTED_01201F54).wrapping_sub(1);
    e.set_global(STARTED_01201F54, started);
    if started.cast_signed() <= 0 {
        let shared = e.global::<u32>(SHARED_POINTER_01201F58);
        if shared != 0 {
            release_shared(e, shared);
            e.set_global(SHARED_POINTER_01201F58, 0u32);
        }
        e.set_global(STARTED_01201F54, 0u32);
    }
}

// Typed from 00bc1570
pub fn load_pass(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    if e.mem.u32(base + 0x168) == 0 {
        typed_call!(
            FAMILY,
            0x00e8_04d0,
            super::decal_passes::new_pass(e, Ptr::new(base + 0x168))
        );
    }
    typed_call!(FAMILY, 0x00bc_1210, setup_pass(e, this));
    true
}

// Typed from 00bc15a0
pub fn geometry(e: &mut Engine) -> u32 {
    let shared = e.global::<u32>(SHARED_POINTER_01201F58);
    if shared != 0 {
        return shared;
    }
    let count = bolt_count(e);
    if count == 0 {
        return 0;
    }
    let quads = e.global::<u32>(SEGMENTS_011AE61C).wrapping_mul(count);
    let vertices = quads.wrapping_mul(4) & 0xffff;
    let triangles = quads.wrapping_mul(2) & 0xffff;
    let allocate =
        |e: &mut Engine, size: u32| e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    let positions = allocate(e, vertices.checked_mul(0xc).unwrap_or(u32::MAX));
    let index_bytes = triangles.wrapping_mul(3).checked_mul(2).unwrap_or(u32::MAX);
    let indices = allocate(e, index_bytes);
    if quads != 0 {
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE_01012054));
        let one = 0x3f80_0000u32;
        let quad = [
            minus_one, minus_one, 0, one, minus_one, 0, one, one, 0, minus_one, one, 0,
        ];
        let mut vertex = 0u16;
        for q in 0..quads {
            let at = positions.wrapping_add(q.wrapping_mul(0x30));
            for (index, word) in quad.iter().enumerate() {
                e.mem
                    .set_u32(at.wrapping_add(4 * u32::try_from(index).unwrap()), *word);
            }
            let v = vertex;
            let words = [
                v,
                v.wrapping_add(1),
                v.wrapping_add(2),
                v.wrapping_add(3),
                v,
                v.wrapping_add(2),
            ];
            let cursor = indices.wrapping_add(q.wrapping_mul(0xc));
            for (index, word) in words.iter().enumerate() {
                e.mem.set_u16(
                    cursor.wrapping_add(2 * u32::try_from(index).unwrap()),
                    *word,
                );
            }
            vertex = vertex.wrapping_add(4);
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
                0,
                0,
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
        typed_call!(FAMILY,0x00ba_63e0,super::particle_programs::additional_data(e,Ptr::new(block),crate::word_as(vertices),1); words block,vertices,1u32).addr()
    } else {
        0
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_2ca0,
        crate::nimain::additional_geometry_data::set_data_block_count(e, crate::word_as(extra), 1)
    );
    let bytes = vertices.wrapping_mul(4);
    let segments = typed_call!(FAMILY, 0x00bc_0b70, segment_indices(e));
    typed_call!(crate::nimain::FAMILY, 0x00a7_2bb0, crate::nimain::additional_geometry_data::set_data_block(e, crate::word_as(extra), 0, crate::word_as(segments), crate::word_as(bytes), crate::word_as(1u32)); words extra, 0u32, segments, bytes, 1u32);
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
    let radius = x87_quiet_bits(e.global::<u32>(RADIUS_01018BFC));
    e.mem.set_u32(bound + 0x1c, radius);
    for (offset, word) in [0x10u32, 0x14, 0x18].iter().zip(center) {
        e.mem.set_u32(bound + offset, word);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x190)
    );
    let property = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bc_1d40,
            crate::shader::bolt_property::construct(e, crate::word_as(block))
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
    let old = e.global::<u32>(SHARED_POINTER_01201F58);
    if old != shape {
        if old != 0 {
            release_shared(e, old);
        }
        e.set_global(SHARED_POINTER_01201F58, shape);
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![shape.wrapping_add(4)]);
    }
    e.global::<u32>(SHARED_POINTER_01201F58)
}

// Typed from 00bc18d0
pub fn start(e: &mut Engine, node: u32) -> u32 {
    if node == 0 {
        return 0;
    }
    let source = typed_call!(FAMILY, 0x00bc_15a0, geometry(e));
    let clone = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d680,
        crate::nimain::object::clone_default(e, crate::word_as(source))
    )
    .addr();
    e.vcall(node, 0xdc, &args![clone, 1u32]);
    typed_call!(FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(clone), crate::word_as(0u32), crate::word_as(0u32)); words clone, 0u32, 0u32);
    let found = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(clone), crate::word_as(3u32))
    );
    let property = if found != 0 && e.mem.u32(found + 0x1c) == 0xf {
        found
    } else {
        0
    };
    if property == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00bc_15a0, geometry(e));
    let started = e.global::<u32>(STARTED_01201F54).wrapping_add(1);
    e.set_global(STARTED_01201F54, started);
    e.vcall(property, 0x9c, &args![clone]);
    property
}

// Typed from 00bc1950
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let vertex_map = base + 0x34;
    if e.mem.u32(vertex_map) == 0 {
        make_constant_map(e, base, 0x34, 0);
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_WORLD_VIEW_PROJ_TRANSPOSE_010A1E50,
                0x2000_0009,
                0,
                0,
                4,
                0,
                0,
                0,
                0,
                0,
            ],
        );
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_FVARS_010AF454,
                0x1000_0009,
                0,
                4,
                4,
                EMPTY_STRING_01011584,
                0x40,
                4,
                base + 0x128,
                0,
            ],
        );
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_EYE_POSITION_010AF5D8,
                0x1000_0007,
                0,
                8,
                1,
                EMPTY_STRING_01011584,
                0x10,
                4,
                base + 0x118,
                0,
            ],
        );
        if e.global::<u32>(SEGMENT_COUNT_01201F50) == 0 {
            let count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
                0x4b
            } else {
                0xeb
            };
            e.set_global::<u32>(SEGMENT_COUNT_01201F50, count);
        }
        let count = e.global::<u32>(SEGMENT_COUNT_01201F50);
        let buffer = e.mem.u32(base + 0x70);
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_BOLT_DATA_010BA50C,
                0x1000_0009,
                0,
                0xe,
                count,
                EMPTY_STRING_01011584,
                count.wrapping_shl(4),
                4,
                buffer,
                0,
            ],
        );
    }
    let pixel_map = base + 0x30;
    if e.mem.u32(pixel_map) == 0 {
        make_constant_map(e, base, 0x30, 2);
        for (name, register, data) in [
            (NAME_CORE_COLOR_010BA500, 0u32, base + 0x16c),
            (NAME_GLOW_COLOR_010BA4F4, 1, base + 0x17c),
        ] {
            super::property::add_constant_entry(
                e,
                base,
                0x30,
                [
                    name,
                    0x1000_0007,
                    0,
                    register,
                    1,
                    EMPTY_STRING_01011584,
                    0x10,
                    4,
                    data,
                    0,
                ],
            );
        }
    }
}

pub(super) fn set_up_pass(
    e: &mut Engine,
    pass: u32,
    stage_local: u32,
    vertex: u32,
    pixel: u32,
    states: &[(u32, u32)],
) {
    if e.mem.u32(pass + 0x18) < 1 {
        typed_call!(
            crate::shader::FAMILY,
            0x00e7_edf0,
            crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(stage_local))
        );
        let stage = e.mem.u32(stage_local);
        typed_call!(
            FAMILY,
            0x00be_0cf0,
            super::shader_base::setup_stage(e, Ptr::new(stage), 0, 1, 2, true)
        );
        let stage = e.mem.u32(stage_local);
        let position = e.mem.u32(pass + 0x14);
        typed_call!(
            crate::shader::FAMILY,
            0x00e8_02b0,
            crate::shader::d3d_pass::set_stage(
                e,
                crate::word_as(pass),
                crate::word_as(position),
                crate::word_as(stage)
            )
        );
    }
    let vertex = e.mem.u32(vertex);
    super::bs_shader::assign_pointer(e, pass + 0x5c, vertex);
    let pixel = e.mem.u32(pixel);
    super::bs_shader::assign_pointer(e, pass + 0x44, pixel);
    for (state, value) in states {
        super::bs_shader::pass_render_state(e, pass, *state, *value);
    }
}
