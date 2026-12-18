//! `NiVectorExtraData`: RTTI, equality, deleting destructor, cloning, binary streaming and
//! viewer strings.

use super::color;
use super::extra_data;
use super::helpers::{
    append_slot_viewer_text, ni_alloc, ni_new, ni_sized_delete, stream_io_one, viewer_class_name,
    NI_SPRINTF,
};
use super::plane::widen;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiVectorExtraData` RTTI, vtable, size and vector offset.
const VECTOR_EXTRA_DATA_RTTI: u32 = 0x011f_5e84;
const VECTOR_EXTRA_DATA_VTABLE: u32 = 0x0109_fb94;
const VECTOR_EXTRA_DATA_SIZE: u32 = 0x1c;
const VECTOR_OFFSET: u32 = 0x0c;
const COMPONENT_W_OFFSET: u32 = 0x18;

/// `NiStream` version offset and threshold below which only 3 floats are stored.
const STREAM_VERSION_OFFSET: u32 = 0xd8;
const VERSION_FOUR_COMPONENTS: u32 = 0x0500_000e;

/// Viewer-string format and buffer size.
const FORMAT_VECTOR: u32 = 0x0109_fc28;
const VECTOR_VIEWER_SIZE: u32 = 0x37;

// Typed from 00a92020
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    // `FUCOMPP` compares only the four vector floats (base class is skipped); NaNs compare unequal.
    for i in 0..4u32 {
        let mine = f32::from_bits(e.mem.u32(this.addr() + VECTOR_OFFSET + i * 4));
        let theirs = f32::from_bits(e.mem.u32(other.addr() + VECTOR_OFFSET + i * 4));
        if mine != theirs {
            return false;
        }
    }
    true
}

// Typed from 00a92070
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(VECTOR_EXTRA_DATA_RTTI)
}

// Typed from 00a92080
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VECTOR_EXTRA_DATA_VTABLE);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), VECTOR_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a920b0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let block = ni_new(e, VECTOR_EXTRA_DATA_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_b2e0,
            extra_data::construct(e, Ptr::new(block))
        );
        e.mem.set_f32(block + COMPONENT_W_OFFSET, 0.0);
        e.mem.set_u32(block, VECTOR_EXTRA_DATA_VTABLE);
        for offset in [0x14u32, 0x10, VECTOR_OFFSET] {
            e.mem.set_f32(block + offset, 0.0);
        }
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(block), cloning_process.addr())
    );
    // `FLD`/`FSTP` quiets signalling NaNs while copying the four floats.
    for i in 0..4u32 {
        let value = x87_quiet_bits(e.mem.u32(this.addr() + VECTOR_OFFSET + i * 4));
        e.mem
            .set_u32(block.wrapping_add(VECTOR_OFFSET + i * 4), value);
    }
    Ptr::new(block)
}

// Typed from 00a92110
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    if e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET) < VERSION_FOUR_COMPONENTS {
        e.with_stack(0x0c, |e, point| {
            let point = point.addr();
            typed_call!(
                super::FAMILY,
                0x00a5_9be0,
                color::color_load_binary(e, Ptr::new(point), stream)
            );
            for i in 0..3u32 {
                let value = x87_quiet_bits(e.mem.u32(point + i * 4));
                e.mem.set_u32(base + VECTOR_OFFSET + i * 4, value);
            }
        });
        e.mem.set_f32(base + COMPONENT_W_OFFSET, 0.0);
        return;
    }
    e.with_stack(4, |e, count| {
        let count = count.addr();
        e.mem.set_u32(count, stream.addr());
        for i in 0..4u32 {
            stream_io_one(e, stream, false, base + VECTOR_OFFSET + i * 4, 4, count, 4);
        }
    });
}

// Typed from 00a921f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        let count = count.addr();
        e.mem.set_u32(count, stream.addr());
        for i in 0..4u32 {
            stream_io_one(e, stream, true, base + VECTOR_OFFSET + i * 4, 4, count, 4);
        }
    });
}

// Typed from 00a92290
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(VECTOR_EXTRA_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);

        let text = ni_alloc(e, VECTOR_VIEWER_SIZE);
        let component = |e: &Engine, i: u32| widen(e.mem.u32(base + VECTOR_OFFSET + i * 4));
        let (x, y, z, w) = (
            component(e, 0),
            component(e, 1),
            component(e, 2),
            component(e, 3),
        );
        e.mem.set_u32(slot, text);
        e.call(
            NI_SPRINTF,
            &args![text, VECTOR_VIEWER_SIZE, FORMAT_VECTOR, x, y, z, w],
        );
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_2020, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_2070, get_rtti() -> Ptr),
        entry!(0x00a9_2080, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_20b0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_2110, load_binary(Ptr, Ptr)),
        entry!(0x00a9_21f0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_2290, get_viewer_strings(Ptr, Ptr)),
    ]
}
