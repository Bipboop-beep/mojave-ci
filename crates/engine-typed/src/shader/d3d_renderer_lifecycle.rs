//! `NiDX9Renderer` lifecycle, map/array deleting destructors, skinned transform setup,
//! geometry draw pass loop, and declaration element append (`gamebryo-061`, 20 functions:
//! `run_00e6e8a0` 14, `run_00e6fbb0` 1, `run_00e715a0` 1, `run_00e754a0` 1, `run_00e75a70` 2,
//! `run_00e76660` 1).

use super::d3d_geometry_buffers::{construct_map, delete_map, destruct_map, map_first, map_next};
use super::d3d_shader_declaration::{bits_to_i32, i32_to_bits, packer_array_delete_with};
use super::d3d_shader_factory::{map_remove_all, map_remove_at, release_if_non_null};
use crate::nimain::helpers::{low_u16, ni_alloc, ni_free, ni_new, ni_sized_delete, release_ref};
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const IMPORT_FREE_LIBRARY: u32 = 0x00fd_f0a8;

const DX9_RENDERER_VTABLE: u32 = 0x010e_e4bc;
const VB_BLOCK_MAP_BASE_VTABLE: u32 = 0x010e_da24;
const VB_BLOCK_MAP_VTABLE: u32 = 0x010e_dafc;
const WINDOW_MAP_BASE_VTABLE: u32 = 0x010e_da44;
const WINDOW_MAP_VTABLE: u32 = 0x010e_db1c;
const RENDERED_TEXTURE_MAP_BASE_VTABLE: u32 = 0x010e_da64;
const RENDERED_TEXTURE_MAP_VTABLE: u32 = 0x010e_db3c;
const RENDERED_CUBE_MAP_MAP_BASE_VTABLE: u32 = 0x010e_da84;
const RENDERED_CUBE_MAP_MAP_VTABLE: u32 = 0x010e_db5c;
const DYNAMIC_TEXTURE_MAP_BASE_VTABLE: u32 = 0x010e_daa4;
const DYNAMIC_TEXTURE_MAP_VTABLE: u32 = 0x010e_db7c;
const PIXEL_FORMAT_MAP_BASE_VTABLE: u32 = 0x010e_dac4;
const PIXEL_FORMAT_MAP_VTABLE: u32 = 0x010e_db9c;
const MALLOC_POINTER_ARRAY_VTABLE: u32 = 0x010e_dae4;
const CALLBACK_ARRAY_VTABLE: u32 = 0x010e_de18;
const POINTER_ARRAY_VTABLE: u32 = 0x010e_de20;
const PLAIN_CALLBACK_ARRAY_VTABLE: u32 = 0x010e_de28;

const COM_OBJECT_GLOBAL: u32 = 0x0126_f0d8;
const SYSTEM_DESC_GLOBAL: u32 = 0x0126_f0e8;
const D3D_MODULE_GLOBAL: u32 = 0x0126_f0d4;
const D3D_FLAG_GLOBAL: u32 = 0x0126_f0dc;
const ADAPTER_LIST_GLOBAL: u32 = 0x0126_f0f8;
const STAGE_COUNT_GLOBAL: u32 = 0x011b_f558;
const BLOCK_FREE_LIST_GLOBAL: u32 = 0x0126_f0ec;
const DECL_POINTERS_GLOBAL: u32 = 0x0126_f108;
const ERROR_MESSAGE_GLOBAL: u32 = 0x011f_4648;
const CREATION_FAILED_TEXT: u32 = 0x010e_e6c8;
const INVALID_DEVICE_TEXT: u32 = 0x010e_e688;
const PERSISTENT_SRC_TEXTURE_NAME: u32 = 0x0109_f0a0;
const PERSISTENT_SRC_TEXTURE_LOADER: u32 = 0x00e9_16d0;

const TYPE_TABLE_GLOBAL: u32 = 0x011b_ee68;
const METHOD_TABLE_GLOBAL: u32 = 0x011b_eeb0;
const USAGE_TABLE_GLOBAL: u32 = 0x011b_eecc;
const SIZE_TABLE_GLOBAL: u32 = 0x0126_f508;

const RENDERER_SIZE: u32 = 0xb80;
const SYSTEM_DESC_SIZE: u32 = 0x14;
const PREPACK_ENTRY_SIZE: u32 = 0x24;
const BLOCK_ITEM_SIZE: u32 = 0x10;
const LIGHT_MANAGER_SIZE: u32 = 0x23c;
const FORMAT_MAP_BUCKETS: u32 = 7;
const FORMAT_MAP_BUCKET_BYTES: u32 = FORMAT_MAP_BUCKETS * 4;
const DECL_POINTER_COUNT: u32 = 0x100;
const RENDERER_DEVICE: u32 = 0x288;
const RENDERER_STATE_OBJECT: u32 = 0x8b8;

const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_PRE_PROCESS_PIPELINE: u32 = 0x54;
const SLOT_UPDATE_PIPELINE: u32 = 0x58;
const SLOT_SETUP_RENDERING_PASS: u32 = 0x5c;
const SLOT_SETUP_TRANSFORMATIONS: u32 = 0x60;
const SLOT_SETUP_SHADER_PROGRAMS: u32 = 0x68;
const SLOT_PREPARE_GEOMETRY: u32 = 0x6c;
const SLOT_POST_RENDER: u32 = 0x70;
const SLOT_POST_PROCESS_PIPELINE: u32 = 0x74;
const SLOT_FIRST_PASS: u32 = 0x90;
const SLOT_NEXT_PASS: u32 = 0x94;
const SLOT_DEVICE_SET_TRANSFORM: u32 = 0xb0;
const SLOT_DRAW_PRIMITIVE: u32 = 0x144;
const SLOT_DRAW_INDEXED_PRIMITIVE: u32 = 0x148;
const SLOT_DEVICE_SET_STREAM_SOURCE: u32 = 0x190;
const SLOT_DEVICE_SET_INDICES: u32 = 0x1a0;

fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.vcall(object, SLOT_DELETE, &args![1u32]);
    }
}

// Typed from 00e6e8f0
pub fn vb_block_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[VB_BLOCK_MAP_BASE_VTABLE])
}

// Typed from 00e6e930
pub fn vb_block_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(
        e,
        this,
        flags,
        &[VB_BLOCK_MAP_VTABLE, VB_BLOCK_MAP_BASE_VTABLE],
    )
}

// Typed from 00e6e970
pub fn window_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[WINDOW_MAP_BASE_VTABLE])
}

// Typed from 00e6e9b0
pub fn window_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[WINDOW_MAP_VTABLE, WINDOW_MAP_BASE_VTABLE])
}

// Typed from 00e6e9f0
pub fn rendered_texture_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[RENDERED_TEXTURE_MAP_BASE_VTABLE])
}

// Typed from 00e6ea30
pub fn rendered_texture_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(
        e,
        this,
        flags,
        &[
            RENDERED_TEXTURE_MAP_VTABLE,
            RENDERED_TEXTURE_MAP_BASE_VTABLE,
        ],
    )
}

// Typed from 00e6ea70
pub fn rendered_cube_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[RENDERED_CUBE_MAP_MAP_BASE_VTABLE])
}

// Typed from 00e6eab0
pub fn rendered_cube_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(
        e,
        this,
        flags,
        &[
            RENDERED_CUBE_MAP_MAP_VTABLE,
            RENDERED_CUBE_MAP_MAP_BASE_VTABLE,
        ],
    )
}

// Typed from 00e6eaf0
pub fn dynamic_texture_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[DYNAMIC_TEXTURE_MAP_BASE_VTABLE])
}

// Typed from 00e6eb30
pub fn dynamic_texture_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(
        e,
        this,
        flags,
        &[DYNAMIC_TEXTURE_MAP_VTABLE, DYNAMIC_TEXTURE_MAP_BASE_VTABLE],
    )
}

// Typed from 00e6eb70
pub fn malloc_pointer_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, MALLOC_POINTER_ARRAY_VTABLE)
}

// Typed from 00e6eba0
pub fn pixel_format_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[PIXEL_FORMAT_MAP_BASE_VTABLE])
}

// Typed from 00e6ebe0
pub fn pixel_format_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(
        e,
        this,
        flags,
        &[PIXEL_FORMAT_MAP_VTABLE, PIXEL_FORMAT_MAP_BASE_VTABLE],
    )
}

// Typed from 00e6ec20
pub fn shutdown_direct3d_globals(e: &mut Engine) {
    let com = e.mem.u32(COM_OBJECT_GLOBAL);
    if com != 0 {
        e.vcall(com, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(COM_OBJECT_GLOBAL, 0);
    }
    let object = e.mem.u32(SYSTEM_DESC_GLOBAL);
    if object != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_bcd0,
            super::d3d_system_desc::system_desc_destruct(e, Ptr::new(object))
        );
        ni_sized_delete(e, object, SYSTEM_DESC_SIZE);
    }
    let module = e.mem.u32(D3D_MODULE_GLOBAL);
    e.mem.set_u32(SYSTEM_DESC_GLOBAL, 0);
    if module != 0 {
        e.call(IMPORT_FREE_LIBRARY, &args![module]);
    }
    e.mem.set_u32(D3D_FLAG_GLOBAL, 0);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(ADAPTER_LIST_GLOBAL)
        )
    );
}

// Typed from 00e6fda0
pub fn set_skinned_model_transform(
    e: &mut Engine,
    this: Ptr,
    bones: Ptr,
    partition: Ptr,
    transform: Ptr,
) {
    let base = this.addr();
    let t = transform.addr();
    let state = e.mem.u32(base + RENDERER_STATE_OBJECT);
    e.vcall(state, 0x30, &args![t]);
    let scale_bits = x87_quiet_bits(e.mem.u32(t + 0x30));
    let world = base + 0x940;
    typed_call!(
        super::FAMILY,
        0x00b7_1a40,
        super::accumulator::make_matrix(e, world, Ptr::new(t), Ptr::new(t + 0x24), crate::word_as(scale_bits));
        words world, t, t + 0x24, scale_bits
    );
    let partition = partition.addr();
    if e.mem.u16(partition + 0x20) <= 4 {
        let matrices = e.mem.u32(bones.addr() + 0x28);
        for i in 0..4u32 {
            let indices = e.mem.u32(partition + 4);
            let bone = u32::from(e.mem.u16(indices.wrapping_add(i * 2)));
            let device = e.mem.u32(base + RENDERER_DEVICE);
            e.vcall(
                device,
                SLOT_DEVICE_SET_TRANSFORM,
                &args![i + 0x100, (bone << 6).wrapping_add(matrices)],
            );
        }
    }
}

fn draw_pass_primitives(e: &mut Engine, base: u32, geometry: u32, data: u32) {
    if e.mem.u32(data + 0x34) == 0 {
        let device = e.mem.u32(base + RENDERER_DEVICE);
        let (kind, start, count) = (
            e.mem.u32(data + 0x3c),
            e.mem.u32(data + 0x38),
            e.mem.u32(data + 0x40),
        );
        e.vcall(device, SLOT_DRAW_PRIMITIVE, &args![kind, start, count]);
        return;
    }
    let mut start = 0u32;
    let mut strip = 0u32;
    if e.mem.u32(data + 0x48) == 0 {
        return;
    }
    loop {
        let lengths = e.mem.u32(data + 0x4c);
        let length = if lengths != 0 {
            u32::from(e.mem.u16(lengths.wrapping_add(strip * 2))).wrapping_sub(2)
        } else {
            let mut length = e.mem.u32(data + 0x40);
            if e.vcall(geometry, 0x2c, &args![]).u32() != 0 {
                let object = e.vcall(geometry, 0x2c, &args![]).u32();
                length = e.mem.u32(object + 0xc4);
            }
            length
        };
        if e.vcall(geometry, 0x28, &args![]).u32() == 0 {
            let device = e.mem.u32(base + RENDERER_DEVICE);
            let words = args![
                e.mem.u32(data + 0x3c),
                e.mem.u32(data + 0x38),
                0u32,
                e.mem.u32(data + 0x18),
                start,
                length
            ];
            e.vcall(device, SLOT_DRAW_INDEXED_PRIMITIVE, &words);
        } else {
            let partitions = e.vcall(geometry, 0x28, &args![]).u32();
            let single = e.mem.u8(partitions + 0xcd) != 0;
            let count = if single {
                1
            } else {
                e.mem.u32(partitions + 0xc8)
            };
            let mut offset = 0u32;
            for _ in 0..count {
                let entry = offset.wrapping_add(e.mem.u32(partitions + 0xc4));
                if e.mem.u8(entry + 0x10) != 0 {
                    let flag = e.mem.u8(partitions + 0xcd);
                    let primitives = if flag != 0 {
                        let object = e.mem.u32(partitions + 0xb8);
                        u32::from(e.mem.u16(object + 0x40))
                    } else {
                        e.mem.u32(entry + 0xc)
                    };
                    let first = if flag != 0 { 0 } else { e.mem.u32(entry) };
                    let device = e.mem.u32(base + RENDERER_DEVICE);
                    let words = args![
                        e.mem.u32(data + 0x3c),
                        e.mem.u32(data + 0x38),
                        0u32,
                        e.mem.u32(data + 0x18),
                        first,
                        primitives
                    ];
                    e.vcall(device, SLOT_DRAW_INDEXED_PRIMITIVE, &words);
                }
                offset = offset.wrapping_add(0x14);
            }
        }
        start = start.wrapping_add(length).wrapping_add(2);
        strip += 1;
        if strip >= e.mem.u32(data + 0x48) {
            break;
        }
    }
}

// Typed from 00e715a0
#[allow(clippy::too_many_arguments)]
pub fn render_geometry_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    _unused_2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
) {
    let base = this.addr();
    let geometry = geometry.addr();
    let shader = if geometry != 0 {
        e.mem.u32(geometry + 0xc0)
    } else {
        0
    };
    let common = |e: &Engine, pass_word: u32| {
        args![
            geometry,
            a3,
            pass_word,
            e.mem.u32(base + 0xc),
            e.mem.u32(base + 0x10),
            a4,
            a5
        ]
    };
    let words = common(e, a6);
    if e.vcall(shader, SLOT_PRE_PROCESS_PIPELINE, &words).u32() != 0 {
        return;
    }
    let words = common(e, a6);
    e.vcall(shader, SLOT_UPDATE_PIPELINE, &words);
    let mut pass_word = a6;
    let mut more = e.vcall(shader, SLOT_FIRST_PASS, &args![]).u32() != 0;
    while more {
        let words = common(e, pass_word);
        e.vcall(shader, SLOT_SETUP_RENDERING_PASS, &words);
        let (c, d) = (e.mem.u32(base + 0xc), e.mem.u32(base + 0x10));
        e.vcall(
            shader,
            SLOT_SETUP_TRANSFORMATIONS,
            &args![geometry, a3, 0u32, pass_word, c, d, a4, a5],
        );
        let c = e.mem.u32(base + 0xc);
        let data = e
            .vcall(
                shader,
                SLOT_PREPARE_GEOMETRY,
                &args![geometry, 0u32, pass_word, c],
            )
            .u32();
        pass_word = data;
        let (c, d) = (e.mem.u32(base + 0xc), e.mem.u32(base + 0x10));
        e.vcall(
            shader,
            SLOT_SETUP_SHADER_PROGRAMS,
            &args![geometry, a3, 0u32, data, c, d, a4, a5],
        );
        draw_pass_primitives(e, base, geometry, data);
        let (c, d) = (e.mem.u32(base + 0xc), e.mem.u32(base + 0x10));
        e.vcall(
            shader,
            SLOT_POST_RENDER,
            &args![geometry, a3, 0u32, data, c, d, a4, a5],
        );
        more = e.vcall(shader, SLOT_NEXT_PASS, &args![]).u32() != 0;
    }
    let words = common(e, pass_word);
    e.vcall(shader, SLOT_POST_PROCESS_PIPELINE, &words);
    let state = e.mem.u32(base + RENDERER_STATE_OBJECT);
    e.vcall(state, 0xf8, &args![0u32]);
}

// Typed from 00e754a0
pub fn renderer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let _: Ptr = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_2af0,
        crate::nimain::misc::construct_renderer(e, this)
    );
    e.mem.set_u32(base, DX9_RENDERER_VTABLE);
    construct_map(
        e,
        base.wrapping_add(0x610),
        VB_BLOCK_MAP_BASE_VTABLE,
        VB_BLOCK_MAP_VTABLE,
    );
    e.mem.set_u32(base.wrapping_add(0x630), 0);
    for offset in [0x870u32, 0x874, 0x878, 0x87c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    for (offset, base_vt, vt) in [
        (0x890u32, WINDOW_MAP_BASE_VTABLE, WINDOW_MAP_VTABLE),
        (
            0x8cc,
            RENDERED_TEXTURE_MAP_BASE_VTABLE,
            RENDERED_TEXTURE_MAP_VTABLE,
        ),
        (
            0x8dc,
            RENDERED_CUBE_MAP_MAP_BASE_VTABLE,
            RENDERED_CUBE_MAP_MAP_VTABLE,
        ),
        (
            0x8ec,
            DYNAMIC_TEXTURE_MAP_BASE_VTABLE,
            DYNAMIC_TEXTURE_MAP_VTABLE,
        ),
    ] {
        construct_map(e, base.wrapping_add(offset), base_vt, vt);
    }
    for offset in [0x8fcu32, 0x908, 0x900, 0x904, 0x914, 0x90c, 0x910] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    for offset in (0x918u32..=0x93c).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    let word =
        |e: &mut Engine, offset: u32, value: u32| e.mem.set_u32(base.wrapping_add(offset), value);
    let half =
        |e: &mut Engine, offset: u32, value: u16| e.mem.set_u16(base.wrapping_add(offset), value);
    word(e, 0xad8, 0);
    word(e, 0xad4, CALLBACK_ARRAY_VTABLE);
    half(e, 0xadc, 0);
    half(e, 0xae0, 0);
    half(e, 0xae2, 1);
    half(e, 0xade, 0);
    half(e, 0xaee, 0);
    word(e, 0xae8, 0);
    half(e, 0xaec, 0);
    half(e, 0xaf0, 0);
    word(e, 0xae4, POINTER_ARRAY_VTABLE);
    half(e, 0xaf2, 1);
    word(e, 0xaf8, 0);
    word(e, 0xaf4, PLAIN_CALLBACK_ARRAY_VTABLE);
    half(e, 0xb02, 1);
    half(e, 0xb00, 0);
    half(e, 0xafc, 0);
    half(e, 0xafe, 0);
    half(e, 0xb12, 1);
    half(e, 0xb0c, 0);
    half(e, 0xb0e, 0);
    half(e, 0xb10, 0);
    word(e, 0xb08, 0);
    word(e, 0xb04, POINTER_ARRAY_VTABLE);
    let fmt_map = base.wrapping_add(0xb14);
    e.mem.set_u32(fmt_map, PIXEL_FORMAT_MAP_BASE_VTABLE);
    e.mem.set_u32(fmt_map.wrapping_add(4), FORMAT_MAP_BUCKETS);
    e.mem.set_u32(fmt_map.wrapping_add(0xc), 0);
    let table = ni_alloc(e, FORMAT_MAP_BUCKET_BYTES);
    e.mem.set_u32(fmt_map.wrapping_add(8), table);
    let size = e.mem.u32(fmt_map.wrapping_add(4)).wrapping_mul(4);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, table, 0, size)
    );
    e.mem.set_u32(fmt_map, PIXEL_FORMAT_MAP_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e6_b990,
        crate::shader::dx9_renderer::init_default_fields(e, crate::word_as(base))
    );
    this
}

// Typed from 00e75a70
pub fn renderer_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let device = e.mem.u32(base + RENDERER_DEVICE);
    e.mem.set_u32(base, DX9_RENDERER_VTABLE);
    if device != 0 {
        if e.mem.u32(base + RENDERER_STATE_OBJECT) != 0 {
            let mut stage = 0u32;
            while stage < e.mem.u32(STAGE_COUNT_GLOBAL) {
                let library = e.mem.u32(base + RENDERER_STATE_OBJECT);
                e.vcall(library, 0xdc, &args![stage, 0u32]);
                stage += 1;
            }
        }
        let mut stream = 0u32;
        while stream < e.mem.u32(base + 0x6e8) {
            let device = e.mem.u32(base + RENDERER_DEVICE);
            e.vcall(
                device,
                SLOT_DEVICE_SET_STREAM_SOURCE,
                &args![stream, 0u32, 0u32, 0u32],
            );
            stream += 1;
        }
        let device = e.mem.u32(base + RENDERER_DEVICE);
        e.vcall(device, SLOT_DEVICE_SET_INDICES, &args![0u32]);
    }

    let mut block = base + 0x700;
    for group in 0..4u32 {
        for _ in 0..0x16 {
            let held = e.mem.u32(block);
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, held]);
            block += 4;
        }
        let slot = base + 0x870 + group * 4;
        let pointer = e.mem.u32(slot);
        if pointer != 0 {
            release_ref(e, pointer);
            e.mem.set_u32(slot, 0);
        }
    }

    let mut item = e.mem.u32(base + 0x620);
    while item != 0 {
        let next = e.mem.u32(item + 0xc);
        let free = e.mem.u32(BLOCK_FREE_LIST_GLOBAL);
        e.mem.set_u32(BLOCK_FREE_LIST_GLOBAL, item);
        e.mem.set_u32(item + 0xc, free);
        item = next;
    }
    e.mem.set_u32(base + 0x620, 0);
    e.mem.set_u32(base + 0x624, 0);
    let mut free = e.mem.u32(BLOCK_FREE_LIST_GLOBAL);
    while free != 0 {
        let next = e.mem.u32(free + 0xc);
        ni_sized_delete(e, free, BLOCK_ITEM_SIZE);
        free = next;
    }
    e.mem.set_u32(BLOCK_FREE_LIST_GLOBAL, 0);

    let map = base + 0x610;
    let mut item = map_first(e, map);
    while item != 0 {
        let key = e.mem.u32(item + 4);
        let mut chain = e.mem.u32(item + 8);
        item = map_next(e, map, item);
        while chain != 0 {
            let following = e.mem.u32(chain + 0x20);
            if following != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b5_7ea0,
                    crate::dispatch::object_callbacks::set_at_initialize_slot(
                        e,
                        Ptr::new(map),
                        key,
                        following,
                    )
                );
            } else {
                map_remove_at(e, map, key);
            }
            ni_sized_delete(e, chain, PREPACK_ENTRY_SIZE);
            chain = following;
        }
    }

    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_f870,
        crate::nimain::material::unload_all_materials(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_5380,
        crate::shader::dx9_renderer_ops::purge_all_d3d_shaders(e, crate::word_as(this))
    );
    let _: u32 = typed_call!(
        super::FAMILY,
        0x00e8_19f0,
        super::d3d_shader_interface::shutdown_shader_system(e)
    );
    typed_call!(
        crate::render::FAMILY,
        0x00e7_cec0,
        crate::render::dx9_buffer_data::release_all_additional_depth_buffers(e)
    );
    for offset in [0x8ccu32, 0x8dc, 0x8ec] {
        map_remove_all(e, base + offset);
    }
    typed_call!(
        super::FAMILY,
        0x00e8_a9b0,
        super::d3d_texture_data::clean_up_all_texture_data(e, base)
    );

    let start = map_first(e, base + 0x890);
    e.with_stack(12, |e, slots| {
        let value_slot = slots.addr();
        let position = value_slot + 4;
        let key_slot = value_slot + 8;
        e.mem.set_u32(position, start);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(value_slot, 0);
            typed_call!(
                super::FAMILY,
                0x00e6_e630,
                super::d3d_renderer_misc::pointer_map_get_next_ref(
                    e,
                    Ptr::new(base + 0x890),
                    Ptr::new(position),
                    Ptr::new(key_slot),
                    Ptr::new(value_slot),
                )
            );
            let value = e.mem.u32(value_slot);
            if value == 0 {
                continue;
            }
            e.mem.set_u32(value_slot, 0);
            let mut index = 0u32;
            if e.vcall(value, 0xa4, &args![]).u32() != 0 {
                loop {
                    let part = e.vcall(value, 0xb0, &args![index]).u32();
                    if part != 0 {
                        let held = e.mem.u32(part + 0x10);
                        if held != 0 {
                            release_ref(e, held);
                            e.mem.set_u32(part + 0x10, 0);
                        }
                    }
                    index = e.mem.u32(value_slot).wrapping_add(1);
                    e.mem.set_u32(value_slot, index);
                    if index >= e.vcall(value, 0xa4, &args![]).u32() {
                        break;
                    }
                }
            }
            let last = e.vcall(value, 0xb4, &args![]).u32();
            if last != 0 {
                let held = e.mem.u32(last + 0x10);
                if held != 0 {
                    release_ref(e, held);
                    e.mem.set_u32(last + 0x10, 0);
                }
            }
            release_ref(e, value);
        }
    });
    map_remove_all(e, base + 0x890);

    let map = base + 0xb14;
    let mut item = map_first(e, map);
    while item != 0 {
        let value = e.mem.u32(item + 8);
        item = map_next(e, map, item);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, value]);
    }

    e.mem.set_u32(base + 0x8a8, 0);
    let object = e.mem.u32(base + 0x8bc);
    delete_object(e, object);
    e.mem.set_u32(base + 0x8bc, 0);
    let object = e.mem.u32(base + 0x8c0);
    if object != 0 {
        delete_object(e, object);
        e.mem.set_u32(base + 0x8c0, 0);
    }
    let object = e.mem.u32(base + 0x8ac);
    if object != 0 {
        let first = e.mem.u32(base + 0x8b0);
        e.vcall(object, 8, &args![first]);
        let object = e.mem.u32(base + 0x8ac);
        let second = e.mem.u32(base + 0x8b4);
        e.vcall(object, 8, &args![second]);
        let object = e.mem.u32(base + 0x8ac);
        delete_object(e, object);
        e.mem.set_u32(base + 0x8ac, 0);
    }
    let object = e.mem.u32(base + RENDERER_STATE_OBJECT);
    delete_object(e, object);
    e.mem.set_u32(base + RENDERER_STATE_OBJECT, 0);
    let object = e.mem.u32(base + 0x8c4);
    delete_object(e, object);
    e.mem.set_u32(base + 0x8c4, 0);
    let lights = e.mem.u32(base + 0x8c8);
    if lights != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_b630,
            super::d3d_light_manager::light_manager_destruct(e, Ptr::new(lights))
        );
        ni_sized_delete(e, lights, LIGHT_MANAGER_SIZE);
    }
    e.mem.set_u32(base + 0x8c8, 0);
    for index in 0..DECL_POINTER_COUNT {
        let slot = DECL_POINTERS_GLOBAL + index * 4;
        let pointer = e.mem.u32(slot);
        if pointer != 0 {
            release_ref(e, pointer);
            e.mem.set_u32(slot, 0);
        }
    }
    let device = e.mem.u32(base + RENDERER_DEVICE);
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base + RENDERER_DEVICE, 0);
    }
    for offset in [0xa80u32, 0xa84, 0xa88] {
        let held = e.mem.u32(base + offset);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, held]);
    }
    let array = e.mem.u32(base + 0xa90);
    ni_free(e, array);
    typed_call!(
        super::FAMILY,
        0x00e6_e730,
        super::d3d_renderer_misc::renderer_clear_arrays_first_pair(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x00e6_e7b0,
        super::d3d_renderer_misc::renderer_clear_arrays_second_pair(e, this)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3520,
        crate::nimain::stream::unregister_loader(e, PERSISTENT_SRC_TEXTURE_NAME)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_8460,
        crate::nimain::persistent_src_texture_renderer_data::register_loader(e)
    );

    destruct_map(
        e,
        base + 0xb14,
        PIXEL_FORMAT_MAP_VTABLE,
        PIXEL_FORMAT_MAP_BASE_VTABLE,
    );
    for (offset, vtable) in [
        (0xb04u32, 0x010e_dae4u32),
        (0xaf4, 0x010e_daf4),
        (0xae4, 0x010e_dae4),
        (0xad4, 0x010e_daec),
    ] {
        let array = e.mem.u32(base + offset + 4);
        e.mem.set_u32(base + offset, vtable);
        ni_free(e, array);
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, base + 0x90c)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, Ptr::new(base + 0x900))
    );
    release_if_non_null(e, e.mem.u32(base + 0x8fc));
    destruct_map(
        e,
        base + 0x8ec,
        DYNAMIC_TEXTURE_MAP_VTABLE,
        DYNAMIC_TEXTURE_MAP_BASE_VTABLE,
    );
    destruct_map(
        e,
        base + 0x8dc,
        RENDERED_CUBE_MAP_MAP_VTABLE,
        RENDERED_CUBE_MAP_MAP_BASE_VTABLE,
    );
    destruct_map(
        e,
        base + 0x8cc,
        RENDERED_TEXTURE_MAP_VTABLE,
        RENDERED_TEXTURE_MAP_BASE_VTABLE,
    );
    destruct_map(e, base + 0x890, WINDOW_MAP_VTABLE, WINDOW_MAP_BASE_VTABLE);
    for offset in [0x87cu32, 0x878, 0x874, 0x870] {
        release_if_non_null(e, e.mem.u32(base + offset));
    }
    release_if_non_null(e, e.mem.u32(base + 0x630));
    destruct_map(
        e,
        base + 0x610,
        VB_BLOCK_MAP_VTABLE,
        VB_BLOCK_MAP_BASE_VTABLE,
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_2b60,
        crate::nimain::renderer::destruct(e, this)
    );
}

#[allow(clippy::too_many_arguments)]
pub fn renderer_create(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
    eighth: u32,
    ninth: u32,
    tenth: u32,
    eleventh: u32,
    twelfth: u32,
    thirteenth: u32,
    fourteenth: u32,
    device: u32,
) -> u32 {
    if engine_core::typed_call!(crate::shader::FAMILY, 0x00e6_9460, crate::shader::dx9_renderer::create_direct3d9(e, crate::word_as(device)); registers device).i32() == -1 {
        let _: u32 = typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d5f,
            crate::crt::string::strncpy_s(
                e,
                ERROR_MESSAGE_GLOBAL,
                0x100,
                CREATION_FAILED_TEXT,
                0xff
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e);
            words INVALID_DEVICE_TEXT
        );
        return 0;
    }
    let block = ni_new(e, RENDERER_SIZE);
    let renderer = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_54a0,
            renderer_construct(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    };
    let initialized = typed_call!(
        super::FAMILY,
        0x00e7_2e60,
        super::dx9_renderer_ops::initialize(
            e,
            Ptr::new(renderer),
            first,
            second,
            third,
            fourth,
            fifth,
            sixth,
            seventh,
            eighth,
            ninth,
            tenth,
            eleventh,
            twelfth,
            thirteenth,
            fourteenth
        )
    );
    if initialized == 0 {
        delete_object(e, renderer);
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3520,
        crate::nimain::stream::unregister_loader(e, PERSISTENT_SRC_TEXTURE_NAME)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4900,
        crate::nimain::stream::register_loader(
            e,
            PERSISTENT_SRC_TEXTURE_NAME,
            PERSISTENT_SRC_TEXTURE_LOADER
        )
    );
    renderer
}

// Typed from 00e76210
pub fn renderer_create_entry(e: &mut Engine, words: &[u32]) -> Ret {
    renderer_create(
        e, words[0], words[1], words[2], words[3], words[4], words[5], words[6], words[7],
        words[8], words[9], words[10], words[11], words[12], words[13], words[14],
    )
    .into_ret()
}

// Typed from 00e76660
pub fn declaration_add_element(e: &mut Engine, this: Ptr, entry: Ptr, stream: u32) -> u32 {
    let base = this.addr();
    let source = entry.addr();
    let slot = |e: &Engine| {
        let index = e.mem.u32(base + 0x18);
        e.mem.u32(base + 0x2c).wrapping_add(index.wrapping_mul(8))
    };
    let at = slot(e);
    e.mem.set_u16(at, low_u16(stream));
    let at = slot(e);
    let offset = e.mem.u16(source + 4);
    e.mem.set_u16(at.wrapping_add(2), offset);
    let code = e.mem.u32(source + 0xc);
    let value = e
        .mem
        .u8(TYPE_TABLE_GLOBAL.wrapping_add(code.wrapping_mul(4)));
    let at = slot(e);
    e.mem.set_u8(at.wrapping_add(4), value);
    let code = e.mem.u32(source + 0x10);
    let value = e
        .mem
        .u8(METHOD_TABLE_GLOBAL.wrapping_add(code.wrapping_mul(4)));
    let at = slot(e);
    e.mem.set_u8(at.wrapping_add(5), value);
    let code = e.mem.u32(source + 0x14);
    let value = e
        .mem
        .u8(USAGE_TABLE_GLOBAL.wrapping_add(code.wrapping_mul(4)));
    let at = slot(e);
    e.mem.set_u8(at.wrapping_add(6), value);
    let value = e.mem.u8(source + 0x18);
    let at = slot(e);
    e.mem.set_u8(at.wrapping_add(7), value);
    let index = e.mem.u32(base + 0x18).wrapping_add(1);
    e.mem.set_u32(base + 0x18, index);
    let code = bits_to_i32(e.mem.u32(source + 0xc));
    if code >= 0x12 {
        return 0;
    }
    e.mem
        .u32(SIZE_TABLE_GLOBAL.wrapping_add(i32_to_bits(code).wrapping_mul(4)))
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e6_e8f0, vb_block_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_e930, vb_block_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_e970, window_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_e9b0, window_map_delete(Ptr, u32) -> Ptr),
        entry!(
            0x00e6_e9f0,
            rendered_texture_map_base_delete(Ptr, u32) -> Ptr
        ),
        entry!(0x00e6_ea30, rendered_texture_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_ea70, rendered_cube_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_eab0, rendered_cube_map_delete(Ptr, u32) -> Ptr),
        entry!(
            0x00e6_eaf0,
            dynamic_texture_map_base_delete(Ptr, u32) -> Ptr
        ),
        entry!(0x00e6_eb30, dynamic_texture_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_eb70, malloc_pointer_array_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_eba0, pixel_format_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_ebe0, pixel_format_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e6_ec20, shutdown_direct3d_globals()),
        entry!(0x00e6_fda0, set_skinned_model_transform(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00e7_15a0,
            render_geometry_passes(Ptr, Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x00e7_54a0, renderer_construct(Ptr) -> Ptr),
        entry!(0x00e7_5a70, renderer_destruct(Ptr)),
        (0x00e7_6210, renderer_create_entry as AbiFn),
        entry!(0x00e7_6660, declaration_add_element(Ptr, Ptr, u32) -> u32),
    ]
}
