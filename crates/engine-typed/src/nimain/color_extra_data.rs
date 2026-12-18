//! `NiColorExtraData` (`gamebryo-024`, 9 functions):
//! RTTI, value setter, creation, cloning, equality, binary streaming, viewer strings, and teardown.

use super::helpers::{
    append_slot_viewer_text, copy_words, ni_new, ni_sized_delete, viewer_class_name,
};
use super::{color, extra_data};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{entry, typed_call, AbiFn, Engine};

const NI_COLOR_EXTRA_DATA_RTTI: u32 = 0x011f_5b68;
const NI_COLOR_EXTRA_DATA_VTABLE: u32 = 0x0109_eccc;
const NI_COLOR_EXTRA_DATA_SIZE: u32 = 0x1c;
const DEFAULT_COLOR: u32 = 0x011a_9bd0;
const FIELD_COLOR: u32 = 0x0c;
const FIELD_ALPHA: u32 = 0x18;
const STREAM_VERSION: u32 = 0xd8;
const VERSION_COLOR_A: u32 = 0x0500_000e;
const LABEL_COLOR: u32 = 0x0109_ed60;

fn new_color_extra_data(e: &mut Engine) -> u32 {
    let block = ni_new(e, NI_COLOR_EXTRA_DATA_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_COLOR_EXTRA_DATA_VTABLE);
    for word in 0..4 {
        e.mem.set_u32(block + FIELD_COLOR + 4 * word, 0);
    }
    for word in 0..4 {
        let value = e.global::<u32>(DEFAULT_COLOR + 4 * word);
        e.mem.set_u32(block + FIELD_COLOR + 4 * word, value);
    }
    block
}

// Typed from 00a893b0
pub fn set_value(e: &mut Engine, this: Ptr, r: u32, g: u32, b: u32, a: u32) {
    let base = this.addr();
    e.mem.set_u32(base + FIELD_COLOR, r);
    e.mem.set_u32(base + FIELD_COLOR + 4, g);
    e.mem.set_u32(base + FIELD_COLOR + 8, b);
    e.mem.set_u32(base + FIELD_ALPHA, a);
}

// Typed from 00a893d0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_98a0,
        color::color_a_save_binary(e, Ptr::new(this.addr() + FIELD_COLOR), stream)
    );
}

// Typed from 00a893f0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_COLOR_EXTRA_DATA_RTTI)
}

// Typed from 00a89400
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_color_extra_data(e);
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(clone), cloning.addr())
    );
    copy_words(
        e,
        clone.wrapping_add(FIELD_COLOR),
        this.addr() + FIELD_COLOR,
        4,
    );
    Ptr::new(clone)
}

// Typed from 00a89490
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_color_extra_data(e))
}

// Typed from 00a894f0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_COLOR_A {
        typed_call!(
            super::FAMILY,
            0x00a6_9800,
            color::color_a_load_binary(e, Ptr::new(this.addr() + FIELD_COLOR), stream)
        );
        return;
    }
    e.with_stack(0x0c, |e, local| {
        for word in 0..3 {
            e.mem.set_u32(local.addr() + 4 * word, 0);
        }
        typed_call!(
            super::FAMILY,
            0x00a5_9be0,
            color::color_load_binary(e, local, stream)
        );
        for word in 0..3 {
            let value = x87_quiet_bits(e.mem.u32(local.addr() + 4 * word));
            e.mem.set_u32(this.addr() + FIELD_COLOR + 4 * word, value);
        }
    });
    e.mem.set_u32(this.addr() + FIELD_ALPHA, 1.0f32.to_bits());
}

// Typed from 00a89560
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_COLOR_EXTRA_DATA_VTABLE);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_COLOR_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a89590
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4c90,
        crate::cell_refs::operations::bgsprimitive_query(
            e,
            Ptr::new(this.addr() + FIELD_COLOR),
            Ptr::new(other.addr() + FIELD_COLOR)
        )
    ) == 0
}

// Typed from 00a895c0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(NI_COLOR_EXTRA_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let text = typed_call!(
            super::FAMILY,
            0x00a6_9720,
            color::color_a_get_viewer_string(
                e,
                Ptr::new(this.addr() + FIELD_COLOR),
                Ptr::new(LABEL_COLOR)
            )
        )
        .addr();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_93b0, set_value(Ptr, u32, u32, u32, u32)),
        entry!(0x00a8_93d0, save_binary(Ptr, Ptr)),
        entry!(0x00a8_93f0, get_rtti() -> Ptr),
        entry!(0x00a8_9400, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_9490, create_object() -> Ptr),
        entry!(0x00a8_94f0, load_binary(Ptr, Ptr)),
        entry!(0x00a8_9560, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_9590, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_95c0, get_viewer_strings(Ptr, Ptr)),
    ]
}
