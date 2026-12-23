//! `NiDevImageConverter` (`gamebryo-023`, 55 functions):
//! lifecycle, image reader list, file probing/loading, format selection across DX9/Xenon/PS3,
//! mipmap & bump-map generation, and pixel row converters.

use super::dds_reader::{component_right as bits_right, shl8};
use super::helpers::{
    copy_words, enter_spin_lock, low_u16, low_u8, ni_alloc, ni_free, ni_new, ni_sized_delete,
    release_ref,
};
use super::layout::{NiTListItem, NiTPointerList};
use super::palette::memory_allocate;
use super::{dds_reader, image_converter, palette, pixel_data, pixel_format, texture_codec};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_DEV_IMAGE_CONVERTER_VTABLE: u32 = 0x0109_d9c4;
const NI_DEV_IMAGE_CONVERTER_SIZE: u32 = 0xa00;
const MEMBER_CODEC: u32 = 0x780;
const FIELD_READERS: u32 = 0x990;
const READER_SIZE: u32 = 0x180;
const PIXEL_DATA_SIZE: u32 = 0x74;
const PALETTE_SIZE: u32 = 0x24;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const PIXEL_BITS_SIZE: u32 = 0x18;

const PIXEL_FORMAT_COMPONENTS: u32 = 0x14;
const PIXEL_FORMAT_COMPONENT_SIZE: u32 = 0x0c;
const PIXEL_FORMAT_COMPONENT_BITS: u32 = 0x08;

const DATA_PALETTE: u32 = 0x4c;
const DATA_PIXELS: u32 = 0x50;
const DATA_WIDTHS: u32 = 0x54;
const DATA_HEIGHTS: u32 = 0x58;
const DATA_OFFSETS: u32 = 0x5c;
const DATA_LEVELS: u32 = 0x60;
const DATA_FACES: u32 = 0x6c;
const PALETTE_ENTRIES: u32 = 0x14;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;
const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const NODE_POOL_FREE: u32 = 0x011c_5f58;

const FORMAT_COMPONENT_MASK: u32 = 0x00a6_2190;

const FORMAT_PAL4: u32 = 0x011a_a180;
const FORMAT_PALA4: u32 = 0x011a_a1c8;
const FORMAT_PAL8: u32 = 0x011a_a210;
const FORMAT_PALA8: u32 = 0x011a_a258;
const FORMAT_RGBA32: u32 = 0x011a_a2a0;
const FORMAT_RGB24: u32 = 0x011a_a2e8;
const FORMAT_RGBA16: u32 = 0x011a_a330;
const FORMAT_BGRA16: u32 = 0x011a_a3c0;
const FORMAT_BUMP16: u32 = 0x011a_a408;
const FORMAT_BUMPLUMA32: u32 = 0x011a_a450;
const FORMAT_DXT1: u32 = 0x011a_a498;
const FORMAT_DXT3: u32 = 0x011a_a4e0;
const FORMAT_DXT5: u32 = 0x011a_a528;
const FORMAT_RGBA128F: u32 = 0x011a_a570;
const FORMAT_RGBA64F: u32 = 0x011a_a5b8;
const FORMAT_R32F: u32 = 0x011a_a600;
const FORMAT_RG32F: u32 = 0x011a_a648;
const FORMAT_R16F: u32 = 0x011a_a690;
const FORMAT_L8: u32 = 0x011a_a6d8;
const FORMAT_A8: u32 = 0x011a_a768;
const FORMAT_RGB565: u32 = 0x011a_a8d0;
const FORMAT_ARGB1555: u32 = 0x011a_a960;
const FORMAT_ARGB4444: u32 = 0x011a_a9f0;
const FORMAT_XRGB8888: u32 = 0x011a_aac8;
const FORMAT_PS3_DEFAULT: u32 = 0x011a_ab10;
const FORMAT_BGRX8888: u32 = 0x011a_ab58;
const FORMAT_I8: u32 = 0x011a_ad98;

fn signed_i32(word: u32) -> i32 {
    i32::from_ne_bytes(word.to_ne_bytes())
}

fn component_bits(e: &Engine, format: u32, component: u32) -> u8 {
    for index in 0..4u32 {
        let entry = format
            .wrapping_add(PIXEL_FORMAT_COMPONENTS)
            .wrapping_add(index * PIXEL_FORMAT_COMPONENT_SIZE);
        if e.mem.u32(entry) == component {
            return e.mem.u8(entry.wrapping_add(PIXEL_FORMAT_COMPONENT_BITS));
        }
    }
    0
}

fn format_is(e: &mut Engine, format: u32, other: u32) -> bool {
    typed_call!(
        crate::shader::FAMILY,
        0x00a7_6540,
        crate::shader::d3d_renderer_misc::pixel_format_eq(e, Ptr::new(format), Ptr::new(other))
    )
}

fn bits_mask(e: &Engine, bits: u32, index: u32) -> u32 {
    e.mem.u32(bits + 4 * index)
}

fn bits_shift(e: &Engine, bits: u32, index: u32) -> u8 {
    e.mem.u8(bits + 0x10 + index)
}

fn channel(e: &Engine, bits: u32, index: u32, value: u32) -> u32 {
    let right = u32::from(bits_right(e, bits, index));
    let left = u32::from(bits_shift(e, bits, index));
    value.wrapping_shr(right).wrapping_shl(left) & bits_mask(e, bits, index)
}

fn shr8(value: u8, count: u8) -> u8 {
    low_u8(u32::from(value) >> (count & 0x1f))
}

fn shl16(value: u16, count: u8) -> u16 {
    low_u16(u32::from(value) << (count & 0x1f))
}

fn expand(e: &Engine, bits: u32, index: u32, pixel: u32) -> u8 {
    let low =
        (pixel & bits_mask(e, bits, index)).wrapping_shr(u32::from(bits_shift(e, bits, index)));
    shl8(low_u8(low), bits_right(e, bits, index))
}

fn place16(e: &Engine, bits: u32, index: u32, value: u8) -> u16 {
    let narrowed = shr8(value, bits_right(e, bits, index));
    shl16(u16::from(narrowed), bits_shift(e, bits, index)) & low_u16(bits_mask(e, bits, index))
}

fn add_reader_head(e: &mut Engine, list: Ptr<NiTPointerList>, reader: u32) {
    let count_word = list.addr().wrapping_add(8);
    let item: Ptr<NiTListItem> = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(count_word))
    )
    .cast();
    e.set(item, NiTListItem::m_element, reader);
    e.set(item, NiTListItem::m_pkPrev, 0);
    let head = e.get(list, NiTPointerList::m_pkHead);
    e.set(item, NiTListItem::m_pkNext, head);
    let head = e.get(list, NiTPointerList::m_pkHead);
    if head != 0 {
        e.set(
            Ptr::<NiTListItem>::new(head),
            NiTListItem::m_pkPrev,
            item.addr(),
        );
    } else {
        e.set(list, NiTPointerList::m_pkTail, item.addr());
    }
    let count = e.get(list, NiTPointerList::m_uiCount).wrapping_add(1);
    e.set(list, NiTPointerList::m_uiCount, count);
    e.set(list, NiTPointerList::m_pkHead, item.addr());
}

fn new_pixel_data(
    e: &mut Engine,
    width: u32,
    height: u32,
    format: u32,
    levels: u32,
    faces: u32,
) -> u32 {
    let block = ni_new(e, PIXEL_DATA_SIZE);
    if block == 0 {
        return 0;
    }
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
            faces
        )
    )
    .addr()
}

fn level_pixels(e: &Engine, data: u32, level: u32) -> u32 {
    let offset = e.mem.u32(
        e.mem
            .u32(data.wrapping_add(DATA_OFFSETS))
            .wrapping_add(4 * level),
    );
    offset.wrapping_add(e.mem.u32(data.wrapping_add(DATA_PIXELS)))
}

fn level_size(e: &Engine, data: u32, level: u32) -> (u32, u32) {
    let width = e
        .mem
        .u32(e.mem.u32(data + DATA_WIDTHS).wrapping_add(4 * level));
    let height = e
        .mem
        .u32(e.mem.u32(data + DATA_HEIGHTS).wrapping_add(4 * level));
    (width, height)
}

fn prepare_filename(e: &mut Engine, path: u32, filename: u32, name: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, Ptr::new(path), 0x104, Ptr::new(name))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_2a00,
        crate::crt::ni_path::standardize(e, Ptr::new(path))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_27d0,
        crate::crt::ni_path::filename_construct(e, Ptr::new(filename), Ptr::new(path))
    );
}

fn open_read_file(e: &mut Engine, path: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(e, path, 0, 0x8000)
    )
}

fn pointer_assign(e: &mut Engine, slot: u32, object: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_f860,
        crate::dispatch::methods::interlocked_decrement_initialize(
            e,
            Ptr::new(slot),
            Ptr::new(object)
        )
    );
}

fn copy_levels(e: &mut Engine, destination: u32, source: u32, faces: u32, first: u32, last: u32) {
    let mut face = 0;
    while face < faces {
        let mut level = first;
        while level <= last {
            let offsets = e.mem.u32(source + DATA_OFFSETS);
            let size = e
                .mem
                .u32(offsets + 4 * (level + 1))
                .wrapping_sub(e.mem.u32(offsets + 4 * level));
            let all = e.mem.u32(source + DATA_LEVELS);
            let from = e
                .mem
                .u32(offsets + 4 * all)
                .wrapping_mul(face)
                .wrapping_add(e.mem.u32(offsets + 4 * level))
                .wrapping_add(e.mem.u32(source + DATA_PIXELS));
            let offsets = e.mem.u32(destination + DATA_OFFSETS);
            let all = e.mem.u32(destination + DATA_LEVELS);
            let to = e
                .mem
                .u32(offsets + 4 * all)
                .wrapping_mul(face)
                .wrapping_add(e.mem.u32(offsets + 4 * level))
                .wrapping_add(e.mem.u32(destination + DATA_PIXELS));
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, to, from, size)
            );
            level += 1;
        }
        face += 1;
    }
}

fn copy_palette(e: &mut Engine, destination: u32, source_palette: u32) {
    let own = e.mem.u32(destination + DATA_PALETTE);
    if own != 0 {
        typed_call!(
            super::FAMILY,
            0x00a8_b190,
            palette::operator_assign(e, Ptr::new(own), Ptr::new(source_palette))
        );
        return;
    }
    let block = ni_new(e, PALETTE_SIZE);
    let pal = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a8_b080,
            palette::copy_constructor(e, Ptr::new(block), Ptr::new(source_palette))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        super::FAMILY,
        0x00a7_6a60,
        image_converter::set_pixel_data_palette(e, Ptr::new(destination), Ptr::new(pal))
    );
}

fn palette_from_entries(e: &mut Engine, destination: u32, source_palette: u32, count: u32) {
    let block = ni_new(e, PALETTE_SIZE);
    if block == 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_6a60,
            image_converter::set_pixel_data_palette(e, Ptr::new(destination), Ptr::NULL)
        );
        return;
    }
    let entries = e.mem.u32(source_palette + PALETTE_ENTRIES);
    let pal = typed_call!(
        super::FAMILY,
        0x00a8_b110,
        palette::from_entries(e, Ptr::new(block), 0, count, Ptr::new(entries))
    )
    .addr();
    typed_call!(
        super::FAMILY,
        0x00a7_6a60,
        image_converter::set_pixel_data_palette(e, Ptr::new(destination), Ptr::new(pal))
    );
}

fn copy_palette_opaque(e: &mut Engine, destination: u32, source: u32) -> bool {
    let source_palette = e.mem.u32(source + DATA_PALETTE);
    if source_palette == 0 {
        return false;
    }
    copy_palette(e, destination, source_palette);
    let pal = e.mem.u32(destination + DATA_PALETTE);
    if e.mem.u32(pal + 0x0c) != 0 {
        let entries = e.mem.u32(pal + PALETTE_ENTRIES);
        e.mem.set_u8(entries + 3, 0xff);
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn filter_level(
    e: &mut Engine,
    size: u32,
    mut from: u32,
    mut to: u32,
    width: u32,
    height: u32,
    above_width: u32,
    above_height: u32,
) {
    let row = above_width.wrapping_mul(size);
    let pair = |e: &mut Engine, from: u32, to: u32| {
        for byte in 0..size {
            let sum = u32::from(e.mem.u8(from + byte)) + u32::from(e.mem.u8(from + size + byte));
            e.mem.set_u8(to + byte, low_u8(sum >> 1));
        }
    };
    if above_width == 1 {
        for _ in 0..height {
            pair(e, from, to);
            to = to.wrapping_add(size);
            from = from.wrapping_add(2 * size);
        }
        return;
    }
    if above_height == 1 {
        for _ in 0..width {
            pair(e, from, to);
            to = to.wrapping_add(size);
            from = from.wrapping_add(2 * size);
        }
        return;
    }
    for _ in 0..height {
        if width != 0 {
            let mut next = from.wrapping_add(row);
            for _ in 0..width {
                for byte in 0..size {
                    let sum = u32::from(e.mem.u8(from + byte))
                        + u32::from(e.mem.u8(from + size + byte))
                        + u32::from(e.mem.u8(next + byte))
                        + u32::from(e.mem.u8(next + size + byte));
                    e.mem.set_u8(to + byte, low_u8(sum >> 2));
                }
                to = to.wrapping_add(size);
                from = from.wrapping_add(2 * size);
                next = next.wrapping_add(2 * size);
            }
        }
        from = from.wrapping_add(row);
    }
}

#[allow(clippy::too_many_arguments)]
fn copy_bytes(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    source: u32,
    stride: u32,
    reversed: bool,
    fill: Option<u8>,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let order = if reversed { [2, 1, 0] } else { [0, 1, 2] };
            for (index, byte) in (0u32..).zip(order) {
                let value = e.mem.u8(from.wrapping_add(byte));
                e.mem.set_u8(to.wrapping_add(index), value);
            }
            to = to.wrapping_add(3);
            if let Some(value) = fill {
                e.mem.set_u8(to, value);
                to = to.wrapping_add(1);
            }
            from = from.wrapping_add(stride);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn expand_pixels(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    source: u32,
    source_bits: u32,
    pixel_size: u32,
    four: bool,
    fill: Option<u8>,
) {
    let mut to = destination;
    let mut from = source;
    let read = |e: &Engine, from: u32| {
        if pixel_size == 2 {
            u32::from(e.mem.u16(from))
        } else {
            e.mem.u32(from)
        }
    };
    for _ in 0..height {
        for _ in 0..width {
            let count = if four { 4 } else { 3 };
            for index in 0..count {
                let pixel = read(e, from);
                let value = expand(e, source_bits, index, pixel);
                e.mem.set_u8(to.wrapping_add(index), value);
            }
            if let Some(value) = fill {
                e.mem.set_u8(to.wrapping_add(3), value);
            }
            to = to.wrapping_add(if four || fill.is_some() { 4 } else { 3 });
            from = from.wrapping_add(pixel_size);
        }
    }
}

fn copy_or_reverse_24(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    source: u32,
    bits: u32,
) {
    if bits_mask(e, bits, 1) != 0xff00 {
        return;
    }
    match bits_mask(e, bits, 0) {
        0x00ff_0000 => copy_bytes(e, width, height, destination, source, 3, true, None),
        0xff => {
            let size = width.wrapping_mul(height).wrapping_mul(3);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, destination, source, size)
            );
        }
        _ => {}
    }
}

fn unpack_nibbles(e: &mut Engine, width: u32, height: u32, source: u32) -> u32 {
    let buffer = ni_alloc(e, width.wrapping_mul(height));
    let count = (width >> 1).wrapping_mul(height);
    let mut to = buffer;
    for index in 0..count {
        let byte = e.mem.u8(source.wrapping_add(index));
        e.mem.set_u8(to, byte >> 4);
        let byte = e.mem.u8(source.wrapping_add(index));
        e.mem.set_u8(to.wrapping_add(1), byte & 0x0f);
        to = to.wrapping_add(2);
    }
    buffer
}

fn palette_pixel32(e: &Engine, entries: u32, index: u32, bits: u32, palette_alpha: bool) -> u32 {
    let entry = entries.wrapping_add(4 * index);
    let alpha = if palette_alpha {
        u32::from(e.mem.u8(entry.wrapping_add(3)))
    } else {
        0xff
    };
    channel(e, bits, 0, u32::from(e.mem.u8(entry)))
        | channel(e, bits, 2, u32::from(e.mem.u8(entry.wrapping_add(2))))
        | channel(e, bits, 1, u32::from(e.mem.u8(entry.wrapping_add(1))))
        | channel(e, bits, 3, alpha)
}

fn palette_pixel16(e: &Engine, entries: u32, index: u32, bits: u32, palette_alpha: bool) -> u16 {
    let entry = entries.wrapping_add(4 * index);
    let alpha = if palette_alpha {
        place16(e, bits, 3, e.mem.u8(entry.wrapping_add(3)))
    } else {
        low_u16(channel(e, bits, 3, 0xff))
    };
    place16(e, bits, 2, e.mem.u8(entry.wrapping_add(2)))
        | place16(e, bits, 0, e.mem.u8(entry))
        | place16(e, bits, 1, e.mem.u8(entry.wrapping_add(1)))
        | alpha
}

#[allow(clippy::too_many_arguments)]
fn palette_bytes(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    entries: u32,
    indices: u32,
    order: [u32; 3],
) {
    let mut to = destination;
    let mut from = indices;
    for _ in 0..height {
        for _ in 0..width {
            for (offset, byte) in (0u32..).zip(order) {
                let index = u32::from(e.mem.u8(from));
                let value = e.mem.u8(entries.wrapping_add(4 * index).wrapping_add(byte));
                e.mem.set_u8(to.wrapping_add(offset), value);
            }
            to = to.wrapping_add(3);
            from = from.wrapping_add(1);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn nibble_table_pixels(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    pal: u32,
    bits: u32,
    source: u32,
    palette_alpha: bool,
) {
    let entries = e.mem.u32(pal.wrapping_add(PALETTE_ENTRIES));
    let buffer = unpack_nibbles(e, width, height, source);
    e.with_stack(0x40, |e, table| {
        for index in 0..0x10u32 {
            let word = palette_pixel32(e, entries, index, bits, palette_alpha);
            e.mem.set_u32(table.addr() + 4 * index, word);
        }
        let mut to = destination;
        let mut from = buffer;
        for _ in 0..height {
            for _ in 0..width {
                let index = u32::from(e.mem.u8(from));
                let word = e.mem.u32(table.addr().wrapping_add(4 * index));
                e.mem.set_u32(to, word);
                to = to.wrapping_add(4);
                from = from.wrapping_add(1);
            }
        }
    });
    ni_free(e, buffer);
}

#[allow(clippy::too_many_arguments)]
fn byte_table_pixels16(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    pal: u32,
    bits: u32,
    source: u32,
    palette_alpha: bool,
) {
    let entries = e.mem.u32(pal.wrapping_add(PALETTE_ENTRIES));
    let table: Vec<u16> = (0..0x100)
        .map(|index| palette_pixel16(e, entries, index, bits, palette_alpha))
        .collect();
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let index = usize::from(e.mem.u8(from));
            e.mem.set_u16(to, table[index]);
            to = to.wrapping_add(2);
            from = from.wrapping_add(1);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn byte_table_pixels32(
    e: &mut Engine,
    width: u32,
    height: u32,
    destination: u32,
    pal: u32,
    bits: u32,
    source: u32,
    palette_alpha: bool,
) {
    let entries = e.mem.u32(pal.wrapping_add(PALETTE_ENTRIES));
    let table: Vec<u32> = (0..0x100)
        .map(|index| palette_pixel32(e, entries, index, bits, palette_alpha))
        .collect();
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let index = usize::from(e.mem.u8(from));
            e.mem.set_u32(to, table[index]);
            to = to.wrapping_add(4);
            from = from.wrapping_add(1);
        }
    }
}

fn by_request_word(e: &Engine, request: u32) -> u32 {
    if e.mem.u32(request + 4) == 2 {
        FORMAT_DXT5
    } else {
        FORMAT_DXT1
    }
}

fn by_format_word(e: &Engine, request: u32, format: u32) -> u32 {
    match e.mem.u32(format + 4) {
        4 => FORMAT_DXT1,
        5 => FORMAT_DXT3,
        6 => FORMAT_DXT5,
        _ => by_request_word(e, request),
    }
}

fn has_alpha_by_calls(e: &mut Engine, format: u32) -> bool {
    let mut alpha = if low_u8(typed_call!(
        super::FAMILY,
        0x00a7_7940,
        format_is_palettized(e, Ptr::new(format))
    )) != 0
    {
        e.mem.u32(format + 4) == 3
    } else {
        typed_call!(
            super::FAMILY,
            0x00a7_7980,
            format_get_bits(e, Ptr::new(format), 3)
        ) != 0
    };
    if low_u8(typed_call!(
        super::FAMILY,
        0x00a7_7960,
        format_is_compressed(e, Ptr::new(format))
    )) != 0
    {
        alpha = true;
    }
    alpha
}

fn has_alpha_inline(e: &Engine, format: u32) -> bool {
    let word = e.mem.u32(format + 4);
    let mut alpha = if word == 2 || word == 3 {
        word == 3
    } else {
        component_bits(e, format, 3) != 0
    };
    if (4..=6).contains(&signed_i32(word)) {
        alpha = true;
    }
    alpha
}

enum Conversion {
    Refuse,
    Copy(AfterCopy),
    Convert(u32),
}

enum AfterCopy {
    Opaque,
    Entries(u32),
}

fn by_depth(depth: u32, table: &[(u32, u32)]) -> Conversion {
    table
        .iter()
        .find(|(d, _)| *d == depth)
        .map_or(Conversion::Refuse, |(_, c)| Conversion::Convert(*c))
}

// Typed from 00a76d40
pub fn is_supported_mipmap_format(e: &mut Engine, this: Ptr, format: u32) -> bool {
    e.vcall(this.addr(), 0x20, &args![format]).bool()
        || e.vcall(this.addr(), 0x24, &args![format]).bool()
}

// Typed from 00a76d70
#[allow(clippy::too_many_arguments)]
pub fn convert_rgba16_to_bgra16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let pixel = u32::from(e.mem.u16(from));
            let mut word = place16(e, destination_bits, 3, expand(e, source_bits, 3, pixel));
            word |= place16(e, destination_bits, 2, expand(e, source_bits, 2, pixel));
            from = from.wrapping_add(2);
            to = to.wrapping_add(2);
            word |= place16(e, destination_bits, 0, expand(e, source_bits, 0, pixel));
            word |= place16(e, destination_bits, 1, expand(e, source_bits, 1, pixel));
            e.mem.set_u16(to.wrapping_sub(2), word);
        }
    }
}

// Typed from 00a76e90
#[allow(clippy::too_many_arguments)]
pub fn convert_bgra16_to_rgba16(
    e: &mut Engine,
    width: u32,
    height: u32,
    size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    typed_call!(
        super::FAMILY,
        0x00a7_6d70,
        convert_rgba16_to_bgra16(
            e,
            width,
            height,
            size,
            destination,
            pal,
            destination_bits,
            source,
            source_bits
        )
    );
}

// Typed from 00a76ea0
#[allow(clippy::too_many_arguments)]
pub fn convert_rgb24_to_16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = e.mem.u8(from);
            let second = e.mem.u8(from.wrapping_add(1));
            let third = e.mem.u8(from.wrapping_add(2));
            from = from.wrapping_add(3);
            let mut word = low_u16(channel(e, destination_bits, 3, 0xff));
            word |= place16(e, destination_bits, 0, first);
            to = to.wrapping_add(2);
            word |= place16(e, destination_bits, 2, third);
            word |= place16(e, destination_bits, 1, second);
            e.mem.set_u16(to.wrapping_sub(2), word);
        }
    }
}

// Typed from 00a76f80
#[allow(clippy::too_many_arguments)]
pub fn convert_rgb24_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut out = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = u32::from(e.mem.u8(from));
            let second = u32::from(e.mem.u8(from + 1));
            let third = u32::from(e.mem.u8(from + 2));
            from = from.wrapping_add(3);
            let word = channel(e, bits, 0, first)
                | channel(e, bits, 1, second)
                | channel(e, bits, 2, third)
                | channel(e, bits, 3, 0xff);
            e.mem.set_u32(out, word);
            out = out.wrapping_add(4);
        }
    }
}

// Typed from 00a77040
#[allow(clippy::too_many_arguments)]
pub fn convert_rgba32_to_16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = e.mem.u8(from);
            let second = e.mem.u8(from.wrapping_add(1));
            let third = e.mem.u8(from.wrapping_add(2));
            let fourth = e.mem.u8(from.wrapping_add(3));
            from = from.wrapping_add(4);
            let mut word = place16(e, destination_bits, 1, second);
            word |= place16(e, destination_bits, 0, first);
            to = to.wrapping_add(2);
            word |= place16(e, destination_bits, 3, fourth);
            word |= place16(e, destination_bits, 2, third);
            e.mem.set_u16(to.wrapping_sub(2), word);
        }
    }
}

// Typed from 00a77110
#[allow(clippy::too_many_arguments)]
pub fn convert_rgba32_to_24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    if bits_mask(e, destination_bits, 1) != 0xff00 {
        return;
    }
    match bits_mask(e, destination_bits, 0) {
        0x00ff_0000 => copy_bytes(e, width, height, destination, source, 4, true, None),
        0xff => copy_bytes(e, width, height, destination, source, 4, false, None),
        _ => {}
    }
}

// Typed from 00a771d0
#[allow(clippy::too_many_arguments)]
pub fn convert_rgba32_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut out = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = u32::from(e.mem.u8(from));
            let second = u32::from(e.mem.u8(from + 1));
            let third = u32::from(e.mem.u8(from + 2));
            let fourth = u32::from(e.mem.u8(from + 3));
            from = from.wrapping_add(4);
            let word = channel(e, bits, 0, first)
                | channel(e, bits, 2, third)
                | channel(e, bits, 1, second)
                | channel(e, bits, 3, fourth);
            e.mem.set_u32(out, word);
            out = out.wrapping_add(4);
        }
    }
}

// Typed from 00a772b0
#[allow(clippy::too_many_arguments)]
pub fn convert_16_to_rgb24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    expand_pixels(
        e,
        width,
        height,
        destination,
        source,
        source_bits,
        2,
        false,
        None,
    );
}

// Typed from 00a77330
#[allow(clippy::too_many_arguments)]
pub fn convert_16a_to_rgba32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    expand_pixels(
        e,
        width,
        height,
        destination,
        source,
        source_bits,
        2,
        true,
        None,
    );
}

// Typed from 00a773d0
#[allow(clippy::too_many_arguments)]
pub fn convert_16_to_rgba32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    expand_pixels(
        e,
        width,
        height,
        destination,
        source,
        source_bits,
        2,
        false,
        Some(0xff),
    );
}

// Typed from 00a77460
#[allow(clippy::too_many_arguments)]
pub fn convert_24_to_rgba32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    if bits_mask(e, source_bits, 1) != 0xff00 {
        return;
    }
    let reversed = bits_mask(e, source_bits, 0) == 0x00ff_0000;
    copy_bytes(
        e,
        width,
        height,
        destination,
        source,
        3,
        reversed,
        Some(0xff),
    );
}

// Typed from 00a77510
#[allow(clippy::too_many_arguments)]
pub fn convert_32_to_rgb24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    expand_pixels(
        e,
        width,
        height,
        destination,
        source,
        source_bits,
        4,
        false,
        None,
    );
}

// Typed from 00a77590
#[allow(clippy::too_many_arguments)]
pub fn convert_32a_to_rgba32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    expand_pixels(
        e,
        width,
        height,
        destination,
        source,
        source_bits,
        4,
        true,
        None,
    );
}

// Typed from 00a77630
#[allow(clippy::too_many_arguments)]
pub fn convert_32_to_rgba32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    expand_pixels(
        e,
        width,
        height,
        destination,
        source,
        source_bits,
        4,
        false,
        Some(0xff),
    );
}

// Typed from 00a776b0
#[allow(clippy::too_many_arguments)]
pub fn convert_bumpluma32_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = u32::from(e.mem.u8(from));
            let second = u32::from(e.mem.u8(from.wrapping_add(1)));
            let third = u32::from(e.mem.u8(from.wrapping_add(2)));
            from = from.wrapping_add(4);
            let word = channel(e, destination_bits, 0, first)
                | channel(e, destination_bits, 3, third)
                | channel(e, destination_bits, 1, second);
            to = to.wrapping_add(4);
            e.mem.set_u32(to.wrapping_sub(4), word);
        }
    }
}

// Typed from 00a77740
#[allow(clippy::too_many_arguments)]
pub fn convert_bumpluma32_to_16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = e.mem.u8(from);
            let second = e.mem.u8(from.wrapping_add(1));
            let third = e.mem.u8(from.wrapping_add(2));
            let mut word = place16(e, destination_bits, 3, third);
            word |= place16(e, destination_bits, 1, second);
            let low = place16(e, destination_bits, 0, first);
            from = from.wrapping_add(4);
            to = to.wrapping_add(2);
            word |= low;
            e.mem.set_u16(to.wrapping_sub(2), word);
        }
    }
}

// Typed from 00a77800
#[allow(clippy::too_many_arguments)]
pub fn convert_bump16_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = u32::from(e.mem.u8(from));
            let second = u32::from(e.mem.u8(from.wrapping_add(1)));
            from = from.wrapping_add(2);
            let word = channel(e, destination_bits, 0, first)
                | channel(e, destination_bits, 1, second)
                | channel(e, destination_bits, 3, 0xffff_ffff);
            to = to.wrapping_add(4);
            e.mem.set_u32(to.wrapping_sub(4), word);
        }
    }
}

// Typed from 00a77880
#[allow(clippy::too_many_arguments)]
pub fn convert_bump16_to_16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let mut to = destination;
    let mut from = source;
    for _ in 0..height {
        for _ in 0..width {
            let first = e.mem.u8(from);
            let second = e.mem.u8(from.wrapping_add(1));
            let mut word = place16(e, destination_bits, 0, first);
            word |= place16(e, destination_bits, 1, second);
            from = from.wrapping_add(2);
            word |= low_u16(channel(e, destination_bits, 3, 0xffff_ffff));
            to = to.wrapping_add(2);
            e.mem.set_u16(to.wrapping_sub(2), word);
        }
    }
}

// Typed from 00a77920
pub fn is_power_of_two(_e: &mut Engine, value: u32) -> bool {
    value != 0 && value.wrapping_sub(1) & value == 0
}

// Typed from 00a77940
pub fn format_is_palettized(e: &mut Engine, this: Ptr) -> u32 {
    let format = e.mem.u32(this.addr() + 4);
    u32::from(format == 2 || format == 3)
}

// Typed from 00a77960
pub fn format_is_compressed(e: &mut Engine, this: Ptr) -> u32 {
    let format = signed_i32(e.mem.u32(this.addr() + 4));
    u32::from((4..=6).contains(&format))
}

// Typed from 00a77980
pub fn format_get_bits(e: &mut Engine, this: Ptr, kind: u32) -> u8 {
    component_bits(e, this.addr(), kind)
}

// Typed from 00a779b0
pub fn pixel_bits_construct(e: &mut Engine, this: Ptr, format: Ptr) -> Ptr {
    let t = this.addr();
    for component in 0..4u32 {
        let mask = e
            .call(FORMAT_COMPONENT_MASK, &args![format, component])
            .u32();
        e.mem.set_u32(t + 4 * component, mask);
        let shift = low_u8(
            engine_core::typed_call!(crate::animation::FAMILY, 0x00a6_2230, crate::animation::pixel_format::get_shift(e, crate::word_as(format), crate::word_as(component)); registers format, component)
                .u32(),
        );
        e.mem.set_u8(t + 0x10 + component, shift);
        let bits = component_bits(e, format.addr(), component);
        e.mem.set_u8(t + 0x14 + component, 8u8.wrapping_sub(bits));
    }
    this
}

// Typed from 00a77ae0
pub fn can_read_image_file(e: &mut Engine, this: Ptr, name: u32) -> bool {
    let mut item = e.mem.u32(this.addr() + FIELD_READERS);
    e.with_stack(0x508, |e, frame| {
        let filename = frame.addr();
        let path = frame.addr() + 0x404;
        prepare_filename(e, path, filename, name);
        while item != 0 {
            let reader = e.mem.u32(item + 8);
            item = e.mem.u32(item);
            if !e.vcall(reader, 4, &args![filename + 0x103]).bool() {
                continue;
            }
            let file = open_read_file(e, path);
            if file == 0 {
                return false;
            }
            let good = e.vcall(file, 4, &args![]).bool();
            e.vcall(file, 0, &args![1u32]);
            return good;
        }
        false
    })
}

// Typed from 00a77bd0
#[allow(clippy::too_many_arguments)]
pub fn read_image_file_info(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> bool {
    let mut item = e.mem.u32(this.addr() + FIELD_READERS);
    e.with_stack(0x518, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + 8, word_2);
        e.mem.set_u32(base + 4, word_3);
        e.mem.set_u32(base, word_4);
        e.mem.set_u32(base + 0x0c, word_5);
        let filename = base + 0x10;
        let path = base + 0x414;
        prepare_filename(e, path, filename, name);
        while item != 0 {
            let reader = e.mem.u32(item + 8);
            item = e.mem.u32(item);
            if !e.vcall(reader, 4, &args![filename + 0x103]).bool() {
                continue;
            }
            let file = open_read_file(e, path);
            if file == 0 {
                return false;
            }
            if !e.vcall(file, 4, &args![]).bool() {
                e.vcall(file, 0, &args![1u32]);
                return false;
            }
            let fifth = e.mem.u32(base + 0x0c);
            let second = e.mem.u32(base + 8);
            let fourth = e.mem.u32(base);
            let third = e.mem.u32(base + 4);
            let read = e
                .vcall(
                    reader,
                    0x0c,
                    &args![file, third, fourth, word_1, second, fifth],
                )
                .bool();
            e.vcall(file, 0, &args![1u32]);
            if read {
                return true;
            }
        }
        false
    })
}

// Typed from 00a77d10
pub fn read_image_file(e: &mut Engine, this: Ptr, name: u32, word: u32, given: u32) -> u32 {
    let mut item = e.mem.u32(this.addr() + FIELD_READERS);
    e.with_stack(0x50c, |e, frame| {
        let base = frame.addr();
        let filename = base + 4;
        let path = base + 0x408;
        e.mem.set_u32(base, word);
        prepare_filename(e, path, filename, name);
        while item != 0 {
            let reader = e.mem.u32(item + 8);
            item = e.mem.u32(item);
            if !e.vcall(reader, 4, &args![filename + 0x103]).bool() {
                continue;
            }
            let file = if given != 0 {
                given
            } else {
                open_read_file(e, path)
            };
            if file == 0 {
                return 0;
            }
            if !e.vcall(file, 4, &args![]).bool() {
                e.vcall(file, 0, &args![1u32]);
                return 0;
            }
            let word = e.mem.u32(base);
            let data = e.vcall(reader, 8, &args![file, word]).u32();
            if data != 0 {
                e.vcall(file, 0, &args![1u32]);
                return data;
            }
            if given == 0 {
                e.vcall(file, 0, &args![1u32]);
            }
        }
        if given != 0 {
            e.vcall(given, 0, &args![1u32]);
        }
        0
    })
}

// Typed from 00a77e40
pub fn can_convert_pixel_data(e: &mut Engine, _this: Ptr, source: u32, destination: u32) -> bool {
    let kind = e.mem.u32(destination + 4);
    let depth = u32::from(e.mem.u8(destination + 1));
    let (mask_0, mask_1) = e.with_stack(PIXEL_BITS_SIZE, |e, bits| {
        typed_call!(
            super::FAMILY,
            0x00a7_79b0,
            pixel_bits_construct(e, bits, Ptr::new(destination))
        );
        (e.mem.u32(bits.addr()), e.mem.u32(bits.addr() + 4))
    });
    if format_is(e, source, destination) {
        return true;
    }
    if e.mem.u8(source) & 1 == 0 || e.mem.u8(destination) & 1 == 0 {
        return false;
    }
    let format_word = signed_i32(e.mem.u32(destination + 4));
    if (4..=6).contains(&format_word) {
        return false;
    }
    if depth == 0x18 && (mask_1 != 0xff00 || (mask_0 != 0xff && mask_0 != 0x00ff_0000)) {
        return false;
    }
    let any_depth = |depth: u32| depth == 0x10 || depth == 0x18 || depth == 0x20;
    let palette_kind = kind == 8 || kind == 9;
    let second_test = |e: &mut Engine, first: u32, second: u32| {
        low_u8(
            engine_core::typed_call!(crate::shader::FAMILY, 0x00a7_65c0, crate::shader::dx9_renderer::pixel_format_not_equal(e, crate::word_as(destination), crate::word_as(first)); registers destination, first)
                .u32(),
        ) == 0
            || low_u8(
                engine_core::typed_call!(crate::shader::FAMILY, 0x00a7_65c0, crate::shader::dx9_renderer::pixel_format_not_equal(e, crate::word_as(destination), crate::word_as(second)); registers destination, second)
                    .u32(),
            ) == 0
    };
    if format_is(e, source, FORMAT_PAL4) || format_is(e, source, FORMAT_PALA4) {
        if kind == 0 || kind == 1 {
            return depth == 0x18 || depth == 0x20;
        }
        return second_test(e, FORMAT_PAL4, FORMAT_PALA4);
    }
    if format_is(e, source, FORMAT_PAL8) || format_is(e, source, FORMAT_PALA8) {
        if kind == 0 || kind == 1 {
            return any_depth(depth);
        }
        return second_test(e, FORMAT_PAL8, FORMAT_PALA8);
    }
    if format_is(e, source, FORMAT_RGB24)
        || format_is(e, source, FORMAT_RGBA32)
        || low_u8(typed_call!(
            super::FAMILY,
            0x00a7_7960,
            format_is_compressed(e, Ptr::new(source))
        )) != 0
    {
        if kind == 0 || kind == 1 {
            return any_depth(depth);
        }
        return palette_kind && any_depth(depth);
    }
    if format_is(e, source, FORMAT_BUMP16) || format_is(e, source, FORMAT_BUMPLUMA32) {
        return palette_kind && any_depth(depth);
    }
    if format_is(e, source, FORMAT_RGBA16) || format_is(e, source, FORMAT_BGRA16) {
        return depth == 0x10;
    }
    false
}

// Typed from 00a78010
pub fn is_alpha_mipmap_format(e: &mut Engine, _this: Ptr, format: u32) -> bool {
    format_is(e, format, FORMAT_PALA4)
        || format_is(e, format, FORMAT_PALA8)
        || format_is(e, format, FORMAT_RGBA32)
}

// Typed from 00a78050
pub fn is_non_alpha_mipmap_format(e: &mut Engine, _this: Ptr, format: u32) -> bool {
    format_is(e, format, FORMAT_PAL4)
        || format_is(e, format, FORMAT_PAL8)
        || format_is(e, format, FORMAT_RGB24)
}

// Typed from 00a78090
pub fn generate_mipmap_levels(e: &mut Engine, this: Ptr, source: u32, destination: u32) -> u32 {
    let t = this.addr();
    e.with_stack(0x44, |e, working| {
        let working = working.addr();
        typed_call!(
            super::FAMILY,
            0x00a7_cca0,
            pixel_format::default(e, Ptr::new(working))
        );
        let template = if e.vcall(t, 0x24, &args![source + 8]).bool() {
            FORMAT_RGB24
        } else if e.vcall(t, 0x20, &args![source + 8]).bool() {
            FORMAT_RGBA32
        } else {
            return 0;
        };
        copy_words(e, working, template, PIXEL_FORMAT_WORDS);
        let reuse = destination != 0
            && format_is(e, destination + 8, working)
            && e.mem.u32(destination + DATA_LEVELS) > 1
            && e.mem.u32(destination + DATA_FACES) == e.mem.u32(source + DATA_FACES);
        let target = if reuse {
            destination
        } else {
            let faces = e.mem.u32(source + DATA_FACES);
            let height = e.mem.u32(e.mem.u32(source + DATA_HEIGHTS));
            let width = e.mem.u32(e.mem.u32(source + DATA_WIDTHS));
            new_pixel_data(e, width, height, working, 0, faces)
        };
        let levels = e.mem.u32(target + DATA_LEVELS);
        if source != target && !e.vcall(t, 0x30, &args![target, source, 0u32]).bool() {
            return 0;
        }
        let mut face = 0;
        while face < e.mem.u32(source + DATA_FACES) {
            let size = if format_is(e, working, FORMAT_RGB24) {
                3
            } else if format_is(e, working, FORMAT_RGBA32) {
                4
            } else {
                0
            };
            if size != 0 {
                let mut level = 1;
                while level < levels {
                    let offsets = e.mem.u32(target + DATA_OFFSETS);
                    let all = e.mem.u32(target + DATA_LEVELS);
                    let face_offset = e.mem.u32(offsets + 4 * all).wrapping_mul(face);
                    let pixels = e.mem.u32(target + DATA_PIXELS);
                    let from = e
                        .mem
                        .u32(offsets + 4 * (level - 1))
                        .wrapping_add(pixels)
                        .wrapping_add(face_offset);
                    let to = pixels
                        .wrapping_add(face_offset)
                        .wrapping_add(e.mem.u32(offsets + 4 * level));
                    let widths = e.mem.u32(target + DATA_WIDTHS);
                    let width = e.mem.u32(widths + 4 * level);
                    let above_width = e.mem.u32(widths + 4 * (level - 1));
                    let heights = e.mem.u32(target + DATA_HEIGHTS);
                    let height = e.mem.u32(heights + 4 * level);
                    let above_height = if above_width == 1 {
                        0
                    } else {
                        e.mem.u32(heights + 4 * (level - 1))
                    };
                    filter_level(e, size, from, to, width, height, above_width, above_height);
                    level += 1;
                }
            }
            face += 1;
        }
        target
    })
}

// Typed from 00a78570
pub fn convert_for_platform(
    e: &mut Engine,
    this: Ptr,
    platform: u32,
    word: u32,
    data: Ptr,
    last: u32,
) -> Ptr {
    let format = data.addr() + 8;
    let found = e
        .vcall(this.addr(), 0x3c, &args![platform, word, format, last])
        .u32();
    if found == format {
        return data;
    }
    if found == 0 {
        return Ptr::NULL;
    }
    if format_is(e, found, format) {
        return data;
    }
    if !e.vcall(this.addr(), 0x10, &args![format, found]).bool() {
        return Ptr::NULL;
    }
    let faces = e.mem.u32(data.addr() + DATA_FACES);
    let levels = e.mem.u32(data.addr() + DATA_LEVELS);
    let height = e.mem.u32(e.mem.u32(data.addr() + DATA_HEIGHTS));
    let width = e.mem.u32(e.mem.u32(data.addr() + DATA_WIDTHS));
    let converted = new_pixel_data(e, width, height, found, levels, faces);
    let done = e
        .vcall(this.addr(), 0x30, &args![converted, data, u32::MAX])
        .bool();
    Ptr::new(if done { converted } else { 0 })
}

// Typed from 00a78630
pub fn find_closest_pixel_format(
    e: &mut Engine,
    this: Ptr,
    platform: u32,
    request: u32,
    word: u32,
    format: u32,
) -> u32 {
    match platform {
        0 => {
            let kind = e.mem.u32(format + 4);
            if (kind == 2 || kind == 3 || e.mem.u8(format + 1) == 0x10) && e.mem.u32(request) == 4 {
                return FORMAT_RGBA32;
            }
            format
        }
        4 => e
            .vcall(this.addr(), 0x4c, &args![request, word, format])
            .u32(),
        5 => e
            .vcall(this.addr(), 0x50, &args![request, word, format])
            .u32(),
        6 => e
            .vcall(this.addr(), 0x48, &args![request, word, format])
            .u32(),
        _ => 0,
    }
}

// Typed from 00a786e0
pub fn find_closest_pixel_format_dx9(
    e: &mut Engine,
    _this: Ptr,
    request: u32,
    _unused_word: u32,
    format: u32,
) -> u32 {
    let kind = e.mem.u32(request);
    let variant = |e: &Engine| e.mem.u32(request + 4);
    match kind {
        7 => {
            if variant(e) == 0 {
                FORMAT_I8
            } else {
                FORMAT_A8
            }
        }
        8 => FORMAT_L8,
        9 => FORMAT_R32F,
        0x0a => FORMAT_RG32F,
        0x0b => FORMAT_R16F,
        0x0e => FORMAT_RGBA128F,
        0x0d | 0x0c => FORMAT_RGBA64F,
        2 => {
            if variant(e) == 0 {
                FORMAT_BGRX8888
            } else {
                FORMAT_XRGB8888
            }
        }
        1 => match variant(e) {
            1 => FORMAT_ARGB1555,
            2 => FORMAT_ARGB4444,
            _ => FORMAT_RGB565,
        },
        0 | 5 => by_request_word(e, request),
        3 => by_format_word(e, request, format),
        4 => FORMAT_BUMPLUMA32,
        6 => {
            if low_u8(typed_call!(
                super::FAMILY,
                0x00a7_7960,
                format_is_compressed(e, Ptr::new(format))
            )) != 0
                || low_u8(typed_call!(
                    super::FAMILY,
                    0x00a7_7940,
                    format_is_palettized(e, Ptr::new(format))
                )) != 0
            {
                return by_format_word(e, request, format);
            }
            match e.mem.u8(format + 1) {
                0x10 => {
                    let alpha = has_alpha_by_calls(e, format);
                    match variant(e) {
                        1 => FORMAT_ARGB1555,
                        2 => FORMAT_ARGB4444,
                        0 => FORMAT_RGB565,
                        _ if alpha => FORMAT_ARGB4444,
                        _ => FORMAT_RGB565,
                    }
                }
                0x20 => match variant(e) {
                    0 => FORMAT_BGRX8888,
                    1 | 2 => FORMAT_XRGB8888,
                    _ => match e.mem.u32(format + 4) {
                        0 => FORMAT_BGRX8888,
                        1 => FORMAT_XRGB8888,
                        _ => format,
                    },
                },
                _ => format,
            }
        }
        _ => format,
    }
}

// Typed from 00a78910
pub fn find_closest_pixel_format_xenon(
    e: &mut Engine,
    _this: Ptr,
    request: u32,
    alpha_format: u32,
    format: u32,
) -> u32 {
    let alpha = has_alpha_inline(e, alpha_format);
    let with_alpha = |yes: u32, no: u32| if alpha { yes } else { no };
    let by_word = |word: u32| match word {
        4 => FORMAT_DXT1,
        5 => FORMAT_DXT3,
        6 => FORMAT_DXT5,
        _ => with_alpha(FORMAT_DXT5, FORMAT_DXT1),
    };
    match e.mem.u32(request) {
        0x0e => FORMAT_RGBA128F,
        0x0d => FORMAT_RGBA64F,
        2 => FORMAT_XRGB8888,
        1 => with_alpha(FORMAT_ARGB4444, FORMAT_RGB565),
        0 | 5 => with_alpha(FORMAT_DXT5, FORMAT_DXT1),
        3 => by_word(e.mem.u32(format + 4)),
        4 => FORMAT_BUMPLUMA32,
        6 => {
            if low_u8(typed_call!(
                super::FAMILY,
                0x00a7_7940,
                format_is_palettized(e, Ptr::new(format))
            )) != 0
                || low_u8(typed_call!(
                    super::FAMILY,
                    0x00a7_7960,
                    format_is_compressed(e, Ptr::new(format))
                )) != 0
            {
                return by_word(e.mem.u32(format + 4));
            }
            match e.mem.u8(format + 1) {
                0x10 => with_alpha(FORMAT_ARGB4444, FORMAT_RGB565),
                0x40 => FORMAT_RGBA64F,
                0x80 => FORMAT_RGBA128F,
                _ => FORMAT_XRGB8888,
            }
        }
        _ => FORMAT_XRGB8888,
    }
}

// Typed from 00a78a50
pub fn find_closest_pixel_format_ps3(
    e: &mut Engine,
    _this: Ptr,
    request: u32,
    alpha_format: u32,
    format: u32,
) -> u32 {
    let alpha = has_alpha_inline(e, alpha_format);
    match e.mem.u32(request) {
        0x0e => FORMAT_RGBA128F,
        0x0d | 0x0c => FORMAT_RGBA64F,
        1 => {
            if alpha {
                FORMAT_ARGB4444
            } else {
                FORMAT_RGB565
            }
        }
        0 | 5 => by_request_word(e, request),
        3 => by_format_word(e, request, format),
        6 => {
            if low_u8(typed_call!(
                super::FAMILY,
                0x00a7_7960,
                format_is_compressed(e, Ptr::new(format))
            )) != 0
                || low_u8(typed_call!(
                    super::FAMILY,
                    0x00a7_7940,
                    format_is_palettized(e, Ptr::new(format))
                )) != 0
            {
                return by_format_word(e, request, format);
            }
            if e.mem.u8(format + 1) != 0x10 {
                return FORMAT_PS3_DEFAULT;
            }
            let format_alpha = has_alpha_by_calls(e, format);
            match e.mem.u32(request + 4) {
                1 | 2 => FORMAT_ARGB4444,
                0 => FORMAT_RGB565,
                _ if format_alpha => FORMAT_ARGB4444,
                _ => FORMAT_RGB565,
            }
        }
        _ => FORMAT_PS3_DEFAULT,
    }
}

// Typed from 00a78be0
pub fn generate_bump_map(e: &mut Engine, _this: Ptr, source: Ptr, format: u32) -> Ptr {
    let s = source.addr();
    let height0 = e.mem.u32(e.mem.u32(s + DATA_HEIGHTS));
    let levels = e.mem.u32(s + DATA_LEVELS);
    let width0 = e.mem.u32(e.mem.u32(s + DATA_WIDTHS));
    let bump;
    let stride: u32;
    let pixel: u32;
    if format_is(e, s + 8, FORMAT_RGBA32) {
        bump = new_pixel_data(e, width0, height0, FORMAT_BUMPLUMA32, levels, 1);
        for level in 0..levels {
            let (width, height) = level_size(e, s, level);
            let mut to = level_pixels(e, bump, level);
            let mut from = level_pixels(e, s, level);
            for _ in 0..height {
                for _ in 0..width {
                    let value = e.mem.u8(from.wrapping_add(3));
                    e.mem.set_u8(to.wrapping_add(2), value);
                    let value = e.mem.u8(from);
                    e.mem.set_u8(to.wrapping_add(3), value);
                    from = from.wrapping_add(4);
                    to = to.wrapping_add(4);
                }
            }
        }
        stride = 4;
        pixel = 4;
    } else if format_is(e, s + 8, FORMAT_RGB24) && format_is(e, format, FORMAT_BUMPLUMA32) {
        bump = new_pixel_data(e, width0, height0, FORMAT_BUMPLUMA32, levels, 1);
        for level in 0..levels {
            let (width, height) = level_size(e, s, level);
            let mut to = level_pixels(e, bump, level);
            let mut from = level_pixels(e, s, level);
            for _ in 0..height {
                for _ in 0..width {
                    e.mem.set_u8(to.wrapping_add(2), 0xff);
                    let value = e.mem.u8(from);
                    e.mem.set_u8(to.wrapping_add(3), value);
                    from = from.wrapping_add(3);
                    to = to.wrapping_add(4);
                }
            }
        }
        stride = 4;
        pixel = 3;
    } else if format_is(e, s + 8, FORMAT_RGB24) {
        bump = new_pixel_data(e, width0, height0, FORMAT_BUMP16, levels, 1);
        stride = 2;
        pixel = 3;
    } else {
        return Ptr::NULL;
    }
    let byte = |e: &Engine, at: u32| e.mem.u8(at);
    for level in 0..levels {
        let mut out = level_pixels(e, bump, level);
        let width = e
            .mem
            .u32(e.mem.u32(s + DATA_WIDTHS).wrapping_add(4 * level));
        let mut here = level_pixels(e, s, level);
        let mut below = here.wrapping_add(pixel.wrapping_mul(width));
        let last_column = width.wrapping_sub(1);
        let rows = e
            .mem
            .u32(e.mem.u32(s + DATA_HEIGHTS).wrapping_add(4 * level))
            .wrapping_sub(1);
        let mut right = here.wrapping_add(pixel);
        let mut more_rows = 0;
        if rows != 0 {
            more_rows = rows;
            for _ in 0..rows {
                for _ in 0..last_column {
                    let centre = byte(e, here);
                    let down = byte(e, below).wrapping_sub(centre);
                    let across = byte(e, right).wrapping_sub(centre);
                    e.mem.set_u8(out, across);
                    e.mem.set_u8(out.wrapping_add(1), down);
                    out = out.wrapping_add(stride);
                    here = here.wrapping_add(pixel);
                    right = right.wrapping_add(pixel);
                    below = below.wrapping_add(pixel);
                }
                if last_column != 0 {
                    let left = byte(e, here).wrapping_sub(byte(e, here.wrapping_sub(pixel)));
                    e.mem.set_u8(out, left);
                } else {
                    e.mem.set_u8(out, 0);
                }
                let down = byte(e, below).wrapping_sub(byte(e, here));
                here = here.wrapping_add(pixel);
                e.mem.set_u8(out.wrapping_add(1), down);
                out = out.wrapping_add(stride);
                right = right.wrapping_add(pixel);
                below = below.wrapping_add(pixel);
            }
        }
        let mut above = here.wrapping_sub(last_column.wrapping_add(1).wrapping_mul(pixel));
        for _ in 0..last_column {
            let centre = byte(e, here);
            let up = centre.wrapping_sub(byte(e, above));
            let across = byte(e, right).wrapping_sub(centre);
            e.mem.set_u8(out, across);
            e.mem.set_u8(out.wrapping_add(1), up);
            out = out.wrapping_add(stride);
            above = above.wrapping_add(pixel);
            here = here.wrapping_add(pixel);
            right = right.wrapping_add(pixel);
        }
        if last_column != 0 {
            let left = byte(e, here).wrapping_sub(byte(e, here.wrapping_sub(pixel)));
            e.mem.set_u8(out, left);
        } else {
            e.mem.set_u8(out, 0);
        }
        if more_rows != 0 {
            let up = byte(e, here).wrapping_sub(byte(e, above));
            e.mem.set_u8(out.wrapping_add(1), up);
        } else {
            e.mem.set_u8(out.wrapping_add(1), 0);
        }
    }
    Ptr::new(bump)
}

// Typed from 00a78f70
#[allow(clippy::too_many_arguments)]
pub fn convert_pal4_to_24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let entries = e.mem.u32(pal.wrapping_add(PALETTE_ENTRIES));
    if bits_mask(e, destination_bits, 1) != 0xff00 {
        return;
    }
    let buffer = unpack_nibbles(e, width, height, source);
    let order = match bits_mask(e, destination_bits, 0) {
        0xff => Some([0u32, 1, 2]),
        0x00ff_0000 => Some([2, 1, 0]),
        _ => None,
    };
    if let Some(order) = order {
        palette_bytes(e, width, height, destination, entries, buffer, order);
    }
    ni_free(e, buffer);
}

// Typed from 00a790a0
#[allow(clippy::too_many_arguments)]
pub fn convert_pal4_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    nibble_table_pixels(
        e,
        width,
        height,
        destination,
        pal,
        destination_bits,
        source,
        false,
    );
}

// Typed from 00a79310
#[allow(clippy::too_many_arguments)]
pub fn convert_pala4_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    nibble_table_pixels(
        e,
        width,
        height,
        destination,
        pal,
        destination_bits,
        source,
        true,
    );
}

// Typed from 00a795d0
#[allow(clippy::too_many_arguments)]
pub fn convert_pal8_to_16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    byte_table_pixels16(
        e,
        width,
        height,
        destination,
        pal,
        destination_bits,
        source,
        false,
    );
}

// Typed from 00a798c0
#[allow(clippy::too_many_arguments)]
pub fn convert_pal8_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    byte_table_pixels32(
        e,
        width,
        height,
        destination,
        pal,
        destination_bits,
        source,
        false,
    );
}

// Typed from 00a79ae0
#[allow(clippy::too_many_arguments)]
pub fn convert_pala8_to_16(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    byte_table_pixels16(
        e,
        width,
        height,
        destination,
        pal,
        destination_bits,
        source,
        true,
    );
}

// Typed from 00a79e20
#[allow(clippy::too_many_arguments)]
pub fn convert_pal8_to_24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    let entries = e.mem.u32(pal.wrapping_add(PALETTE_ENTRIES));
    if bits_mask(e, destination_bits, 1) != 0xff00 {
        return;
    }
    match bits_mask(e, destination_bits, 0) {
        0xff => palette_bytes(e, width, height, destination, entries, source, [0, 1, 2]),
        0x00ff_0000 => palette_bytes(e, width, height, destination, entries, source, [2, 1, 0]),
        _ => {}
    }
}

// Typed from 00a79ef0
#[allow(clippy::too_many_arguments)]
pub fn convert_pala8_to_32(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    pal: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    byte_table_pixels32(
        e,
        width,
        height,
        destination,
        pal,
        destination_bits,
        source,
        true,
    );
}

// Typed from 00a7a160
#[allow(clippy::too_many_arguments)]
pub fn convert_rgb24_to_24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    destination_bits: u32,
    source: u32,
    _unused_source_bits: u32,
) {
    copy_or_reverse_24(e, width, height, destination, source, destination_bits);
}

// Typed from 00a7a1f0
#[allow(clippy::too_many_arguments)]
pub fn convert_24_to_rgb24(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_size: u32,
    destination: u32,
    _unused_palette: u32,
    _unused_destination_bits: u32,
    source: u32,
    source_bits: u32,
) {
    copy_or_reverse_24(e, width, height, destination, source, source_bits);
}

// Typed from 00a7a280
pub fn convert_pixel_data(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    format: u32,
    destination: u32,
    mipmap: u32,
) -> u32 {
    let t = this.addr();
    if e.mem.u8(source + 8) & 1 == 0 || e.mem.u8(format) & 1 == 0 {
        return 0;
    }
    e.with_stack(12, |e, frame| {
        let expanded = frame.addr();
        let mipmapped = expanded + 4;
        let palettized = expanded + 8;
        let mut current = source;
        let source_kind = signed_i32(e.mem.u32(source + 0x0c));
        if (4..=6).contains(&source_kind) && e.mem.u32(format + 4) != e.mem.u32(source + 0x0c) {
            let data = typed_call!(
                super::FAMILY,
                0x00a8_be70,
                texture_codec::expand_compressed_data(
                    e,
                    Ptr::new(t + MEMBER_CODEC),
                    Ptr::new(source)
                )
            );
            pointer_assign(e, expanded, data);
            current = e.mem.u32(expanded);
        }
        if low_u8(mipmap) != 0 && e.mem.u32(current + DATA_LEVELS) <= 1 {
            let width = e.mem.u32(e.mem.u32(current + DATA_WIDTHS));
            if width != 0 && width & width.wrapping_sub(1) == 0 {
                let height = e.mem.u32(e.mem.u32(current + DATA_HEIGHTS));
                let square = typed_call!(super::FAMILY, 0x00a7_7920, is_power_of_two(e, height));
                let kind = e.mem.u32(format + 4);
                if square && (kind == 0 || kind == 1 || kind == 8 || kind == 9) {
                    let data = typed_call!(
                        super::FAMILY,
                        0x00a7_8090,
                        generate_mipmap_levels(e, this, current, destination)
                    );
                    pointer_assign(e, mipmapped, data);
                    let made = e.mem.u32(mipmapped);
                    if made != 0 {
                        current = made;
                    }
                }
            }
        }
        if destination != 0
            && format_is(e, destination + 8, format)
            && (low_u8(mipmap) == 0 || e.mem.u32(destination + DATA_LEVELS) > 1)
            && (destination == current
                || e.vcall(t, 0x30, &args![destination, current, 0xffff_ffffu32])
                    .bool())
        {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_6f20,
                crate::shader::lighting_textures::destroy_pointer(e, crate::word_as(mipmapped))
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_6f20,
                crate::shader::lighting_textures::destroy_pointer(e, crate::word_as(expanded))
            );
            return destination;
        }
        let mut palette_data = 0;
        let kind = e.mem.u32(format + 4);
        if kind == 8 || kind == 9 {
            let data = e.vcall(t, 0x34, &args![current, format]).u32();
            pointer_assign(e, palettized, data);
            palette_data = e.mem.u32(palettized);
            if palette_data != 0 {
                current = palette_data;
            }
        }
        let width = e.mem.u32(e.mem.u32(current + DATA_WIDTHS));
        let height = e.mem.u32(e.mem.u32(current + DATA_HEIGHTS));
        let levels = e.mem.u32(current + DATA_LEVELS);
        let faces = e.mem.u32(current + DATA_FACES);
        let made = new_pixel_data(e, width, height, format, levels, faces);
        let filled = e
            .vcall(t, 0x30, &args![made, current, 0xffff_ffffu32])
            .bool();
        if palette_data != 0 {
            release_ref(e, palette_data);
        }
        let mipmapped_data = e.mem.u32(mipmapped);
        if mipmapped_data != 0 {
            release_ref(e, mipmapped_data);
        }
        let expanded_data = e.mem.u32(expanded);
        if expanded_data != 0 {
            release_ref(e, expanded_data);
        }
        if filled {
            made
        } else {
            0
        }
    })
}

// Typed from 00a7a4f0
pub fn convert_pixel_data_format(
    e: &mut Engine,
    _this: Ptr,
    destination: u32,
    source: u32,
    level: u32,
) -> bool {
    let first_width = e.mem.u32(e.mem.u32(source + DATA_WIDTHS));
    if first_width != e.mem.u32(e.mem.u32(destination + DATA_WIDTHS)) {
        return false;
    }
    if e.mem.u32(e.mem.u32(source + DATA_HEIGHTS))
        != e.mem.u32(e.mem.u32(destination + DATA_HEIGHTS))
    {
        return false;
    }
    let faces = e.mem.u32(source + DATA_FACES);
    if faces != e.mem.u32(destination + DATA_FACES) {
        return false;
    }
    let (first, last) = if level == u32::MAX {
        let levels = e.mem.u32(destination + DATA_LEVELS);
        if e.mem.u32(source + DATA_LEVELS) < levels {
            return false;
        }
        (0, levels.wrapping_sub(1))
    } else {
        if level >= e.mem.u32(source + DATA_LEVELS) || level >= e.mem.u32(destination + DATA_LEVELS)
        {
            return false;
        }
        (level, level)
    };
    if format_is(e, source + 8, destination + 8) {
        copy_levels(e, destination, source, faces, first, last);
        let source_palette = e.mem.u32(source + DATA_PALETTE);
        if source_palette != 0 {
            copy_palette(e, destination, source_palette);
        }
        return true;
    }
    e.with_stack(0x38, |e, frame| {
        let source_bits = frame.addr() + 8;
        let destination_bits = frame.addr() + 0x20;
        let source_kind = e.mem.u32(source + 0x0c);
        let depth = u32::from(e.mem.u8(destination + 9));
        let kind = e.mem.u32(destination + 0x0c);
        let source_depth = u32::from(e.mem.u8(source + 9));
        typed_call!(
            super::FAMILY,
            0x00a7_79b0,
            pixel_bits_construct(e, Ptr::new(destination_bits), Ptr::new(destination + 8))
        );
        typed_call!(
            super::FAMILY,
            0x00a7_79b0,
            pixel_bits_construct(e, Ptr::new(source_bits), Ptr::new(source + 8))
        );
        if (4..=6).contains(&kind) {
            return false;
        }
        if depth == 0x18 {
            if e.mem.u32(destination_bits + 4) != 0xff00 {
                return false;
            }
            let red = e.mem.u32(destination_bits);
            if red != 0xff && red != 0x00ff_0000 {
                return false;
            }
        }
        let plain_kind = kind == 0 || kind == 1;
        let palette_kind = kind == 8 || kind == 9;
        let has_palette = |e: &Engine| e.mem.u32(source + DATA_PALETTE) != 0;
        let conversion = if format_is(e, source + 8, FORMAT_PAL4) {
            if !has_palette(e) {
                Conversion::Refuse
            } else if plain_kind {
                by_depth(depth, &[(0x18, 0x00a7_8f70), (0x20, 0x00a7_90a0)])
            } else if format_is(e, destination + 8, FORMAT_PALA4) {
                Conversion::Copy(AfterCopy::Opaque)
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_PALA4) {
            if !has_palette(e) {
                Conversion::Refuse
            } else if plain_kind {
                by_depth(depth, &[(0x18, 0x00a7_8f70), (0x20, 0x00a7_9310)])
            } else if format_is(e, destination + 8, FORMAT_PAL4) {
                Conversion::Copy(AfterCopy::Entries(0x10))
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_PAL8) {
            if !has_palette(e) {
                Conversion::Refuse
            } else if plain_kind {
                by_depth(
                    depth,
                    &[
                        (0x10, 0x00a7_95d0),
                        (0x18, 0x00a7_9e20),
                        (0x20, 0x00a7_98c0),
                    ],
                )
            } else if format_is(e, destination + 8, FORMAT_PALA8) {
                Conversion::Copy(AfterCopy::Opaque)
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_PALA8) {
            if !has_palette(e) {
                Conversion::Refuse
            } else if plain_kind {
                by_depth(
                    depth,
                    &[
                        (0x10, 0x00a7_9ae0),
                        (0x18, 0x00a7_9e20),
                        (0x20, 0x00a7_9ef0),
                    ],
                )
            } else if format_is(e, destination + 8, FORMAT_PAL8) {
                Conversion::Copy(AfterCopy::Entries(0x100))
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_RGB24) {
            if plain_kind {
                by_depth(
                    depth,
                    &[
                        (0x10, 0x00a7_6ea0),
                        (0x18, 0x00a7_a160),
                        (0x20, 0x00a7_6f80),
                    ],
                )
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_RGBA32) {
            if plain_kind {
                by_depth(
                    depth,
                    &[
                        (0x10, 0x00a7_7040),
                        (0x18, 0x00a7_7110),
                        (0x20, 0x00a7_71d0),
                    ],
                )
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_BUMP16) {
            if palette_kind {
                by_depth(depth, &[(0x10, 0x00a7_7880), (0x20, 0x00a7_7800)])
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_BUMPLUMA32) {
            if palette_kind {
                by_depth(depth, &[(0x10, 0x00a7_7740), (0x20, 0x00a7_76b0)])
            } else {
                Conversion::Refuse
            }
        } else if format_is(e, source + 8, FORMAT_RGBA16)
            && format_is(e, destination + 8, FORMAT_BGRA16)
        {
            Conversion::Convert(0x00a7_6d70)
        } else if format_is(e, source + 8, FORMAT_BGRA16)
            && format_is(e, destination + 8, FORMAT_RGBA16)
        {
            Conversion::Convert(0x00a7_6e90)
        } else if source_kind != 0 && source_kind != 1 {
            Conversion::Refuse
        } else if format_is(e, destination + 8, FORMAT_RGBA32) {
            let alpha = e.mem.u32(source_bits + 0x0c) != 0;
            match source_depth {
                0x10 => Conversion::Convert(if alpha { 0x00a7_7330 } else { 0x00a7_73d0 }),
                0x18 => Conversion::Convert(0x00a7_7460),
                0x20 => Conversion::Convert(if alpha { 0x00a7_7590 } else { 0x00a7_7630 }),
                _ => Conversion::Refuse,
            }
        } else if format_is(e, destination + 8, FORMAT_RGB24) {
            by_depth(
                source_depth,
                &[
                    (0x10, 0x00a7_72b0),
                    (0x18, 0x00a7_a1f0),
                    (0x20, 0x00a7_7510),
                ],
            )
        } else {
            Conversion::Refuse
        };
        match conversion {
            Conversion::Refuse => false,
            Conversion::Copy(after) => {
                copy_levels(e, destination, source, faces, first, last);
                match after {
                    AfterCopy::Opaque => copy_palette_opaque(e, destination, source),
                    AfterCopy::Entries(count) => {
                        let source_palette = e.mem.u32(source + DATA_PALETTE);
                        if source_palette == 0 {
                            return false;
                        }
                        palette_from_entries(e, destination, source_palette, count);
                        true
                    }
                }
            }
            Conversion::Convert(converter) => {
                let mut face = 0;
                while face < faces {
                    let mut level = first;
                    while level <= last {
                        let offsets = e.mem.u32(source + DATA_OFFSETS);
                        let all = e.mem.u32(source + DATA_LEVELS);
                        let from = e
                            .mem
                            .u32(offsets + 4 * all)
                            .wrapping_mul(face)
                            .wrapping_add(e.mem.u32(offsets + 4 * level))
                            .wrapping_add(e.mem.u32(source + DATA_PIXELS));
                        let pal = e.mem.u32(source + DATA_PALETTE);
                        let offsets = e.mem.u32(destination + DATA_OFFSETS);
                        let all = e.mem.u32(destination + DATA_LEVELS);
                        let to = e
                            .mem
                            .u32(offsets + 4 * all)
                            .wrapping_mul(face)
                            .wrapping_add(e.mem.u32(offsets + 4 * level))
                            .wrapping_add(e.mem.u32(destination + DATA_PIXELS));
                        let size = e
                            .mem
                            .u32(offsets + 4 * (level + 1))
                            .wrapping_sub(e.mem.u32(offsets + 4 * level));
                        let height = e.mem.u32(e.mem.u32(destination + DATA_HEIGHTS) + 4 * level);
                        let width = e.mem.u32(e.mem.u32(destination + DATA_WIDTHS) + 4 * level);
                        e.call(
                            converter,
                            &args![
                                width,
                                height,
                                size,
                                to,
                                pal,
                                destination_bits,
                                from,
                                source_bits
                            ],
                        );
                        level += 1;
                    }
                    face += 1;
                }
                true
            }
        }
    })
}

// Typed from 00a7ae60
pub fn generate_mipmap_pyramid_from_files(
    e: &mut Engine,
    this: Ptr,
    names: u32,
    count: u32,
    given: u32,
) -> Ptr {
    if e.mem.u32(names) == 0 {
        return Ptr::NULL;
    }
    e.with_stack(0x5c, |e, frame| {
        let f = frame.addr();
        let image_slot = f + 4;
        let format = f + 0x18;
        e.mem.set_u32(f + 0x14, this.addr());
        typed_call!(
            super::FAMILY,
            0x00a7_cca0,
            pixel_format::default(e, Ptr::new(format))
        );
        let first = e.mem.u32(names);
        let read = e
            .vcall(
                this.addr(),
                8,
                &args![first, format, f + 3, f + 0x10, f + 0x0c, f + 8],
            )
            .bool();
        if !read || e.mem.u32(f + 8) != 1 {
            return Ptr::NULL;
        }
        let width = e.mem.u32(f + 0x10);
        let height = e.mem.u32(f + 0x0c);
        let data = new_pixel_data(e, width, height, format, count, 1);
        if data == 0 {
            return Ptr::NULL;
        }
        for level in 0..count {
            let name = e.mem.u32(names.wrapping_add(4 * level));
            if name == 0 {
                e.vcall(data, 0, &args![1u32]);
                return Ptr::NULL;
            }
            e.mem.set_u32(image_slot, 0);
            let image = if level == 0 && given != 0 {
                given
            } else {
                let converter = e.mem.u32(f + 0x14);
                e.vcall(converter, 0x0c, &args![name, 0u32, 0u32]).u32()
            };
            pointer_assign(e, image_slot, image);
            let image = e.mem.u32(image_slot);
            if image == 0 {
                e.vcall(data, 0, &args![1u32]);
                return Ptr::NULL;
            }
            let offsets = e.mem.u32(data + DATA_OFFSETS);
            let size = e
                .mem
                .u32(offsets.wrapping_add(4 * level + 4))
                .wrapping_sub(e.mem.u32(offsets.wrapping_add(4 * level)));
            let image_offsets = e.mem.u32(image + DATA_OFFSETS);
            let image_size = e
                .mem
                .u32(image_offsets + 4)
                .wrapping_sub(e.mem.u32(image_offsets));
            if size != image_size {
                e.vcall(data, 0, &args![1u32]);
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_6f20,
                    crate::shader::lighting_textures::destroy_pointer(
                        e,
                        crate::word_as(image_slot)
                    )
                );
                return Ptr::NULL;
            }
            let from = e
                .mem
                .u32(image + DATA_PIXELS)
                .wrapping_add(e.mem.u32(image_offsets));
            let to = level_pixels(e, data, level);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, to, from, size)
            );
            if level == 0
                && low_u8(typed_call!(
                    super::FAMILY,
                    0x00a7_7940,
                    format_is_palettized(e, Ptr::new(format))
                )) != 0
            {
                let pal = e.mem.u32(image + DATA_PALETTE);
                typed_call!(
                    super::FAMILY,
                    0x00a7_6a60,
                    image_converter::set_pixel_data_palette(e, Ptr::new(data), Ptr::new(pal))
                );
            }
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_6f20,
                crate::shader::lighting_textures::destroy_pointer(e, crate::word_as(image_slot))
            );
        }
        Ptr::new(data)
    })
}

// Typed from 00a7aff0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, NI_DEV_IMAGE_CONVERTER_VTABLE);
    let list: Ptr<NiTPointerList> = Ptr::new(t + FIELD_READERS);
    while e.get(list, NiTPointerList::m_uiCount) != 0 {
        let item = e.get(list, NiTPointerList::m_pkHead);
        let next = e.mem.u32(item);
        e.set(list, NiTPointerList::m_pkHead, next);
        if next != 0 {
            e.mem.set_u32(next + 4, 0);
        } else {
            e.set(list, NiTPointerList::m_pkTail, 0);
        }
        let reader = e.mem.u32(item + 8);
        e.mem.set_u32(item + 8, 0);
        enter_spin_lock(e, NODE_POOL_LOCK);
        e.mem.set_u32(item + 4, 0);
        let free = e.global::<u32>(NODE_POOL_FREE);
        e.mem.set_u32(item, free);
        let count = e.global::<u32>(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
        e.set_global::<u32>(NODE_POOL_LOCK_COUNT, count);
        e.set_global::<u32>(NODE_POOL_FREE, item);
        if count == 0 {
            e.mem.set_u32_release(NODE_POOL_LOCK, 0);
        }
        let remaining = e.get(list, NiTPointerList::m_uiCount).wrapping_sub(1);
        e.set(list, NiTPointerList::m_uiCount, remaining);
        if reader != 0 {
            e.vcall(reader, 0, &args![1u32]);
        }
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, list.addr())
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e);
        words t + MEMBER_CODEC
    );
    typed_call!(
        super::FAMILY,
        0x00a7_6680,
        image_converter::destruct(e, this)
    );
}

// Typed from 00a7b0a0
pub fn get_image_reader_list(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr() + FIELD_READERS)
}

// Typed from 00a7b0b0
pub fn add_reader(e: &mut Engine, this: Ptr, reader: u32) {
    let list: Ptr<NiTPointerList> = Ptr::new(this.addr() + FIELD_READERS);
    add_reader_head(e, list, reader);
}

// Typed from 00a7b110
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a7_6650,
        image_converter::construct(e, this)
    );
    e.mem.set_u32(this.addr(), NI_DEV_IMAGE_CONVERTER_VTABLE);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_bd20,
        crate::geometry::nimain_texture::nibble_table(
            e,
            Ptr::new(this.addr().wrapping_add(MEMBER_CODEC))
        )
    );
    let list: Ptr<NiTPointerList> = Ptr::new(this.addr().wrapping_add(FIELD_READERS));
    e.set(list, NiTPointerList::m_uiCount, 0);
    e.set(list, NiTPointerList::m_pkHead, 0);
    e.set(list, NiTPointerList::m_pkTail, 0);
    for slot in 0..3u32 {
        let block = memory_allocate(e, READER_SIZE);
        let reader = if block != 0 {
            match slot {
                0 => typed_call!(
                    crate::geometry::FAMILY,
                    0x00a8_e410,
                    crate::geometry::nimain_image::bmp_reader_construct(e, Ptr::new(block))
                )
                .addr(),
                1 => typed_call!(
                    crate::geometry::FAMILY,
                    0x00a8_d750,
                    crate::geometry::nimain_image::tga_reader_construct(e, Ptr::new(block))
                )
                .addr(),
                _ => typed_call!(
                    super::FAMILY,
                    0x00a8_c190,
                    dds_reader::construct(e, Ptr::new(block))
                )
                .addr(),
            }
        } else {
            0
        };
        add_reader_head(e, list, reader);
    }
    this
}

// Typed from 00a7b260
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a7_aff0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_DEV_IMAGE_CONVERTER_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_6d40, is_supported_mipmap_format(Ptr, u32) -> bool),
        entry!(
            0x00a7_6d70,
            convert_rgba16_to_bgra16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_6e90,
            convert_bgra16_to_rgba16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_6ea0,
            convert_rgb24_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_6f80,
            convert_rgb24_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7040,
            convert_rgba32_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7110,
            convert_rgba32_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_71d0,
            convert_rgba32_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_72b0,
            convert_16_to_rgb24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7330,
            convert_16a_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_73d0,
            convert_16_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7460,
            convert_24_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7510,
            convert_32_to_rgb24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7590,
            convert_32a_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7630,
            convert_32_to_rgba32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_76b0,
            convert_bumpluma32_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7740,
            convert_bumpluma32_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7800,
            convert_bump16_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_7880,
            convert_bump16_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00a7_7920, is_power_of_two(u32) -> bool),
        entry!(0x00a7_7940, format_is_palettized(Ptr) -> u32),
        entry!(0x00a7_7960, format_is_compressed(Ptr) -> u32),
        entry!(0x00a7_7980, format_get_bits(Ptr, u32) -> u8),
        entry!(0x00a7_79b0, pixel_bits_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_7ae0, can_read_image_file(Ptr, u32) -> bool),
        entry!(
            0x00a7_7bd0,
            read_image_file_info(Ptr, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00a7_7d10, read_image_file(Ptr, u32, u32, u32) -> u32),
        entry!(0x00a7_7e40, can_convert_pixel_data(Ptr, u32, u32) -> bool),
        entry!(0x00a7_8010, is_alpha_mipmap_format(Ptr, u32) -> bool),
        entry!(0x00a7_8050, is_non_alpha_mipmap_format(Ptr, u32) -> bool),
        entry!(0x00a7_8090, generate_mipmap_levels(Ptr, u32, u32) -> u32),
        entry!(0x00a7_8570, convert_for_platform(Ptr, u32, u32, Ptr, u32) -> Ptr),
        entry!(
            0x00a7_8630,
            find_closest_pixel_format(Ptr, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00a7_86e0,
            find_closest_pixel_format_dx9(Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x00a7_8910,
            find_closest_pixel_format_xenon(Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x00a7_8a50,
            find_closest_pixel_format_ps3(Ptr, u32, u32, u32) -> u32
        ),
        entry!(0x00a7_8be0, generate_bump_map(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00a7_8f70,
            convert_pal4_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_90a0,
            convert_pal4_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_9310,
            convert_pala4_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_95d0,
            convert_pal8_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_98c0,
            convert_pal8_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_9ae0,
            convert_pala8_to_16(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_9e20,
            convert_pal8_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_9ef0,
            convert_pala8_to_32(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_a160,
            convert_rgb24_to_24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_a1f0,
            convert_24_to_rgb24(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00a7_a280,
            convert_pixel_data(Ptr, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00a7_a4f0,
            convert_pixel_data_format(Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x00a7_ae60,
            generate_mipmap_pyramid_from_files(Ptr, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a7_aff0, destruct(Ptr)),
        entry!(0x00a7_b0a0, get_image_reader_list(Ptr) -> Ptr),
        entry!(0x00a7_b0b0, add_reader(Ptr, u32)),
        entry!(0x00a7_b110, construct(Ptr) -> Ptr),
        entry!(0x00a7_b260, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
