//! `NiAlphaProperty`: default singleton lifecycle, factory, cloning, equality, binary
//! load/save, enum viewer strings and viewer-string dump.

use super::helpers::{
    append_slot_bool_viewer, append_slot_viewer_text, enum_viewer_string, ni_new, release_ref,
    stream_io_one, VIEWER_STRING_NAME, VIEWER_STRING_UCHAR,
};
use super::object;
use super::object_net;
use super::particle_meshes_data::assign;
use super::property;
use crate::geometry::low_byte;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiAlphaProperty` size, vtable, globals and field offsets.
const NI_ALPHA_PROPERTY_SIZE: u32 = 0x1c;
const NI_ALPHA_PROPERTY_VTABLE: u32 = 0x0101_62dc;
const ALPHA_PROPERTY_SLOT: u32 = 0x011f_4410;
const ALWAYS_COPY_ALPHA: u32 = 0x011f_4404;
const ALPHA_PROPERTY_RTTI_NAME: u32 = 0x011f_4408;
const CONTROLLERS_OFFSET: u32 = 0x0c;
const FLAGS_OFFSET: u32 = 0x18;
const THRESHOLD_OFFSET: u32 = 0x1a;
const DEFAULT_FLAGS: u16 = 0xec;

/// Stream offsets and legacy version threshold.
const STREAM_VERSION: u32 = 0xd8;
const STREAM_LEGACY_FLAGS: u32 = 0x288;
const VERSION_FLAGS_IN_SUBCLASS: u32 = 0x0a00_0102;

/// Viewer-string labels and unknown format.
const FORMAT_UNKNOWN: u32 = 0x0109_b2ec;
const NAME_ALPHA: u32 = 0x0109_b4d4;
const NAME_SRC_BLEND: u32 = 0x0109_b4c8;
const NAME_DEST_BLEND: u32 = 0x0109_b4b8;
const NAME_ALPHA_TEST: u32 = 0x0109_b4a8;
const NAME_TEST_MODE: u32 = 0x0109_b49c;
const NAME_TEST_REF: u32 = 0x0109_b490;
const NAME_NO_SORTER: u32 = 0x0109_b484;

fn new_alpha_property(e: &mut Engine) -> u32 {
    let block = ni_new(e, NI_ALPHA_PROPERTY_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(block))
    );
    e.mem.set_u16(block + FLAGS_OFFSET, DEFAULT_FLAGS);
    e.mem.set_u32(block, NI_ALPHA_PROPERTY_VTABLE);
    e.mem.set_u8(block + THRESHOLD_OFFSET, 0);
    block
}

// Typed from 00a950c0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7360,
        crate::animation::forwarding::ni_sequence_stream_helper_link_object(e, this, stream)
    );
}

// Typed from 00a99e40
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        crate::animation::FAMILY,
        0x00a6_2130,
        crate::animation::forwarding::ni_sequence_stream_helper_register_streamables(
            e, this, stream
        )
    )
}

// Typed from 00a5cef0
pub fn create_default(e: &mut Engine) {
    let block = ni_new(e, NI_ALPHA_PROPERTY_SIZE);
    let object = if block == 0 {
        0
    } else {
        typed_call!(
            super::FAMILY,
            0x00a5_c200,
            object_net::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, NI_ALPHA_PROPERTY_VTABLE);
        e.mem.set_u16(block + FLAGS_OFFSET, DEFAULT_FLAGS);
        e.mem.set_u8(block + THRESHOLD_OFFSET, 0);
        block
    };
    assign(e, ALPHA_PROPERTY_SLOT, object);
}

// Typed from 00a5ceb0
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_alpha_property(e))
}

// Typed from 00a5ce30
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    if e.mem.u32(this.addr() + CONTROLLERS_OFFSET) == 0 && e.mem.u8(ALWAYS_COPY_ALPHA) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, cloning_process)
        );
        return this;
    }
    let clone = new_alpha_property(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning_process)
    );
    let flags = e.mem.u16(this.addr() + FLAGS_OFFSET);
    e.mem.set_u16(clone.wrapping_add(FLAGS_OFFSET), flags);
    let threshold = e.mem.u8(this.addr() + THRESHOLD_OFFSET);
    e.mem
        .set_u8(clone.wrapping_add(THRESHOLD_OFFSET), threshold);
    Ptr::new(clone)
}

// Typed from 00a5cf60
pub fn release_default(e: &mut Engine) {
    let held = e.mem.u32(ALPHA_PROPERTY_SLOT);
    if held == 0 {
        return;
    }
    release_ref(e, held);
    e.mem.set_u32(ALPHA_PROPERTY_SLOT, 0);
}

// Typed from 00a5cf90
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        if e.mem.u32(stream.addr() + STREAM_VERSION) < VERSION_FLAGS_IN_SUBCLASS {
            let flags = e.mem.u16(stream.addr() + STREAM_LEGACY_FLAGS) & 0x3fff;
            e.mem.set_u16(this.addr() + FLAGS_OFFSET, flags);
        } else {
            stream_io_one(
                e,
                stream,
                false,
                this.addr() + FLAGS_OFFSET,
                2,
                count.addr(),
                2,
            );
        }
        stream_io_one(
            e,
            stream,
            false,
            this.addr() + THRESHOLD_OFFSET,
            1,
            count.addr(),
            1,
        );
    });
}

// Typed from 00a5cb10
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    ) {
        return false;
    }
    if (e.mem.u8(this.addr() + FLAGS_OFFSET) ^ e.mem.u8(other.addr() + FLAGS_OFFSET)) & 1 != 0 {
        return false;
    }
    let other_flags = u32::from(e.mem.u16(other.addr() + FLAGS_OFFSET));
    let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
    let differ = other_flags ^ flags;
    if differ & 0x1e != 0 || differ & 0x1e0 != 0 {
        return false;
    }
    if ((other_flags >> 9) ^ (flags >> 9)) & 1 != 0 {
        return false;
    }
    if differ & 0x1c00 != 0 {
        return false;
    }
    if e.mem.u8(this.addr() + THRESHOLD_OFFSET) != e.mem.u8(other.addr() + THRESHOLD_OFFSET) {
        return false;
    }
    ((other_flags >> 0xd) ^ (flags >> 0xd)) & 1 == 0
}

// Typed from 00a5cb90
pub fn get_viewer_string_blend(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let format = match mode {
        0 => 0x0109_b3dc,
        1 => 0x0109_b3cc,
        2 => 0x0109_b3b8,
        3 => 0x0109_b3a0,
        4 => 0x0109_b388,
        5 => 0x0109_b370,
        6 => 0x0109_b35c,
        7 => 0x0109_b344,
        8 => 0x0109_b32c,
        9 => 0x0109_b314,
        10 => 0x0109_b2fc,
        _ => FORMAT_UNKNOWN,
    };
    enum_viewer_string(e, name, Some(format))
}

// Typed from 00a5cd00
pub fn get_viewer_string_test(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let format = match mode {
        0 => 0x0109_b470,
        1 => 0x0109_b460,
        2 => 0x0109_b450,
        3 => 0x0109_b43c,
        4 => 0x0109_b428,
        5 => 0x0109_b414,
        6 => 0x0109_b3fc,
        7 => 0x0109_b3ec,
        _ => FORMAT_UNKNOWN,
    };
    enum_viewer_string(e, name, Some(format))
}

// Typed from 00a5d020
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        stream_io_one(
            e,
            stream,
            true,
            this.addr() + FLAGS_OFFSET,
            2,
            count.addr(),
            2,
        );
        stream_io_one(
            e,
            stream,
            true,
            this.addr() + THRESHOLD_OFFSET,
            1,
            count.addr(),
            1,
        );
    });
}

// Typed from 00a5d080
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, strings.addr());
        let class_name = e.global::<u32>(ALPHA_PROPERTY_RTTI_NAME);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot, text);

        let flags_low = e.mem.u8(this.addr() + FLAGS_OFFSET);
        append_slot_bool_viewer(e, strings, slot, NAME_ALPHA, flags_low & 1);

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        let text = typed_call!(
            super::FAMILY,
            0x00a5_cb90,
            get_viewer_string_blend(e, Ptr::new(NAME_SRC_BLEND), (flags >> 1) & 0xf)
        );
        append_slot_viewer_text(e, strings, slot, text.addr());

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        let text = typed_call!(
            super::FAMILY,
            0x00a5_cb90,
            get_viewer_string_blend(e, Ptr::new(NAME_DEST_BLEND), (flags >> 5) & 0xf)
        );
        append_slot_viewer_text(e, strings, slot, text.addr());

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        append_slot_bool_viewer(e, strings, slot, NAME_ALPHA_TEST, low_byte(flags >> 9) & 1);

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        let text = typed_call!(
            super::FAMILY,
            0x00a5_cd00,
            get_viewer_string_test(e, Ptr::new(NAME_TEST_MODE), (flags >> 10) & 7)
        );
        append_slot_viewer_text(e, strings, slot, text.addr());

        let threshold = e.mem.u8(this.addr() + THRESHOLD_OFFSET);
        e.mem.set_u8(slot, threshold);
        let word = e.mem.u32(slot);
        let text = e
            .call(VIEWER_STRING_UCHAR, &args![NAME_TEST_REF, word])
            .u32();
        append_slot_viewer_text(e, strings, slot, text);

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        append_slot_bool_viewer(e, strings, slot, NAME_NO_SORTER, low_byte(flags >> 0xd) & 1);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_ceb0, create_object() -> Ptr),
        entry!(0x00a5_ce30, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_cf60, release_default()),
        entry!(0x00a5_cf90, load_binary(Ptr, Ptr)),
        entry!(0x00a9_50c0, link_object(Ptr, Ptr)),
        entry!(0x00a9_9e40, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a5_cef0, create_default()),
        entry!(0x00a5_cb10, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_cb90, get_viewer_string_blend(Ptr, u32) -> Ptr),
        entry!(0x00a5_cd00, get_viewer_string_test(Ptr, u32) -> Ptr),
        entry!(0x00a5_d020, save_binary(Ptr, Ptr)),
        entry!(0x00a5_d080, get_viewer_strings(Ptr, Ptr)),
    ]
}
