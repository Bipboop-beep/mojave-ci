//! `NiDX9RenderedTextureData`, `NiDX9RenderedCubeMapData`, `NiDX9DynamicTextureData`,
//! `NiDX9ErrorShader`, `NiDX9TextureManager`, and `NiDX9PersistentSrcTextureRendererData`
//! (`run_00e8f190`, `gamebryo-063`, 26 functions).

use super::d3d_shader_declaration::{bits_to_i32, i32_to_bits};
use crate::nimain::helpers::{
    assign_ref_counted, low_u8, name_release, ni_new, ni_sized_delete, INTERLOCKED_DECREMENT,
    INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use engine_core::native_draw::{self, NewTexture};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_DX9_RENDERED_TEXTURE_DATA_VTABLE: u32 = 0x010f_02fc;
const NI_DX9_RENDERED_CUBE_MAP_DATA_VTABLE: u32 = 0x010f_049c;
const NI_DX9_DYNAMIC_TEXTURE_DATA_VTABLE: u32 = 0x010f_05ec;
const NI_DX9_ERROR_SHADER_VTABLE: u32 = 0x010f_0764;
const NI_DX9_TEXTURE_MANAGER_VTABLE: u32 = 0x010f_086c;
const PERSISTENT_SRC_TEXTURE_RENDERER_DATA_VTABLE: u32 = 0x010f_099c;

const ERROR_SHADER_RTTI: u32 = 0x0126_f9f0;
const ERROR_PASS_GLOBAL: u32 = 0x0126_f74c;
const RENDERER_SINGLETON: u32 = 0x011f_4748;
const SOURCE_KIND_GLOBAL: u32 = 0x011f_444c;
const POOL_FLAG_GLOBAL: u32 = 0x0126_f0d0;
const TARGET_BYTES_GLOBAL: u32 = 0x0126_f9e0;
const TARGET_PADDING_GLOBAL: u32 = 0x0126_f9e4;
const IID_DIRECT3D_TEXTURE: u32 = 0x0110_1014;
const ERROR_SHADER_NAME: u32 = 0x010f_0854;
const MINUS_32767_DOUBLE: u32 = 0x0109_ed88;
const SCALE_127_DOUBLE: u32 = 0x0102_dfe0;
const TENTH_DOUBLE: u32 = 0x0101_ffa0;
const RAND_MAX_DOUBLE: u32 = 0x0102_9790;
const ONE_DOUBLE: u32 = 0x0101_2070;

const CREATE_SURFACE_FAILED: u32 = 0x010f_03b0;
const BUFFER_DATA_FAILED: u32 = 0x010f_03f8;
const QUERY_FAILED: u32 = 0x010f_0440;
const CREATE_CUBE_SURF_FAILED: u32 = 0x010f_0550;
const CREATE_CUBE_FACE_FAILED: u32 = 0x010f_0598;
const DYNAMIC_SURF_FAILED: u32 = 0x010f_06b0;
const TILED_DYNAMIC_FAILED: u32 = 0x010f_06f8;
const BUFFER_DATA_FAILED_ARG: u32 = 0x0101_1584;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const RENDERER_DEVICE: u32 = 0x288;
const RENDERED_TEXTURE_DATA_SIZE: u32 = 0x70;
const DYNAMIC_TEXTURE_DATA_SIZE: u32 = 0x74;
const ERROR_SHADER_SIZE: u32 = 0x40;
const TEXTURE_MANAGER_SIZE: u32 = 0x10;
const PERSISTENT_RENDERER_DATA_SIZE: u32 = 0x94;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const TRANSFORM_WORDS: u32 = 0x0d;
const DEFAULT_D3D_FORMAT: u32 = 0x16;
const CUBE_FACE_COUNT: u32 = 6;
const TARGET_PAGE_SIZE: u32 = 0x1000;
const TARGET_PAGE_MASK: u32 = 0xffff_f000;
const DYNAMIC_USAGE: u32 = 0x200;

const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_QUERY_INTERFACE: u32 = 0x00;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_CREATE_TEXTURE: u32 = 0x5c;
const SLOT_CREATE_CUBE_TEXTURE: u32 = 0x64;
const SLOT_CREATE_RENDER_TARGET: u32 = 0x70;
const SLOT_DECL_SET_ENTRY: u32 = 0x8c;
const SLOT_TEXTURE_WIDTH: u32 = 0x94;
const SLOT_TEXTURE_HEIGHT: u32 = 0x98;
const SLOT_DATA_D3D_TEXTURE: u32 = 0x9c;
const SLOT_TEXTURE_GROUP: u32 = 0xa4;
const SLOT_RENDERER_CREATE_SOURCE: u32 = 0x13c;
const SLOT_RENDERER_REMOVE_CUBE_MAP: u32 = 0x158;
const SLOT_RENDERER_REMOVE_RENDERED: u32 = 0x15c;
const SLOT_RENDERER_REMOVE_DYNAMIC: u32 = 0x160;

pub(super) fn report_fmt(e: &mut Engine, format: u32, arg: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e);
        words format, arg
    );
}

pub(super) fn error_text(e: &mut Engine, code: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00e8_9d50,
        super::d3d_fragment_shader::xenon_error_string(e, code)
    )
}

pub(super) fn count_page_padded_memory(
    e: &mut Engine,
    bytes_global: u32,
    padding_global: u32,
    bytes: u32,
) {
    let total = e.mem.u32(bytes_global).wrapping_add(bytes);
    e.mem.set_u32(bytes_global, total);
    let page = bytes & TARGET_PAGE_MASK;
    let padding = if page == bytes {
        0
    } else {
        page.wrapping_sub(bytes).wrapping_add(TARGET_PAGE_SIZE)
    };
    let total = e.mem.u32(padding_global).wrapping_add(padding);
    e.mem.set_u32(padding_global, total);
}

fn count_target_memory(e: &mut Engine, bytes: u32) {
    count_page_padded_memory(e, TARGET_BYTES_GLOBAL, TARGET_PADDING_GLOBAL, bytes);
}

fn construct_texture_data(e: &mut Engine, this: u32, texture: u32, renderer: u32) {
    let _: Ptr = typed_call!(
        super::FAMILY,
        0x00e8_a260,
        super::d3d_texture_data::texture_data_construct(e, Ptr::new(this), texture, renderer)
    );
}

fn destruct_texture_data(e: &mut Engine, this: u32) {
    typed_call!(
        super::FAMILY,
        0x00e8_a2b0,
        super::d3d_texture_data::texture_data_destruct(e, Ptr::new(this))
    );
}

fn pick_format(e: &mut Engine, request: u32, table: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00e8_9ed0,
        super::d3d_texture_data::pick_pixel_format(e, Ptr::new(request), Ptr::new(table))
    )
}

fn random_channel(e: &mut Engine) -> u8 {
    let value = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
    let divisor = f64::from_bits(e.mem.u64(MINUS_32767_DOUBLE));
    let scale = f64::from_bits(e.mem.u64(SCALE_127_DOUBLE));
    let ratio = x87_store32(x87_div(f64::from(value), divisor));
    let scaled = x87_mul(x87_load32(ratio), scale);
    0x80u8.wrapping_sub(low_u8(i32_to_bits(fistp_chop(scaled))))
}

// Typed from 00e8fd60
pub fn rendered_texture_data_construct(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    renderer: u32,
    _unused_2: u32,
) -> Ptr {
    construct_texture_data(e, this.addr(), texture, renderer);
    e.mem
        .set_u32(this.addr(), NI_DX9_RENDERED_TEXTURE_DATA_VTABLE);
    this
}

fn release_rendered_texture_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let renderer = e.mem.u32(base.wrapping_add(0x60));
    let texture = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(base, NI_DX9_RENDERED_TEXTURE_DATA_VTABLE);
    e.vcall(renderer, SLOT_RENDERER_REMOVE_RENDERED, &args![texture]);
    let surface = e.mem.u32(base.wrapping_add(0x6c));
    if surface != 0 {
        e.vcall(surface, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(0x6c), 0);
    }
    destruct_texture_data(e, base);
}

// Typed from 00e8fd80
pub fn rendered_texture_data_destruct(e: &mut Engine, this: Ptr) {
    release_rendered_texture_data(e, this);
}

// Typed from 00e8fdc0
pub fn rendered_texture_data_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    release_rendered_texture_data(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDERED_TEXTURE_DATA_SIZE);
    }
    this
}

// Typed from 00e8fe10
pub fn rendered_texture_data_create_surf(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    kind: u32,
) -> u32 {
    let base = this.addr();
    if texture == 0 {
        return 0;
    }
    let width = e.vcall(texture, SLOT_TEXTURE_WIDTH, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0xc), width);
    let height = e.vcall(texture, SLOT_TEXTURE_HEIGHT, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0x10), height);
    e.mem.set_u32(base.wrapping_add(0x68), 1);
    e.with_stack(0x10, |e, frame| {
        let made = frame.addr();
        let preferences = made + 4;
        for word in 0..3u32 {
            let value = e.mem.u32(texture.wrapping_add(0x18 + 4 * word));
            e.mem.set_u32(preferences + 4 * word, value);
        }
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let pixel_format = pick_format(e, preferences, renderer.wrapping_add(0x758));
        for word in 0..PIXEL_FORMAT_WORDS {
            let value = e.mem.u32(pixel_format.wrapping_add(4 * word));
            e.mem.set_u32(base.wrapping_add(0x14 + 4 * word), value);
        }
        let mut format = e.mem.u32(pixel_format.wrapping_add(0xc));
        let (usage, pool) = if e.mem.u8(texture.wrapping_add(0x40)) != 0 {
            (1u32, 0u32)
        } else {
            (0, u32::from(e.mem.u8(POOL_FLAG_GLOBAL) == 0))
        };
        if e.mem.u8(texture.wrapping_add(0x41)) != 0 {
            format = e.mem.u32(texture.wrapping_add(0x44));
        }
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
        e.mem.set_u32(made, 0);
        let mut surface_result = 0u32;
        if kind != 0 {
            let samples = typed_call!(
                super::FAMILY,
                0x00e7_ccf0,
                super::d3d_system_desc::multisample_type_from_kind(e, kind)
            );
            let width = e.mem.u32(base.wrapping_add(0xc));
            let height = e.mem.u32(base.wrapping_add(0x10));
            surface_result = e
                .vcall(
                    device,
                    SLOT_CREATE_RENDER_TARGET,
                    &args![
                        width,
                        height,
                        format,
                        samples,
                        0u32,
                        0u32,
                        base.wrapping_add(0x6c),
                        0u32
                    ],
                )
                .u32();
        }
        let width = e.mem.u32(base.wrapping_add(0xc));
        let height = e.mem.u32(base.wrapping_add(0x10));
        // Kept on the device vtable rather than `native_draw::make_texture` because
        // `rendered_texture_data_create` queries and releases COM interfaces on the returned texture.
        let texture_result = e
            .vcall(
                device,
                SLOT_CREATE_TEXTURE,
                &args![width, height, 1u32, usage, format, pool, made, 0u32],
            )
            .u32();
        let result = surface_result | texture_result;
        if bits_to_i32(result) < 0 {
            let name = error_text(e, result);
            report_fmt(e, CREATE_SURFACE_FAILED, name);
            e.mem.set_u32(base.wrapping_add(0x64), 0);
            e.mem.set_u32(base.wrapping_add(0x6c), 0);
            return 0;
        }
        let made = e.mem.u32(made);
        e.mem.set_u32(base.wrapping_add(0x64), made);
        pixel_format
    })
}

// Typed from 00e8ff60
pub fn rendered_texture_data_create(e: &mut Engine, texture: u32, word: u32, kind: u32) -> u32 {
    let block = ni_new(e, RENDERED_TEXTURE_DATA_SIZE);
    let data = if block != 0 {
        construct_texture_data(e, block, texture, word);
        e.mem.set_u32(block, NI_DX9_RENDERED_TEXTURE_DATA_VTABLE);
        block
    } else {
        0
    };
    if typed_call!(
        super::FAMILY,
        0x00e8_fe10,
        rendered_texture_data_create_surf(e, Ptr::new(data), texture, kind)
    ) == 0
    {
        if data != 0 {
            e.vcall(data, SLOT_DELETE, &args![1u32]);
        }
        return 0;
    }
    let owner = e.mem.u32(data.wrapping_add(8));
    e.mem.set_u32(owner.wrapping_add(0x24), data);
    let direct3d_texture = e.vcall(data, SLOT_DATA_D3D_TEXTURE, &args![]).u32();
    let group = e.vcall(texture, SLOT_TEXTURE_GROUP, &args![]).u32();
    e.with_stack(8, |e, frame| {
        let queried = frame.addr();
        let group_word = queried + 4;
        e.mem.set_u32(group_word, group);
        e.mem.set_u32(queried, 0);
        let result = e
            .vcall(
                direct3d_texture,
                SLOT_COM_QUERY_INTERFACE,
                &args![IID_DIRECT3D_TEXTURE, queried],
            )
            .i32();
        if result < 0 {
            let name = error_text(e, i32_to_bits(result));
            report_fmt(e, QUERY_FAILED, name);
            e.vcall(data, SLOT_DELETE, &args![1u32]);
            return 0;
        }
        let surface_word = e.mem.u32(data.wrapping_add(0x6c));
        let queried_texture = e.mem.u32(queried);
        let made = typed_call!(
            crate::render::FAMILY,
            0x00e7_d250,
            crate::render::dx9_buffer_data::texture_buffer_data_create(
                e,
                queried_texture,
                Ptr::new(group_word),
                kind,
                surface_word,
            )
        );
        let queried_texture = e.mem.u32(queried);
        if queried_texture != 0 {
            e.vcall(queried_texture, SLOT_COM_RELEASE, &args![]);
        }
        if made == 0 {
            report_fmt(e, BUFFER_DATA_FAILED, BUFFER_DATA_FAILED_ARG);
            e.vcall(data, SLOT_DELETE, &args![1u32]);
            return 0;
        }
        data
    })
}

// Typed from 00e90080
pub fn rendered_cube_map_data_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let renderer = e.mem.u32(base.wrapping_add(0x60));
    let texture = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(base, NI_DX9_RENDERED_CUBE_MAP_DATA_VTABLE);
    e.vcall(renderer, SLOT_RENDERER_REMOVE_CUBE_MAP, &args![texture]);
    typed_call!(
        super::FAMILY,
        0x00e8_fd80,
        rendered_texture_data_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, RENDERED_TEXTURE_DATA_SIZE);
    }
    this
}

// Typed from 00e900c0
pub fn rendered_cube_map_data_create_surf(e: &mut Engine, this: Ptr, texture: u32) -> u32 {
    let base = this.addr();
    if texture == 0 {
        return 0;
    }
    let size = e.vcall(texture, SLOT_TEXTURE_WIDTH, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0x10), size);
    e.mem.set_u32(base.wrapping_add(0xc), size);
    e.mem.set_u32(base.wrapping_add(0x68), 1);
    e.with_stack(0x10, |e, words| {
        let request = words.addr();
        let out = request + 0xc;
        for word in 0..3u32 {
            let value = e.mem.u32(texture.wrapping_add(0x18 + 4 * word));
            e.mem.set_u32(request + 4 * word, value);
        }
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let format = pick_format(e, request, renderer.wrapping_add(0x808));
        let mut d3d_format = e.mem.u32(format.wrapping_add(0xc));
        if e.mem.u8(texture.wrapping_add(0x41)) != 0 {
            d3d_format = e.mem.u32(texture.wrapping_add(0x44));
        }
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
        let size = e.mem.u32(base.wrapping_add(0xc));
        e.mem.set_u32(out, 0);
        let result = e
            .vcall(
                device,
                SLOT_CREATE_CUBE_TEXTURE,
                &args![size, 1u32, 1u32, d3d_format, 0u32, out, 0u32],
            )
            .i32();
        if result < 0 {
            let text = error_text(e, i32_to_bits(result));
            report_fmt(e, CREATE_CUBE_SURF_FAILED, text);
            e.mem.set_u32(base.wrapping_add(0x64), 0);
            return 0;
        }
        let cube = e.mem.u32(out);
        e.mem.set_u32(base.wrapping_add(0x64), cube);
        format
    })
}

// Typed from 00e901a0
pub fn rendered_cube_map_data_create(e: &mut Engine, texture: u32, renderer: u32) -> u32 {
    let block = ni_new(e, RENDERED_TEXTURE_DATA_SIZE);
    let data = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_fd60,
            rendered_texture_data_construct(e, Ptr::new(block), texture, renderer, 0)
        );
        e.mem.set_u32(block, NI_DX9_RENDERED_CUBE_MAP_DATA_VTABLE);
        block
    } else {
        0
    };
    let format = typed_call!(
        super::FAMILY,
        0x00e9_00c0,
        rendered_cube_map_data_create_surf(e, Ptr::new(data), texture)
    );
    if format == 0 {
        if data != 0 {
            e.vcall(data, SLOT_DELETE, &args![1u32]);
        }
        return 0;
    }
    let owner = e.mem.u32(data.wrapping_add(8));
    e.mem.set_u32(owner.wrapping_add(0x24), data);
    let mut first = 0u32;
    let result = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        for face in 0..CUBE_FACE_COUNT {
            e.vcall(data, SLOT_DATA_D3D_TEXTURE, &args![]);
            let word = e.mem.u32(texture.wrapping_add(0x4c + 4 * face));
            let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
            e.mem.set_u32(slot, word);
            let answer = e.vcall(data, SLOT_DATA_D3D_TEXTURE, &args![]).u32();
            let made = typed_call!(
                crate::render::FAMILY,
                0x00e7_d390,
                crate::render::dx9_buffer_data::texture_buffer_data_create_cube_face(
                    e,
                    answer,
                    face,
                    first,
                    device,
                    Ptr::new(slot),
                )
            );
            if made == 0 {
                report_fmt(e, CREATE_CUBE_FACE_FAILED, BUFFER_DATA_FAILED_ARG);
                e.vcall(data, SLOT_DELETE, &args![1u32]);
                return false;
            }
            if first == 0 {
                first = made;
            }
        }
        true
    });
    if !result {
        return 0;
    }
    let bytes_per_pixel = u32::from(e.mem.u8(format.wrapping_add(1)) >> 3);
    let bytes = bytes_per_pixel
        .wrapping_mul(e.mem.u32(data.wrapping_add(0x10)))
        .wrapping_mul(e.mem.u32(data.wrapping_add(0xc)))
        .wrapping_mul(CUBE_FACE_COUNT);
    count_target_memory(e, bytes);
    data
}

// Typed from 00e902d0
pub fn dynamic_texture_data_get_surface(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x6c))
}

// Typed from 00e902e0
pub fn dynamic_texture_data_get_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x70))
}

// Typed from 00e902f0
pub fn dynamic_texture_data_set_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x70), value);
}

// Typed from 00e90300
pub fn dynamic_texture_data_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let renderer = e.mem.u32(base.wrapping_add(0x60));
    let texture = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(base, NI_DX9_DYNAMIC_TEXTURE_DATA_VTABLE);
    e.vcall(renderer, SLOT_RENDERER_REMOVE_DYNAMIC, &args![texture]);
    destruct_texture_data(e, base);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, DYNAMIC_TEXTURE_DATA_SIZE);
    }
    this
}

// Typed from 00e90340
pub fn dynamic_texture_data_create_surf(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    dynamic: u8,
) -> u32 {
    let base = this.addr();
    if texture == 0 {
        return 0;
    }
    let width = e.vcall(texture, SLOT_TEXTURE_WIDTH, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0xc), width);
    let height = e.vcall(texture, SLOT_TEXTURE_HEIGHT, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0x10), height);
    e.mem.set_u32(base.wrapping_add(0x68), 1);
    e.with_stack(0x10, |e, words| {
        let request = words.addr();
        let out = request + 0xc;
        for word in 0..3u32 {
            let value = e.mem.u32(texture.wrapping_add(0x18 + 4 * word));
            e.mem.set_u32(request + 4 * word, value);
        }
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let format = pick_format(e, request, renderer.wrapping_add(0x700));
        for word in 0..PIXEL_FORMAT_WORDS {
            let value = e.mem.u32(format.wrapping_add(4 * word));
            e.mem.set_u32(base.wrapping_add(0x14 + 4 * word), value);
        }
        let renderer = e.mem.u32(base.wrapping_add(0x60));
        let d3d_format = e.mem.u32(format.wrapping_add(0xc));
        let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
        let create = |e: &mut Engine, usage: u32, pool: u32| {
            let width = e.mem.u32(base.wrapping_add(0xc));
            let height = e.mem.u32(base.wrapping_add(0x10));
            let new = NewTexture {
                cube: false,
                width,
                height,
                levels: 1,
                usage,
                format: d3d_format,
                pool,
                shared: 0,
            };
            native_draw::make_texture(e, device, new, out).i32()
        };
        let fail = |e: &mut Engine, result: i32, at: u32| {
            let text = error_text(e, i32_to_bits(result));
            report_fmt(e, DYNAMIC_SURF_FAILED, text);
            e.mem.set_u32(base.wrapping_add(at), 0);
        };
        e.mem.set_u32(out, 0);
        let result = create(e, if dynamic != 0 { DYNAMIC_USAGE } else { 0 }, 0);
        if result < 0 {
            fail(e, result, 0x64);
            return 0;
        }
        let made = e.mem.u32(out);
        e.mem.set_u32(base.wrapping_add(0x64), made);
        if dynamic != 0 {
            return format;
        }
        e.mem.set_u32(out, 0);
        let result = create(e, 0, 2);
        if result < 0 {
            fail(e, result, 0x6c);
            return 0;
        }
        let made = e.mem.u32(out);
        e.mem.set_u32(base.wrapping_add(0x6c), made);
        format
    })
}

// Typed from 00e904c0
pub fn dynamic_texture_data_create(e: &mut Engine, texture: u32) -> u32 {
    if e.mem.u8(texture.wrapping_add(0x38)) != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e);
            words TILED_DYNAMIC_FAILED
        );
        return 0;
    }
    let renderer = e.mem.u32(RENDERER_SINGLETON);
    let block = ni_new(e, DYNAMIC_TEXTURE_DATA_SIZE);
    let data = if block != 0 {
        construct_texture_data(e, block, texture, renderer);
        e.mem.set_u32(block, NI_DX9_DYNAMIC_TEXTURE_DATA_VTABLE);
        e.mem.set_u32(block.wrapping_add(0x6c), 0);
        e.mem.set_u8(block.wrapping_add(0x70), 0);
        block
    } else {
        0
    };
    let flag = e.mem.u8(renderer.wrapping_add(0x6f5));
    if typed_call!(
        super::FAMILY,
        0x00e9_0340,
        dynamic_texture_data_create_surf(e, Ptr::new(data), texture, flag)
    ) == 0
    {
        if data != 0 {
            e.vcall(data, SLOT_DELETE, &args![1u32]);
        }
        return 0;
    }
    let owner = e.mem.u32(data.wrapping_add(8));
    e.mem.set_u32(owner.wrapping_add(0x24), data);
    data
}

// Typed from 00e90550
pub fn error_shader_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    ERROR_SHADER_RTTI
}

// Typed from 00e90560
pub fn error_shader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_DX9_ERROR_SHADER_VTABLE);
    e.mem.set_u32(ERROR_PASS_GLOBAL, 0);
    typed_call!(
        super::FAMILY,
        0x00e8_06c0,
        super::d3d_shader::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), ERROR_SHADER_SIZE);
    }
    this
}

// Typed from 00e90590
#[allow(clippy::too_many_arguments)]
pub fn error_shader_pre_process_pipeline(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) -> u32 {
    let base = this.addr();
    let red = random_channel(e);
    let green = random_channel(e);
    let blue = random_channel(e);
    let colour = (((u32::from(red) | 0xffff_ff00) << 8) | u32::from(green)) << 8 | u32::from(blue);
    for (state, value) in [(0x3cu32, colour), (0x1d, 0), (0x1b, 0), (0xf, 0), (0x34, 0)] {
        let holder = e.mem.u32(base.wrapping_add(0x3c));
        if e.mem.u32(holder.wrapping_add(0x30)) == 0 {
            let group = typed_call!(
                super::FAMILY,
                0x00e7_f5d0,
                super::d3d_render_state_group::render_state_group_get_free(e)
            );
            e.mem.set_u32(holder.wrapping_add(0x30), group);
        }
        let group = e.mem.u32(holder.wrapping_add(0x30));
        typed_call!(
            super::FAMILY,
            0x00e7_f430,
            super::d3d_render_state_group::render_state_group_set_state(
                e,
                Ptr::new(group),
                state,
                value,
                1u8,
            )
        );
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_f3e0,
        crate::nimain::shader::stub_ret_0_7(
            e, this, first, second, third, fourth, fifth, sixth, seventh,
        )
    )
}

// Typed from 00e90760
#[allow(clippy::too_many_arguments)]
pub fn error_shader_setup_transformations(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    _unused_1: u32,
    _unused_2: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    transform: u32,
    bound: u32,
) -> u32 {
    e.with_stack(TRANSFORM_WORDS * 4, |e, copy| {
        let copy = copy.addr();
        for word in 0..TRANSFORM_WORDS {
            let value = e.mem.u32(transform.wrapping_add(4 * word));
            e.mem.set_u32(copy + 4 * word, value);
        }
        let tenth = f64::from_bits(e.mem.u64(TENTH_DOUBLE));
        let radius = x87_load32(e.mem.u32(bound.wrapping_add(0xc)));
        let scale = x87_store32(x87_mul(radius, tenth));
        let rand_max = f64::from_bits(e.mem.u64(RAND_MAX_DOUBLE));
        let one = f64::from_bits(e.mem.u64(ONE_DOUBLE));
        for axis in 0..3u32 {
            let value = f64::from(typed_call!(
                crate::crt::FAMILY,
                0x00ec_adb8,
                crate::crt::math::rand(e)
            ));
            let ratio = x87_sub(x87_div(x87_add(value, value), rand_max), one);
            let ratio = x87_load32(x87_store32(ratio));
            let at = copy + 0x24 + 4 * axis;
            let moved = x87_add(x87_mul(ratio, x87_m32(scale)), x87_m32(e.mem.u32(at)));
            e.mem.set_u32(at, x87_store32(moved));
        }
        typed_call!(
            super::FAMILY,
            0x00e8_07d0,
            super::d3d_shader::setup_transform(
                e, this, first, 0, 0, fourth, fifth, sixth, copy, bound,
            )
        )
    })
}

// Typed from 00e90850
pub fn error_shader_create_stages_and_passes(e: &mut Engine, this: Ptr) -> u8 {
    let base = this.addr();
    e.with_stack(8, |e, locals| {
        let pass_slot = locals.addr();
        let group_slot = locals.addr() + 4;
        e.mem.set_u32(pass_slot, 0);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_04d0,
            crate::shader::decal_passes::new_pass(e, crate::word_as(pass_slot))
        );
        let pass = e.mem.u32(pass_slot);
        e.mem.set_u32(base + 0x3c, pass);
        e.mem.set_u32(group_slot, 0);
        typed_call!(
            super::FAMILY,
            0x00e7_edf0,
            super::d3d_shader_declaration::create_new_stage(e, Ptr::new(group_slot))
        );
        let group = e.mem.u32(group_slot);
        e.mem.set_u32(group + 4, 0);
        e.mem.set_u32(group + 8, 0);
        let states = |e: &mut Engine, state: u32, value: u32| {
            let target = e.mem.u32(group + 0x10);
            typed_call!(
                super::FAMILY,
                0x00e8_8fc0,
                super::d3d_stage_state_pool::stage_state_set_render_state(
                    e,
                    Ptr::new(target),
                    state,
                    value,
                    0u8,
                )
            );
        };
        let samplers = |e: &mut Engine, state: u32, value: u32| {
            let target = e.mem.u32(group + 0x10);
            typed_call!(
                leaf::FAMILY,
                0x00e8_90c0,
                leaf::set_state_slot(e, target, state, value, 0u32, 0u32)
            );
        };
        states(e, 1, 2);
        states(e, 2, 3);
        states(e, 4, 2);
        states(e, 5, 3);
        states(e, 0xb, 0);
        samplers(e, 1, 3);
        samplers(e, 2, 3);
        samplers(e, 5, 2);
        samplers(e, 6, 2);
        samplers(e, 7, 0);
        e.mem.set_u8(group + 0x5e, 0);
        states(e, 0x18, 0);
        let pass = e.mem.u32(pass_slot);
        let stage = e.mem.u32(pass.wrapping_add(0x14));
        typed_call!(
            super::FAMILY,
            0x00e8_02b0,
            super::d3d_pass::set_stage(e, Ptr::new(pass), stage, Ptr::new(group))
        );
        let group = e.mem.u32(group_slot);
        let pass = e.mem.u32(pass_slot);
        e.mem.set_u32(ERROR_PASS_GLOBAL, pass);
        if group != 0 {
            let count = e.mem.u32(group + 0x60).wrapping_sub(1);
            e.mem.set_u32(group + 0x60, count);
            if count == 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00e7_ecd0,
                    crate::dispatch::runtime_objects::ni_fixed_string_update_body(
                        e,
                        Ptr::new(group),
                    )
                );
            }
        }
        let pass = e.mem.u32(pass_slot);
        if pass != 0 {
            let count = e.mem.u32(pass + 0x64).wrapping_sub(1);
            e.mem.set_u32(pass + 0x64, count);
            if count == 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e8_0190,
                    super::d3d_pass::delete_or_recycle(e, Ptr::new(pass))
                );
            }
        }
    });
    1
}

// Typed from 00e90970
pub fn error_shader_create_declaration(e: &mut Engine, this: Ptr) -> u8 {
    let base = this.addr();
    let word = e.mem.u32(base.wrapping_add(0x18));
    let made = typed_call!(
        super::FAMILY,
        0x00e7_6700,
        super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(word), 1, 1)
    )
    .addr();
    assign_ref_counted(e, base.wrapping_add(0x28), made);
    let held = e.mem.u32(base.wrapping_add(0x28));
    e.vcall(
        held,
        SLOT_DECL_SET_ENTRY,
        &args![0u32, 0u32, 0u32, 2u32, 0u32],
    );
    1
}

// Typed from 00e909e0
pub fn error_shader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00e8_18a0,
        super::d3d_render_state_group::shader_interface_construct(e, this)
    );
    e.mem.set_u8(base.wrapping_add(0x24), 0);
    e.mem.set_u8(base.wrapping_add(0x25), 0);
    for offset in [0x28u32, 0x2c, 0x30, 0x34, 0x38] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base, NI_DX9_ERROR_SHADER_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e9_0850,
        error_shader_create_stages_and_passes(e, this)
    );
    e.with_stack(4, |e, name| {
        let handle = e.call(FIXED_STRING_MAKE, &args![ERROR_SHADER_NAME]).u32();
        e.mem.set_u32(name.addr(), handle);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, this.cast(), name)
        );
        let handle = e.mem.u32(name.addr());
        name_release(e, handle);
    });
    e.mem.set_u8(base.wrapping_add(0x20), 1);
    this
}

// Typed from 00e90a50
pub fn error_shader_initialize(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.u8(this.addr().wrapping_add(0x10)) == 0 {
        let ok = typed_call!(
            crate::dispatch::FAMILY,
            0x00e8_0570,
            crate::dispatch::forward::forward_shader_interface_initialize(e, this.addr())
        );
        if low_u8(ok) == 0 {
            return false;
        }
        typed_call!(
            super::FAMILY,
            0x00e9_0970,
            error_shader_create_declaration(e, this)
        );
    }
    true
}

// Typed from 00e90a80
pub fn texture_manager_construct(e: &mut Engine, this: Ptr, renderer: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, NI_DX9_TEXTURE_MANAGER_VTABLE);
    e.mem.set_u32(base.wrapping_add(0xc), renderer);
    let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE));
    e.mem.set_u32(base.wrapping_add(8), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    this
}

// Typed from 00e90ac0
pub fn texture_manager_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let device = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(base, NI_DX9_TEXTURE_MANAGER_VTABLE);
    e.vcall(device, SLOT_COM_RELEASE, &args![]);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, TEXTURE_MANAGER_SIZE);
    }
    this
}

// Typed from 00e90d20
pub fn texture_manager_get_format(e: &mut Engine, this: Ptr, texture: u32) -> u32 {
    let data = e.mem.u32(texture.wrapping_add(0x24));
    if data != 0 {
        return e.mem.u32(data.wrapping_add(0x24));
    }
    let source = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, Ptr::new(texture), SOURCE_KIND_GLOBAL)
    )
    .addr();
    if source != 0 {
        let renderer = e.mem.u32(this.addr().wrapping_add(0xc));
        if e.vcall(renderer, SLOT_RENDERER_CREATE_SOURCE, &args![source])
            .u8()
            != 0
        {
            let data = e.mem.u32(texture.wrapping_add(0x24));
            if data != 0 {
                return e.mem.u32(data.wrapping_add(0x24));
            }
        }
    }
    DEFAULT_D3D_FORMAT
}

// Typed from 00e916d0
pub fn persistent_src_texture_renderer_data_create_object(e: &mut Engine) -> u32 {
    let block = ni_new(e, PERSISTENT_RENDERER_DATA_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_81d0,
        crate::dispatch::runtime_objects::ni_persistent_src_texture_renderer_data_construct(
            e, block,
        )
    );
    e.mem
        .set_u32(block, PERSISTENT_SRC_TEXTURE_RENDERER_DATA_VTABLE);
    block
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00e8_fd60,
            rendered_texture_data_construct(Ptr, u32, u32, u32) -> Ptr
        ),
        entry!(0x00e8_fd80, rendered_texture_data_destruct(Ptr)),
        entry!(
            0x00e8_fdc0,
            rendered_texture_data_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e8_fe10,
            rendered_texture_data_create_surf(Ptr, u32, u32) -> u32
        ),
        entry!(
            0x00e8_ff60,
            rendered_texture_data_create(u32, u32, u32) -> u32
        ),
        entry!(
            0x00e9_0080,
            rendered_cube_map_data_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_00c0,
            rendered_cube_map_data_create_surf(Ptr, u32) -> u32
        ),
        entry!(
            0x00e9_01a0,
            rendered_cube_map_data_create(u32, u32) -> u32
        ),
        entry!(0x00e9_02d0, dynamic_texture_data_get_surface(Ptr) -> u32),
        entry!(0x00e9_02e0, dynamic_texture_data_get_flag(Ptr) -> u8),
        entry!(0x00e9_02f0, dynamic_texture_data_set_flag(Ptr, u8)),
        entry!(
            0x00e9_0300,
            dynamic_texture_data_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_0340,
            dynamic_texture_data_create_surf(Ptr, u32, u8) -> u32
        ),
        entry!(0x00e9_04c0, dynamic_texture_data_create(u32) -> u32),
        entry!(0x00e9_0550, error_shader_get_rtti(Ptr) -> u32),
        entry!(
            0x00e9_0560,
            error_shader_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_0590,
            error_shader_pre_process_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e9_0760,
            error_shader_setup_transformations(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e9_0850, error_shader_create_stages_and_passes(Ptr) -> u8),
        entry!(0x00e9_0970, error_shader_create_declaration(Ptr) -> u8),
        entry!(0x00e9_09e0, error_shader_construct(Ptr) -> Ptr),
        entry!(0x00e9_0a50, error_shader_initialize(Ptr) -> bool),
        entry!(0x00e9_0a80, texture_manager_construct(Ptr, u32) -> Ptr),
        entry!(
            0x00e9_0ac0,
            texture_manager_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_0d20, texture_manager_get_format(Ptr, u32) -> u32),
        entry!(
            0x00e9_16d0,
            persistent_src_texture_renderer_data_create_object() -> u32
        ),
    ]
}
