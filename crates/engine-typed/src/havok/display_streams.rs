//! Display handlers, object requests and binary stream adapters.
use engine_core::prelude::*;

engine_core::layout! {
    pub struct HkDebugDisplay: 0x18 {
        0x08 handlers: Ptr,
        0x0c handler_count: i32,
        0x14 lock: Ptr,
    }
}
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_ENDIAN: u32 = 0x1e5;
const READ_SLOT: u32 = 8;
const WRITE_SLOT: u32 = 0xc;
const ARCHIVE_WRITER: u32 = 8;
const ARCHIVE_SWAPS: u32 = 0xc;
const WRITER_SEND: u32 = 0x10;
const REQUEST_BYTES: u32 = 0x1c;
const REQUEST_CHILDREN: u32 = 4;
const REQUEST_KIND: u32 = 8;
const REQUEST_VALUE: u32 = 0xc;
const REQUEST_EXTRA: u32 = 0x10;
const HOLDER: u32 = 0x1c;
const HOLDER_TARGET: u32 = 0x38;
const SCENE_NODE: u32 = 0xc;
const OBJECT_FLAGS: u32 = 0x30;
const NODE_CHILDREN: u32 = 0xa0;
const NODE_COUNT: u32 = 0xa6;
const WORD: u32 = 4;
const BLOCK: i32 = 0x200;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const FORMAT_BUFFER_SIZE: u32 = 0x2728;
const FORMAT_FLOAT: u32 = 0x0109_4cf0;
const FORMAT_INT: u32 = 0x010a_5824;
const FORMAT_INT64: u32 = 0x010c_9320;
const FORMAT_SIGNED: u32 = 0x0102_0774;
const FORMAT_UINT64: u32 = 0x010c_9328;
const FORMAT_UNSIGNED: u32 = 0x010c_1a98;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
const SLOT_DISPLAY_3D_TEXT: u32 = 0x30;
const SLOT_DISPLAY_GEOMETRY: u32 = 0x38;
const SLOT_DISPLAY_GEOMETRY_WITH_TAG: u32 = 0x3c;
const SLOT_DISPLAY_LINE: u32 = 0x24;
const SLOT_DISPLAY_POINT: u32 = 0x20;
const SLOT_DISPLAY_TEXT: u32 = 0x2c;
const SLOT_DISPLAY_TRIANGLE: u32 = 0x28;
const SLOT_REMOVE_GEOMETRY: u32 = 0x14;
const SLOT_SET_GEOMETRY_COLOR: u32 = 0xc;
const SLOT_UPDATE_BEHAVIOR: u32 = 0x1c;
const SLOT_UPDATE_CAMERA: u32 = 0x18;
const SLOT_UPDATE_GEOMETRY: u32 = 0x10;
const SNPRINTF: u32 = 0x00cb_0f60;
const TAIL_MASK: i32 = 0x8000_01ff_u32 as i32;

fn send_object_request(
    e: &mut Engine,
    object: Ptr,
    skip_check: u8,
    kind: u32,
    flag: u8,
    word_c: u32,
    word_10: u32,
) -> Option<u32> {
    if object.is_null() {
        return None;
    }
    if skip_check == 0 && !object_is_registered(e, object) {
        return None;
    }
    Some(e.with_stack(REQUEST_BYTES, |e, request| {
        let base = request.addr();
        e.mem.set_u32(base, 0);
        e.mem.set_u8(base + REQUEST_CHILDREN, flag);
        e.mem.set_u32(base + REQUEST_KIND, kind);
        e.mem.set_u32(base + REQUEST_VALUE, word_c);
        e.mem.set_u32(base + REQUEST_EXTRA, word_10);
        let callback = e.mem.u32(REQUEST_CALLBACK_TABLE + kind * WORD);
        if callback != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_8900,
                crate::havok::display_streams::visit_request_targets(e, object, request, callback)
            );
        }
        e.mem.u32(base + REQUEST_VALUE)
    }))
}

pub(super) fn object_is_registered(e: &mut Engine, object: Ptr) -> bool {
    let record = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00c4_3490,
        crate::nimain::flags::lookup(e, object)
    )
    .addr();
    record != 0 && e.mem.u32(record + 0xc) & 2 != 0
}

fn forward_to_handlers(e: &mut Engine, this: Ptr<HkDebugDisplay>, slot: u32, words: &[u32]) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let mut index = 0i32;
    while e.get(this, HkDebugDisplay::handler_count) > index {
        let handlers = e.get(this, HkDebugDisplay::handlers).addr();
        let handler = e
            .mem
            .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(handler, slot, words);
        index = index.wrapping_add(1);
    }
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}

fn format_and_write(e: &mut Engine, this: Ptr, format: u32, words: &[u32]) -> Ptr {
    e.with_stack(FORMAT_BUFFER_SIZE, |e, buffer| {
        let mut arguments = vec![buffer.addr(), FORMAT_BUFFER_SIZE, format];
        arguments.extend_from_slice(words);
        e.call(SNPRINTF, &arguments);
        let writer = e.mem.u32(this.addr() + ARCHIVE_WRITER);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0080,
            crate::havok::methods::hkostream_query_string_length(
                e,
                crate::word_as(Ptr::<()>::new(writer)),
                crate::word_as(buffer)
            )
        );
    });
    this
}

fn write_one(e: &mut Engine, this: Ptr, value: u64, size: i32) {
    e.with_stack(8, |e, slot| {
        e.mem.set_u64(slot.addr(), value);
        typed_call!(
            crate::havok::FAMILY,
            0x00d6_0600,
            crate::havok::display_streams::hk_oarchive_write_array_generic(e, this, slot, size, 1)
        );
    });
}

fn swap_elements(e: &mut Engine, buffer: u32, size: i32, count: i32) {
    if !matches!(size, 2 | 4 | 8) {
        return;
    }
    let size = size as u32;
    for element in 0..count.max(0) as u32 {
        let base = buffer + element * size;
        for lane in 0..size / 2 {
            let low = e.mem.u8(base + lane);
            let high = e.mem.u8(base + size - 1 - lane);
            e.mem.set_u8(base + lane, high);
            e.mem.set_u8(base + size - 1 - lane, low);
        }
    }
}

// Typed from 00c68900
pub fn visit_request_targets(e: &mut Engine, object: Ptr, request: Ptr, callback: u32) {
    if object.is_null() {
        return;
    }
    let holder = e.mem.u32(object.addr() + HOLDER);
    let found = if holder != 0 {
        e.vcall(holder, HOLDER_TARGET, &[]).u32()
    } else {
        0
    };
    if e.mem.u32(request.addr() + REQUEST_KIND) == 0 {
        let flags = e.mem.u32(object.addr() + OBJECT_FLAGS);
        e.mem
            .set_u32(object.addr() + OBJECT_FLAGS, (flags & !0x10) | 6);
    }
    if found != 0 {
        e.call(callback, &args![found, request]);
    }
    if e.mem.u8(request.addr() + REQUEST_CHILDREN) != 0 {
        let node = e.vcall(object.addr(), SCENE_NODE, &[]).u32();
        if node != 0 {
            let mut index = 0;
            while index < e.mem.u16(node + NODE_COUNT) as u32 {
                let children = e.mem.u32(node + NODE_CHILDREN);
                let child = e.mem.u32(children + index * WORD);
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8900,
                    crate::havok::display_streams::visit_request_targets(
                        e,
                        Ptr::new(child),
                        request,
                        callback
                    )
                );
                index += 1;
            }
        }
    }
}

// Typed from 00c69ee0
pub fn bhk_world_remove_objects(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> u8 {
    match send_object_request(e, object, skip_check, 1, flag, 0, 0) {
        Some(_) => skip_check,
        None => 0,
    }
}

// Typed from 00c69f50
pub fn bhk_world_update_position(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 2, flag, 0, 0).is_some()
}

// Typed from 00c69fc0
pub fn bhk_world_adjust_force_add_count(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xd, flag, (value != 0) as u32, 0).is_some()
}

// Typed from 00c6a040
pub fn set_request_byte(e: &mut Engine, object: Ptr, value: u8, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 3, flag, value as u32, 0).is_some()
}

// Typed from 00c6a0b0
pub fn set_secondary_byte(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xe, flag, value as u32, 0).is_some()
}

// Typed from 00c6a120
pub fn set_primary_float(
    e: &mut Engine,
    object: Ptr,
    value: f32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(
        e,
        object,
        skip_check,
        0xf,
        flag,
        x87_quiet_bits(value.to_bits()),
        0,
    )
    .is_some()
}

// Typed from 00c6a190
pub fn set_secondary_float(
    e: &mut Engine,
    object: Ptr,
    value: f32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(
        e,
        object,
        skip_check,
        0x10,
        flag,
        x87_quiet_bits(value.to_bits()),
        0,
    )
    .is_some()
}

// Typed from 00c6a200
pub fn bhk_world_set_disabled(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0x11, flag, value as u32, 0).is_some()
}

// Typed from 00c6a270
pub fn bhk_world_activate(
    e: &mut Engine,
    object: Ptr,
    value: u8,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 0xc, flag, value as u32, 0).is_some()
}

// Typed from 00c6a2e0
pub fn bhk_world_kill_havok(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 4, flag, 0, 0).is_some()
}

// Typed from 00c6a350
pub fn bhk_world_set_motion(
    e: &mut Engine,
    object: Ptr,
    motion: u32,
    flag: u8,
    skip_check: u8,
    extra: u8,
) -> bool {
    send_object_request(e, object, skip_check, 5, flag, motion, extra as u32).is_some()
}

// Typed from 00c6a3d0
pub fn set_request_word(e: &mut Engine, object: Ptr, value: u32, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 7, flag, value, 0).is_some()
}

// Typed from 00c6a440
pub fn query_request_state(e: &mut Engine, object: Ptr, flag: u8, skip_check: u8) -> bool {
    send_object_request(e, object, skip_check, 8, flag, 0, 0).is_some_and(|word| word != 0)
}

// Typed from 00c6a4c0
pub fn send_word_pair(
    e: &mut Engine,
    object: Ptr,
    first: u32,
    second: u32,
    flag: u8,
    skip_check: u8,
) -> bool {
    send_object_request(e, object, skip_check, 9, flag, second, first).is_some()
}

// Typed from 00c984a0
pub fn hk_debug_display_set_geometry_color(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
) {
    forward_to_handlers(e, this, SLOT_SET_GEOMETRY_COLOR, &[a, b, c]);
}

// Typed from 00c984f0
pub fn hk_debug_display_update_geometry(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
) {
    forward_to_handlers(e, this, SLOT_UPDATE_GEOMETRY, &[a, b, c]);
}

// Typed from 00c98540
pub fn hk_debug_display_remove_geometry(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
) {
    forward_to_handlers(e, this, SLOT_REMOVE_GEOMETRY, &[a, b, c]);
}

// Typed from 00c98590
#[allow(clippy::too_many_arguments)]
pub fn hk_debug_display_update_camera(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
) {
    let words = [
        a,
        b,
        c,
        x87_quiet_bits(d),
        x87_quiet_bits(f),
        x87_quiet_bits(g),
        h,
    ];
    forward_to_handlers(e, this, SLOT_UPDATE_CAMERA, &words);
}

// Typed from 00c98600
#[allow(clippy::too_many_arguments)]
pub fn hk_debug_display_update_behavior(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
    i: u32,
) {
    forward_to_handlers(e, this, SLOT_UPDATE_BEHAVIOR, &[a, b, c, d, f, g, h, i]);
}

// Typed from 00c98670
pub fn hk_debug_display_display_point(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_POINT, &[a, b, c, d]);
}

// Typed from 00c986c0
pub fn hk_debug_display_display_line(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_LINE, &[a, b, c, d, f]);
}

// Typed from 00c98720
#[allow(clippy::too_many_arguments)]
pub fn hk_debug_display_display_triangle(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_TRIANGLE, &[a, b, c, d, f, g]);
}

// Typed from 00c990b0
pub fn hk_debug_display_display_text(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_TEXT, &[a, b, c, d]);
}

// Typed from 00c99100
pub fn hk_debug_display_display_3d_text(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_3D_TEXT, &[a, b, c, d, f]);
}

// Typed from 00c99160
pub fn hk_debug_display_display_geometry_with_tag(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_GEOMETRY_WITH_TAG, &[a, b, c, d, f]);
}

// Typed from 00c991c0
pub fn hk_debug_display_display_geometry(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    forward_to_handlers(e, this, SLOT_DISPLAY_GEOMETRY, &[a, b, c, d]);
}

// Typed from 00ca5940
pub fn bhk_extended_mesh_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.with_stack(8, |e, locals| {
        let cinfo = e.vcall(this.addr(), 0xb4, &args![locals.addr() + 3]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_4d00,
            crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(
                e,
                crate::word_as(this),
                crate::word_as(stream)
            )
        );
        let reader = e.mem.u32(stream + STREAM_INPUT);
        super::bshavok::stream_transfer(e, reader, READ_SLOT, cinfo + 8, 4, Some(4), 1);
        let reader = e.mem.u32(stream + STREAM_INPUT);
        super::bshavok::stream_transfer(e, reader, READ_SLOT, cinfo + 0x10, 0x10, Some(4), 1);
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(stream))
    );
}

// Typed from 00ca9ce0
pub fn hk_malleable_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    let loaded = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_4af0,
        crate::havok::constraint_manager::bhk_constraint_manager_load_binary(
            e,
            crate::word_as(stream)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_9b40,
        crate::havok::world_shapes::ahkp_malleable_constraint_data_set_child(
            e,
            crate::word_as(data),
            crate::word_as(loaded)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(data + 0x10),
            crate::word_as(data)
        )
    );
    e.call(REMOVE_REFERENCE, &args![loaded]);
    let io = e.mem.u32(stream + STREAM_INPUT);
    super::bshavok::stream_transfer(e, io, READ_SLOT, data + 0x1c, 4, Some(4), 1);
}

// Typed from 00ca9d50
pub fn hk_malleable_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    let wrapped = e.mem.u32(data + 0xc);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cf_4bc0,
        crate::dispatch::object_callbacks::save_binary_update_constraint_manager_get_info(
            e,
            crate::word_as(stream),
            crate::word_as(wrapped)
        )
    );
    let io = e.mem.u32(stream + STREAM_OUTPUT);
    super::bshavok::stream_transfer(e, io, WRITE_SLOT, data + 0x1c, 4, Some(4), 1);
}

// Typed from 00caa840
pub fn save_limited_hinge(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x40), (0x60, 0x40), (0xc4, 4), (0xc8, 4), (0xbc, 4)] {
        let io = e.mem.u32(stream + STREAM_OUTPUT);
        super::bshavok::stream_transfer(e, io, WRITE_SLOT, data + offset, size, Some(size), 1);
    }
    let motor = e.mem.u32(data + 0xb0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a4b0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_motor(
            e,
            crate::word_as(motor),
            crate::word_as(stream)
        )
    );
    if e.mem.u32(data + 0xb0) != 0 {
        let io = e.mem.u32(stream + STREAM_OUTPUT);
        super::bshavok::stream_transfer(e, io, WRITE_SLOT, data + 0xa2, 1, Some(1), 1);
    }
}

// Typed from 00cbda30
pub fn hk_hinge_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for frame in [data + 0x20, data + 0x60] {
        let reader = e.mem.u32(stream + STREAM_INPUT);
        super::bshavok::stream_transfer(e, reader, READ_SLOT, frame, 0x40, None, 0);
    }
    if e.mem.u8(stream + STREAM_ENDIAN) != 1 {
        for frame in [data + 0x20, data + 0x60] {
            for offset in [0x30, 0x34, 0x38, 0x3c] {
                let word = e.mem.u32(frame + offset);
                e.mem.set_u32(frame + offset, word.swap_bytes());
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_cdb0,
                crate::havok::world_shapes::bhkrigidbody_initialize_count(e, crate::word_as(frame))
            );
        }
    }
}

// Typed from 00cbdf10
pub fn hk_hinge_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for frame in [data + 0x20, data + 0x60] {
        let writer = e.mem.u32(stream + STREAM_OUTPUT);
        super::bshavok::stream_transfer(e, writer, WRITE_SLOT, frame, 0x40, Some(0x40), 1);
    }
}

// Typed from 00cc0120
pub fn insert_integer(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    format_and_write(e, this, FORMAT_INT, &[value])
}

// Typed from 00cc01e0
pub fn insert_short(e: &mut Engine, this: Ptr, value: i16) -> Ptr {
    format_and_write(e, this, FORMAT_SIGNED, &[i32::from(value) as u32])
}

// Typed from 00cc0230
pub fn insert_unsigned_short(e: &mut Engine, this: Ptr, value: u16) -> Ptr {
    format_and_write(e, this, FORMAT_UNSIGNED, &[u32::from(value)])
}

// Typed from 00cc0280
pub fn insert_signed_word(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    format_and_write(e, this, FORMAT_SIGNED, &[value])
}

// Typed from 00cc02d0
pub fn insert_unsigned_word(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    format_and_write(e, this, FORMAT_UNSIGNED, &[value])
}

// Typed from 00cc0320
pub fn insert_float(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    let (low, high) = crate::crt::words(x87_load32(value).to_bits());
    format_and_write(e, this, FORMAT_FLOAT, &[low, high])
}

// Typed from 00cc0370
pub fn insert_long_long(e: &mut Engine, this: Ptr, value: u64) -> Ptr {
    let (low, high) = crate::crt::words(value);
    format_and_write(e, this, FORMAT_INT64, &[low, high])
}

// Typed from 00cc03c0
pub fn insert_unsigned_long_long(e: &mut Engine, this: Ptr, value: u64) -> Ptr {
    let (low, high) = crate::crt::words(value);
    format_and_write(e, this, FORMAT_UINT64, &[low, high])
}

// Typed from 00cc1ad0
pub fn bhk_extra_data_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2c0,
        crate::nimain::extra_data::save_binary(e, this, crate::word_as(stream))
    );
    let count = e.mem.u32(this.addr() + 0x1c);
    let writer = e.mem.u32(stream + STREAM_OUTPUT);
    e.with_stack(4, |e, buffer| {
        e.mem.set_u32(buffer.addr(), count);
        super::bshavok::stream_transfer(e, writer, WRITE_SLOT, buffer.addr(), 4, Some(4), 1);
    });
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        if object != 0 {
            e.vcall(stream, 0x30, &args![object]);
        }
        index += 1;
    }
}

// Typed from 00cc5d40
pub fn hk_stiff_spring_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x10), (0x30, 0x10), (0x44, 4)] {
        let io = e.mem.u32(stream + STREAM_INPUT);
        super::bshavok::stream_transfer(e, io, READ_SLOT, data + offset, size, Some(size), 1);
    }
}

// Typed from 00cc5dd0
pub fn hk_stiff_spring_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x10), (0x30, 0x10), (0x44, 4)] {
        let io = e.mem.u32(stream + STREAM_OUTPUT);
        super::bshavok::stream_transfer(e, io, WRITE_SLOT, data + offset, size, Some(size), 1);
    }
}

// Typed from 00cc8950
pub fn hk_hinge_limits_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x30), (0x50, 0x30), (0x84, 4), (0x88, 4)] {
        let reader = e.mem.u32(stream + STREAM_INPUT);
        super::bshavok::stream_transfer(e, reader, READ_SLOT, data + offset, size, Some(size), 1);
    }
}

// Typed from 00cc8a10
pub fn hk_hinge_limits_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x30), (0x50, 0x30), (0x84, 4), (0x88, 4)] {
        let writer = e.mem.u32(stream + STREAM_OUTPUT);
        super::bshavok::stream_transfer(e, writer, WRITE_SLOT, data + offset, size, Some(size), 1);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00ccc920
pub fn bhk_extended_mesh_shape_data_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    let writer = e.mem.u32(stream + STREAM_OUTPUT);
    super::bshavok::stream_transfer(e, writer, WRITE_SLOT, me + 8, 4, Some(4), 1);
    if e.mem.u32(me + 8) != 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let element = e.mem.u32(me + 0xc).wrapping_add(offset);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_c620,
                crate::havok::shape_resources::save_mesh_part(
                    e,
                    crate::word_as(element),
                    crate::word_as(stream)
                )
            );
            index += 1;
            offset = offset.wrapping_add(0x14);
            if index >= e.mem.u32(me + 8) {
                break;
            }
        }
    }
}

// Typed from 00d60600
pub fn hk_oarchive_write_array_generic(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    size: i32,
    count: i32,
) {
    if e.mem.u8(this.addr() + ARCHIVE_SWAPS) == 0 {
        let writer = e.mem.u32(this.addr() + ARCHIVE_WRITER);
        e.vcall(writer, WRITER_SEND, &args![data, size.wrapping_mul(count)]);
        return;
    }
    let mut chunk_bytes: i32 = BLOCK;
    let mut chunk_count: i32 = BLOCK / size;
    let mut remaining = size.wrapping_mul(count);
    let mut tail_bytes = remaining & TAIL_MASK;
    if tail_bytes < 0 {
        tail_bytes = ((tail_bytes - 1) | 0xffff_fe00_u32 as i32).wrapping_add(1);
    }
    let tail_count = tail_bytes / size;
    let mut source = data.addr();
    while remaining > 0 {
        if remaining < BLOCK {
            chunk_count = tail_count;
            chunk_bytes = tail_bytes;
        }
        e.with_stack(BLOCK as u32, |e, buffer| {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cb_1260,
                crate::dispatch::forward::hk_string_mem_cpy(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(source),
                    crate::word_as(chunk_bytes)
                )
            );
            swap_elements(e, buffer.addr(), size, chunk_count);
            // 00d60772 reads the writer from `this` again for every block.
            let writer = e.mem.u32(this.addr() + ARCHIVE_WRITER);
            e.vcall(writer, WRITER_SEND, &args![buffer, chunk_bytes]);
        });
        source = source.wrapping_add(chunk_bytes as u32);
        remaining = remaining.wrapping_sub(chunk_bytes);
    }
}

// Typed from 00d60900
pub fn hk_oarchive_write16(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 2);
}

// Typed from 00d60920
pub fn hk_oarchive_write16u(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 2);
}

// Typed from 00d60940
pub fn hk_oarchive_write32(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 4);
}

// Typed from 00d60960
pub fn hk_oarchive_write32u(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 4);
}

// Typed from 00d609a0
pub fn hk_oarchive_write64u(e: &mut Engine, this: Ptr, value: u64) {
    write_one(e, this, value, 8);
}

// Typed from 00d609c0
pub fn hk_oarchive_write_float32(e: &mut Engine, this: Ptr, value: u32) {
    write_one(e, this, u64::from(value), 4);
}

// Typed from 00d86520
pub fn hk_point_to_path_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x1c, 4), (0x20, 1), (0x30, 0x40), (0x70, 0x40)] {
        let io = e.mem.u32(stream + STREAM_INPUT);
        super::bshavok::stream_transfer(e, io, READ_SLOT, data + offset, size, Some(size), 1);
    }
}

// Typed from 00d865d0
pub fn hk_point_to_path_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let data = e.mem.u32(this.addr() + 4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    for (offset, size) in [(0x1c, 4), (0x20, 1), (0x30, 0x40), (0x70, 0x40)] {
        let io = e.mem.u32(stream + STREAM_OUTPUT);
        super::bshavok::stream_transfer(e, io, WRITE_SLOT, data + offset, size, Some(size), 1);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_8900, visit_request_targets(Ptr, Ptr, u32)),
        entry!(0x00c6_9ee0, bhk_world_remove_objects(Ptr, u8, u8) -> u8),
        entry!(0x00c6_9f50, bhk_world_update_position(Ptr, u8, u8) -> bool),
        entry!(0x00c6_9fc0, bhk_world_adjust_force_add_count(Ptr, u8, u8, u8) -> bool),
        entry!(0x00c6_a040, set_request_byte(Ptr, u8, u8, u8) -> bool),
        entry!(0x00c6_a0b0, set_secondary_byte(Ptr, u8, u8, u8) -> bool),
        entry!(0x00c6_a120, set_primary_float(Ptr, f32, u8, u8) -> bool),
        entry!(0x00c6_a190, set_secondary_float(Ptr, f32, u8, u8) -> bool),
        entry!(0x00c6_a200, bhk_world_set_disabled(Ptr, u8, u8, u8) -> bool),
        entry!(0x00c6_a270, bhk_world_activate(Ptr, u8, u8, u8) -> bool),
        entry!(0x00c6_a2e0, bhk_world_kill_havok(Ptr, u8, u8) -> bool),
        entry!(0x00c6_a350, bhk_world_set_motion(Ptr, u32, u8, u8, u8) -> bool),
        entry!(0x00c6_a3d0, set_request_word(Ptr, u32, u8, u8) -> bool),
        entry!(0x00c6_a440, query_request_state(Ptr, u8, u8) -> bool),
        entry!(0x00c6_a4c0, send_word_pair(Ptr, u32, u32, u8, u8) -> bool),
        entry!(
            0x00c9_84a0,
            hk_debug_display_set_geometry_color(Ptr<HkDebugDisplay>, u32, u32, u32)
        ),
        entry!(
            0x00c9_84f0,
            hk_debug_display_update_geometry(Ptr<HkDebugDisplay>, u32, u32, u32)
        ),
        entry!(
            0x00c9_8540,
            hk_debug_display_remove_geometry(Ptr<HkDebugDisplay>, u32, u32, u32)
        ),
        entry!(
            0x00c9_8590,
            hk_debug_display_update_camera(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_8600,
            hk_debug_display_update_behavior(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00c9_8670,
            hk_debug_display_display_point(Ptr<HkDebugDisplay>, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_86c0,
            hk_debug_display_display_line(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_8720,
            hk_debug_display_display_triangle(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_90b0,
            hk_debug_display_display_text(Ptr<HkDebugDisplay>, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_9100,
            hk_debug_display_display_3d_text(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_9160,
            hk_debug_display_display_geometry_with_tag(
                Ptr<HkDebugDisplay>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00c9_91c0,
            hk_debug_display_display_geometry(Ptr<HkDebugDisplay>, u32, u32, u32, u32)
        ),
        entry!(0x00ca_5940, bhk_extended_mesh_shape_load_binary(Ptr, u32)),
        entry!(
            0x00ca_9ce0,
            hk_malleable_constraint_cinfo_load_binary(Ptr, u32)
        ),
        entry!(
            0x00ca_9d50,
            hk_malleable_constraint_cinfo_save_binary(Ptr, u32)
        ),
        entry!(0x00ca_a840, save_limited_hinge(Ptr, u32)),
        entry!(0x00cb_da30, hk_hinge_constraint_cinfo_load_binary(Ptr, u32)),
        entry!(0x00cb_df10, hk_hinge_constraint_cinfo_save_binary(Ptr, u32)),
        entry!(0x00cc_0120, insert_integer(Ptr, u32) -> Ptr),
        entry!(0x00cc_01e0, insert_short(Ptr, i16) -> Ptr),
        entry!(0x00cc_0230, insert_unsigned_short(Ptr, u16) -> Ptr),
        entry!(0x00cc_0280, insert_signed_word(Ptr, u32) -> Ptr),
        entry!(0x00cc_02d0, insert_unsigned_word(Ptr, u32) -> Ptr),
        entry!(0x00cc_0320, insert_float(Ptr, u32) -> Ptr),
        entry!(0x00cc_0370, insert_long_long(Ptr, u64) -> Ptr),
        entry!(0x00cc_03c0, insert_unsigned_long_long(Ptr, u64) -> Ptr),
        entry!(0x00cc_1ad0, bhk_extra_data_save_binary(Ptr, u32)),
        entry!(
            0x00cc_5d40,
            hk_stiff_spring_constraint_cinfo_load_binary(Ptr, u32)
        ),
        entry!(
            0x00cc_5dd0,
            hk_stiff_spring_constraint_cinfo_save_binary(Ptr, u32)
        ),
        entry!(
            0x00cc_8950,
            hk_hinge_limits_constraint_cinfo_load_binary(Ptr, u32)
        ),
        entry!(
            0x00cc_8a10,
            hk_hinge_limits_constraint_cinfo_save_binary(Ptr, u32)
        ),
        entry!(
            0x00cc_c920,
            bhk_extended_mesh_shape_data_save_binary(Ptr, u32)
        ),
        entry!(
            0x00d6_0600,
            hk_oarchive_write_array_generic(Ptr, Ptr, i32, i32)
        ),
        entry!(0x00d6_0900, hk_oarchive_write16(Ptr, u32)),
        entry!(0x00d6_0920, hk_oarchive_write16u(Ptr, u32)),
        entry!(0x00d6_0940, hk_oarchive_write32(Ptr, u32)),
        entry!(0x00d6_0960, hk_oarchive_write32u(Ptr, u32)),
        entry!(0x00d6_09a0, hk_oarchive_write64u(Ptr, u64)),
        entry!(0x00d6_09c0, hk_oarchive_write_float32(Ptr, u32)),
        entry!(
            0x00d8_6520,
            hk_point_to_path_constraint_cinfo_load_binary(Ptr, u32)
        ),
        entry!(
            0x00d8_65d0,
            hk_point_to_path_constraint_cinfo_save_binary(Ptr, u32)
        ),
    ]
}
