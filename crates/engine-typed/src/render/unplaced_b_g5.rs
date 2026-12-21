//! Native implementations of 20 DX9 source-texture data, renderer device/resource/draw,
//! texture-stage transform matrix, and stage-array lifecycle functions from `unplaced-b` Group B5.

use engine_core::native_draw::{self, read_first};
use engine_core::prelude::*;

// Overridable allocators (must stay `e.call`, never `typed_call!`).
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

// Non-native constructors / callbacks passed as function pointers.
const ELEMENT_CONSTRUCTOR_E7DC60: u32 = 0x00e7_dc60;
const ELEMENT_CONSTRUCTOR_E800F0: u32 = 0x00e8_00f0;

// Win32 import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// JIP MiniMap seam.
const JIP_RENDERER_RESET: u32 = 0x00e7_4c3c;

// Texture-data layout offsets (`NiDX9SourceTextureData`, 0x84 bytes).
const SOURCE_TEXTURE_DATA_VTABLE: u32 = 0x010e_d37c;
const TD_TEXTURE: u32 = 0x08;
const TD_WIDTH: u32 = 0x0c;
const TD_HEIGHT: u32 = 0x10;
const PIXEL_FORMAT: u32 = 0x14;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const BITS_PER_PIXEL: u32 = 0x15;
const TD_RENDERER: u32 = 0x60;
const TD_D3D_TEXTURE: u32 = 0x64;
const TD_LEVELS: u32 = 0x68;
const TD_REPLACEMENT: u32 = 0x6c;
const TD_MIPMAP: u32 = 0x6d;
const TD_FORMATTED_SIZE: u32 = 0x70;
const TD_PALETTE: u32 = 0x74;
const TD_LEVELS_SKIPPED: u32 = 0x78;
const TD_SOURCE_REV_ID: u32 = 0x7c;
const TD_PAL_REV_ID: u32 = 0x80;

const TEXTURE_RENDERER_DATA: u32 = 0x24;
const REF_COUNT: u32 = 0x4;
const DELETE_THIS_SLOT: u32 = 0x4;
const PALETTE_REVISION: u32 = 0x10;

// `NiPixelData` offsets.
const PIXEL_DATA_FORMAT: u32 = 0x08;
const PIXEL_DATA_FORMAT_KIND: u32 = 0x0c;
const PIXEL_DATA_PALETTE: u32 = 0x4c;
const PIXEL_DATA_PIXELS: u32 = 0x50;
const PIXEL_DATA_WIDTHS: u32 = 0x54;
const PIXEL_DATA_HEIGHTS: u32 = 0x58;
const PIXEL_DATA_OFFSETS: u32 = 0x5c;
const PIXEL_DATA_LEVELS: u32 = 0x60;
const PIXEL_DATA_STRIDE: u32 = 0x64;
const PIXEL_DATA_REVISION: u32 = 0x68;
const PIXEL_DATA_FACES: u32 = 0x6c;
const FORMAT_DXT1: i32 = 4;
const FORMAT_DXT5: i32 = 6;

// `NiPersistentSrcTextureRendererData` offsets.
const PERSISTENT_FORMAT_KIND: u32 = 0x18;
const PERSISTENT_PIXELS: u32 = 0x60;
const PERSISTENT_WIDTHS: u32 = 0x64;
const PERSISTENT_HEIGHTS: u32 = 0x68;
const PERSISTENT_OFFSETS: u32 = 0x6c;
const PERSISTENT_LEVELS: u32 = 0x74;
const PERSISTENT_STRIDE: u32 = 0x78;
const PERSISTENT_FACES: u32 = 0x7c;
const PERSISTENT_PALETTE: u32 = 0x90;

// `NiSourceTexture` offsets.
const SOURCE_FORMAT_PREFS: u32 = 0x18;
const SOURCE_MIPMAPPED: u32 = 0x20;
const SOURCE_PLATFORM_FILENAME: u32 = 0x34;
const SOURCE_PERSISTENT_DATA: u32 = 0x38;
const SOURCE_PIXEL_DATA: u32 = 0x3c;
const SOURCE_LOAD_DIRECT_HINT: u32 = 0x41;
const SOURCE_FILE: u32 = 0x44;
const NI_SOURCE_CUBE_MAP_RTTI: u32 = 0x011f_4454;
const RTTI_BASE: u32 = 0x4;

// Renderer offsets and vtable slots.
const RENDERER_DEVICE: u32 = 0x288;
const RENDERER_DEVICE_LOST: u32 = 0x6fc;
const RENDERER_FORMATS: u32 = 0x700;
const RENDERER_REPLACEMENT_FORMAT_INDEX: u32 = 0x880;
const RENDERER_RESOURCES: u32 = 0x888;
const RENDERER_RESOURCES_SECOND: u32 = 0x88c;
const RENDERER_OWN_PROPERTY_STATE: u32 = 0x8a8;
const RENDERER_BATCH_OBJECT: u32 = 0x8ac;
const RENDERER_BATCH_WORD: u32 = 0x8b0;
const RENDERER_RECREATE_LIST: u32 = 0x900;
const RENDERER_RECREATE_TAIL: u32 = 0x904;
const RENDERER_RECREATE_COUNT: u32 = 0x908;
const RENDERER_LOST_CALLBACKS: u32 = 0xaf8;
const RENDERER_LOST_CALLBACK_COUNT: u32 = 0xafe;
const RENDERER_LOST_CALLBACK_DATA: u32 = 0xb08;

const RENDERER_CAPS_SLOT: u32 = 0xa0;
const CAPS_NONPOW2: u32 = 0x8;
const CAPS_NONPOW2_CONDITIONAL: u32 = 0x4;
const INIT_FROM_D3D_TEXTURE_SLOT: u32 = 0xb0;
const SOURCE_AFTER_CREATE_SLOT: u32 = 0xa8;
const GET_RTTI_SLOT: u32 = 0x8;
const CONVERTER_READ_SLOT: u32 = 0x0c;
const CONVERTER_CONVERT_SLOT: u32 = 0x14;
const FILE_DELETE_SLOT: u32 = 0x0;
const FILE_GOOD_SLOT: u32 = 0x4;
const FILE_SIZE_SLOT: u32 = 0x1c;
const TEST_COOPERATIVE_LEVEL_SLOT: u32 = 0xc;
const DEVICE_SLOT_200: u32 = 0x200;
const D3D_CHECK_DEVICE_FORMAT: u32 = 0x28;

// Direct3D constants.
const D3DRTYPE_TEXTURE: u32 = 3;
const D3DRTYPE_VOLUMETEXTURE: u32 = 4;
const D3DRTYPE_CUBETEXTURE: u32 = 5;
const D3DFMT_A8P8: u32 = 0x28;
const D3DFMT_P8: u32 = 0x29;
const FOURCC_DXT1: u32 = 0x3154_5844;
const FOURCC_DXT2: u32 = 0x3254_5844;
const FOURCC_DXT3: u32 = 0x3354_5844;
const FOURCC_DXT4: u32 = 0x3454_5844;
const FOURCC_DXT5: u32 = 0x3554_5844;
const D3DUSAGE_DYNAMIC: u32 = 0x200;
const D3DERR_INVALIDCALL: u32 = 0x8876_086c;
const D3DERR_DEVICELOST: u32 = 0x8876_0868;
const D3DERR_DEVICENOTRESET: u32 = 0x8876_0869;
const D3DXIFF_DDS: u32 = 4;
const BUMP_FORMATS: [u32; 8] = [0x3c, 0x3f, 0x40, 0x6e, 0x75, 0x3d, 0x3e, 0x43];

// Globals and `.rdata` strings.
const SKIP_LEVELS: u32 = 0x0126_efc0;
const DDS_SKIP_LEVELS: u32 = 0x0126_efc4;
const DDS_MIN_LEVELS: u32 = 0x0126_efc8;
const DYNAMIC_TEXTURES: u32 = 0x0126_f0d0;
const DIRECT3D: u32 = 0x0126_f0d8;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const LOAD_DIRECT_TO_RENDERER: u32 = 0x011f_4509;
const MIPMAP_BY_DEFAULT: u32 = 0x011f_4508;
const CALL_AFTER_CREATE: u32 = 0x011f_4448;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const BUFFER_DATA_RTTI: u32 = 0x0126_f59c;
const POOL_LOCK: u32 = 0x011c_5f80;
const POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const POOL_FREE_LIST: u32 = 0x011c_5f58;
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const ZERO_TRANSLATION: u32 = 0x011f_426c;
const DEFAULT_PROPERTY: u32 = 0x011f_49ac;
const STAGE_RENDERER: u32 = 0x0126_f6c4;
const MATRIX_RESULT: u32 = 0x0126_f6d0;
const EMPTY_STRING: u32 = 0x0109_b220;

const CREATE_SURF_FAILED: u32 = 0x010e_d180;
const GET_DESC_FAILED: u32 = 0x010e_d218;
const GET_SURFACE_LEVEL_FAILED: u32 = 0x010e_d1c8;
const COPY_GET_SURFACE_LEVEL_FAILED: u32 = 0x010e_d438;
const CREATE_SURF_PERSISTENT_FAILED: u32 = 0x010e_d260;
const PERSISTENT_GET_DESC_FAILED: u32 = 0x010e_d328;
const PERSISTENT_LOCK_FAILED: u32 = 0x010e_d2d0;
const PERSISTENT_GET_SURFACE_LEVEL_FAILED: u32 = 0x010e_d488;
const TEXTURE_NOT_FOUND: u32 = 0x010e_d4dc;
const CALLBACK_FAILED_MESSAGE: u32 = 0x010e_e468;
const EXTENSION_BMP: u32 = 0x0107_f794;
const EXTENSION_TGA: u32 = 0x0109_f4a4;
const EXTENSION_DDS: u32 = 0x0101_aa24;

const STAGE_ELEMENT_SIZE: u32 = 0x68;

fn is_power_of_two(value: u32) -> bool {
    value != 0 && (value & value.wrapping_sub(1)) == 0
}

fn release_ref(e: &mut Engine, object: u32) {
    if object != 0 {
        let count = e
            .call(
                INTERLOCKED_DECREMENT,
                &args![object.wrapping_add(REF_COUNT)],
            )
            .u32();
        if count == 0 {
            e.vcall(object, DELETE_THIS_SLOT, &args![]);
        }
    }
}

fn print_error_0(e: &mut Engine, format: u32, result: u32) {
    let text = typed_call!(
        crate::shader::FAMILY,
        0x00e8_9d50,
        crate::shader::d3d_fragment_shader::xenon_error_string(e, result)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e);
        words format, text
    );
}

fn print_error_1(e: &mut Engine, format: u32, extra: u32, result: u32) {
    let text = typed_call!(
        crate::shader::FAMILY,
        0x00e8_9d50,
        crate::shader::d3d_fragment_shader::xenon_error_string(e, result)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e);
        words format, extra, text
    );
}

fn copy_pixel_format(e: &mut Engine, this: u32, from: u32) {
    for i in 0..PIXEL_FORMAT_WORDS {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem
            .set_u32(this.wrapping_add(PIXEL_FORMAT).wrapping_add(4 * i), word);
    }
}

fn dds_drop_levels(
    e: &mut Engine,
    buffer: &mut u32,
    size: u32,
    info: u32,
    skip: u32,
    minimum: u32,
    divisor: u32,
) -> u32 {
    let levels = e.mem.u32(buffer.wrapping_add(0x1c));
    let mut data = buffer.wrapping_add(0x80);
    let mut keep = levels.wrapping_sub(skip);
    if keep <= minimum {
        keep = minimum;
    }
    if levels <= skip {
        keep = levels;
        if levels >= minimum {
            keep = minimum;
        }
    }
    let mut remaining = levels;
    let mut bytes = size;
    let mut width = e.mem.u32(info);
    if keep < levels {
        let mut count = levels - keep;
        loop {
            let blocks_wide = if width >> 2 >= 1 { width >> 2 } else { 1 };
            let height = e.mem.u32(info.wrapping_add(4));
            let blocks_high = if height >> 2 >= 1 { height >> 2 } else { 1 };
            let level_bytes = (blocks_high.wrapping_mul(blocks_wide) << 4) / divisor;
            data = data.wrapping_add(level_bytes);
            bytes = bytes.wrapping_sub(level_bytes);
            width = if width >> 1 >= 1 { width >> 1 } else { 1 };
            let half = height >> 1;
            e.mem
                .set_u32(info.wrapping_add(4), if half >= 1 { half } else { 1 });
            remaining = remaining.wrapping_sub(1);
            count -= 1;
            if count == 0 {
                break;
            }
        }
        e.mem.set_u32(info, width);
    }
    if remaining != e.mem.u32(buffer.wrapping_add(0x1c)) {
        let fresh = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
            .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, fresh, *buffer, 0x80)
        );
        let width = e.mem.u32(info);
        let height = e.mem.u32(info.wrapping_add(4));
        e.mem.set_u32(fresh.wrapping_add(0x10), width);
        e.mem.set_u32(fresh.wrapping_add(0xc), height);
        e.mem.set_u32(fresh.wrapping_add(0x1c), remaining);
        e.mem
            .set_u32(fresh.wrapping_add(0x14), height.wrapping_mul(width));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, fresh.wrapping_add(0x80), data, bytes.wrapping_sub(0x80))
        );
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, *buffer]);
        *buffer = fresh;
    }
    size
}

fn face_check_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NV_FACE_CHECK").is_some())
}

fn face_check_name(e: &Engine, texture: u32, data: u32) {
    if !face_check_enabled() || data == 0 {
        return;
    }
    let d3d = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    if d3d == 0 {
        return;
    }
    let file = e.mem.u32(texture.wrapping_add(SOURCE_PLATFORM_FILENAME));
    let name = if file != 0 {
        String::from_utf8_lossy(&e.mem.cstr(file)).into_owned()
    } else if e.mem.u32(texture.wrapping_add(SOURCE_PIXEL_DATA)) != 0 {
        format!("(pixel data of {texture:#x})")
    } else {
        format!("(texture {texture:#x})")
    };
    engine_core::units::platform::FACE_CHECK_NAMES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(d3d, name);
}

fn pop_recreate_head(e: &mut Engine, this: u32) -> u32 {
    let node = e.mem.u32(this.wrapping_add(RENDERER_RECREATE_LIST));
    let next = e.mem.u32(node);
    e.mem
        .set_u32(this.wrapping_add(RENDERER_RECREATE_LIST), next);
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(4), 0);
    } else {
        e.mem.set_u32(this.wrapping_add(RENDERER_RECREATE_TAIL), 0);
    }
    node
}

fn array_bytes(count: u32) -> u32 {
    count
        .checked_mul(STAGE_ELEMENT_SIZE)
        .unwrap_or(u32::MAX)
        .checked_add(4)
        .unwrap_or(u32::MAX)
}

#[inline]
fn m_load(e: &Engine, matrix: Ptr, offset: u32) -> f64 {
    x87_load32(e.mem.u32(matrix.addr().wrapping_add(offset)))
}

#[inline]
fn m_m32(e: &Engine, matrix: Ptr, offset: u32) -> f64 {
    x87_m32(e.mem.u32(matrix.addr().wrapping_add(offset)))
}

#[inline]
fn g_load(e: &Engine, address: u32) -> f64 {
    x87_load32(e.global::<u32>(address))
}

#[inline]
fn s(e: &mut Engine, address: u32, value: f64) {
    e.set_global(address, x87_store32(value));
}

// Typed from 00e68010
/// `NiDX9SourceTextureData::CreateSurf`: creates a D3D9 texture from `NiPixelData` dimensions and mip skip settings.
pub fn source_texture_create_surf(e: &mut Engine, this: Ptr, pixel_data: Ptr) -> bool {
    let data = this.addr();
    let pixel_data = pixel_data.addr();
    e.with_stack(8, |e, frame| {
        let texture_out = frame.addr();
        let format_at = texture_out.wrapping_add(4);
        let format = typed_call!(
            crate::shader::FAMILY,
            0x00e7_bd20,
            crate::shader::d3d_system_desc::d3d_format_from_pixel_format(
                e,
                Ptr::new(data.wrapping_add(PIXEL_FORMAT))
            )
        );
        e.mem.set_u32(format_at, format);
        let width = e
            .mem
            .u32(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_WIDTHS)));
        e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
        let height = e
            .mem
            .u32(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_HEIGHTS)));
        e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
        let mut full_chain = is_power_of_two(width) && is_power_of_two(height);
        if !full_chain {
            let renderer = e.mem.u32(data.wrapping_add(TD_RENDERER));
            let caps = e.vcall(renderer, RENDERER_CAPS_SLOT, &args![]).u32();
            full_chain = caps & CAPS_NONPOW2 != 0;
        }
        let levels = if full_chain {
            e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_LEVELS))
        } else {
            1
        };
        e.mem.set_u32(data.wrapping_add(TD_LEVELS), levels);
        let mut skipped = e.mem.u32(SKIP_LEVELS);
        let levels = e.mem.u32(data.wrapping_add(TD_LEVELS));
        if skipped > levels.wrapping_sub(1) {
            skipped = levels.wrapping_sub(1);
        }
        if skipped != 0 {
            let mut width = e.mem.u32(data.wrapping_add(TD_WIDTH));
            let mut height = e.mem.u32(data.wrapping_add(TD_HEIGHT));
            for _ in 0..skipped {
                if width & 1 != 0 {
                    width = width.wrapping_add(1);
                }
                width >>= 1;
                if height & 1 != 0 {
                    height = height.wrapping_add(1);
                }
                height >>= 1;
            }
            e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
            e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
        }
        e.mem.set_u32(data.wrapping_add(TD_LEVELS_SKIPPED), skipped);
        let renderer = e.mem.u32(data.wrapping_add(TD_RENDERER));
        let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
        let dynamic = e.mem.u8(DYNAMIC_TEXTURES);
        let pool = u32::from(dynamic == 0);
        let usage = if dynamic != 0 { D3DUSAGE_DYNAMIC } else { 0 };
        let format = e.mem.u32(format_at);
        e.mem.set_u32(texture_out, 0);
        let width = e.mem.u32(data.wrapping_add(TD_WIDTH));
        let height = e.mem.u32(data.wrapping_add(TD_HEIGHT));
        let new = native_draw::NewTexture {
            cube: false,
            width,
            height,
            levels: levels.wrapping_sub(skipped),
            usage,
            format,
            pool,
            shared: 0,
        };
        let result = native_draw::make_texture(e, device, new, texture_out).u32();
        let texture = e.mem.u32(texture_out);
        if (result as i32) >= 0 && texture != 0 {
            e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), texture);
            return true;
        }
        print_error_0(e, CREATE_SURF_FAILED, result);
        e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), 0);
        false
    })
}

// Typed from 00e68150
/// `NiDX9SourceTextureData::CopyDataToSurfaceLevel`: copies one mip level/face from `NiPixelData` into a locked D3D9 surface.
pub fn copy_pixel_data_to_surface_level(
    e: &mut Engine,
    pixel_data: Ptr,
    level: u32,
    surface: Ptr,
    face: u32,
) {
    let pixel_data = pixel_data.addr();
    let surface = surface.addr();
    e.with_stack(0x2c, |e, frame| {
        let frame = frame.addr();
        let locked = frame.wrapping_add(4);
        let desc = frame.wrapping_add(0xc);
        let result = native_draw::surface_desc(e, surface, desc).u32();
        if (result as i32) < 0 {
            print_error_0(e, GET_DESC_FAILED, result);
            return;
        }
        let result = native_draw::surface_lock(e, surface, locked, 0, 0).u32();
        if (result as i32) < 0 {
            print_error_0(e, GET_SURFACE_LEVEL_FAILED, result);
            return;
        }
        let widths = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_WIDTHS));
        let mut pitch = e.mem.u32(locked);
        let width = e.mem.u32(widths.wrapping_add(4 * level));
        let heights = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_HEIGHTS));
        let mut height = e.mem.u32(heights.wrapping_add(4 * level));
        let surface_height = e.mem.u32(desc.wrapping_add(0x1c));
        let mut row = e
            .mem
            .u32(pixel_data.wrapping_add(PIXEL_DATA_STRIDE))
            .wrapping_mul(width);
        if height > surface_height {
            height = surface_height;
        }
        let format = e.mem.i32(pixel_data.wrapping_add(PIXEL_DATA_FORMAT_KIND));
        if (FORMAT_DXT1..=FORMAT_DXT5).contains(&format) {
            pitch >>= 2;
            row = width.wrapping_add(3);
            if e.mem.u32(desc) == FOURCC_DXT1 {
                row = (row >> 1) & 0x07ff_fffe;
            } else {
                row &= 0x0fff_fffc;
            }
            height = height.wrapping_add(3) & 0x0fff_fffc;
        }
        if row != pitch {
            e.mem.set_u32(frame, row.min(pitch));
        }
        let offsets = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_OFFSETS));
        let levels = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_LEVELS));
        let face_size = e.mem.u32(offsets.wrapping_add(4 * levels));
        let offset = face_size
            .wrapping_mul(face)
            .wrapping_add(e.mem.u32(offsets.wrapping_add(4 * level)));
        let bits = e.mem.u32(locked.wrapping_add(4));
        let source = offset.wrapping_add(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_PIXELS)));
        if row == pitch {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, bits, source, height.wrapping_mul(row))
            );
        } else {
            let (mut to, mut from) = (bits, source);
            for _ in 0..height {
                let copy = e.mem.u32(frame);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_44d0,
                    crate::crt::mem::memcpy(e, to, from, copy)
                );
                to = to.wrapping_add(e.mem.u32(locked));
                from = from.wrapping_add(row);
            }
        }
        native_draw::surface_unlock(e, surface);
    });
}

// Typed from 00e682b0
/// Creates a D3D9 texture for persistent source texture data in `format`, applying mip-skip halving.
pub fn source_texture_create_surf_persistent(
    e: &mut Engine,
    this: Ptr,
    persistent: Ptr,
    format: u32,
) -> bool {
    let data = this.addr();
    let width = e.mem.u32(data.wrapping_add(TD_WIDTH));
    let mut full_chain =
        is_power_of_two(width) && is_power_of_two(e.mem.u32(data.wrapping_add(TD_HEIGHT)));
    if !full_chain {
        let renderer = e.mem.u32(data.wrapping_add(TD_RENDERER));
        let caps = e.vcall(renderer, RENDERER_CAPS_SLOT, &args![]).u32();
        full_chain = caps & CAPS_NONPOW2 != 0;
    }
    let levels = if full_chain {
        e.mem.u32(persistent.addr().wrapping_add(PERSISTENT_LEVELS))
    } else {
        1
    };
    e.mem.set_u32(data.wrapping_add(TD_LEVELS), levels);
    e.mem
        .set_u8(data.wrapping_add(TD_MIPMAP), u8::from(levels != 1));
    let mut skipped = e.mem.u32(SKIP_LEVELS);
    if skipped > levels.wrapping_sub(1) {
        skipped = levels.wrapping_sub(1);
    }
    if skipped != 0 {
        let mut width = e.mem.u32(data.wrapping_add(TD_WIDTH));
        let mut height = e.mem.u32(data.wrapping_add(TD_HEIGHT));
        for _ in 0..skipped {
            if width & 1 != 0 {
                width = width.wrapping_add(1);
            }
            width >>= 1;
            if height & 1 != 0 {
                height = height.wrapping_add(1);
            }
            height >>= 1;
        }
        e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
        e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
    }
    e.mem.set_u32(data.wrapping_add(TD_LEVELS_SKIPPED), skipped);
    e.with_stack(4, |e, texture_out| {
        let texture_out = texture_out.addr();
        let renderer = e.mem.u32(data.wrapping_add(TD_RENDERER));
        let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
        let dynamic = e.mem.u8(DYNAMIC_TEXTURES);
        let pool = u32::from(dynamic == 0);
        let usage = if dynamic != 0 { D3DUSAGE_DYNAMIC } else { 0 };
        let height = e.mem.u32(data.wrapping_add(TD_HEIGHT));
        e.mem.set_u32(texture_out, 0);
        let width = e.mem.u32(data.wrapping_add(TD_WIDTH));
        let new = native_draw::NewTexture {
            cube: false,
            width,
            height,
            levels: levels.wrapping_sub(skipped),
            usage,
            format,
            pool,
            shared: 0,
        };
        let result = native_draw::make_texture(e, device, new, texture_out).u32();
        let texture = e.mem.u32(texture_out);
        if (result as i32) >= 0 && texture != 0 {
            e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), texture);
            return true;
        }
        print_error_1(e, CREATE_SURF_PERSISTENT_FAILED, format, result);
        e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), 0);
        false
    })
}

// Typed from 00e683d0
/// Copies one mip level/face from `NiPersistentSrcTextureRendererData` into a locked D3D9 surface.
pub fn copy_persistent_data_to_surface_level(
    e: &mut Engine,
    persistent: Ptr,
    level: u32,
    surface: Ptr,
    face: u32,
) {
    let data = persistent.addr();
    let surface = surface.addr();
    e.with_stack(0x2c, |e, frame| {
        let frame = frame.addr();
        let locked = frame.wrapping_add(4);
        let desc = frame.wrapping_add(0xc);
        let result = native_draw::surface_desc(e, surface, desc).u32();
        if (result as i32) < 0 {
            print_error_0(e, PERSISTENT_GET_DESC_FAILED, result);
            return;
        }
        let result = native_draw::surface_lock(e, surface, locked, 0, 0).u32();
        if (result as i32) < 0 {
            print_error_0(e, PERSISTENT_LOCK_FAILED, result);
            return;
        }
        let widths = e.mem.u32(data.wrapping_add(PERSISTENT_WIDTHS));
        let mut pitch = e.mem.u32(locked);
        let width = e.mem.u32(widths.wrapping_add(4 * level));
        let heights = e.mem.u32(data.wrapping_add(PERSISTENT_HEIGHTS));
        let mut height = e.mem.u32(heights.wrapping_add(4 * level));
        let surface_height = e.mem.u32(desc.wrapping_add(0x1c));
        let mut row = e
            .mem
            .u32(data.wrapping_add(PERSISTENT_STRIDE))
            .wrapping_mul(width);
        if height > surface_height {
            height = surface_height;
        }
        let kind = e.mem.i32(data.wrapping_add(PERSISTENT_FORMAT_KIND));
        if (FORMAT_DXT1..=FORMAT_DXT5).contains(&kind) {
            pitch >>= 2;
            row = width.wrapping_add(3);
            if e.mem.u32(desc) == FOURCC_DXT1 {
                row = (row >> 1) & 0x07ff_fffe;
            } else {
                row &= 0x0fff_fffc;
            }
            height = height.wrapping_add(3) & 0x0fff_fffc;
        }
        if row != pitch {
            e.mem.set_u32(frame, row.min(pitch));
        }
        let offsets = e.mem.u32(data.wrapping_add(PERSISTENT_OFFSETS));
        let levels = e.mem.u32(data.wrapping_add(PERSISTENT_LEVELS));
        let face_size = e.mem.u32(offsets.wrapping_add(4 * levels));
        let offset = face_size
            .wrapping_mul(face)
            .wrapping_add(e.mem.u32(offsets.wrapping_add(4 * level)));
        let bits = e.mem.u32(locked.wrapping_add(4));
        let source = offset.wrapping_add(e.mem.u32(data.wrapping_add(PERSISTENT_PIXELS)));
        if row == pitch {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, bits, source, height.wrapping_mul(row))
            );
        } else {
            let (mut to, mut from) = (bits, source);
            for _ in 0..height {
                let copy = e.mem.u32(frame);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_44d0,
                    crate::crt::mem::memcpy(e, to, from, copy)
                );
                to = to.wrapping_add(e.mem.u32(locked));
                from = from.wrapping_add(row);
            }
        }
        native_draw::surface_unlock(e, surface);
    });
}

// Typed from 00e68530
/// Initializes `NiDX9SourceTextureData` dimensions, pixel format, and formatted byte size from an existing D3D9 texture.
pub fn source_texture_init_from_d3d(e: &mut Engine, this: Ptr, texture: Ptr) -> bool {
    let data = this.addr();
    let texture = texture.addr();
    e.with_stack(0x64, |e, frame| {
        let desc = frame.addr();
        let pixel_format = desc.wrapping_add(0x20);
        let levels = native_draw::level_count(e, texture).u32();
        e.mem.set_u32(data.wrapping_add(TD_LEVELS), levels);
        e.mem
            .set_u8(data.wrapping_add(TD_MIPMAP), u8::from(levels != 1));
        e.mem.set_u32(data.wrapping_add(TD_FORMATTED_SIZE), 0);
        let kind = native_draw::texture_type(e, texture).u32();
        let (width_at, height_at, depth_at) = match kind {
            D3DRTYPE_TEXTURE | D3DRTYPE_CUBETEXTURE => (0x18u32, 0x1cu32, None),
            D3DRTYPE_VOLUMETEXTURE => (0x10, 0x14, Some(0x18u32)),
            _ => {
                e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), texture);
                return true;
            }
        };
        let mut level = 0u32;
        while level < e.mem.u32(data.wrapping_add(TD_LEVELS)) {
            let result = native_draw::level_desc(e, texture, level, desc).u32();
            if (result as i32) < 0 {
                return false;
            }
            if level == 0 {
                let format = if kind == D3DRTYPE_CUBETEXTURE {
                    let width = e.mem.u32(desc.wrapping_add(width_at));
                    let height = e.mem.u32(desc.wrapping_add(height_at));
                    e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
                    let format = e.mem.u32(desc);
                    e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
                    format
                } else {
                    let height = e.mem.u32(desc.wrapping_add(height_at));
                    let width = e.mem.u32(desc.wrapping_add(width_at));
                    e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
                    let format = e.mem.u32(desc);
                    e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
                    format
                };
                if format == D3DFMT_A8P8 || format == D3DFMT_P8 {
                    return false;
                }
                let reset = typed_call!(
                    crate::nimain::FAMILY,
                    0x00a7_cca0,
                    crate::nimain::pixel_format::default(e, Ptr::new(pixel_format))
                )
                .addr();
                let format = if kind == D3DRTYPE_CUBETEXTURE {
                    let format = e.mem.u32(desc);
                    copy_pixel_format(e, data, reset);
                    format
                } else {
                    copy_pixel_format(e, data, reset);
                    e.mem.u32(desc)
                };
                typed_call!(
                    crate::shader::FAMILY,
                    0x00e7_c1e0,
                    crate::shader::d3d_system_desc::init_pixel_format_from_d3d(
                        e,
                        format,
                        Ptr::new(data.wrapping_add(PIXEL_FORMAT))
                    )
                );
            }
            let bits = u32::from(e.mem.u8(data.wrapping_add(BITS_PER_PIXEL)));
            let mut product = bits;
            if let Some(depth_at) = depth_at {
                product = product.wrapping_mul(e.mem.u32(desc.wrapping_add(depth_at)));
            }
            let product = product.wrapping_mul(e.mem.u32(desc.wrapping_add(height_at)));
            let product = product.wrapping_mul(e.mem.u32(desc.wrapping_add(width_at)));
            let size = e
                .mem
                .u32(data.wrapping_add(TD_FORMATTED_SIZE))
                .wrapping_add(product >> 3);
            e.mem.set_u32(data.wrapping_add(TD_FORMATTED_SIZE), size);
            level += 1;
        }
        if kind == D3DRTYPE_CUBETEXTURE {
            let size = e.mem.u32(data.wrapping_add(TD_FORMATTED_SIZE));
            e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), texture);
            e.mem
                .set_u32(data.wrapping_add(TD_FORMATTED_SIZE), size.wrapping_mul(6));
        } else {
            e.mem.set_u32(data.wrapping_add(TD_D3D_TEXTURE), texture);
        }
        true
    })
}

// Typed from 00e68870
/// `NiDX9SourceTextureData::CopyDataToSurface`: uploads all non-skipped mip levels of `pixel_data` to the 2D D3D9 texture.
pub fn source_texture_copy_to_surface(e: &mut Engine, this: Ptr, pixel_data: Ptr) {
    let data = this.addr();
    let texture = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    if texture == 0 {
        return;
    }
    if native_draw::texture_type(e, texture).u32() == D3DRTYPE_CUBETEXTURE {
        return;
    }
    let texture = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    if native_draw::texture_type(e, texture).u32() == D3DRTYPE_VOLUMETEXTURE {
        return;
    }
    let texture = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    let levels = e.mem.u32(pixel_data.addr().wrapping_add(PIXEL_DATA_LEVELS));
    e.mem.set_u32(data.wrapping_add(TD_LEVELS), levels);
    let skipped = e.mem.u32(data.wrapping_add(TD_LEVELS_SKIPPED));
    if levels.wrapping_sub(skipped) == 0 {
        return;
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let mut level = 0u32;
        loop {
            let result = native_draw::surface_level(e, texture, level, slot).u32();
            if (result as i32) < 0 {
                print_error_1(e, COPY_GET_SURFACE_LEVEL_FAILED, level, result);
                return;
            }
            let surface = e.mem.u32(slot);
            let skipped = e.mem.u32(data.wrapping_add(TD_LEVELS_SKIPPED));
            typed_call!(
                super::FAMILY,
                0x00e6_8150,
                copy_pixel_data_to_surface_level(
                    e,
                    pixel_data,
                    skipped.wrapping_add(level),
                    Ptr::new(surface),
                    0
                )
            );
            let surface = e.mem.u32(slot);
            native_draw::release(e, surface);
            level += 1;
            let levels = e.mem.u32(data.wrapping_add(TD_LEVELS));
            let skipped = e.mem.u32(data.wrapping_add(TD_LEVELS_SKIPPED));
            if level >= levels.wrapping_sub(skipped) {
                return;
            }
        }
    });
}

// Typed from 00e68920
/// Uploads all non-skipped mip levels of `persistent` source data to the 2D D3D9 texture.
pub fn source_texture_copy_persistent_to_surface(e: &mut Engine, this: Ptr, persistent: Ptr) {
    let data = this.addr();
    let texture = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    if texture == 0 {
        return;
    }
    if native_draw::texture_type(e, texture).u32() == D3DRTYPE_CUBETEXTURE {
        return;
    }
    let texture = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    if native_draw::texture_type(e, texture).u32() == D3DRTYPE_VOLUMETEXTURE {
        return;
    }
    let levels = e.mem.u32(data.wrapping_add(TD_LEVELS));
    let texture = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE));
    let skipped = e.mem.u32(data.wrapping_add(TD_LEVELS_SKIPPED));
    if levels.wrapping_sub(skipped) == 0 {
        return;
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let mut level = 0u32;
        loop {
            let result = native_draw::surface_level(e, texture, level, slot).u32();
            if (result as i32) < 0 {
                print_error_1(e, PERSISTENT_GET_SURFACE_LEVEL_FAILED, level, result);
                return;
            }
            let surface = e.mem.u32(slot);
            let skipped = e.mem.u32(data.wrapping_add(TD_LEVELS_SKIPPED));
            typed_call!(
                super::FAMILY,
                0x00e6_83d0,
                copy_persistent_data_to_surface_level(
                    e,
                    persistent,
                    skipped.wrapping_add(level),
                    Ptr::new(surface),
                    0
                )
            );
            let surface = e.mem.u32(slot);
            native_draw::release(e, surface);
            let levels = e.mem.u32(data.wrapping_add(TD_LEVELS));
            let skipped = e.mem.u32(data.wrapping_add(TD_LEVELS_SKIPPED));
            level += 1;
            if level >= levels.wrapping_sub(skipped) {
                return;
            }
        }
    });
}

// Typed from 00e689d0
/// Refreshes a `NiDX9SourceTextureData` surface when its source pixel data or palette revision has changed.
pub fn source_texture_update(e: &mut Engine, this: Ptr) {
    let data = this.addr();
    if e.mem.u8(data.wrapping_add(TD_REPLACEMENT)) != 0 {
        return;
    }
    let texture = e.mem.u32(data.wrapping_add(TD_TEXTURE));
    let pixel_data = e.mem.u32(texture.wrapping_add(SOURCE_PIXEL_DATA));
    if pixel_data == 0 {
        return;
    }
    let palette = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_PALETTE));
    let mut changed = false;
    if palette != 0 {
        let revision = e.mem.u32(palette.wrapping_add(PALETTE_REVISION));
        if e.mem.u32(data.wrapping_add(TD_PAL_REV_ID)) != revision {
            changed = true;
        }
        let stored = e.mem.u32(data.wrapping_add(TD_PALETTE));
        e.mem.set_u32(data.wrapping_add(TD_PAL_REV_ID), revision);
        if stored != palette {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    Ptr::new(data.wrapping_add(TD_PALETTE)),
                    Ptr::new(palette)
                )
            );
            changed = true;
        }
    }
    let revision = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_REVISION));
    if revision == e.mem.u32(data.wrapping_add(TD_SOURCE_REV_ID)) && !changed {
        return;
    }
    let converter = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_6640,
        crate::nimain::image_converter::get_image_converter(e)
    )
    .addr();
    let mipmap = u32::from(e.mem.u8(data.wrapping_add(TD_MIPMAP)));
    let converted = e
        .vcall(
            converter,
            CONVERTER_CONVERT_SLOT,
            &args![
                pixel_data,
                data.wrapping_add(PIXEL_FORMAT),
                pixel_data,
                mipmap
            ],
        )
        .u32();
    let texture_set = e.mem.u32(data.wrapping_add(TD_TEXTURE)) != 0;
    let revision = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_REVISION));
    e.mem.set_u32(data.wrapping_add(TD_SOURCE_REV_ID), revision);
    if texture_set {
        typed_call!(
            super::FAMILY,
            0x00e6_8870,
            source_texture_copy_to_surface(e, this, Ptr::new(converted))
        );
    }
    if converted != 0 {
        super::texture_palette::add_reference(e, converted);
        release_ref(e, converted);
    }
}

// Typed from 00e68a80
/// Loads a `.bmp`/`.tga`/`.dds` texture file directly to D3D9 via D3DX, honoring pre-read texture handoff and DDS mip dropping.
pub fn source_texture_load_binary(
    e: &mut Engine,
    this: Ptr,
    file_name: Ptr,
    renderer: Ptr,
    format_prefs: Ptr,
    file: Ptr,
) -> bool {
    let this_addr = this.addr();
    e.with_stack(0x550, |e, frame| {
        let frame = frame.addr();
        let volume_out = frame;
        let size_slot = frame.wrapping_add(4);
        let texture_out = frame.wrapping_add(0x14);
        let info = frame.wrapping_add(0x20);
        let filename = frame.wrapping_add(0x44);
        let path = frame.wrapping_add(0x448);
        if renderer.is_null() {
            return false;
        }
        let device = e.mem.u32(renderer.addr().wrapping_add(RENDERER_DEVICE));
        if device == 0 {
            return false;
        }
        let (mut buffer, size) = match read_first::take(file_name.addr(), file.addr()) {
            Some(read_first::Read::Bytes { buffer, size }) => {
                e.mem.set_u32(size_slot, size);
                (buffer, size)
            }
            Some(_) => return false,
            None => {
                let mut file = file.addr();
                if file == 0 {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_65a6,
                        crate::crt::string_b::strcpy_s(e, Ptr::new(path), 0x104, file_name)
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_2a00,
                        crate::crt::ni_path::standardize(e, Ptr::new(path))
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_27d0,
                        crate::crt::ni_path::filename_construct(
                            e,
                            Ptr::new(filename),
                            Ptr::new(path)
                        )
                    );
                    let extension = filename.wrapping_add(0x103);
                    let mut known = false;
                    for name in [EXTENSION_BMP, EXTENSION_TGA, EXTENSION_DDS] {
                        let cmp = typed_call!(
                            crate::crt::FAMILY,
                            0x00aa_1360,
                            crate::crt::ni_system::ni_stricmp(e, extension, name)
                        );
                        if cmp == 0 {
                            known = true;
                            break;
                        }
                    }
                    if !known {
                        return false;
                    }
                    file = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_1a20,
                        crate::crt::ni_file::get_file(e, path, 0, 0x8000)
                    );
                    if file == 0 {
                        return false;
                    }
                }
                if !e.vcall(file, FILE_GOOD_SLOT, &args![]).bool() {
                    e.vcall(file, FILE_DELETE_SLOT, &args![1u32]);
                    return false;
                }
                let size = e.vcall(file, FILE_SIZE_SLOT, &args![]).u32();
                e.mem.set_u32(size_slot, size);
                if size == 0 {
                    e.vcall(file, FILE_DELETE_SLOT, &args![1u32]);
                    return false;
                }
                let buffer = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(e, size)
                )
                .addr();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_2d80,
                    crate::forms::file_records::tesdatahandler_update_frame_bytes(
                        e,
                        Ptr::new(file),
                        Ptr::new(buffer),
                        size
                    )
                );
                e.vcall(file, FILE_DELETE_SLOT, &args![1u32]);
                (buffer, size)
            }
        };
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e22,
            crate::dispatch::forward::forward_69(e, buffer, size, Ptr::new(info))
        ) as u32;
        if (result as i32) < 0
            || (e.mem.u32(format_prefs.addr()) == 4
                && !BUMP_FORMATS.contains(&e.mem.u32(info.wrapping_add(0x10))))
        {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, Ptr::new(buffer))
            );
            return false;
        }
        let first_height = e.mem.u32(info.wrapping_add(4));
        let first_width = e.mem.u32(info);
        let kind = e.mem.u32(info.wrapping_add(0x14));
        let mut texture = 0u32;
        let result = match kind {
            D3DRTYPE_TEXTURE => {
                e.mem.set_u32(texture_out, 0);
                let mut size = size;
                if e.mem.u32(info.wrapping_add(0x18)) == D3DXIFF_DDS {
                    let skip = e.mem.u32(DDS_SKIP_LEVELS);
                    let minimum = e.mem.u32(DDS_MIN_LEVELS);
                    if e.mem.u32(buffer.wrapping_add(0x50)) & 4 != 0 {
                        let divisor = match e.mem.u32(buffer.wrapping_add(0x54)) {
                            FOURCC_DXT1 => Some(2u32),
                            FOURCC_DXT2 | FOURCC_DXT3 | FOURCC_DXT4 | FOURCC_DXT5 => Some(1),
                            _ => None,
                        };
                        if let Some(divisor) = divisor {
                            size =
                                dds_drop_levels(e, &mut buffer, size, info, skip, minimum, divisor);
                        }
                    }
                }
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_6e1c,
                    crate::dispatch::forward::forward_68(e, device, buffer, size, texture_out)
                );
                texture = e.mem.u32(texture_out);
                result
            }
            D3DRTYPE_CUBETEXTURE => {
                e.mem.set_u32(size_slot, 0);
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_6e16,
                    crate::dispatch::forward::forward_67(e, device, buffer, size, size_slot)
                );
                texture = e.mem.u32(size_slot);
                result
            }
            D3DRTYPE_VOLUMETEXTURE => {
                e.mem.set_u32(volume_out, 0);
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_6e10,
                    crate::dispatch::forward::forward_66(e, device, buffer, size, volume_out)
                );
                texture = e.mem.u32(volume_out);
                result
            }
            _ => D3DERR_INVALIDCALL,
        };
        typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, Ptr::new(buffer))
        );
        if (result as i32) < 0 || texture == 0 {
            return false;
        }
        let taken = e
            .vcall(this_addr, INIT_FROM_D3D_TEXTURE_SLOT, &args![texture])
            .bool();
        e.mem.set_u32(this_addr.wrapping_add(TD_WIDTH), first_width);
        e.mem
            .set_u32(this_addr.wrapping_add(TD_HEIGHT), first_height);
        if !taken {
            native_draw::release(e, texture);
        }
        taken
    })
}

// Typed from 00e68ef0
/// `NiDX9SourceTextureData::Create`: allocates and initializes renderer texture data from file, pixel data, persistent data, or fallback color texture.
pub fn source_texture_create_data(e: &mut Engine, texture: Ptr, renderer: Ptr) -> Ptr {
    let texture_addr = texture.addr();
    let renderer_addr = renderer.addr();
    if texture_addr != 0 {
        let mut rtti = e.vcall(texture_addr, GET_RTTI_SLOT, &args![]).u32();
        while rtti != 0 {
            if rtti == NI_SOURCE_CUBE_MAP_RTTI {
                return typed_call!(
                    crate::shader::FAMILY,
                    0x00e8_abf0,
                    crate::shader::d3d_texture_data::cube_map_data_create(e, texture, renderer)
                );
            }
            rtti = e.mem.u32(rtti.wrapping_add(RTTI_BASE));
        }
    }
    e.with_stack(0x28, |e, frame| {
        let frame = frame.addr();
        let chosen_at = frame;
        let formats = renderer_addr.wrapping_add(RENDERER_FORMATS);
        e.mem.set_u32(frame.wrapping_add(8), formats);
        let data = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x84)
        );
        if data != 0 {
            typed_call!(
                crate::shader::FAMILY,
                0x00e8_a260,
                crate::shader::d3d_texture_data::texture_data_construct(
                    e,
                    Ptr::new(data),
                    texture_addr,
                    renderer_addr
                )
            );
            e.mem.set_u32(data, SOURCE_TEXTURE_DATA_VTABLE);
            e.mem.set_u8(data.wrapping_add(TD_REPLACEMENT), 0);
            e.mem.set_u8(data.wrapping_add(TD_MIPMAP), 0);
            for offset in [0x70u32, 0x74, 0x78, 0x7c, 0x80] {
                e.mem.set_u32(data.wrapping_add(offset), 0);
            }
        }
        let this = Ptr::new(data);
        let persistent = e.mem.u32(texture_addr.wrapping_add(SOURCE_PERSISTENT_DATA));
        let prefs = texture_addr.wrapping_add(SOURCE_FORMAT_PREFS);
        let mut pixel_data = 0u32;
        if persistent == 0 {
            pixel_data = e.mem.u32(texture_addr.wrapping_add(SOURCE_PIXEL_DATA));
            if pixel_data == 0 {
                let name = e
                    .mem
                    .u32(texture_addr.wrapping_add(SOURCE_PLATFORM_FILENAME));
                if e.mem.u8(LOAD_DIRECT_TO_RENDERER) != 0
                    && e.mem.u8(texture_addr.wrapping_add(SOURCE_LOAD_DIRECT_HINT)) != 0
                    && renderer_addr != 0
                {
                    let source_file = e.mem.u32(texture_addr.wrapping_add(SOURCE_FILE));
                    let loaded = typed_call!(
                        super::FAMILY,
                        0x00e6_8a80,
                        source_texture_load_binary(
                            e,
                            this,
                            Ptr::new(name),
                            renderer,
                            Ptr::new(prefs),
                            Ptr::new(source_file)
                        )
                    );
                    if loaded {
                        let owner = e.mem.u32(data.wrapping_add(TD_TEXTURE));
                        e.mem
                            .set_u32(owner.wrapping_add(TEXTURE_RENDERER_DATA), data);
                        face_check_name(e, texture_addr, data);
                        return this;
                    }
                }
                let converter = typed_call!(
                    crate::nimain::FAMILY,
                    0x00a7_6640,
                    crate::nimain::image_converter::get_image_converter(e)
                )
                .addr();
                pixel_data = e
                    .vcall(converter, CONVERTER_READ_SLOT, &args![name, 0u32, 0u32])
                    .u32();
            }
        }
        e.mem.set_u32(chosen_at, 0);
        let held = pixel_data;
        e.mem.set_u32(frame.wrapping_add(0x18), held);
        if held != 0 {
            super::texture_palette::add_reference(e, held);
        }
        let replacement = |e: &mut Engine, code: u32| -> u32 {
            let repl = typed_call!(
                crate::nimain::FAMILY,
                0x00a6_2a10,
                crate::nimain::texture::request_color_texture(e, texture_addr, code);
                words texture_addr, code;
                unused 1u32
            );
            e.mem.set_u8(data.wrapping_add(TD_REPLACEMENT), 1);
            repl
        };
        if persistent != 0 {
            let width = e
                .mem
                .u32(e.mem.u32(persistent.wrapping_add(PERSISTENT_WIDTHS)));
            let mut allowed = is_power_of_two(width)
                && is_power_of_two(
                    e.mem
                        .u32(e.mem.u32(persistent.wrapping_add(PERSISTENT_HEIGHTS))),
                );
            if !allowed {
                let caps = e.vcall(renderer_addr, RENDERER_CAPS_SLOT, &args![]).u32();
                allowed = caps & CAPS_NONPOW2 != 0;
                if !allowed {
                    let caps = e.vcall(renderer_addr, RENDERER_CAPS_SLOT, &args![]).u32();
                    allowed = caps & CAPS_NONPOW2_CONDITIONAL != 0;
                }
            }
            if allowed {
                let formats = e.mem.u32(frame.wrapping_add(8));
                let chosen = typed_call!(
                    crate::shader::FAMILY,
                    0x00e8_a300,
                    crate::shader::d3d_texture_data::find_closest_pixel_format(
                        e,
                        this,
                        Ptr::new(persistent.wrapping_add(PIXEL_FORMAT)),
                        Ptr::new(prefs),
                        Ptr::new(formats)
                    )
                );
                e.mem.set_u32(chosen_at, chosen);
                if chosen == 0 {
                    pixel_data = replacement(e, 0x8000_0004);
                }
            } else {
                pixel_data = replacement(e, 0x8000_0006);
            }
            let device_format = typed_call!(
                crate::shader::FAMILY,
                0x00e7_bd20,
                crate::shader::d3d_system_desc::d3d_format_from_pixel_format(
                    e,
                    Ptr::new(persistent.wrapping_add(PIXEL_FORMAT))
                )
            );
            e.mem.set_u32(frame.wrapping_add(0xc), device_format);
            if device_format == 0 {
                pixel_data = replacement(e, 0x8000_0004);
            }
            let global = e.mem.u32(RENDERER_GLOBAL);
            let device_type = e.mem.u32(global.wrapping_add(0x5c8));
            let adapter_format = e.mem.u32(global.wrapping_add(0x5d0));
            let adapter = e.mem.u32(global.wrapping_add(0x5c4));
            let direct3d = e.mem.u32(DIRECT3D);
            e.mem.set_u32(frame.wrapping_add(0x10), device_type);
            e.mem.set_u32(frame.wrapping_add(0x14), adapter);
            let result = e
                .vcall(
                    direct3d,
                    D3D_CHECK_DEVICE_FORMAT,
                    &args![
                        adapter,
                        device_type,
                        adapter_format,
                        0u32,
                        D3DRTYPE_TEXTURE,
                        device_format
                    ],
                )
                .u32();
            if (result as i32) < 0 {
                pixel_data = replacement(e, 0x8000_0004);
            }
        } else if pixel_data == 0 {
            pixel_data = typed_call!(
                crate::nimain::FAMILY,
                0x00a6_2a10,
                crate::nimain::texture::request_color_texture(e, texture_addr, 0x8000_0005);
                words texture_addr, 0x8000_0005u32;
                unused 1u32
            );
            let name = e
                .mem
                .u32(texture_addr.wrapping_add(SOURCE_PLATFORM_FILENAME));
            typed_call!(
                crate::crt::FAMILY,
                0x00a2_9680,
                crate::crt::ni_alloc::empty(e);
                words TEXTURE_NOT_FOUND, name
            );
            e.mem.set_u8(data.wrapping_add(TD_REPLACEMENT), 1);
        } else {
            let width = e
                .mem
                .u32(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_WIDTHS)));
            let mut prefs_used = Some(prefs);
            if !(is_power_of_two(width)
                && is_power_of_two(
                    e.mem
                        .u32(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_HEIGHTS))),
                ))
            {
                let caps = e.vcall(renderer_addr, RENDERER_CAPS_SLOT, &args![]).u32();
                if caps & CAPS_NONPOW2 == 0 {
                    let caps = e.vcall(renderer_addr, RENDERER_CAPS_SLOT, &args![]).u32();
                    if caps & CAPS_NONPOW2_CONDITIONAL == 0 {
                        prefs_used = None;
                    } else if e.mem.u32(prefs) == 3 {
                        let copy = frame.wrapping_add(0x1c);
                        let layout = e.mem.u32(prefs);
                        let alpha = e.mem.u32(prefs.wrapping_add(4));
                        let mipmap = e.mem.u32(prefs.wrapping_add(8));
                        e.mem.set_u32(copy, layout);
                        e.mem.set_u32(copy.wrapping_add(4), alpha);
                        e.mem.set_u32(copy.wrapping_add(8), mipmap);
                        e.mem.set_u32(copy, 2);
                        prefs_used = Some(copy);
                    }
                }
            }
            match prefs_used {
                Some(prefs_used) => {
                    let formats = e.mem.u32(frame.wrapping_add(8));
                    let chosen = typed_call!(
                        crate::shader::FAMILY,
                        0x00e8_a300,
                        crate::shader::d3d_texture_data::find_closest_pixel_format(
                            e,
                            this,
                            Ptr::new(pixel_data.wrapping_add(PIXEL_DATA_FORMAT)),
                            Ptr::new(prefs_used),
                            Ptr::new(formats)
                        )
                    );
                    e.mem.set_u32(chosen_at, chosen);
                    if chosen == 0 {
                        pixel_data = replacement(e, 0x8000_0004);
                    }
                }
                None => {
                    pixel_data = replacement(e, 0x8000_0006);
                }
            }
        }
        let replaced = e.mem.u8(data.wrapping_add(TD_REPLACEMENT)) != 0;
        if replaced {
            let index = e
                .mem
                .u32(renderer_addr.wrapping_add(RENDERER_REPLACEMENT_FORMAT_INDEX));
            let formats = e.mem.u32(frame.wrapping_add(8));
            let format = e.mem.u32(formats.wrapping_add(index.wrapping_mul(4)));
            e.mem.set_u32(chosen_at, format);
        }
        if !replaced && persistent != 0 {
            copy_pixel_format(e, data, persistent.wrapping_add(PIXEL_FORMAT));
            let width = e
                .mem
                .u32(e.mem.u32(persistent.wrapping_add(PERSISTENT_WIDTHS)));
            e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
            let height = e
                .mem
                .u32(e.mem.u32(persistent.wrapping_add(PERSISTENT_HEIGHTS)));
            e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
            let levels = e.mem.u32(persistent.wrapping_add(PERSISTENT_LEVELS));
            e.mem.set_u32(data.wrapping_add(TD_LEVELS), levels);
            e.mem
                .set_u8(data.wrapping_add(TD_MIPMAP), u8::from(levels != 1));
            e.mem.set_u8(data.wrapping_add(TD_REPLACEMENT), 0);
            e.mem.set_u32(data.wrapping_add(TD_RENDERER), renderer_addr);
            let offsets = e.mem.u32(persistent.wrapping_add(PERSISTENT_OFFSETS));
            let levels = e.mem.u32(persistent.wrapping_add(PERSISTENT_LEVELS));
            let size = e
                .mem
                .u32(offsets.wrapping_add(levels.wrapping_mul(4)))
                .wrapping_mul(e.mem.u32(persistent.wrapping_add(PERSISTENT_FACES)));
            e.mem.set_u32(data.wrapping_add(TD_FORMATTED_SIZE), size);
            let palette = e.mem.u32(persistent.wrapping_add(PERSISTENT_PALETTE));
            if palette != 0 {
                let revision = e.mem.u32(palette.wrapping_add(PALETTE_REVISION));
                e.mem.set_u32(data.wrapping_add(TD_PAL_REV_ID), revision);
                if e.mem.u32(data.wrapping_add(TD_PALETTE)) != palette {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a5_f860,
                        crate::dispatch::methods::interlocked_decrement_initialize(
                            e,
                            Ptr::new(data.wrapping_add(TD_PALETTE)),
                            Ptr::new(palette)
                        )
                    );
                }
            }
            let mut use_data = true;
            if e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE)) == 0 {
                let format = e.mem.u32(frame.wrapping_add(0xc));
                typed_call!(
                    super::FAMILY,
                    0x00e6_82b0,
                    source_texture_create_surf_persistent(e, this, Ptr::new(persistent), format)
                );
                use_data = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE)) != 0;
            }
            if use_data {
                typed_call!(
                    super::FAMILY,
                    0x00e6_8920,
                    source_texture_copy_persistent_to_surface(e, this, Ptr::new(persistent))
                );
            }
        } else {
            let revision = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_REVISION));
            e.mem.set_u32(data.wrapping_add(TD_SOURCE_REV_ID), revision);
            let format = e.mem.u32(chosen_at);
            copy_pixel_format(e, data, format);
            let width = e
                .mem
                .u32(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_WIDTHS)));
            e.mem.set_u32(data.wrapping_add(TD_WIDTH), width);
            let height = e
                .mem
                .u32(e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_HEIGHTS)));
            e.mem.set_u32(data.wrapping_add(TD_HEIGHT), height);
            let mipmap = if replaced {
                false
            } else {
                match e.mem.u32(texture_addr.wrapping_add(SOURCE_MIPMAPPED)) {
                    1 => true,
                    2 => e.mem.u8(MIPMAP_BY_DEFAULT) != 0,
                    _ => false,
                }
            };
            e.mem.set_u8(data.wrapping_add(TD_MIPMAP), u8::from(mipmap));
            let converted = if replaced {
                pixel_data
            } else {
                let converter = typed_call!(
                    crate::nimain::FAMILY,
                    0x00a7_6640,
                    crate::nimain::image_converter::get_image_converter(e)
                )
                .addr();
                let mipmap = e.mem.u8(data.wrapping_add(TD_MIPMAP));
                let format = e.mem.u32(chosen_at);
                e.vcall(
                    converter,
                    CONVERTER_CONVERT_SLOT,
                    &args![pixel_data, format, pixel_data, u32::from(mipmap)],
                )
                .u32()
            };
            let mut copy = true;
            if e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE)) == 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e6_8010,
                    source_texture_create_surf(e, this, Ptr::new(converted))
                );
                copy = e.mem.u32(data.wrapping_add(TD_D3D_TEXTURE)) != 0;
            }
            if copy {
                typed_call!(
                    super::FAMILY,
                    0x00e6_8870,
                    source_texture_copy_to_surface(e, this, Ptr::new(converted))
                );
            }
            let levels = e.mem.u32(converted.wrapping_add(PIXEL_DATA_LEVELS));
            e.mem.set_u32(data.wrapping_add(TD_LEVELS), levels);
            let palette = e.mem.u32(pixel_data.wrapping_add(PIXEL_DATA_PALETTE));
            if palette != 0 {
                let revision = e.mem.u32(palette.wrapping_add(PALETTE_REVISION));
                let same = e.mem.u32(data.wrapping_add(TD_PALETTE)) == palette;
                e.mem.set_u32(data.wrapping_add(TD_PAL_REV_ID), revision);
                if !same {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a5_f860,
                        crate::dispatch::methods::interlocked_decrement_initialize(
                            e,
                            Ptr::new(data.wrapping_add(TD_PALETTE)),
                            Ptr::new(palette)
                        )
                    );
                }
            }
            let offsets = e.mem.u32(converted.wrapping_add(PIXEL_DATA_OFFSETS));
            let levels = e.mem.u32(converted.wrapping_add(PIXEL_DATA_LEVELS));
            let size = e
                .mem
                .u32(offsets.wrapping_add(levels.wrapping_mul(4)))
                .wrapping_mul(e.mem.u32(converted.wrapping_add(PIXEL_DATA_FACES)));
            e.mem.set_u32(data.wrapping_add(TD_FORMATTED_SIZE), size);
            super::texture_palette::add_reference(e, converted);
            release_ref(e, converted);
        }
        let owner = e.mem.u32(data.wrapping_add(TD_TEXTURE));
        e.mem
            .set_u32(owner.wrapping_add(TEXTURE_RENDERER_DATA), data);
        face_check_name(e, texture_addr, data);
        if e.mem.u8(CALL_AFTER_CREATE) != 0 {
            e.vcall(texture_addr, SOURCE_AFTER_CREATE_SLOT, &args![]);
        }
        let held = e.mem.u32(frame.wrapping_add(0x18));
        release_ref(e, held);
        this
    })
}

// Typed from 00e74c00
/// Checks D3D9 device cooperative level, running lost-device callbacks or triggering device reset (with JIP MiniMap seam).
pub fn renderer_check_device_status(e: &mut Engine, this: Ptr) -> bool {
    let this_addr = this.addr();
    let device = e.mem.u32(this_addr.wrapping_add(RENDERER_DEVICE));
    let level = e.vcall(device, TEST_COOPERATIVE_LEVEL_SLOT, &args![]).u32();
    if e.mem.u8(DYNAMIC_TEXTURES) != 0 {
        let device = e.mem.u32(this_addr.wrapping_add(RENDERER_DEVICE));
        e.vcall(device, DEVICE_SLOT_200, &args![0u32]);
    }
    if level == D3DERR_DEVICENOTRESET {
        if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(JIP_RENDERER_RESET, &[]);
        }
        return typed_call!(
            crate::shader::FAMILY,
            0x00e7_36b0,
            crate::shader::dx9_renderer_ops::reset_device(e, this.cast())
        );
    }
    if level != D3DERR_DEVICELOST {
        return true;
    }
    if e.mem.u8(this_addr.wrapping_add(RENDERER_DEVICE_LOST)) != 0 {
        return false;
    }
    let count = u32::from(
        e.mem
            .u16(this_addr.wrapping_add(RENDERER_LOST_CALLBACK_COUNT)),
    );
    e.mem
        .set_u8(this_addr.wrapping_add(RENDERER_DEVICE_LOST), 1);
    for i in 0..count {
        let callbacks = e.mem.u32(this_addr.wrapping_add(RENDERER_LOST_CALLBACKS));
        let callback = e.mem.u32(callbacks.wrapping_add(4 * i));
        let data_array = e
            .mem
            .u32(this_addr.wrapping_add(RENDERER_LOST_CALLBACK_DATA));
        let data = e.mem.u32(data_array.wrapping_add(4 * i));
        if callback != 0 && !e.call(callback, &args![data]).bool() {
            typed_call!(
                crate::crt::FAMILY,
                0x00a2_9680,
                crate::crt::ni_alloc::empty(e);
                words CALLBACK_FAILED_MESSAGE
            );
            return false;
        }
    }
    false
}

// Typed from 00e74cc0
/// Prepares a geometry object's D3D9 vertex/index buffers and flushes dirty buffer flags.
pub fn renderer_prepare_geometry_buffers(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let geometry_addr = geometry.addr();
    if geometry_addr == 0 {
        return;
    }
    let buffers = e.mem.u32(geometry_addr.wrapping_add(0x1c));
    let checked = typed_call!(
        crate::shader::FAMILY,
        0x00e8_eeb0,
        crate::shader::state::has_streams(e, Ptr::new(buffers))
    );
    e.mem.set_u32(buffers.wrapping_add(4), 0x0140_0000);
    typed_call!(
        crate::shader::FAMILY,
        0x00e8_ef10,
        crate::shader::d3d_geometry_buffers::buffer_data_set_stream_count(e, Ptr::new(buffers), 1)
    );
    let object = e.mem.u32(buffers.wrapping_add(8));
    let dirty = u32::from(e.mem.u16(geometry_addr.wrapping_add(0x18)));
    let flags = if !checked {
        e.vcall(object, 0x1c, &args![buffers, 0u32]);
        e.mem.set_u32(buffers.wrapping_add(0x38), 0);
        Some(0xf)
    } else if e.vcall(object, 0x20, &args![]).u8() != 0 {
        Some(0xf)
    } else if dirty != 0 {
        Some(dirty)
    } else {
        None
    };
    if let Some(flags) = flags {
        typed_call!(
            crate::shader::FAMILY,
            0x00e7_23a0,
            crate::shader::dx9_renderer_ops::build_screen_texture_quads(
                e,
                this.cast(),
                geometry,
                flags
            )
        );
    }
    e.mem.set_u16(geometry_addr.wrapping_add(0x18), 0);
}

// Typed from 00e74dc0
/// Resolves queued `NiDX92DBufferData` resources, submits stretch/resolve calls, queues recreate entries, and clears the queue.
pub fn renderer_flush_resource_queue(e: &mut Engine, this: Ptr) -> bool {
    let this_addr = this.addr();
    if e.mem.u8(this_addr.wrapping_add(RENDERER_DEVICE_LOST)) != 0 {
        return true;
    }
    let mut index = 0u32;
    let array = e.mem.u32(this_addr.wrapping_add(RENDERER_RESOURCES));
    if e.vcall(array, 0xa4, &args![]).u32() != 0 {
        loop {
            let array = e.mem.u32(this_addr.wrapping_add(RENDERER_RESOURCES));
            let element = e.vcall(array, 0xc8, &args![index]).u32();
            let resource = if element == 0 {
                0
            } else {
                let mut rtti = e.vcall(element, 0xc, &args![]).u32();
                let mut kind = false;
                while rtti != 0 {
                    if rtti == BUFFER_DATA_RTTI {
                        kind = true;
                        break;
                    }
                    rtti = e.mem.u32(rtti.wrapping_add(4));
                }
                if kind {
                    element
                } else {
                    0
                }
            };
            if e.vcall(resource, 0x64, &args![]).u32() != 0 {
                let b = e.mem.u32(resource.wrapping_add(0x14));
                let device = e.mem.u32(this_addr.wrapping_add(RENDERER_DEVICE));
                let a = e.mem.u32(resource.wrapping_add(0x18));
                e.vcall(device, 0x88, &args![a, 0u32, b, 0u32, 0u32]);
            }
            if e.vcall(resource, 0x4c, &args![]).bool() {
                super::texture_palette::add_reference(e, resource);
                let mut node = e.mem.u32(this_addr.wrapping_add(RENDERER_RECREATE_LIST));
                let mut found = 0u32;
                while node != 0 {
                    let next = e.mem.u32(node);
                    if resource == e.mem.u32(node.wrapping_add(8)) {
                        found = node;
                        break;
                    }
                    node = next;
                }
                release_ref(e, resource);
                if found == 0 {
                    e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), resource);
                        super::texture_palette::add_reference(e, resource);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x00a5_a310,
                            crate::cell_refs::lighting::list_add_tail(
                                e,
                                this_addr.wrapping_add(RENDERER_RECREATE_LIST),
                                slot.addr()
                            )
                        );
                        release_ref(e, resource);
                    });
                }
            }
            index = index.wrapping_add(1);
            let array = e.mem.u32(this_addr.wrapping_add(RENDERER_RESOURCES));
            if index >= e.vcall(array, 0xa4, &args![]).u32() {
                break;
            }
        }
    }
    e.mem.set_u32(this_addr.wrapping_add(RENDERER_RESOURCES), 0);
    e.mem
        .set_u32(this_addr.wrapping_add(RENDERER_RESOURCES_SECOND), 0);
    true
}

// Typed from 00e75000
/// Drains the renderer's resource recreate list, returning list nodes to the locked pool and invoking each element's recreate virtual.
pub fn renderer_drain_recreate_list(e: &mut Engine, this: Ptr) -> bool {
    let this_addr = this.addr();
    if e.mem.u8(this_addr.wrapping_add(RENDERER_DEVICE_LOST)) != 0 {
        return true;
    }
    while e.mem.u32(this_addr.wrapping_add(RENDERER_RECREATE_COUNT)) != 0 {
        let node = pop_recreate_head(e, this_addr);
        let element = e.mem.u32(node.wrapping_add(8));
        if element != 0 {
            super::texture_palette::add_reference(e, element);
        }
        let held = e.mem.u32(node.wrapping_add(8));
        if held != 0 {
            release_ref(e, held);
            e.mem.set_u32(node.wrapping_add(8), 0);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, Ptr::new(POOL_LOCK), 0)
        );
        e.mem.set_u32(node.wrapping_add(4), 0);
        let free = e.mem.u32(POOL_FREE_LIST);
        e.mem.set_u32(node, free);
        let count = e.mem.u32(POOL_LOCK_COUNT).wrapping_sub(1);
        e.mem.set_u32(POOL_LOCK_COUNT, count);
        e.mem.set_u32(POOL_FREE_LIST, node);
        if count == 0 {
            e.mem.set_u32_release(POOL_LOCK, 0);
        }
        let remaining = e
            .mem
            .u32(this_addr.wrapping_add(RENDERER_RECREATE_COUNT))
            .wrapping_sub(1);
        e.mem
            .set_u32(this_addr.wrapping_add(RENDERER_RECREATE_COUNT), remaining);
        e.vcall(element, 0x50, &args![]);
        release_ref(e, element);
    }
    true
}

// Typed from 00e750e0
/// Draws a single screen/overlay geometry using the renderer's lazily initialized default `NiPropertyState`.
pub fn renderer_draw_single_geometry(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let renderer = this.addr();
    if e.mem.u8(renderer.wrapping_add(RENDERER_DEVICE_LOST)) != 0 {
        return;
    }
    let geometry_addr = geometry.addr();
    if geometry_addr == 0 || e.mem.u32(geometry_addr.wrapping_add(0x10)) == 0 {
        return;
    }
    let missing = e
        .mem
        .u32(renderer.wrapping_add(RENDERER_OWN_PROPERTY_STATE))
        == 0;
    let saved_state = e.mem.u32(renderer.wrapping_add(0xc));
    let saved_effects = e.mem.u32(renderer.wrapping_add(0x10));
    if missing {
        let block = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x1cu32])
            .u32();
        let state = if block != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00a8_9ab0,
                crate::scene::properties::state_new(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        e.mem
            .set_u32(renderer.wrapping_add(RENDERER_OWN_PROPERTY_STATE), state);
        for (which, mask, set) in [
            (0u8, 0xffd7u16, 0x10u16),
            (1u8, 0xfeedu16, 0xedu16),
            (2u8, 0xfffcu16, 0u16),
        ] {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x1c)
            );
            let property = if block != 0 {
                match which {
                    0 => typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a5_f1e0,
                        crate::dispatch::methods::ni_vertex_color_property_construct(e, block)
                    ),
                    1 => typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_91c0,
                        crate::cell_refs::operations::ni_alpha_property_construct(
                            e,
                            Ptr::new(block)
                        )
                    )
                    .addr(),
                    _ => typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a5_f4d0,
                        crate::dispatch::methods::ni_z_buffer_property_construct(e, block)
                    ),
                }
            } else {
                0
            };
            let flags = e.mem.u16(property.wrapping_add(0x18));
            e.mem
                .set_u16(property.wrapping_add(0x18), (flags & mask) | set);
            let state = e
                .mem
                .u32(renderer.wrapping_add(RENDERER_OWN_PROPERTY_STATE));
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_9f50,
                crate::nimain::av_object::property_state_set_property(
                    e,
                    Ptr::new(state),
                    Ptr::new(property)
                )
            );
        }
    }
    let property = e.mem.u32(geometry_addr.wrapping_add(0x14));
    let state = e
        .mem
        .u32(renderer.wrapping_add(RENDERER_OWN_PROPERTY_STATE));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9f50,
        crate::nimain::av_object::property_state_set_property(
            e,
            Ptr::new(state),
            Ptr::new(property)
        )
    );
    let state = e
        .mem
        .u32(renderer.wrapping_add(RENDERER_OWN_PROPERTY_STATE));
    let word = e.mem.u32(renderer.wrapping_add(RENDERER_BATCH_WORD));
    e.mem.set_u32(renderer.wrapping_add(0xc), state);
    let object = e.mem.u32(renderer.wrapping_add(RENDERER_BATCH_OBJECT));
    e.mem.set_u32(renderer.wrapping_add(0x10), 0);
    e.vcall(object, 0x10, &args![word, geometry_addr]);
    typed_call!(
        super::FAMILY,
        0x00e7_4cc0,
        renderer_prepare_geometry_buffers(e, this, geometry)
    );
    e.with_stack(0x50, |e, frame| {
        let local = frame.addr().wrapping_add(0xc);
        let transform = frame.addr().wrapping_add(0x1c);
        let x = e.mem.u32(ZERO_TRANSLATION);
        let z = e.mem.u32(ZERO_TRANSLATION + 8);
        for i in 0..9 {
            let word = e.mem.u32(IDENTITY_ROTATION + i * 4);
            e.mem.set_u32(transform.wrapping_add(i * 4), word);
        }
        e.mem.set_f32(transform.wrapping_add(0x30), 1.0);
        let y = e.mem.u32(ZERO_TRANSLATION + 4);
        e.mem.set_u32(transform.wrapping_add(0x24), x);
        let extra = e.mem.u32(geometry_addr.wrapping_add(0x1c));
        e.mem.set_u32(transform.wrapping_add(0x28), y);
        e.mem.set_u32(transform.wrapping_add(0x2c), z);
        typed_call!(
            crate::shader::FAMILY,
            0x00e7_15a0,
            crate::shader::d3d_renderer_lifecycle::render_geometry_passes(
                e,
                this,
                Ptr::NULL,
                0,
                0,
                transform,
                local,
                extra
            )
        );
    });
    let default = e.mem.u32(DEFAULT_PROPERTY);
    let state = e
        .mem
        .u32(renderer.wrapping_add(RENDERER_OWN_PROPERTY_STATE));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9f50,
        crate::nimain::av_object::property_state_set_property(
            e,
            Ptr::new(state),
            Ptr::new(default)
        )
    );
    e.mem.set_u32(renderer.wrapping_add(0xc), saved_state);
    e.mem.set_u32(renderer.wrapping_add(0x10), saved_effects);
}

// Typed from 00e7df90
/// Builds the 4x4 texture transform matrix at `0126f6d0` for `mode` (`1..=6`) using exact x87 arithmetic.
pub fn build_texture_transform_matrix(e: &mut Engine, mode: u32, matrix: Ptr) -> bool {
    let renderer = if matches!(mode, 1..=3 | 5 | 6) {
        e.global::<u32>(STAGE_RENDERER)
    } else {
        0
    };
    let r_load = |e: &Engine, offset: u32| x87_load32(e.mem.u32(renderer.wrapping_add(offset)));
    let r_m32 = |e: &Engine, offset: u32| x87_m32(e.mem.u32(renderer.wrapping_add(offset)));
    match mode {
        1 => {
            s(
                e,
                0x0126f6d0,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x10)),
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6e0,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x10)),
                        x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa50)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6f0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa64)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6d4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x4)),
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x14)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa48)),
                ),
            );
            s(
                e,
                0x0126f6e4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x14)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x24)),
                ),
            );
            s(
                e,
                0x0126f6f4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x4)),
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa64)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa68)),
                ),
            );
            s(
                e,
                0x0126f6d8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x8)),
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6e8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa50)),
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6f8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa64), m_m32(e, matrix, 0x18)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x8)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f700,
                x87_add(
                    x87_add(
                        x87_add(
                            x87_mul(r_load(e, 0xa74), m_m32(e, matrix, 0x10)),
                            x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa70)),
                        ),
                        x87_mul(r_load(e, 0xa78), m_m32(e, matrix, 0x20)),
                    ),
                    m_m32(e, matrix, 0x30),
                ),
            );
            s(
                e,
                0x0126f704,
                x87_add(
                    x87_add(
                        x87_add(
                            x87_mul(r_load(e, 0xa74), m_m32(e, matrix, 0x14)),
                            x87_mul(r_load(e, 0xa70), m_m32(e, matrix, 0x4)),
                        ),
                        x87_mul(r_load(e, 0xa78), m_m32(e, matrix, 0x24)),
                    ),
                    m_m32(e, matrix, 0x34),
                ),
            );
            s(
                e,
                0x0126f708,
                x87_add(
                    x87_add(
                        x87_add(
                            x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa70)),
                            x87_mul(r_load(e, 0xa74), m_m32(e, matrix, 0x18)),
                        ),
                        x87_mul(r_load(e, 0xa78), m_m32(e, matrix, 0x28)),
                    ),
                    m_m32(e, matrix, 0x38),
                ),
            );
            s(e, 0x0126f6dc, 0.0);
            s(e, 0x0126f6ec, 0.0);
            s(e, 0x0126f6fc, 0.0);
            s(e, 0x0126f70c, 0.0);
        }
        2 => {
            s(
                e,
                0x0126f6d0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa44)),
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6e0,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x10)),
                        x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa50)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6f0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa64)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6d4,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa44)),
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa48)),
                ),
            );
            s(
                e,
                0x0126f6e4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x14)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x24)),
                ),
            );
            s(
                e,
                0x0126f6f4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x4)),
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa64)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa68)),
                ),
            );
            s(
                e,
                0x0126f6d8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x8)),
                        x87_mul(m_load(e, matrix, 0x18), r_m32(e, 0xa44)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6e8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa50)),
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6f8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa64), m_m32(e, matrix, 0x18)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x8)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f700,
                x87_add(
                    x87_add(
                        x87_add(
                            x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa74)),
                            x87_mul(r_load(e, 0xa70), m_m32(e, matrix, 0x0)),
                        ),
                        x87_mul(r_load(e, 0xa78), m_m32(e, matrix, 0x20)),
                    ),
                    m_m32(e, matrix, 0x30),
                ),
            );
            s(
                e,
                0x0126f704,
                x87_add(
                    x87_add(
                        x87_add(
                            x87_mul(r_load(e, 0xa70), m_m32(e, matrix, 0x4)),
                            x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa74)),
                        ),
                        x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa78)),
                    ),
                    m_m32(e, matrix, 0x34),
                ),
            );
            s(
                e,
                0x0126f708,
                x87_add(
                    x87_add(
                        x87_add(
                            x87_mul(r_load(e, 0xa74), m_m32(e, matrix, 0x18)),
                            x87_mul(r_load(e, 0xa70), m_m32(e, matrix, 0x8)),
                        ),
                        x87_mul(r_load(e, 0xa78), m_m32(e, matrix, 0x28)),
                    ),
                    m_m32(e, matrix, 0x38),
                ),
            );
            s(e, 0x0126f6dc, 0.0);
            s(e, 0x0126f6ec, 0.0);
            s(e, 0x0126f6fc, 0.0);
            s(e, 0x0126f70c, 0.0);
        }
        3 => {
            s(
                e,
                0x0126f6d0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa44)),
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6e0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa54)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6f0,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa64), m_m32(e, matrix, 0x10)),
                        x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa60)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6d4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x4)),
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa44)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x24)),
                ),
            );
            s(
                e,
                0x0126f6e4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x4)),
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa54)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa58)),
                ),
            );
            s(
                e,
                0x0126f6f4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa64), m_m32(e, matrix, 0x14)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x24)),
                ),
            );
            s(
                e,
                0x0126f6d8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x8)),
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6e8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x18)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x8)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6f8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa60)),
                        x87_mul(r_load(e, 0xa64), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x28)),
                ),
            );
            s(e, 0x0126f700, m_load(e, matrix, 0x30));
            s(e, 0x0126f704, m_load(e, matrix, 0x34));
            s(e, 0x0126f708, m_load(e, matrix, 0x38));
            s(e, 0x0126f6dc, 0.0);
            s(e, 0x0126f6ec, 0.0);
            s(e, 0x0126f6fc, 0.0);
            s(e, 0x0126f70c, 0.0);
        }
        4 => {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, MATRIX_RESULT, 0, 0x40)
            );
            let half = g_load(e, 0x01016248);
            s(e, 0x0126f6e4, half);
            s(e, 0x0126f6f0, half);
            s(e, 0x0126f700, half);
            s(e, 0x0126f704, half);
        }
        5 => {
            s(
                e,
                0x0126f6d0,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x10)),
                        x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa40)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6e0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa54)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6f0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa64)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6d4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x14)),
                        x87_mul(m_load(e, matrix, 0x4), r_m32(e, 0xa40)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa48)),
                ),
            );
            s(
                e,
                0x0126f6e4,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa54)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa58)),
                ),
            );
            s(
                e,
                0x0126f6f4,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa64)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x24)),
                ),
            );
            s(
                e,
                0x0126f6d8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa40)),
                        x87_mul(r_load(e, 0xa44), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6e8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x8)),
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6f8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x18), r_m32(e, 0xa64)),
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa60)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x28)),
                ),
            );
            s(e, 0x0126f700, m_load(e, matrix, 0x30));
            s(e, 0x0126f704, m_load(e, matrix, 0x34));
            s(e, 0x0126f708, m_load(e, matrix, 0x38));
            s(e, 0x0126f6dc, 0.0);
            s(e, 0x0126f6ec, 0.0);
            s(e, 0x0126f6fc, 0.0);
            s(e, 0x0126f70c, 0.0);
        }
        6 => {
            s(
                e,
                0x0126f6d0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa44)),
                        x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa40)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6e0,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x10)),
                        x87_mul(m_load(e, matrix, 0x0), r_m32(e, 0xa50)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6f0,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x10), r_m32(e, 0xa64)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x0)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x20)),
                ),
            );
            s(
                e,
                0x0126f6d4,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa44)),
                        x87_mul(r_load(e, 0xa40), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa48)),
                ),
            );
            s(
                e,
                0x0126f6e4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x14)),
                        x87_mul(r_load(e, 0xa50), m_m32(e, matrix, 0x4)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x24)),
                ),
            );
            s(
                e,
                0x0126f6f4,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x4)),
                        x87_mul(m_load(e, matrix, 0x14), r_m32(e, 0xa64)),
                    ),
                    x87_mul(m_load(e, matrix, 0x24), r_m32(e, 0xa68)),
                ),
            );
            s(
                e,
                0x0126f6d8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa40)),
                        x87_mul(m_load(e, matrix, 0x18), r_m32(e, 0xa44)),
                    ),
                    x87_mul(r_load(e, 0xa48), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6e8,
                x87_add(
                    x87_add(
                        x87_mul(m_load(e, matrix, 0x8), r_m32(e, 0xa50)),
                        x87_mul(r_load(e, 0xa54), m_m32(e, matrix, 0x18)),
                    ),
                    x87_mul(r_load(e, 0xa58), m_m32(e, matrix, 0x28)),
                ),
            );
            s(
                e,
                0x0126f6f8,
                x87_add(
                    x87_add(
                        x87_mul(r_load(e, 0xa64), m_m32(e, matrix, 0x18)),
                        x87_mul(r_load(e, 0xa60), m_m32(e, matrix, 0x8)),
                    ),
                    x87_mul(r_load(e, 0xa68), m_m32(e, matrix, 0x28)),
                ),
            );
            s(e, 0x0126f700, m_load(e, matrix, 0x30));
            s(e, 0x0126f704, m_load(e, matrix, 0x34));
            s(e, 0x0126f708, m_load(e, matrix, 0x38));
            s(e, 0x0126f6dc, 0.0);
            s(e, 0x0126f6ec, 0.0);
            s(e, 0x0126f6fc, 0.0);
            s(e, 0x0126f70c, 0.0);
        }
        _ => return false,
    }
    true
}

// Typed from 00e7e7c0
/// Vector/scalar deleting destructor for `0x68`-byte texture-stage elements, releasing global shader constants and stage entries.
pub fn stage_element_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    if flags & 2 == 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_de30,
            super::dx9_buffer_data::texture_stage_destruct(e, this)
        );
        if flags & 1 != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1460,
                crate::crt::ni_file::free_sized(e, this.addr(), STAGE_ELEMENT_SIZE)
            );
        }
        return this;
    }
    let block = this.addr().wrapping_sub(4);
    let count = e.mem.u32(block) as i32;
    let mut index = count.wrapping_sub(1);
    while index >= 0 {
        let element = this
            .addr()
            .wrapping_add((index as u32).wrapping_mul(STAGE_ELEMENT_SIZE));
        let object = e.mem.u32(element.wrapping_add(0x18));
        if object != 0 {
            let handle = e.mem.u32(object.wrapping_add(8));
            if handle != e.global::<u32>(EMPTY_STRING) {
                e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
            }
            let handle = e.mem.u32(object.wrapping_add(8));
            e.with_stack(4, |e, copy| {
                e.mem.set_u32(copy.addr(), handle);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00aa_04e0,
                    crate::nimain::shader_factory::release_global_shader_constant(e, copy)
                );
                let copy = e.mem.u32(copy.addr());
                if copy != e.global::<u32>(EMPTY_STRING) {
                    e.call(INTERLOCKED_DECREMENT, &args![copy.wrapping_sub(8)]);
                }
            });
        }
        let entry = e.mem.u32(element.wrapping_add(0x10));
        typed_call!(
            crate::shader::FAMILY,
            0x00e8_9670,
            crate::shader::d3d_stage_state_pool::stage_state_pool_release(e, Ptr::new(entry))
        );
        index -= 1;
    }
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1490,
            crate::crt::ni_file::free(e, block);
            words block;
            unused STAGE_ELEMENT_SIZE
        );
    }
    Ptr::new(block)
}

// Typed from 00e7e880
/// Allocates and vector-constructs an array of `count` `0x68`-byte stage elements using constructor `00e7dc60`.
pub fn stage_element_array_new(e: &mut Engine, count: u32) -> Ptr {
    let bytes = array_bytes(count);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1420,
        crate::crt::ni_file::allocate_kind_2(e, bytes)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, count);
    let first = block.wrapping_add(4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            first,
            STAGE_ELEMENT_SIZE,
            count as i32,
            ELEMENT_CONSTRUCTOR_E7DC60
        )
    );
    Ptr::new(first)
}

// Typed from 00e7ec60
/// Recursively destroys a linked list of stage-array nodes (`00e7e7c0` with flags 3) and frees child nodes via `MemoryManager`.
pub fn stage_node_list_destroy(e: &mut Engine, this: Ptr) {
    let first = e.mem.u32(this.addr());
    if first != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_e7c0,
            stage_element_deleting_destructor(e, Ptr::new(first), 3)
        );
    }
    let next = e.mem.u32(this.addr().wrapping_add(8));
    if next != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_ec60,
            stage_node_list_destroy(e, Ptr::new(next))
        );
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, next]);
    }
}

// Typed from 00e80390
/// Allocates and vector-constructs an array of `count` `0x68`-byte pass elements using constructor `00e800f0`.
pub fn pass_element_array_new(e: &mut Engine, count: u32) -> u32 {
    let block = if count == 0 {
        e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 4u32])
            .u32()
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1420,
            crate::crt::ni_file::allocate_kind_2(e, array_bytes(count))
        )
    };
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let first = block.wrapping_add(4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            first,
            STAGE_ELEMENT_SIZE,
            count as i32,
            ELEMENT_CONSTRUCTOR_E800F0
        )
    );
    first
}

/// Render functions from `unplaced-b` Group B5, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e6_8010, source_texture_create_surf(Ptr, Ptr) -> bool),
        entry!(
            0x00e6_8150,
            copy_pixel_data_to_surface_level(Ptr, u32, Ptr, u32)
        ),
        entry!(
            0x00e6_82b0,
            source_texture_create_surf_persistent(Ptr, Ptr, u32) -> bool
        ),
        entry!(
            0x00e6_83d0,
            copy_persistent_data_to_surface_level(Ptr, u32, Ptr, u32)
        ),
        entry!(0x00e6_8530, source_texture_init_from_d3d(Ptr, Ptr) -> bool),
        entry!(0x00e6_8870, source_texture_copy_to_surface(Ptr, Ptr)),
        entry!(
            0x00e6_8920,
            source_texture_copy_persistent_to_surface(Ptr, Ptr)
        ),
        entry!(0x00e6_89d0, source_texture_update(Ptr)),
        entry!(
            0x00e6_8a80,
            source_texture_load_binary(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00e6_8ef0, source_texture_create_data(Ptr, Ptr) -> Ptr),
        entry!(0x00e7_4c00, renderer_check_device_status(Ptr) -> bool),
        entry!(0x00e7_4cc0, renderer_prepare_geometry_buffers(Ptr, Ptr)),
        entry!(0x00e7_4dc0, renderer_flush_resource_queue(Ptr) -> bool),
        entry!(0x00e7_5000, renderer_drain_recreate_list(Ptr) -> bool),
        entry!(0x00e7_50e0, renderer_draw_single_geometry(Ptr, Ptr)),
        entry!(
            0x00e7_df90,
            build_texture_transform_matrix(u32, Ptr) -> bool
        ),
        entry!(
            0x00e7_e7c0,
            stage_element_deleting_destructor(Ptr, u8) -> Ptr
        ),
        entry!(0x00e7_e880, stage_element_array_new(u32) -> Ptr),
        entry!(0x00e7_ec60, stage_node_list_destroy(Ptr)),
        entry!(0x00e8_0390, pass_element_array_new(u32) -> u32),
    ]
}
