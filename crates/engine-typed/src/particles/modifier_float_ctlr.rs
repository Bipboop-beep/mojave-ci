//! `NiPSysModifierFloatCtlr` methods (`gamebryo-046`: 7 functions).

use super::shared::push_viewer_class_name;
use super::{modifier_ctlr, FAMILY};
use crate::nimain::helpers::{assign_ref_counted, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiPSysModifierFloatCtlr` vtable, size, RTTI, `NiFloatInterpolator` RTTI and field offsets.
const VTABLE: u32 = 0x010c_0e44;
const OBJECT_SIZE: u32 = 0x40;
const RTTI: u32 = 0x0120_27f8;
const FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
const FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const STREAM_VERSION: u32 = 0xd8;
const OLD_FORMAT_VERSION: u32 = 0x0a01_0068;
const UNSET_TIME: u32 = 0x0109_6324;

/// Unconverted stream and timeline interpolator constructor callees.
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;

/// Vtable slots.
const INTERPOLATOR_UPDATE: u32 = 0x9c;
const INTERPOLATOR_IS_FLOAT: u32 = 0xa8;
const INTERPOLATOR_IS_ACTIVE: u32 = 0xd4;
const GET_TARGET_FLOAT_VALUE: u32 = 0xf0;
const SET_TARGET_FLOAT_VALUE: u32 = 0xf4;

/// Allocates a `0x40`-byte `NiPSysModifierFloatCtlr` subclass and sets its vtable.
pub(super) fn create_subclass(e: &mut Engine, vtable: u32) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c3_2d80, construct(e, Ptr::new(block)));
    e.mem.set_u32(block, vtable);
    Ptr::new(block)
}

// Typed from 00c2a090
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c3_12a0,
        crate::dispatch::methods::interlocked_decrement_destruct_2(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c32d80
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c3_1260, modifier_ctlr::construct(e, this));
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00c32de0
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00c3_12f0,
        crate::animation::floats_extra_controller::copy_members(e, this, dest, process)
    );
}

// Typed from 00c32e00
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00a3a710
pub fn interpolator_is_correct_type(
    e: &mut Engine,
    _this: Ptr,
    interpolator: Ptr,
    _unused: u32,
) -> u32 {
    e.vcall(interpolator.addr(), INTERPOLATOR_IS_FLOAT, &args![])
        .u32()
}

// Typed from 00c32da0
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused: u32) -> u32 {
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), this.addr());
        e.vcall(this.addr(), GET_TARGET_FLOAT_VALUE, &args![value]);
        let block = ni_new(e, 0x18);
        if block == 0 {
            return 0;
        }
        let pose = x87_quiet_bits(e.mem.u32(value.addr()));
        typed_call!(
            crate::animation::FAMILY,
            0x00a3_c390,
            crate::animation::float_interpolator::construct(
                e,
                Ptr::new(block),
                f32::from_bits(pose)
            )
        )
        .addr()
    })
}

// Typed from 00c32e10
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7630,
        modifier_ctlr::link_object(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= OLD_FORMAT_VERSION {
        return;
    }
    let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let block = ni_new(e, 0x18);
    let wrapped = if block == 0 {
        0
    } else {
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_c340, crate::animation::float_interpolator::construct_with_data(e, crate::word_as(block), crate::word_as(object)); registers block, object).u32()
    };
    assign_ref_counted(e, this.addr().wrapping_add(INTERPOLATOR), wrapped);
}

// Typed from 00c32e90
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _unused: u32) {
    let float_interpolator = if interpolator.is_null() {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, interpolator, FLOAT_INTERPOLATOR_RTTI)
        )
        .addr()
    };
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), interpolator.addr());
        e.vcall(this.addr(), GET_TARGET_FLOAT_VALUE, &args![value]);
        let pose = x87_quiet_bits(e.mem.u32(value.addr()));
        typed_call!(
            crate::animation::FAMILY,
            0x00a3_c500,
            crate::animation::float_interpolator::set_pose_value(
                e,
                Ptr::new(float_interpolator),
                f32::from_bits(pose)
            )
        );
    });
}

// Typed from 00c32ee0
pub fn update(e: &mut Engine, this: Ptr, time: Ptr) {
    let base = this.addr();
    if (e.mem.u16(base.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        let unset = x87_quiet_bits(e.global::<u32>(UNSET_TIME));
        e.mem.set_u32(base.wrapping_add(SCALED_TIME), unset);
    } else {
        let now = x87_quiet_bits(e.mem.u32(time.addr()));
        if typed_call!(
            crate::animation::FAMILY,
            0x00a3_6250,
            crate::animation::controllers::dont_do_update(e, this, f32::from_bits(now))
        ) {
            let interpolator = e.mem.u32(base.wrapping_add(INTERPOLATOR));
            if interpolator == 0 {
                return;
            }
            if !e
                .vcall(interpolator, INTERPOLATOR_IS_ACTIVE, &args![])
                .bool()
            {
                return;
            }
        }
    }
    let interpolator = e.mem.u32(base.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), time.addr());
        let scaled = x87_quiet_bits(e.mem.u32(base.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(base.wrapping_add(TARGET));
        let updated = e
            .vcall(
                interpolator,
                INTERPOLATOR_UPDATE,
                &args![scaled, target, value],
            )
            .bool();
        if updated {
            let result = x87_quiet_bits(e.mem.u32(value.addr()));
            e.vcall(base, SET_TARGET_FLOAT_VALUE, &args![result]);
        }
    });
}

// Typed from 00c32f60
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_15b0,
        modifier_ctlr::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}
