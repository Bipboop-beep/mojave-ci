//! `NiDX9TextureData`, `NiDX9SourceCubeMapData`, and pixel format matching
//! (`gamebryo-062`, 15 functions from `run_00e89ed0`).

use super::d3d_dx9_textures::{count_page_padded_memory, error_text, report_fmt};
use crate::nimain::helpers::{
    ni_new, ni_sized_delete, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
};
use engine_core::native_draw;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const TEXTURE_BASE_VTABLE: u32 = 0x010a_080c;
const TEXTURE_DATA_VTABLE: u32 = 0x010e_fb7c;
const CUBE_MAP_DATA_VTABLE: u32 = 0x010e_fc34;

const COPY_SURFACE: u32 = 0x00e6_8150;
const COPY_SOURCE_SURFACE: u32 = 0x00e6_83d0;

const NO_CUBE_FORMATS_MESSAGE: u32 = 0x010e_fd88;
const TEXTURE_NOT_FOUND_MESSAGE: u32 = 0x010e_d4dc;
const CREATE_CUBE_FAILED_MESSAGE: u32 = 0x010e_fcf0;
const SURFACE_LEVEL_FAILED_MESSAGE: u32 = 0x010e_fd38;

const RENDERER_GLOBAL: u32 = 0x011f_4748;
const DIRECT3D_GLOBAL: u32 = 0x0126_f0d8;
const DYNAMIC_TEXTURES_GLOBAL: u32 = 0x0126_f0d0;
const TEXTURE_BYTES_GLOBAL: u32 = 0x0126_f9bc;
const TEXTURE_PADDING_GLOBAL: u32 = 0x0126_f9c0;
const MIPMAP_FLAG_GLOBAL: u32 = 0x011f_4508;
const TEXTURE_LIST_HEAD_GLOBAL: u32 = 0x011f_4500;

const TEXTURE_DATA_SIZE: u32 = 0x6c;
const CUBE_MAP_DATA_SIZE: u32 = 0x88;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const CUBE_FORMAT_ENTRIES: u32 = 0x16;
const CUBE_FACE_COUNT: u32 = 6;
const DYNAMIC_USAGE: u32 = 0x200;
const CHANNEL_NONE: u32 = 0x13;
const CHANNEL_STRIDE: u32 = 0x0c;

const SLOT_DELETE: u32 = 0x00;
const SLOT_DESTROY_REF: u32 = 0x04;
const SLOT_CONVERTER_READ: u32 = 0x0c;
const SLOT_CONVERTER_CAN_CONVERT: u32 = 0x10;
const SLOT_CONVERTER_CONVERT: u32 = 0x14;
const SLOT_CHECK_DEVICE_FORMAT: u32 = 0x28;
const SLOT_RENDER_STATE_PURGE_TEXTURE: u32 = 0xe4;

fn first_set(e: &Engine, table: u32, offsets: &[u32]) -> u32 {
    for &offset in offsets {
        let value = e.mem.u32(table.wrapping_add(offset));
        if value != 0 {
            return value;
        }
    }
    0
}

fn accepted(e: &mut Engine, converter: u32, format: u32, table: u32, offset: u32) -> Option<u32> {
    let candidate = e.mem.u32(table.wrapping_add(offset));
    if candidate != 0
        && e.vcall(
            converter,
            SLOT_CONVERTER_CAN_CONVERT,
            &args![format, candidate],
        )
        .bool()
    {
        Some(candidate)
    } else {
        None
    }
}

fn first_accepted(
    e: &mut Engine,
    converter: u32,
    format: u32,
    table: u32,
    offsets: &[u32],
) -> Option<u32> {
    for &offset in offsets {
        if let Some(found) = accepted(e, converter, format, table, offset) {
            return Some(found);
        }
    }
    None
}

fn image_converter(e: &mut Engine) -> u32 {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_6640,
        crate::nimain::image_converter::get_image_converter(e)
    )
    .addr()
}

fn replacement_pixel_data(e: &mut Engine, texture: u32, code: u32) -> u32 {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_2a10,
        crate::nimain::texture::request_color_texture(e, texture, code);
        words texture, code;
        unused 1u32
    )
}

fn release_texture_data_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let texture = e.mem.u32(base.wrapping_add(0x64));
    e.mem.set_u32(base, TEXTURE_DATA_VTABLE);
    if texture != 0 {
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let holder = e.mem.u32(renderer.wrapping_add(0x8b8));
        e.vcall(holder, SLOT_RENDER_STATE_PURGE_TEXTURE, &args![texture]);
        let texture = e.mem.u32(base.wrapping_add(0x64));
        native_draw::release(e, texture);
        e.mem.set_u32(base.wrapping_add(0x64), 0);
    }
    e.mem.set_u32(base, TEXTURE_BASE_VTABLE);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, this.cast())
    );
}

fn copy_cube_face_levels(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    face: u32,
    copy_fn: u32,
    seed_out: bool,
) {
    let base = this.addr();
    let texture = e.mem.u32(base.wrapping_add(0x64));
    let mut level = 0u32;
    if e.mem.u32(base.wrapping_add(0x68)) <= level {
        return;
    }
    e.with_stack(4, |e, out| {
        let out = out.addr();
        if seed_out {
            e.mem.set_u32(out, face);
        }
        loop {
            let result = native_draw::cube_surface(e, texture, face, level, out).i32();
            if result < 0 {
                let text = error_text(e, u32::from_ne_bytes(result.to_ne_bytes()));
                typed_call!(
                    crate::crt::FAMILY,
                    0x00a2_9680,
                    crate::crt::ni_alloc::empty(e);
                    words SURFACE_LEVEL_FAILED_MESSAGE, level, text
                );
                return;
            }
            let surface = e.mem.u32(out);
            e.call(copy_fn, &args![source, level, surface, face]);
            let surface = e.mem.u32(out);
            native_draw::release(e, surface);
            level = level.wrapping_add(1);
            if level >= e.mem.u32(base.wrapping_add(0x68)) {
                return;
            }
        }
    });
}

fn square_power_of_two(e: &Engine, width_at: u32, height_at: u32) -> bool {
    let width = e.mem.u32(e.mem.u32(width_at));
    let height = e.mem.u32(e.mem.u32(height_at));
    width == height && width != 0 && width & width.wrapping_sub(1) == 0
}

fn touch_and_release_ref(e: &mut Engine, object: u32) {
    let count = object.wrapping_add(4);
    e.call(INTERLOCKED_INCREMENT, &args![count]);
    if e.call(INTERLOCKED_DECREMENT, &args![count]).u32() == 0 {
        e.vcall(object, SLOT_DESTROY_REF, &args![]);
    }
}

// Typed from 00e89ed0
pub fn pick_pixel_format(e: &mut Engine, request: Ptr, table: Ptr) -> u32 {
    let mut kind = e.mem.u32(request.addr());
    let mut choice = e.mem.i32(request.addr().wrapping_add(4));
    if kind == 6 {
        kind = 2;
    }
    if choice == 3 {
        choice = 0;
    }
    let t = table.addr();
    let kind_0_or_5 = kind == 0 || kind == 5;
    if kind_0_or_5 && choice == 0 {
        let value = e.mem.u32(t.wrapping_add(0x18));
        if value != 0 {
            return value;
        }
    } else if kind_0_or_5 && (choice == 1 || choice == 2) {
        let value = e.mem.u32(t.wrapping_add(0x1c));
        if value != 0 {
            return value;
        }
    }
    let by_choice = |e: &Engine, choice: i32| match choice {
        0 => first_set(e, t, &[0x4, 0x0, 0x8, 0x14, 0xc, 0x10]),
        1 => first_set(e, t, &[0xc, 0x10, 0x14]),
        2 => first_set(e, t, &[0x10, 0x14]),
        _ => 0,
    };
    let kind_2 = |e: &Engine, choice: i32| match choice {
        0 => first_set(e, t, &[0x8, 0x14, 0x4, 0x0, 0xc, 0x10]),
        1 => first_set(e, t, &[0x14, 0xc, 0x10]),
        2 => first_set(e, t, &[0x14, 0x10]),
        _ => 0,
    };
    match kind {
        0 | 3 | 5 => {
            if choice >= 0 {
                if choice <= 1 {
                    let value = e.mem.u32(t.wrapping_add(0x20));
                    if value != 0 {
                        return value;
                    }
                } else if choice == 2 {
                    let value = e.mem.u32(t.wrapping_add(0x24));
                    if value != 0 {
                        return value;
                    }
                }
            }
            by_choice(e, choice)
        }
        1 => by_choice(e, choice),
        2 => kind_2(e, choice),
        4 => {
            let value = e.mem.u32(t.wrapping_add(0x34));
            if value != 0 {
                return value;
            }
            let value = if choice == 0 {
                first_set(e, t, &[0x2c, 0x30])
            } else {
                first_set(e, t, &[0x30, 0x2c])
            };
            if value != 0 {
                return value;
            }
            kind_2(e, choice)
        }
        7 => {
            if choice == 0 {
                let value = e.mem.u32(t.wrapping_add(0x38));
                if value != 0 {
                    return value;
                }
                by_choice(e, 0)
            } else {
                let value = e.mem.u32(t.wrapping_add(0x3c));
                if value != 0 {
                    return value;
                }
                by_choice(e, 1)
            }
        }
        8 => first_set(e, t, &[0x40, 0x4c, 0x44, 0x50, 0x48, 0x54]),
        9 => first_set(e, t, &[0x4c, 0x50, 0x54, 0x40, 0x44, 0x48]),
        10 => first_set(e, t, &[0x44, 0x50, 0x48, 0x54]),
        11 => first_set(e, t, &[0x50, 0x54, 0x44, 0x48]),
        12 | 13 => first_set(e, t, &[0x48, 0x54]),
        14 => first_set(e, t, &[0x54, 0x48]),
        _ => 0,
    }
}

// Typed from 00e8a120
pub fn texture_data_read_d3d_desc(e: &mut Engine, this: Ptr, texture: u32) -> bool {
    let base = this.addr();
    let levels = native_draw::level_count(e, texture).u32();
    e.mem.set_u32(base.wrapping_add(0x68), levels);
    let kind = native_draw::texture_type(e, texture).u32();
    let (width_at, height_at) = match kind {
        3 | 5 => (0x18u32, 0x1cu32),
        4 => (0x10, 0x14),
        _ => return true,
    };
    e.with_stack(0x20, |e, desc| {
        let desc = desc.addr();
        if native_draw::level_desc(e, texture, 0, desc).i32() < 0 {
            return false;
        }
        let width = e.mem.u32(desc + width_at);
        let height = e.mem.u32(desc + height_at);
        e.mem.set_u32(base.wrapping_add(0xc), width);
        e.mem.set_u32(base.wrapping_add(0x10), height);
        let format = e.mem.u32(desc);
        if format == 0x28 || format == 0x29 {
            return false;
        }
        typed_call!(
            super::FAMILY,
            0x00e7_c1e0,
            super::d3d_system_desc::init_pixel_format_from_d3d(
                e,
                format,
                Ptr::new(base.wrapping_add(0x14)),
            )
        );
        true
    })
}

// Typed from 00e8a1f0
pub fn pixel_format_get_channel(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    out_type: Ptr,
    out_word: Ptr,
    out_bits: Ptr,
    out_signed: Ptr,
) -> bool {
    let channel = this.addr().wrapping_add(index.wrapping_mul(CHANNEL_STRIDE));
    let signed = e.mem.u8(channel.wrapping_add(0x1d));
    e.mem.set_u8(out_signed.addr(), signed);
    let bits = e.mem.u8(channel.wrapping_add(0x1c));
    e.mem.set_u8(out_bits.addr(), bits);
    let word = e.mem.u32(channel.wrapping_add(0x18));
    e.mem.set_u32(out_word.addr(), word);
    let kind = e.mem.u32(channel.wrapping_add(0x14));
    e.mem.set_u32(out_type.addr(), kind);
    kind != CHANNEL_NONE
}

// Typed from 00e8a240
pub fn pixel_format_channel_count(e: &mut Engine, this: Ptr) -> u32 {
    let mut index = 0u32;
    let mut channel = this.addr().wrapping_add(0x14);
    loop {
        if e.mem.u32(channel) == CHANNEL_NONE {
            return index;
        }
        index += 1;
        channel = channel.wrapping_add(CHANNEL_STRIDE);
        if index >= 4 {
            return 4;
        }
    }
}

// Typed from 00e8a260
pub fn texture_data_construct(e: &mut Engine, this: Ptr, texture: u32, renderer: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, this.cast())
    );
    e.mem.set_u32(base, TEXTURE_BASE_VTABLE);
    e.mem.set_u32(base.wrapping_add(8), texture);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_cca0,
        crate::nimain::pixel_format::default(e, Ptr::new(base.wrapping_add(0x14)).cast())
    );
    e.mem.set_u8(base.wrapping_add(0x58), 0xff);
    e.mem.set_u8(base.wrapping_add(0x59), 0xff);
    e.mem.set_u8(base.wrapping_add(0x5a), 0xff);
    e.mem.set_u8(base.wrapping_add(0x5b), 0);
    e.mem.set_u32(base.wrapping_add(0x64), 0);
    e.mem.set_u32(base.wrapping_add(0x68), 0);
    e.mem.set_u32(base, TEXTURE_DATA_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x60), renderer);
    this
}

// Typed from 00e8a2b0
pub fn texture_data_destruct(e: &mut Engine, this: Ptr) {
    release_texture_data_body(e, this);
}

// Typed from 00e8a300
pub fn find_closest_pixel_format(
    e: &mut Engine,
    _unused_this: Ptr,
    format: Ptr,
    prefs: Ptr,
    table: Ptr,
) -> u32 {
    let format = format.addr();
    let prefs = prefs.addr();
    let table = table.addr();
    let source_type = e.mem.u32(format.wrapping_add(4));
    let converter = image_converter(e);
    if e.mem.u32(format.wrapping_add(8)) != 0 {
        return 0;
    }
    let kind = e.mem.u32(prefs);
    if kind == 4 {
        let order: &[u32] = if source_type == 9 || source_type == 1 {
            &[0x34, 0x30, 0x2c]
        } else {
            &[0x2c, 0x34, 0x30]
        };
        return first_accepted(e, converter, format, table, order).unwrap_or(0);
    }
    if source_type > 0xe {
        return 0;
    }
    match source_type {
        0 | 2 => {
            if kind == 3 {
                let order = [0x20, 0x24, 0x28];
                if let Some(found) = first_accepted(e, converter, format, table, &order) {
                    return found;
                }
            }
            let order: &[u32] = if e.mem.u32(prefs) == 1 {
                &[0x4, 0x0, 0x8, 0x14, 0xc, 0x10]
            } else {
                &[0x8, 0x14, 0x4, 0x0, 0xc, 0x10]
            };
            return first_accepted(e, converter, format, table, order).unwrap_or(0);
        }
        4..=6 => {
            if kind != 1 && kind != 2 {
                let offset = match source_type {
                    4 => 0x20,
                    5 => 0x24,
                    _ => 0x28,
                };
                if let Some(found) = accepted(e, converter, format, table, offset) {
                    return found;
                }
            }
        }
        8 => {
            let order = [0x2c, 0x34, 0x30];
            return first_accepted(e, converter, format, table, &order).unwrap_or(0);
        }
        9 => {
            let order = [0x30, 0x34, 0x2c];
            return first_accepted(e, converter, format, table, &order).unwrap_or(0);
        }
        11 => {
            let offset = if e.mem.u32(prefs.wrapping_add(4)) == 2 {
                0x3c
            } else {
                0x38
            };
            if let Some(found) = accepted(e, converter, format, table, offset) {
                return found;
            }
        }
        7 | 10 => return 0,
        _ => {}
    }

    let (valid, channel_word, bits) = e.with_stack(16, |e, slots| {
        let slots = slots.addr();
        e.mem.set_u32(slots, CHANNEL_NONE);
        e.mem.set_u32(slots + 4, 5);
        e.mem.set_u8(slots + 8, 0);
        let valid = typed_call!(
            super::FAMILY,
            0x00e8_a1f0,
            pixel_format_get_channel(
                e,
                Ptr::new(format),
                0,
                Ptr::new(slots),
                Ptr::new(slots + 4),
                Ptr::new(slots + 8),
                Ptr::new(slots + 12),
            )
        );
        (valid, e.mem.u32(slots + 4), e.mem.u8(slots + 8))
    });
    if valid && (channel_word == 2 || channel_word == 1) {
        let count = typed_call!(
            super::FAMILY,
            0x00e8_a240,
            pixel_format_channel_count(e, Ptr::new(format))
        );
        if bits == 0x10 {
            if count < 2 {
                if let Some(found) = first_accepted(e, converter, format, table, &[0x40, 0x4c]) {
                    return found;
                }
            }
            if count < 3 {
                if let Some(found) = first_accepted(e, converter, format, table, &[0x44, 0x50]) {
                    return found;
                }
            }
            if let Some(found) = first_accepted(e, converter, format, table, &[0x48, 0x54]) {
                return found;
            }
        } else if bits == 0x20 {
            for (offset, below) in [
                (0x4c, 2),
                (0x50, 3),
                (0x54, u32::MAX),
                (0x40, 2),
                (0x44, 3),
                (0x48, u32::MAX),
            ] {
                if below == u32::MAX || count < below {
                    if let Some(found) = accepted(e, converter, format, table, offset) {
                        return found;
                    }
                }
            }
        }
    }

    if e.mem.u32(prefs) == 3 {
        let order: &[u32] = if e.mem.u32(prefs.wrapping_add(4)) == 1 {
            &[0x20, 0x24, 0x28]
        } else {
            &[0x24, 0x28, 0x20]
        };
        if let Some(found) = first_accepted(e, converter, format, table, order) {
            return found;
        }
    }
    if e.mem.u32(prefs) == 1 {
        let order: &[u32] = if e.mem.u32(prefs.wrapping_add(4)) == 1 {
            &[0xc, 0x10, 0x14]
        } else {
            &[0x10, 0x14, 0xc]
        };
        return first_accepted(e, converter, format, table, order).unwrap_or(0);
    }
    if let Some(found) = accepted(e, converter, format, table, 0x14) {
        return found;
    }
    let order: &[u32] = if e.mem.u32(prefs.wrapping_add(4)) == 1 {
        &[0xc, 0x10]
    } else {
        &[0x10, 0xc]
    };
    first_accepted(e, converter, format, table, order).unwrap_or(0)
}

// Typed from 00e8a9b0
pub fn clean_up_all_texture_data(e: &mut Engine, _unused_1: u32) {
    let mut texture = e.mem.u32(TEXTURE_LIST_HEAD_GLOBAL);
    while texture != 0 {
        let data = e.mem.u32(texture.wrapping_add(0x24));
        if data != 0 {
            e.mem.set_u32(texture.wrapping_add(0x24), 0);
            e.vcall(data, SLOT_DELETE, &args![1u32]);
        }
        texture = e.mem.u32(texture.wrapping_add(0x2c));
    }
}

// Typed from 00e8a9e0
pub fn texture_data_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    release_texture_data_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TEXTURE_DATA_SIZE);
    }
    this
}

// Typed from 00e8aa40
pub fn cube_map_data_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), CUBE_MAP_DATA_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e6_8830,
        crate::dispatch::components::ni_dx9_source_texture_data_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), CUBE_MAP_DATA_SIZE);
    }
    this
}

// Typed from 00e8aa70
pub fn cube_map_data_create_d3d_texture(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let format = e.mem.u32(base.wrapping_add(0x20));
    let renderer = e.mem.u32(base.wrapping_add(0x60));
    let device = e.mem.u32(renderer.wrapping_add(0x288));
    let dynamic = e.mem.u8(DYNAMIC_TEXTURES_GLOBAL);
    let pool = u32::from(dynamic == 0);
    let usage = if dynamic != 0 { DYNAMIC_USAGE } else { 0 };
    let levels = e.mem.u32(base.wrapping_add(0x68));
    let edge = e.mem.u32(base.wrapping_add(0xc));
    let (result, texture) = e.with_stack(4, |e, out| {
        let new = native_draw::NewTexture {
            cube: true,
            width: edge,
            height: edge,
            levels,
            usage,
            format,
            pool,
            shared: 0,
        };
        let result = native_draw::make_texture(e, device, new, out.addr()).i32();
        (result, e.mem.u32(out.addr()))
    });
    if result < 0 {
        let text = error_text(e, u32::from_ne_bytes(result.to_ne_bytes()));
        report_fmt(e, CREATE_CUBE_FAILED_MESSAGE, text);
        return false;
    }
    e.mem.set_u32(base.wrapping_add(0x64), texture);
    true
}

// Typed from 00e8aaf0
pub fn cube_map_data_copy_face_from_pixel_data(e: &mut Engine, this: Ptr, source: u32, face: u32) {
    copy_cube_face_levels(e, this, source, face, COPY_SURFACE, false);
}

// Typed from 00e8ab70
pub fn cube_map_data_copy_face_from_source(e: &mut Engine, this: Ptr, source: u32, face: u32) {
    copy_cube_face_levels(e, this, source, face, COPY_SOURCE_SURFACE, true);
}

// Typed from 00e8abf0
pub fn cube_map_data_create(e: &mut Engine, texture: Ptr, renderer: Ptr) -> Ptr {
    let texture = texture.addr();
    let renderer = renderer.addr();
    let formats = renderer.wrapping_add(0x7b0);
    let mut index = 0u32;
    loop {
        if e.mem.u32(formats.wrapping_add(index * 4)) != 0 {
            break;
        }
        if e.mem.u32(formats.wrapping_add(index * 4 + 4)) != 0 {
            index += 1;
            break;
        }
        index += 2;
        if index >= CUBE_FORMAT_ENTRIES {
            break;
        }
    }
    if index == CUBE_FORMAT_ENTRIES {
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e);
            words NO_CUBE_FORMATS_MESSAGE
        );
        return Ptr::NULL;
    }

    let object = ni_new(e, CUBE_MAP_DATA_SIZE);
    if object != 0 {
        let _: Ptr = typed_call!(
            crate::dispatch::FAMILY,
            0x00e6_87a0,
            crate::dispatch::lifecycle::ni_dx9_source_texture_data_construct(
                e,
                Ptr::new(object),
                Ptr::new(texture),
                Ptr::new(renderer),
            )
        );
        e.mem.set_u32(object, CUBE_MAP_DATA_VTABLE);
        e.mem.set_u32(object.wrapping_add(0x84), 0);
    }
    let failed_at = object.wrapping_add(0x6c);
    let prefs = texture.wrapping_add(0x18);
    let cube = e.mem.u32(texture.wrapping_add(0x38));
    let mut data = 0u32;
    if cube == 0 {
        data = e.mem.u32(texture.wrapping_add(0x3c));
        if data == 0 {
            let name = e.mem.u32(texture.wrapping_add(0x34));
            if name != 0 {
                let converter = image_converter(e);
                data = e
                    .vcall(converter, SLOT_CONVERTER_READ, &args![name, 0u32, 0u32])
                    .u32();
            } else {
                data = replacement_pixel_data(e, texture, 0x8000_0008);
                e.mem.set_u8(failed_at, 1);
            }
        }
    }
    let mut chosen = 0u32;
    let replace = |e: &mut Engine, code: u32| -> u32 {
        let replacement = replacement_pixel_data(e, texture, code);
        e.mem.set_u8(failed_at, 1);
        replacement
    };
    if cube == 0 {
        if data == 0 {
            data = replacement_pixel_data(e, texture, 0x8000_0008);
            e.mem.set_u8(failed_at, 1);
            let name = e.mem.u32(texture.wrapping_add(0x34));
            report_fmt(e, TEXTURE_NOT_FOUND_MESSAGE, name);
        } else {
            let source_format = data.wrapping_add(8);
            if square_power_of_two(e, data.wrapping_add(0x54), data.wrapping_add(0x58)) {
                chosen = typed_call!(
                    super::FAMILY,
                    0x00e8_a300,
                    find_closest_pixel_format(
                        e,
                        Ptr::new(object),
                        Ptr::new(source_format),
                        Ptr::new(prefs),
                        Ptr::new(formats),
                    )
                );
                let kind = e.mem.u32(source_format.wrapping_add(4));
                if chosen == 0 || kind == 2 || kind == 3 {
                    data = replace(e, 0x8000_0007);
                }
            } else {
                data = replace(e, 0x8000_0009);
            }
        }
    } else {
        let source_format = cube.wrapping_add(0x14);
        let mut code = 0u32;
        if square_power_of_two(e, cube.wrapping_add(0x64), cube.wrapping_add(0x68)) {
            chosen = typed_call!(
                super::FAMILY,
                0x00e8_a300,
                find_closest_pixel_format(
                    e,
                    Ptr::new(object),
                    Ptr::new(source_format),
                    Ptr::new(prefs),
                    Ptr::new(formats),
                )
            );
            if chosen == 0 {
                code = 0x8000_0007;
            }
        } else {
            code = 0x8000_0009;
        }
        if code != 0 {
            data = replace(e, code);
        }
        if e.mem.u8(failed_at) == 0 {
            let d3d_format = typed_call!(
                super::FAMILY,
                0x00e7_bd20,
                super::d3d_system_desc::d3d_format_from_pixel_format(e, Ptr::new(source_format))
            );
            if d3d_format == 0 {
                data = replace(e, 0x8000_0007);
            } else {
                let renderer_singleton = e.mem.u32(RENDERER_GLOBAL);
                let adapter_format = e.mem.u32(renderer_singleton.wrapping_add(0x5d0));
                let device_type = e.mem.u32(renderer_singleton.wrapping_add(0x5c8));
                let adapter = e.mem.u32(renderer_singleton.wrapping_add(0x5c4));
                let direct3d = e.mem.u32(DIRECT3D_GLOBAL);
                let result = e
                    .vcall(
                        direct3d,
                        SLOT_CHECK_DEVICE_FORMAT,
                        &args![adapter, device_type, adapter_format, 0u32, 3u32, d3d_format],
                    )
                    .i32();
                if result >= 0 {
                    e.mem.set_u32(cube.wrapping_add(0x20), d3d_format);
                } else {
                    data = replace(e, 0x8000_0007);
                }
            }
        }
    }

    let failed = e.mem.u8(failed_at) != 0;
    let converted;
    if failed {
        let index = e.mem.u32(renderer.wrapping_add(0x880));
        chosen = e.mem.u32(formats.wrapping_add(index.wrapping_mul(4)));
        converted = data;
    } else if cube != 0 {
        for word in 0..PIXEL_FORMAT_WORDS {
            let value = e.mem.u32(cube.wrapping_add(0x14 + word * 4));
            e.mem.set_u32(object.wrapping_add(0x14 + word * 4), value);
        }
        let width = e.mem.u32(e.mem.u32(cube.wrapping_add(0x64)));
        e.mem.set_u32(object.wrapping_add(0xc), width);
        let height = e.mem.u32(e.mem.u32(cube.wrapping_add(0x68)));
        e.mem.set_u32(object.wrapping_add(0x10), height);
        let levels = if e.mem.u8(renderer.wrapping_add(0x6f4)) != 0 {
            e.mem.u32(cube.wrapping_add(0x74))
        } else {
            1
        };
        e.mem.set_u32(object.wrapping_add(0x68), levels);
        e.mem.set_u32(object.wrapping_add(0x60), renderer);
        e.mem
            .set_u8(object.wrapping_add(0x6d), u8::from(levels != 1));
        e.mem.set_u8(failed_at, 0);
        let mipmap = e.mem.u32(cube.wrapping_add(0x90));
        let _: bool = typed_call!(
            crate::dispatch::FAMILY,
            0x00e6_8760,
            crate::dispatch::components::test_pointer_assign(e, Ptr::new(object), Ptr::new(mipmap))
        );
        let level_sizes = e.mem.u32(cube.wrapping_add(0x6c));
        let level = e.mem.u32(cube.wrapping_add(0x74));
        let size = e
            .mem
            .u32(level_sizes.wrapping_add(level.wrapping_mul(4)))
            .wrapping_mul(e.mem.u32(cube.wrapping_add(0x7c)));
        e.mem.set_u32(object.wrapping_add(0x70), size);
        let created = typed_call!(
            super::FAMILY,
            0x00e8_aa70,
            cube_map_data_create_d3d_texture(e, Ptr::new(object))
        );
        if created && e.mem.u32(object.wrapping_add(0x64)) != 0 {
            let size = e.mem.u32(object.wrapping_add(0x70));
            count_page_padded_memory(e, TEXTURE_BYTES_GLOBAL, TEXTURE_PADDING_GLOBAL, size);
            for face in 0..CUBE_FACE_COUNT {
                typed_call!(
                    super::FAMILY,
                    0x00e8_ab70,
                    cube_map_data_copy_face_from_source(e, Ptr::new(object), cube, face)
                );
            }
            let owner = e.mem.u32(object.wrapping_add(8));
            e.mem.set_u32(owner.wrapping_add(0x24), object);
            return Ptr::new(object);
        }
        e.vcall(object, SLOT_DELETE, &args![1u32]);
        return Ptr::NULL;
    } else {
        let converter = image_converter(e);
        let flag = u32::from(e.mem.u8(object.wrapping_add(0x6d)));
        converted = e
            .vcall(
                converter,
                SLOT_CONVERTER_CONVERT,
                &args![data, chosen, data, flag],
            )
            .u32();
    }

    let converted = if converted == 0 {
        let replacement = replacement_pixel_data(e, texture, 0x8000_0007);
        let index = e.mem.u32(renderer.wrapping_add(0x880));
        chosen = e.mem.u32(formats.wrapping_add(index.wrapping_mul(4)));
        replacement
    } else {
        converted
    };
    let failed = e.mem.u8(failed_at) != 0;
    let mipmaps = e.mem.u32(data.wrapping_add(0x68));
    e.mem.set_u32(object.wrapping_add(0x84), mipmaps);
    for word in 0..PIXEL_FORMAT_WORDS {
        let value = e.mem.u32(chosen.wrapping_add(word * 4));
        e.mem.set_u32(object.wrapping_add(0x14 + word * 4), value);
    }
    let width = e.mem.u32(e.mem.u32(converted.wrapping_add(0x54)));
    e.mem.set_u32(object.wrapping_add(0x10), width);
    e.mem.set_u32(object.wrapping_add(0xc), width);
    let filter = e.mem.u32(prefs.wrapping_add(8));
    let renderer_mipmaps = e.mem.u8(renderer.wrapping_add(0x6f4)) != 0;
    let mipmapped = (!failed && filter == 1)
        || (filter == 2 && e.mem.u8(MIPMAP_FLAG_GLOBAL) != 0 && renderer_mipmaps);
    e.mem.set_u8(object.wrapping_add(0x6d), u8::from(mipmapped));
    let levels = if renderer_mipmaps {
        e.mem.u32(converted.wrapping_add(0x60))
    } else {
        1
    };
    e.mem.set_u32(object.wrapping_add(0x68), levels);
    let created = typed_call!(
        super::FAMILY,
        0x00e8_aa70,
        cube_map_data_create_d3d_texture(e, Ptr::new(object))
    );
    if created
        && e.mem.u32(object.wrapping_add(0x64)) != 0
        && e.mem.u32(converted.wrapping_add(0x6c)) == CUBE_FACE_COUNT
    {
        for face in 0..CUBE_FACE_COUNT {
            typed_call!(
                super::FAMILY,
                0x00e8_aaf0,
                cube_map_data_copy_face_from_pixel_data(e, Ptr::new(object), converted, face)
            );
        }
        let mipmap = e.mem.u32(data.wrapping_add(0x4c));
        let _: bool = typed_call!(
            crate::dispatch::FAMILY,
            0x00e6_8760,
            crate::dispatch::components::test_pointer_assign(e, Ptr::new(object), Ptr::new(mipmap))
        );
        let level_sizes = e.mem.u32(converted.wrapping_add(0x5c));
        let level = e.mem.u32(converted.wrapping_add(0x60));
        let size = e
            .mem
            .u32(level_sizes.wrapping_add(level.wrapping_mul(4)))
            .wrapping_mul(e.mem.u32(converted.wrapping_add(0x6c)));
        e.mem.set_u32(object.wrapping_add(0x70), size);
        count_page_padded_memory(e, TEXTURE_BYTES_GLOBAL, TEXTURE_PADDING_GLOBAL, size);
        touch_and_release_ref(e, converted);
        let owner = e.mem.u32(object.wrapping_add(8));
        e.mem.set_u32(owner.wrapping_add(0x24), object);
        return Ptr::new(object);
    }
    e.vcall(object, SLOT_DELETE, &args![1u32]);
    Ptr::NULL
}

// Typed from 00e8b0c0
pub fn cube_map_data_refresh(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(0x6c)) != 0 {
        return;
    }
    let texture = e.mem.u32(base.wrapping_add(8));
    let data = e.mem.u32(texture.wrapping_add(0x3c));
    if data == 0 {
        return;
    }
    let mipmaps = e.mem.u32(data.wrapping_add(0x4c));
    let changed = typed_call!(
        crate::dispatch::FAMILY,
        0x00e6_8760,
        crate::dispatch::components::test_pointer_assign(e, this, Ptr::new(mipmaps))
    );
    if e.mem.u32(data.wrapping_add(0x68)) == e.mem.u32(base.wrapping_add(0x84)) && !changed {
        return;
    }
    let converter = image_converter(e);
    let flag = u32::from(e.mem.u8(base.wrapping_add(0x6d)));
    let converted = e
        .vcall(
            converter,
            SLOT_CONVERTER_CONVERT,
            &args![data, base.wrapping_add(0x14), data, flag],
        )
        .u32();
    let revision = e.mem.u32(data.wrapping_add(0x68));
    e.mem.set_u32(base.wrapping_add(0x84), revision);
    if e.mem.u32(base.wrapping_add(0x64)) != 0 {
        let mut face = 0u32;
        while face < e.mem.u32(converted.wrapping_add(0x6c)) {
            typed_call!(
                super::FAMILY,
                0x00e8_aaf0,
                cube_map_data_copy_face_from_pixel_data(e, this, converted, face)
            );
            face += 1;
        }
    }
    if converted != 0 {
        touch_and_release_ref(e, converted);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_9ed0, pick_pixel_format(Ptr, Ptr) -> u32),
        entry!(0x00e8_a120, texture_data_read_d3d_desc(Ptr, u32) -> bool),
        entry!(
            0x00e8_a1f0,
            pixel_format_get_channel(Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00e8_a240, pixel_format_channel_count(Ptr) -> u32),
        entry!(0x00e8_a260, texture_data_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00e8_a2b0, texture_data_destruct(Ptr)),
        entry!(
            0x00e8_a300,
            find_closest_pixel_format(Ptr, Ptr, Ptr, Ptr) -> u32
        ),
        entry!(0x00e8_a9b0, clean_up_all_texture_data(u32)),
        entry!(
            0x00e8_a9e0,
            texture_data_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e8_aa40,
            cube_map_data_deleting_destructor(Ptr, u8) -> Ptr
        ),
        entry!(0x00e8_aa70, cube_map_data_create_d3d_texture(Ptr) -> bool),
        entry!(
            0x00e8_aaf0,
            cube_map_data_copy_face_from_pixel_data(Ptr, u32, u32)
        ),
        entry!(
            0x00e8_ab70,
            cube_map_data_copy_face_from_source(Ptr, u32, u32)
        ),
        entry!(0x00e8_abf0, cube_map_data_create(Ptr, Ptr) -> Ptr),
        entry!(0x00e8_b0c0, cube_map_data_refresh(Ptr)),
    ]
}
