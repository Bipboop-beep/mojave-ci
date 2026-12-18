//! Three `NiPSysModifierFloatCtlr` air-field property controllers (`AirFriction`,
//! `InheritVelocity`, `Spread`; `gamebryo-042`: 21 functions).

use super::emitter_float_ctlrs::{create_clone, get_target_float, get_viewer_strings};
use super::shared::rtti_inherits;
use super::{modifier_bool_ctlr, modifier_ctlr, modifier_float_ctlr, particle_system, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{typed_call, Engine};

/// Field offsets on `NiPSysModifierCtlr` and `NiPSysAirFieldModifier`.
const MODIFIER_NAME_OFFSET: u32 = 0x38;
const MODIFIER_OFFSET: u32 = 0x3c;
const OFF_AIR_FRICTION: u32 = 0x58;
const OFF_INHERIT_VELOCITY: u32 = 0x5c;
const OFF_SPREAD: u32 = 0x64;

/// Clamping bounds (`0.0` and `1.0` as doubles in `.rdata`).
const LOWER_BOUND: u32 = 0x0101_2060;
const UPPER_BOUND: u32 = 0x0101_2070;

/// RTTI records and vtables.
const AIR_FIELD_MODIFIER_RTTI: u32 = 0x0120_27a8;
const AIR_FRICTION_RTTI: u32 = 0x0120_27b8;
const AIR_FRICTION_VTABLE: u32 = 0x010c_06e4;
const INHERIT_VELOCITY_RTTI: u32 = 0x0120_27b0;
const INHERIT_VELOCITY_VTABLE: u32 = 0x010c_05e4;
const SPREAD_RTTI: u32 = 0x0120_27a0;
const SPREAD_VTABLE: u32 = 0x010c_03cc;

fn set_clamped_target_float(e: &mut Engine, this: Ptr, field_off: u32, value: f32) {
    let modifier = e.mem.u32(this.addr().wrapping_add(MODIFIER_OFFSET));
    let mut slot = x87_quiet_bits(value.to_bits());
    if x87_load32(value.to_bits()) < e.global::<f64>(LOWER_BOUND) {
        slot = 0.0f32.to_bits();
    }
    if x87_load32(slot) > e.global::<f64>(UPPER_BOUND) {
        slot = 1.0f32.to_bits();
    }
    e.mem.set_u32(modifier.wrapping_add(field_off), slot);
}

// ---- NiPSysAirFieldAirFrictionCtlr ----

// Typed from 00c307c0
pub fn air_friction_get_rtti(_e: &mut Engine) -> u32 {
    AIR_FRICTION_RTTI
}

// Typed from 00c29e80
pub fn air_friction_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_fbd0,
        modifier_bool_ctlr::load_binary(e, this, stream)
    );
}

// Typed from 00c29f80
pub fn air_friction_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00a4_4cd0,
        modifier_bool_ctlr::register_streamables(e, this, stream)
    )
}

// Typed from 00c2a190
pub fn air_friction_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c3_2df0,
        modifier_bool_ctlr::is_equal(e, this, other)
    )
}

// Typed from 00c2b450
pub fn air_friction_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_2e10,
        modifier_float_ctlr::link_object(e, this, stream)
    );
}

// Typed from 00c2b8a0
pub fn air_friction_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a4_1220,
        modifier_bool_ctlr::save_binary(e, this, stream)
    );
}

// Typed from 00c307d0
pub fn air_friction_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_AIR_FRICTION, value);
}

// Typed from 00c307e0
pub fn air_friction_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_clamped_target_float(e, this, OFF_AIR_FRICTION, value);
}

// Typed from 00c30830
pub fn air_friction_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, AIR_FRICTION_VTABLE)
}

// Typed from 00c306f0
pub fn air_friction_interp_target_is_correct_type(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1530,
        modifier_ctlr::interp_target_is_correct_type(e, this, target)
    ) {
        return false;
    }
    let name = this.addr().wrapping_add(MODIFIER_NAME_OFFSET);
    let modifier = typed_call!(
        FAMILY,
        0x00c1_b0f0,
        particle_system::find_modifier_by_name(e, target.cast(), Ptr::new(name))
    );
    if modifier == 0 {
        return false;
    }
    rtti_inherits(e, modifier, AIR_FIELD_MODIFIER_RTTI)
}

// Typed from 00c30880
pub fn air_friction_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, AIR_FRICTION_RTTI);
}

// ---- NiPSysAirFieldInheritVelocityCtlr ----

// Typed from 00c30630
pub fn inherit_velocity_get_rtti(_e: &mut Engine) -> u32 {
    INHERIT_VELOCITY_RTTI
}

// Typed from 00c30640
pub fn inherit_velocity_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_INHERIT_VELOCITY, value);
}

// Typed from 00c30650
pub fn inherit_velocity_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_clamped_target_float(e, this, OFF_INHERIT_VELOCITY, value);
}

// Typed from 00c306a0
pub fn inherit_velocity_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, INHERIT_VELOCITY_VTABLE)
}

// Typed from 00c30740
pub fn inherit_velocity_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, INHERIT_VELOCITY_RTTI);
}

// ---- NiPSysAirFieldSpreadCtlr ----

// Typed from 00c2f3d0
pub fn spread_get_rtti(_e: &mut Engine) -> u32 {
    SPREAD_RTTI
}

// Typed from 00c2f3e0
pub fn spread_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_SPREAD, value);
}

// Typed from 00c2f3f0
pub fn spread_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_clamped_target_float(e, this, OFF_SPREAD, value);
}

// Typed from 00c2f440
pub fn spread_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, SPREAD_VTABLE)
}

// Typed from 00c2f490
pub fn spread_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, SPREAD_RTTI);
}
