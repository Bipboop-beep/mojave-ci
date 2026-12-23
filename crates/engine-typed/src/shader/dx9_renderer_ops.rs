//! `NiDX9Renderer` initialization, device reset/recreate, render-target management, texture
//! copies, geometry precaching, batch/strip/line/skinned/screen-quad rendering and shader-list
//! cleanup (gamebryo-057).
//!
//! Floats follow the running thread's x87 control word (`engine_core::x87::*`) so every store,
//! comparison, rounding mode and quieted NaN matches the executable on every thread.

use super::bs_shader::{assign_pointer, clear_pointer, release_reference};
use super::dx9_renderer::{
    self as core_dx9, call_memset, call_ni_alloc, copy_error_and_report, map_remove_at, map_set_at,
    release_fixed_string, remove_texture_data_in_map, report_d3d_error, report_message,
    report_message_with, stream_chip_lookup, ADAPTER_LIST, CHOOSE_DEPTH_FORMAT,
    CLEARED_FORMAT_BLOCK, DATA_SET_FIRST_WORD, DATA_SET_SOURCE_OBJECT, DATA_SET_STREAM_COUNT,
    DEFAULT_NEAR_PLANE, DIRECT3D, DIRECT3D_IS_EX, FIXED_STRING_MAKE, FREE_BATCH_NODES,
    IMPORT_ENTER_CRITICAL_SECTION, IMPORT_INTERLOCKED_INCREMENT, IMPORT_LEAVE_CRITICAL_SECTION,
    PIXEL_DATA_SIZE, PRESENT_PARAMETERS_SIZE, SCREEN_MINUS_ONE, SLOT_DRAW_INDEXED_PRIMITIVE,
    SLOT_SET_VIEWPORT,
};
use super::layout::NiDX9Renderer;
use super::program_factory::{ni_free_bytes, ni_free_sized};
use super::{low8, FAMILY};
use crate::draw::camera;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    fistp, fistp_chop, x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// RTTI records checked or returned across `NiDX9Renderer` operations.
const RTTI_NI_DX9_RENDERER: u32 = 0x0126_f0f0;
const RTTI_SHADER_BUFFER: u32 = 0x0126_f5d8;
const RTTI_RENDER_BUFFER: u32 = 0x0126_f59c;
const RTTI_DEPTH_BUFFER: u32 = 0x0126_f5ac;
const RTTI_RENDERED_CUBE_MAP: u32 = 0x0127_08e4;
const RTTI_GEOMETRY: u32 = 0x011f_5b70;
const RTTI_TRI_SHAPE: u32 = 0x011f_4a40;
const RTTI_TRI_STRIPS: u32 = 0x011f_4a20;
const RTTI_TEXTURE_A: u32 = 0x011f_4a88;
const RTTI_TEXTURE_B: u32 = 0x011f_4a70;
const RTTI_EFFECT_CAST: u32 = 0x011f_4a28;
const RTTI_SKIN_INSTANCE: u32 = 0x011f_49d8;

/// Static globals and float/double constants.
const ZEROED_VALUE: u32 = 0x0126_efd4;
const ZEROED_FLAG: u32 = 0x0126_efd1;
const TWO_TO_32: u32 = 0x0109_9378;
const RATIO_LIMIT_DOUBLE: u32 = 0x0101_de30;
const CAMERA_WORDS_SLOT_18C: [u32; 4] = [0x011f_426c, 0x011a_946c, 0x011a_9478, 0x011a_9484];
const DEFAULT_BOUND: u32 = 0x011f_4288;
const SCALE_TO_BYTE: u32 = 0x0101_e568;
const SCALE_FROM_BYTE: u32 = 0x0102_31e8;
const HALF_PIXEL_DOUBLE: u32 = 0x0101_1588;
const NODE_POOL_LOCK: u32 = 0x011c_5f80;
const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const NODE_POOL_FREE: u32 = 0x011c_5f58;
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const UNKNOWN_FORMAT_STRING: u32 = 0x0101_5890;
const CLIPPER_IMAGE_NAME: u32 = 0x010e_dbb8;

/// Vtables written by constructors and destructors.
const ADAPTER_INFO_VTABLE: u32 = 0x010e_eca4;
const RESET_CALLBACK_ARRAY_VTABLE: u32 = 0x010e_daec;
const LOST_CALLBACK_ARRAY_VTABLE: u32 = 0x010e_daf4;

/// Messages and error strings.
const INVALID_DEVICE_TYPE_ERROR: u32 = 0x010e_e20c;
const INVALID_DEVICE_ID_REPORT: u32 = 0x010e_e1c8;
const INVALID_ADAPTER_ERROR: u32 = 0x010e_e1a0;
const INVALID_ADAPTER_REPORT: u32 = 0x010e_e160;
const ATTEMPTING_REPORT: u32 = 0x010e_e118;
const DEVICE_NOT_VALID_ERROR: u32 = 0x010e_e0e8;
const NO_DEVICE_OF_TYPE_REPORT: u32 = 0x010e_e0ac;
const FEWER_BACK_BUFFERS_REPORT: u32 = 0x010e_e048;
const NEXT_LOWER_TYPE_REPORT: u32 = 0x010e_dfe0;
const NO_HARDWARE_DEVICE_ERROR: u32 = 0x010e_dfac;
const NO_DEVICE_OF_ANY_TYPE_REPORT: u32 = 0x010e_df60;
const NO_TEXTURE_DEFAULTS_REPORT: u32 = 0x010e_df10;
const NO_REFERENCE_DEVICE_ERROR: u32 = 0x010e_dedc;
const NO_REFERENCE_DEVICE_REPORT: u32 = 0x010e_de88;
const NO_HARDWARE_OF_ANY_TYPE_REPORT: u32 = 0x010e_de30;
const BEGIN_GROUP_FAILED_FORMAT: u32 = 0x010e_dc58;
const OUTPUT_TARGET_FAILED_REASON: u32 = 0x010e_dc18;
const DEPTH_STENCIL_FAILED_REASON: u32 = 0x010e_dc90;
const DEPTH_STENCIL_NULL_FAILED_REASON: u32 = 0x010e_dbc8;
const FAST_COPY_FAILED_FORMAT: u32 = 0x010e_dd38;
const COPY_FAILED_FORMAT: u32 = 0x010e_dd7c;
const FORMATS_DIFFER_REASON: u32 = 0x010e_dd60;
const NO_RENDERER_DATA_REASON: u32 = 0x010e_dcd8;
const NULL_SURFACE_REASON: u32 = 0x010e_dcf0;
const FAST_COPY_STRETCH_FAILED_FORMAT: u32 = 0x010e_dd04;
const COPY_STRETCH_FAILED_FORMAT: u32 = 0x010e_dda0;
const INDEX_LOCK_FAILED_REPORT: u32 = 0x010e_ddd0;
const RESET_CALLBACK_FAILED_REPORT: u32 = 0x010e_e2e8;
const RESET_CALLBACK_AFTER_FAILED_REPORT: u32 = 0x010e_e238;
const RESET_DEFAULTS_FAILED_REPORT: u32 = 0x010e_e298;
const RECREATE_RESET_FAILED_REPORT: u32 = 0x010e_e398;
const RECREATE_RECOVER_FAILED_REPORT: u32 = 0x010e_e348;
const PRECACHE_NO_SHADER_REPORT: u32 = 0x010e_e404;
const NO_BATCH_SHADER_REPORT: u32 = 0x010e_e438;

/// Non-native / overridable callees called by address.
const COLOR_CONSTRUCT: u32 = 0x004a_7800;
const SOURCE_TEXTURE_CREATE: u32 = 0x00a5_ff10;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40; // overridable
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060; // overridable
const CREATE_BACK_BUFFER: u32 = 0x00e7_d6b0;
const GEOMETRY_GROUP_MANAGER_CREATE: u32 = 0x00e8_8eb0;
const LIGHT_MANAGER_CONSTRUCT: u32 = 0x00e8_bae0;
const SCREEN_FILL_VERTICES: u32 = 0x00e8_c570;
const VB_MANAGER_CONSTRUCT: u32 = 0x00e8_d0e0;
const INDEX_BUFFER_UPDATE: u32 = 0x00e8_f200;
const INDEX_BUFFER_LINES: u32 = 0x00e8_f520;
const IB_MANAGER_CONSTRUCT: u32 = 0x00e8_fb20;
const INDEX_BUFFER_CREATE: u32 = 0x00e8_fc50;
const TEXTURE_MANAGER_CONSTRUCT: u32 = 0x00e9_0a80;
const RENDER_STATE_CREATE: u32 = 0x00e9_1590;

/// COM / Direct3D vtable slot offsets.
const SLOT_CREATE_DEVICE: u32 = 0x40;
const SLOT_CREATE_DEVICE_EX: u32 = 0x50;
const SLOT_CHECK_DEPTH_STENCIL_MATCH: u32 = 0x30;
const SLOT_SURFACE_GET_DESC: u32 = 0x30;
const SLOT_SURFACE_LOCK_RECT: u32 = 0x34;
const SLOT_SURFACE_UNLOCK_RECT: u32 = 0x38;
const SLOT_DEVICE_RESET: u32 = 0x40;
const SLOT_DEVICE_STRETCH_RECT: u32 = 0x88;
const SLOT_DEVICE_CLEAR: u32 = 0xac;
const SLOT_DRAW_PRIMITIVE: u32 = 0x144;
const SLOT_SET_STREAM_SOURCE: u32 = 0x190;
const SLOT_SET_INDICES: u32 = 0x1a0;

/// Offsets inside `NiDX9Renderer` beyond named scalar fields.
const LOCK_FIRST_OFFSET: u32 = 0x80;
const LOCK_SECOND_OFFSET: u32 = 0x100;
const WINDOW_TARGET_MAP_OFFSET: u32 = 0x890;
const INIT_PARAMS_OFFSET: u32 = 0xa98;
const WIDESCREEN_FLAG_OFFSET: u32 = 0xad0;
const RESET_CALLBACKS_FNS_OFFSET: u32 = 0xad8;
const RESET_CALLBACKS_COUNT_OFFSET: u32 = 0xade;
const RESET_CALLBACKS_DATA_OFFSET: u32 = 0xae8;
const DEPTH_FORMAT_MAP_OFFSET: u32 = 0xb14;
const DRAWN_BOUND_OFFSET: u32 = 0x664;
const PREPACK_RECORD_SIZE: u32 = 0x24;
const BATCH_NODE_SIZE: u32 = 0x10;
const PRESENT_PARAMS_OFFSET_IN_DATA: u32 = 0x20;
const RENDERER_SIZE: u32 = 0xb80;

/// `Initialize` stack frame layout.
const INIT_FRAME_SIZE: u32 = 0x90;
const FRAME_BLOCK_OUT: u32 = 0x10;
const FRAME_DEPTH_OUT: u32 = 0x14;
const FRAME_EX_OUT: u32 = 0x18;
const FRAME_EX_RETRY_OUT: u32 = 0x1c;
const FRAME_MODE: u32 = 0x24;
const FRAME_FRUSTUM: u32 = 0x3c;
const FRAME_PRESENT: u32 = 0x58;

#[inline(always)]
#[allow(clippy::cast_possible_truncation)]
fn low16(word: u32) -> u16 {
    word as u16
}

#[inline(always)]
#[allow(clippy::cast_possible_wrap)]
fn as_i32(word: u32) -> i32 {
    word as i32
}

#[inline(always)]
#[allow(clippy::cast_possible_wrap)]
fn as_i16(word: u16) -> i16 {
    word as i16
}

#[inline(always)]
#[allow(clippy::cast_sign_loss)]
fn i32_bits(value: i32) -> u32 {
    value as u32
}

#[inline(always)]
fn call_memcpy(e: &mut Engine, dst: u32, src: u32, len: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, dst, src, len)
    );
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn call_add_object_to_group(
    e: &mut Engine,
    manager: u32,
    group: u32,
    data: u32,
    skin: u32,
    skinned: u8,
    first: u32,
    second: u32,
) {
    typed_call!(
        FAMILY,
        0x00e8_8dc0,
        super::state::add_object_to_group(
            e,
            manager,
            group,
            Ptr::new(data),
            Ptr::new(skin),
            skinned,
            first,
            second
        )
    );
}

#[inline(always)]
fn call_is_skinned(e: &mut Engine, this: Ptr<NiDX9Renderer>, geometry: Ptr, shader: u32) -> bool {
    typed_call!(
        crate::render::FAMILY,
        0x00e7_2c20,
        crate::render::draw::is_skinned(e, this.cast(), geometry, shader)
    )
}

#[inline(always)]
fn call_cast_rtti_if_nonzero(e: &mut Engine, object: u32, rtti: u32) -> u32 {
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00e6_9b00,
        core_dx9::cast_by_rtti(e, Ptr::new(object), rtti)
    )
}

/// Inline RTTI chain walk matching `00e736b0` (`reset_device`) in the executable.
fn inline_cast_rtti(e: &mut Engine, object: u32, rtti: u32) -> u32 {
    if object == 0 {
        return 0;
    }
    let mut link = e.vcall(object, 0xc, &args![]).u32();
    while link != 0 {
        if link == rtti {
            return object;
        }
        link = e.mem.u32(link.wrapping_add(4));
    }
    0
}

/// First stream's stride of `stream`, or 0 when `stream` has no streams.
fn first_stream_stride(e: &Engine, stream: u32) -> u32 {
    if e.mem.u32(stream.wrapping_add(0x20)) != 0 {
        e.mem.u32(e.mem.u32(stream.wrapping_add(0x24)))
    } else {
        0
    }
}

/// First `NiTPointerMap` node across all buckets, or 0 if empty.
fn map_first_node(e: &Engine, map: u32) -> u32 {
    let count = e.mem.u32(map.wrapping_add(4));
    let buckets = e.mem.u32(map.wrapping_add(8));
    let mut i = 0u32;
    while i < count {
        let node = e.mem.u32(buckets.wrapping_add(4 * i));
        if node != 0 {
            return node;
        }
        i += 1;
    }
    0
}

/// Next `NiTPointerMap` node after `node`, or 0 at end of map.
fn map_next_node(e: &mut Engine, map: u32, node: u32) -> u32 {
    let next = e.mem.u32(node);
    if next != 0 {
        return next;
    }
    let key = e.mem.u32(node.wrapping_add(4));
    let mut i = e.vcall(map, 4, &args![key]).u32().wrapping_add(1);
    let count = e.mem.u32(map.wrapping_add(4));
    while i < count {
        let buckets = e.mem.u32(map.wrapping_add(8));
        let found = e.mem.u32(buckets.wrapping_add(4 * i));
        if found != 0 {
            return found;
        }
        i += 1;
    }
    0
}

/// Unlinks and frees every pre-pack record under `key` owned by `owner` at `owner_offset`.
fn unlink_prepack_records(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    key: u32,
    owner_offset: u32,
    owner: u32,
) {
    let map = this.addr().wrapping_add(NiDX9Renderer::kPrePackObjects.off);
    let (hit, head) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let hit = core_dx9::map_get_at(e, map, key, slot);
        (hit, e.mem.u32(slot.addr()))
    });
    if !hit {
        return;
    }
    let mut record = head;
    let mut previous = 0u32;
    while record != 0 {
        if e.mem.u32(record.wrapping_add(owner_offset)) == owner {
            let next = if previous != 0 {
                let after = e.mem.u32(record.wrapping_add(0x20));
                e.mem.set_u32(previous.wrapping_add(0x20), after);
                e.mem.u32(record.wrapping_add(0x20))
            } else if e.mem.u32(record.wrapping_add(0x20)) != 0 {
                let after = e.mem.u32(record.wrapping_add(0x20));
                map_set_at(e, map, key, after);
                e.mem.u32(record.wrapping_add(0x20))
            } else {
                map_remove_at(e, map, key);
                0
            };
            e.mem.set_u32(record.wrapping_add(0x20), 0);
            ni_free_sized(e, record, PREPACK_RECORD_SIZE);
            record = next;
        } else {
            previous = record;
            record = e.mem.u32(record.wrapping_add(0x20));
        }
    }
}

/// Unlinks all pre-pack records across every stream of `data` under both renderer locks.
fn unlink_data_streams(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    data: u32,
    owner_offset: u32,
    owner: u32,
) {
    if e.mem.u32(data.wrapping_add(0x20)) == 0 || e.mem.u32(e.mem.u32(data.wrapping_add(0x28))) == 0
    {
        return;
    }
    let t = this.addr();
    let (first_lock, second_lock) = (
        t.wrapping_add(LOCK_FIRST_OFFSET),
        t.wrapping_add(LOCK_SECOND_OFFSET),
    );
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![first_lock]);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![second_lock]);
    let mut index = 0u32;
    if e.mem.u32(data.wrapping_add(0x20)) != 0 {
        loop {
            let array = e.mem.u32(data.wrapping_add(0x28));
            let element = e.mem.u32(array.wrapping_add(index * 4));
            let key = e.mem.u32(element.wrapping_add(4));
            unlink_prepack_records(e, this, key, owner_offset, owner);
            index += 1;
            if index >= e.mem.u32(data.wrapping_add(0x20)) {
                break;
            }
        }
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![second_lock]);
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![first_lock]);
}

/// Allocates and prepends a pre-pack record in `kPrePackObjects` under `key`.
fn chain_prepack_record(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    key: u32,
    populate_record: impl FnOnce(&mut Engine, u32),
) {
    let record = call_ni_alloc(e, PREPACK_RECORD_SIZE);
    populate_record(e, record);
    let map = this.addr().wrapping_add(NiDX9Renderer::kPrePackObjects.off);
    let (hit, previous) = e.with_stack(4, |e, slot| {
        let hit = core_dx9::map_get_at(e, map, key, slot);
        (hit, e.mem.u32(slot.addr()))
    });
    e.mem
        .set_u32(record.wrapping_add(0x20), if hit { previous } else { 0 });
    map_set_at(e, map, key, record);
}

/// Writes an `NiRect` `(left, right, top, bottom)` into a Win32 `RECT` `(left, top, right, bottom)`.
fn write_rect_from_ni_rect(e: &mut Engine, at: u32, rect: u32) {
    let left = e.mem.u32(rect);
    let right = e.mem.u32(rect.wrapping_add(4));
    let top = e.mem.u32(rect.wrapping_add(8));
    let bottom = e.mem.u32(rect.wrapping_add(0xc));
    e.mem.set_u32(at, left);
    e.mem.set_u32(at + 4, top);
    e.mem.set_u32(at + 8, right);
    e.mem.set_u32(at + 0xc, bottom);
}

/// Geometry bound pointer (`geometry + 0x20`, falling back to `DEFAULT_BOUND`).
fn geometry_bound(e: &Engine, geometry: u32) -> u32 {
    let bound = e.mem.u32(geometry.wrapping_add(0x20));
    if bound != 0 {
        bound
    } else {
        DEFAULT_BOUND
    }
}

/// Copies a geometry's 4-word bound into host words.
fn bound_words(e: &Engine, geometry: u32) -> [u32; 4] {
    let bound = geometry_bound(e, geometry);
    [
        e.mem.u32(bound),
        e.mem.u32(bound.wrapping_add(4)),
        e.mem.u32(bound.wrapping_add(8)),
        e.mem.u32(bound.wrapping_add(0xc)),
    ]
}

/// Stores the drawn bound into `this + 0x664..0x674` (radius quieted via `FLD`/`FSTP`).
fn copy_drawn_bound(e: &mut Engine, this: Ptr<NiDX9Renderer>, bound: [u32; 4]) {
    let t = this.addr();
    e.mem.set_u32(
        t.wrapping_add(DRAWN_BOUND_OFFSET + 0xc),
        x87_quiet_bits(bound[3]),
    );
    e.mem.set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET), bound[0]);
    e.mem
        .set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET + 4), bound[1]);
    e.mem
        .set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET + 8), bound[2]);
}

/// Calls shader setup slots `+0x78..+0x88` with `m_pkCurrProp`.
fn shader_setup_slots(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) {
    for slot in [0x78u32, 0x7c, 0x80, 0x84] {
        let word = e.get(this, NiDX9Renderer::m_pkCurrProp);
        e.vcall(shader, slot, &args![word]);
    }
    let word = e.get(this, NiDX9Renderer::m_pkCurrProp);
    e.vcall(shader, 0x88, &args![word, 1u32]);
}

/// `DrawIndexedPrimitive` loop for a pass's strip list.
fn draw_pass_strips(e: &mut Engine, this: Ptr<NiDX9Renderer>, pass: u32, kind: u32, vertices: u32) {
    let mut start = 0u32;
    let mut strip = 0u32;
    while strip < e.mem.u32(pass.wrapping_add(0x48)) {
        let lengths = e.mem.u32(pass.wrapping_add(0x4c));
        let count = if lengths != 0 {
            u32::from(e.mem.u16(lengths.wrapping_add(2 * strip))).wrapping_sub(2)
        } else {
            e.mem.u32(pass.wrapping_add(0x40))
        };
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let base = e.mem.u32(pass.wrapping_add(0x38));
        e.vcall(
            device,
            SLOT_DRAW_INDEXED_PRIMITIVE,
            &args![kind, base, 0u32, vertices, start, count],
        );
        start = start.wrapping_add(count).wrapping_add(2);
        strip += 1;
    }
}

/// Ends a batched render pass: clears shader, batch words and returns batched nodes.
fn end_batch(e: &mut Engine, this: Ptr<NiDX9Renderer>) {
    let t = this.addr();
    clear_pointer(e, t.wrapping_add(NiDX9Renderer::unknown_630.off));
    e.set(this, NiDX9Renderer::uiBatchWordA, 0);
    e.set(this, NiDX9Renderer::uiBatchWordB, 0);
    typed_call!(
        FAMILY,
        0x00e6_9920,
        core_dx9::release_batched_nodes(e, this)
    );
}

/// Allocates or recycles one 0x10-byte batch node.
fn acquire_batch_node(e: &mut Engine) -> u32 {
    let free = e.mem.u32(FREE_BATCH_NODES);
    if free == 0 {
        return call_ni_alloc(e, BATCH_NODE_SIZE);
    }
    let next = e.mem.u32(free.wrapping_add(0xc));
    e.mem.set_u32(FREE_BATCH_NODES, next);
    e.mem.set_u32(free.wrapping_add(0xc), 0);
    free
}

/// Appends `node` to the renderer's batched-geometry singly linked list.
fn append_batch_node(e: &mut Engine, this: Ptr<NiDX9Renderer>, node: u32) {
    let tail = e.get(this, NiDX9Renderer::pBatchedTail);
    if tail != 0 {
        e.mem.set_u32(tail.wrapping_add(0xc), node);
    } else {
        e.set(this, NiDX9Renderer::pBatchedHead, node);
    }
    e.set(this, NiDX9Renderer::pBatchedTail, node);
}

/// Returns an `NiTPointerList` node to the global spin-locked node pool.
fn free_shader_list_node(e: &mut Engine, node: u32) {
    e.mem.set_u32(node.wrapping_add(8), 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(NODE_POOL_LOCK), 0u32)
    );
    e.mem.set_u32(node.wrapping_add(4), 0);
    let free = e.global::<u32>(NODE_POOL_FREE);
    e.mem.set_u32(node, free);
    let count = e.global::<u32>(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
    e.set_global(NODE_POOL_LOCK_COUNT, count);
    e.set_global(NODE_POOL_FREE, node);
    if count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK, 0);
    }
}

/// `FISTP` under chop rounding, keeping the low byte.
#[inline(always)]
fn channel_byte(value: f64) -> u32 {
    i32_bits(fistp_chop(value)) & 0xff
}

/// One float channel * 255.0 rounded to float and converted via `FISTP`.
fn packed_channel(e: &Engine, at: u32) -> u32 {
    let scale = f64::from_bits(e.mem.u64(SCALE_TO_BYTE));
    let scaled = x87_store32(x87_mul(x87_load32(e.mem.u32(at)), scale));
    i32_bits(fistp(x87_load32(scaled)))
}

/// Packs 4 floats `(r, g, b, a)` into `AARRGGBB` without channel masking.
fn packed_color(e: &Engine, color: u32) -> u32 {
    let alpha = packed_channel(e, color.wrapping_add(0xc));
    let red = packed_channel(e, color);
    let green = packed_channel(e, color.wrapping_add(4));
    let blue = packed_channel(e, color.wrapping_add(8));
    (((alpha << 8 | red) << 8 | green) << 8) | blue
}

/// Copies `count` floats via `FLD`/`FSTP` (quieting signalling NaNs).
fn copy_floats(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let bits = x87_quiet_bits(e.mem.u32(from.wrapping_add(4 * i)));
        e.mem.set_u32(to.wrapping_add(4 * i), bits);
    }
}

/// Unsigned word converted via x87 `FILD` + 2^32 correction.
fn unsigned_on_x87(e: &Engine, word: u32) -> f64 {
    let signed = as_i32(word);
    let value = f64::from(signed);
    if signed < 0 {
        x87_add(value, x87_m32(e.mem.u32(TWO_TO_32)))
    } else {
        value
    }
}

/// Wraps a signed 16-bit coordinate into `0..limit`.
fn wrap_coordinate(value: u16, limit: u32) -> i32 {
    let mut v = value;
    let step = low16(limit);
    while as_i16(v) < 0 {
        v = v.wrapping_add(step);
    }
    while i32::from(as_i16(v)) >= as_i32(limit) {
        v = v.wrapping_sub(step);
    }
    i32::from(as_i16(v))
}

/// Adapter description entry for `this.uiAdapter` in `ADAPTER_LIST`.
fn adapter_description(e: &Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    let list = e.mem.u32(ADAPTER_LIST);
    let index = e.get(this, NiDX9Renderer::uiAdapter);
    if index < u32::from(e.mem.u16(list.wrapping_add(0xe))) {
        let elements = e.mem.u32(list.wrapping_add(8));
        e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)))
    } else {
        0
    }
}

/// Device description entry (`+0x460` for HAL, `+0x464` otherwise) on `adapter`.
fn device_description(e: &Engine, this: Ptr<NiDX9Renderer>, adapter: u32) -> u32 {
    if e.get(this, NiDX9Renderer::eDevType) == 1 {
        e.mem.u32(adapter.wrapping_add(0x460))
    } else {
        e.mem.u32(adapter.wrapping_add(0x464))
    }
}

/// Invokes `CreateDevice` or `CreateDeviceEx` on `DIRECT3D`.
fn create_d3d_device(e: &mut Engine, this: Ptr<NiDX9Renderer>, frame: u32, out: u32) -> i32 {
    let direct3d = e.mem.u32(DIRECT3D);
    let present = frame + FRAME_PRESENT;
    let adapter = e.get(this, NiDX9Renderer::uiAdapter);
    let device_type = e.get(this, NiDX9Renderer::eDevType);
    let focus = e.get(this, NiDX9Renderer::uiDeviceKind);
    let behavior = e.get(this, NiDX9Renderer::uiBehaviorFlags);
    if e.mem.u8(DIRECT3D_IS_EX) != 0 {
        let mode = if e.mem.u32(present + 0x20) != 0 {
            0
        } else {
            frame + FRAME_MODE
        };
        let result = e
            .vcall(
                direct3d,
                SLOT_CREATE_DEVICE_EX,
                &args![adapter, device_type, focus, behavior, present, mode, out],
            )
            .i32();
        let device = e.mem.u32(out);
        e.set(this, NiDX9Renderer::m_pkD3DDevice9, device);
        result
    } else {
        e.vcall(
            direct3d,
            SLOT_CREATE_DEVICE,
            &args![
                adapter,
                device_type,
                focus,
                behavior,
                present,
                this.addr() + NiDX9Renderer::m_pkD3DDevice9.off
            ],
        )
        .i32()
    }
}

/// Iterates over `kWindowTargetMap` (`+0x890`) via `00e6e630`, calling `each` and releasing each ref.
fn for_each_target_group(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    each: fn(&mut Engine, Ptr<NiDX9Renderer>, u32),
) {
    let map = this.addr().wrapping_add(WINDOW_TARGET_MAP_OFFSET);
    let first = map_first_node(e, map);
    e.with_stack(0xc, |e, locals| {
        let position = locals.addr();
        let value = position + 4;
        let key = position + 8;
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(value, 0);
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e6_e630,
                crate::shader::d3d_renderer_misc::pointer_map_get_next_ref(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let group = e.mem.u32(value);
            each(e, this, group);
            release_reference(e, group);
        }
    });
}

/// Invokes the renderer's reset callbacks (`+0xad8` fns, `+0xae8` data, `count`).
fn run_reset_callbacks(e: &mut Engine, this: Ptr<NiDX9Renderer>, count: u32, before: u32) -> bool {
    let t = this.addr();
    let mut i = 0u32;
    while i < count {
        let functions = e.mem.u32(t.wrapping_add(RESET_CALLBACKS_FNS_OFFSET));
        let function = e.mem.u32(functions.wrapping_add(4 * i));
        let words = e.mem.u32(t.wrapping_add(RESET_CALLBACKS_DATA_OFFSET));
        let word = e.mem.u32(words.wrapping_add(4 * i));
        if function != 0 && !e.call(function, &args![before, word]).bool() {
            return false;
        }
        i += 1;
    }
    true
}

/// Shared failure path for `begin_using_render_target_group`.
fn begin_group_failed(e: &mut Engine, this: Ptr<NiDX9Renderer>, clear: u32, reason: u32) -> bool {
    let default = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
    e.vcall(this.addr(), 0x194, &args![default, clear]);
    report_message_with(e, BEGIN_GROUP_FAILED_FORMAT, reason);
    false
}

/// Shared scalar deleting destructor for the two `NiTArray` callback arrays (`00e72df0`, `00e72e20`).
fn callback_array_delete(e: &mut Engine, this: Ptr, flags: u32, vtable: u32) -> Ptr {
    let t = this.addr();
    let base = e.mem.u32(t.wrapping_add(4));
    e.mem.set_u32(t, vtable);
    ni_free_bytes(e, base);
    if flags & 1 != 0 {
        e.call(
            MEMORY_MANAGER_DEALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, this],
        );
    }
    this
}

/// Shared body for `unregister_d3d_shader` (`00e75310`) and `purge_and_unregister_d3d_shader` (`00e75340`).
fn detach_d3d_shader(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_18d0,
        crate::shader::d3d_shader_interface::set_d3d_renderer(
            e,
            crate::word_as(shader),
            crate::word_as(0u32)
        )
    );
    let list = this.addr().wrapping_add(NiDX9Renderer::kShaderListHead.off);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), shader);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00e7_db70,
            crate::scene_node::pointer_list::remove_element(e, Ptr::new(list), slot)
        );
    });
}

// Typed from 00e6dfa0
pub fn remove_rendered_cube_map_data(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: u32,
) -> bool {
    remove_texture_data_in_map(e, this, texture, NiDX9Renderer::kRenderedTextureMap.off)
}

// Typed from 00e6e6e0
pub fn set_default_shader(e: &mut Engine, this: Ptr, shader: u32) {
    if shader == 0 {
        return;
    }
    let slot = this.addr().wrapping_add(0x14);
    let held = e.mem.u32(slot);
    if held == shader {
        return;
    }
    if held != 0 {
        release_reference(e, held);
    }
    e.mem.set_u32(slot, shader);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &args![shader.wrapping_add(4)]);
}

// Typed from 00e6ec90
/// Initializes texture format tables, default 4x4 fallback pixel data and the `"Clipper Image"` texture.
pub fn init_texture_defaults(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u8 {
    let base = this.addr();
    for (offset, first, count) in [
        (0x700u32, 0u32, 3u32),
        (0x758, 1, 3),
        (0x7b0, 0, 5),
        (0x808, 1, 5),
    ] {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e6_dfc0,
            crate::shader::d3d_renderer_misc::renderer_init_sampler_formats(
                e,
                crate::word_as(base),
                crate::word_as(base + offset),
                crate::word_as(first),
                crate::word_as(count)
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00e6_c550,
        core_dx9::create_default_pixel_data(e, this)
    );
    let format = e.mem.u32(base + NiDX9Renderer::apDefaultFormats.off);
    let block = call_ni_alloc(e, PIXEL_DATA_SIZE);
    let pixels = if block != 0 {
        let made = typed_call!(
            crate::nimain::FAMILY,
            0x00a7_c190,
            crate::nimain::pixel_data::sized_constructor(
                e,
                Ptr::new(block),
                2u32,
                1u32,
                Ptr::new(format),
                1u32,
                1u32
            )
        )
        .addr();
        if made != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![made + 4]);
        }
        made
    } else {
        0
    };
    let data = e.mem.u32(pixels.wrapping_add(0x5c));
    let first = e
        .mem
        .u32(data)
        .wrapping_add(e.mem.u32(pixels.wrapping_add(0x50)));
    let bits = e.mem.u8(format.wrapping_add(1));
    if bits == 0x10 {
        e.mem.set_u8(first + 3, 0xff);
        e.mem.set_u8(first + 2, 0xff);
        e.mem.set_u8(first, 0);
        e.mem.set_u8(first + 1, 0);
    } else if bits == 0x20 {
        e.mem.set_u8(first + 3, 0);
        e.mem.set_u8(first + 2, 0);
        for offset in [7u32, 6, 5, 4] {
            e.mem.set_u8(first + offset, 0xff);
        }
        e.mem.set_u8(first, 0);
        e.mem.set_u8(first + 1, 0);
    }
    let (texture, handle) = e.with_stack(0x10, |e, frame| {
        let preferences = frame.addr();
        let name = frame.addr() + 0xc;
        e.mem.set_u32(preferences, 6);
        e.mem.set_u32(preferences + 8, 0);
        e.mem.set_u32(preferences + 4, 0);
        let handle = e.call(FIXED_STRING_MAKE, &args![CLIPPER_IMAGE_NAME]).u32();
        e.mem.set_u32(name, handle);
        let texture = e
            .call(SOURCE_TEXTURE_CREATE, &args![pixels, handle, preferences])
            .u32();
        (texture, e.mem.u32(name))
    });
    assign_pointer(e, base + NiDX9Renderer::pClipperTexture.off, texture);
    release_fixed_string(e, handle);
    release_reference(e, pixels);
    1
}

// Typed from 00e6ee00
pub fn find_or_create_depth_stencil_format(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    first: u32,
    second: u32,
    third: u32,
) -> u32 {
    let t = this.addr();
    let source = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
    let object = e.vcall(source, 0xc8, &args![0u32]).u32();
    let derived = call_cast_rtti_if_nonzero(e, object, RTTI_SHADER_BUFFER);
    let part = engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_bd20, crate::shader::d3d_system_desc::d3d_format_from_pixel_format(e, crate::word_as(first)); registers first).u32();
    let maker = e.get(this, NiDX9Renderer::pDeviceDesc);
    let word = e.mem.u32(derived.wrapping_add(0x28));
    let key = e
        .call(
            CHOOSE_DEPTH_FORMAT,
            &args![maker, word, part, second, third],
        )
        .u32();
    let map = t.wrapping_add(DEPTH_FORMAT_MAP_OFFSET);
    let found = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let hit = core_dx9::map_get_at(e, map, key, slot);
        (hit, e.mem.u32(slot.addr()))
    });
    if found.0 && found.1 != 0 {
        return found.1;
    }
    let value = engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_c500, crate::shader::d3d_system_desc::create_pixel_format_from_d3d(e, crate::word_as(key)); registers key).u32();
    map_set_at(e, map, key, value);
    value
}

// Typed from 00e6eea0
/// `NiDX9Renderer::Do_BeginUsingRenderTargetGroup`.
pub fn begin_using_render_target_group(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    group: u32,
    clear: u32,
) -> bool {
    let t = this.addr();
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return true;
    }
    for target in 1..=3u32 {
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_cc50,
            crate::shader::d3d_system_desc::clear_render_target_slot(
                e,
                crate::word_as(device),
                crate::word_as(target)
            )
        );
    }
    let mut index = 0u32;
    if e.vcall(group, 0xa4, &args![]).u32() != 0 {
        loop {
            let buffer = e.vcall(group, 0xc8, &args![index]).u32();
            let target = call_cast_rtti_if_nonzero(e, buffer, RTTI_RENDER_BUFFER);
            if target != 0 {
                let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
                if e.vcall(target, 0x5c, &args![device, index]).u8() == 0 {
                    return begin_group_failed(e, this, clear, OUTPUT_TARGET_FAILED_REASON);
                }
            }
            index += 1;
            if index >= e.vcall(group, 0xa4, &args![]).u32() {
                break;
            }
        }
    }
    let depth = e.vcall(group, 0xcc, &args![]).u32();
    let depth_buffer = call_cast_rtti_if_nonzero(e, depth, RTTI_DEPTH_BUFFER);
    if depth_buffer != 0 {
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        if e.vcall(depth_buffer, 0x60, &args![device]).u8() == 0 {
            return begin_group_failed(e, this, clear, DEPTH_STENCIL_FAILED_REASON);
        }
    } else {
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        if engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_cca0, crate::shader::d3d_system_desc::clear_depth_stencil_target(e, crate::word_as(device)); registers device).u8() == 0 {
            return begin_group_failed(e, this, clear, DEPTH_STENCIL_NULL_FAILED_REASON);
        }
    }
    let first = e.vcall(group, 0xc8, &args![0u32]).u32();
    let default = call_cast_rtti_if_nonzero(e, first, RTTI_SHADER_BUFFER);
    e.set(this, NiDX9Renderer::pCurrentRenderTargetGroup, group);
    if default != 0 {
        e.set(this, NiDX9Renderer::pSwapChainTarget, group);
    }
    e.vcall(t, 0x188, &args![0u32, clear]);
    true
}

// Typed from 00e6f100
pub fn validate_render_target_group(e: &mut Engine, this: Ptr<NiDX9Renderer>, group: u32) -> bool {
    let count = e.vcall(group, 0xa4, &args![]).u32();
    let most = e.vcall(this.addr(), 0xd8, &args![]).u32();
    if count > most {
        return false;
    }
    let fits = e.with_stack(0x20, |e, description| {
        let d = description.addr();
        let mut i = 0u32;
        while i < count {
            let buffer = e.vcall(group, 0xc8, &args![i]).u32();
            if buffer == 0 || e.mem.u32(buffer.wrapping_add(0x14)) == 0 {
                return false;
            }
            let mut j = 0u32;
            while j < i {
                let earlier = e.vcall(group, 0xc8, &args![j]).u32();
                let surface = e.mem.u32(earlier.wrapping_add(0x14));
                if e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![d]).i32() < 0 {
                    return false;
                }
                if e.mem.u32(d.wrapping_add(0x10)) != 0 {
                    return false;
                }
                let data = e.mem.u32(buffer.wrapping_add(8));
                if e.mem.u32(data.wrapping_add(8)) != e.mem.u32(d.wrapping_add(0x18)) {
                    return false;
                }
                if e.mem.u32(data.wrapping_add(0xc)) != e.mem.u32(d.wrapping_add(0x1c)) {
                    return false;
                }
                if !e.vcall(this.addr(), 0xdc, &args![]).bool() {
                    let format = e.mem.u32(d);
                    let bits = if format < 0x76 {
                        e.mem.u8(CLEARED_FORMAT_BLOCK.wrapping_add(format))
                    } else {
                        0
                    };
                    let pixel_format = e.mem.u32(buffer.wrapping_add(0xc));
                    if bits != e.mem.u8(pixel_format.wrapping_add(1)) {
                        return false;
                    }
                }
                j += 1;
            }
            i += 1;
        }
        true
    });
    if !fits {
        return false;
    }
    let depth = e.vcall(group, 0xcc, &args![]).u32();
    if depth == 0 {
        return true;
    }
    let cast = typed_call!(
        FAMILY,
        0x00e6_9b00,
        core_dx9::cast_by_rtti(e, Ptr::new(depth), RTTI_DEPTH_BUFFER)
    );
    cast == 0 || e.mem.u32(cast.wrapping_add(0x14)) != 0
}

// Typed from 00e6f260
pub fn match_depth_stencil_buffer(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    color: u32,
    depth: u32,
) -> bool {
    if e.mem.u32(color.wrapping_add(8)) > e.mem.u32(depth.wrapping_add(8)) {
        return false;
    }
    if e.mem.u32(color.wrapping_add(0xc)) > e.mem.u32(depth.wrapping_add(0xc)) {
        return false;
    }
    let color_data = e.mem.u32(color.wrapping_add(0x10));
    let color_surface = e.mem.u32(color_data.wrapping_add(0x14));
    let depth_data = e.mem.u32(depth.wrapping_add(0x10));
    e.with_stack(0x40, |e, descriptions| {
        let color_description = descriptions.addr();
        let depth_description = color_description + 0x20;
        e.vcall(
            color_surface,
            SLOT_SURFACE_GET_DESC,
            &args![color_description],
        );
        let depth_surface = e.mem.u32(depth_data.wrapping_add(0x14));
        e.vcall(
            depth_surface,
            SLOT_SURFACE_GET_DESC,
            &args![depth_description],
        );
        if e.mem.u32(color_description + 0x14) != e.mem.u32(depth_description + 0x14) {
            return false;
        }
        if e.mem.u32(color_description + 0x10) != e.mem.u32(depth_description + 0x10) {
            return false;
        }
        let device_type = e.get(this, NiDX9Renderer::eDevType);
        let adapter = e.get(this, NiDX9Renderer::uiAdapter);
        let format = e.get(this, NiDX9Renderer::uiInitFlags);
        let direct3d = e.mem.u32(DIRECT3D);
        let color_format = e.mem.u32(color_description);
        let depth_format = e.mem.u32(depth_description);
        e.vcall(
            direct3d,
            SLOT_CHECK_DEPTH_STENCIL_MATCH,
            &args![adapter, device_type, format, color_format, depth_format],
        )
        .i32()
            >= 0
    })
}

// Typed from 00e6f310
/// `NiDX9Renderer::Do_ClearBuffer`.
pub fn clear_buffer(e: &mut Engine, this: Ptr<NiDX9Renderer>, rect: u32, buffers: u32) {
    let t = this.addr();
    if buffers == 0 || e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return;
    }
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    if group == 0 {
        return;
    }
    let width = e.vcall(group, 0x8c, &args![0u32]).u32();
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let height = e.vcall(group, 0x90, &args![0u32]).u32();
    let ftol = |e: &mut Engine, value: f64| -> u32 {
        let wide = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        );
        let bytes = wide.to_le_bytes();
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    };
    let corners: [u32; 4] = if rect != 0 {
        let w = x87_load32(camera::unsigned_to_float(e, width));
        let h = x87_load32(camera::unsigned_to_float(e, height));
        let left = x87_mul(x87_load32(e.mem.u32(rect)), w);
        let x1 = ftol(e, left);
        let top = x87_mul(x87_sub(1.0, x87_load32(e.mem.u32(rect + 8))), h);
        let y1 = ftol(e, top);
        let right = x87_mul(w, x87_load32(e.mem.u32(rect + 4)));
        let x2 = ftol(e, right);
        let bottom = x87_mul(x87_sub(1.0, x87_load32(e.mem.u32(rect + 0xc))), h);
        let y2 = ftol(e, bottom);
        [x1, y1, x2, y2]
    } else {
        [0, 0, width, height]
    };
    let mut flags = buffers & 1;
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let depth = e.vcall(group, 0xcc, &args![]).u32();
    if depth != 0 {
        let buffer = typed_call!(
            FAMILY,
            0x00e6_9b00,
            core_dx9::cast_by_rtti(e, Ptr::new(depth), RTTI_DEPTH_BUFFER)
        );
        if buffer != 0 {
            if buffers & 4 != 0 && engine_core::typed_call!(crate::render::FAMILY, 0x00e7_cdf0, crate::render::dx9_buffer_data::has_depth_bits(e, crate::word_as(buffer)); registers buffer).u8() != 0 {
                flags |= 2;
            }
            if buffers & 2 != 0 && engine_core::typed_call!(crate::render::FAMILY, 0x00e7_ce10, crate::render::dx9_buffer_data::has_stencil_bits(e, crate::word_as(buffer)); registers buffer).u8() != 0 {
                flags |= 4;
            }
        }
    }
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let viewport_width = e.vcall(group, 0x8c, &args![0u32]).u32();
    e.set(this, NiDX9Renderer::uiViewportWidth, viewport_width);
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let viewport_height = e.vcall(group, 0x90, &args![0u32]).u32();
    e.set(this, NiDX9Renderer::uiViewportHeight, viewport_height);
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    e.vcall(
        device,
        SLOT_SET_VIEWPORT,
        &args![t + NiDX9Renderer::uiViewportX.off],
    );
    let z = x87_quiet_bits(e.mem.u32(t + NiDX9Renderer::fZClear.off));
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    let stencil = e.get(this, NiDX9Renderer::uiStencilClear);
    let color = e.get(this, NiDX9Renderer::uiBackgroundColor);
    e.with_stack(0x10, |e, area| {
        for (i, v) in (0u32..).zip(corners) {
            e.mem.set_u32(area.addr() + 4 * i, v);
        }
        e.vcall(
            device,
            SLOT_DEVICE_CLEAR,
            &args![1u32, area, flags, color, z, stencil],
        );
    });
}

// Typed from 00e6f4e0
pub fn take_screenshot_pixel_data(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    rect: Ptr,
    group: u32,
) -> u32 {
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return 0;
    }
    let group = if group == 0 {
        e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup)
    } else {
        group
    };
    let width = e.vcall(group, 0x8c, &args![0u32]).u32();
    let height = e.vcall(group, 0x90, &args![0u32]).u32();
    e.with_stack(0x3c, |e, frame| {
        let f = frame.addr();
        let locked = f + 4;
        let area = f + 0xc;
        let description = f + 0x1c;
        let mut region_width = width;
        let mut rows = height;
        let mut area_word = 0u32;
        if !rect.is_null() {
            let r = rect.addr();
            let left = e.mem.u32(r);
            let mut right = e.mem.u32(r.wrapping_add(4));
            let top = e.mem.u32(r.wrapping_add(8));
            let mut bottom = e.mem.u32(r.wrapping_add(0xc));
            e.mem.set_u32(area, left);
            e.mem.set_u32(area + 4, top);
            e.mem.set_u32(area + 8, right);
            e.mem.set_u32(area + 0xc, bottom);
            let width_value = x87_load32(camera::unsigned_to_float(e, width));
            if width_value <= f64::from(as_i32(left)) {
                return 0;
            }
            let bottom_value = x87_load32(x87_store32(f64::from(as_i32(bottom))));
            let height_value = x87_load32(camera::unsigned_to_float(e, height));
            if height_value <= bottom_value {
                return 0;
            }
            if f64::from(as_i32(right)) > width_value {
                right = width;
                e.mem.set_u32(area + 8, right);
            }
            if bottom_value > height_value {
                bottom = height;
                e.mem.set_u32(area + 0xc, bottom);
            }
            region_width = right.wrapping_sub(left);
            rows = bottom.wrapping_sub(top);
            area_word = area;
        }
        let first = e.vcall(group, 0xc8, &args![0u32]).u32();
        let buffer = call_cast_rtti_if_nonzero(e, first, RTTI_RENDER_BUFFER);
        let surface = e.mem.u32(buffer.wrapping_add(0x14));
        e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![description]);
        let result = e
            .vcall(
                surface,
                SLOT_SURFACE_LOCK_RECT,
                &args![locked, area_word, 0x10u32],
            )
            .i32();
        if result < 0 {
            return 0;
        }
        let block = call_ni_alloc(e, PIXEL_DATA_SIZE);
        let pixels = if block != 0 {
            let format = e.vcall(group, 0x9c, &args![0u32]).u32();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    Ptr::new(block),
                    region_width,
                    rows,
                    Ptr::new(format),
                    1u32,
                    1u32
                )
            )
            .addr()
        } else {
            0
        };
        if pixels == 0 {
            e.vcall(surface, SLOT_SURFACE_UNLOCK_RECT, &args![]);
            return 0;
        }
        let widths = e.mem.u32(pixels.wrapping_add(0x54));
        let offsets = e.mem.u32(pixels.wrapping_add(0x5c));
        let row_bytes = e
            .mem
            .u32(widths)
            .wrapping_mul(e.mem.u32(pixels.wrapping_add(0x64)));
        let mut destination = e
            .mem
            .u32(offsets)
            .wrapping_add(e.mem.u32(pixels.wrapping_add(0x50)));
        let mut source = e.mem.u32(locked + 4);
        let mut left_rows = rows;
        while left_rows != 0 {
            call_memcpy(e, destination, source, row_bytes);
            source = source.wrapping_add(e.mem.u32(locked));
            destination = destination.wrapping_add(row_bytes);
            left_rows -= 1;
        }
        e.vcall(surface, SLOT_SURFACE_UNLOCK_RECT, &args![]);
        pixels
    })
}

// Typed from 00e6f6e0
/// `NiDX9Renderer::FastCopy`.
#[allow(clippy::too_many_arguments)]
pub fn fast_copy(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    source: u32,
    destination: u32,
    rect: Ptr,
    left: u32,
    top: u32,
) -> bool {
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return false;
    }
    let from = e.mem.u32(source.wrapping_add(0x10));
    let to = e.mem.u32(destination.wrapping_add(0x10));
    if from == 0 || to == 0 {
        report_message_with(e, FAST_COPY_FAILED_FORMAT, NO_RENDERER_DATA_REASON);
        return false;
    }
    let from_format = e.mem.u32(from.wrapping_add(0xc));
    let to_format = e.mem.u32(to.wrapping_add(0xc));
    if typed_call!(
        FAMILY,
        0x00a7_65c0,
        core_dx9::pixel_format_not_equal(e, Ptr::new(from_format), Ptr::new(to_format))
    ) {
        report_message_with(e, FAST_COPY_FAILED_FORMAT, FORMATS_DIFFER_REASON);
        return false;
    }
    let from_surface = e.mem.u32(from.wrapping_add(0x14));
    let to_surface = e.mem.u32(to.wrapping_add(0x14));
    if from_surface == 0 || to_surface == 0 {
        report_message_with(e, FAST_COPY_FAILED_FORMAT, NULL_SURFACE_REASON);
        return false;
    }
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    let result = e.with_stack(0x20, |e, rects| {
        let source_rect = rects.addr();
        let destination_rect = source_rect + 0x10;
        let (source_word, destination_word) = if !rect.is_null() {
            let r = rect.addr();
            write_rect_from_ni_rect(e, source_rect, r);
            let width = e
                .mem
                .u32(r.wrapping_add(4))
                .wrapping_sub(e.mem.u32(r))
                .wrapping_add(left);
            let height = e
                .mem
                .u32(r.wrapping_add(0xc))
                .wrapping_sub(e.mem.u32(r.wrapping_add(8)))
                .wrapping_add(top);
            e.mem.set_u32(destination_rect, left);
            e.mem.set_u32(destination_rect + 4, top);
            e.mem.set_u32(destination_rect + 8, width);
            e.mem.set_u32(destination_rect + 0xc, height);
            (source_rect, destination_rect)
        } else {
            (0, 0)
        };
        e.vcall(
            device,
            SLOT_DEVICE_STRETCH_RECT,
            &args![
                from_surface,
                source_word,
                to_surface,
                destination_word,
                0u32
            ],
        )
        .i32()
    });
    if result < 0 {
        report_d3d_error(e, FAST_COPY_STRETCH_FAILED_FORMAT, result);
        return false;
    }
    true
}

// Typed from 00e6f840
/// `NiDX9Renderer::Copy`.
#[allow(clippy::too_many_arguments)]
pub fn copy(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    source: u32,
    destination: u32,
    source_rect: Ptr,
    destination_rect: Ptr,
    filter: u32,
) -> bool {
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return false;
    }
    let to = e.mem.u32(destination.wrapping_add(0x10));
    let from = e.mem.u32(source.wrapping_add(0x10));
    if from == 0 || to == 0 {
        report_message_with(e, COPY_FAILED_FORMAT, NO_RENDERER_DATA_REASON);
        return false;
    }
    let from_surface = e.mem.u32(from.wrapping_add(0x14));
    let to_surface = e.mem.u32(to.wrapping_add(0x14));
    if from_surface == 0 || to_surface == 0 {
        report_message_with(e, COPY_FAILED_FORMAT, NULL_SURFACE_REASON);
        return false;
    }
    let whole = |e: &mut Engine, at: u32, texture: u32| {
        let width = e.mem.u32(texture.wrapping_add(8));
        let height = e.mem.u32(texture.wrapping_add(0xc));
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 8, width);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 0xc, height);
    };
    let filter = match filter {
        1 => 1u32,
        2 => 2,
        _ => 0,
    };
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    let result = e.with_stack(0x20, |e, rects| {
        let from_rect = rects.addr();
        let to_rect = from_rect + 0x10;
        if source_rect.is_null() {
            whole(e, from_rect, source);
        } else {
            write_rect_from_ni_rect(e, from_rect, source_rect.addr());
        }
        if destination_rect.is_null() {
            whole(e, to_rect, destination);
        } else {
            write_rect_from_ni_rect(e, to_rect, destination_rect.addr());
        }
        e.vcall(
            device,
            SLOT_DEVICE_STRETCH_RECT,
            &args![from_surface, from_rect, to_surface, to_rect, filter],
        )
        .i32()
    });
    if result < 0 {
        report_d3d_error(e, COPY_STRETCH_FAILED_FORMAT, result);
        return false;
    }
    true
}

// Typed from 00e6f9b0
pub fn purge_texture_renderer_data(
    e: &mut Engine,
    _this: Ptr<NiDX9Renderer>,
    texture: u32,
) -> bool {
    let data = e.mem.u32(texture.wrapping_add(0x24));
    if data == 0 {
        return true;
    }
    if e.vcall(data, 0xa4, &args![]).u32() != 0 {
        let mut link = e.vcall(texture, 8, &args![]).u32();
        let mut cube = false;
        while link != 0 {
            if link == RTTI_RENDERED_CUBE_MAP {
                cube = true;
                break;
            }
            link = e.mem.u32(link.wrapping_add(4));
        }
        if cube {
            for face in 0..6u32 {
                let object = e.mem.u32(texture.wrapping_add(0x4c + 4 * face));
                clear_pointer(e, object.wrapping_add(0x10));
            }
        } else {
            let object = e.vcall(texture, 0xa4, &args![]).u32();
            clear_pointer(e, object.wrapping_add(0x10));
        }
    }
    e.mem.set_u32(texture.wrapping_add(0x24), 0);
    e.vcall(data, 0, &args![1u32]);
    true
}

// Typed from 00e6fa90
pub fn release_packed_geometry_arrays(
    e: &mut Engine,
    _this: Ptr,
    texture: Ptr,
    object: Ptr,
    flag: u32,
) {
    let x = texture.addr();
    if x == 0 || e.mem.u16(x.wrapping_add(0xe)) & 0x7000 != 0x4000 {
        return;
    }
    let width = u32::from(e.mem.u16(x.wrapping_add(8)));
    let bits = u32::from(e.mem.u8(x.wrapping_add(0x38)));
    if bits == 0 {
        let top = u32::from(e.mem.u16(x.wrapping_add(0xc))) & 0xf000;
        typed_call!(
            crate::geometry::FAMILY,
            0x00a6_70c0,
            crate::geometry::data::replace(e, texture, width, 0, 0, 0, 0, 0, top)
        );
    } else {
        let first = if bits & 1 != 0 {
            e.mem.u32(x.wrapping_add(0x20))
        } else {
            0
        };
        let second = if bits & 2 != 0 {
            e.mem.u32(x.wrapping_add(0x24))
        } else {
            0
        };
        let third = if bits & 4 != 0 {
            e.mem.u32(x.wrapping_add(0x28))
        } else {
            0
        };
        let (bit, fourth) = if bits & 8 != 0 {
            (
                u32::from(e.mem.u16(x.wrapping_add(0xc))) & 1,
                e.mem.u32(x.wrapping_add(0x2c)),
            )
        } else {
            (0, 0)
        };
        let top = u32::from(e.mem.u16(x.wrapping_add(0xc))) & 0xf000;
        let width = u32::from(e.mem.u16(x.wrapping_add(8)));
        typed_call!(
            crate::geometry::FAMILY,
            0x00a6_70c0,
            crate::geometry::data::replace(
                e, texture, width, first, second, third, fourth, bit, top
            )
        );
    }
    if flag != 0 {
        if bits & 0x20 == 0 {
            let target = e.mem.u32(object.addr().wrapping_add(8));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a8_4ca0,
                crate::dispatch::object_callbacks::memory_manager_deallocate(e, Ptr::new(target))
            );
        }
        return;
    }
    if bits & 0x10 != 0 {
        return;
    }
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, RTTI_TEXTURE_A, texture)
    ) {
        let value = u32::from(e.mem.u16(x.wrapping_add(0x40)));
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a7_b6c0,
            crate::nimain::tri_shape_data::replace_triangles(
                e,
                crate::word_as(texture),
                crate::word_as(value),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, RTTI_TEXTURE_B, texture)
    ) {
        let value = u32::from(e.mem.u16(x.wrapping_add(0x44)));
        let other = e.mem.u32(x.wrapping_add(0x48));
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a7_60c0,
            crate::nimain::tri_strips_data::replace_strips(
                e,
                crate::word_as(texture),
                crate::word_as(value),
                crate::word_as(other),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00e70720
#[allow(clippy::too_many_lines)]
pub fn render_strip_particles(e: &mut Engine, this: Ptr<NiDX9Renderer>, geometry: Ptr) {
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return;
    }
    let state = e.get(this, NiDX9Renderer::m_pkCurrProp);
    let first_property = e.mem.u32(state);
    if e.mem.u8(first_property.wrapping_add(0x18)) & 1 != 0 {
        let third = e.mem.u32(state.wrapping_add(8));
        let value = x87_m32(e.mem.u32(third.wrapping_add(0x3c)));
        if !(0.0 < value || value.is_nan()) {
            return;
        }
    }
    let g = geometry.addr();
    let data = e.mem.u32(g.wrapping_add(0xb8));
    e.with_stack(0x34, |e, transform| {
        let transform = transform.addr();
        for i in 0..13u32 {
            let word = e.mem.u32(g.wrapping_add(0x68 + 4 * i));
            e.mem.set_u32(transform + 4 * i, word);
        }
        let bound = bound_words(e, g);
        let strips = u32::from(e.mem.u16(data.wrapping_add(0x50)));
        let wide = e.mem.u32(data.wrapping_add(0x64));
        let mut vertices = 0u32;
        let mut indices = 0u32;
        let mut joined = false;
        for strip in 0..strips {
            let length = engine_core::typed_call!(crate::particles::FAMILY, 0x00c2_5db0, crate::particles::strip_data::point_count(e, crate::word_as(data), crate::word_as(strip)); registers data, strip).u16();
            if length >= 2 {
                let quads = u32::from(length) * 4;
                vertices = vertices.wrapping_add(quads);
                if joined {
                    indices = indices.wrapping_add(2);
                } else {
                    joined = true;
                }
                indices = indices.wrapping_add(quads).wrapping_add(2);
            }
        }
        let shader = e.mem.u32(g.wrapping_add(0xc0));
        if vertices == 0 || shader == 0 {
            return;
        }
        let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
        let group = e.get(this, NiDX9Renderer::pDynamicGeometryGroup);
        call_add_object_to_group(e, manager, group, data, 0, 0, 0, 0);
        let stream = e.mem.u32(data.wrapping_add(0x34));
        e.call(DATA_SET_STREAM_COUNT, &args![stream, 1u32]);
        let primitives = indices.wrapping_sub(2);
        e.mem.set_u32(stream.wrapping_add(0x40), primitives);
        e.mem.set_u32(stream.wrapping_add(0x44), primitives);
        e.mem.set_u32(stream.wrapping_add(0x18), vertices);
        e.mem.set_u32(stream.wrapping_add(0x1c), vertices);
        e.mem.set_u32(stream.wrapping_add(0x50), 0);
        e.mem.set_u32(stream.wrapping_add(0x4c), 0);
        e.mem.set_u32(stream.wrapping_add(0x48), 1);
        copy_drawn_bound(e, this, bound);
        e.mem.set_u32(stream.wrapping_add(4), 0x01c0_0000);
        let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
        e.vcall(library, 0x2c, &args![0u32]);
        let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
        e.vcall(library, 0x30, &args![transform]);
        let stride = if wide != 0 { 0x28u32 } else { 0x24 };
        if e.mem.u32(stream.wrapping_add(0x20)) != 0 {
            let strides = e.mem.u32(stream.wrapping_add(0x24));
            e.mem.set_u32(strides, stride);
        }
        let make_declaration = |e: &mut Engine| {
            if wide != 0 {
                typed_call!(
                    crate::draw::FAMILY,
                    0x00e6_9790,
                    crate::draw::packed::declaration_with_byte(e, this.cast())
                )
            } else {
                typed_call!(
                    crate::draw::FAMILY,
                    0x00e6_96a0,
                    crate::draw::packed::declaration(e, this.cast())
                )
            }
        };
        let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
        let declaration = make_declaration(e);
        e.vcall(library, 0xac, &args![declaration, 0u32]);
        let declaration = make_declaration(e);
        e.call(DATA_SET_SOURCE_OBJECT, &args![stream, declaration]);
        e.mem.set_u32(stream.wrapping_add(0x3c), 5);
        e.vcall(shader, 0x90, &args![]);
        shader_setup_slots(e, this, shader);
        let buffers = e.get(this, NiDX9Renderer::pVBManager);
        typed_call!(
            crate::draw::FAMILY,
            0x00e8_bfa0,
            crate::draw::packing::remake_chip(e, Ptr::new(buffers), Ptr::new(stream), 0u32)
        );
        let list = stream_chip_lookup(e, stream, 0);
        let buffer = e.mem.u32(list.wrapping_add(8));
        if buffer == 0 {
            return;
        }
        let per_vertex = if wide != 0 {
            vertices.wrapping_mul(10)
        } else {
            vertices.wrapping_mul(9)
        };
        let bytes = per_vertex.wrapping_mul(4);
        let offset = e.mem.u32(list.wrapping_add(0xc));
        let flags = e.mem.u32(list.wrapping_add(0x10));
        let buffers = e.get(this, NiDX9Renderer::pVBManager);
        let written_to = typed_call!(
            crate::draw::FAMILY,
            0x00e8_bff0,
            crate::draw::packing::lock_vertices(e, Ptr::new(buffers), buffer, offset, bytes, flags)
        );
        if written_to == 0 {
            return;
        }
        let index_bytes = indices.wrapping_mul(2);
        let mut index_buffer = e.mem.u32(stream.wrapping_add(0x34));
        if index_buffer == 0 {
            let mut count = 0u32;
            let mut joined = false;
            let mut left = u32::from(e.mem.u16(data.wrapping_add(8)));
            while left != 0 {
                let length = engine_core::typed_call!(crate::particles::FAMILY, 0x00c2_5dd0, crate::particles::strip_data::max_point_count(e, crate::word_as(data)); registers data).u16();
                if length >= 2 {
                    if joined {
                        count = count.wrapping_add(2);
                    } else {
                        joined = true;
                    }
                    count = count.wrapping_add(u32::from(length) * 4).wrapping_add(2);
                }
                left -= 1;
            }
            let not_ex = u32::from(e.mem.u8(DIRECT3D_IS_EX) == 0);
            let size = count.wrapping_mul(2);
            let maker = e.get(this, NiDX9Renderer::pIBManager);
            index_buffer = e
                .call(
                    INDEX_BUFFER_CREATE,
                    &args![maker, size, 0u32, 0x65u32, not_ex],
                )
                .u32();
            e.mem.set_u32(stream.wrapping_add(0x34), index_buffer);
            e.mem.set_u32(stream.wrapping_add(0x2c), count);
            e.mem.set_u32(stream.wrapping_add(0x30), size);
        }
        e.with_stack(0xc, |e, counts| {
            let written = counts.addr();
            let index_count = written + 4;
            let locked = written + 8;
            if index_buffer == 0 {
                let buffers = e.get(this, NiDX9Renderer::pVBManager);
                let buffer = e.mem.u32(list.wrapping_add(8));
                typed_call!(
                    crate::draw::FAMILY,
                    0x00e8_c0d0,
                    crate::draw::packing::unlock_vertices(e, Ptr::new(buffers), buffer)
                );
                return;
            }
            let result =
                engine_core::native_draw::lock(e, index_buffer, 0u32, index_bytes, locked, 0u32)
                    .i32();
            if result < 0 {
                report_message(e, INDEX_LOCK_FAILED_REPORT);
                engine_core::native_draw::unlock(e, index_buffer);
                engine_core::native_draw::release(e, index_buffer);
                return;
            }
            let indices_at = e.mem.u32(locked);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e6_d3a0, crate::shader::d3d_renderer_misc::build_strip_particle_vertices(e, crate::word_as(this), crate::word_as(written_to), crate::word_as(indices_at), crate::word_as(data), crate::word_as(written), crate::word_as(index_count)));
            let buffers = e.get(this, NiDX9Renderer::pVBManager);
            let buffer = e.mem.u32(list.wrapping_add(8));
            typed_call!(
                crate::draw::FAMILY,
                0x00e8_c0d0,
                crate::draw::packing::unlock_vertices(e, Ptr::new(buffers), buffer)
            );
            engine_core::native_draw::unlock(e, index_buffer);
            let drawn = e.mem.u32(written);
            if drawn < 1 {
                return;
            }
            e.mem.set_u32(stream.wrapping_add(0x18), drawn);
            e.mem.set_u32(stream.wrapping_add(0x1c), drawn);
            let primitives = e.mem.u32(index_count).wrapping_sub(2);
            e.mem.set_u32(stream.wrapping_add(0x40), primitives);
            e.mem.set_u32(stream.wrapping_add(0x44), primitives);
            e.mem.set_u32(stream.wrapping_add(0x50), 0);
            e.mem.set_u32(stream.wrapping_add(0x4c), 0);
            e.mem.set_u32(stream.wrapping_add(0x48), 1);
            let stride = first_stream_stride(e, stream);
            let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
            let buffer = e.mem.u32(list.wrapping_add(8));
            e.vcall(
                device,
                SLOT_SET_STREAM_SOURCE,
                &args![0u32, buffer, 0u32, stride],
            );
            let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
            e.vcall(device, SLOT_SET_INDICES, &args![index_buffer]);
            let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
            let kind = e.mem.u32(stream.wrapping_add(0x3c));
            let base = e.mem.u32(stream.wrapping_add(0x38));
            let count = e.mem.u32(stream.wrapping_add(0x18));
            let primitives = e.mem.u32(stream.wrapping_add(0x40));
            e.vcall(
                device,
                SLOT_DRAW_INDEXED_PRIMITIVE,
                &args![kind, base, 0u32, count, 0u32, primitives],
            );
        });
    });
}

// Typed from 00e70be0
pub fn render_lines(e: &mut Engine, this: Ptr<NiDX9Renderer>, geometry: Ptr) {
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return;
    }
    let g = geometry.addr();
    let data = e.mem.u32(g.wrapping_add(0xb8));
    let count = u32::from(e.mem.u16(data.wrapping_add(8)));
    if count == 0 {
        return;
    }
    let bound = bound_words(e, g);
    let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
    let group = e.get(this, NiDX9Renderer::pDynamicGeometryGroup);
    call_add_object_to_group(e, manager, group, data, 0, 0, 0, 0);
    copy_drawn_bound(e, this, bound);
    let lines = e.mem.u32(data.wrapping_add(0x40));
    let mut positions = e.mem.u32(data.wrapping_add(0x20));
    let mut coordinates = e.mem.u32(data.wrapping_add(0x2c));
    let mut colors = e.mem.u32(data.wrapping_add(0x28));
    let not_ex = u32::from(e.mem.u8(DIRECT3D_IS_EX) == 0);
    e.with_stack(4, |e, index_count| {
        let index_count = index_count.addr();
        let maker = e.get(this, NiDX9Renderer::pIBManager);
        let index_buffer = e
            .call(
                INDEX_BUFFER_LINES,
                &args![maker, count, lines, index_count, 0u32, not_ex],
            )
            .u32();
        if index_buffer == 0 || e.mem.u32(index_count) == 0 {
            return;
        }
        let mut fvf = 2u32;
        let mut stride = 0xcu32;
        if coordinates != 0 {
            fvf = 0x102;
            stride = 0x14;
        }
        if colors != 0 {
            fvf |= 0x40;
            stride += 4;
        }
        let shader = e.mem.u32(g.wrapping_add(0xc0));
        let stream = e.mem.u32(data.wrapping_add(0x34));
        e.call(DATA_SET_STREAM_COUNT, &args![stream, 1u32]);
        e.mem.set_u32(stream.wrapping_add(0x18), count);
        e.mem.set_u32(stream.wrapping_add(0x1c), count);
        e.call(DATA_SET_FIRST_WORD, &args![stream, fvf]);
        if e.mem.u32(stream.wrapping_add(0x20)) != 0 {
            let strides = e.mem.u32(stream.wrapping_add(0x24));
            e.mem.set_u32(strides, stride);
        }
        let buffers = e.get(this, NiDX9Renderer::pVBManager);
        typed_call!(
            crate::draw::FAMILY,
            0x00e8_bfa0,
            crate::draw::packing::remake_chip(e, Ptr::new(buffers), Ptr::new(stream), 0u32)
        );
        let list = stream_chip_lookup(e, stream, 0);
        let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
        let key = e.mem.u32(stream.wrapping_add(0xc));
        e.vcall(library, 0x9c, &args![key, 0u32]);
        let buffer = e.mem.u32(list.wrapping_add(8));
        if buffer == 0 {
            return;
        }
        let offset = e.mem.u32(list.wrapping_add(0xc));
        let size = e.mem.u32(list.wrapping_add(0x14));
        let flags = e.mem.u32(list.wrapping_add(0x10));
        let buffers = e.get(this, NiDX9Renderer::pVBManager);
        let mut out = typed_call!(
            crate::draw::FAMILY,
            0x00e8_bff0,
            crate::draw::packing::lock_vertices(e, Ptr::new(buffers), buffer, offset, size, flags)
        );
        if out == 0 {
            return;
        }
        for _ in 0..count {
            copy_floats(e, out, positions, 3);
            out = out.wrapping_add(0xc);
            positions = positions.wrapping_add(0xc);
            if colors != 0 {
                let packed = packed_color(e, colors);
                e.mem.set_u32(out, packed);
                out = out.wrapping_add(4);
                colors = colors.wrapping_add(0x10);
            }
            if coordinates != 0 {
                copy_floats(e, out, coordinates, 2);
                out = out.wrapping_add(8);
                coordinates = coordinates.wrapping_add(8);
            }
        }
        let buffers = e.get(this, NiDX9Renderer::pVBManager);
        let buffer = e.mem.u32(list.wrapping_add(8));
        typed_call!(
            crate::draw::FAMILY,
            0x00e8_c0d0,
            crate::draw::packing::unlock_vertices(e, Ptr::new(buffers), buffer)
        );
        shader_setup_slots(e, this, shader);
        let passes = e.vcall(shader, 0x90, &args![]).u32();
        let stride = first_stream_stride(e, stream);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let buffer = e.mem.u32(list.wrapping_add(8));
        e.vcall(
            device,
            SLOT_SET_STREAM_SOURCE,
            &args![0u32, buffer, 0u32, stride],
        );
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        e.vcall(device, SLOT_SET_INDICES, &args![index_buffer]);
        if passes != 0 {
            loop {
                let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
                let primitives = e.mem.u32(index_count) >> 1;
                let vertices = e.mem.u32(stream.wrapping_add(0x18));
                let base = e.mem.u32(stream.wrapping_add(0x38));
                e.vcall(
                    device,
                    SLOT_DRAW_INDEXED_PRIMITIVE,
                    &args![2u32, base, 0u32, vertices, 0u32, primitives],
                );
                if e.vcall(shader, 0x94, &args![]).u32() == 0 {
                    break;
                }
            }
        }
        let word = e.get(this, NiDX9Renderer::m_pkCurrProp);
        e.vcall(shader, 0x8c, &args![word]);
    });
}

// Typed from 00e711e0
pub fn end_batch_render(e: &mut Engine, this: Ptr<NiDX9Renderer>) {
    let head = e.get(this, NiDX9Renderer::pBatchedHead);
    if head == 0 || e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        end_batch(e, this);
        return;
    }
    let shader_word = |e: &Engine| e.get(this, NiDX9Renderer::unknown_630);
    let words = |e: &Engine| {
        (
            e.get(this, NiDX9Renderer::uiBatchWordA),
            e.get(this, NiDX9Renderer::uiBatchWordB),
        )
    };
    let mut pass = e.mem.u32(head.wrapping_add(8));
    let mut geometry = e.mem.u32(head);
    let mut skin = e.mem.u32(geometry.wrapping_add(0xbc));
    let mut last_bound = geometry_bound(e, geometry);
    let shader = shader_word(e);
    let (first, second) = words(e);
    let refused = e
        .vcall(
            shader,
            0x54,
            &args![
                geometry,
                skin,
                pass,
                first,
                second,
                geometry.wrapping_add(0x68),
                last_bound
            ],
        )
        .u32();
    if refused != 0 {
        end_batch(e, this);
        return;
    }
    let shader = shader_word(e);
    let (first, second) = words(e);
    e.vcall(
        shader,
        0x58,
        &args![
            geometry,
            skin,
            pass,
            first,
            second,
            geometry.wrapping_add(0x68),
            last_bound
        ],
    );
    let shader = shader_word(e);
    if e.vcall(shader, 0x90, &args![]).u32() != 0 {
        loop {
            let node = e.get(this, NiDX9Renderer::pBatchedHead);
            let first_geometry = e.mem.u32(node);
            let first_bound = geometry_bound(e, first_geometry);
            let first_word = e.mem.u32(node.wrapping_add(8));
            let shader = shader_word(e);
            let (first, second) = words(e);
            let first_skin = e.mem.u32(first_geometry.wrapping_add(0xbc));
            e.vcall(
                shader,
                0x5c,
                &args![
                    first_geometry,
                    first_skin,
                    first_word,
                    first,
                    second,
                    first_geometry.wrapping_add(0x68),
                    first_bound
                ],
            );
            let mut cursor = node;
            while cursor != 0 {
                geometry = e.mem.u32(cursor);
                let word = e.mem.u32(cursor.wrapping_add(8));
                let node_word = e.mem.u32(cursor.wrapping_add(4));
                skin = e.mem.u32(geometry.wrapping_add(0xbc));
                let bound = geometry_bound(e, geometry);
                last_bound = bound;
                let transform = geometry.wrapping_add(0x68);
                let shader = shader_word(e);
                let (first, second) = words(e);
                e.vcall(
                    shader,
                    0x60,
                    &args![geometry, skin, node_word, word, first, second, transform, bound],
                );
                let shader = shader_word(e);
                let first = e.get(this, NiDX9Renderer::uiBatchWordA);
                pass = e
                    .vcall(shader, 0x6c, &args![geometry, node_word, word, first])
                    .u32();
                let shader = shader_word(e);
                let (first, second) = words(e);
                e.vcall(
                    shader,
                    0x68,
                    &args![geometry, skin, node_word, pass, first, second, transform, bound],
                );
                if e.mem.u32(pass.wrapping_add(0x34)) != 0 {
                    let kind = e.mem.u32(pass.wrapping_add(0x3c));
                    let vertices = e.mem.u32(pass.wrapping_add(0x18));
                    draw_pass_strips(e, this, pass, kind, vertices);
                } else {
                    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
                    let kind = e.mem.u32(pass.wrapping_add(0x3c));
                    let start = e.mem.u32(pass.wrapping_add(0x38));
                    let count = e.mem.u32(pass.wrapping_add(0x40));
                    e.vcall(device, SLOT_DRAW_PRIMITIVE, &args![kind, start, count]);
                }
                let shader = shader_word(e);
                let (first, second) = words(e);
                e.vcall(
                    shader,
                    0x70,
                    &args![geometry, skin, node_word, pass, first, second, transform, bound],
                );
                cursor = e.mem.u32(cursor.wrapping_add(0xc));
            }
            let shader = shader_word(e);
            if e.vcall(shader, 0x94, &args![]).u32() == 0 {
                break;
            }
        }
    }
    let mut node = e.get(this, NiDX9Renderer::pBatchedHead);
    while node != 0 {
        let batched = e.mem.u32(node);
        let data = e.mem.u32(batched.wrapping_add(0xb8));
        let flags = e.mem.u16(data.wrapping_add(0xe)) & 0xf000;
        e.mem.set_u16(data.wrapping_add(0xe), flags);
        node = e.mem.u32(node.wrapping_add(0xc));
    }
    let shader = shader_word(e);
    let (first, second) = words(e);
    e.vcall(
        shader,
        0x74,
        &args![
            geometry,
            skin,
            pass,
            first,
            second,
            geometry.wrapping_add(0x68),
            last_bound
        ],
    );
    end_batch(e, this);
    let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(library, 0xf8, &args![0u32]);
}

// Typed from 00e718a0
#[allow(clippy::too_many_arguments)]
pub fn render_skinned_partitions(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    geometry: Ptr,
    data: u32,
    skin: u32,
    transform: Ptr,
    bound: Ptr,
) {
    let t = this.addr();
    if skin == 0 {
        return;
    }
    let geometry = geometry.addr();
    let transform = transform.addr();
    let bound = bound.addr();
    let partition = e.mem.u32(skin.wrapping_add(0xc));
    let partitions = e.mem.u32(partition.wrapping_add(0xc));
    let kind = if e.mem.u16(partitions.wrapping_add(0x22)) != 0 {
        5u32
    } else {
        4
    };
    let shader = if geometry != 0 {
        e.mem.u32(geometry.wrapping_add(0xc0))
    } else {
        0
    };
    let words = |e: &Engine| {
        (
            e.get(this, NiDX9Renderer::m_pkCurrProp),
            e.get(this, NiDX9Renderer::m_pkCurrEffects),
        )
    };
    let mut stream = e.mem.u32(partitions.wrapping_add(0x28));
    let (first, second) = words(e);
    let refused = e
        .vcall(
            shader,
            0x54,
            &args![geometry, skin, stream, first, second, transform, bound],
        )
        .u32();
    if refused != 0 {
        return;
    }
    let (first, second) = words(e);
    e.vcall(
        shader,
        0x58,
        &args![geometry, skin, stream, first, second, transform, bound],
    );
    let count = e.mem.u32(partition.wrapping_add(8));
    let passes = e.vcall(shader, 0x90, &args![]).u32();
    let mut flags = 0u32;
    if e.vcall(skin, 8, &args![]).u32() == RTTI_SKIN_INSTANCE {
        flags = e.mem.u32(skin.wrapping_add(0x38));
    }
    if passes != 0 {
        loop {
            let (first, second) = words(e);
            e.vcall(
                shader,
                0x5c,
                &args![geometry, skin, stream, first, second, transform, bound],
            );
            let centre_x = e.mem.u32(bound);
            let radius = x87_quiet_bits(e.mem.u32(bound.wrapping_add(0xc)));
            e.mem.set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET), centre_x);
            let centre_y = e.mem.u32(bound.wrapping_add(4));
            e.mem
                .set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET + 4), centre_y);
            let centre_z = e.mem.u32(bound.wrapping_add(8));
            e.mem
                .set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET + 0xc), radius);
            e.mem
                .set_u32(t.wrapping_add(DRAWN_BOUND_OFFSET + 8), centre_z);
            let mut first_partition = true;
            let mut i = 0u32;
            while i < count {
                if flags != 0 && e.mem.u8(flags.wrapping_add(4 * i)) == 0 {
                    i += 1;
                    continue;
                }
                let mut element = partitions.wrapping_add(i.wrapping_mul(0x2c));
                stream = e.mem.u32(element.wrapping_add(0x28));
                let slot = if first_partition {
                    let (first, second) = words(e);
                    first_partition = false;
                    e.vcall(
                        shader,
                        0x60,
                        &args![geometry, skin, element, stream, first, second, transform, bound],
                    );
                    0x68
                } else {
                    0x64
                };
                let first = e.get(this, NiDX9Renderer::m_pkCurrProp);
                stream = e
                    .vcall(shader, 0x6c, &args![geometry, element, stream, first])
                    .u32();
                if stream == 0 {
                    return;
                }
                let (first, second) = words(e);
                e.vcall(
                    shader,
                    slot,
                    &args![geometry, skin, element, stream, first, second, transform, bound],
                );
                let vertices = u32::from(e.mem.u16(element.wrapping_add(0x1c)));
                draw_pass_strips(e, this, stream, kind, vertices);
                if flags != 0 && i.wrapping_add(1) < count {
                    let mut next = i.wrapping_add(1);
                    let mut at = element;
                    loop {
                        if e.mem.u8(flags.wrapping_add(4 * i + 5)) != 0 {
                            break;
                        }
                        next = next.wrapping_add(1);
                        i = i.wrapping_add(1);
                        at = at.wrapping_add(0x2c);
                        if e.mem.u8(flags.wrapping_add(4 * i)) != 0 {
                            let word = e.mem.u32(at.wrapping_add(0x28));
                            let first = e.get(this, NiDX9Renderer::m_pkCurrProp);
                            element = at;
                            stream = e
                                .vcall(shader, 0x6c, &args![geometry, at, word, first])
                                .u32();
                            if stream == 0 {
                                return;
                            }
                            let vertices = u32::from(e.mem.u16(at.wrapping_add(0x1c)));
                            draw_pass_strips(e, this, stream, kind, vertices);
                        }
                        if next >= count {
                            break;
                        }
                    }
                }
                let (first, second) = words(e);
                e.vcall(
                    shader,
                    0x70,
                    &args![geometry, skin, element, stream, first, second, transform, bound],
                );
                i += 1;
            }
            let flags_word = e.mem.u16(data.wrapping_add(0xe)) & 0xf000;
            e.mem.set_u16(data.wrapping_add(0xe), flags_word);
            if e.vcall(shader, 0x94, &args![]).u32() == 0 {
                break;
            }
        }
    }
    let (first, second) = words(e);
    e.vcall(
        shader,
        0x74,
        &args![geometry, skin, stream, first, second, transform, bound],
    );
    let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(library, 0xf8, &args![0u32]);
}

// Typed from 00e71cc0
pub fn purge_effect_object(e: &mut Engine, this: Ptr<NiDX9Renderer>, object: u32) {
    if object == 0 {
        return;
    }
    let found = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, Ptr::new(object), RTTI_EFFECT_CAST)
    )
    .addr();
    if found != 0 {
        let target = e.get(this, NiDX9Renderer::pLightManager);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_bd40,
            crate::shader::d3d_light_manager::light_manager_remove_light(
                e,
                crate::word_as(target),
                crate::word_as(found)
            )
        );
    }
}

// Typed from 00e71cf0
pub fn purge_geometry_prepack_records(e: &mut Engine, this: Ptr<NiDX9Renderer>, geometry: u32) {
    if geometry == 0 {
        return;
    }
    let data = e.mem.u32(geometry.wrapping_add(0x34));
    if data == 0 {
        return;
    }
    unlink_data_streams(e, this, data, 0, geometry);
    let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
    e.vcall(manager, 0x1c, &args![geometry, 0u32]);
}

// Typed from 00e71e40
pub fn purge_skin_partition_records(e: &mut Engine, this: Ptr<NiDX9Renderer>, instance: u32) {
    if instance == 0 {
        return;
    }
    let partitions = e.mem.u32(instance.wrapping_add(0xc));
    if partitions == 0 || e.mem.u32(partitions.wrapping_add(0x28)) == 0 {
        return;
    }
    let mut remaining = e.mem.u32(instance.wrapping_add(8));
    if remaining != 0 {
        let mut partition = partitions;
        loop {
            let data = e.mem.u32(partition.wrapping_add(0x28));
            unlink_data_streams(e, this, data, 8, partition);
            partition = partition.wrapping_add(0x2c);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_8d00,
        crate::shader::d3d_geometry_group::remove_skin_partition_from_group(
            e,
            crate::word_as(manager),
            crate::word_as(instance)
        )
    );
}

// Typed from 00e723a0
#[allow(clippy::too_many_lines)]
pub fn build_screen_texture_quads(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    texture: Ptr,
    flags: u32,
) {
    let t = this.addr();
    let a = texture.addr();
    let rects = u32::from(e.mem.u16(a.wrapping_add(0x10)));
    let stream = e.mem.u32(a.wrapping_add(0x1c));
    let vertices = rects.wrapping_mul(4) & 0xffff;
    let indices = (vertices * 3) / 2;
    let rebuild = (low8(flags) >> 3) & 1 != 0;
    let mut flags = flags;
    e.mem.set_u32(stream.wrapping_add(0x40), rects * 2);
    e.mem.set_u32(stream.wrapping_add(0x44), rects * 2);
    e.mem.set_u32(stream.wrapping_add(0x18), vertices);
    e.mem.set_u32(stream.wrapping_add(0x1c), vertices);
    e.mem.set_u32(stream.wrapping_add(0x50), 0);
    e.mem.set_u32(stream.wrapping_add(0x4c), 0);
    e.mem.set_u32(stream.wrapping_add(0x48), 1);
    let list = stream_chip_lookup(e, stream, 0);
    if rebuild {
        if low16(vertices) > e.get(this, NiDX9Renderer::usWordA8c) {
            for slot in [
                NiDX9Renderer::uiResetCount.off,
                NiDX9Renderer::pResetNotify.off,
                NiDX9Renderer::pLostDeviceNotify.off,
            ] {
                let old = e.mem.u32(t.wrapping_add(slot));
                e.call(
                    MEMORY_MANAGER_DEALLOCATE,
                    &args![MEMORY_MANAGER_OBJECT, old],
                );
            }
            let positions = e
                .call(
                    MEMORY_MANAGER_ALLOCATE,
                    &args![MEMORY_MANAGER_OBJECT, vertices * 8],
                )
                .u32();
            e.set(this, NiDX9Renderer::uiResetCount, positions);
            let colors = e
                .call(
                    MEMORY_MANAGER_ALLOCATE,
                    &args![MEMORY_MANAGER_OBJECT, vertices * 16],
                )
                .u32();
            if colors != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1050,
                    crate::dispatch::math::construct_array(
                        e,
                        colors,
                        0x10,
                        vertices as i32,
                        COLOR_CONSTRUCT
                    )
                );
            }
            e.set(this, NiDX9Renderer::pResetNotify, colors);
            let coordinates = e
                .call(
                    MEMORY_MANAGER_ALLOCATE,
                    &args![MEMORY_MANAGER_OBJECT, vertices * 8],
                )
                .u32();
            e.set(this, NiDX9Renderer::pLostDeviceNotify, coordinates);
            e.set(this, NiDX9Renderer::usWordA8c, low16(vertices));
        }
        if list != 0 {
            let size = e.mem.u32(list.wrapping_add(0x14));
            let stride = first_stream_stride(e, stream);
            if vertices > size / stride {
                flags = 0xf;
            }
        }
    }
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let width = e.vcall(group, 0x8c, &args![0u32]).u32();
    let group = e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup);
    let height = e.vcall(group, 0x90, &args![0u32]).u32();
    let first_texture = |e: &Engine| {
        let holder = e.mem.u32(a.wrapping_add(0x14));
        let entry = e.mem.u32(e.mem.u32(holder.wrapping_add(0x20)));
        if entry != 0 {
            e.mem.u32(entry.wrapping_add(8))
        } else {
            0
        }
    };
    let image = first_texture(e);
    let image_width = e.vcall(image, 0x94, &args![]).u16();
    let image = first_texture(e);
    let inverse_width = x87_store32(x87_div(1.0, f64::from(image_width)));
    let image_height = e.vcall(image, 0x98, &args![]).u16();
    let inverse_height = x87_store32(x87_div(1.0, f64::from(image_height)));
    let iw = x87_load32(inverse_width);
    let ih = x87_load32(inverse_height);
    let half = x87_load64(e.mem.u64(HALF_PIXEL_DOUBLE));
    let mut i = 0u16;
    while u32::from(i) < rects {
        let rect = e
            .mem
            .u32(a.wrapping_add(8))
            .wrapping_add(u32::from(i).wrapping_mul(0x1c));
        let left = wrap_coordinate(e.mem.u16(rect.wrapping_add(2)), width);
        let top = wrap_coordinate(e.mem.u16(rect), height);
        let w = f64::from(e.mem.u16(rect.wrapping_add(4)));
        let h = f64::from(e.mem.u16(rect.wrapping_add(6)));
        let texture_left = f64::from(e.mem.u16(rect.wrapping_add(0xa)));
        let texture_top = f64::from(e.mem.u16(rect.wrapping_add(8)));
        let x0 = x87_store32(x87_sub(f64::from(left), half));
        let y0 = x87_store32(x87_sub(f64::from(top), half));
        let x1 = x87_store32(x87_add(x87_load32(x0), w));
        let y1 = x87_store32(x87_add(x87_load32(y0), h));
        let u0 = x87_store32(x87_mul(texture_left, iw));
        let v0 = x87_store32(x87_mul(texture_top, ih));
        let u1 = x87_store32(x87_add(x87_mul(w, iw), x87_load32(u0)));
        let v1 = x87_store32(x87_add(x87_mul(h, ih), x87_load32(v0)));
        let base = u32::from(i).wrapping_mul(4);
        for corner in 0..4u32 {
            let vertex = base.wrapping_add(corner) & 0xffff;
            let x = if corner >> 1 == 0 { x0 } else { x1 };
            let y = if corner & 1 == 0 { y0 } else { y1 };
            let u = if corner >> 1 == 0 { u0 } else { u1 };
            let v = if corner & 1 == 0 { v0 } else { v1 };
            let positions = e.get(this, NiDX9Renderer::uiResetCount);
            e.mem
                .set_u32(positions.wrapping_add(vertex * 8), x87_quiet_bits(x));
            let positions = e.get(this, NiDX9Renderer::uiResetCount);
            e.mem
                .set_u32(positions.wrapping_add(vertex * 8 + 4), x87_quiet_bits(y));
            let colors = e
                .get(this, NiDX9Renderer::pResetNotify)
                .wrapping_add(vertex * 16);
            for word in 0..4u32 {
                let value = e.mem.u32(rect.wrapping_add(0xc + 4 * word));
                e.mem.set_u32(colors.wrapping_add(4 * word), value);
            }
            let coordinates = e.get(this, NiDX9Renderer::pLostDeviceNotify);
            e.mem
                .set_u32(coordinates.wrapping_add(vertex * 8), x87_quiet_bits(u));
            let coordinates = e.get(this, NiDX9Renderer::pLostDeviceNotify);
            e.mem
                .set_u32(coordinates.wrapping_add(vertex * 8 + 4), x87_quiet_bits(v));
        }
        i = i.wrapping_add(1);
    }
    let buffers = e.get(this, NiDX9Renderer::pVBManager);
    let positions = e.get(this, NiDX9Renderer::uiResetCount);
    let colors = e.get(this, NiDX9Renderer::pResetNotify);
    let coordinates = e.get(this, NiDX9Renderer::pLostDeviceNotify);
    let filled = e
        .call(
            SCREEN_FILL_VERTICES,
            &args![
                buffers,
                stream,
                vertices,
                positions,
                colors,
                coordinates,
                flags,
                list,
                0u32
            ],
        )
        .u32();
    if filled == 0 || !rebuild {
        return;
    }
    if indices > e.get(this, NiDX9Renderer::pWordA94) {
        let old = e.get(this, NiDX9Renderer::pWordA90);
        ni_free_bytes(e, old);
        let fresh = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, indices * 2)
        )
        .addr();
        e.set(this, NiDX9Renderer::pWordA90, fresh);
        e.set(this, NiDX9Renderer::pWordA94, indices);
        let mut at = 0u16;
        let mut corner = 0u32;
        while corner < vertices {
            let b = low16(corner);
            for value in [b, b + 1, b + 2, b + 2, b + 1, b + 3] {
                let array = e.get(this, NiDX9Renderer::pWordA90);
                e.mem.set_u16(array.wrapping_add(u32::from(at) * 2), value);
                at = at.wrapping_add(1);
            }
            corner += 4;
        }
    }
    let usage = if e.mem.u8(stream.wrapping_add(0x14)) != 0 {
        0x10u32
    } else {
        0
    };
    let old = e.mem.u32(stream.wrapping_add(0x34));
    let not_ex = u32::from(e.mem.u8(DIRECT3D_IS_EX) == 0);
    e.with_stack(4, |e, size| {
        let size = size.addr();
        let current = e.mem.u32(stream.wrapping_add(0x30));
        e.mem.set_u32(size, current);
        let array = e.get(this, NiDX9Renderer::pWordA90);
        let maker = e.get(this, NiDX9Renderer::pIBManager);
        let fresh = e
            .call(
                INDEX_BUFFER_UPDATE,
                &args![maker, array, indices, indices, old, size, not_ex, usage],
            )
            .u32();
        if fresh == old {
            return;
        }
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_eee0,
            crate::shader::d3d_geometry_buffers::buffer_data_remove_ib(e, crate::word_as(stream))
        );
        e.mem.set_u32(stream.wrapping_add(0x34), fresh);
        e.mem.set_u32(stream.wrapping_add(0x2c), indices);
        let size = e.mem.u32(size);
        e.mem.set_u32(stream.wrapping_add(0x30), size);
    });
}

// Typed from 00e72980
#[allow(clippy::too_many_arguments)]
pub fn precache_unskinned_geometry(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    _unused: u32,
    object: Ptr,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
    source: u32,
) -> bool {
    let o = object.addr();
    let data = e.mem.u32(o.wrapping_add(0x34));
    if typed_call!(
        FAMILY,
        0x00e8_eeb0,
        super::state::has_streams(e, Ptr::new(data))
    ) {
        return true;
    }
    let vertices = u32::from(e.vcall(o, 0x90, &args![]).u16());
    let word_8 = u32::from(e.mem.u16(o.wrapping_add(8)));
    e.mem.set_u32(data.wrapping_add(0x1c), word_8);
    e.mem.set_u32(data.wrapping_add(0x18), vertices);
    e.mem.set_u32(data.wrapping_add(0x50), fifth);
    e.mem.set_u32(data.wrapping_add(0x44), fourth & 0xffff);
    e.mem.set_u32(data.wrapping_add(0x40), third & 0xffff);
    e.mem.set_u32(data.wrapping_add(0x4c), sixth);
    e.mem.set_u32(data.wrapping_add(0x48), seventh & 0xffff);
    let prepared = typed_call!(
        FAMILY,
        0x00e6_da60,
        core_dx9::prepare_geometry_streams(e, this, Ptr::new(data), object, 0, source)
    );
    if !prepared {
        return false;
    }
    let count = e.mem.u32(data.wrapping_add(0x20));
    let mut index = 0u32;
    while index < count {
        let key = e
            .mem
            .u32(stream_chip_lookup(e, data, index).wrapping_add(4));
        chain_prepack_record(e, this, key, |e, record| {
            e.mem.set_u32(record, o);
            e.mem.set_u32(record.wrapping_add(0xc), source);
            for offset in [4, 8, 0x10, 0x14] {
                e.mem.set_u32(record.wrapping_add(offset), 0);
            }
            e.mem.set_u32(record.wrapping_add(0x18), data);
            e.mem.set_u32(record.wrapping_add(0x1c), index);
        });
        index += 1;
    }
    prepared
}

// Typed from 00e72aa0
#[allow(clippy::too_many_arguments)]
pub fn precache_skinned_partitions(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    _unused: u32,
    object: u32,
    skin: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let instance = e.mem.u32(skin.wrapping_add(0xc));
    let partitions = e.mem.u32(instance.wrapping_add(0xc));
    let mut remaining = e.mem.u32(instance.wrapping_add(8));
    let mut result = true;
    if remaining == 0 {
        return result;
    }
    let mut at = partitions.wrapping_add(0x1c);
    loop {
        let data = e.mem.u32(at.wrapping_add(0xc));
        if !typed_call!(
            FAMILY,
            0x00e8_eeb0,
            super::state::has_streams(e, Ptr::new(data))
        ) {
            let vertices = u32::from(e.mem.u16(at));
            let strips = e.mem.u16(at.wrapping_add(6));
            let bones = u32::from(e.mem.u16(at.wrapping_add(2)));
            let word_14 = e.mem.u32(at.wrapping_sub(8));
            let word_18 = e.mem.u32(at.wrapping_sub(4));
            e.mem.set_u32(data.wrapping_add(0x18), vertices);
            e.mem.set_u32(data.wrapping_add(0x1c), vertices);
            let strips = if strips == 0 { 1 } else { u32::from(strips) };
            e.mem.set_u32(data.wrapping_add(0x48), strips);
            e.mem.set_u32(data.wrapping_add(0x40), bones);
            e.mem.set_u32(data.wrapping_add(0x44), bones);
            e.mem.set_u32(data.wrapping_add(0x50), word_14);
            e.mem.set_u32(data.wrapping_add(0x4c), word_18);
            let partition = at.wrapping_sub(0x1c);
            if typed_call!(
                FAMILY,
                0x00e6_da60,
                core_dx9::prepare_geometry_streams(
                    e,
                    this,
                    Ptr::new(data),
                    Ptr::new(object),
                    partition,
                    fourth
                )
            ) {
                let count = e.mem.u32(data.wrapping_add(0x20));
                let mut index = 0u32;
                while index < count {
                    let key = e
                        .mem
                        .u32(stream_chip_lookup(e, data, index).wrapping_add(4));
                    chain_prepack_record(e, this, key, |e, record| {
                        e.mem.set_u32(record.wrapping_add(8), partition);
                        e.mem.set_u32(record, object);
                        e.mem.set_u32(record.wrapping_add(0xc), fourth);
                        e.mem.set_u32(record.wrapping_add(0x10), fifth);
                        e.mem.set_u32(record.wrapping_add(4), skin);
                        e.mem.set_u32(record.wrapping_add(0x14), sixth);
                        e.mem.set_u32(record.wrapping_add(0x20), 0);
                        e.mem.set_u32(record.wrapping_add(0x18), data);
                        e.mem.set_u32(record.wrapping_add(0x1c), index);
                    });
                    index += 1;
                }
            } else {
                result = false;
            }
        }
        at = at.wrapping_add(0x2c);
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
    result
}

// Typed from 00e72cf0
pub fn set_window_target_group(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let map = this.addr();
    let bucket = e.vcall(map, 4, &args![key]).u32();
    let buckets = e.mem.u32(map.wrapping_add(8));
    let mut item = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(map, 8, &args![key, item_key]).u8() != 0 {
            assign_pointer(e, item.wrapping_add(8), value);
            if value != 0 {
                release_reference(e, value);
            }
            return;
        }
        item = e.mem.u32(item);
    }
    let new_item = e.vcall(map, 0x14, &args![]).u32();
    if value != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![value.wrapping_add(4)]);
    }
    e.vcall(map, 0xc, &args![new_item, key, value]);
    let buckets = e.mem.u32(map.wrapping_add(8));
    let head = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    e.mem.set_u32(new_item, head);
    let buckets = e.mem.u32(map.wrapping_add(8));
    e.mem
        .set_u32(buckets.wrapping_add(bucket.wrapping_mul(4)), new_item);
    let count = e.mem.u32(map.wrapping_add(0xc)).wrapping_add(1);
    e.mem.set_u32(map.wrapping_add(0xc), count);
    if value != 0 {
        release_reference(e, value);
    }
}

// Typed from 00e72df0
pub fn reset_callback_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    callback_array_delete(e, this, flags, RESET_CALLBACK_ARRAY_VTABLE)
}

// Typed from 00e72e20
pub fn lost_callback_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    callback_array_delete(e, this, flags, LOST_CALLBACK_ARRAY_VTABLE)
}

// Typed from 00e72e50
pub fn allocate_shader_list_node(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(this.addr().wrapping_add(0xc)))
    )
    .addr()
}

// Typed from 00e72e60, read against fnv_decomp
/// `NiDX9Renderer::Initialize`.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn initialize(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    width: u32,
    height: u32,
    flags: u32,
    window: u32,
    focus_window: u32,
    adapter: u32,
    device_kind: u32,
    eighth: u32,
    ninth: u32,
    tenth: u32,
    eleventh: u32,
    twelfth: u32,
    mut thirteenth: u32,
    refresh_rate: u32,
) -> u8 {
    let base = this.addr();
    let words = [
        width,
        height,
        flags,
        window,
        focus_window,
        adapter,
        device_kind,
        eighth,
        ninth,
        tenth,
        eleventh,
        twelfth,
        thirteenth,
        refresh_rate,
    ];
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(base + INIT_PARAMS_OFFSET + 4 * i, word);
    }
    e.mem.set_u32(ZEROED_VALUE, x87_store32(0.0));
    e.mem.set_u8(ZEROED_FLAG, 0);
    typed_call!(FAMILY, 0x00e6_9a60, core_dx9::get_system_desc(e));
    e.set(this, NiDX9Renderer::uiAdapter, adapter);
    e.set(this, NiDX9Renderer::uiDeviceFlags, window);
    e.set(this, NiDX9Renderer::uiDeviceKind, focus_window);
    let device_type_at = base + NiDX9Renderer::eDevType.off;
    let behavior_at = base + NiDX9Renderer::uiBehaviorFlags.off;
    let invalid_device = |e: &mut Engine| {
        copy_error_and_report(e, INVALID_DEVICE_TYPE_ERROR, INVALID_DEVICE_ID_REPORT);
        0u8
    };
    if typed_call!(
        FAMILY,
        0x00e6_9510,
        core_dx9::select_device_type_and_behavior(
            e,
            device_kind,
            Ptr::new(device_type_at),
            Ptr::new(behavior_at)
        )
    ) == 0
    {
        return invalid_device(e);
    }
    if low8(flags) & 0x40 != 0 {
        let value = e.get(this, NiDX9Renderer::uiBehaviorFlags) | 2;
        e.set(this, NiDX9Renderer::uiBehaviorFlags, value);
    }
    if low8(flags) & 0x20 != 0 {
        let value = e.get(this, NiDX9Renderer::uiBehaviorFlags) | 4;
        e.set(this, NiDX9Renderer::uiBehaviorFlags, value);
    }
    let adapter_desc = adapter_description(e, this);
    e.set(this, NiDX9Renderer::pAdapterDesc, adapter_desc);
    if adapter_desc == 0 {
        copy_error_and_report(e, INVALID_ADAPTER_ERROR, INVALID_ADAPTER_REPORT);
        return 0;
    }
    let device_desc = device_description(e, this, adapter_desc);
    let kept = if e.mem.u32(device_desc.wrapping_add(4)) != 0 {
        device_desc
    } else {
        0
    };
    e.set(this, NiDX9Renderer::pDeviceDesc, kept);
    if kept == 0 {
        return invalid_device(e);
    }

    e.with_stack(INIT_FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let present = frame + FRAME_PRESENT;
        call_memset(e, present, 0, PRESENT_PARAMETERS_SIZE);
        let mut kind = device_kind;
        loop {
            report_message(e, ATTEMPTING_REPORT);
            let adapter_desc = adapter_description(e, this);
            let device_desc = device_description(e, this, adapter_desc);
            let mut created = false;
            if e.mem.u32(device_desc.wrapping_add(4)) == 0 || device_desc == 0 {
                copy_error_and_report(e, DEVICE_NOT_VALID_ERROR, NO_DEVICE_OF_TYPE_REPORT);
            } else {
                let win = e.get(this, NiDX9Renderer::uiDeviceFlags);
                let filled = typed_call!(
                    FAMILY,
                    0x00e6_bf50,
                    core_dx9::build_present_parameters(
                        e,
                        this,
                        win,
                        width,
                        height,
                        flags,
                        twelfth,
                        eighth,
                        ninth,
                        thirteenth,
                        eleventh,
                        refresh_rate,
                        tenth,
                        Ptr::new(present)
                    )
                );
                if filled != 0 {
                    thirteenth = e.mem.u32(present + 0xc);
                    let mode = frame + FRAME_MODE;
                    for i in 0..6u32 {
                        e.mem.set_u32(mode + 4 * i, 0);
                    }
                    let back_buffer_format = e.mem.u32(present + 8);
                    e.mem.set_u32(mode + 0xc, refresh_rate);
                    e.mem.set_u32(mode, 0x18);
                    e.mem.set_u32(mode + 8, height);
                    e.mem.set_u32(mode + 4, width);
                    e.mem.set_u32(mode + 0x14, 1);
                    e.mem.set_u32(mode + 0x10, back_buffer_format);
                    let result = create_d3d_device(e, this, frame, frame + FRAME_EX_OUT);
                    let tall = unsigned_on_x87(e, e.mem.u32(present + 4));
                    let wide = unsigned_on_x87(e, e.mem.u32(present));
                    let ratio = x87_div(tall, wide);
                    let limit = e.mem.f64(RATIO_LIMIT_DOUBLE);
                    #[allow(clippy::neg_cmp_op_on_partial_ord)]
                    let below = !(ratio >= limit);
                    e.mem.set_u8(base + WIDESCREEN_FLAG_OFFSET, u8::from(below));
                    if result >= 0 {
                        created = true;
                    } else {
                        e.set(this, NiDX9Renderer::bSkipFrame, 0);
                        if thirteenth != e.mem.u32(present + 0xc) {
                            report_message(e, FEWER_BACK_BUFFERS_REPORT);
                            let retry =
                                create_d3d_device(e, this, frame, frame + FRAME_EX_RETRY_OUT);
                            if retry >= 0 {
                                created = true;
                            }
                        }
                    }
                }
            }
            if created {
                break;
            }
            if kind == 4 {
                typed_call!(
                    FAMILY,
                    0x00e6_9ad0,
                    core_dx9::set_last_error_string(e, Ptr::new(NO_REFERENCE_DEVICE_ERROR))
                );
                report_message(e, NO_REFERENCE_DEVICE_REPORT);
                return 0;
            }
            kind = kind.wrapping_add(1);
            if kind == 4 {
                report_message(e, NO_HARDWARE_OF_ANY_TYPE_REPORT);
                return 0;
            }
            report_message(e, NEXT_LOWER_TYPE_REPORT);
            let accepted = typed_call!(
                FAMILY,
                0x00e6_9510,
                core_dx9::select_device_type_and_behavior(
                    e,
                    kind,
                    Ptr::new(device_type_at),
                    Ptr::new(behavior_at)
                )
            );
            if accepted == 0 {
                typed_call!(
                    FAMILY,
                    0x00e6_9ad0,
                    core_dx9::set_last_error_string(e, Ptr::new(INVALID_DEVICE_TYPE_ERROR))
                );
                report_message(e, INVALID_DEVICE_ID_REPORT);
                return 0;
            }
        }

        if e.get(this, NiDX9Renderer::m_pkD3DDevice9) == 0 {
            typed_call!(
                FAMILY,
                0x00e6_9ad0,
                core_dx9::set_last_error_string(e, Ptr::new(NO_HARDWARE_DEVICE_ERROR))
            );
            report_message(e, NO_DEVICE_OF_ANY_TYPE_REPORT);
            return 0;
        }
        if typed_call!(
            FAMILY,
            0x00e6_c240,
            core_dx9::query_device_caps(e, this, present)
        ) == 0
        {
            return 0;
        }
        let behavior = e.get(this, NiDX9Renderer::uiBehaviorFlags);
        e.set(
            this,
            NiDX9Renderer::bSWVertexCapable,
            !low8(behavior >> 6) & 1,
        );
        e.set(
            this,
            NiDX9Renderer::bSWVertexSwitchable,
            low8(behavior >> 7) & 1,
        );
        let block_out = frame + FRAME_BLOCK_OUT;
        let depth_out = frame + FRAME_DEPTH_OUT;
        e.mem.set_u32(block_out, 0);
        e.mem.set_u32(depth_out, 0);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let blocks = e
            .call(CREATE_BACK_BUFFER, &args![device, present, block_out])
            .u32();
        if e.mem.u32(present + 0x24) != 0 {
            let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
            engine_core::typed_call!(crate::render::FAMILY, 0x00e7_d850, crate::render::dx9_buffer_data::implicit_depth_stencil_create(e, crate::word_as(device), crate::word_as(depth_out)));
        }
        let group = engine_core::typed_call!(crate::nimain::FAMILY, 0x00ee_8710, crate::nimain::render_target_group::create_with_count(e, crate::word_as(1u32), crate::word_as(this)); registers 1u32, this).u32();
        e.set(this, NiDX9Renderer::pDefaultRenderTargetGroup, group);
        let back_buffer = e.mem.u32(block_out);
        e.vcall(group, 0xa8, &args![back_buffer, 0u32]);
        let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
        let depth = e.mem.u32(depth_out);
        e.vcall(group, 0xac, &args![depth]);
        let pointer = e.with_stack(4, |e, slot| {
            let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_aed0, crate::shader::target_stack::hold(e, crate::word_as(slot), crate::word_as(group)));
            e.mem.u32(slot.addr())
        });
        typed_call!(
            FAMILY,
            0x00e7_2cf0,
            set_window_target_group(
                e,
                Ptr::new(base + WINDOW_TARGET_MAP_OFFSET),
                window,
                pointer
            )
        );
        let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
        let buffer = e.vcall(group, 0x9c, &args![0u32]).u32();
        let raw_format = e.mem.u32(buffer.wrapping_add(0xc));
        let converted = typed_call!(
            FAMILY,
            0x00e6_9d00,
            core_dx9::d3d_format_to_framebuffer_index(e, raw_format)
        );
        let format = typed_call!(
            FAMILY,
            0x00e6_9c90,
            core_dx9::framebuffer_index_to_d3d_format(e, converted)
        );
        e.set(this, NiDX9Renderer::uiInitFlags, format);
        if typed_call!(FAMILY, 0x00e6_ec90, init_texture_defaults(e, this)) == 0 {
            report_message(e, NO_TEXTURE_DEFAULTS_REPORT);
            return 0;
        }
        let library = e
            .call(
                RENDER_STATE_CREATE,
                &args![this, base + NiDX9Renderer::kD3DCaps9.off, 1u32],
            )
            .u32();
        e.set(this, NiDX9Renderer::m_pkRenderState, Ptr::new(library));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_1940, crate::shader::d3d_shader_interface::initialize_shader_system(e, crate::word_as(this)));
        let made = |e: &mut Engine, size: u32, construct: u32, extra: &[u32]| {
            let block = call_ni_alloc(e, size);
            if block == 0 {
                return 0;
            }
            let mut all = vec![block];
            all.extend_from_slice(extra);
            e.call(construct, &all).u32()
        };
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let vb_mgr = made(e, 0x100, VB_MANAGER_CONSTRUCT, &[device]);
        e.set(this, NiDX9Renderer::pVBManager, vb_mgr);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let ib_mgr = made(e, 0x4c, IB_MANAGER_CONSTRUCT, &[device]);
        e.set(this, NiDX9Renderer::pIBManager, ib_mgr);
        let tex_mgr = made(e, 0x10, TEXTURE_MANAGER_CONSTRUCT, &[base]);
        e.set(this, NiDX9Renderer::pTextureManager, tex_mgr);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let vb_mgr = e.get(this, NiDX9Renderer::pVBManager);
        let manager = e
            .call(GEOMETRY_GROUP_MANAGER_CREATE, &args![device, vb_mgr])
            .u32();
        e.set(this, NiDX9Renderer::pGeometryGroupManager, manager);
        let renderer_flags = e.vcall(base, 0xa0, &args![]).u32();
        let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_8c20, crate::shader::d3d_render_state::set_flag_byte_18(e, crate::word_as(manager), crate::word_as(u32::from(low8(renderer_flags >> 1) & 1))));
        let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
        let group_1 = e.vcall(manager, 4, &args![1u32]).u32();
        e.set(this, NiDX9Renderer::pGeometryGroup, group_1);
        let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
        let group_2 = e.vcall(manager, 4, &args![2u32]).u32();
        e.set(this, NiDX9Renderer::pDynamicGeometryGroup, group_2);
        let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        let light_mgr = made(e, 0x23c, LIGHT_MANAGER_CONSTRUCT, &[library, device]);
        e.set(this, NiDX9Renderer::pLightManager, light_mgr);
        if e.mem.u32(blocks.wrapping_add(0x30)) != 0 {
            let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
            e.vcall(library, 0x34, &args![1u32]);
        }
        let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
        e.set(this, NiDX9Renderer::pCurrentRenderTargetGroup, group);
        let frustum = frame + FRAME_FRUSTUM;
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_1b70,
            crate::culling::camera::frustum_new(e, Ptr::new(frustum), 0u32)
        );
        let side = x87_quiet_bits(e.mem.u32(SCREEN_MINUS_ONE));
        let near = x87_quiet_bits(e.mem.u32(DEFAULT_NEAR_PLANE));
        let one = x87_store32(1.0);
        let zero = x87_store32(0.0);
        for (offset, value) in [
            (0xc, side),
            (0, side),
            (8, one),
            (4, one),
            (0x10, near),
            (0x14, one),
        ] {
            e.mem.set_u32(frustum + offset, value);
        }
        let viewport = frame + FRAME_MODE;
        for (offset, value) in [(0, zero), (0xc, zero), (4, one), (8, one)] {
            e.mem.set_u32(viewport + offset, value);
        }
        let [a, b, c, d] = CAMERA_WORDS_SLOT_18C;
        e.vcall(base, 0x18c, &args![a, b, c, d, frustum, viewport]);
        e.set(this, NiDX9Renderer::pCurrentRenderTargetGroup, 0);
        e.set(this, NiDX9Renderer::pSwapChainTarget, 0);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a9_fff0, crate::nimain::shader_factory::get_instance(e));
        let block = call_ni_alloc(e, 0x40);
        let shader = if block != 0 {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_09e0, crate::shader::d3d_dx9_textures::error_shader_construct(e, crate::word_as(block)); registers block).u32()
        } else {
            0
        };
        e.vcall(shader, 0x4c, &args![]);
        typed_call!(
            FAMILY,
            0x00e6_e6e0,
            set_default_shader(e, this.cast(), shader)
        );
        1
    })
}

// Typed from 00e736b0
#[allow(clippy::too_many_lines)]
pub fn reset_device(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> bool {
    let t = this.addr();
    let light_mgr = e.get(this, NiDX9Renderer::pLightManager);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_be20,
        crate::shader::d3d_light_manager::light_manager_remove_all_lights(
            e,
            crate::word_as(light_mgr)
        )
    );
    let ib_mgr = e.get(this, NiDX9Renderer::pIBManager);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_f6d0,
        crate::shader::d3d_index_buffers::destroy_default_buffers(e, crate::word_as(ib_mgr))
    );
    let vb_mgr = e.get(this, NiDX9Renderer::pVBManager);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_cd60,
        crate::shader::d3d_stage_state_pool::vb_manager_clear_primary_map(
            e,
            crate::word_as(vb_mgr)
        )
    );
    for which in 1..=3u32 {
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_cc50,
            crate::shader::d3d_system_desc::clear_render_target_slot(
                e,
                crate::word_as(device),
                crate::word_as(which)
            )
        );
    }
    for_each_target_group(e, this, |e, _, group| {
        let buffer = e.vcall(group, 0xb0, &args![0u32]).u32();
        let surface = e.mem.u32(buffer.wrapping_add(0x10));
        let cast = inline_cast_rtti(e, surface, RTTI_SHADER_BUFFER);
        e.vcall(cast, 0x54, &args![]);
        let depth = e.vcall(group, 0xb4, &args![]).u32();
        if depth != 0 {
            let surface = e.mem.u32(depth.wrapping_add(0x10));
            let cast = inline_cast_rtti(e, surface, RTTI_DEPTH_BUFFER);
            if cast != 0 {
                e.vcall(cast, 0x54, &args![]);
            }
        }
    });
    for map_offset in [
        NiDX9Renderer::kTextureDataMap.off,
        NiDX9Renderer::kDynamicTextureMap.off,
    ] {
        let map = t.wrapping_add(map_offset);
        let mut node = map_first_node(e, map);
        while node != 0 {
            let key = e.mem.u32(node.wrapping_add(4));
            let next = map_next_node(e, map, node);
            e.vcall(t, 0x108, &args![key]);
            map_set_at(e, map, key, 0);
            node = next;
        }
    }
    let map = t.wrapping_add(NiDX9Renderer::kRenderedTextureMap.off);
    let mut node = map_first_node(e, map);
    while node != 0 {
        let key = e.mem.u32(node.wrapping_add(4));
        let data = e.mem.u32(node.wrapping_add(8));
        let next = map_next_node(e, map, node);
        e.mem.set_u32(key.wrapping_add(0x24), 0);
        if data != 0 {
            e.vcall(data, 0, &args![1u32]);
        }
        map_set_at(e, map, key, 0);
        node = next;
    }
    engine_core::typed_call!(
        crate::render::FAMILY,
        0x00e7_cec0,
        crate::render::dx9_buffer_data::release_all_additional_depth_buffers(e)
    );
    let mut node = e.get(this, NiDX9Renderer::kShaderListHead);
    while node != 0 {
        let shader = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        e.vcall(shader, 0xc4, &args![]);
    }
    let dyn_group = e.get(this, NiDX9Renderer::pDynamicGeometryGroup);
    e.vcall(dyn_group, 0, &args![]);
    let count = u32::from(e.mem.u16(t.wrapping_add(RESET_CALLBACKS_COUNT_OFFSET)));
    if !run_reset_callbacks(e, this, count, 1) {
        report_message(e, RESET_CALLBACK_FAILED_REPORT);
        return false;
    }
    let group = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
    let buffer = e.vcall(group, 0xb0, &args![0u32]).u32();
    let surface = e.mem.u32(buffer.wrapping_add(0x10));
    let cast = inline_cast_rtti(e, surface, RTTI_SHADER_BUFFER);
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    if e.vcall(
        device,
        SLOT_DEVICE_RESET,
        &args![cast.wrapping_add(PRESENT_PARAMS_OFFSET_IN_DATA)],
    )
    .i32()
        < 0
    {
        return false;
    }
    let resets = e.get(this, NiDX9Renderer::uiWord6f8).wrapping_add(1);
    e.set(this, NiDX9Renderer::uiWord6f8, resets);
    e.set(this, NiDX9Renderer::bSkipFrame, 0);
    for_each_target_group(e, this, |e, this, group| {
        let buffer = e.vcall(group, 0xb0, &args![0u32]).u32();
        let surface = e.mem.u32(buffer.wrapping_add(0x10));
        let cast = inline_cast_rtti(e, surface, RTTI_SHADER_BUFFER);
        let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
        e.vcall(cast, 0x58, &args![device]);
        let depth = e.vcall(group, 0xcc, &args![]).u32();
        let cast = inline_cast_rtti(e, depth, RTTI_DEPTH_BUFFER);
        if cast != 0 {
            let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
            e.vcall(cast, 0x58, &args![device]);
        }
    });
    if typed_call!(FAMILY, 0x00e6_ec90, init_texture_defaults(e, this)) == 0 {
        report_message(e, RESET_DEFAULTS_FAILED_REPORT);
        return false;
    }
    for (map_offset, slot) in [
        (NiDX9Renderer::kTextureDataMap.off, 0x140u32),
        (NiDX9Renderer::kDynamicTextureMap.off, 0x148),
        (NiDX9Renderer::kRenderedTextureMap.off, 0x14c),
    ] {
        let map = t.wrapping_add(map_offset);
        let mut node = map_first_node(e, map);
        while node != 0 {
            let key = e.mem.u32(node.wrapping_add(4));
            let next = map_next_node(e, map, node);
            if slot == 0x140 {
                let word = e.mem.u32(key.wrapping_add(0x3c));
                e.vcall(t, slot, &args![key, word]);
            } else {
                e.vcall(t, slot, &args![key]);
            }
            node = next;
        }
    }
    let device = e.get(this, NiDX9Renderer::m_pkD3DDevice9);
    engine_core::typed_call!(
        crate::render::FAMILY,
        0x00e7_cf00,
        crate::render::dx9_buffer_data::recreate_all_additional_depth_buffers(
            e,
            crate::word_as(device)
        )
    );
    let mut node = e.get(this, NiDX9Renderer::kShaderListHead);
    while node != 0 {
        let shader = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        e.vcall(shader, 0xc8, &args![]);
    }
    let library = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(library, 0x100, &args![]);
    let light_mgr = e.get(this, NiDX9Renderer::pLightManager);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_b170,
        crate::shader::d3d_light_manager::light_manager_reset(e, crate::word_as(light_mgr))
    );
    if !run_reset_callbacks(e, this, count, 0) {
        report_message(e, RESET_CALLBACK_AFTER_FAILED_REPORT);
        return false;
    }
    true
}

// Typed from 00e73eb0
/// `NiDX9Renderer::Recreate`.
pub fn recreate(e: &mut Engine, this: Ptr<NiDX9Renderer>, width: u32, height: u32) -> u32 {
    let source = e.get(this, NiDX9Renderer::pDefaultRenderTargetGroup);
    let group = e.vcall(source, 0xb0, &args![0u32]).u32();
    let data = e.mem.u32(group.wrapping_add(0x10));
    let target = call_cast_rtti_if_nonzero(e, data, RTTI_SHADER_BUFFER);
    let parameters = target.wrapping_add(PRESENT_PARAMS_OFFSET_IN_DATA);
    e.with_stack(PRESENT_PARAMETERS_SIZE, |e, saved| {
        call_memcpy(e, saved.addr(), parameters, PRESENT_PARAMETERS_SIZE);
        e.mem.set_u32(parameters, width);
        e.mem.set_u32(parameters.wrapping_add(4), height);
        if typed_call!(FAMILY, 0x00e7_36b0, reset_device(e, this)) {
            return 2;
        }
        report_message(e, RECREATE_RESET_FAILED_REPORT);
        call_memcpy(e, parameters, saved.addr(), PRESENT_PARAMETERS_SIZE);
        if typed_call!(FAMILY, 0x00e7_36b0, reset_device(e, this)) {
            return 1;
        }
        report_message(e, RECREATE_RECOVER_FAILED_REPORT);
        0
    })
}

// Typed from 00e73f60
/// `NiXenonRenderer::PrecacheGeometry`.
pub fn precache_geometry(
    e: &mut Engine,
    this: Ptr<NiDX9Renderer>,
    geometry: u32,
    first: u32,
    second: u32,
    source: u32,
) -> bool {
    let t = this.addr();
    if geometry == 0 {
        return false;
    }
    let mut rtti = e.vcall(geometry, 8, &args![]).u32();
    loop {
        if rtti == 0 {
            return false;
        }
        if rtti == RTTI_GEOMETRY {
            break;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    let skin = e.mem.u32(geometry.wrapping_add(0xbc));
    let shader = e.mem.u32(geometry.wrapping_add(0xc0));
    let data = e.mem.u32(geometry.wrapping_add(0xb8));
    if shader == 0 {
        let name = e.mem.u32(geometry.wrapping_add(8));
        report_message_with(e, PRECACHE_NO_SHADER_REPORT, name);
        return false;
    }
    let skinned = call_is_skinned(e, this, Ptr::new(geometry), 0);
    let first_lock = t.wrapping_add(LOCK_FIRST_OFFSET);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![first_lock]);
    let second_lock = t.wrapping_add(LOCK_SECOND_OFFSET);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![second_lock]);
    let mut source = source;
    if source == 0 {
        source = e.vcall(shader, 0xbc, &args![]).u32();
    }
    let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
    let group = e.get(this, NiDX9Renderer::pGeometryGroup);
    call_add_object_to_group(
        e,
        manager,
        group,
        data,
        skin,
        u8::from(skinned),
        first,
        second,
    );
    let mut result = false;
    if skinned {
        result = typed_call!(
            FAMILY,
            0x00e7_2aa0,
            precache_skinned_partitions(e, this, geometry, data, skin, source, first, second)
        );
    } else if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, RTTI_TRI_SHAPE, Ptr::new(geometry))
    ) {
        let count = u32::from(e.vcall(data, 0xa8, &args![]).u16());
        let word_40 = u32::from(e.mem.u16(data.wrapping_add(0x40)));
        let list = typed_call!(
            crate::scene::FAMILY,
            0x00a7_b850,
            crate::scene::helpers::tri_list(e, Ptr::new(data))
        );
        result = typed_call!(
            FAMILY,
            0x00e7_2980,
            precache_unskinned_geometry(
                e,
                this,
                geometry,
                Ptr::new(data),
                count,
                word_40,
                list,
                0,
                1,
                source
            )
        );
    } else if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, RTTI_TRI_STRIPS, Ptr::new(geometry))
    ) {
        let count = u32::from(e.vcall(data, 0xa8, &args![]).u16());
        let word_40 = u32::from(e.mem.u16(data.wrapping_add(0x40)));
        let lists = typed_call!(
            crate::draw::FAMILY,
            0x00a7_5f10,
            crate::draw::shapes::strip_lists(e, data)
        );
        let word_48 = e.mem.u32(data.wrapping_add(0x48));
        let word_44 = u32::from(e.mem.u16(data.wrapping_add(0x44)));
        result = typed_call!(
            FAMILY,
            0x00e7_2980,
            precache_unskinned_geometry(
                e,
                this,
                geometry,
                Ptr::new(data),
                count,
                word_40,
                lists,
                word_48,
                word_44,
                source
            )
        );
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![second_lock]);
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![first_lock]);
    result
}

// Typed from 00e74120
#[allow(clippy::too_many_lines)]
pub fn perform_precache(e: &mut Engine, this: Ptr<NiDX9Renderer>) {
    let t = this.addr();
    let first_lock = t + LOCK_FIRST_OFFSET;
    let second_lock = t + LOCK_SECOND_OFFSET;
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![first_lock]);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![second_lock]);
    let map = t + NiDX9Renderer::kPrePackObjects.off;
    let mut item = map_first_node(e, map);
    let mut done = 0u32;
    while item != 0 {
        let key = e.mem.u32(item.wrapping_add(4));
        let first = e.mem.u32(item.wrapping_add(8));
        let next_item = map_next_node(e, map, item);
        if first != 0 {
            if key == 0 {
                let mut record = first;
                while record != 0 {
                    let next = e.mem.u32(record.wrapping_add(0x20));
                    if e.mem.u32(record.wrapping_add(0x1c)) == 0 {
                        let word = |e: &Engine, offset: u32| e.mem.u32(record.wrapping_add(offset));
                        let partition = word(e, 8);
                        let (data, object, skin, source) =
                            (word(e, 0x18), word(e, 0), word(e, 4), word(e, 0xc));
                        if partition != 0 {
                            typed_call!(
                                crate::draw::FAMILY,
                                0x00e6_d780,
                                crate::draw::packing::pack_skinned(
                                    e,
                                    this.cast(),
                                    Ptr::new(data),
                                    Ptr::new(object),
                                    skin,
                                    Ptr::new(partition),
                                    Ptr::new(source),
                                    1u8
                                )
                            );
                        } else {
                            typed_call!(
                                crate::render::FAMILY,
                                0x00e7_1fe0,
                                crate::render::stream::pack_geometry_buffer(
                                    e,
                                    this.cast(),
                                    data,
                                    object,
                                    skin,
                                    source,
                                    1u8
                                )
                            );
                        }
                    }
                    e.mem.set_u32(record.wrapping_add(0x20), done);
                    done = record;
                    record = next;
                }
            } else {
                let mut start = u32::MAX;
                let mut end = 0u32;
                let mut stream = 0u32;
                let mut record = first;
                while record != 0 {
                    let next = e.mem.u32(record.wrapping_add(0x20));
                    let data = e.mem.u32(record.wrapping_add(0x18));
                    let idx = e.mem.u32(record.wrapping_add(0x1c));
                    stream = stream_chip_lookup(e, data, idx);
                    let at = e.mem.u32(stream.wrapping_add(0xc));
                    if at < start {
                        start = at;
                    }
                    let stop = at.wrapping_add(e.mem.u32(stream.wrapping_add(0x14)));
                    if stop > end {
                        end = stop;
                    }
                    record = next;
                }
                if end > start {
                    let group = e.get(this, NiDX9Renderer::pVBManager);
                    let buffer = e.mem.u32(stream.wrapping_add(8));
                    let word_10 = e.mem.u32(stream.wrapping_add(0x10));
                    let base = typed_call!(
                        crate::draw::FAMILY,
                        0x00e8_bff0,
                        crate::draw::packing::lock_vertices(
                            e,
                            Ptr::new(group),
                            buffer,
                            start,
                            end - start,
                            word_10
                        )
                    );
                    let mut record = first;
                    loop {
                        let word = |e: &Engine, offset: u32| e.mem.u32(record.wrapping_add(offset));
                        let data = word(e, 0x18);
                        let index = word(e, 0x1c);
                        let next = word(e, 0x20);
                        stream = stream_chip_lookup(e, data, index);
                        let offset = e.mem.u32(stream.wrapping_add(0xc)).wrapping_add(base);
                        let source = word(e, 0xc);
                        let (object, skin, partition) = (word(e, 0), word(e, 4), word(e, 8));
                        let packed = source != 0
                            && e.vcall(
                                source,
                                0xac,
                                &args![
                                    object, skin, partition, 0xfffu32, stream, index, offset, 0u32,
                                    0u32
                                ],
                            )
                            .u32()
                                != 0;
                        if !packed {
                            let partition = word(e, 8);
                            let object = word(e, 0);
                            let group = e.get(this, NiDX9Renderer::pVBManager);
                            let skin = word(e, 4);
                            if partition != 0 {
                                engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_c820, crate::shader::d3d_stage_state_pool::vb_manager_pack_skinned_vertices(e, crate::word_as(group), crate::word_as(object), crate::word_as(skin), crate::word_as(partition), crate::word_as(0xfffu32), crate::word_as(stream), crate::word_as(offset)));
                            } else {
                                typed_call!(
                                    crate::geometry::FAMILY,
                                    0x00e8_c1e0,
                                    crate::geometry::pack::pack_untransformed(
                                        e,
                                        Ptr::new(group),
                                        Ptr::new(object),
                                        skin,
                                        0xfffu32,
                                        stream,
                                        offset
                                    )
                                );
                            }
                        }
                        if word(e, 0x1c) == 0 && e.mem.u32(data.wrapping_add(0x50)) != 0 {
                            let list = e.mem.u32(data.wrapping_add(0x50));
                            let at = |e: &Engine, offset: u32| e.mem.u32(data.wrapping_add(offset));
                            let lengths = at(e, 0x4c);
                            let (first_count, second_count) = if lengths != 0 {
                                let mut sum = 0u32;
                                let mut strip = at(e, 0x48);
                                while strip != 0 {
                                    let length =
                                        e.mem.u16(lengths.wrapping_add(strip * 2).wrapping_sub(2));
                                    sum = sum.wrapping_add(u32::from(length));
                                    strip -= 1;
                                }
                                (sum, sum)
                            } else {
                                match at(e, 0x3c) {
                                    4 => (at(e, 0x40).wrapping_mul(3), at(e, 0x44).wrapping_mul(3)),
                                    5 => (at(e, 0x40).wrapping_add(2), at(e, 0x44).wrapping_add(2)),
                                    _ => (0, 0),
                                }
                            };
                            let dynamic = if e.mem.u8(data.wrapping_add(0x14)) != 0 {
                                0x10
                            } else {
                                0
                            };
                            let old = at(e, 0x34);
                            let not_ex = u32::from(e.mem.u8(DIRECT3D_IS_EX) == 0);
                            let slot_value = at(e, 0x30);
                            let (index_buffer, slot_value) = e.with_stack(4, |e, slot| {
                                let s = slot.addr();
                                e.mem.set_u32(s, slot_value);
                                let manager = e.get(this, NiDX9Renderer::pIBManager);
                                let made = e
                                    .call(
                                        INDEX_BUFFER_UPDATE,
                                        &args![
                                            manager,
                                            list,
                                            first_count,
                                            second_count,
                                            old,
                                            s,
                                            not_ex,
                                            dynamic
                                        ],
                                    )
                                    .u32();
                                (made, e.mem.u32(s))
                            });
                            e.mem.set_u32(data.wrapping_add(0x34), index_buffer);
                            e.mem.set_u32(data.wrapping_add(0x2c), first_count);
                            e.mem.set_u32(data.wrapping_add(0x30), slot_value);
                        }
                        e.mem.set_u32(record.wrapping_add(0x20), done);
                        done = record;
                        record = next;
                        if record == 0 {
                            break;
                        }
                    }
                    let group = e.get(this, NiDX9Renderer::pVBManager);
                    let buffer = e.mem.u32(stream.wrapping_add(8));
                    typed_call!(
                        crate::draw::FAMILY,
                        0x00e8_c0d0,
                        crate::draw::packing::unlock_vertices(e, Ptr::new(group), buffer)
                    );
                }
            }
        }
        item = next_item;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, Ptr::new(map))
    );
    let mut record = done;
    while record != 0 {
        let object = e.mem.u32(record);
        let next = e.mem.u32(record.wrapping_add(0x20));
        let flags = e.mem.u16(object.wrapping_add(0xe));
        if flags & 0x7000 == 0x4000 && e.mem.u32(record.wrapping_add(0x1c)) == 0 {
            e.mem.set_u16(object.wrapping_add(0xe), flags & 0xf000);
            let skin = e.mem.u32(record.wrapping_add(4));
            let partition = e.mem.u32(record.wrapping_add(8));
            typed_call!(
                FAMILY,
                0x00e6_fa90,
                release_packed_geometry_arrays(
                    e,
                    this.cast(),
                    Ptr::new(object),
                    Ptr::new(skin),
                    partition
                )
            );
        }
        ni_free_sized(e, record, PREPACK_RECORD_SIZE);
        record = next;
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![second_lock]);
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![first_lock]);
}

// Typed from 00e744b0
pub fn render_geometry_now(e: &mut Engine, this: Ptr<NiDX9Renderer>, geometry: Ptr) {
    if e.get(this, NiDX9Renderer::bSkipFrame) != 0 {
        return;
    }
    let g = geometry.addr();
    let data = e.mem.u32(g.wrapping_add(0xb8));
    if e.vcall(data, 0x90, &args![]).u16() == 0 {
        return;
    }
    let skin = e.mem.u32(g.wrapping_add(0xbc));
    e.with_stack(0x44, |e, frame| {
        let bound = frame.addr();
        let transform = bound + 0x10;
        for i in 0..13u32 {
            let word = e.mem.u32(g.wrapping_add(0x68 + 4 * i));
            e.mem.set_u32(transform + 4 * i, word);
        }
        let source = geometry_bound(e, g);
        for i in 0..4u32 {
            let word = e.mem.u32(source.wrapping_add(4 * i));
            e.mem.set_u32(bound + 4 * i, word);
        }
        let skinned = u8::from(call_is_skinned(e, this, geometry, 0));
        // Exe writes `al` into the low byte of `geometry`'s stack slot and pushes the full word.
        let skinned_word = (g & 0xffff_ff00) | u32::from(skinned);
        let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
        let group = e.get(this, NiDX9Renderer::pGeometryGroup);
        typed_call!(
            FAMILY,
            0x00e8_8dc0,
            super::state::add_object_to_group(
                e,
                manager,
                group,
                Ptr::new(data),
                Ptr::new(skin),
                crate::word_as(skinned_word),
                0u32,
                0u32
            );
            words manager, group, data, skin, skinned_word, 0u32, 0u32
        );
        if skinned != 0 {
            typed_call!(
                FAMILY,
                0x00e7_18a0,
                render_skinned_partitions(
                    e,
                    this,
                    geometry,
                    data,
                    skin,
                    Ptr::new(transform),
                    Ptr::new(bound)
                )
            );
            return;
        }
        let pass = e.mem.u32(data.wrapping_add(0x34));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_15a0,
            crate::shader::d3d_renderer_lifecycle::render_geometry_passes(
                e,
                crate::word_as(this),
                crate::word_as(geometry),
                crate::word_as(data),
                crate::word_as(skin),
                crate::word_as(transform),
                crate::word_as(bound),
                crate::word_as(pass)
            )
        );
    });
}

// Typed from 00e74a40
/// `NiXenonRenderer::AddToBatch`.
pub fn add_to_batch(e: &mut Engine, this: Ptr<NiDX9Renderer>, geometry: Ptr) {
    let t = this.addr();
    let g = geometry.addr();
    let data = e.mem.u32(g.wrapping_add(0xb8));
    let skin = e.mem.u32(g.wrapping_add(0xbc));
    let batch_shader_slot = t.wrapping_add(NiDX9Renderer::unknown_630.off);
    if e.mem.u32(batch_shader_slot) == 0 {
        let shader = e.mem.u32(g.wrapping_add(0xc0));
        assign_pointer(e, batch_shader_slot, shader);
        if e.mem.u32(batch_shader_slot) == 0 {
            let name = e.mem.u32(g.wrapping_add(8));
            report_message_with(e, NO_BATCH_SHADER_REPORT, name);
            return;
        }
    }
    if e.vcall(data, 0x90, &args![]).u16() == 0 {
        return;
    }
    let shader = e.mem.u32(batch_shader_slot);
    let skinned = call_is_skinned(e, this, geometry, shader);
    let manager = e.get(this, NiDX9Renderer::pGeometryGroupManager);
    let group = e.get(this, NiDX9Renderer::pGeometryGroup);
    call_add_object_to_group(e, manager, group, data, skin, u8::from(skinned), 0, 0);
    if skinned {
        let partition = e.mem.u32(skin.wrapping_add(0xc));
        let mut element = e.mem.u32(partition.wrapping_add(0xc));
        let count = e.mem.u32(partition.wrapping_add(8));
        for _ in 0..count {
            let node = acquire_batch_node(e);
            e.mem.set_u32(node, g);
            e.mem.set_u32(node.wrapping_add(4), element);
            let stream = e.mem.u32(element.wrapping_add(0x28));
            e.mem.set_u32(node.wrapping_add(8), stream);
            e.mem.set_u32(node.wrapping_add(0xc), 0);
            append_batch_node(e, this, node);
            element = element.wrapping_add(0x2c);
        }
        return;
    }
    let node = acquire_batch_node(e);
    e.mem.set_u32(node, g);
    e.mem.set_u32(node.wrapping_add(4), 0);
    let stream = e.mem.u32(data.wrapping_add(0x34));
    e.mem.set_u32(node.wrapping_add(8), stream);
    e.mem.set_u32(node.wrapping_add(0xc), 0);
    append_batch_node(e, this, node);
}

// Typed from 00e752b0
/// `NiXenonRenderer::RegisterD3DShader`.
pub fn register_d3d_shader(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) {
    let count_addr = this
        .addr()
        .wrapping_add(NiDX9Renderer::kShaderListCount.off);
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(count_addr))
    )
    .addr();
    e.mem.set_u32(node.wrapping_add(8), shader);
    e.mem.set_u32(node.wrapping_add(4), 0);
    let head = e.get(this, NiDX9Renderer::kShaderListHead);
    e.mem.set_u32(node, head);
    let head = e.get(this, NiDX9Renderer::kShaderListHead);
    if head != 0 {
        e.mem.set_u32(head.wrapping_add(4), node);
        let n = e.get(this, NiDX9Renderer::kShaderListCount).wrapping_add(1);
        e.set(this, NiDX9Renderer::kShaderListCount, n);
        e.set(this, NiDX9Renderer::kShaderListHead, node);
        return;
    }
    let n = e.get(this, NiDX9Renderer::kShaderListCount).wrapping_add(1);
    e.set(this, NiDX9Renderer::kShaderListCount, n);
    e.set(this, NiDX9Renderer::kShaderListTail, node);
    e.set(this, NiDX9Renderer::kShaderListHead, node);
}

// Typed from 00e75310
pub fn unregister_d3d_shader(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) {
    detach_d3d_shader(e, this, shader);
}

// Typed from 00e75340
pub fn purge_and_unregister_d3d_shader(e: &mut Engine, this: Ptr<NiDX9Renderer>, shader: u32) {
    e.vcall(shader, 0xcc, &args![]);
    detach_d3d_shader(e, this, shader);
}

// Typed from 00e75380
/// `NiXenonRenderer::PurgeAllD3DShaders`.
pub fn purge_all_d3d_shaders(e: &mut Engine, this: Ptr<NiDX9Renderer>) {
    let list = this.addr().wrapping_add(NiDX9Renderer::kShaderListHead.off);
    while e.get(this, NiDX9Renderer::kShaderListCount) != 0 {
        let head = e.mem.u32(list);
        let shader = e.mem.u32(head.wrapping_add(8));
        e.vcall(shader, 0xcc, &args![]);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_18d0,
            crate::shader::d3d_shader_interface::set_d3d_renderer(
                e,
                crate::word_as(shader),
                crate::word_as(0u32)
            )
        );
        let head = e.mem.u32(list);
        let mut node = head;
        let mut found = 0;
        while node != 0 {
            let next = e.mem.u32(node);
            if e.mem.u32(node.wrapping_add(8)) == shader {
                found = node;
                break;
            }
            node = next;
        }
        if found == 0 {
            continue;
        }
        if found == head {
            let next = e.mem.u32(head);
            e.mem.set_u32(list, next);
            if next != 0 {
                e.mem.set_u32(next.wrapping_add(4), 0);
            } else {
                e.mem.set_u32(list.wrapping_add(4), 0);
            }
            free_shader_list_node(e, head);
        } else if found == e.mem.u32(list.wrapping_add(4)) {
            typed_call!(
                crate::scene_node::FAMILY,
                0x00e7_d5b0,
                crate::scene_node::pointer_list::remove_tail(e, Ptr::new(list))
            );
            continue;
        } else {
            let previous = e.mem.u32(found.wrapping_add(4));
            let next = e.mem.u32(found);
            if previous != 0 {
                e.mem.set_u32(previous, next);
            }
            if next != 0 {
                e.mem.set_u32(next.wrapping_add(4), previous);
            }
            free_shader_list_node(e, found);
        }
        let count = e.mem.u32(list.wrapping_add(8)).wrapping_sub(1);
        e.mem.set_u32(list.wrapping_add(8), count);
    }
}

// Typed from 00e757b0
pub fn renderer_rtti(_e: &mut Engine, _this: Ptr<NiDX9Renderer>) -> u32 {
    RTTI_NI_DX9_RENDERER
}

// Typed from 00e757c0
pub fn is_widescreen_aspect(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u8 {
    e.mem.u8(this.addr().wrapping_add(WIDESCREEN_FLAG_OFFSET))
}

// Typed from 00e757d0
pub fn renderer_flags(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    e.get(this, NiDX9Renderer::uiRendFlags)
}

// Typed from 00e757e0
pub fn render_state_cull_side(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, 0x4c, &args![]).u32()
}

// Typed from 00e757f0
pub fn render_state_set_slot_50(e: &mut Engine, this: Ptr<NiDX9Renderer>, word: u32) -> bool {
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, 0x50, &args![word]);
    true
}

// Typed from 00e75810
pub fn current_render_target_group(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    e.get(this, NiDX9Renderer::pCurrentRenderTargetGroup)
}

// Typed from 00e75820
pub fn set_depth_clear(e: &mut Engine, this: Ptr<NiDX9Renderer>, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(NiDX9Renderer::fZClear.off),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00e75830
pub fn depth_clear(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> f64 {
    x87_load32(
        e.mem
            .u32(this.addr().wrapping_add(NiDX9Renderer::fZClear.off)),
    )
}

// Typed from 00e75840
pub fn set_background_color_rgb(e: &mut Engine, this: Ptr<NiDX9Renderer>, color: Ptr) {
    let c = color.addr();
    let scale = x87_load64(e.mem.u64(SCALE_TO_BYTE));
    let red = x87_mul(x87_load32(e.mem.u32(c)), scale);
    let mut packed = (channel_byte(red) | 0xffff_ff00) << 8;
    let green = x87_mul(x87_load32(e.mem.u32(c.wrapping_add(4))), scale);
    packed = (packed | channel_byte(green)) << 8;
    let blue = x87_mul(scale, x87_m32(e.mem.u32(c.wrapping_add(8))));
    packed |= channel_byte(blue);
    e.set(this, NiDX9Renderer::uiBackgroundColor, packed);
}

// Typed from 00e758f0
pub fn set_background_color_rgba(e: &mut Engine, this: Ptr<NiDX9Renderer>, color: Ptr) {
    let c = color.addr();
    let scale = x87_load64(e.mem.u64(SCALE_TO_BYTE));
    let alpha = x87_mul(x87_load32(e.mem.u32(c.wrapping_add(0xc))), scale);
    let mut packed = channel_byte(alpha) << 8;
    let red = x87_mul(x87_load32(e.mem.u32(c)), scale);
    packed = (packed | channel_byte(red)) << 8;
    let green = x87_mul(x87_load32(e.mem.u32(c.wrapping_add(4))), scale);
    packed = (packed | channel_byte(green)) << 8;
    let blue = x87_mul(scale, x87_m32(e.mem.u32(c.wrapping_add(8))));
    packed |= channel_byte(blue);
    e.set(this, NiDX9Renderer::uiBackgroundColor, packed);
}

// Typed from 00e759c0
pub fn get_background_color_rgba(e: &mut Engine, this: Ptr<NiDX9Renderer>, color: Ptr) {
    let t = this.addr();
    let c = color.addr();
    let scale = x87_load64(e.mem.u64(SCALE_FROM_BYTE));
    let bg = NiDX9Renderer::uiBackgroundColor.off;
    let alpha = f64::from(e.mem.u8(t + bg + 3));
    e.mem
        .set_u32(c.wrapping_add(0xc), x87_store32(x87_mul(alpha, scale)));
    let red = f64::from(e.mem.u8(t + bg + 2));
    e.mem.set_u32(c, x87_store32(x87_mul(red, scale)));
    let green = f64::from(e.mem.u8(t + bg + 1));
    e.mem
        .set_u32(c.wrapping_add(4), x87_store32(x87_mul(green, scale)));
    let blue = f64::from(e.mem.u8(t + bg));
    e.mem
        .set_u32(c.wrapping_add(8), x87_store32(x87_mul(scale, blue)));
}

// Typed from 00e75a20
pub fn set_stencil_clear(e: &mut Engine, this: Ptr<NiDX9Renderer>, word: u32) {
    e.set(this, NiDX9Renderer::uiStencilClear, word);
}

// Typed from 00e75a30
pub fn stencil_clear(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> u32 {
    e.get(this, NiDX9Renderer::uiStencilClear)
}

// Typed from 00e75a40
pub fn render_state_get_float_38(e: &mut Engine, this: Ptr<NiDX9Renderer>) -> f64 {
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, 0x38, &args![]).f64()
}

// Typed from 00e75a50
pub fn render_state_set_float_40(e: &mut Engine, this: Ptr<NiDX9Renderer>, value: f32) -> u32 {
    let state = e.get(this, NiDX9Renderer::m_pkRenderState).addr();
    e.vcall(state, 0x40, &args![x87_quiet_bits(value.to_bits())])
        .u32()
}

// Typed from 00e762f0
pub fn renderer_delete(e: &mut Engine, this: Ptr<NiDX9Renderer>, flags: u32) -> Ptr<NiDX9Renderer> {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_5a70,
        crate::shader::d3d_renderer_lifecycle::renderer_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        ni_free_sized(e, this.addr(), RENDERER_SIZE);
    }
    this
}

// Typed from 00e7a9a0
/// `NiXenonRenderer::GetD3DFormatString`.
pub fn get_d3d_format_string(_e: &mut Engine, format: i32) -> u32 {
    if format > 0x3154_454d {
        return match i32_bits(format) {
            0x3154_5844 => 0x010e_e908,
            0x3254_5844 => 0x010e_e914,
            0x3354_5844 => 0x010e_e8f0,
            0x3454_5844 => 0x010e_e8e4,
            0x3554_5844 => 0x010e_e8c4,
            0x3259_5559 => 0x010e_e8fc,
            0x4247_5247 => 0x010e_e8d0,
            0x4742_4752 => 0x010e_e8b0,
            0x5956_5955 => 0x010e_e8a4,
            _ => UNKNOWN_FORMAT_STRING,
        };
    }
    if format == 0x3154_454d {
        return 0x010e_e920;
    }
    match i32_bits(format) {
        0x14 => 0x010e_ec38,
        0x15 => 0x010e_ec28,
        0x16 => 0x010e_ec18,
        0x17 => 0x010e_ec08,
        0x18 => 0x010e_ebf8,
        0x19 => 0x010e_ebe8,
        0x1a => 0x010e_ebd8,
        0x1b => 0x010e_ebc8,
        0x1c => 0x010e_ebbc,
        0x1d => 0x010e_ebac,
        0x1e => 0x010e_eb9c,
        0x1f => 0x010e_eb88,
        0x20 => 0x010e_eb78,
        0x21 => 0x010e_eb68,
        0x22 => 0x010e_eb58,
        0x23 => 0x010e_eb44,
        0x24 => 0x010e_eb30,
        0x28 => 0x010e_eb24,
        0x29 => 0x010e_eb18,
        0x32 => 0x010e_eb0c,
        0x33 => 0x010e_eb00,
        0x34 => 0x010e_eaf4,
        0x3c => 0x010e_eae8,
        0x3d => 0x010e_ead8,
        0x3e => 0x010e_eac8,
        0x3f => 0x010e_eab8,
        0x40 => 0x010e_eaa8,
        0x43 => 0x010e_ea94,
        0x46 => 0x010e_ea80,
        0x47 => 0x010e_ea74,
        0x49 => 0x010e_ea64,
        0x4b => 0x010e_ea54,
        0x4d => 0x010e_ea44,
        0x4f => 0x010e_ea34,
        0x50 => 0x010e_ea28,
        0x51 => 0x010e_e9f4,
        0x52 => 0x010e_ea10,
        0x53 => 0x010e_ea00,
        0x64 => 0x010e_e9e0,
        0x65 => 0x010e_e9d0,
        0x66 => 0x010e_e9c0,
        0x6e => 0x010e_e9ac,
        0x6f => 0x010e_e9a0,
        0x70 => 0x010e_e990,
        0x71 => 0x010e_e978,
        0x72 => 0x010e_e96c,
        0x73 => 0x010e_e95c,
        0x74 => 0x010e_e944,
        0x75 => 0x010e_e934,
        _ => UNKNOWN_FORMAT_STRING,
    }
}

// Typed from 00e7aed0
pub fn find_device_framebuffer_format(e: &mut Engine, this: Ptr, flag: u8, format: u32) -> u32 {
    let mut node = e.mem.u32(this.addr().wrapping_add(0x134));
    let byte = if flag != 0 { 4 } else { 5 };
    while node != 0 {
        let data = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        if data != 0 && e.mem.u8(data.wrapping_add(byte)) != 0 {
            let word = e.mem.u32(data);
            if engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_acb0, crate::shader::d3d_system_desc::d3d_format_bit_size(e, crate::word_as(word)); registers word).u32() == format {
                let word = e.mem.u32(data);
                return typed_call!(
                    FAMILY,
                    0x00e6_9d00,
                    core_dx9::d3d_format_to_framebuffer_index(e, word)
                );
            }
        }
    }
    0
}

// Typed from 00e7b190
pub fn match_adapter_fullscreen_mode(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    word: Ptr,
) -> u32 {
    let t = this.addr();
    let mut found = 0u32;
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(t.wrapping_add(0x45a))) {
        let entries = e.mem.u32(t.wrapping_add(0x454));
        let entry = e.mem.u32(entries.wrapping_add(4 * i));
        if entry != 0
            && e.mem.u32(entry.wrapping_add(0xc)) == first
            && e.mem.u32(entry) == second
            && e.mem.u32(entry.wrapping_add(4)) == third
        {
            found = entry;
            let old = e.mem.u32(word.addr());
            let merged = engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_af60, crate::shader::d3d_system_desc::mode_desc_closest_refresh_rate(e, crate::word_as(entry), crate::word_as(old)); registers entry, old).u32();
            e.mem.set_u32(word.addr(), merged);
        }
        i += 1;
    }
    found
}

// Typed from 00e7bc90
pub fn construct_adapter_info(e: &mut Engine, this: Ptr, direct3d: u32, value: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 0x12, 1);
    e.mem.set_u16(t + 0xe, 0);
    e.mem.set_u16(t + 0xc, 0);
    e.mem.set_u16(t + 0x10, 0);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 4, ADAPTER_INFO_VTABLE);
    e.mem.set_u32(t, 0);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_bbf0,
        crate::shader::d3d_system_desc::system_desc_enumerate_adapters(
            e,
            crate::word_as(this),
            crate::word_as(direct3d),
            crate::word_as(value)
        )
    );
    this
}
