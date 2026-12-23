//! `NiDX9Renderer` core setup, capabilities, screen-space camera, shader purging, geometry stream
//! preparation, dynamic texture locking and pixel-format helpers (gamebryo-056).
//!
//! Floats follow the running thread's x87 control word (`engine_core::x87::*`) so every store,
//! comparison, rounding mode and quieted NaN matches the executable on every thread.

use super::accumulator::make_matrix;
use super::bs_shader::{assign_pointer, release_reference};
use super::layout::NiDX9Renderer;
use super::{low8, FAMILY};
use crate::draw::{camera, capture};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// RTTI records returned by the property getters.
const RTTI_NI_VERTEX_COLOR_PROPERTY: u32 = 0x011f_4430;
const RTTI_NI_Z_BUFFER_PROPERTY: u32 = 0x011f_443c;
/// `NiZBufferProperty::Type`.
const Z_BUFFER_PROPERTY_TYPE: u32 = 0xb;

/// Direct3D globals: `IDirect3D9*`, `Ex` flag, `D3D9.DLL` handle, `Direct3DCreate9`,
/// `Direct3DCreate9Ex`, adapter description singleton and its creation argument.
pub(crate) const DIRECT3D: u32 = 0x0126_f0d8;
pub(crate) const DIRECT3D_IS_EX: u32 = 0x0126_f0d0;
const D3D9_MODULE: u32 = 0x0126_f0d4;
const DIRECT3D_CREATE9: u32 = 0x0126_f0dc;
const DIRECT3D_CREATE9_EX: u32 = 0x0126_f0e0;
pub(crate) const ADAPTER_LIST: u32 = 0x0126_f0e8;
const ADAPTER_INFO_ARGUMENT: u32 = 0x0126_f0f8;
/// SDK version passed to `Direct3DCreate9` and `Direct3DCreate9Ex`.
const D3D_SDK_VERSION: u32 = 0x20;
/// `"D3D9.DLL"`, `"Direct3DCreate9Ex"`, `"Direct3DCreate9"`.
const D3D9_DLL_TEXT: u32 = 0x010e_d520;
const DIRECT3D_CREATE_9_EX_TEXT: u32 = 0x010e_d50c;
const DIRECT3D_CREATE_9_TEXT: u32 = 0x010e_d4fc;
/// Direct3D creation report strings.
const CREATE_SUCCEEDED_TEXT: u32 = 0x010e_d52c;
const CREATE_FAILED_TEXT: u32 = 0x010e_d550;
const CREATE_EX_SUCCEEDED_TEXT: u32 = 0x010e_d570;
const CREATE_EX_FAILED_TEXT: u32 = 0x010e_d598;

/// Renderer error message buffer (`011f4648`, 0x100 bytes), global renderer word (`0126efc0`),
/// batched-node free list (`0126f0ec`), world origin offset (`011f474c`), empty `NiFixedString`
/// handle (`0109b220`), stream cap (`011bf558`).
pub(crate) const ERROR_MESSAGE_BUFFER: u32 = 0x011f_4648;
pub(crate) const ERROR_MESSAGE_SIZE: u32 = 0x100;
const ERROR_MESSAGE_MAX_COPY: u32 = ERROR_MESSAGE_SIZE - 1;
const STORED_RENDERER_WORD: u32 = 0x0126_efc0;
pub(crate) const FREE_BATCH_NODES: u32 = 0x0126_f0ec;
const WORLD_ORIGIN: u32 = 0x011f_474c;
pub(crate) const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const STREAM_LIMIT: u32 = 0x011b_f558;

/// Default direction words copied twice during renderer field setup, default float constants,
/// and the global byte table cleared and initialized by `init_default_fields`.
const DEFAULT_DIRECTION_WORDS: u32 = 0x011a_946c;
pub(crate) const DEFAULT_NEAR_PLANE: u32 = 0x0101_e2bc;
const DEFAULT_DEPTH_RANGE: u32 = 0x0101_6410;
pub(crate) const CLEARED_FORMAT_BLOCK: u32 = 0x0126_efd8;
const CLEARED_FORMAT_BLOCK_SIZE: u32 = 0x76;
const FORMAT_BIT_TABLE: u32 = 0x0126_efec;

/// Screen-space camera float/double constants.
pub(crate) const SCREEN_MINUS_ONE: u32 = 0x0101_2054;
const SCREEN_VIEW_X: u32 = 0x0102_295c;
const SCREEN_VIEW_Y: u32 = 0x0101_6248;
const SCREEN_RANGE: u32 = 0x010e_d968;
const SCREEN_SCALE: u32 = 0x0101_62c0;
const SCREEN_X_OFFSET_DOUBLE: u32 = 0x0101_a6b0;
const SCREEN_DEPTH: u32 = 0x010e_d964;
const SCREEN_DEPTH_OFFSET: u32 = 0x010e_d960;
const SCREEN_FAR: u32 = 0x0102_2958;
const FLOAT_ONE_BITS: u32 = 0x3f80_0000;

/// Behavior-flag and device-type strings.
const HAL_TEXT: u32 = 0x010e_d5bc;
const REF_TEXT: u32 = 0x010e_d5c0;
const SW_TEXT: u32 = 0x010e_d5c4;
const UNKNOWN_TEXT: u32 = 0x010a_93f4;
const SWVP_TEXT: u32 = 0x010e_d5c8;
const MIXVP_TEXT: u32 = 0x010e_d5d0;
const HWVP_TEXT: u32 = 0x010e_d5d8;
const MT_TEXT: u32 = 0x010e_d5e0;
const PURE_TEXT: u32 = 0x010e_d5e4;
const DRIVER_DESC_FORMAT: u32 = 0x010e_d954;
const BEHAVIOR_TEXT_SIZE: u32 = 0x20;
const DRIVER_DESC_SIZE: u32 = 0x200;
const ADAPTER_IDENTIFIER_SIZE: u32 = 0x44c;
const ADAPTER_IDENTIFIER_DESC_OFFSET: u32 = 0x200;

/// Present-parameter and device-caps report/error strings.
const CLOSE_REFRESH_RATE_TEXT: u32 = 0x010e_d5f0;
const NO_FULLSCREEN_MODE_REPORT: u32 = 0x010e_d650;
const NO_FULLSCREEN_MODE_ERROR: u32 = 0x010e_d69c;
const NO_ANTIALIASING_TEXT: u32 = 0x010e_d6d8;
const NO_DEPTH_FORMAT_REPORT: u32 = 0x010e_d730;
const NO_DEPTH_FORMAT_ERROR: u32 = 0x010e_d778;
const NO_FRAMEBUFFER_FORMAT_REPORT: u32 = 0x010e_d7b8;
const NO_FRAMEBUFFER_FORMAT_ERROR: u32 = 0x010e_d800;
const NO_MULTI_TEXTURE_REPORT: u32 = 0x010e_d840;
const NO_MULTI_TEXTURE_ERROR: u32 = 0x010e_d898;
const NO_DEVICE_CAPS_REPORT: u32 = 0x010e_d8e0;
const NO_DEVICE_CAPS_ERROR: u32 = 0x010e_d924;

/// Dynamic texture lock/unlock/update failure format strings.
const LOCK_FAILED_FORMAT: u32 = 0x010e_d96c;
const UPDATE_FAILED_FORMAT: u32 = 0x010e_d9a4;
const UNLOCK_FAILED_FORMAT: u32 = 0x010e_d9e4;

/// KERNEL32 imports.
pub(crate) const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const IMPORT_LOAD_LIBRARY_A: u32 = 0x00fd_f0b0;
pub(crate) const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
pub(crate) const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
pub(crate) const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Non-native / overridable / unmerged callees called by address.
pub(crate) const FIXED_STRING_MAKE: u32 = 0x00a5_b690; // overridable
pub(crate) const CHOOSE_DEPTH_FORMAT: u32 = 0x00e7_b0f0;
pub(crate) const DATA_SET_STREAM_COUNT: u32 = 0x00e8_ef10;
pub(crate) const DATA_SET_FIRST_WORD: u32 = 0x00e8_f010;
pub(crate) const DATA_SET_SOURCE_OBJECT: u32 = 0x00e8_f040;
pub(crate) const NI_SPRINTF: u32 = 0x00a3_05b0;

/// COM / Direct3D / Gamebryo vtable slot offsets.
pub(crate) const SLOT_RELEASE: u32 = 0x08;
const SLOT_RTTI: u32 = 0x0c;
const SLOT_GET_ADAPTER_IDENTIFIER: u32 = 0x14;
const SLOT_GET_DEVICE_CAPS: u32 = 0x1c;
const SLOT_CHECK_MULTISAMPLE: u32 = 0x2c;
const SLOT_UPDATE_TEXTURE: u32 = 0x7c;
const SLOT_END_SCENE: u32 = 0xa8;
const SLOT_SET_TRANSFORM: u32 = 0xb0;
pub(crate) const SLOT_SET_VIEWPORT: u32 = 0xbc;
pub(crate) const SLOT_DRAW_INDEXED_PRIMITIVE: u32 = 0x148;

/// Structure sizes and offsets.
const VERTEX_COLOR_PROPERTY_SIZE: u32 = 0x1c;
const ADAPTER_INFO_SIZE: u32 = 0x14;
const PROGRAM_CACHE_SIZE: u32 = 0x48;
const GEOMETRY_GROUP_SIZE: u32 = 0x54;
pub(crate) const PIXEL_DATA_SIZE: u32 = 0x74;
pub(crate) const PRESENT_PARAMETERS_SIZE: u32 = 0x38;
const CAPS_SIZE: u32 = 0x130;
const MATRIX_SIZE: u32 = 0x40;
const TEXTURE_RENDERER_DATA_OFFSET: u32 = 0x24;
const LOCK_DISCARD_FLAG: u32 = 0x2000;
const D3DPT_TRIANGLELIST: u32 = 4;
const D3DPT_TRIANGLESTRIP: u32 = 5;
const D3DTS_VIEW: u32 = 2;
const D3DTS_PROJECTION: u32 = 3;
const PRESENT_INTERVAL_IMMEDIATE: u32 = 0x8000_0000;

/// Byte table stores initialized by `init_default_fields` at `FORMAT_BIT_TABLE`.
const FORMAT_BIT_TABLE_STORES: [(u32, u8); 48] = [
    (0x00, 0x18),
    (0x01, 0x20),
    (0x02, 0x20),
    (0x03, 0x10),
    (0x04, 0x10),
    (0x05, 0x10),
    (0x06, 0x10),
    (0x07, 0x08),
    (0x08, 0x08),
    (0x09, 0x10),
    (0x0a, 0x10),
    (0x0b, 0x20),
    (0x0c, 0x20),
    (0x0d, 0x20),
    (0x0e, 0x20),
    (0x0f, 0x20),
    (0x10, 0x40),
    (0x14, 0x10),
    (0x15, 0x08),
    (0x1e, 0x08),
    (0x1f, 0x10),
    (0x20, 0x08),
    (0x28, 0x10),
    (0x29, 0x10),
    (0x2a, 0x20),
    (0x2b, 0x20),
    (0x2c, 0x20),
    (0x2f, 0x20),
    (0x32, 0x10),
    (0x33, 0x20),
    (0x35, 0x10),
    (0x37, 0x20),
    (0x39, 0x20),
    (0x3b, 0x20),
    (0x3c, 0x10),
    (0x3e, 0x20),
    (0x3f, 0x20),
    (0x3d, 0x10),
    (0x51, 0x10),
    (0x52, 0x20),
    (0x5a, 0x40),
    (0x5b, 0x10),
    (0x5c, 0x20),
    (0x5d, 0x40),
    (0x5e, 0x20),
    (0x5f, 0x40),
    (0x60, 0x80),
    (0x61, 0x10),
];

/// Calls `memset` via the CRT family.
#[inline(always)]
pub(crate) fn call_memset(e: &mut Engine, dst: u32, value: u32, len: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, dst, value, len)
    );
}

/// Calls `strncpy_s` via the CRT family.
#[inline(always)]
pub(crate) fn call_strncpy_s(e: &mut Engine, dst: u32, size: u32, src: u32, count: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_8d5f,
        crate::crt::string::strncpy_s(e, dst, size, src, count)
    )
}

pub(super) fn map_get_at(e: &mut Engine, map: u32, key: u32, out: Ptr) -> bool {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_3c30,
        crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), key, out)
    )
}

/// Allocates `size` bytes via Gamebryo's allocator (`00aa13e0`).
#[inline(always)]
pub(crate) fn call_ni_alloc(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, size)
    )
}

/// Reports a one-argument debug message through `00a29680`.
#[inline(always)]
pub(crate) fn report_message(e: &mut Engine, message: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e);
        words message
    );
}

/// Reports a two-argument debug message (`format`, `detail`) through `00a29680`.
#[inline(always)]
pub(crate) fn report_message_with(e: &mut Engine, format: u32, detail: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e);
        words format, detail
    );
}

/// Copies `error_text` into `ERROR_MESSAGE_BUFFER` and reports `report_text`.
pub(crate) fn copy_error_and_report(e: &mut Engine, error_text: u32, report_text: u32) {
    call_strncpy_s(
        e,
        ERROR_MESSAGE_BUFFER,
        ERROR_MESSAGE_SIZE,
        error_text,
        ERROR_MESSAGE_MAX_COPY,
    );
    report_message(e, report_text);
}

/// Formats a Direct3D `HRESULT` via `00e89d50` and reports it with `format`.
pub(crate) fn report_d3d_error(e: &mut Engine, format: u32, hresult: i32) {
    let text = engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_9d50, crate::shader::d3d_fragment_shader::xenon_error_string(e, crate::word_as(hresult)); registers hresult).u32();
    report_message_with(e, format, text);
}

/// `NiTPointerMap::SetAt` (`00b57ea0`) via the dispatch family.
#[inline(always)]
pub(crate) fn map_set_at(e: &mut Engine, map: u32, key: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b5_7ea0,
        crate::dispatch::object_callbacks::set_at_initialize_slot(e, Ptr::new(map), key, value)
    );
}

/// `NiTPointerMap::RemoveAt` (`00e91fd0`) via the dispatch family.
#[inline(always)]
pub(crate) fn map_remove_at(e: &mut Engine, map: u32, key: u32) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e9_1fd0,
        crate::dispatch::object_callbacks::remove_at_get_slot(e, Ptr::new(map), key)
    )
}

/// Releases an `NiFixedString` handle unless it is the empty string singleton.
pub(crate) fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(IMPORT_INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Clears `texture + 0x24` and removes `texture` from the renderer's map at `map_offset`.
pub(crate) fn remove_texture_data_in_map(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: u32,
    map_offset: u32,
) -> bool {
    e.mem
        .set_u32(texture.wrapping_add(TEXTURE_RENDERER_DATA_OFFSET), 0);
    map_remove_at(e, this.addr().wrapping_add(map_offset), texture)
}

/// Selects the Direct3D texture to lock/unlock on `data` according to `dynamic`.
fn locked_texture(e: &mut Engine, data: u32, dynamic: bool) -> u32 {
    let slot = if dynamic { 0x9c } else { 0xb4 };
    e.vcall(data, slot, &args![]).u32()
}

/// Returns element `index` of the stream chip array at `+0x28` if below count `+0x20`, else 0.
#[inline(always)]
pub(crate) fn stream_chip_lookup(e: &Engine, data: u32, index: u32) -> u32 {
    if index < e.mem.u32(data.wrapping_add(0x20)) {
        let array = e.mem.u32(data.wrapping_add(0x28));
        e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
    } else {
        0
    }
}

/// Shared body for `draw_indexed_triangles` and `draw_indexed_strips`.
fn draw_indexed(e: &mut Engine, this: Ptr<NiDX9Renderer>, primitive: u32, words: [u32; 4]) -> u32 {
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    e.vcall(
        device,
        SLOT_DRAW_INDEXED_PRIMITIVE,
        &args![primitive, words[0], 0u32, words[1], words[2], words[3]],
    )
    .u32()
}

/// Shared body for `purge_vertex_shader` and `purge_pixel_shader`.
fn purge_shader(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    shader: u32,
    state_slot: u32,
    get_slot: u32,
    clear_slot: u32,
) -> u32 {
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, state_slot, &args![0u32, 0u32]);
    let d3d = e.vcall(shader, get_slot, &args![]).u32();
    if d3d != 0 {
        engine_core::native_draw::release(e, d3d);
    }
    e.vcall(shader, clear_slot, &args![0u32]).u32()
}

/// Constructs one `NiD3DGPUProgramCache` in `create_gpu_program_caches`.
#[allow(clippy::too_many_arguments)]
fn build_program_cache(
    e: &mut Engine,
    group: u32,
    profile: u32,
    which: u32,
    slot: u32,
    words: [u32; 5],
    made: &mut bool,
) -> u32 {
    let block = call_ni_alloc(e, PROGRAM_CACHE_SIZE);
    if block == 0 {
        return 0;
    }
    *made = true;
    let width = e.mem.u32(group.wrapping_add(8));
    let name = if profile == 0 {
        e.mem.u32(EMPTY_FIXED_STRING)
    } else {
        e.call(FIXED_STRING_MAKE, &args![profile]).u32()
    };
    e.mem.set_u32(slot, name);
    let [second, third, fourth, fifth, sixth] = words;
    let buffer = engine_core::typed_call!(crate::nimain::FAMILY, 0x00ee_8850, crate::nimain::shader::declaration_entry_total(e, crate::word_as(group), crate::word_as(which)); registers group, which).u32();
    engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_e450, crate::shader::d3d_program_cache::construct(e, crate::word_as(block), crate::word_as(buffer), crate::word_as(sixth), crate::word_as(which), crate::word_as(slot), crate::word_as(width), crate::word_as(second), crate::word_as(third), crate::word_as(fifth), crate::word_as(fourth)); registers block, buffer, sixth, which, slot, width, second, third, fifth, fourth)
    .u32()
}

// Typed from 00a5f200
pub fn vertex_color_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_NI_VERTEX_COLOR_PROPERTY
}

// Typed from 00a5f4f0
pub fn z_buffer_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_NI_Z_BUFFER_PROPERTY
}

// Typed from 00a5f500
pub fn z_buffer_property_type(_e: &mut Engine, _this: Ptr) -> u32 {
    Z_BUFFER_PROPERTY_TYPE
}

// Typed from 00a765c0
/// `NiPixelFormat::operator!=`.
pub fn pixel_format_not_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(b.wrapping_add(4)) != e.mem.u32(a.wrapping_add(4))
        || e.mem.u8(b) != e.mem.u8(a)
        || e.mem.u32(b.wrapping_add(8)) != e.mem.u32(a.wrapping_add(8))
        || e.mem.u8(b.wrapping_add(1)) != e.mem.u8(a.wrapping_add(1))
    {
        return true;
    }
    let theirs = e.mem.u32(b.wrapping_add(0xc));
    let ours = e.mem.u32(a.wrapping_add(0xc));
    if theirs != ours && ours != u32::MAX && theirs != u32::MAX {
        return true;
    }
    for index in 0..4u32 {
        let channel = 0x14 + 0xc * index;
        let (x, y) = (b.wrapping_add(channel), a.wrapping_add(channel));
        if e.mem.u32(x) != e.mem.u32(y)
            || e.mem.u32(x.wrapping_add(4)) != e.mem.u32(y.wrapping_add(4))
            || e.mem.u8(x.wrapping_add(8)) != e.mem.u8(y.wrapping_add(8))
            || e.mem.u8(x.wrapping_add(9)) != e.mem.u8(y.wrapping_add(9))
        {
            return true;
        }
    }
    false
}

// Typed from 00a950f0
/// `NiVertexColorProperty` scalar deleting destructor.
pub fn vertex_color_property_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c240,
        crate::nimain::object_net::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), VERTEX_COLOR_PROPERTY_SIZE)
        );
    }
    this
}

// Typed from 00b799a0
/// `NiD3DUtility::GetD3DFromNi`.
pub fn get_d3d_from_ni(e: &mut Engine, destination: u32, source: Ptr) {
    let s = source.addr();
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(s.wrapping_add(0x30))));
    typed_call!(
        FAMILY,
        0x00b7_1a40,
        make_matrix(
            e,
            destination,
            source.cast(),
            Ptr::new(s.wrapping_add(0x24)),
            scale
        )
    );
}

// Typed from 00e69410
/// Loads `D3D9.DLL` and resolves `Direct3DCreate9Ex` and `Direct3DCreate9`.
pub fn load_direct3d_library(e: &mut Engine) -> bool {
    if e.global::<u32>(DIRECT3D_CREATE9) != 0 {
        return true;
    }
    let module = e.call(IMPORT_LOAD_LIBRARY_A, &args![D3D9_DLL_TEXT]).u32();
    e.set_global(D3D9_MODULE, module);
    if module != 0 {
        let create_ex = e
            .call(
                IMPORT_GET_PROC_ADDRESS,
                &args![module, DIRECT3D_CREATE_9_EX_TEXT],
            )
            .u32();
        e.set_global(DIRECT3D_CREATE9_EX, create_ex);
        let module = e.global::<u32>(D3D9_MODULE);
        let create = e
            .call(
                IMPORT_GET_PROC_ADDRESS,
                &args![module, DIRECT3D_CREATE_9_TEXT],
            )
            .u32();
        e.set_global(DIRECT3D_CREATE9, create);
        if create != 0 {
            return true;
        }
    }
    false
}

// Typed from 00e69460
/// `NiXenonRenderer::CreateDirect3D9`.
pub fn create_direct3d9(e: &mut Engine, try_ex: u8) -> i32 {
    let mut result = 0i32;
    if e.mem.u32(DIRECT3D) != 0 {
        return result;
    }
    if !typed_call!(FAMILY, 0x00e6_9410, load_direct3d_library(e)) {
        report_message(e, CREATE_FAILED_TEXT);
        return -1;
    }
    let create_ex = e.mem.u32(DIRECT3D_CREATE9_EX);
    if create_ex != 0 && try_ex != 0 {
        let object = e.with_stack(4, |e, out| {
            e.call(create_ex, &args![D3D_SDK_VERSION, out]);
            e.mem.u32(out.addr())
        });
        if object == 0 {
            report_message(e, CREATE_EX_FAILED_TEXT);
            result = -1;
        } else {
            e.mem.set_u8(DIRECT3D_IS_EX, 1);
            e.mem.set_u32(DIRECT3D, object);
            report_message(e, CREATE_EX_SUCCEEDED_TEXT);
        }
    }
    if e.mem.u32(DIRECT3D) != 0 {
        return result;
    }
    let create = e.mem.u32(DIRECT3D_CREATE9);
    let object = e.call(create, &args![D3D_SDK_VERSION]).u32();
    e.mem.set_u32(DIRECT3D, object);
    if object == 0 {
        report_message(e, CREATE_FAILED_TEXT);
        return -1;
    }
    report_message(e, CREATE_SUCCEEDED_TEXT);
    result
}

// Typed from 00e69510
/// Maps a device-creation kind (0..=6) to Direct3D device type and vertex-processing flags.
pub fn select_device_type_and_behavior(
    e: &mut Engine,
    kind: u32,
    device_type: Ptr,
    behavior: Ptr,
) -> u8 {
    let flags = e.mem.u32(behavior.addr()) & 0xffff_ff0f;
    e.mem.set_u32(behavior.addr(), flags);
    let (device, flag) = match kind {
        0 => (1u32, 0x50u32),
        1 => (1, 0x40),
        2 => (1, 0x80),
        3 => (1, 0x20),
        4 => (2, 0x20),
        5 => (2, 0x40),
        6 => (2, 0x80),
        _ => return 0,
    };
    e.mem.set_u32(device_type.addr(), device);
    let flags = e.mem.u32(behavior.addr()) | flag;
    e.mem.set_u32(behavior.addr(), flags);
    1
}

// Typed from 00e695c0
pub fn find_closest_pixel_format(e: &mut Engine, this: Ptr<NiDX9Renderer>, word: u32) -> u32 {
    engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_9ed0, crate::shader::d3d_texture_data::pick_pixel_format(e, crate::word_as(word), crate::word_as(this.addr().wrapping_add(NiDX9Renderer::kTextureFormats.off))); registers word, this.addr().wrapping_add(NiDX9Renderer::kTextureFormats.off))
    .u32()
}

// Typed from 00e695e0
pub fn max_vertex_count(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    e.get(this, NiDX9Renderer::uiMaxVertexCount)
}

// Typed from 00e695f0
pub fn flag_8a4(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u8 {
    e.get(this, NiDX9Renderer::bFlag8a4)
}

// Typed from 00e69600
pub fn default_render_target_group(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup)
}

// Typed from 00e69610
pub fn default_target_back_buffer_count(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
    e.vcall(group, 0xb4, &args![]).u32()
}

// Typed from 00e69620
pub fn default_target_buffer(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
    e.vcall(group, 0xb0, &args![0u32]).u32()
}

// Typed from 00e69640
pub fn create_texture_from_manager(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    first: u32,
    second: u32,
    third: u32,
) -> u32 {
    let manager = e.get(this, NiDX9Renderer::pTextureManager);
    e.vcall(manager, 0x10, &args![first, second, third]).u32()
}

// Typed from 00e69650
pub fn purge_texture_data(e: &mut Engine, this: Ptr<NiDX9Renderer>, _unused: u32) -> bool {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_a9b0,
        crate::shader::d3d_texture_data::clean_up_all_texture_data(e, crate::word_as(this))
    );
    true
}

// Typed from 00e69660
/// `NiDX9Renderer::Do_EndFrame`.
pub fn end_frame(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> bool {
    if e.get(this, NiDX9Renderer::bSkipFrame) == 0 {
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        if e.vcall(device, SLOT_END_SCENE, &args![]).i32() < 0 {
            return false;
        }
        let vb_manager = e.get(this, NiDX9Renderer::pVBManager);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_bf80,
            crate::shader::d3d_light_manager::increment_field_3c(e, crate::word_as(vb_manager))
        );
    }
    true
}

// Typed from 00e698a0
pub fn draw_indexed_triangles(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    draw_indexed(e, this, D3DPT_TRIANGLELIST, [first, second, third, fourth])
}

// Typed from 00e698d0
pub fn draw_indexed_strips(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    draw_indexed(e, this, D3DPT_TRIANGLESTRIP, [first, second, third, fourth])
}

// Typed from 00e69900
pub fn set_batch_words(e: &mut Engine, this: Ptr<NiDX9Renderer>, first: u32, second: u32) {
    e.set(this, NiDX9Renderer::uiBatchWordA, first);
    e.set(this, NiDX9Renderer::uiBatchWordB, second);
}

// Typed from 00e69920
/// Returns every node in `pBatchedHead` to the global free list `FREE_BATCH_NODES`.
pub fn release_batched_nodes(e: &mut Engine, this: Ptr<NiDX9Renderer>) {
    let mut node = e.get(this, NiDX9Renderer::pBatchedHead);
    while node != 0 {
        let next = e.mem.u32(node.wrapping_add(0xc));
        let free = e.mem.u32(FREE_BATCH_NODES);
        e.mem.set_u32(FREE_BATCH_NODES, node);
        e.mem.set_u32(node.wrapping_add(0xc), free);
        node = next;
    }
    e.set(this, NiDX9Renderer::pBatchedTail, 0);
    e.set(this, NiDX9Renderer::pBatchedHead, 0);
}

// Typed from 00e69960
pub fn set_render_state_mode(e: &mut Engine, this: Ptr<NiDX9Renderer>, value: u32) -> u32 {
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, 0x54, &args![value]).u32()
}

// Typed from 00e69970
/// `NiXenonRenderer::PurgeVertexShader`.
pub fn purge_vertex_shader(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) -> u32 {
    purge_shader(e, this, shader, 0x8c, 0x84, 0x88)
}

// Typed from 00e699c0
/// `NiXenonRenderer::PurgePixelShader`.
pub fn purge_pixel_shader(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) -> u32 {
    purge_shader(e, this, shader, 0x7c, 0x7c, 0x80)
}

// Typed from 00e69a00
pub fn create_geometry_group(e: &mut Engine, _this: Ptr<NiDX9Renderer>, word: u32) -> u32 {
    let block = call_ni_alloc(e, GEOMETRY_GROUP_SIZE);
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_db90, crate::shader::d3d_stage_state_pool::fragment_shader_construct(e, crate::word_as(block), crate::word_as(word)); registers block, word).u32()
}

// Typed from 00e69a20
pub fn set_device_property(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    first: u32,
    second: u32,
    third: u32,
) -> bool {
    if first == 0 {
        return false;
    }
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), first);
        engine_core::typed_call!(crate::render::FAMILY, 0x00e7_d9d0, crate::render::dx9_buffer_data::additional_depth_stencil_create(e, crate::word_as(device), crate::word_as(slot), crate::word_as(second), crate::word_as(third)); registers device, slot, second, third)
        .u32()
            != 0
    })
}

// Typed from 00e69a60
/// Lazily constructs and caches the Direct3D system/adapter description singleton.
pub fn get_system_desc(e: &mut Engine) -> u32 {
    let info = e.global::<u32>(ADAPTER_LIST);
    if info != 0 {
        return info;
    }
    if typed_call!(FAMILY, 0x00e6_9410, load_direct3d_library(e)) {
        let create = e.global::<u32>(DIRECT3D_CREATE9);
        let direct3d = e.call(create, &args![D3D_SDK_VERSION]).u32();
        if direct3d != 0 {
            let block = call_ni_alloc(e, ADAPTER_INFO_SIZE);
            if block != 0 {
                let info = typed_call!(
                    FAMILY,
                    0x00e7_bc90,
                    super::dx9_renderer_ops::construct_adapter_info(
                        e,
                        Ptr::new(block),
                        direct3d,
                        ADAPTER_INFO_ARGUMENT
                    )
                )
                .addr();
                e.set_global(ADAPTER_LIST, info);
                e.vcall(direct3d, SLOT_RELEASE, &args![]);
                return e.global::<u32>(ADAPTER_LIST);
            }
            e.set_global(ADAPTER_LIST, 0u32);
            e.vcall(direct3d, SLOT_RELEASE, &args![]);
        }
    }
    e.global::<u32>(ADAPTER_LIST)
}

// Typed from 00e69ad0
/// Copies `text` into `ERROR_MESSAGE_BUFFER`, or clears it if `text` is null.
pub fn set_last_error_string(e: &mut Engine, text: Ptr) -> u32 {
    if text.is_null() {
        e.mem.set_u8(ERROR_MESSAGE_BUFFER, 0);
        return 0;
    }
    call_strncpy_s(
        e,
        ERROR_MESSAGE_BUFFER,
        ERROR_MESSAGE_SIZE,
        text.addr(),
        ERROR_MESSAGE_MAX_COPY,
    )
}

// Typed from 00e69b00
/// Dynamic RTTI cast: walks the chain returned by vtable slot +0xc.
pub fn cast_by_rtti(e: &mut Engine, this: Ptr, rtti: u32) -> u32 {
    let mut link = e.vcall(this.addr(), SLOT_RTTI, &args![]).u32();
    while link != 0 {
        if link == rtti {
            return this.addr();
        }
        link = e.mem.u32(link.wrapping_add(4));
    }
    0
}

// Typed from 00e69b40
/// Returns element `index` of the stream chip array at `+0x28` if below count `+0x20`, else 0.
pub fn stream_chip_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    stream_chip_lookup(e, this.addr(), index)
}

// Typed from 00e69b60
/// Packs position, normal, colour, UV and optional non-negative W into `out`, returning the end.
#[allow(clippy::too_many_arguments)]
pub fn write_packed_vertex(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    position: Ptr,
    normal: Ptr,
    color: u32,
    u: u32,
    v: u32,
    w: u32,
) -> Ptr {
    let o = out.addr();
    let copy = |e: &mut Engine, at: u32, from: u32| {
        let bits = x87_quiet_bits(e.mem.u32(from));
        e.mem.set_u32(at, bits);
    };
    for index in 0..3u32 {
        copy(
            e,
            o.wrapping_add(4 * index),
            position.addr().wrapping_add(4 * index),
        );
    }
    for index in 0..3u32 {
        copy(
            e,
            o.wrapping_add(0xc + 4 * index),
            normal.addr().wrapping_add(4 * index),
        );
    }
    e.mem.set_u32(o.wrapping_add(0x18), color);
    e.mem.set_u32(o.wrapping_add(0x1c), x87_quiet_bits(u));
    e.mem.set_u32(o.wrapping_add(0x20), x87_quiet_bits(v));
    let w_value = x87_load32(w);
    if w_value < 0.0 || w_value.is_nan() {
        return Ptr::new(o.wrapping_add(0x24));
    }
    e.mem.set_u32(o.wrapping_add(0x24), x87_quiet_bits(w));
    Ptr::new(o.wrapping_add(0x28))
}

// Typed from 00e69c00
/// Formats the device behavior flags at `+0x5cc` into `szBehavior` (`+0x5f0`).
pub fn format_behavior_flags(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    let text = this.addr().wrapping_add(NiDX9Renderer::szBehavior.off);
    e.mem.set_u8(text, 0);
    for (flag, word) in [
        (0x10u8, PURE_TEXT),
        (0x4, MT_TEXT),
        (0x40, HWVP_TEXT),
        (0x80, MIXVP_TEXT),
        (0x20, SWVP_TEXT),
    ] {
        if e.mem
            .u8(this.addr().wrapping_add(NiDX9Renderer::uiBehaviorFlags.off))
            & flag
            != 0
        {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(e, text, BEHAVIOR_TEXT_SIZE, word)
            );
        }
    }
    text
}

// Typed from 00e69c90
pub fn framebuffer_index_to_d3d_format(_e: &mut Engine, index: u32) -> u32 {
    match index {
        1 => 0x14,
        2 | 3 => 0x16,
        4 => 0x17,
        5 | 6 => 0x18,
        7 | 11 => 0x1e,
        8 => 0x1b,
        _ => 0,
    }
}

// Typed from 00e69d00
pub fn d3d_format_to_framebuffer_index(_e: &mut Engine, format: u32) -> u32 {
    match format {
        0x14..=0x1e => format - 0x13,
        0x6f => 0xc,
        0x70 => 0xd,
        0x24 => 0xe,
        0x71..=0x74 => format - 0x62,
        _ => 0,
    }
}

// Typed from 00e69e50
pub fn presentation_interval_flag(_e: &mut Engine, interval: u32) -> u32 {
    match interval {
        0 => PRESENT_INTERVAL_IMMEDIATE,
        1 => 1,
        2 => 2,
        3 => 4,
        4 => 8,
        _ => 0,
    }
}

// Typed from 00e6b8f0
/// Builds a row-major 4x4 matrix from a 3x3 rotation, translation (minus world origin) and scale.
pub fn make_row_major_matrix(
    e: &mut Engine,
    out: Ptr,
    rotation: Ptr,
    translation: Ptr,
    scale: f32,
) {
    let o = out.addr();
    let r = rotation.addr();
    let t = translation.addr();
    let s = x87_load32(scale.to_bits());
    for row in 0..3u32 {
        for column in 0..3u32 {
            let bits = e.mem.u32(r.wrapping_add(0xc * row + 4 * column));
            let entry = if row == 2 && column == 2 {
                x87_m32(bits)
            } else {
                x87_load32(bits)
            };
            let product = x87_store32(x87_mul(entry, s));
            e.mem
                .set_u32(o.wrapping_add(0x10 * row + 4 * column), product);
        }
        let copy = x87_quiet_bits(e.mem.u32(t.wrapping_add(4 * row)));
        e.mem.set_u32(o.wrapping_add(0x10 * row + 0xc), copy);
    }
    for row in 0..3u32 {
        let entry = x87_load32(e.mem.u32(t.wrapping_add(4 * row)));
        let origin_bits = capture::own_at::<u32>(e, WORLD_ORIGIN + 4 * row);
        let offset = x87_m32(origin_bits);
        let moved = x87_store32(x87_sub(entry, offset));
        e.mem.set_u32(o.wrapping_add(0x10 * row + 0xc), moved);
    }
    e.mem.set_u32(o.wrapping_add(0x3c), x87_store32(1.0));
}

// Typed from 00e6b990
/// Resets `NiDX9Renderer` fields and global format bit tables to their default state.
pub fn init_default_fields(e: &mut Engine, this: Ptr<NiDX9Renderer>) {
    let base = this.addr();
    let set = |e: &mut Engine, offset: u32, value: u32| e.mem.set_u32(base + offset, value);
    let set_byte = |e: &mut Engine, offset: u32, value: u8| e.mem.set_u8(base + offset, value);
    let one = x87_store32(1.0);
    let zero = x87_store32(0.0);
    set(e, NiDX9Renderer::m_pkD3DDevice9.off, 0);
    call_memset(e, base + NiDX9Renderer::kD3DCaps9.off, 0, CAPS_SIZE);
    set(e, NiDX9Renderer::fZClear.off, one);
    set(e, NiDX9Renderer::uiDeviceFlags.off, 0);
    set_byte(e, NiDX9Renderer::szDriverDesc.off, 0);
    for offset in [
        NiDX9Renderer::uiAdapter.off,
        NiDX9Renderer::uiDeviceKind.off,
        NiDX9Renderer::uiBehaviorFlags.off,
        NiDX9Renderer::uiInitFlags.off,
    ] {
        set(e, offset, 0);
    }
    set_byte(e, NiDX9Renderer::bSWVertexCapable.off, 0);
    set_byte(e, NiDX9Renderer::bSWVertexSwitchable.off, 0);
    for offset in [
        NiDX9Renderer::uiMaxStreams.off,
        NiDX9Renderer::uiMaxVertexShaderVersion.off,
        NiDX9Renderer::uiMaxPixelShaderVersion.off,
        NiDX9Renderer::uiMaxShaderLimit.off,
    ] {
        set(e, offset, 0);
    }
    set_byte(e, NiDX9Renderer::bHardwareMipMap.off, 0);
    set_byte(e, NiDX9Renderer::bDynamicTextures.off, 0);
    set(e, NiDX9Renderer::uiMaxVertexCount.off, 0);
    set_byte(e, NiDX9Renderer::bFlag8a4.off, 0);
    set_byte(e, NiDX9Renderer::bFlag8a5.off, 0);
    set(e, NiDX9Renderer::uiWord6f8.off, 0);
    set_byte(e, NiDX9Renderer::bSkipFrame.off, 0);
    set(e, NiDX9Renderer::uiBackgroundColor.off, 0xff80_8080);
    set(e, NiDX9Renderer::uiStencilClear.off, 0);
    set(e, NiDX9Renderer::uiRendFlags.off, 0);
    set_byte(e, NiDX9Renderer::szBehavior.off, 0);
    set(e, NiDX9Renderer::eDevType.off, 1);
    for copy in [
        NiDX9Renderer::kDirectionA.off,
        NiDX9Renderer::kModelDirectionA.off,
    ] {
        for word in 0..6u32 {
            let value = e.mem.u32(DEFAULT_DIRECTION_WORDS + 4 * word);
            set(e, copy + 4 * word, value);
        }
    }
    let near = x87_quiet_bits(e.mem.u32(DEFAULT_NEAR_PLANE));
    set(e, NiDX9Renderer::fNearPlane.off, near);
    let range = x87_quiet_bits(e.mem.u32(DEFAULT_DEPTH_RANGE));
    set(e, NiDX9Renderer::fDepthRange.off, range);
    call_memset(e, base + NiDX9Renderer::kIdentityMatrix.off, 0, MATRIX_SIZE);
    for offset in [0x6c8u32, 0x6b4, 0x6a0, 0x68c] {
        set(e, offset, one);
    }
    set(e, NiDX9Renderer::pBatchedHead.off, 0);
    set(e, NiDX9Renderer::pBatchedTail.off, 0);
    set(e, NiDX9Renderer::uiViewportWidth.off, 1);
    set(e, NiDX9Renderer::fViewportMinZ.off, zero);
    set(e, NiDX9Renderer::uiViewportHeight.off, 1);
    set(e, NiDX9Renderer::uiViewportX.off, 0);
    set(e, NiDX9Renderer::fViewportMaxZ.off, one);
    set(e, NiDX9Renderer::uiViewportY.off, 0);
    for block in 0..4u32 {
        let start = NiDX9Renderer::kTextureFormats.off + 0x58 * block;
        for word in 0..0x16u32 {
            set(e, start + 4 * word, 0);
        }
        let slot = NiDX9Renderer::apDefaultPixelData.off + 4 * block;
        set(e, slot - 0x10, 0);
        let held = e.mem.u32(base + slot);
        if held != 0 {
            release_reference(e, held);
            set(e, slot, 0);
        }
    }
    for offset in [0x94cu32, 0x95c, 0x96c] {
        set(e, offset, zero);
    }
    set(e, NiDX9Renderer::eDefaultFormat.off, 0x16);
    set(e, 0x97c, one);
    for offset in [
        NiDX9Renderer::pCurrentRenderTargetGroup.off,
        NiDX9Renderer::pSwapChainTarget.off,
        NiDX9Renderer::pVBManager.off,
        NiDX9Renderer::pIBManager.off,
        NiDX9Renderer::pTextureManager.off,
        NiDX9Renderer::m_pkRenderState.off,
        NiDX9Renderer::pLightManager.off,
        NiDX9Renderer::pGeometryGroupManager.off,
        NiDX9Renderer::pGeometryGroup.off,
        NiDX9Renderer::pDynamicGeometryGroup.off,
        NiDX9Renderer::uiResetCount.off,
        NiDX9Renderer::pResetNotify.off,
        NiDX9Renderer::pLostDeviceNotify.off,
        NiDX9Renderer::pWordA90.off,
    ] {
        set(e, offset, 0);
    }
    e.set(this, NiDX9Renderer::usWordA8c, 0);
    for offset in [
        NiDX9Renderer::pWordA94.off,
        NiDX9Renderer::pDeclarationPncu.off,
        NiDX9Renderer::pDeclarationPncuu.off,
    ] {
        set(e, offset, 0);
    }
    call_memset(e, CLEARED_FORMAT_BLOCK, 0, CLEARED_FORMAT_BLOCK_SIZE);
    for (offset, value) in FORMAT_BIT_TABLE_STORES {
        e.mem.set_u8(FORMAT_BIT_TABLE + offset, value);
    }
}

// Typed from 00e6bdc0
/// Builds vertex and pixel `NiD3DGPUProgramCache` objects and registers them on `group`.
#[allow(clippy::too_many_arguments)]
pub fn create_gpu_program_caches(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    group: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> u32 {
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    let profile = typed_call!(
        FAMILY,
        0x00ee_6e2e,
        super::program_creator_hlsl::d3dx_get_vertex_shader_profile(e, device)
    );
    let sixth = if sixth == 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_f750,
            crate::geometry::nimain_lifecycle::flag_object(e)
        )
    } else {
        sixth
    };
    let words = [second, third, fourth, fifth, sixth];
    e.with_stack(8, |e, locals| {
        let slot = locals.addr();
        let first_slot = slot.wrapping_add(4);
        let mut made = false;
        let cache = build_program_cache(e, group, profile, 0, slot, words, &mut made);
        if made {
            let name = e.mem.u32(slot);
            release_fixed_string(e, name);
        }
        e.vcall(group, 0x60, &args![cache, 0u32]);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let profile = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e28,
            crate::dispatch::forward::forward_70(e, device)
        )
        .addr();
        let mut made = false;
        let cache = build_program_cache(e, group, profile, 2, first_slot, words, &mut made);
        if made {
            let name = e.mem.u32(first_slot);
            release_fixed_string(e, name);
        }
        e.vcall(group, 0x60, &args![cache, 2u32]).u32()
    })
}

// Typed from 00e6bf50
/// Fills a `D3DPRESENT_PARAMETERS` block from the requested display settings.
#[allow(clippy::too_many_arguments)]
pub fn build_present_parameters(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    window: u32,
    width: u32,
    height: u32,
    flags: u32,
    mode: u32,
    framebuffer: u32,
    depth_stencil: u32,
    back_buffers: u32,
    swap: u32,
    refresh_rate: u32,
    interval: u32,
    present: Ptr,
) -> u8 {
    let windowed = !low8(flags >> 2) & 1;
    let device_desc = e.get(this, NiDX9Renderer::pDeviceDesc);
    let bit_depth = if low8(flags) & 0x10 != 0 {
        0x10u32
    } else {
        0x20
    };
    let mut framebuffer = framebuffer;
    if framebuffer == 0 {
        framebuffer = typed_call!(
            FAMILY,
            0x00e7_aed0,
            super::dx9_renderer_ops::find_device_framebuffer_format(
                e,
                Ptr::new(device_desc),
                windowed,
                bit_depth
            )
        );
        if framebuffer == 0 {
            copy_error_and_report(e, NO_FRAMEBUFFER_FORMAT_ERROR, NO_FRAMEBUFFER_FORMAT_REPORT);
            return 0;
        }
    }
    let format = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_cbe0,
        crate::cell_refs::reference_updates::renderer_get_case(e, framebuffer)
    );
    let mut depth = depth_stencil;
    if depth == 0 {
        let display_format = typed_call!(
            FAMILY,
            0x00e6_9c90,
            framebuffer_index_to_d3d_format(e, framebuffer)
        );
        let device_desc = e.get(this, NiDX9Renderer::pDeviceDesc);
        depth = e
            .call(
                CHOOSE_DEPTH_FORMAT,
                &args![device_desc, display_format, format, bit_depth, flags & 8],
            )
            .u32();
        if depth == 0 {
            copy_error_and_report(e, NO_DEPTH_FORMAT_ERROR, NO_DEPTH_FORMAT_REPORT);
            return 0;
        }
    }
    let p = present.addr();
    call_memset(e, p, 0, PRESENT_PARAMETERS_SIZE);
    e.mem.set_u32(p + 8, format);
    e.mem.set_u32(p, width);
    e.mem.set_u32(p + 4, height);
    let multisample = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_c200,
        crate::shader::texture_kinds::samples(e, crate::word_as(mode))
    );
    e.mem.set_u32(p + 0x10, multisample);
    let quality = if multisample == 1 {
        mode & 0x7fff_ffff
    } else {
        0
    };
    e.mem.set_u32(p + 0x14, quality);
    e.mem.set_u32(p + 0x28, depth);
    e.mem.set_u32(p + 0xc, back_buffers);
    e.mem.set_u32(p + 0x24, !flags & 1);
    e.mem.set_u32(p + 0x20, u32::from(windowed));
    let swap_effect = if mode == 0 || mode == 1 {
        match swap {
            2 => 2,
            3 => 3,
            _ => 1,
        }
    } else {
        1
    };
    e.mem.set_u32(p + 0x18, swap_effect);
    e.mem.set_u32(p + 0x30, refresh_rate);
    e.mem.set_u32(p + 0x1c, window);
    e.mem.set_u32(p + 0x2c, u32::from(mode == 1));
    let presentation = typed_call!(FAMILY, 0x00e6_9e50, presentation_interval_flag(e, interval));
    e.mem.set_u32(p + 0x34, presentation);
    let checked = e.with_stack(4, |e, levels| {
        let direct3d = e.mem.u32(DIRECT3D);
        let adapter = e.get(this, NiDX9Renderer::uiAdapter);
        let device_type = e.get(this, NiDX9Renderer::eDevType);
        let result = e
            .vcall(
                direct3d,
                SLOT_CHECK_MULTISAMPLE,
                &args![
                    adapter,
                    device_type,
                    format,
                    u32::from(windowed),
                    multisample,
                    levels
                ],
            )
            .i32();
        (result, e.mem.u32(levels.addr()))
    });
    if checked.0 < 0 {
        report_message(e, NO_ANTIALIASING_TEXT);
        e.mem.set_u32(p + 0x10, 0);
    } else if checked.1 <= e.mem.u32(p + 0x14) {
        e.mem.set_u32(p + 0x14, checked.1.wrapping_sub(1));
    }
    let count = e.mem.u32(p + 0xc);
    if count == 0 {
        e.mem.set_u32(p + 0xc, 1);
    } else if count > 3 {
        e.mem.set_u32(p + 0xc, 3);
    }
    let requested_rate = e.mem.u32(p + 0x30);
    if e.mem.u32(p + 0x20) != 0 {
        e.mem.set_u32(p + 0x30, 0);
    } else {
        let format_word = e.mem.u32(p + 8);
        let index = typed_call!(
            FAMILY,
            0x00e6_9d00,
            d3d_format_to_framebuffer_index(e, format_word)
        );
        let display_format = typed_call!(
            FAMILY,
            0x00e6_9c90,
            framebuffer_index_to_d3d_format(e, index)
        );
        let adapter_desc = e.get(this, NiDX9Renderer::pAdapterDesc);
        let width = e.mem.u32(p);
        let height = e.mem.u32(p + 4);
        let matched = typed_call!(
            FAMILY,
            0x00e7_b190,
            super::dx9_renderer_ops::match_adapter_fullscreen_mode(
                e,
                Ptr::new(adapter_desc),
                display_format,
                width,
                height,
                Ptr::new(p + 0x30)
            )
        );
        if matched == 0 {
            typed_call!(
                FAMILY,
                0x00e6_9ad0,
                set_last_error_string(e, Ptr::new(NO_FULLSCREEN_MODE_ERROR))
            );
            report_message(e, NO_FULLSCREEN_MODE_REPORT);
            return 0;
        }
        if requested_rate != e.mem.u32(p + 0x30) {
            report_message(e, CLOSE_REFRESH_RATE_TEXT);
        }
    }
    let interval_word = e.mem.u32(p + 0x34);
    if e.mem.u32(p + 0x20) != 0 {
        if interval_word != 0 && interval_word != PRESENT_INTERVAL_IMMEDIATE && interval_word != 1 {
            e.mem.set_u32(p + 0x34, PRESENT_INTERVAL_IMMEDIATE);
        }
    } else {
        let supported = e.mem.u32(device_desc.wrapping_add(0x18));
        if interval_word & supported == 0 {
            e.mem.set_u32(p + 0x34, 1);
        }
    }
    1
}

// Typed from 00e6c240
/// Queries Direct3D device capabilities and populates renderer limits and global render-state defaults.
pub fn query_device_caps(e: &mut Engine, this: Ptr<NiDX9Renderer>, _unused: u32) -> u8 {
    let base = this.addr();
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    let caps = base + NiDX9Renderer::kD3DCaps9.off;
    if e.vcall(device, SLOT_GET_DEVICE_CAPS, &args![caps]).i32() < 0 {
        copy_error_and_report(e, NO_DEVICE_CAPS_ERROR, NO_DEVICE_CAPS_REPORT);
        return 0;
    }
    let field = |e: &Engine, offset: u32| e.mem.u32(base + offset);
    let stages = field(e, 0x320);
    if stages < 2 || field(e, 0x324) < 2 {
        copy_error_and_report(e, NO_MULTI_TEXTURE_ERROR, NO_MULTI_TEXTURE_REPORT);
        return 0;
    }
    let set = |e: &mut Engine, offset: u32, value: u32| e.mem.set_u32(base + offset, value);
    let set_byte = |e: &mut Engine, offset: u32, value: u8| e.mem.set_u8(base + offset, value);
    let texture_caps = field(e, 0x2c8);
    set(e, NiDX9Renderer::uiRendFlags.off, 0);
    if texture_caps & 2 == 0 {
        set(e, NiDX9Renderer::uiRendFlags.off, 8);
    } else if texture_caps & 0x100 != 0 {
        set(e, NiDX9Renderer::uiRendFlags.off, 4);
    }
    let streams = field(e, 0x334);
    set(e, NiDX9Renderer::uiMaxStreams.off, streams);
    if e.get(this, NiDX9Renderer::bSWVertexCapable) != 0
        && e.get(this, NiDX9Renderer::bSWVertexSwitchable) == 0
    {
        set(e, NiDX9Renderer::uiMaxStreams.off, 4);
    }
    if e.get(this, NiDX9Renderer::uiMaxStreams) >= 4 {
        let value = e.get(this, NiDX9Renderer::uiRendFlags) | 2;
        set(e, NiDX9Renderer::uiRendFlags.off, value);
    }
    let raster = field(e, 0x2ac);
    let vertex_version = field(e, 0x348);
    let pixel_limit = field(e, 0x350);
    set_byte(
        e,
        NiDX9Renderer::bHardwareMipMap.off,
        low8(texture_caps >> 16) & 1,
    );
    let primitive = field(e, 0x298);
    set_byte(
        e,
        NiDX9Renderer::bDynamicTextures.off,
        low8(primitive >> 29) & 1,
    );
    let max_vertex = field(e, 0x37c);
    set(e, NiDX9Renderer::uiMaxVertexCount.off, max_vertex);
    set_byte(e, NiDX9Renderer::bFlag8a4.off, low8(raster >> 18) & 1);
    set_byte(e, NiDX9Renderer::bFlag8a5.off, low8(raster >> 19) & 1);
    set(
        e,
        NiDX9Renderer::uiMaxVertexShaderVersion.off,
        vertex_version,
    );
    let pixel_version = field(e, 0x358);
    set(e, NiDX9Renderer::uiMaxPixelShaderVersion.off, pixel_version);
    set(e, NiDX9Renderer::uiMaxShaderLimit.off, pixel_limit);
    set(e, 0x918, pixel_version);
    set(e, 0x91c, 0xffff_0000);
    set(e, 0x920, pixel_version);
    set(e, 0x924, pixel_limit);
    set(e, 0x928, 0xfffe_0000);
    set(e, 0x92c, pixel_limit);
    for offset in [0x930u32, 0x934, 0x938] {
        set(e, offset, 0xfffe_0000);
    }
    set(e, 0x93c, 2);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_f830,
        crate::shader::d3d_pass::set_max_blend_stages(e, crate::word_as(stages))
    );
    let textures = field(e, 0x324);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_f840,
        crate::shader::d3d_pass::set_max_textures(e, crate::word_as(textures))
    );
    let samplers = if e.get(this, NiDX9Renderer::uiMaxPixelShaderVersion) >= 0xffff_0200 {
        0x10
    } else {
        field(e, 0x320)
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_f850,
        crate::shader::d3d_pass::set_max_samplers(e, crate::word_as(samplers))
    );
    let vertex_caps = field(e, 0x2cc);
    let bit_10 = low8(vertex_caps >> 10) & 1;
    e.mem.set_u8(0x0126_f0d1, bit_10);
    let bit_26 = low8(field(e, 0x2cc) >> 26) & 1;
    for global in [0x0126_f058u32, 0x0126_f064, 0x0126_f0ac] {
        e.mem.set_u32(global, 0);
    }
    e.mem.set_u8(0x0126_f0d2, bit_26);
    for global in [
        0x0126_f0c4u32,
        0x0126_f0b8,
        0x0126_f0b0,
        0x0126_f0b4,
        0x0126_f0a4,
    ] {
        e.mem.set_u32(global, 3);
    }
    e.mem.set_u32(0x0126_f09c, 2 + u32::from(bit_26 != 0));
    for global in [
        0x0126_f0c8u32,
        0x0126_f0cc,
        0x0126_f0c0,
        0x0126_f0bc,
        0x0126_f054,
        0x0126_f050,
        0x0126_f078,
        0x0126_f074,
        0x0126_f07c,
        0x0126_f084,
        0x0126_f080,
        0x0126_f094,
    ] {
        e.mem.set_u32(global, 1);
    }
    for global in [
        0x0126_f060u32,
        0x0126_f05c,
        0x0126_f06c,
        0x0126_f068,
        0x0126_f070,
        0x0126_f088,
        0x0126_f090,
        0x0126_f08c,
        0x0126_f0a8,
        0x0126_f0a0,
    ] {
        e.mem.set_u32(global, 2);
    }
    e.mem.set_u32(0x0126_f098, 2 + u32::from(bit_10 != 0));
    let filter = if field(e, 0x2c8) & 0x400 != 0 {
        0x101
    } else {
        0
    };
    e.mem.set_u32(0x0126_f0e4, filter + 2);
    1
}

// Typed from 00e6c550
/// Picks default pixel formats for the four texture tables and builds 4x4 fallback `NiPixelData`.
pub fn create_default_pixel_data(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u8 {
    let base = this.addr();
    for block in 0..4u32 {
        let first = 0x16 * block;
        let holder = base + NiDX9Renderer::apDefaultPixelData.off + 4 * block;
        let format_at = holder - 0x10;
        e.mem.set_u32(format_at, 0);
        for entry in [1u32, 0, 2, 4, 3, 5] {
            let at = base + NiDX9Renderer::kTextureFormats.off + 4 * (entry + first);
            if e.mem.u32(at) != 0 {
                let format = e.mem.u32(at);
                e.mem.set_u32(format_at, format);
                break;
            }
        }
        let format = e.mem.u32(format_at);
        if format == 0 {
            continue;
        }
        let allocated = call_ni_alloc(e, PIXEL_DATA_SIZE);
        let pixels = if allocated != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    Ptr::new(allocated),
                    4u32,
                    4u32,
                    Ptr::new(format),
                    1u32,
                    1u32
                )
            )
            .addr()
        } else {
            0
        };
        assign_pointer(e, holder, pixels);
        let data = e.mem.u32(holder);
        let size = e.mem.u32(data.wrapping_add(0x64)) << 4;
        let table = e.mem.u32(data.wrapping_add(0x5c));
        let start = e
            .mem
            .u32(table)
            .wrapping_add(e.mem.u32(data.wrapping_add(0x50)));
        call_memset(e, start, 0xff, size);
    }
    let format = e.mem.u32(base + NiDX9Renderer::apDefaultFormats.off);
    if format == 0 {
        return 0;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x00a6_22d0,
        crate::animation::pixel_format::set_replacement_format(e, Ptr::new(format))
    );
    let format = e.mem.u32(base + NiDX9Renderer::apDefaultFormats.off);
    let value = e.mem.u32(format.wrapping_add(0x10));
    e.set(this, NiDX9Renderer::eDefaultFormat, value);
    1
}

// Typed from 00e6c690
/// Formats the adapter driver description into `szDriverDesc` (`+0x3c4`).
pub fn build_driver_description(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    let description = this.addr().wrapping_add(NiDX9Renderer::szDriverDesc.off);
    e.with_stack(ADAPTER_IDENTIFIER_SIZE, |e, identifier| {
        let identifier = identifier.addr();
        e.mem.set_u8(description, 0);
        call_memset(e, identifier, 0, ADAPTER_IDENTIFIER_SIZE);
        let direct3d = e.mem.u32(DIRECT3D);
        let adapter = e.get(this, NiDX9Renderer::uiAdapter);
        let result = e
            .vcall(
                direct3d,
                SLOT_GET_ADAPTER_IDENTIFIER,
                &args![adapter, 0u32, identifier],
            )
            .i32();
        if result >= 0 {
            let kind = match e.get(this, NiDX9Renderer::eDevType) {
                1 => HAL_TEXT,
                2 => REF_TEXT,
                3 => SW_TEXT,
                _ => UNKNOWN_TEXT,
            };
            let flags = typed_call!(FAMILY, 0x00e6_9c00, format_behavior_flags(e, this));
            e.call(
                NI_SPRINTF,
                &args![
                    description,
                    DRIVER_DESC_SIZE,
                    DRIVER_DESC_FORMAT,
                    identifier.wrapping_add(ADAPTER_IDENTIFIER_DESC_OFFSET),
                    kind,
                    flags
                ],
            );
        }
        description
    })
}

// Typed from 00e6c760
pub fn set_global_renderer_word(e: &mut Engine, _this: Ptr<NiDX9Renderer>, word: u32) -> bool {
    e.mem.set_u32(STORED_RENDERER_WORD, word);
    true
}

// Typed from 00e6c770
pub fn global_renderer_word(e: &mut Engine, _this: Ptr<NiDX9Renderer>) -> u32 {
    e.mem.u32(STORED_RENDERER_WORD)
}

// Typed from 00e6cf40
/// `NiDX9Renderer::Do_SetScreenSpaceCameraData`.
pub fn set_screen_space_camera_data(e: &mut Engine, this: Ptr<NiDX9Renderer>, port: Ptr) {
    let t = this.addr();
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return;
    }
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let target_width = e.vcall(group, 0x8c, &args![0u32]).u32();
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let target_height = e.vcall(group, 0x90, &args![0u32]).u32();
    let wf = camera::unsigned_to_float(e, target_width);
    let hf = camera::unsigned_to_float(e, target_height);
    let constant = |e: &Engine, a: u32| x87_quiet_bits(e.mem.u32(a));
    let minus_one = constant(e, SCREEN_MINUS_ONE);
    let half_x = constant(e, SCREEN_VIEW_X);
    let half_y = constant(e, SCREEN_VIEW_Y);
    let set = |e: &mut Engine, offset: u32, value: u32| capture::set_word(e, t, offset, value);
    let view_off = NiDX9Renderer::m_kViewMatrix.off;
    let view_values = [
        FLOAT_ONE_BITS,
        0,
        0,
        0,
        0,
        minus_one,
        0,
        0,
        0,
        0,
        FLOAT_ONE_BITS,
        0,
        half_x,
        half_y,
        FLOAT_ONE_BITS,
        FLOAT_ONE_BITS,
    ];
    for (i, v) in (0u32..).zip(view_values) {
        set(e, view_off + 4 * i, v);
    }
    let inverse_off = NiDX9Renderer::m_kInverseView.off;
    let inverse_values = [
        FLOAT_ONE_BITS,
        0,
        0,
        0,
        0,
        minus_one,
        0,
        0,
        0,
        0,
        FLOAT_ONE_BITS,
        0,
        half_y,
        half_y,
        minus_one,
        FLOAT_ONE_BITS,
    ];
    for (i, v) in (0u32..).zip(inverse_values) {
        set(e, inverse_off + 4 * i, v);
    }
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    capture::own_image(e, t.wrapping_add(view_off), MATRIX_SIZE, |e, view| {
        e.vcall(device, SLOT_SET_TRANSFORM, &args![D3DTS_VIEW, view]);
    });
    for (i, v) in (0u32..).zip([FLOAT_ONE_BITS, 0, 0]) {
        set(e, NiDX9Renderer::kModelDirectionA.off + 4 * i, v);
        set(e, NiDX9Renderer::kDirectionA.off + 4 * i, v);
    }
    for (i, v) in (0u32..).zip([0, minus_one, 0]) {
        set(e, NiDX9Renderer::kModelDirectionB.off + 4 * i, v);
        set(e, NiDX9Renderer::kDirectionB.off + 4 * i, v);
    }
    set(e, NiDX9Renderer::fNearPlane.off, FLOAT_ONE_BITS);
    let range = constant(e, SCREEN_RANGE);
    set(e, NiDX9Renderer::fDepthRange.off, range);
    let proj_off = NiDX9Renderer::m_kProjMatrix.off;
    let scale = constant(e, SCREEN_SCALE);
    let x_offset = x87_div(
        f64::from_bits(e.mem.u64(SCREEN_X_OFFSET_DOUBLE)),
        x87_load32(wf),
    );
    let y_offset = x87_div(1.0, x87_load32(hf));
    let depth = constant(e, SCREEN_DEPTH);
    let depth_offset = constant(e, SCREEN_DEPTH_OFFSET);
    let proj_values = [
        scale,
        0,
        0,
        0,
        0,
        scale,
        0,
        0,
        0,
        0,
        depth,
        0,
        x87_store32(x_offset),
        x87_store32(y_offset),
        depth_offset,
        FLOAT_ONE_BITS,
    ];
    for (i, v) in (0u32..).zip(proj_values) {
        set(e, proj_off + 4 * i, v);
    }
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    capture::own_image(e, t.wrapping_add(proj_off), MATRIX_SIZE, |e, proj| {
        e.vcall(device, SLOT_SET_TRANSFORM, &args![D3DTS_PROJECTION, proj]);
    });
    let p = port.addr();
    e.with_stack(0x18, |e, viewport| {
        let v = viewport.addr();
        let rectangle = if p != 0 {
            let word = |e: &Engine, i: u32| e.mem.u32(p + 4 * i);
            let w = x87_load32(wf);
            let h = x87_load32(hf);
            let x = camera::chop_low_word(x87_mul(w, x87_load32(word(e, 0))));
            let y = camera::chop_low_word(x87_mul(x87_sub(1.0, x87_load32(word(e, 2))), h));
            let span = x87_sub(x87_load32(word(e, 1)), x87_m32(word(e, 0)));
            let width = camera::chop_low_word(x87_mul(w, span));
            let span = x87_sub(x87_load32(word(e, 2)), x87_m32(word(e, 3)));
            let height = camera::chop_low_word(x87_mul(h, span));
            [x, y, width, height]
        } else {
            [0, 0, target_width, target_height]
        };
        for (i, value) in (0u32..).zip(rectangle) {
            e.mem.set_u32(v + 4 * i, value);
        }
        e.mem.set_u32(v + 0x10, 0);
        e.mem.set_u32(v + 0x14, FLOAT_ONE_BITS);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        e.vcall(device, SLOT_SET_VIEWPORT, &args![v]);
    });
    let far = constant(e, SCREEN_FAR);
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, 0x48, &args![FLOAT_ONE_BITS, far]);
}

// Typed from 00e6d710
pub fn purge_geometry_data(e: &mut Engine, this: Ptr<NiDX9Renderer>, object: u32) -> u32 {
    if object == 0 || e.mem.u32(object.wrapping_add(0x1c)) == 0 {
        return object;
    }
    let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
    e.vcall(manager, 0x18, &args![object]).u32()
}

// Typed from 00e6d740
pub fn free_skin_bone_buffer(e: &mut Engine, _this: Ptr, object: Ptr) {
    let o = object.addr();
    let block = e.mem.u32(o.wrapping_add(0x28));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1110,
        crate::dispatch::object_callbacks::release_2(e, Ptr::new(block))
    );
    e.mem.set_u32(o.wrapping_add(0x28), 0);
    e.mem.set_u32(o.wrapping_add(0x24), 0);
}

// Typed from 00e6da60
/// Prepares a geometry buffer data's vertex streams and rolls back on failure.
pub fn prepare_geometry_streams(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    data: Ptr,
    object: Ptr,
    partition: u32,
    source: u32,
) -> bool {
    let d = data.addr();
    let o = object.addr();
    let prepared = e.with_stack(0x24, |e, locals| {
        let l = locals.addr();
        let count = l;
        let first = l + 4;
        let second = l + 8;
        let source_object = l + 0xc;
        let mut answered = false;
        if source != 0 {
            answered = e.vcall(source, 0xb0, &args![source_object, count]).u8() != 0;
        }
        if !answered {
            if partition != 0 && e.mem.u16(partition.wrapping_add(0x20)) > 4 {
                return None;
            }
            e.mem.set_u32(l + 0x20, source);
            e.mem.set_u32(count, 1);
            let vb_manager = e.get(this, NiDX9Renderer::pVBManager);
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e8_c120,
                crate::shader::d3d_stage_state_pool::vb_manager_layout_vertex_format(
                    e,
                    crate::word_as(vb_manager),
                    crate::word_as(object),
                    crate::word_as(partition),
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(l + 0x1c),
                    crate::word_as(l + 0x18),
                    crate::word_as(l + 0x14),
                    crate::word_as(l + 0x10),
                    crate::word_as(l + 0x20)
                )
            );
        }
        Some((
            e.mem.u32(count),
            e.mem.u32(first),
            e.mem.u32(second),
            e.mem.u32(source_object),
        ))
    });
    let Some((count, first, second, source_object)) = prepared else {
        return false;
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_ef10,
        crate::shader::d3d_geometry_buffers::buffer_data_set_stream_count(
            e,
            crate::word_as(data),
            crate::word_as(count)
        )
    );
    if first != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_f010,
            crate::shader::d3d_geometry_buffers::buffer_data_set_fvf(
                e,
                crate::word_as(data),
                crate::word_as(first)
            )
        );
        if e.mem.u32(d.wrapping_add(0x20)) > 0 {
            let slots = e.mem.u32(d.wrapping_add(0x24));
            e.mem.set_u32(slots, second);
        }
    } else {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_f040,
            crate::shader::d3d_geometry_buffers::buffer_data_set_declaration(
                e,
                crate::word_as(data),
                crate::word_as(source_object)
            )
        );
        let mut index = 0u32;
        while index < count {
            let stream = e.vcall(source, 0xa0, &args![index]).u32();
            if index < e.mem.u32(d.wrapping_add(0x20)) {
                let slots = e.mem.u32(d.wrapping_add(0x24));
                e.mem.set_u32(slots.wrapping_add(index * 4), stream);
            }
            index += 1;
        }
    }
    let has_28 = e.mem.u32(o.wrapping_add(0x28)) != 0;
    let has_24 = e.mem.u32(o.wrapping_add(0x24)) != 0;
    let top_bits = has_24 && e.mem.u16(o.wrapping_add(0xc)) & 0xf000 != 0;
    let mut low = u32::from(e.mem.u16(o.wrapping_add(0xc))) & 1;
    let limit = e.global::<u32>(STREAM_LIMIT);
    if low > limit {
        low = limit;
    }
    let mut flags = 0u32;
    if has_28 {
        flags = 0x40_0000;
    }
    if has_24 {
        flags |= 0x80_0000;
    }
    if top_bits {
        flags |= 0x20_0000;
    }
    e.mem.set_u32(d.wrapping_add(4), (low << 24) | flags);
    if source != 0 && e.get(this, NiDX9Renderer::bSWVertexCapable) != 0 {
        let value = e.vcall(source, 0xa8, &args![]).u8();
        e.mem.set_u8(d.wrapping_add(0x14), value);
    }
    let mut index = 0u32;
    while index < count {
        let vb_manager = e.get(this, NiDX9Renderer::pVBManager);
        if !typed_call!(
            crate::draw::FAMILY,
            0x00e8_bfa0,
            crate::draw::packing::remake_chip(e, Ptr::new(vb_manager), data, index)
        ) {
            while index != 0 {
                let owner = e.mem.u32(d.wrapping_add(8));
                e.vcall(owner, 0x1c, &args![data, index]);
                index -= 1;
            }
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00e6dc80
pub fn create_rendered_texture_data(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: Ptr,
    value: u32,
) -> bool {
    if e.mem
        .u32(texture.addr().wrapping_add(TEXTURE_RENDERER_DATA_OFFSET))
        == 0
    {
        let data = engine_core::typed_call!(
            super::FAMILY,
            0x00e8_ff60,
            super::d3d_dx9_textures::rendered_texture_data_create(
                e,
                texture.addr(),
                this.addr(),
                value
            )
        );
        if data == 0 {
            return false;
        }
        map_set_at(
            e,
            this.addr().wrapping_add(NiDX9Renderer::kTextureDataMap.off),
            texture.addr(),
            data,
        );
    }
    true
}

// Typed from 00e6dcc0
/// Creates source cube-map renderer data under `kTextureLock`.
/// Verified in the executable: returning early when `texture + 0x24 != 0` skips
/// `LeaveCriticalSection`, matching the game binary verbatim.
pub fn create_source_cube_map_data(e: &mut Engine, this: Ptr<NiDX9Renderer>, texture: Ptr) -> bool {
    let lock = this.addr().wrapping_add(NiDX9Renderer::kTextureLock.off);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![lock]);
    if e.mem
        .u32(texture.addr().wrapping_add(TEXTURE_RENDERER_DATA_OFFSET))
        != 0
    {
        return true;
    }
    let data = engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_abf0, crate::shader::d3d_texture_data::cube_map_data_create(e, crate::word_as(texture), crate::word_as(this)); registers texture, this).u32();
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![lock]);
    data != 0
}

// Typed from 00e6dd00
pub fn create_dynamic_texture_data(e: &mut Engine, this: Ptr<NiDX9Renderer>, texture: u32) -> bool {
    if e.mem
        .u32(texture.wrapping_add(TEXTURE_RENDERER_DATA_OFFSET))
        != 0
    {
        return true;
    }
    let data = engine_core::typed_call!(
        super::FAMILY,
        0x00e9_01a0,
        super::d3d_dx9_textures::rendered_cube_map_data_create(e, texture, this.addr())
    );
    if data == 0 {
        return false;
    }
    map_set_at(
        e,
        this.addr()
            .wrapping_add(NiDX9Renderer::kDynamicTextureMap.off),
        texture,
        data,
    );
    true
}

// Typed from 00e6dd40
pub fn create_rendered_cube_map_data(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: u32,
) -> bool {
    let data = e
        .mem
        .u32(texture.wrapping_add(TEXTURE_RENDERER_DATA_OFFSET));
    if data != 0 && e.vcall(data, 0xac, &args![]).u32() != 0 {
        return true;
    }
    let data = engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_04c0, crate::shader::d3d_dx9_textures::dynamic_texture_data_create(e, crate::word_as(texture)); registers texture).u32();
    if data == 0 {
        return false;
    }
    map_set_at(
        e,
        this.addr()
            .wrapping_add(NiDX9Renderer::kRenderedTextureMap.off),
        texture,
        data,
    );
    true
}

// Typed from 00e6dd90
/// `NiDX9Renderer::LockDynamicTexture`.
pub fn lock_dynamic_texture(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: u32,
    pitch: Ptr,
) -> u32 {
    e.mem.set_u32(pitch.addr(), 0);
    if texture == 0 {
        return 0;
    }
    let data = e.vcall(texture, 0xac, &args![]).u32();
    if data == 0 || e.vcall(data, 0xb8, &args![]).bool() {
        return 0;
    }
    let dynamic = e.get(this, NiDX9Renderer::bDynamicTextures) != 0;
    let surface = locked_texture(e, data, dynamic);
    let flags = if dynamic { LOCK_DISCARD_FLAG } else { 0 };
    if surface == 0 {
        return 0;
    }
    e.with_stack(8, |e, locked| {
        let result =
            engine_core::native_draw::lock_rect(e, surface, 0, locked.addr(), 0, flags).i32();
        if result < 0 {
            report_d3d_error(e, LOCK_FAILED_FORMAT, result);
            return 0;
        }
        let row_pitch = e.mem.u32(locked.addr());
        let bits = e.mem.u32(locked.addr().wrapping_add(4));
        e.mem.set_u32(pitch.addr(), row_pitch);
        e.vcall(data, 0xbc, &args![1u32]);
        bits
    })
}

// Typed from 00e6de70
/// `NiDX9Renderer::UnLockDynamicTexture`.
pub fn unlock_dynamic_texture(e: &mut Engine, this: Ptr<NiDX9Renderer>, texture: u32) -> bool {
    if texture == 0 {
        return false;
    }
    let data = e.vcall(texture, 0xac, &args![]).u32();
    if data == 0 || !e.vcall(data, 0xb8, &args![]).bool() {
        return false;
    }
    let dynamic = e.get(this, NiDX9Renderer::bDynamicTextures) != 0;
    let surface = locked_texture(e, data, dynamic);
    if surface == 0 {
        return false;
    }
    let result = engine_core::native_draw::unlock_rect(e, surface, 0).i32();
    if result < 0 {
        report_d3d_error(e, UNLOCK_FAILED_FORMAT, result);
        return false;
    }
    if e.get(this, NiDX9Renderer::bDynamicTextures) == 0 {
        let target = e.vcall(data, 0x9c, &args![]).u32();
        if target == 0 {
            return false;
        }
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let result = e
            .vcall(device, SLOT_UPDATE_TEXTURE, &args![surface, target])
            .i32();
        if result < 0 {
            report_d3d_error(e, UPDATE_FAILED_FORMAT, result);
            return false;
        }
    }
    e.vcall(data, 0xbc, &args![0u32]);
    true
}

// Typed from 00e6df60
pub fn remove_dynamic_texture_data(e: &mut Engine, this: Ptr<NiDX9Renderer>, texture: u32) -> bool {
    remove_texture_data_in_map(e, this, texture, NiDX9Renderer::kDynamicTextureMap.off)
}

// Typed from 00e6df80
pub fn remove_rendered_texture_data(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: Ptr,
) -> bool {
    remove_texture_data_in_map(e, this, texture.addr(), NiDX9Renderer::kTextureDataMap.off)
}
