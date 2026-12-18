//! Standalone `NiMain` helpers: virtual update forwarder (`00a59c90`), `NiRenderer` base
//! constructor and singleton clear (`00a62ae0`, `00a62af0`), shutdown disposal (`00a632b0`),
//! `NiPoint2` binary load/save (`00a68c80`, `00a68ce0`) and 3-float clamp (`00a69690`).

use super::helpers::{stream_io_one, INITIALIZE_CRITICAL_SECTION};
use super::layout::NiObject;
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Virtual slots and child offset for `00a59c90`.
const UPDATE_SLOT_A8: u32 = 0xa8;
const CHILD_PTR_OFFSET: u32 = 0x18;
const CHILD_UPDATE_SLOT_FC: u32 = 0xfc;

/// `NiRenderer` global singleton, vtable and field offsets.
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const NI_RENDERER_VTABLE: u32 = 0x0109_bb94;
const RENDERER_ACCUMULATOR_OFFSET: u32 = 0x08;
const RENDERER_ERROR_SHADER_OFFSET: u32 = 0x14;
const RENDERER_LOCKS: [u32; 3] = [0x80, 0x100, 0x180];
const RENDERER_FRAME_STATE_OFFSET: u32 = 0x200;
const RENDERER_FRAME_ID_OFFSET: u32 = 0x204;
const RENDERER_TARGET_GROUP_ACTIVE_OFFSET: u32 = 0x208;
const RENDERER_BATCH_RENDERING_OFFSET: u32 = 0x209;

/// Two global object slots disposed during `NiMain` shutdown (`00a632b0`).
const SHUTDOWN_OBJECT_SLOTS: [u32; 2] = [0x011f_4784, 0x011f_4788];

// Typed from 00a59c90
pub fn update_slot_a8_and_child(e: &mut Engine, this: Ptr, argument: u32) {
    e.vcall(this.addr(), UPDATE_SLOT_A8, &args![argument, 0u32]);
    let child = e.mem.u32(this.addr() + CHILD_PTR_OFFSET);
    if child != 0 {
        e.vcall(child, CHILD_UPDATE_SLOT_FC, &args![]);
    }
}

// Typed from 00a62ae0
pub fn clear_renderer_instance(e: &mut Engine) {
    e.mem.set_u32(RENDERER_INSTANCE, 0);
}

// Typed from 00a62af0
pub fn construct_renderer(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::<NiObject>::new(base))
    );
    e.mem.set_u32(base, NI_RENDERER_VTABLE);
    e.mem.set_u32(base + RENDERER_ACCUMULATOR_OFFSET, 0);
    e.mem.set_u32(base + RENDERER_ERROR_SHADER_OFFSET, 0);
    for offset in RENDERER_LOCKS {
        e.call(INITIALIZE_CRITICAL_SECTION, &args![base + offset]);
    }
    e.mem.set_u32(base + RENDERER_FRAME_STATE_OFFSET, 0);
    e.mem.set_u32(base + RENDERER_FRAME_ID_OFFSET, 0);
    e.mem.set_u8(base + RENDERER_TARGET_GROUP_ACTIVE_OFFSET, 0);
    e.mem.set_u8(base + RENDERER_BATCH_RENDERING_OFFSET, 0);
    e.mem.set_u32(RENDERER_INSTANCE, base);
    this
}

// Typed from 00a632b0
pub fn destroy_shutdown_objects(e: &mut Engine) {
    for slot in SHUTDOWN_OBJECT_SLOTS {
        let object = e.mem.u32(slot);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
    }
}

fn stream_point2(e: &mut Engine, this: Ptr, stream: u32, write: bool) {
    let base = this.addr();
    e.with_stack(4, |e, size_word| {
        let size_word = size_word.addr();
        e.mem.set_u32(size_word, stream);
        for offset in [0u32, 4] {
            stream_io_one(e, Ptr::new(stream), write, base + offset, 4, size_word, 4);
        }
    });
}

// Typed from 00a68c80
pub fn load_point2_binary(e: &mut Engine, this: Ptr, stream: u32) {
    stream_point2(e, this, stream, false);
}

// Typed from 00a68ce0
pub fn save_point2_binary(e: &mut Engine, this: Ptr, stream: u32) {
    stream_point2(e, this, stream, true);
}

// Typed from 00a69690
pub fn clamp_color_to_one(e: &mut Engine, this: Ptr) {
    // Unordered x87 comparison leaves NaNs unchanged.
    for i in 0..3u32 {
        let address = this.addr() + 4 * i;
        if 1.0 < e.mem.f32(address) {
            e.mem.set_f32(address, 1.0);
        }
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_9c90, update_slot_a8_and_child(Ptr, u32)),
        entry!(0x00a6_2ae0, clear_renderer_instance()),
        entry!(0x00a6_2af0, construct_renderer(Ptr) -> Ptr),
        entry!(0x00a6_32b0, destroy_shutdown_objects()),
        entry!(0x00a6_8c80, load_point2_binary(Ptr, u32)),
        entry!(0x00a6_8ce0, save_point2_binary(Ptr, u32)),
        entry!(0x00a6_9690, clamp_color_to_one(Ptr)),
    ]
}
