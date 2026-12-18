//! `NiImageConverter`: singleton lifecycle, file/header reading, platform filename conversion
//! and pixel data conversion (`00a76640`..`00a76c10`).

use super::helpers::{
    assign_ref_counted, name_add_ref, name_release, ni_alloc, ni_free, ni_new, ni_sized_delete,
    release_ref, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE,
    REF_OBJECT_COUNT,
};
use super::{nif_image_reader, palette, pixel_data};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiImageConverter` globals, vtable, sizes and field offsets.
const PLATFORM_DIRECTORY: u32 = 0x011f_4a78;
const IMAGE_CONVERTER_SLOT: u32 = 0x011f_4a7c;
const IMAGE_CONVERTER_VTABLE: u32 = 0x0109_d9a4;
const CONVERTER_SIZE: u32 = 0x780;
const READER_OFFSET: u32 = 0x80;
const FILENAME_SIZE: u32 = 0x404;
const FILENAME_EXT_OFFSET: u32 = 0x103;
const FILENAME_PLATFORM_OFFSET: u32 = 0x303;
const PLATFORM_PART_SIZE: u32 = 0x100;
const PATH_BUFFER_SIZE: u32 = 0x104;
const FILE_BUFFER_SIZE: u32 = 0x8000;
const PIXEL_DATA_SIZE: u32 = 0x74;
const PALETTE_SIZE: u32 = 0x24;

/// `NiPixelData` field offsets.
const PIXEL_DATA_FORMAT: u32 = 0x08;
const PIXEL_DATA_PALETTE: u32 = 0x4c;
const PIXEL_DATA_PIXELS: u32 = 0x50;
const PIXEL_DATA_WIDTHS: u32 = 0x54;
const PIXEL_DATA_HEIGHTS: u32 = 0x58;
const PIXEL_DATA_OFFSETS: u32 = 0x5c;
const PIXEL_DATA_LEVELS: u32 = 0x60;

/// Virtual slots on `NiImageReader` and `NiFile`.
const SLOT_FILE_DELETE: u32 = 0x00;
const SLOT_FILE_GOOD: u32 = 0x04;
const SLOT_READER_CAN_READ: u32 = 0x04;
const SLOT_READER_READ_FILE: u32 = 0x08;
const SLOT_READER_READ_HEADER: u32 = 0x0c;

/// Callees not yet native.
const GET_FIXED_STRING: u32 = 0x00a5_b690;

/// Shared destructor body (inlined into both `00a76680` and `00a76bb0` in the exe).
fn destroy_body(e: &mut Engine, base: u32) {
    e.mem.set_u32(base, IMAGE_CONVERTER_VTABLE);
    let directory = e.mem.u32(PLATFORM_DIRECTORY);
    if directory != 0 {
        ni_free(e, directory);
    }
    e.mem.set_u32(PLATFORM_DIRECTORY, 0);
    typed_call!(
        super::FAMILY,
        0x00a8_ada0,
        nif_image_reader::destruct(e, Ptr::new(base + READER_OFFSET))
    );
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

/// Runs `body` with a stack `NiFilename` if the embedded reader accepts `path`'s extension.
fn with_reader<T>(
    e: &mut Engine,
    this: Ptr,
    path: Ptr,
    no: T,
    body: impl FnOnce(&mut Engine, u32) -> T,
) -> T {
    e.with_stack(FILENAME_SIZE, |e, filename| {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_27d0,
            crate::crt::ni_path::filename_construct(e, filename, path)
        );
        let reader = this.addr() + READER_OFFSET;
        if !e
            .vcall(
                reader,
                SLOT_READER_CAN_READ,
                &args![filename.addr() + FILENAME_EXT_OFFSET],
            )
            .bool()
        {
            return no;
        }
        body(e, reader)
    })
}

// Typed from 00a76640
pub fn get_image_converter(e: &mut Engine) -> Ptr {
    Ptr::new(e.mem.u32(IMAGE_CONVERTER_SLOT))
}

// Typed from 00a76650
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, IMAGE_CONVERTER_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a8_ae50,
        nif_image_reader::construct(e, Ptr::new(base + READER_OFFSET))
    );
    this
}

// Typed from 00a76680
pub fn destruct(e: &mut Engine, this: Ptr) {
    destroy_body(e, this.addr());
}

// Typed from 00a766d0
#[allow(clippy::too_many_arguments)]
pub fn read_image_file_info(
    e: &mut Engine,
    this: Ptr,
    path: Ptr,
    format: Ptr,
    mipmap: Ptr,
    width: Ptr,
    height: Ptr,
    faces: Ptr,
) -> bool {
    with_reader(e, this, path, false, |e, reader| {
        let file = typed_call!(
            crate::crt::FAMILY,
            0x00aa_1a20,
            crate::crt::ni_file::get_file(e, path.addr(), 0, FILE_BUFFER_SIZE)
        );
        if file == 0 {
            return false;
        }
        if !e.vcall(file, SLOT_FILE_GOOD, &args![]).bool() {
            e.vcall(file, SLOT_FILE_DELETE, &args![1u32]);
            return false;
        }
        let read = e
            .vcall(
                reader,
                SLOT_READER_READ_HEADER,
                &args![file, width, height, format, mipmap, faces],
            )
            .bool();
        e.vcall(file, SLOT_FILE_DELETE, &args![1u32]);
        read
    })
}

// Typed from 00a767c0
pub fn read_image_file(
    e: &mut Engine,
    this: Ptr,
    path: Ptr,
    pixel_data_ptr: Ptr,
    file: Ptr,
) -> Ptr {
    let given = file.addr();
    let read = with_reader(e, this, path, None, |e, reader| {
        let mut opened = given;
        if opened == 0 {
            opened = typed_call!(
                crate::crt::FAMILY,
                0x00aa_1a20,
                crate::crt::ni_file::get_file(e, path.addr(), 0, FILE_BUFFER_SIZE)
            );
            if opened == 0 {
                return Some(0);
            }
        }
        if !e.vcall(opened, SLOT_FILE_GOOD, &args![]).bool() {
            e.vcall(opened, SLOT_FILE_DELETE, &args![1u32]);
            return Some(0);
        }
        let data = e
            .vcall(
                reader,
                SLOT_READER_READ_FILE,
                &args![opened, pixel_data_ptr],
            )
            .u32();
        e.vcall(opened, SLOT_FILE_DELETE, &args![1u32]);
        Some(data)
    });
    match read {
        Some(data) => Ptr::new(data),
        None => {
            if given != 0 {
                e.vcall(given, SLOT_FILE_DELETE, &args![1u32]);
            }
            Ptr::NULL
        }
    }
}

// Typed from 00a76890
pub fn can_convert_pixel_data(e: &mut Engine, _this: Ptr, source: Ptr, destination: Ptr) -> bool {
    typed_call!(
        crate::shader::FAMILY,
        0x00a7_6540,
        crate::shader::d3d_renderer_misc::pixel_format_eq(e, source, destination)
    )
}

// Typed from 00a768b0
pub fn convert_filename_to_platform_specific(e: &mut Engine, name: Ptr) -> Ptr {
    let buffer = ni_alloc(e, PATH_BUFFER_SIZE);
    let directory = e.mem.u32(PLATFORM_DIRECTORY);
    if directory != 0 {
        e.with_stack(FILENAME_SIZE + 4, |e, filename| {
            let f = filename.addr();
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_27d0,
                crate::crt::ni_path::filename_construct(e, filename, name)
            );
            let directory = e.mem.u32(PLATFORM_DIRECTORY);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    Ptr::new(f + FILENAME_PLATFORM_OFFSET),
                    PLATFORM_PART_SIZE,
                    Ptr::new(directory)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_29d0,
                crate::crt::ni_system::join_filename_jump(
                    e,
                    filename,
                    Ptr::new(buffer),
                    PATH_BUFFER_SIZE
                )
            );
        });
    } else {
        let mut length = 0u32;
        while e.mem.u8(name.addr().wrapping_add(length)) != 0 {
            length += 1;
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d5f,
            crate::crt::string::strncpy_s(e, buffer, PATH_BUFFER_SIZE, name.addr(), length)
        );
    }
    Ptr::new(buffer)
}

// Typed from 00a76960
pub fn convert_filename_to_platform_specific_fixed(e: &mut Engine, source: Ptr, destination: Ptr) {
    let target = destination.addr();
    if e.mem.u32(PLATFORM_DIRECTORY) != 0 {
        e.with_stack(FILENAME_SIZE + PATH_BUFFER_SIZE + 4, |e, frame| {
            let f = frame.addr();
            let buffer = f + FILENAME_SIZE;
            let name = e.mem.u32(source.addr());
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_27d0,
                crate::crt::ni_path::filename_construct(e, frame, Ptr::new(name))
            );
            let directory = e.mem.u32(PLATFORM_DIRECTORY);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    Ptr::new(f + FILENAME_PLATFORM_OFFSET),
                    PLATFORM_PART_SIZE,
                    Ptr::new(directory)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_29d0,
                crate::crt::ni_system::join_filename_jump(
                    e,
                    frame,
                    Ptr::new(buffer),
                    PATH_BUFFER_SIZE
                )
            );
            let old = e.mem.u32(target);
            if old != buffer {
                let handle = e.call(GET_FIXED_STRING, &args![buffer]).u32();
                e.mem.set_u32(target, handle);
                name_release(e, old);
            }
        });
        return;
    }
    let handle = e.mem.u32(source.addr());
    if e.mem.u32(target) == handle {
        return;
    }
    name_add_ref(e, handle);
    let old = e.mem.u32(target);
    name_release(e, old);
    e.mem.set_u32(target, handle);
}

// Typed from 00a76a60
pub fn set_pixel_data_palette(e: &mut Engine, this: Ptr, pal: Ptr) {
    assign_ref_counted(e, this.addr() + PIXEL_DATA_PALETTE, pal.addr());
}

// Typed from 00a76ab0
pub fn init_default(e: &mut Engine) {
    let block = ni_new(e, CONVERTER_SIZE);
    let object = if block == 0 {
        0
    } else {
        e.mem.set_u32(block, NI_REF_OBJECT_VTABLE);
        e.mem.set_u32(block + 4, 0);
        e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
        e.mem.set_u32(block, IMAGE_CONVERTER_VTABLE);
        typed_call!(
            super::FAMILY,
            0x00a8_ae50,
            nif_image_reader::construct(e, Ptr::new(block + READER_OFFSET))
        );
        block
    };
    assign_ref_counted(e, IMAGE_CONVERTER_SLOT, object);
}

// Typed from 00a76b30
pub fn shutdown_default(e: &mut Engine) {
    let converter = e.mem.u32(IMAGE_CONVERTER_SLOT);
    if converter == 0 {
        return;
    }
    release_ref(e, converter);
    e.mem.set_u32(IMAGE_CONVERTER_SLOT, 0);
}

// Typed from 00a76b60
pub fn set_image_converter(e: &mut Engine, converter: Ptr) {
    assign_ref_counted(e, IMAGE_CONVERTER_SLOT, converter.addr());
}

// Typed from 00a76bb0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_body(e, this.addr());
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), CONVERTER_SIZE);
    }
    this
}

// Typed from 00a76c10
pub fn convert_pixel_data(
    e: &mut Engine,
    _this: Ptr,
    source: Ptr,
    format: Ptr,
    destination: Ptr,
    _mipmap: u32,
) -> Ptr {
    let src = source.addr();
    let dst = destination.addr();
    if typed_call!(
        crate::shader::FAMILY,
        0x00a7_65c0,
        crate::shader::dx9_renderer::pixel_format_not_equal(
            e,
            Ptr::new(src + PIXEL_DATA_FORMAT),
            format
        )
    ) {
        return Ptr::NULL;
    }
    let reuse = dst != 0
        && (dst == src
            || (typed_call!(
                crate::shader::FAMILY,
                0x00a7_6540,
                crate::shader::d3d_renderer_misc::pixel_format_eq(
                    e,
                    Ptr::new(dst + PIXEL_DATA_FORMAT),
                    Ptr::new(format)
                )
            ) && e.mem.u32(e.mem.u32(dst + PIXEL_DATA_WIDTHS))
                == e.mem.u32(e.mem.u32(src + PIXEL_DATA_WIDTHS))
                && e.mem.u32(e.mem.u32(dst + PIXEL_DATA_HEIGHTS))
                    == e.mem.u32(e.mem.u32(src + PIXEL_DATA_HEIGHTS))
                && e.mem.u32(dst + PIXEL_DATA_LEVELS) <= e.mem.u32(src + PIXEL_DATA_LEVELS)));
    if !reuse {
        let memory = ni_new(e, PIXEL_DATA_SIZE);
        if memory == 0 {
            return Ptr::NULL;
        }
        return typed_call!(
            super::FAMILY,
            0x00a7_c030,
            pixel_data::copy_constructor(e, Ptr::new(memory), source.cast())
        )
        .cast();
    }
    if dst == src {
        return Ptr::new(dst);
    }
    let levels = e.mem.u32(dst + PIXEL_DATA_LEVELS);
    for level in 0..levels {
        let src_offsets = e.mem.u32(src + PIXEL_DATA_OFFSETS);
        let bytes = e
            .mem
            .u32(src_offsets + 4 * level + 4)
            .wrapping_sub(e.mem.u32(src_offsets + 4 * level));
        let from = e
            .mem
            .u32(src + PIXEL_DATA_PIXELS)
            .wrapping_add(e.mem.u32(src_offsets + 4 * level));
        let dst_offsets = e.mem.u32(dst + PIXEL_DATA_OFFSETS);
        let to = e
            .mem
            .u32(dst_offsets + 4 * level)
            .wrapping_add(e.mem.u32(dst + PIXEL_DATA_PIXELS));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, to, from, bytes)
        );
    }
    let pal = e.mem.u32(src + PIXEL_DATA_PALETTE);
    if pal == 0 {
        return Ptr::new(dst);
    }
    let own = e.mem.u32(dst + PIXEL_DATA_PALETTE);
    if own != 0 {
        typed_call!(
            super::FAMILY,
            0x00a8_b190,
            palette::operator_assign(e, Ptr::new(own), Ptr::new(pal))
        );
        return Ptr::new(dst);
    }
    let memory = ni_new(e, PALETTE_SIZE);
    let copy = if memory != 0 {
        let pal = e.mem.u32(src + PIXEL_DATA_PALETTE);
        typed_call!(
            super::FAMILY,
            0x00a8_b080,
            palette::copy_constructor(e, Ptr::new(memory), Ptr::new(pal))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        super::FAMILY,
        0x00a7_6a60,
        set_pixel_data_palette(e, Ptr::new(dst), Ptr::new(copy))
    );
    Ptr::new(dst)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_6640, get_image_converter() -> Ptr),
        entry!(0x00a7_6650, construct(Ptr) -> Ptr),
        entry!(0x00a7_6680, destruct(Ptr)),
        entry!(
            0x00a7_66d0,
            read_image_file_info(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00a7_67c0, read_image_file(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a7_6890, can_convert_pixel_data(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x00a7_68b0,
            convert_filename_to_platform_specific(Ptr) -> Ptr
        ),
        entry!(
            0x00a7_6960,
            convert_filename_to_platform_specific_fixed(Ptr, Ptr)
        ),
        entry!(0x00a7_6a60, set_pixel_data_palette(Ptr, Ptr)),
        entry!(0x00a7_6ab0, init_default()),
        entry!(0x00a7_6b30, shutdown_default()),
        entry!(0x00a7_6b60, set_image_converter(Ptr)),
        entry!(0x00a7_6bb0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00a7_6c10,
            convert_pixel_data(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr
        ),
    ]
}
