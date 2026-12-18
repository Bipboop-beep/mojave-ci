//! `NiPSysEmitter` constructor, destructor, streaming, equality and viewer strings
//! (`gamebryo-044`: 7 functions).

use super::shared::{
    modifier_scalar_deleting_destructor, push_viewer_class_name, push_viewer_string, stream_read,
    stream_write,
};
use super::{modifier_base, FAMILY};
use crate::nimain::helpers::{empty_fixed_string, name_release, viewer_f32_bits};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiPSysEmitter` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2540;
const VTABLE: u32 = 0x010b_de84;
const OBJECT_SIZE: u32 = 0x54;
const SPEED: u32 = 0x18;
const SPEED_VAR: u32 = 0x1c;
const DECLINATION: u32 = 0x20;
const DECLINATION_VAR: u32 = 0x24;
const PLANAR_ANGLE: u32 = 0x28;
const PLANAR_ANGLE_VAR: u32 = 0x2c;
const INITIAL_COLOR: u32 = 0x30;
const INITIAL_RADIUS: u32 = 0x40;
const RADIUS_VAR: u32 = 0x44;
const LIFE_SPAN: u32 = 0x48;
const LIFE_SPAN_VAR: u32 = 0x4c;
const SCALE: u32 = 0x50;

/// Stream file-version field and radius-variation version threshold (`10.3.0.2`).
const STREAM_VERSION: u32 = 0xd8;
const VERSION_RADIUS_VAR: u32 = 0x0a03_0002;

/// Unconverted `NiFixedString` constructor from C string.
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;

/// Viewer-string labels for `NiPSysEmitter` fields.
const LABEL_SPEED: u32 = 0x0104_4b18;
const LABEL_SPEED_VAR: u32 = 0x010b_dfd0;
const LABEL_DECLINATION: u32 = 0x010b_dfc4;
const LABEL_DECLINATION_VAR: u32 = 0x010b_dfac;
const LABEL_PLANAR_ANGLE: u32 = 0x010b_df9c;
const LABEL_PLANAR_ANGLE_VAR: u32 = 0x010b_df84;
const LABEL_INITIAL_COLOR: u32 = 0x010b_df74;
const LABEL_INITIAL_RADIUS: u32 = 0x010b_df64;
const LABEL_RADIUS_VAR: u32 = 0x010b_df50;
const LABEL_LIFE_SPAN: u32 = 0x010b_df44;
const LABEL_LIFE_SPAN_VAR: u32 = 0x010b_df30;

const FLOATS_BEFORE_COLOR: [u32; 6] = [
    SPEED,
    SPEED_VAR,
    DECLINATION,
    DECLINATION_VAR,
    PLANAR_ANGLE,
    PLANAR_ANGLE_VAR,
];
const FLOATS_AFTER_COLOR: [u32; 4] = [INITIAL_RADIUS, RADIUS_VAR, LIFE_SPAN, LIFE_SPAN_VAR];

// Typed from 00c21fd0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c21fe0
#[allow(clippy::too_many_arguments)]
pub fn construct_with_settings(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    order: u32,
    speed: f32,
    speed_var: f32,
    declination: f32,
    declination_var: f32,
    planar_angle: f32,
    planar_angle_var: f32,
    color_r: u32,
    color_g: u32,
    color_b: u32,
    color_a: u32,
    initial_radius: f32,
    life_span: f32,
    life_span_var: f32,
    radius_var: f32,
) -> Ptr {
    let handle = if name == 0 {
        empty_fixed_string(e)
    } else {
        e.call(FIXED_STRING_FROM_TEXT, &args![name]).u32()
    };
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), handle);
        typed_call!(
            FAMILY,
            0x00c3_16a0,
            modifier_base::construct_named(e, this.cast(), local, order)
        );
        let held = e.mem.u32(local.addr());
        name_release(e, held);
    });
    let base = this.addr();
    e.mem.set_u32(base + SPEED, x87_quiet_bits(speed.to_bits()));
    e.mem
        .set_u32(base + SPEED_VAR, x87_quiet_bits(speed_var.to_bits()));
    e.mem
        .set_u32(base + DECLINATION, x87_quiet_bits(declination.to_bits()));
    e.mem.set_u32(
        base + DECLINATION_VAR,
        x87_quiet_bits(declination_var.to_bits()),
    );
    e.mem
        .set_u32(base + PLANAR_ANGLE, x87_quiet_bits(planar_angle.to_bits()));
    e.mem.set_u32(
        base + PLANAR_ANGLE_VAR,
        x87_quiet_bits(planar_angle_var.to_bits()),
    );
    e.mem.set_u32(base + INITIAL_COLOR, color_r);
    e.mem.set_u32(base + INITIAL_COLOR + 4, color_g);
    e.mem.set_u32(base + INITIAL_COLOR + 8, color_b);
    e.mem.set_u32(base + INITIAL_COLOR + 12, color_a);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(
        base + INITIAL_RADIUS,
        x87_quiet_bits(initial_radius.to_bits()),
    );
    e.mem
        .set_u32(base + RADIUS_VAR, x87_quiet_bits(radius_var.to_bits()));
    e.mem
        .set_u32(base + LIFE_SPAN, x87_quiet_bits(life_span.to_bits()));
    e.mem.set_u32(
        base + LIFE_SPAN_VAR,
        x87_quiet_bits(life_span_var.to_bits()),
    );
    e.mem.set_u32(base + SCALE, 1.0f32.to_bits());
    this
}

// Typed from 00c220a0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c223b0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    let base = this.addr();
    let stream_addr = stream.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        for off in FLOATS_BEFORE_COLOR {
            stream_read(e, stream_addr, base + off, 4, 4, slot);
        }
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_9800,
            crate::nimain::color::color_a_load_binary(e, Ptr::new(base + INITIAL_COLOR), stream)
        );
        stream_read(e, stream_addr, base + INITIAL_RADIUS, 4, 4, slot);
        if e.mem.u32(stream_addr + STREAM_VERSION) >= VERSION_RADIUS_VAR {
            stream_read(e, stream_addr, base + RADIUS_VAR, 4, 4, slot);
        }
        stream_read(e, stream_addr, base + LIFE_SPAN, 4, 4, slot);
        stream_read(e, stream_addr, base + LIFE_SPAN_VAR, 4, 4, slot);
    });
}

// Typed from 00c22530
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    let base = this.addr();
    let stream_addr = stream.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        for off in FLOATS_BEFORE_COLOR {
            stream_write(e, stream_addr, base + off, 4, slot);
        }
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_98a0,
            crate::nimain::color::color_a_save_binary(e, Ptr::new(base + INITIAL_COLOR), stream)
        );
        for off in FLOATS_AFTER_COLOR {
            stream_write(e, stream_addr, base + off, 4, slot);
        }
    });
}

// Typed from 00c226a0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let a = this.addr();
    let b = other.addr();
    for off in FLOATS_BEFORE_COLOR {
        if x87_m32(e.mem.u32(a + off)) != x87_m32(e.mem.u32(b + off)) {
            return false;
        }
    }
    let color_unequal = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4c90,
        crate::cell_refs::operations::bgsprimitive_query(
            e,
            Ptr::new(b + INITIAL_COLOR),
            Ptr::new(a + INITIAL_COLOR)
        )
    );
    if color_unequal & 0xff != 0 {
        return false;
    }
    for off in FLOATS_AFTER_COLOR {
        if x87_m32(e.mem.u32(a + off)) != x87_m32(e.mem.u32(b + off)) {
            return false;
        }
    }
    true
}

// Typed from 00c22780
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    for (label, off) in [
        (LABEL_SPEED, SPEED),
        (LABEL_SPEED_VAR, SPEED_VAR),
        (LABEL_DECLINATION, DECLINATION),
        (LABEL_DECLINATION_VAR, DECLINATION_VAR),
        (LABEL_PLANAR_ANGLE, PLANAR_ANGLE),
        (LABEL_PLANAR_ANGLE_VAR, PLANAR_ANGLE_VAR),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base + off));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
    let color_text = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9720,
        crate::nimain::color::color_a_get_viewer_string(
            e,
            Ptr::new(base + INITIAL_COLOR),
            Ptr::new(LABEL_INITIAL_COLOR)
        )
    )
    .addr();
    push_viewer_string(e, strings, color_text);
    for (label, off) in [
        (LABEL_INITIAL_RADIUS, INITIAL_RADIUS),
        (LABEL_RADIUS_VAR, RADIUS_VAR),
        (LABEL_LIFE_SPAN, LIFE_SPAN),
        (LABEL_LIFE_SPAN_VAR, LIFE_SPAN_VAR),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base + off));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
}
