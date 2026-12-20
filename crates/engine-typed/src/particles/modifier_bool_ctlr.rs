//! `NiPSysModifierBoolCtlr` methods (`gamebryo-046`: 10 functions).

use super::shared::push_viewer_class_name;
use super::{modifier_ctlr, FAMILY};
use crate::nimain::helpers::{assign_ref_counted, ni_new};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysModifierBoolCtlr` vtable, RTTI, `NiBoolInterpolator` RTTI and layout constants.
const VTABLE: u32 = 0x010c_0d2c;
const RTTI: u32 = 0x0120_27f0;
const BOOL_INTERPOLATOR_RTTI: u32 = 0x011f_404c;
const INTERPOLATOR: u32 = 0x34;
const STREAM_VERSION: u32 = 0xd8;
const VERSION_INTERPOLATOR_LINK: u32 = 0x0a01_0068;

/// Vtable slots.
const INTERPOLATOR_IS_BOOL: u32 = 0xa4;
const GET_TARGET_BOOL_VALUE: u32 = 0xf0;

// Typed from 00c32b60
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c3_1260, modifier_ctlr::construct(e, this));
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00c32be0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00a41220
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7130,
        modifier_ctlr::save_binary(e, this, stream)
    );
}

// Typed from 00a44cd0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00a5_7780,
        modifier_ctlr::register_streamables(e, this, stream)
    )
}

// Typed from 00c32df0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(FAMILY, 0x00c3_13a0, modifier_ctlr::is_equal(e, this, other))
}

// Typed from 00a4fbd0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_71a0,
        modifier_ctlr::load_binary(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) < VERSION_INTERPOLATOR_LINK {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_45b0,
            crate::nimain::stream::read_link_id(e, stream.cast())
        );
    }
}

// Typed from 00c32bf0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7630,
        modifier_ctlr::link_object(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= VERSION_INTERPOLATOR_LINK {
        return;
    }
    let data = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    let block = ni_new(e, 0x20);
    let interpolator = if block == 0 {
        0
    } else {
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_2f00,
            crate::animation::bool_timeline::construct_with_data(e, Ptr::new(block), data)
        )
        .addr()
    };
    assign_ref_counted(e, this.addr().wrapping_add(INTERPOLATOR), interpolator);
}

// Typed from 00c32b80
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused: u32) -> u32 {
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), this.addr());
        e.vcall(this.addr(), GET_TARGET_BOOL_VALUE, &args![value]);
        let block = ni_new(e, 0x18);
        if block == 0 {
            return 0;
        }
        let word = e.mem.u32(value.addr());
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_32d0,
            crate::animation::bool_interp::construct_with_value(e, Ptr::new(block), crate::word_as(word));
            words block, word
        )
        .addr()
    })
}

// Typed from 00c32bc0
pub fn interpolator_is_correct_type(
    e: &mut Engine,
    _this: Ptr,
    interpolator: Ptr,
    _unused: u32,
) -> u32 {
    e.vcall(interpolator.addr(), INTERPOLATOR_IS_BOOL, &args![])
        .u32()
}

// Typed from 00c32c70
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _unused: u32) {
    let bool_interpolator = if interpolator.is_null() {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, interpolator, BOOL_INTERPOLATOR_RTTI)
        )
        .addr()
    };
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), interpolator.addr());
        e.vcall(this.addr(), GET_TARGET_BOOL_VALUE, &args![value]);
        let word = e.mem.u32(value.addr());
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_31a0,
            crate::animation::bool_interp::set_pose_value(e, Ptr::new(bool_interpolator), crate::word_as(word));
            words bool_interpolator, word
        );
    });
}

// Typed from 00c32d30
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_15b0,
        modifier_ctlr::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}
