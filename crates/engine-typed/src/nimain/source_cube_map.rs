//! `NiSourceCubeMap`: renderer data, stream IO, equality, face loading, factories,
//! deleting destructor and viewer strings (`00a5fe30` is excluded by scope).

use super::helpers::{
    add_ref, append_viewer_class_name, assign_fixed_string, assign_ref_counted, copy_words,
    empty_fixed_string, ni_alloc, ni_free, ni_new, ni_sized_delete, release_and_clear, release_ref,
    stream_io,
};
use super::layout::NiPixelData;
use super::{image_converter, pixel_data, source_texture};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiSourceCubeMap` RTTI, vtable, size and field offsets.
const SOURCE_CUBE_MAP_RTTI: u32 = 0x011f_4454;
const SOURCE_CUBE_MAP_VTABLE: u32 = 0x0109_babc;
const SOURCE_CUBE_MAP_SIZE: u32 = 0x4c;
const PIXEL_DATA_SIZE: u32 = 0x74;
const SEARCH_PATH_BYTES: u32 = 0x210;
const PATH_BUFFER_SIZE: u32 = 0x104;
const FACE_COUNT: u32 = 6;

const FIELD_PIXEL_LAYOUT: u32 = 0x18;
const FIELD_ALPHA_FMT: u32 = 0x1c;
const FIELD_MIP_MAPPED: u32 = 0x20;
const FIELD_FILENAME: u32 = 0x30;
const FIELD_PLATFORM_FILENAME: u32 = 0x34;
const FIELD_SOURCE_PIXEL_DATA: u32 = 0x3c;
const FIELD_STATIC: u32 = 0x40;
const FIELD_FILE: u32 = 0x44;
const FIELD_CUBE_EXTRA: u32 = 0x48;

/// Globals (`NiRenderer::ms_pkRenderer`, preload flag).
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const LOAD_AT_ONCE: u32 = 0x011a_9594;

/// Virtual table slots.
const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_SEARCH_RESET: u32 = 0x04;
const SLOT_SEARCH_NEXT: u32 = 0x08;
const SLOT_CONVERTER_READ: u32 = 0x0c;
const SLOT_LOAD_FROM_FILE: u32 = 0xa4;
const SLOT_RENDERER_CREATE_CUBE_MAP_DATA: u32 = 0x144;

/// `NiStream` offsets, version threshold and non-native helpers.
const STREAM_VERSION: u32 = 0xd8;
const STREAM_SEARCH_PATH: u32 = 0x1e8;
const VERSION_10_3_0_6: u32 = 0x0a03_0006;

fn alloc_cube_map(e: &mut Engine) -> u32 {
    let block = ni_new(e, SOURCE_CUBE_MAP_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_fc10,
            source_texture::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, SOURCE_CUBE_MAP_VTABLE);
        e.mem.set_u32(block.wrapping_add(FIELD_CUBE_EXTRA), 0);
        block
    } else {
        0
    }
}

fn delete_file(e: &mut Engine, this: u32) {
    let file = e.mem.u32(this + FIELD_FILE);
    if file != 0 {
        e.vcall(file, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        e.mem.set_u32(this + FIELD_FILE, 0);
    }
}

fn release_faces(e: &mut Engine, faces: u32) {
    for index in (0..FACE_COUNT).rev() {
        let face = e.mem.u32(faces + 4 * index);
        if face != 0 {
            release_ref(e, face);
        }
    }
}

fn init_cube_map_from_name(e: &mut Engine, name: Ptr, preferences: Ptr) -> u32 {
    let map = alloc_cube_map(e);
    copy_words(
        e,
        map.wrapping_add(FIELD_PIXEL_LAYOUT),
        preferences.addr(),
        3,
    );
    let file = map.wrapping_add(FIELD_FILENAME);
    let new_name = e.mem.u32(name.addr());
    assign_fixed_string(e, file, new_name);
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_7500,
        crate::animation::kfm_tool::standardize_file_path(e, Ptr::new(file))
    );
    typed_call!(
        super::FAMILY,
        0x00a7_6960,
        image_converter::convert_filename_to_platform_specific_fixed(
            e,
            Ptr::new(file),
            Ptr::new(map.wrapping_add(FIELD_PLATFORM_FILENAME))
        )
    );
    if e.mem.u32(map.wrapping_add(FIELD_CUBE_EXTRA)) != 0 {
        e.mem.set_u32(map.wrapping_add(FIELD_CUBE_EXTRA), 0);
    }
    map
}

// Typed from 00a60800
pub fn create_renderer_data(e: &mut Engine, this: Ptr) -> bool {
    let renderer = e.mem.u32(RENDERER_INSTANCE);
    if renderer != 0
        && !e
            .vcall(renderer, SLOT_RENDERER_CREATE_CUBE_MAP_DATA, &args![this])
            .bool()
    {
        delete_file(e, this.addr());
        return false;
    }
    delete_file(e, this.addr());
    true
}

// Typed from 00a60850
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a5_fa90,
        source_texture::register_streamables(e, Ptr::new(this.addr()), stream)
    ) != 0
}

// Typed from 00a60870
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_0600,
        source_texture::save_binary(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00a60880
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_fae0,
        source_texture::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    e.mem.u32(a + FIELD_PIXEL_LAYOUT) == e.mem.u32(b + FIELD_PIXEL_LAYOUT)
        && e.mem.u32(a + FIELD_MIP_MAPPED) == e.mem.u32(b + FIELD_MIP_MAPPED)
        && e.mem.u32(a + FIELD_ALPHA_FMT) == e.mem.u32(b + FIELD_ALPHA_FMT)
        && e.mem.u8(a + FIELD_STATIC) == e.mem.u8(b + FIELD_STATIC)
}

// Typed from 00a608c0
pub fn load_pixel_data_from_file(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t + FIELD_SOURCE_PIXEL_DATA) != 0 {
        return;
    }
    if e.mem.u32(t + FIELD_PLATFORM_FILENAME) == empty_fixed_string(e) {
        return;
    }
    let converter = typed_call!(
        super::FAMILY,
        0x00a7_6640,
        image_converter::get_image_converter(e)
    )
    .addr();
    let extra = e.mem.u32(t + FIELD_FILE);
    let name = e.mem.u32(t + FIELD_PLATFORM_FILENAME);
    let data = e
        .vcall(converter, SLOT_CONVERTER_READ, &args![name, 0u32, extra])
        .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_f860,
        crate::dispatch::methods::interlocked_decrement_initialize(
            e,
            Ptr::new(t + FIELD_SOURCE_PIXEL_DATA),
            Ptr::new(data)
        )
    );
    e.mem.set_u32(t + FIELD_FILE, 0);
}

// Typed from 00a60910
pub fn destroy_app_pixel_data(e: &mut Engine, this: Ptr) {
    release_and_clear(e, this.addr() + FIELD_SOURCE_PIXEL_DATA);
}

// Typed from 00a60940
#[allow(clippy::too_many_arguments)]
pub fn load_from_pixel_data(
    e: &mut Engine,
    this: Ptr,
    face_0: Ptr<NiPixelData>,
    face_1: Ptr<NiPixelData>,
    face_2: Ptr<NiPixelData>,
    face_3: Ptr<NiPixelData>,
    face_4: Ptr<NiPixelData>,
    face_5: Ptr<NiPixelData>,
) {
    let base = this.addr();
    let block = ni_new(e, PIXEL_DATA_SIZE);
    let data = if block != 0 {
        let levels = e.get(face_0, NiPixelData::m_uiMipmapLevels);
        let heights = e.get(face_0, NiPixelData::m_puiHeight);
        let height = e.mem.u32(heights);
        let widths = e.get(face_0, NiPixelData::m_puiWidth);
        let width = e.mem.u32(widths);
        let format = face_0.addr().wrapping_add(8);
        typed_call!(
            super::FAMILY,
            0x00a7_c190,
            pixel_data::sized_constructor(
                e,
                Ptr::new(block),
                width,
                height,
                Ptr::new(format),
                levels,
                FACE_COUNT
            )
        )
        .addr()
    } else {
        0
    };
    assign_ref_counted(e, base.wrapping_add(FIELD_SOURCE_PIXEL_DATA), data);
    let faces = [face_0, face_1, face_2, face_3, face_4, face_5];
    e.with_stack(0x18, |e, held| {
        let held = held.addr();
        for index in 0..FACE_COUNT {
            e.mem.set_u32(held + 4 * index, 0);
        }
        for (index, face) in faces.iter().enumerate() {
            let idx = u32::try_from(index).unwrap_or(0);
            assign_ref_counted(e, held + 4 * idx, face.addr());
        }
        for index in 0..FACE_COUNT {
            let source = Ptr::<NiPixelData>::new(e.mem.u32(held + 4 * index));
            if e.get(source, NiPixelData::m_uiMipmapLevels) == 0 {
                continue;
            }
            let mut level = 0u32;
            loop {
                let target =
                    Ptr::<NiPixelData>::new(e.mem.u32(base.wrapping_add(FIELD_SOURCE_PIXEL_DATA)));
                let offsets = e.get(source, NiPixelData::m_puiOffsetInBytes);
                let next = e.mem.u32(offsets.wrapping_add(4 * level + 4));
                let start = e.mem.u32(offsets.wrapping_add(4 * level));
                let size = next.wrapping_sub(start);
                let from = start.wrapping_add(e.get(source, NiPixelData::m_pucPixels));
                let target_offsets = e.get(target, NiPixelData::m_puiOffsetInBytes);
                let target_levels = e.get(target, NiPixelData::m_uiMipmapLevels);
                let face_size = e.mem.u32(target_offsets.wrapping_add(4 * target_levels));
                let to = face_size
                    .wrapping_mul(index)
                    .wrapping_add(e.mem.u32(target_offsets.wrapping_add(4 * level)))
                    .wrapping_add(e.get(target, NiPixelData::m_pucPixels));
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_44d0,
                    crate::crt::mem::memcpy(e, to, from, size)
                );
                level += 1;
                if level >= e.get(source, NiPixelData::m_uiMipmapLevels) {
                    break;
                }
            }
        }
        release_faces(e, held);
    });
}

// Typed from 00a60ba0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_10_3_0_6 {
        typed_call!(
            super::FAMILY,
            0x00a5_f9a0,
            source_texture::link_object(e, Ptr::new(this.addr()), stream)
        );
        return;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7360,
        crate::animation::forwarding::ni_sequence_stream_helper_link_object(e, this, stream)
    );
    e.with_stack(0x18, |e, faces| {
        let faces = faces.addr();
        if typed_call!(
            super::FAMILY,
            0x00a6_3460,
            super::stream::get_number_of_link_ids(e, stream.cast())
        ) == FACE_COUNT
        {
            for index in 0..FACE_COUNT {
                let face = typed_call!(
                    super::FAMILY,
                    0x00a6_3430,
                    super::stream::get_object_from_link_id(e, stream.cast())
                );
                assign_ref_counted(e, faces + 4 * index, face);
            }
        }
        if e.mem.u32(this.addr() + FIELD_SOURCE_PIXEL_DATA) == 0 {
            let face = |e: &Engine, index: u32| Ptr::new(e.mem.u32(faces + 4 * index));
            let (f0, f1, f2) = (face(e, 0), face(e, 1), face(e, 2));
            let (f3, f4, f5) = (face(e, 3), face(e, 4), face(e, 5));
            typed_call!(
                super::FAMILY,
                0x00a6_0940,
                load_from_pixel_data(e, this, f0, f1, f2, f3, f4, f5)
            );
        }
        release_faces(e, faces);
    });
}

// Typed from 00a60cb0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SOURCE_CUBE_MAP_RTTI)
}

// Typed from 00a60cc0
#[allow(clippy::too_many_arguments)]
pub fn load_from_files(
    e: &mut Engine,
    this: Ptr,
    name_0: Ptr,
    name_1: Ptr,
    name_2: Ptr,
    name_3: Ptr,
    name_4: Ptr,
    name_5: Ptr,
    search_path: Ptr,
) {
    let names = [name_0, name_1, name_2, name_3, name_4, name_5];
    e.with_stack(0x148, |e, frame| {
        let frame = frame.addr();
        let faces = frame + 4;
        let buffer = frame + 0x40;
        let search = search_path.addr();
        let converter = typed_call!(
            super::FAMILY,
            0x00a7_6640,
            image_converter::get_image_converter(e)
        )
        .addr();
        for index in 0..FACE_COUNT {
            let name = names[usize::try_from(index).unwrap_or(0)].addr();
            let size = u32::try_from(e.mem.cstr(name).len())
                .unwrap_or(u32::MAX)
                .wrapping_add(1);
            let copy = ni_alloc(e, size);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(name))
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_2a00,
                crate::crt::ni_path::standardize(e, Ptr::new(copy))
            );
            let converted = typed_call!(
                super::FAMILY,
                0x00a7_68b0,
                image_converter::convert_filename_to_platform_specific(e, Ptr::new(copy))
            )
            .addr();
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_2540,
                crate::crt::ni_path::search_path_set_file_path(e, search_path, Ptr::new(converted))
            );
            e.vcall(search, SLOT_SEARCH_RESET, &args![]);
            let mut more = e
                .vcall(search, SLOT_SEARCH_NEXT, &args![buffer, PATH_BUFFER_SIZE])
                .bool();
            while more {
                if typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1a30,
                    crate::crt::ni_file::access(e, buffer, 0)
                ) {
                    let texture = e
                        .vcall(converter, SLOT_CONVERTER_READ, &args![buffer, 0u32, 0u32])
                        .u32();
                    assign_ref_counted(e, faces + 4 * index, texture);
                    ni_free(e, converted);
                    ni_free(e, copy);
                    break;
                }
                more = e
                    .vcall(search, SLOT_SEARCH_NEXT, &args![buffer, PATH_BUFFER_SIZE])
                    .bool();
            }
            if e.mem.u32(faces + 4 * index) == 0 {
                release_faces(e, faces);
                return;
            }
        }
        let face = |e: &Engine, index: u32| Ptr::new(e.mem.u32(faces + 4 * index));
        let (f0, f1, f2) = (face(e, 0), face(e, 1), face(e, 2));
        let (f3, f4, f5) = (face(e, 3), face(e, 4), face(e, 5));
        typed_call!(
            super::FAMILY,
            0x00a6_0940,
            load_from_pixel_data(e, this, f0, f1, f2, f3, f4, f5)
        );
        release_faces(e, faces);
    });
}

// Typed from 00a60f30
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(alloc_cube_map(e))
}

// Typed from 00a60f60
pub fn create_from_file(e: &mut Engine, name: Ptr, renderer: Ptr, preferences: Ptr) -> Ptr {
    let map = init_cube_map_from_name(e, name, preferences);
    if e.global::<u8>(LOAD_AT_ONCE) != 0 {
        e.vcall(map, SLOT_LOAD_FROM_FILE, &args![]);
        if !renderer.is_null()
            && !e
                .vcall(
                    renderer.addr(),
                    SLOT_RENDERER_CREATE_CUBE_MAP_DATA,
                    &args![map],
                )
                .bool()
        {
            e.vcall(map, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return Ptr::NULL;
        }
    }
    Ptr::new(map)
}

// Typed from 00a61040
pub fn create_from_file_extra(
    e: &mut Engine,
    name: Ptr,
    extra: u32,
    renderer: Ptr,
    preferences: Ptr,
) -> Ptr {
    let map = init_cube_map_from_name(e, name, preferences);
    e.mem.set_u32(map.wrapping_add(FIELD_FILE), extra);
    e.vcall(map, SLOT_LOAD_FROM_FILE, &args![]);
    if !renderer.is_null()
        && !e
            .vcall(
                renderer.addr(),
                SLOT_RENDERER_CREATE_CUBE_MAP_DATA,
                &args![map],
            )
            .bool()
    {
        e.vcall(map, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        return Ptr::NULL;
    }
    Ptr::new(map)
}

// Typed from 00a61120
#[allow(clippy::too_many_arguments)]
pub fn create_from_files(
    e: &mut Engine,
    name_0: Ptr,
    name_1: Ptr,
    name_2: Ptr,
    name_3: Ptr,
    name_4: Ptr,
    name_5: Ptr,
    renderer: Ptr,
    _unused_7: u32,
    preferences: Ptr,
) -> Ptr {
    let map = alloc_cube_map(e);
    copy_words(
        e,
        map.wrapping_add(FIELD_PIXEL_LAYOUT),
        preferences.addr(),
        3,
    );
    e.with_stack(SEARCH_PATH_BYTES, |e, search_path| {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_24d0,
            crate::crt::ni_system::ni_search_path_construct(e, search_path)
        );
        typed_call!(
            super::FAMILY,
            0x00a6_0cc0,
            load_from_files(
                e,
                Ptr::new(map),
                name_0,
                name_1,
                name_2,
                name_3,
                name_4,
                name_5,
                search_path
            )
        );
        if e.mem.u32(map.wrapping_add(FIELD_CUBE_EXTRA)) != 0 {
            e.mem.set_u32(map.wrapping_add(FIELD_CUBE_EXTRA), 0);
        }
        let keep = renderer.is_null()
            || (e.mem.u32(map.wrapping_add(FIELD_SOURCE_PIXEL_DATA)) != 0
                && e.vcall(
                    renderer.addr(),
                    SLOT_RENDERER_CREATE_CUBE_MAP_DATA,
                    &args![map],
                )
                .bool());
        if keep {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_24f0,
                crate::crt::ni_system::ni_search_path_destruct(e, search_path)
            );
            Ptr::new(map)
        } else {
            e.vcall(map, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_24f0,
                crate::crt::ni_system::ni_search_path_destruct(e, search_path)
            );
            Ptr::NULL
        }
    })
}

// Typed from 00a61250
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), SOURCE_CUBE_MAP_VTABLE);
    release_and_clear(e, this.addr() + FIELD_SOURCE_PIXEL_DATA);
    typed_call!(
        super::FAMILY,
        0x00a5_fca0,
        source_texture::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SOURCE_CUBE_MAP_SIZE);
    }
    this
}

// Typed from 00a612a0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    if e.mem.u32(stream_addr + STREAM_VERSION) >= VERSION_10_3_0_6 {
        typed_call!(
            super::FAMILY,
            0x00a6_0180,
            source_texture::load_binary(e, Ptr::new(base), stream)
        );
        return;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7350,
        crate::animation::forwarding::ni_sequence_stream_helper_load_binary(e, this, stream)
    );
    add_ref(e, base);
    e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let static_byte = frame + 0x03;
        let word_04 = frame + 0x04;
        let word_08 = frame + 0x08;
        let names = frame + 0x0c;
        e.with_stack(4, |e, argument| {
            let external = argument.addr();
            e.mem.set_u32(external, stream_addr);
            e.mem.set_u8(external, 0);
            e.mem.set_u32(word_04, 1);
            stream_io(e, stream, false, external, 1, word_04, 1);
            for index in 0..FACE_COUNT {
                e.mem.set_u32(names + 4 * index, 0);
            }
            for index in 0..FACE_COUNT {
                typed_call!(
                    super::FAMILY,
                    0x00a6_4ce0,
                    super::stream::load_c_string(e, stream.cast(), Ptr::new(names + 4 * index))
                );
            }
            typed_call!(
                super::FAMILY,
                0x00a6_4700,
                super::stream::set_number_of_link_ids(e, stream.cast(), FACE_COUNT)
            );
            for _ in 0..FACE_COUNT {
                typed_call!(
                    super::FAMILY,
                    0x00a6_45b0,
                    super::stream::read_link_id(e, stream.cast())
                );
            }
            if e.mem.u8(external) != 0 {
                let search_path = Ptr::new(e.mem.u32(stream_addr + STREAM_SEARCH_PATH));
                let name = |e: &Engine, index: u32| Ptr::new(e.mem.u32(names + 4 * index));
                let (n0, n1, n2) = (name(e, 0), name(e, 1), name(e, 2));
                let (n3, n4, n5) = (name(e, 3), name(e, 4), name(e, 5));
                typed_call!(
                    super::FAMILY,
                    0x00a6_0cc0,
                    load_from_files(e, this, n0, n1, n2, n3, n4, n5, search_path)
                );
            }
        });
        for index in 0..FACE_COUNT {
            let name = e.mem.u32(names + 4 * index);
            ni_free(e, name);
        }
        e.mem.set_u32(word_04, 4);
        stream_io(e, stream, false, word_08, 4, word_04, 1);
        let layout = e.mem.u32(word_08);
        e.mem.set_u32(base + FIELD_PIXEL_LAYOUT, layout);
        e.mem.set_u32(word_08, 4);
        stream_io(e, stream, false, word_04, 4, word_08, 1);
        let mipmap = e.mem.u32(word_04);
        e.mem.set_u32(base + FIELD_MIP_MAPPED, mipmap);
        e.mem.set_u32(word_08, 4);
        stream_io(e, stream, false, word_04, 4, word_08, 1);
        let alpha = e.mem.u32(word_04);
        let old_static = e.mem.u8(base + FIELD_STATIC);
        e.mem.set_u32(base + FIELD_ALPHA_FMT, alpha);
        e.mem.set_u8(static_byte, old_static);
        e.mem.set_u32(word_08, 1);
        stream_io(e, stream, false, static_byte, 1, word_08, 1);
        let value = e.mem.u8(static_byte) != 0;
        e.mem.set_u8(base + FIELD_STATIC, u8::from(value));
    });
    release_ref(e, base);
}

// Typed from 00a61480
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_0770,
        source_texture::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    append_viewer_class_name(e, SOURCE_CUBE_MAP_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_0800, create_renderer_data(Ptr) -> bool),
        entry!(0x00a6_0850, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a6_0870, save_binary(Ptr, Ptr)),
        entry!(0x00a6_0880, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_08c0, load_pixel_data_from_file(Ptr)),
        entry!(0x00a6_0910, destroy_app_pixel_data(Ptr)),
        entry!(
            0x00a6_0940,
            load_from_pixel_data(
                Ptr,
                Ptr<NiPixelData>,
                Ptr<NiPixelData>,
                Ptr<NiPixelData>,
                Ptr<NiPixelData>,
                Ptr<NiPixelData>,
                Ptr<NiPixelData>,
            )
        ),
        entry!(0x00a6_0ba0, link_object(Ptr, Ptr)),
        entry!(0x00a6_0cb0, get_rtti() -> Ptr),
        entry!(
            0x00a6_0cc0,
            load_from_files(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00a6_0f30, create_object() -> Ptr),
        entry!(0x00a6_0f60, create_from_file(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a6_1040, create_from_file_extra(Ptr, u32, Ptr, Ptr) -> Ptr),
        entry!(
            0x00a6_1120,
            create_from_files(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr) -> Ptr
        ),
        entry!(0x00a6_1250, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_12a0, load_binary(Ptr, Ptr)),
        entry!(0x00a6_1480, get_viewer_strings(Ptr, Ptr)),
    ]
}
