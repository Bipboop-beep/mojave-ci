//! `NiPSysColorModifier` update, colour-data setter, lifecycle, cloning, streaming and viewer
//! strings (`gamebryo-044`: 9 functions).

use super::shared::{copy_words, modifier_scalar_deleting_destructor, push_viewer_class_name};
use super::{modifier_base, FAMILY};
use crate::nimain::helpers::{assign_ref_counted, ni_new, release_ref};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiPSysColorModifier` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2778;
const VTABLE: u32 = 0x010b_ffe4;
const OBJECT_SIZE: u32 = 0x24;
const COLOR_DATA: u32 = 0x18;
const LO_KEY_TIME: u32 = 0x1c;
const HI_KEY_TIME: u32 = 0x20;

/// `NiColorData` field offsets.
const COLOR_DATA_COUNT: u32 = 0x08;
const COLOR_DATA_KEYS: u32 = 0x0c;
const COLOR_DATA_TYPE: u32 = 0x10;
const COLOR_DATA_SIZE: u32 = 0x14;

/// `NiPSysData` and `NiParticleInfo` field offsets read by `Update`.
const DATA_COLORS: u32 = 0x28;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFOS: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_AGE: u32 = 0x0c;
const INFO_LIFE_SPAN: u32 = 0x10;

/// Unconverted stream helper and vtable slots.
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const IS_EQUAL_SLOT: u32 = 0x5c;
const GET_VIEWER_STRINGS_SLOT: u32 = 0x60;

fn construct(e: &mut Engine, block: u32) -> Ptr {
    let this = Ptr::new(block);
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block + COLOR_DATA, 0);
    e.mem.set_u32(block + LO_KEY_TIME, 0.0f32.to_bits());
    e.mem.set_u32(block + HI_KEY_TIME, 0.0f32.to_bits());
    this
}

// Typed from 00c2cfb0
pub fn update(e: &mut Engine, this: Ptr, _time: f32, data: Ptr) {
    let base = this.addr();
    let data = data.addr();
    let mut color = e.mem.u32(data + DATA_COLORS);
    let mut info = e.mem.u32(data + DATA_INFOS);
    if color == 0 {
        return;
    }
    let active = e.mem.u16(data + DATA_ACTIVE);
    let color_data = e.mem.u32(base + COLOR_DATA);
    let key_type = e.mem.u32(color_data + COLOR_DATA_TYPE);
    let count = e.mem.u32(color_data + COLOR_DATA_COUNT);
    let size = e.mem.u8(color_data + COLOR_DATA_SIZE);
    let keys = e.mem.u32(color_data + COLOR_DATA_KEYS);
    if active == 0 {
        return;
    }
    e.with_stack(0x18, |e, locals| {
        let last_index = locals.addr();
        let result = locals.addr() + 4;
        for _ in 0..active {
            let age = x87_load32(e.mem.u32(info + INFO_AGE));
            let life_span = x87_m32(e.mem.u32(info + INFO_LIFE_SPAN));
            let mut t = x87_store32(x87_div(age, life_span));
            let low = x87_quiet_bits(e.mem.u32(base + LO_KEY_TIME));
            if !PartialOrd::lt(&x87_load32(low), &x87_load32(t)) {
                t = low;
            }
            let high = x87_quiet_bits(e.mem.u32(base + HI_KEY_TIME));
            if !PartialOrd::gt(&x87_load32(high), &x87_load32(t)) {
                t = high;
            }
            e.mem.set_u32(last_index, 0);
            typed_call!(
                crate::animation::FAMILY,
                0x00a2_96c0,
                crate::animation::color_key::gen_interp(
                    e,
                    Ptr::new(result),
                    f32::from_bits(x87_quiet_bits(t)),
                    Ptr::new(keys),
                    key_type,
                    count,
                    Ptr::new(last_index),
                    size
                )
            );
            copy_words(e, color, result, 4);
            color = color.wrapping_add(16);
            info = info.wrapping_add(INFO_SIZE);
        }
    });
}

// Typed from 00c2d0d0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let ours = e.mem.u32(this.addr() + COLOR_DATA);
    let theirs = e.mem.u32(other.addr() + COLOR_DATA);
    e.vcall(ours, IS_EQUAL_SLOT, &args![theirs]).bool()
}

// Typed from 00c2d100
pub fn set_color_data(e: &mut Engine, this: Ptr, color_data: u32) {
    let base = this.addr();
    assign_ref_counted(e, base + COLOR_DATA, color_data);
    e.mem.set_u32(base + LO_KEY_TIME, 0.0f32.to_bits());
    e.mem.set_u32(base + HI_KEY_TIME, 0.0f32.to_bits());
    let data = e.mem.u32(base + COLOR_DATA);
    if data == 0 {
        return;
    }
    let count = e.mem.u32(data + COLOR_DATA_COUNT);
    let size = u32::from(e.mem.u8(data + COLOR_DATA_SIZE));
    let keys = e.mem.u32(data + COLOR_DATA_KEYS);
    if count == 0 {
        return;
    }
    e.mem
        .set_u32(base + LO_KEY_TIME, x87_quiet_bits(e.mem.u32(keys)));
    let last = count.wrapping_sub(1).wrapping_mul(size).wrapping_add(keys);
    e.mem
        .set_u32(base + HI_KEY_TIME, x87_quiet_bits(e.mem.u32(last)));
}

// Typed from 00c2d170
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2d180
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block)
}

// Typed from 00c2d1c0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, this.cast(), stream)
    );
    let color_data = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    typed_call!(FAMILY, 0x00c2_d100, set_color_data(e, this, color_data));
}

// Typed from 00c2d1f0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let color_data = e.mem.u32(this.addr() + COLOR_DATA);
    if color_data != 0 {
        release_ref(e, color_data);
    }
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c2d240
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        construct(e, block)
    };
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let color_data = e.mem.u32(this.addr() + COLOR_DATA);
    typed_call!(FAMILY, 0x00c2_d100, set_color_data(e, clone, color_data));
    clone
}

// Typed from 00c2d2a0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let color_data = e.mem.u32(this.addr() + COLOR_DATA);
    e.vcall(color_data, GET_VIEWER_STRINGS_SLOT, &args![strings]);
}
