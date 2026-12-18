//! `NiDDSReader` (`gamebryo-024`, 9 functions):
//! construction, extension matching, DDS header parsing, pixel format selection, and
//! 16/24/32-bit surface level reading.

use super::helpers::{
    copy_words, low_u8, ni_new, ENTER_CRITICAL_SECTION, INITIALIZE_CRITICAL_SECTION,
    LEAVE_CRITICAL_SECTION,
};
use super::{dev_image_converter, pixel_data, pixel_format};
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

const NI_IMAGE_READER_VTABLE: u32 = 0x0109_f3d0;
const NI_DDS_READER_VTABLE: u32 = 0x0109_f48c;
const PIXEL_FORMAT_DEFAULT_SRC: u32 = 0x011a_a498;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const PIXEL_FORMAT_BYTES: u32 = PIXEL_FORMAT_WORDS * 4;
const PIXEL_DATA_SIZE: u32 = 0x74;

const FIELD_CRIT_SECTION: u32 = 0x80;
const FIELD_HEIGHT: u32 = 0x100;
const FIELD_WIDTH: u32 = 0x104;
const FIELD_LEVELS: u32 = 0x108;
const FIELD_FLAG: u32 = 0x10c;
const FIELD_FORMAT: u32 = 0x110;
const FIELD_FORMAT_BPP: u32 = 0x111;

const DDS_EXTENSION: u32 = 0x0101_aa24;
const SEEK_ORIGIN: u32 = 0x010a_2484;
const DDS_MAGIC: u32 = 0x2053_4444;
const DDS_HEADER_SIZE: u32 = 0x7c;
const DDS_REQUIRED_FLAGS: u32 = 0x1007;
const DDS_DEPTH_FLAG: u32 = 0x0080_0000;

const FORMAT_RGBA32: u32 = 0x011a_a2a0;
const FORMAT_RGB24: u32 = 0x011a_a2e8;

const SLOT_READ_HEADER: u32 = 0x0c;
const STREAM_SLOT_SET_ENDIAN: u32 = 0x10;
const STREAM_SLOT_SEEK: u32 = 0x14;
const READ16_CHUNK_MAX: u32 = 0x200;

struct LevelWords<'a> {
    stream: u32,
    data: u32,
    formats: &'a [u32],
    level: u32,
    face: u32,
}

fn level_words(words: &[u32]) -> LevelWords<'_> {
    let format_pair_words = 2 * usize::try_from(PIXEL_FORMAT_WORDS).unwrap_or(0);
    LevelWords {
        stream: words[0],
        data: words[1],
        formats: &words[2..2 + format_pair_words],
        level: words[2 + format_pair_words],
        face: words[3 + format_pair_words],
    }
}

fn read_binary_stream(
    e: &mut Engine,
    stream: u32,
    dst: u32,
    size: u32,
    count_word: u32,
    elem: u32,
) {
    let read = e.mem.u32(stream + 8);
    e.mem.set_u32(count_word, elem);
    let done = e
        .call(read, &args![stream, dst, size, count_word, 1u32])
        .u32();
    let total = e.mem.u32(stream + 4).wrapping_add(done);
    e.mem.set_u32(stream + 4, total);
}

fn face_of(counter: u32) -> u32 {
    match counter {
        0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        _ => 0,
    }
}

fn face_level_start(e: &Engine, data: u32, level: u32, face: u32) -> u32 {
    let offsets = e.mem.u32(data + 0x5c);
    let levels = e.mem.u32(data + 0x60);
    e.mem
        .u32(offsets + 4 * levels)
        .wrapping_mul(face)
        .wrapping_add(e.mem.u32(data + 0x50))
        .wrapping_add(e.mem.u32(offsets + 4 * level))
}

fn with_level_frame<R>(
    e: &mut Engine,
    formats: &[u32],
    body: impl FnOnce(&mut Engine, u32, u32, u32, u32) -> R,
) -> R {
    e.with_stack(0xa4, |e, frame| {
        let base = frame.addr();
        for (index, &word) in formats.iter().enumerate() {
            let offset = u32::try_from(index).unwrap_or(0).wrapping_mul(4);
            e.mem.set_u32(base.wrapping_add(offset), word);
        }
        body(e, base, base + PIXEL_FORMAT_BYTES, base + 0x88, base + 0xa0)
    })
}

fn component_value(e: &Engine, bits: u32, index: u32, pixel: u32) -> u32 {
    (pixel & e.mem.u32(bits + 4 * index)).wrapping_shr(u32::from(e.mem.u8(bits + 0x10 + index)))
}

pub(super) fn component_right(e: &Engine, bits: u32, index: u32) -> u8 {
    e.mem.u8(bits + 0x14 + index)
}

pub(super) fn shl8(value: u8, count: u8) -> u8 {
    low_u8(u32::from(value) << (count & 0x1f))
}

fn replicate_bits(value: u32, right: u8) -> u8 {
    let bits = 8u8.wrapping_sub(right);
    let mut acc = 0u32;
    let mut remainder = right;
    if bits <= remainder {
        loop {
            acc = (acc | value).wrapping_shl(u32::from(bits));
            remainder = remainder.wrapping_sub(bits);
            if remainder < bits {
                break;
            }
        }
    }
    let low_shift = 8u32
        .wrapping_sub(u32::from(right))
        .wrapping_sub(u32::from(remainder));
    let low = low_u8(value.wrapping_shr(low_shift));
    low | low_u8(acc.wrapping_shr(u32::from(bits))) | shl8(low_u8(value), right)
}

fn select_static_format(e: &mut Engine, format: u32) -> u32 {
    match e.mem.u8(format + 1) {
        0x10 => {
            if engine_core::typed_call!(crate::animation::FAMILY, 0x00a6_2190, crate::animation::pixel_format::get_mask(e, crate::word_as(format), crate::word_as(3u32)); registers format, 3u32).u32() != 0 {
                FORMAT_RGBA32
            } else {
                FORMAT_RGB24
            }
        }
        0x18 => FORMAT_RGB24,
        0x20 => FORMAT_RGBA32,
        _ => format,
    }
}

// Typed from 00a8c0e0
pub fn can_read_file(e: &mut Engine, _this: Ptr, extension: u32) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1360,
        crate::crt::ni_system::ni_stricmp(e, extension, DDS_EXTENSION)
    ) == 0
}

// Typed from 00a8c100
pub fn masks_supported(
    _e: &mut Engine,
    _this: Ptr,
    _red: u32,
    _green: u32,
    _blue: u32,
    _alpha: u32,
    bits: u32,
) -> bool {
    bits == 0x10 || bits == 0x18 || bits == 0x20
}

pub fn choose_format(e: &mut Engine, words: &[u32]) -> u32 {
    let result = words[1];
    let format_len = usize::try_from(PIXEL_FORMAT_WORDS).unwrap_or(0);
    e.with_stack(PIXEL_FORMAT_BYTES, |e, format| {
        for (index, &word) in words[2..2 + format_len].iter().enumerate() {
            let offset = u32::try_from(index).unwrap_or(0).wrapping_mul(4);
            e.mem.set_u32(format.addr().wrapping_add(offset), word);
        }
        let source = select_static_format(e, format.addr());
        copy_words(e, result, source, PIXEL_FORMAT_WORDS);
    });
    result
}

// Typed from 00a8c120
pub fn choose_format_entry(e: &mut Engine, words: &[u32]) -> Ret {
    choose_format(e, words).into_ret()
}

// Typed from 00a8c190
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_IMAGE_READER_VTABLE);
    e.call(
        INITIALIZE_CRITICAL_SECTION,
        &args![base.wrapping_add(FIELD_CRIT_SECTION)],
    );
    e.mem.set_u32(base, NI_DDS_READER_VTABLE);
    let format = base.wrapping_add(FIELD_FORMAT);
    typed_call!(
        super::FAMILY,
        0x00a7_cca0,
        pixel_format::default(e, Ptr::new(format))
    );
    e.mem.set_u32(base.wrapping_add(FIELD_HEIGHT), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_WIDTH), 0);
    copy_words(e, format, PIXEL_FORMAT_DEFAULT_SRC, PIXEL_FORMAT_WORDS);
    this
}

// Typed from 00a8c1e0
#[allow(clippy::too_many_arguments)]
pub fn read_header(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    width: u32,
    height: u32,
    format: u32,
    mipmapped: u32,
    faces: u32,
) -> bool {
    let base = this.addr();
    let section = base + FIELD_CRIT_SECTION;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let taken = e.with_stack(0x80, |e, frame| {
        let b = frame.addr();
        let count = b + 0x1c;
        read_binary_stream(e, stream, b + 0x0c, 4, count, 4);
        let magic = e.mem.u32(b + 0x0c);
        if magic != DDS_MAGIC {
            e.mem.set_u32(b, magic.swap_bytes());
            if e.mem.u32(b) != DDS_MAGIC {
                return false;
            }
            e.vcall(stream, STREAM_SLOT_SET_ENDIAN, &args![1u32]);
        }
        read_binary_stream(e, stream, b + 0x24, 4, count, 4);
        if e.mem.u32(b + 0x24) != DDS_HEADER_SIZE {
            return false;
        }
        read_binary_stream(e, stream, b + 0x10, 4, count, 4);
        if e.mem.u32(b + 0x10) & DDS_REQUIRED_FLAGS != DDS_REQUIRED_FLAGS {
            return false;
        }
        read_binary_stream(e, stream, base + FIELD_HEIGHT, 4, count, 4);
        read_binary_stream(e, stream, base + FIELD_WIDTH, 4, count, 4);
        read_binary_stream(e, stream, b + 8, 4, count, 4);
        read_binary_stream(e, stream, b + 8, 4, count, 4);
        if e.mem.u32(b + 0x10) & DDS_DEPTH_FLAG != 0 && e.mem.u32(b + 8) != 0 {
            return false;
        }
        read_binary_stream(e, stream, b + 0x38, 4, count, 4);
        let origin = e.global::<u32>(SEEK_ORIGIN);
        e.vcall(stream, STREAM_SLOT_SEEK, &args![0x2cu32, origin]);
        read_binary_stream(e, stream, b + 8, 4, count, 4);
        read_binary_stream(e, stream, b + 0x14, 4, count, 4);
        read_binary_stream(e, stream, b + 0x28, 4, count, 4);
        let pixel_flags = e.mem.u8(b + 0x14);
        e.mem.set_u8(base + FIELD_FLAG, 0);
        if pixel_flags & 4 != 0 {
            let chosen = match e.mem.u32(b + 0x28) {
                0x3154_5844 => 0x011a_a498,
                0x3354_5844 => 0x011a_a4e0,
                0x3554_5844 => 0x011a_a528,
                0x6f => 0x011a_a6d8,
                0x70 => 0x011a_a648,
                0x71 => 0x011a_a5b8,
                0x72 => 0x011a_a600,
                0x73 => 0x011a_a690,
                0x74 => 0x011a_a570,
                _ => return false,
            };
            copy_words(e, base + FIELD_FORMAT, chosen, PIXEL_FORMAT_WORDS);
            copy_words(e, format, base + FIELD_FORMAT, PIXEL_FORMAT_WORDS);
            let origin = e.global::<u32>(SEEK_ORIGIN);
            e.vcall(stream, STREAM_SLOT_SEEK, &args![0x14u32, origin]);
        } else if pixel_flags & 0x40 != 0 {
            for at in [0x2cu32, 0x1c, 0x18, 0x30, 0] {
                engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_75b0, crate::animation::text_key::stream_read_word(e, crate::word_as(stream), crate::word_as(b + at)));
            }
            let alpha = if e.mem.u8(b + 0x14) & 1 == 0 {
                e.mem.set_u32(b, 0);
                0
            } else {
                e.mem.u32(b)
            };
            let bits = e.mem.u32(b + 0x2c);
            let blue = e.mem.u32(b + 0x30);
            let green = e.mem.u32(b + 0x18);
            let red = e.mem.u32(b + 0x1c);
            if !typed_call!(
                super::FAMILY,
                0x00a8_c100,
                masks_supported(e, this, red, green, blue, alpha, bits)
            ) {
                return false;
            }
            let made = typed_call!(
                super::FAMILY,
                0x00a7_cd20,
                pixel_format::create_from_rgba_masks(e, Ptr::new(b + 0x3c), crate::word_as(bits), red, green, blue, alpha);
                words b + 0x3c, bits, red, green, blue, alpha
            )
            .addr();
            copy_words(e, format, made, PIXEL_FORMAT_WORDS);
            copy_words(e, base + FIELD_FORMAT, made, PIXEL_FORMAT_WORDS);
            let mut words = vec![base, b + 0x3c];
            for word in 0..PIXEL_FORMAT_WORDS {
                words.push(e.mem.u32(format + 4 * word));
            }
            let chosen = e.call(0x00a8_c120, &words).u32();
            copy_words(e, format, chosen, PIXEL_FORMAT_WORDS);
        } else {
            return false;
        }
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_75b0, crate::animation::text_key::stream_read_word(e, crate::word_as(stream), crate::word_as(b + 0x20)));
        let caps = e.mem.u32(b + 0x20);
        if caps & 8 == 0 && caps & 0x0040_1000 == 0 {
            return false;
        }
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_75b0, crate::animation::text_key::stream_read_word(e, crate::word_as(stream), crate::word_as(b + 0x34)));
        let caps_2 = e.mem.u32(b + 0x34);
        if caps_2 & 0x0020_0000 != 0 {
            return false;
        }
        let cube = caps_2 & 0x200;
        if cube != 0 {
            for face in [0x400u32, 0x800, 0x1000, 0x2000, 0x4000, 0x8000] {
                if caps_2 & face == 0 {
                    return false;
                }
            }
        }
        e.mem.set_u32(faces, if cube != 0 { 6 } else { 1 });
        let origin = e.global::<u32>(SEEK_ORIGIN);
        e.vcall(stream, STREAM_SLOT_SEEK, &args![0x0cu32, origin]);
        let w = e.mem.u32(base + FIELD_WIDTH);
        e.mem.set_u32(width, w);
        let h = e.mem.u32(base + FIELD_HEIGHT);
        e.mem.set_u32(height, h);
        let caps = e.mem.u32(b + 0x20);
        let mipmaps = e.mem.u32(b + 0x38);
        if caps & 8 != 0 && caps & 0x0040_0000 != 0 && mipmaps != 1 {
            e.mem.set_u8(mipmapped, 1);
            e.mem.set_u32(base + FIELD_LEVELS, mipmaps);
        } else {
            e.mem.set_u8(mipmapped, 0);
            e.mem.set_u32(base + FIELD_LEVELS, 1);
        }
        true
    });
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    taken
}

pub fn read_24_bit(e: &mut Engine, words: &[u32]) {
    let w = level_words(words);
    let start = face_level_start(e, w.data, w.level, w.face);
    let offsets = e.mem.u32(w.data + 0x5c);
    let size = e
        .mem
        .u32(offsets + 4 * w.level + 4)
        .wrapping_sub(e.mem.u32(offsets + 4 * w.level));
    with_level_frame(e, w.formats, |e, file, wanted, bits, count| {
        read_binary_stream(e, w.stream, start, size, count, 1);
        typed_call!(
            super::FAMILY,
            0x00a7_79b0,
            dev_image_converter::pixel_bits_construct(e, Ptr::new(bits), Ptr::new(file))
        );
        let width = e.mem.u32(e.mem.u32(w.data + 0x54) + 4 * w.level);
        let height = e.mem.u32(e.mem.u32(w.data + 0x58) + 4 * w.level);
        if !engine_core::typed_call!(crate::shader::FAMILY, 0x00a7_65c0, crate::shader::dx9_renderer::pixel_format_not_equal(e, crate::word_as(file), crate::word_as(wanted)); registers file, wanted).bool() {
            return;
        }
        if e.mem.u32(bits) != 0x00ff_0000 {
            return;
        }
        let mut at = start;
        for _ in 0..height {
            for _ in 0..width {
                let third = e.mem.u8(at + 2);
                let second = e.mem.u8(at + 1);
                let first = e.mem.u8(at);
                e.mem.set_u8(at, third);
                e.mem.set_u8(at + 1, second);
                e.mem.set_u8(at + 2, first);
                at = at.wrapping_add(3);
            }
        }
    });
}

// Typed from 00a8c6e0
pub fn read_24_bit_entry(e: &mut Engine, words: &[u32]) -> Ret {
    read_24_bit(e, words);
    Ret::default()
}

pub fn read_32_bit(e: &mut Engine, words: &[u32]) {
    let w = level_words(words);
    let start = face_level_start(e, w.data, w.level, w.face);
    let offsets = e.mem.u32(w.data + 0x5c);
    let size = e
        .mem
        .u32(offsets + 4 * w.level + 4)
        .wrapping_sub(e.mem.u32(offsets + 4 * w.level));
    with_level_frame(e, w.formats, |e, file, wanted, bits, count| {
        read_binary_stream(e, w.stream, start, size, count, 1);
        typed_call!(
            super::FAMILY,
            0x00a7_79b0,
            dev_image_converter::pixel_bits_construct(e, Ptr::new(bits), Ptr::new(file))
        );
        let width = e.mem.u32(e.mem.u32(w.data + 0x54) + 4 * w.level);
        let height = e.mem.u32(e.mem.u32(w.data + 0x58) + 4 * w.level);
        if !engine_core::typed_call!(crate::shader::FAMILY, 0x00a7_65c0, crate::shader::dx9_renderer::pixel_format_not_equal(e, crate::word_as(file), crate::word_as(wanted)); registers file, wanted).bool() {
            return;
        }
        let mut with_alpha = false;
        for index in 0..4 {
            if e.mem.u32(file + 0x14 + 0x0c * index) == 3 {
                with_alpha = e.mem.u8(file + 0x1c + 0x0c * index) != 0;
                break;
            }
        }
        let mut at = start;
        for _ in 0..height {
            for _ in 0..width {
                let pixel = e.mem.u32(at);
                let channels = if with_alpha { 4 } else { 3 };
                for index in 0..channels {
                    let value = component_value(e, bits, index, pixel);
                    let byte = replicate_bits(value, component_right(e, bits, index));
                    e.mem.set_u8(at + index, byte);
                }
                if !with_alpha {
                    e.mem.set_u8(at + 3, 0xff);
                }
                at = at.wrapping_add(4);
            }
        }
    });
}

// Typed from 00a8c7a0
pub fn read_32_bit_entry(e: &mut Engine, words: &[u32]) -> Ret {
    read_32_bit(e, words);
    Ret::default()
}

pub fn read_16_bit(e: &mut Engine, words: &[u32]) {
    let w = level_words(words);
    let mut to = face_level_start(e, w.data, w.level, w.face);
    let height = e.mem.u32(e.mem.u32(w.data + 0x58) + 4 * w.level);
    let width = e.mem.u32(e.mem.u32(w.data + 0x54) + 4 * w.level);
    let total = height.wrapping_mul(width).wrapping_mul(2);
    with_level_frame(e, w.formats, |e, file, wanted, bits, count| {
        typed_call!(
            super::FAMILY,
            0x00a7_79b0,
            dev_image_converter::pixel_bits_construct(e, Ptr::new(bits), Ptr::new(file))
        );
        if total == 0 {
            return;
        }
        e.with_stack(READ16_CHUNK_MAX, |e, buffer| {
            let mut done = 0u32;
            loop {
                let remaining = total.wrapping_sub(done);
                let chunk = remaining.min(READ16_CHUNK_MAX);
                read_binary_stream(e, w.stream, buffer.addr(), chunk, count, 1);
                let components = if typed_call!(
                    crate::shader::FAMILY,
                    0x00a7_6540,
                    crate::shader::d3d_renderer_misc::pixel_format_eq(
                        e,
                        Ptr::new(wanted),
                        Ptr::new(FORMAT_RGBA32)
                    )
                ) {
                    4
                } else if typed_call!(
                    crate::shader::FAMILY,
                    0x00a7_6540,
                    crate::shader::d3d_renderer_misc::pixel_format_eq(
                        e,
                        Ptr::new(wanted),
                        Ptr::new(FORMAT_RGB24)
                    )
                ) {
                    3
                } else {
                    return;
                };
                let mut from = buffer.addr();
                for _ in 0..chunk >> 1 {
                    let pixel = u32::from(e.mem.u16(from));
                    for index in 0..components {
                        let value = component_value(e, bits, index, pixel);
                        let byte = replicate_bits(value, component_right(e, bits, index));
                        e.mem.set_u8(to, byte);
                        to = to.wrapping_add(1);
                    }
                    from += 2;
                }
                done = done.wrapping_add(chunk);
                if done >= total {
                    break;
                }
            }
        });
    });
}

// Typed from 00a8cc40
pub fn read_16_bit_entry(e: &mut Engine, words: &[u32]) -> Ret {
    read_16_bit(e, words);
    Ret::default()
}

// Typed from 00a8d0d0
pub fn read_file(e: &mut Engine, this: Ptr, stream: u32, given: u32) -> u32 {
    let base = this.addr();
    e.with_stack(0x70, |e, frame| {
        let b = frame.addr();
        let format = b + 0x20;
        typed_call!(
            super::FAMILY,
            0x00a7_cca0,
            pixel_format::default(e, Ptr::new(format))
        );
        let section = base + FIELD_CRIT_SECTION;
        e.call(ENTER_CRITICAL_SECTION, &args![section]);
        if !e
            .vcall(
                base,
                SLOT_READ_HEADER,
                &args![stream, b + 0x1c, b + 0x18, format, b + 3, b + 8],
            )
            .bool()
        {
            e.call(LEAVE_CRITICAL_SECTION, &args![section]);
            return 0;
        }
        let faces = e.mem.u32(b + 8);
        let reuse = given != 0
            && e.mem.u32(e.mem.u32(given + 0x54)) == e.mem.u32(base + FIELD_WIDTH)
            && e.mem.u32(e.mem.u32(given + 0x58)) == e.mem.u32(base + FIELD_HEIGHT)
            && typed_call!(
                crate::shader::FAMILY,
                0x00a7_6540,
                crate::shader::d3d_renderer_misc::pixel_format_eq(
                    e,
                    Ptr::new(given + 8),
                    Ptr::new(format)
                )
            )
            && e.mem.u32(given + 0x60) == e.mem.u32(base + FIELD_LEVELS)
            && e.mem.u32(given + 0x6c) == faces;
        let data = if reuse {
            given
        } else {
            let block = ni_new(e, PIXEL_DATA_SIZE);
            if block != 0 {
                let levels = e.mem.u32(base + FIELD_LEVELS);
                let h = e.mem.u32(base + FIELD_HEIGHT);
                let w = e.mem.u32(base + FIELD_WIDTH);
                typed_call!(
                    super::FAMILY,
                    0x00a7_c190,
                    pixel_data::sized_constructor(
                        e,
                        Ptr::new(block),
                        w,
                        h,
                        Ptr::new(format),
                        levels,
                        faces
                    )
                )
                .addr()
            } else {
                0
            }
        };
        let levels = e.mem.u32(data + 0x60);
        e.mem.set_u32(b + 0x0c, levels);
        let count_word = b + 0x6c;
        if typed_call!(
            crate::shader::FAMILY,
            0x00a7_6540,
            crate::shader::d3d_renderer_misc::pixel_format_eq(
                e,
                Ptr::new(format),
                Ptr::new(base + FIELD_FORMAT)
            )
        ) {
            let mut counter = u32::MAX;
            if e.mem.u32(b + 8) != 0 {
                loop {
                    let face = face_of(counter);
                    let mut level = 0u32;
                    while level < e.mem.u32(b + 0x0c) {
                        let offsets = e.mem.u32(data + 0x5c);
                        let all = e.mem.u32(data + 0x60);
                        let face_offset = e.mem.u32(offsets + 4 * all).wrapping_mul(face);
                        let start = e.mem.u32(offsets + 4 * level);
                        let size = e.mem.u32(offsets + 4 * (level + 1)).wrapping_sub(start);
                        let at = face_offset
                            .wrapping_add(start)
                            .wrapping_add(e.mem.u32(data + 0x50));
                        read_binary_stream(e, stream, at, size, count_word, 1);
                        level += 1;
                    }
                    counter = counter.wrapping_add(1);
                    if counter.wrapping_add(1) >= e.mem.u32(b + 8) {
                        break;
                    }
                }
            }
        } else if e.mem.u32(b + 8) != 0 {
            let mut counter = u32::MAX;
            loop {
                let face = face_of(counter);
                let mut level = 0u32;
                if levels != 0 {
                    while level < e.mem.u32(b + 0x0c) {
                        let converter = match e.mem.u8(base + FIELD_FORMAT_BPP) {
                            0x10 => Some(0x00a8_cc40u32),
                            0x18 => Some(0x00a8_c6e0u32),
                            0x20 => Some(0x00a8_c7a0u32),
                            _ => None,
                        };
                        if let Some(converter) = converter {
                            let mut words = vec![stream, data];
                            for word in 0..PIXEL_FORMAT_WORDS {
                                words.push(e.mem.u32(base + FIELD_FORMAT + 4 * word));
                            }
                            for word in 0..PIXEL_FORMAT_WORDS {
                                words.push(e.mem.u32(format + 4 * word));
                            }
                            let flag = u32::from(e.mem.u8(base + FIELD_FLAG));
                            words.extend([level, face, flag]);
                            e.call(converter, &words);
                        }
                        level += 1;
                    }
                }
                counter = counter.wrapping_add(1);
                if counter.wrapping_add(1) >= e.mem.u32(b + 8) {
                    break;
                }
            }
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        data
    })
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_c0e0, can_read_file(Ptr, u32) -> bool),
        entry!(0x00a8_c100, masks_supported(Ptr, u32, u32, u32, u32, u32) -> bool),
        (0x00a8_c120, choose_format_entry as AbiFn),
        entry!(0x00a8_c190, construct(Ptr) -> Ptr),
        entry!(0x00a8_c1e0, read_header(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        (0x00a8_c6e0, read_24_bit_entry as AbiFn),
        (0x00a8_c7a0, read_32_bit_entry as AbiFn),
        (0x00a8_cc40, read_16_bit_entry as AbiFn),
        entry!(0x00a8_d0d0, read_file(Ptr, u32, u32) -> u32),
    ]
}
