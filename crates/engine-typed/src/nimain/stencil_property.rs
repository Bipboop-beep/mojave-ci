//! `NiStencilProperty`: default singleton lifecycle, cloning, factory, equality,
//! stream IO and viewer strings.

use super::helpers::{
    append_slot_bool_viewer, append_slot_viewer_text, assign_ref_counted, enum_viewer_string,
    low_u16, ni_new, release_and_clear, stream_io_one, stream_io_stack, viewer_class_name,
    viewer_u32,
};
use super::{object, object_net, property};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiStencilProperty` RTTI record, default singleton slot, vtable, size and field offsets.
const STENCIL_PROPERTY_RTTI: u32 = 0x011f_4a0c;
const DEFAULT_PROPERTY_SLOT: u32 = 0x011f_4a14;
const STENCIL_PROPERTY_VTABLE: u32 = 0x0101_e07c;
const STENCIL_PROPERTY_SIZE: u32 = 0x24;
const FIELD_CONTROLLERS: u32 = 0x0c;
const FIELD_FLAGS: u32 = 0x18;
const FIELD_REF: u32 = 0x1c;
const FIELD_MASK: u32 = 0x20;
const DEFAULT_FLAGS: u16 = 0x4180;
const DEFAULT_MASK: u32 = 0xffff_ffff;

/// `NiStream` version offset and packed-flags threshold.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_WITH_PACKED_FLAGS: u32 = 0x1401_0002;

/// Viewer-string fallback format and field labels.
const FORMAT_UNKNOWN: u32 = 0x0109_b2ec;
const LABEL_ENABLED: u32 = 0x0109_c7d8;
const LABEL_REF: u32 = 0x0109_cb7c;
const LABEL_MASK: u32 = 0x0109_cb70;
const LABEL_TEST_FUNCTION: u32 = 0x0109_cb60;
const LABEL_TEST_FAIL_ACTION: u32 = 0x0109_cb4c;
const LABEL_DEPTH_FAIL_ACTION: u32 = 0x0109_cb38;
const LABEL_TEST_PASS_ACTION: u32 = 0x0109_cb24;
const LABEL_DRAW_MODE: u32 = 0x0109_cb18;

const TEST_FUNC_FORMATS: [u32; 8] = [
    0x0109_b3ec,
    0x0109_b460,
    0x0109_b450,
    0x0109_b43c,
    0x0109_b428,
    0x0109_b414,
    0x0109_b3fc,
    0x0109_b470,
];

const ACTION_FORMATS: [u32; 6] = [
    0x0109_cabc,
    0x0109_caa8,
    0x0109_ca94,
    0x0109_ca7c,
    0x0109_ca64,
    0x0109_ca50,
];

const DRAW_MODE_FORMATS: [u32; 4] = [0x0109_cb00, 0x0109_caf0, 0x0109_cae0, 0x0109_cad0];

fn construct_in(e: &mut Engine, block: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(block))
    );
    e.mem
        .set_u16(block.wrapping_add(FIELD_FLAGS), DEFAULT_FLAGS);
    e.mem.set_u32(block, STENCIL_PROPERTY_VTABLE);
    e.mem.set_u32(block.wrapping_add(FIELD_REF), 0);
    e.mem.set_u32(block.wrapping_add(FIELD_MASK), DEFAULT_MASK);
}

// Typed from 00a6f070
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    ) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    e.mem.u16(b + FIELD_FLAGS) == e.mem.u16(a + FIELD_FLAGS)
        && e.mem.u32(b + FIELD_REF) == e.mem.u32(a + FIELD_REF)
        && e.mem.u32(b + FIELD_MASK) == e.mem.u32(a + FIELD_MASK)
}

// Typed from 00a6f0b0
pub fn viewer_string_test_func(e: &mut Engine, name: Ptr, function: u32) -> Ptr {
    let format = TEST_FUNC_FORMATS
        .get(usize::try_from(function).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or(FORMAT_UNKNOWN);
    enum_viewer_string(e, name, Some(format))
}

// Typed from 00a6f1e0
pub fn viewer_string_action(e: &mut Engine, name: Ptr, action: u32) -> Ptr {
    let format = ACTION_FORMATS
        .get(usize::try_from(action).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or(FORMAT_UNKNOWN);
    enum_viewer_string(e, name, Some(format))
}

// Typed from 00a6f2d0
pub fn viewer_string_draw_mode(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let format = DRAW_MODE_FORMATS
        .get(usize::try_from(mode).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or(FORMAT_UNKNOWN);
    enum_viewer_string(e, name, Some(format))
}

// Typed from 00a6f390
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIELD_CONTROLLERS)) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, Ptr::new(cloning))
        );
        return this;
    }
    let block = ni_new(e, STENCIL_PROPERTY_SIZE);
    let clone = if block == 0 {
        0
    } else {
        construct_in(e, block);
        block
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), Ptr::new(cloning))
    );
    let flags = e.mem.u16(base.wrapping_add(FIELD_FLAGS));
    e.mem.set_u16(clone.wrapping_add(FIELD_FLAGS), flags);
    let reference = e.mem.u32(base.wrapping_add(FIELD_REF));
    e.mem.set_u32(clone.wrapping_add(FIELD_REF), reference);
    let mask = e.mem.u32(base.wrapping_add(FIELD_MASK));
    e.mem.set_u32(clone.wrapping_add(FIELD_MASK), mask);
    Ptr::new(clone)
}

// Typed from 00a6f410
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, STENCIL_PROPERTY_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct_in(e, block);
    Ptr::new(block)
}

// Typed from 00a6f450
pub fn sdm_init(e: &mut Engine) {
    let block = ni_new(e, STENCIL_PROPERTY_SIZE);
    let object = if block == 0 {
        0
    } else {
        typed_call!(
            super::FAMILY,
            0x00a5_c200,
            object_net::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, STENCIL_PROPERTY_VTABLE);
        e.mem.set_u32(block + FIELD_REF, 0);
        e.mem.set_u32(block + FIELD_MASK, DEFAULT_MASK);
        e.mem.set_u16(block + FIELD_FLAGS, DEFAULT_FLAGS);
        block
    };
    assign_ref_counted(e, DEFAULT_PROPERTY_SLOT, object);
}

// Typed from 00a6f4d0
pub fn sdm_shutdown(e: &mut Engine) {
    release_and_clear(e, DEFAULT_PROPERTY_SLOT);
}

// Typed from 00a6f500
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    let base = this.addr();
    e.with_stack(12, |e, frame| {
        let l0 = frame.addr();
        let l1 = l0 + 4;
        let argument = l0 + 8;
        e.mem.set_u32(argument, stream.addr());
        let flags_at = base.wrapping_add(FIELD_FLAGS);
        if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= VERSION_WITH_PACKED_FLAGS {
            stream_io_one(e, stream, false, flags_at, 2, argument, 2);
            stream_io_one(
                e,
                stream,
                false,
                base.wrapping_add(FIELD_REF),
                4,
                argument,
                4,
            );
            stream_io_one(
                e,
                stream,
                false,
                base.wrapping_add(FIELD_MASK),
                4,
                argument,
                4,
            );
            return;
        }
        stream_io_one(e, stream, false, argument, 1, l0, 1);
        let flags = e.mem.u16(flags_at);
        if e.mem.u8(argument) != 0 {
            e.mem.set_u16(flags_at, flags | 1);
        } else {
            e.mem.set_u16(flags_at, flags & 0xfffe);
        }
        stream_io_one(e, stream, false, l1, 4, l0, 4);
        let packed = (e.mem.u16(flags_at) & 0x0fff) | low_u16(e.mem.u32(l1) << 12);
        e.mem.set_u16(flags_at, packed);
        stream_io_one(e, stream, false, base.wrapping_add(FIELD_REF), 4, l1, 4);
        stream_io_one(e, stream, false, base.wrapping_add(FIELD_MASK), 4, l1, 4);
        for (shift, keep) in [(1u32, 0xfff1u16), (4, 0xff8f), (7, 0xfc7f), (10, 0xf3ff)] {
            stream_io_one(e, stream, false, l0, 4, l1, 4);
            let value = low_u16(e.mem.u32(l0).wrapping_shl(shift));
            let packed = (e.mem.u16(flags_at) & keep) | value;
            e.mem.set_u16(flags_at, packed);
        }
    });
}

// Typed from 00a6f740
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(e, this, stream)
    );
    let base = this.addr();
    stream_io_stack(e, stream, true, base.wrapping_add(FIELD_FLAGS), 2);
    stream_io_stack(e, stream, true, base.wrapping_add(FIELD_REF), 4);
    stream_io_stack(e, stream, true, base.wrapping_add(FIELD_MASK), 4);
}

// Typed from 00a6f7d0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    let base = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, strings.addr());
        let class_name = e.global::<u32>(STENCIL_PROPERTY_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        let enabled = e.mem.u8(base.wrapping_add(FIELD_FLAGS)) & 1;
        append_slot_bool_viewer(e, strings, slot, LABEL_ENABLED, enabled);
        let reference = e.mem.u32(base.wrapping_add(FIELD_REF));
        let text = viewer_u32(e, LABEL_REF, reference);
        append_slot_viewer_text(e, strings, slot, text);
        let mask = e.mem.u32(base.wrapping_add(FIELD_MASK));
        let text = viewer_u32(e, LABEL_MASK, mask);
        append_slot_viewer_text(e, strings, slot, text);
        let flags = |e: &Engine| u32::from(e.mem.u16(base.wrapping_add(FIELD_FLAGS)));
        let function = flags(e) >> 12;
        let text = typed_call!(
            super::FAMILY,
            0x00a6_f0b0,
            viewer_string_test_func(e, Ptr::new(LABEL_TEST_FUNCTION), function)
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
        for (label, shift) in [
            (LABEL_TEST_FAIL_ACTION, 1u32),
            (LABEL_DEPTH_FAIL_ACTION, 4),
            (LABEL_TEST_PASS_ACTION, 7),
        ] {
            let action = (flags(e) >> shift) & 7;
            let text = typed_call!(
                super::FAMILY,
                0x00a6_f1e0,
                viewer_string_action(e, Ptr::new(label), action)
            )
            .addr();
            append_slot_viewer_text(e, strings, slot, text);
        }
        let mode = (flags(e) >> 10) & 3;
        let text = typed_call!(
            super::FAMILY,
            0x00a6_f2d0,
            viewer_string_draw_mode(e, Ptr::new(LABEL_DRAW_MODE), mode)
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_f070, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_f0b0, viewer_string_test_func(Ptr, u32) -> Ptr),
        entry!(0x00a6_f1e0, viewer_string_action(Ptr, u32) -> Ptr),
        entry!(0x00a6_f2d0, viewer_string_draw_mode(Ptr, u32) -> Ptr),
        entry!(0x00a6_f390, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a6_f410, create_object() -> Ptr),
        entry!(0x00a6_f450, sdm_init()),
        entry!(0x00a6_f4d0, sdm_shutdown()),
        entry!(0x00a6_f500, load_binary(Ptr, Ptr)),
        entry!(0x00a6_f740, save_binary(Ptr, Ptr)),
        entry!(0x00a6_f7d0, get_viewer_strings(Ptr, Ptr)),
    ]
}
