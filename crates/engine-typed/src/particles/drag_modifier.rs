//! `NiPSysDragModifier` lifecycle, update, cloning, streaming, equality and viewer strings
//! (`gamebryo-044`: 10 functions).

use super::shared::{
    copy_words, field_in_system_space, modifier_scalar_deleting_destructor, push_viewer_class_name,
    push_viewer_string, stream_read, stream_write,
};
use super::{modifier_base, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_f32_bits, viewer_str};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysDragModifier` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2768;
const VTABLE: u32 = 0x010b_fe44;
const OBJECT_SIZE: u32 = 0x34;
const DRAG_OBJ: u32 = 0x18;
const DRAG_AXIS: u32 = 0x1c;
const PERCENTAGE: u32 = 0x28;
const RANGE: u32 = 0x2c;
const FALLOFF: u32 = 0x30;

/// Constructor default globals and update constants.
const DEFAULT_AXIS: u32 = 0x011a_946c;
const DEFAULT_PERCENTAGE: u32 = 0x0101_81bc;
const DEFAULT_RANGE: u32 = 0x010b_fe38;
const TIME_STEP: u32 = 0x010b_fee8;
const ONE_F64: u32 = 0x0101_2070;

/// `NiObjectNET`, `NiPSysData`, `NiParticleInfo` and `NiTransform` offsets.
const OBJECT_NAME: u32 = 0x08;
const DATA_VERTICES: u32 = 0x20;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFOS: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;
const TRANSLATION: u32 = 0x24;

const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;
const IS_EQUAL_SLOT: u32 = 0x5c;

/// Viewer-string labels and `"None"` text.
const LABEL_DRAG_OBJECT: u32 = 0x010b_ff18;
const LABEL_DRAG_AXIS: u32 = 0x010b_ff0c;
const LABEL_PERCENTAGE: u32 = 0x010b_ff00;
const LABEL_RANGE: u32 = 0x0106_2600;
const LABEL_FALLOFF: u32 = 0x010b_fef0;
const TEXT_NONE: u32 = 0x0102_909c;

fn squared_length(v: [f64; 3]) -> f64 {
    let xx = x87_mul(v[0], v[0]);
    let yy = x87_mul(v[1], v[1]);
    let zz = x87_mul(v[2], v[2]);
    x87_add(x87_add(yy, xx), zz)
}

// Typed from 00c23cf0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c2c030
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    let percentage = x87_quiet_bits(e.global::<u32>(DEFAULT_PERCENTAGE));
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + DRAG_OBJ, 0);
    for word in 0..3u32 {
        let value = e.global::<u32>(DEFAULT_AXIS + 4 * word);
        e.mem.set_u32(base + DRAG_AXIS + 4 * word, value);
    }
    e.mem.set_u32(base + PERCENTAGE, percentage);
    let range = x87_quiet_bits(e.global::<u32>(DEFAULT_RANGE));
    e.mem.set_u32(base + RANGE, range);
    e.mem.set_u32(base + FALLOFF, range);
    this
}

// Typed from 00c2c080
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c2_c030, construct(e, Ptr::new(block)))
}

// Typed from 00c2c0a0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2c0b0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c2_c030, construct(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    copy_words(e, clone.addr() + DRAG_AXIS, this.addr() + DRAG_AXIS, 3);
    for off in [PERCENTAGE, RANGE, FALLOFF] {
        let value = x87_quiet_bits(e.mem.u32(this.addr() + off));
        e.mem.set_u32(clone.addr() + off, value);
    }
    clone
}

// Typed from 00c2c170
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    let base = this.addr();
    if !PartialOrd::lt(&0.0, &x87_m32(e.mem.u32(base + PERCENTAGE))) {
        return;
    }
    let data = data.addr();
    if e.mem.u16(data + DATA_ACTIVE) == 0 || e.mem.u32(base + DRAG_OBJ) == 0 {
        return;
    }
    e.with_stack(0x100, |e, locals| {
        let drag_world = locals.addr();
        let system_world = locals.addr() + 0x40;
        let inverse = locals.addr() + 0x80;
        let turned = locals.addr() + 0xc0;
        let axis_slot = locals.addr() + 0xd0;
        field_in_system_space(e, base, drag_world, system_world, inverse);
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                Ptr::new(system_world),
                Ptr::new(turned),
                Ptr::new(base + DRAG_AXIS)
            )
        )
        .addr();
        copy_words(e, axis_slot, result, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(axis_slot))
        );
        let axis = [
            e.mem.u32(axis_slot),
            e.mem.u32(axis_slot + 4),
            e.mem.u32(axis_slot + 8),
        ]
        .map(x87_load32);
        let length_squared = x87_store32(squared_length(axis));
        let falloff = e.mem.u32(base + FALLOFF);
        let range = e.mem.u32(base + RANGE);
        let span = x87_store32(x87_sub(x87_load32(falloff), x87_m32(range)));
        let origin = [
            e.mem.u32(system_world + TRANSLATION),
            e.mem.u32(system_world + TRANSLATION + 4),
            e.mem.u32(system_world + TRANSLATION + 8),
        ];
        let mut index: u16 = 0;
        while index < e.mem.u16(data + DATA_ACTIVE) {
            let vertex = e
                .mem
                .u32(data + DATA_VERTICES)
                .wrapping_add(u32::from(index) * 12);
            let position = [
                e.mem.u32(vertex),
                e.mem.u32(vertex + 4),
                e.mem.u32(vertex + 8),
            ];
            let info = e
                .mem
                .u32(data + DATA_INFOS)
                .wrapping_add(u32::from(index) * INFO_SIZE);
            let offset: [f64; 3] = std::array::from_fn(|i| {
                x87_load32(x87_store32(x87_sub(
                    x87_load32(position[i]),
                    x87_m32(origin[i]),
                )))
            });
            let squared = x87_store32(squared_length(offset));
            let root = typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, x87_load32(squared))
            );
            let mut distance = x87_store32(x87_load32(x87_store32(root)));
            let mut strength = x87_quiet_bits(e.mem.u32(base + PERCENTAGE));
            let elapsed = x87_sub(
                x87_load32(time.to_bits()),
                x87_m32(e.mem.u32(info + INFO_LAST_UPDATE)),
            );
            let elapsed = x87_store32(x87_div(elapsed, e.global::<f64>(TIME_STEP)));
            let range = e.mem.u32(base + RANGE);
            let loaded = x87_load32(distance);
            if x87_load32(range) < loaded {
                let falloff = x87_load32(e.mem.u32(base + FALLOFF));
                if falloff <= loaded {
                    index = index.wrapping_add(1);
                    continue;
                }
                distance = x87_store32(x87_sub(loaded, x87_m32(range)));
                let ratio = x87_div(x87_load32(distance), x87_m32(span));
                let scale = x87_sub(1.0, ratio);
                strength = x87_store32(x87_mul(scale, x87_m32(strength)));
            }
            let velocity =
                [e.mem.u32(info), e.mem.u32(info + 4), e.mem.u32(info + 8)].map(x87_load32);
            let xy = x87_add(x87_mul(velocity[1], axis[1]), x87_mul(velocity[0], axis[0]));
            let dot = x87_store32(x87_add(x87_mul(velocity[2], axis[2]), xy));
            let elapsed = x87_load32(elapsed);
            let strength = x87_load32(strength);
            let scaled = x87_mul(elapsed, strength);
            let factor = if scaled > e.global::<f64>(ONE_F64) {
                let ratio = x87_div(-x87_load32(dot), x87_m32(length_squared));
                x87_load32(x87_store32(ratio))
            } else {
                let negated = x87_mul(elapsed, -strength);
                let ratio = x87_div(x87_load32(dot), x87_m32(length_squared));
                x87_load32(x87_store32(x87_mul(negated, ratio)))
            };
            let change = [
                x87_store32(x87_mul(axis[0], factor)),
                x87_store32(x87_mul(axis[1], factor)),
                x87_store32(x87_mul(axis[2], factor)),
            ];
            let x = x87_add(x87_load32(change[0]), x87_m32(e.mem.u32(info)));
            e.mem.set_u32(info, x87_store32(x));
            let y = x87_add(x87_load32(e.mem.u32(info + 4)), x87_m32(change[1]));
            e.mem.set_u32(info + 4, x87_store32(y));
            let z = x87_add(x87_load32(e.mem.u32(info + 8)), x87_m32(change[2]));
            e.mem.set_u32(info + 8, x87_store32(z));
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00c2c450
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(stream_addr))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, Ptr::new(base + DRAG_AXIS), stream)
    );
    e.with_stack(4, |e, slot| {
        for off in [PERCENTAGE, RANGE, FALLOFF] {
            stream_read(e, stream_addr, base + off, 4, 4, slot.addr());
        }
    });
}

// Typed from 00c2c4f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    let drag_object = e.mem.u32(base + DRAG_OBJ);
    e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![drag_object]);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(base + DRAG_AXIS), stream)
    );
    e.with_stack(4, |e, slot| {
        for off in [PERCENTAGE, RANGE, FALLOFF] {
            stream_write(e, stream.addr(), base + off, 4, slot.addr());
        }
    });
}

// Typed from 00c2c590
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
    let ours = e.mem.u32(a + DRAG_OBJ);
    let theirs = e.mem.u32(b + DRAG_OBJ);
    if ours != 0 {
        if theirs == 0 || !e.vcall(ours, IS_EQUAL_SLOT, &args![theirs]).bool() {
            return false;
        }
    } else if theirs != 0 {
        return false;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(b + DRAG_AXIS),
            Ptr::new(a + DRAG_AXIS)
        )
    ) {
        return false;
    }
    for off in [PERCENTAGE, RANGE, FALLOFF] {
        if x87_m32(e.mem.u32(a + off)) != x87_m32(e.mem.u32(b + off)) {
            return false;
        }
    }
    true
}

// Typed from 00c2c620
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let drag_object = e.mem.u32(base + DRAG_OBJ);
    let label_text = if drag_object != 0 {
        e.mem.u32(drag_object + OBJECT_NAME)
    } else {
        TEXT_NONE
    };
    let text = viewer_str(e, LABEL_DRAG_OBJECT, Ptr::new(label_text));
    push_viewer_string(e, strings, text);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9af0,
        crate::nimain::point3::get_viewer_string(
            e,
            Ptr::new(base + DRAG_AXIS),
            Ptr::new(LABEL_DRAG_AXIS)
        )
    )
    .addr();
    push_viewer_string(e, strings, text);
    for (label, off) in [
        (LABEL_PERCENTAGE, PERCENTAGE),
        (LABEL_RANGE, RANGE),
        (LABEL_FALLOFF, FALLOFF),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base + off));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
}
