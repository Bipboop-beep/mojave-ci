//! `NiLines`: RTTI, forwarding thunks, constructors, rendering, cloning and viewer strings
//! (`00a746e0`..`00a74830`, `00a80400`, `00a89770`, `00a9b180`..`00a9b1a0`).

use super::geometry;
use super::helpers::{append_viewer_class_name, ni_new};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiLines` RTTI, vtable, object/data sizes, field offsets and virtual slots.
const LINES_RTTI: u32 = 0x011f_4a48;
const LINES_VTABLE: u32 = 0x0109_d55c;
const LINES_SIZE: u32 = 0xc4;
const LINES_DATA_SIZE: u32 = 0x44;
const FIELD_MODEL_DATA: u32 = 0xb8;
const RENDERER_MODE_OFFSET: u32 = 0x200;
const RENDERER_FLAG_OFFSET: u32 = 0x208;
const SLOT_SET_MODEL_DATA: u32 = 0xe4;
const SLOT_RENDERER_DRAW_LINES: u32 = 0x1c4;

/// Allocates and default-constructs an `NiLines`, or null on OOM.
fn new_lines(e: &mut Engine) -> u32 {
    let block = ni_new(e, LINES_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a8_0540,
        geometry::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, LINES_VTABLE);
    block
}

// Typed from 00a746e0
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) -> Ptr {
    let block = ni_new(e, LINES_DATA_SIZE);
    let data = if block == 0 {
        0
    } else {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_a680,
            crate::geometry::nimain_lifecycle::lines_data_construct(
                e,
                Ptr::new(block),
                word_1,
                word_2,
                word_3,
                word_4,
                word_5,
                word_6,
                word_7
            )
        )
        .addr()
    };
    typed_call!(
        super::FAMILY,
        0x00a8_04e0,
        geometry::construct_with_data(e, this, Ptr::new(data))
    );
    e.mem.set_u32(this.addr(), LINES_VTABLE);
    this
}

// Typed from 00a74750
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_lines(e))
}

// Typed from 00a74780
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_0b50,
        geometry::link_object(e, this, stream)
    );
}

// Typed from 00a74790
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(LINES_RTTI)
}

// Typed from 00a747a0
pub fn render_immediate(e: &mut Engine, this: Ptr, renderer: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_0610,
        crate::dispatch::scene::geometry_render_immediate(e, this, renderer)
    );
    let r = renderer.addr();
    let mode = e.mem.u32(r + RENDERER_MODE_OFFSET);
    if (mode == 1 || mode == 2) && e.mem.u8(r + RENDERER_FLAG_OFFSET) == 1 {
        e.vcall(r, SLOT_RENDERER_DRAW_LINES, &args![this]);
    }
}

// Typed from 00a747e0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = Ptr::new(new_lines(e));
    typed_call!(
        super::FAMILY,
        0x00a8_0400,
        copy_members(e, this, clone, cloning_process)
    );
    clone
}

// Typed from 00a74830
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_0e70,
        geometry::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, LINES_RTTI, strings);
}

// Typed from 00a80400
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    let data = e.mem.u32(this.addr().wrapping_add(FIELD_MODEL_DATA));
    e.vcall(clone.addr(), SLOT_SET_MODEL_DATA, &args![data]);
    typed_call!(
        super::FAMILY,
        0x00a5_ac90,
        geometry::av_object_copy_members(e, this, clone, cloning)
    );
}

// Typed from 00a89770
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a8_0470,
        geometry::is_equal(e, this, other)
    ) != 0
}

// Typed from 00a9b180
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_0bf0,
        geometry::load_binary(e, this, stream)
    );
}

// Typed from 00a9b190
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a8_0430,
        geometry::register_streamables(e, this, stream)
    )
}

// Typed from 00a9b1a0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_0db0,
        geometry::save_binary(e, this, stream)
    );
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a7_46e0,
            construct(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a7_4750, create_object() -> Ptr),
        entry!(0x00a7_4780, link_object(Ptr, Ptr)),
        entry!(0x00a7_4790, get_rtti() -> Ptr),
        entry!(0x00a7_47a0, render_immediate(Ptr, Ptr)),
        entry!(0x00a7_47e0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_4830, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a8_0400, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a8_9770, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_b180, load_binary(Ptr, Ptr)),
        entry!(0x00a9_b190, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_b1a0, save_binary(Ptr, Ptr)),
    ]
}
