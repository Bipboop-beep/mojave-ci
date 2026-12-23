//! Nine `NiPSysModifierFloatCtlr` emitter/field/gravity/rotation property controllers
//! (`gamebryo-045`: 35 functions).

use super::emitter_float_ctlrs::{
    create_clone, get_target_float, get_viewer_strings, set_target_float,
};
use super::shared::interp_target_modifier_is;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_store32};
use engine_core::Engine;

/// Controller modifier pointer (+0x3c) and controlled target float offsets.
const MODIFIER_OFFSET: u32 = 0x3c;
const OFF_EMITTER_SPEED: u32 = 0x18;
const OFF_FIELD_MAGNITUDE: u32 = 0x1c;
const OFF_FIELD_MAX_DISTANCE: u32 = 0x28;
const OFF_FIELD_MAX_DISTANCE_SQR: u32 = 0x2c;

/// Target modifier RTTI records tested by `InterpTargetIsCorrectType`.
const FIELD_MODIFIER_RTTI: u32 = 0x0120_27e0;
const GRAVITY_MODIFIER_RTTI: u32 = 0x0120_2548;
const ROTATION_MODIFIER_RTTI: u32 = 0x0120_2528;

/// Controller RTTI records and vtables.
const EMITTER_SPEED_RTTI: u32 = 0x0120_2728;
const EMITTER_SPEED_VTABLE: u32 = 0x010b_f654;
const FIELD_ATTENUATION_RTTI: u32 = 0x0120_2720;
const FIELD_ATTENUATION_VTABLE: u32 = 0x010b_f554;
const FIELD_MAGNITUDE_RTTI: u32 = 0x0120_2718;
const FIELD_MAGNITUDE_VTABLE: u32 = 0x010b_f454;
const FIELD_MAX_DISTANCE_RTTI: u32 = 0x0120_2710;
const FIELD_MAX_DISTANCE_VTABLE: u32 = 0x010b_f354;
const GRAVITY_STRENGTH_RTTI: u32 = 0x0120_2700;
const GRAVITY_STRENGTH_VTABLE: u32 = 0x010b_f1ac;
const INITIAL_ROT_ANGLE_RTTI: u32 = 0x0120_26f0;
const INITIAL_ROT_ANGLE_VTABLE: u32 = 0x010b_efbc;
const INITIAL_ROT_ANGLE_VAR_RTTI: u32 = 0x0120_26e8;
const INITIAL_ROT_ANGLE_VAR_VTABLE: u32 = 0x010b_eebc;
const INITIAL_ROT_SPEED_RTTI: u32 = 0x0120_26e0;
const INITIAL_ROT_SPEED_VTABLE: u32 = 0x010b_edbc;
const INITIAL_ROT_SPEED_VAR_RTTI: u32 = 0x0120_26d8;
const INITIAL_ROT_SPEED_VAR_VTABLE: u32 = 0x010b_ecbc;

// ---- NiPSysEmitterSpeedCtlr (5) ----

// Typed from 00c2b360
pub fn emitter_speed_get_rtti(_e: &mut Engine) -> u32 {
    EMITTER_SPEED_RTTI
}

// Typed from 00c2b370
pub fn emitter_speed_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_EMITTER_SPEED, value);
}

// Typed from 00c29fa0
pub fn emitter_speed_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_EMITTER_SPEED, value);
}

// Typed from 00c2b380
pub fn emitter_speed_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, EMITTER_SPEED_VTABLE)
}

// Typed from 00c2b3d0
pub fn emitter_speed_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, EMITTER_SPEED_RTTI);
}

// ---- NiPSysFieldAttenuationCtlr (4) ----

// Typed from 00c2b230
pub fn field_attenuation_get_rtti(_e: &mut Engine) -> u32 {
    FIELD_ATTENUATION_RTTI
}

// Typed from 00c2b240
pub fn field_attenuation_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, FIELD_ATTENUATION_VTABLE)
}

// Typed from 00c2b290
pub fn field_attenuation_interp_target_is_correct_type(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
) -> bool {
    interp_target_modifier_is(e, this, target, FIELD_MODIFIER_RTTI)
}

// Typed from 00c2b2e0
pub fn field_attenuation_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, FIELD_ATTENUATION_RTTI);
}

// ---- NiPSysFieldMagnitudeCtlr (5) ----

// Typed from 00c2b140
pub fn field_magnitude_get_rtti(_e: &mut Engine) -> u32 {
    FIELD_MAGNITUDE_RTTI
}

// Typed from 00c29ea0
pub fn field_magnitude_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_FIELD_MAGNITUDE, value);
}

// Typed from 00c2b150
pub fn field_magnitude_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_FIELD_MAGNITUDE, value);
}

// Typed from 00c2b160
pub fn field_magnitude_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, FIELD_MAGNITUDE_VTABLE)
}

// Typed from 00c2b1b0
pub fn field_magnitude_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, FIELD_MAGNITUDE_RTTI);
}

// ---- NiPSysFieldMaxDistanceCtlr (4) ----

// Typed from 00c2b040
pub fn field_max_distance_get_rtti(_e: &mut Engine) -> u32 {
    FIELD_MAX_DISTANCE_RTTI
}

// Typed from 00c2b050
pub fn field_max_distance_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    let modifier = e.mem.u32(this.addr().wrapping_add(MODIFIER_OFFSET));
    let distance = x87_load32(value.to_bits());
    e.mem.set_u32(
        modifier.wrapping_add(OFF_FIELD_MAX_DISTANCE),
        x87_store32(distance),
    );
    e.mem.set_u32(
        modifier.wrapping_add(OFF_FIELD_MAX_DISTANCE_SQR),
        x87_store32(x87_mul(distance, distance)),
    );
}

// Typed from 00c2b070
pub fn field_max_distance_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, FIELD_MAX_DISTANCE_VTABLE)
}

// Typed from 00c2b0c0
pub fn field_max_distance_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, FIELD_MAX_DISTANCE_RTTI);
}

// ---- NiPSysGravityStrengthCtlr (4) ----

// Typed from 00c2a8a0
pub fn gravity_strength_get_rtti(_e: &mut Engine) -> u32 {
    GRAVITY_STRENGTH_RTTI
}

// Typed from 00c2a8c0
pub fn gravity_strength_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, GRAVITY_STRENGTH_VTABLE)
}

// Typed from 00c2a910
pub fn gravity_strength_interp_target_is_correct_type(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
) -> bool {
    interp_target_modifier_is(e, this, target, GRAVITY_MODIFIER_RTTI)
}

// Typed from 00c2a960
pub fn gravity_strength_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, GRAVITY_STRENGTH_RTTI);
}

// ---- NiPSysInitialRotAngleCtlr (4) ----

// Typed from 00c2a1a0
pub fn initial_rot_angle_get_rtti(_e: &mut Engine) -> u32 {
    INITIAL_ROT_ANGLE_RTTI
}

// Typed from 00c2a1c0
pub fn initial_rot_angle_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, INITIAL_ROT_ANGLE_VTABLE)
}

// Typed from 00c2a210
pub fn initial_rot_angle_interp_target_is_correct_type(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
) -> bool {
    interp_target_modifier_is(e, this, target, ROTATION_MODIFIER_RTTI)
}

// Typed from 00c2a260
pub fn initial_rot_angle_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, INITIAL_ROT_ANGLE_RTTI);
}

// ---- NiPSysInitialRotAngleVarCtlr (3) ----

// Typed from 00c2a080
pub fn initial_rot_angle_var_get_rtti(_e: &mut Engine) -> u32 {
    INITIAL_ROT_ANGLE_VAR_RTTI
}

// Typed from 00c2a0c0
pub fn initial_rot_angle_var_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, INITIAL_ROT_ANGLE_VAR_VTABLE)
}

// Typed from 00c2a110
pub fn initial_rot_angle_var_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, INITIAL_ROT_ANGLE_VAR_RTTI);
}

// ---- NiPSysInitialRotSpeedCtlr (3) ----

// Typed from 00c29f90
pub fn initial_rot_speed_get_rtti(_e: &mut Engine) -> u32 {
    INITIAL_ROT_SPEED_RTTI
}

// Typed from 00c29fb0
pub fn initial_rot_speed_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, INITIAL_ROT_SPEED_VTABLE)
}

// Typed from 00c2a000
pub fn initial_rot_speed_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, INITIAL_ROT_SPEED_RTTI);
}

// ---- NiPSysInitialRotSpeedVarCtlr (3) ----

// Typed from 00c29e90
pub fn initial_rot_speed_var_get_rtti(_e: &mut Engine) -> u32 {
    INITIAL_ROT_SPEED_VAR_RTTI
}

// Typed from 00c29eb0
pub fn initial_rot_speed_var_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, INITIAL_ROT_SPEED_VAR_VTABLE)
}

// Typed from 00c29f00
pub fn initial_rot_speed_var_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, INITIAL_ROT_SPEED_VAR_RTTI);
}
