use super::BhkPlaneShape;
use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;

fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for index in 0..12 {
        let address = cinfo + 0x10 + 4 * index;
        let word = e.mem.u32(address);
        e.mem.set_u32(address, word.swap_bytes());
    }
}


fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}

const THREAD_CONTEXT: u32 = 0x2b4;

const THREAD_CONTEXT_VALUE: u32 = 0x10;

const HAVOK_RELEASE: u32 = 0x00c9_05b0;

fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

fn havok_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn allocate_aligned(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let shift = 0x10 - (raw & 0xf) as u8;
    let block = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(block.wrapping_sub(1), shift);
    block
}

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

const BASE_GET_VIEWER_STRINGS: u32 = 0x00d5_4ed0;

const CLASS_RTTI: u32 = 0x0126_8670;

const NAME_CONSTANT: u32 = 0x010c_a6a4;

const NAME_NORMAL: u32 = 0x0101_c29c;

const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

const SCALE_VECTOR: u32 = 0x0045_8620;

fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

const STRINGS_GROW: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00ccb350
pub fn bhk_plane_shape_load_binary(e: &mut Engine, this: Ptr<BhkPlaneShape>, stream: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_4d00, crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(e,crate::word_as(this),crate::word_as(stream)));
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, created| {
            e.vcall(this.addr(), 0xb4, &args![created]).u32()
        });
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00ccb3e0
pub fn bhk_plane_shape_save_binary(e: &mut Engine, this: Ptr<BhkPlaneShape>, stream: Ptr) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_4d50, crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(e,crate::word_as(this),crate::word_as(stream)));
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00ccb5d0
pub fn bhk_plane_shape_init(e: &mut Engine, this: Ptr<BhkPlaneShape>, cinfo: Ptr) {
    let (word, saved) = enter_context(e);
    let allocator = havok_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let info = cinfo.addr();
    // The three vectors sit one after the other on the exe's frame, 16-byte aligned.
    let shape = e.with_stack(0x40, |e, frame| {
        let third = (frame.addr() + 0xf) & !0xf;
        let second = third + 0x10;
        let first = third + 0x20;
        copy_words(e, info + 0x20, third, 4);
        copy_words(e, info + 0x30, second, 4);
        copy_words(e, info + 0x10, first, 4);
        typed_call!(FAMILY,0x00d5_5240, crate::havok::vector_geometry::plane_from_half_extents(e, Ptr::new(block), first, second, third)).addr()
    });
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(HAVOK_RELEASE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccb730
pub fn bhk_plane_shape_create_cinfo(e: &mut Engine, this: Ptr<BhkPlaneShape>, created: Ptr) -> Ptr {
    let (word, saved) = enter_context(e);
    let empty = e.get(this, BhkPlaneShape::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = allocate_aligned(e, 0x50);
        e.mem.set_u32(block, 0);
        for index in 0..12 {
            e.mem.set_f32(block + 0x10 + 4 * index, 0.0);
        }
        let has_havok_object = !e.get(this, BhkPlaneShape::phkObject).is_null();
        e.set(this, BhkPlaneShape::pInfo, Ptr::new(block));
        if has_havok_object {
            typed_call!(
                FAMILY,
                0x00cc_b1b0,
                crate::havok::methods::bhk_plane_shape_copy_cinfo(
                    e,
                    this.cast(),
                    Ptr::new(block)
                )
            );
        }
    }
    let info = e.get(this, BhkPlaneShape::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00ccb810
pub fn bhk_plane_shape_get_viewer_strings(e: &mut Engine, this: Ptr<BhkPlaneShape>, strings: Ptr) {
    let (word, saved) = enter_context(e);
    let array = strings.addr();
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, array, text);
    // The plane vector (16-byte aligned) and the three scaled floats on the frame.
    let constant = e.with_stack(0x40, |e, frame| {
        let vector = (frame.addr() + 0xf) & !0xf;
        let point = vector + 0x10;
        if !this.is_null() {
            let havok = e.get(this, BhkPlaneShape::phkObject).addr();
            if havok != 0 {
                assert_eq!(
                    (havok + 0x10) & 0xf,
                    0,
                    "MOVAPS source is not 16-byte aligned"
                );
                for lane in 0..4 {
                    let value = e.mem.u32(havok + 0x10 + 4 * lane);
                    e.mem.set_u32(vector + 4 * lane, value);
                }
            }
        }
        e.call(SCALE_VECTOR, &args![point, vector]);
        let text = e
            .call(NI_POINT3_GET_VIEWER_STRING, &args![point, NAME_NORMAL])
            .u32();
        push_viewer_string(e, array, text);
        x87_quiet_bits(e.mem.u32(vector + 0xc))
    });
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![NAME_CONSTANT, constant])
        .u32();
    push_viewer_string(e, array, text);
    e.mem.set_u32(word, saved);
}
