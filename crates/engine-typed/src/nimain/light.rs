//! `NiLight`: RTTI, constructor, destructors, streaming, equality and viewer strings
//! (`00a71f50`..`00a721e0`, `00a90010`).

use super::helpers::{
    append_viewer_class_name, append_viewer_text, ni_sized_delete, read_u32_stream,
    viewer_f32_bits, write_u32_stream,
};
use super::{camera, color, dynamic_effect};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiLight` RTTI, vtable, size, global listener and field offsets.
const LIGHT_RTTI: u32 = 0x011f_4a28;
const LIGHT_VTABLE: u32 = 0x0109_ce4c;
const LIGHT_SIZE: u32 = 0xf0;
const LIGHT_LISTENER: u32 = 0x011f_4748;
const SLOT_LISTENER_NOTIFY: u32 = 0xf8;
const FIELD_DIMMER: u32 = 0xc4;
const FIELD_COLORS: [u32; 3] = [0xc8, 0xd4, 0xe0];
const FIELD_RENDERER_DATA: u32 = 0xec;

/// Viewer-string labels.
const LABEL_DIMMER: u32 = 0x0109_cf40;
const LABEL_COLORS: [u32; 3] = [0x0109_cf38, 0x0109_cf30, 0x0109_cf28];

// Typed from 00a71f50
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_9070,
        dynamic_effect::link_object(e, this, stream)
    );
}

// Typed from 00a71f60
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a6_9320,
        dynamic_effect::construct(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base, LIGHT_VTABLE);
    for offset in (0xc8u32..=0xe8).step_by(4) {
        e.mem.set_f32(base.wrapping_add(offset), 0.0);
    }
    e.mem.set_u32(base.wrapping_add(FIELD_RENDERER_DATA), 0);
    for offset in (FIELD_DIMMER..=0xe8).step_by(4) {
        e.mem.set_f32(base.wrapping_add(offset), 1.0);
    }
    this
}

// Typed from 00a72000
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(LIGHT_RTTI)
}

/// Shared destructor body (inlined into `00a72040` by the executable).
fn destruct_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LIGHT_VTABLE);
    let listener = e.global::<u32>(LIGHT_LISTENER);
    if listener != 0 {
        e.vcall(listener, SLOT_LISTENER_NOTIFY, &args![this]);
    }
    typed_call!(
        super::FAMILY,
        0x00a6_9030,
        dynamic_effect::destruct(e, this)
    );
}

// Typed from 00a72010
pub fn destruct(e: &mut Engine, this: Ptr) {
    destruct_body(e, this);
}

// Typed from 00a72040
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), LIGHT_SIZE);
    }
    this
}

// Typed from 00a72080
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_8ea0,
        dynamic_effect::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, slot| {
        read_u32_stream(e, stream, base + FIELD_DIMMER, slot.addr());
    });
    for field in FIELD_COLORS {
        typed_call!(
            super::FAMILY,
            0x00a5_9be0,
            color::color_load_binary(e, Ptr::new(base + field), stream)
        );
    }
}

// Typed from 00a720f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_8f80,
        dynamic_effect::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, slot| {
        write_u32_stream(e, stream, base + FIELD_DIMMER, slot.addr());
    });
    for field in FIELD_COLORS {
        typed_call!(
            super::FAMILY,
            0x00a6_9780,
            color::color_save_binary(e, Ptr::new(base + field), stream)
        );
    }
}

// Typed from 00a72160
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a6_8d80,
        dynamic_effect::is_equal(e, this, other)
    ) {
        return false;
    }
    let t = this.addr();
    let o = other.addr();
    let mine = x87_load32(e.mem.u32(t + FIELD_DIMMER));
    let theirs = x87_load32(e.mem.u32(o.wrapping_add(FIELD_DIMMER)));
    if theirs != mine {
        return false;
    }
    for color in FIELD_COLORS {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                Ptr::new(t + color),
                Ptr::new(o.wrapping_add(color))
            )
        ) {
            return false;
        }
    }
    true
}

// Typed from 00a721e0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_9140,
        dynamic_effect::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, LIGHT_RTTI, strings);
    let dimmer = x87_quiet_bits(e.mem.u32(base + FIELD_DIMMER));
    let text = viewer_f32_bits(e, LABEL_DIMMER, dimmer);
    append_viewer_text(e, strings, text);
    for (field, label) in FIELD_COLORS.into_iter().zip(LABEL_COLORS) {
        let text = typed_call!(
            super::FAMILY,
            0x00a6_96c0,
            color::color_get_viewer_string(e, Ptr::new(base + field), Ptr::new(label))
        )
        .addr();
        append_viewer_text(e, strings, text);
    }
}

// Typed from 00a90010
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a6_ff10,
        camera::register_streamables(e, this, stream)
    )
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_1f50, link_object(Ptr, Ptr)),
        entry!(0x00a7_1f60, construct(Ptr) -> Ptr),
        entry!(0x00a7_2000, get_rtti() -> Ptr),
        entry!(0x00a7_2010, destruct(Ptr)),
        entry!(0x00a7_2040, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_2080, load_binary(Ptr, Ptr)),
        entry!(0x00a7_20f0, save_binary(Ptr, Ptr)),
        entry!(0x00a7_2160, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_21e0, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a9_0010, register_streamables(Ptr, Ptr) -> bool),
    ]
}
