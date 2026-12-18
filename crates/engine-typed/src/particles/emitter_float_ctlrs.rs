//! Six `NiPSysModifierFloatCtlr` emitter property controllers (`Declination`, `DeclinationVar`,
//! `InitialRadius`, `LifeSpan`, `PlanarAngle`, `PlanarAngleVar`; `gamebryo-044`: 30 functions).

use super::shared::push_viewer_class_name;
use super::{modifier_float_ctlr, FAMILY};
use crate::nimain::helpers::ni_new;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

/// `NiPSysModifierCtlr::m_pkModifier` (+0x3c) and `NiPSysModifierFloatCtlr` object size (`0x40`).
const MODIFIER_OFFSET: u32 = 0x3c;
const OBJECT_SIZE: u32 = 0x40;

/// `NiPSysEmitter` field offsets controlled by the six controllers.
const OFF_DECLINATION: u32 = 0x20;
const OFF_DECLINATION_VAR: u32 = 0x24;
const OFF_PLANAR_ANGLE: u32 = 0x28;
const OFF_PLANAR_ANGLE_VAR: u32 = 0x2c;
const OFF_INITIAL_RADIUS: u32 = 0x40;
const OFF_LIFE_SPAN: u32 = 0x48;

/// RTTI records and vtables of the six emitter float controllers.
const DECLINATION_RTTI: u32 = 0x0120_2758;
const DECLINATION_VTABLE: u32 = 0x010b_fc54;
const DECLINATION_VAR_RTTI: u32 = 0x0120_2750;
const DECLINATION_VAR_VTABLE: u32 = 0x010b_fb54;
const INITIAL_RADIUS_RTTI: u32 = 0x0120_2748;
const INITIAL_RADIUS_VTABLE: u32 = 0x010b_fa54;
const LIFE_SPAN_RTTI: u32 = 0x0120_2740;
const LIFE_SPAN_VTABLE: u32 = 0x010b_f954;
const PLANAR_ANGLE_RTTI: u32 = 0x0120_2738;
const PLANAR_ANGLE_VTABLE: u32 = 0x010b_f854;
const PLANAR_ANGLE_VAR_RTTI: u32 = 0x0120_2730;
const PLANAR_ANGLE_VAR_VTABLE: u32 = 0x010b_f754;

pub(super) fn get_target_float(e: &mut Engine, this: Ptr, field_off: u32, value: Ptr) {
    let modifier = e.mem.u32(this.addr() + MODIFIER_OFFSET);
    let bits = e.mem.u32(modifier + field_off);
    e.mem.set_u32(value.addr(), x87_quiet_bits(bits));
}

pub(super) fn set_target_float(e: &mut Engine, this: Ptr, field_off: u32, value: f32) {
    let modifier = e.mem.u32(this.addr() + MODIFIER_OFFSET);
    e.mem
        .set_u32(modifier + field_off, x87_quiet_bits(value.to_bits()));
}

pub(super) fn create_clone(e: &mut Engine, this: Ptr, process: Ptr, vtable: u32) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00c3_2d80,
            modifier_float_ctlr::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, vtable);
        Ptr::new(block)
    };
    typed_call!(
        FAMILY,
        0x00c3_2de0,
        modifier_float_ctlr::copy_members(e, this, clone, process)
    );
    clone
}

pub(super) fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr, rtti: u32) {
    typed_call!(
        FAMILY,
        0x00c3_2f60,
        modifier_float_ctlr::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, rtti);
}

// ---- NiPSysEmitterDeclinationCtlr ----

// Typed from 00c2b9a0
pub fn declination_get_rtti(_e: &mut Engine) -> u32 {
    DECLINATION_RTTI
}

// Typed from 00c2a1b0
pub fn declination_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_DECLINATION, value);
}

// Typed from 00c2b9b0
pub fn declination_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_DECLINATION, value);
}

// Typed from 00c2b9c0
pub fn declination_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, DECLINATION_VTABLE)
}

// Typed from 00c2ba10
pub fn declination_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, DECLINATION_RTTI);
}

// ---- NiPSysEmitterDeclinationVarCtlr ----

// Typed from 00c2b8b0
pub fn declination_var_get_rtti(_e: &mut Engine) -> u32 {
    DECLINATION_VAR_RTTI
}

// Typed from 00c2b8c0
pub fn declination_var_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_DECLINATION_VAR, value);
}

// Typed from 00c2a0b0
pub fn declination_var_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_DECLINATION_VAR, value);
}

// Typed from 00c2b8d0
pub fn declination_var_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, DECLINATION_VAR_VTABLE)
}

// Typed from 00c2b920
pub fn declination_var_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, DECLINATION_VAR_RTTI);
}

// ---- NiPSysEmitterInitialRadiusCtlr ----

// Typed from 00c2b750
pub fn initial_radius_get_rtti(_e: &mut Engine) -> u32 {
    INITIAL_RADIUS_RTTI
}

// Typed from 00c2b760
pub fn initial_radius_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_INITIAL_RADIUS, value);
}

// Typed from 00c2b770
pub fn initial_radius_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_INITIAL_RADIUS, value);
}

// Typed from 00c2b780
pub fn initial_radius_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, INITIAL_RADIUS_VTABLE)
}

// Typed from 00c2b820
pub fn initial_radius_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, INITIAL_RADIUS_RTTI);
}

// ---- NiPSysEmitterLifeSpanCtlr ----

// Typed from 00c2b650
pub fn life_span_get_rtti(_e: &mut Engine) -> u32 {
    LIFE_SPAN_RTTI
}

// Typed from 00c2b660
pub fn life_span_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_LIFE_SPAN, value);
}

// Typed from 00c2b670
pub fn life_span_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_LIFE_SPAN, value);
}

// Typed from 00c2b680
pub fn life_span_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, LIFE_SPAN_VTABLE)
}

// Typed from 00c2b6d0
pub fn life_span_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, LIFE_SPAN_RTTI);
}

// ---- NiPSysEmitterPlanarAngleCtlr ----

// Typed from 00c2b550
pub fn planar_angle_get_rtti(_e: &mut Engine) -> u32 {
    PLANAR_ANGLE_RTTI
}

// Typed from 00c2b560
pub fn planar_angle_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_PLANAR_ANGLE, value);
}

// Typed from 00c2b570
pub fn planar_angle_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_PLANAR_ANGLE, value);
}

// Typed from 00c2b580
pub fn planar_angle_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, PLANAR_ANGLE_VTABLE)
}

// Typed from 00c2b5d0
pub fn planar_angle_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, PLANAR_ANGLE_RTTI);
}

// ---- NiPSysEmitterPlanarAngleVarCtlr ----

// Typed from 00c2b460
pub fn planar_angle_var_get_rtti(_e: &mut Engine) -> u32 {
    PLANAR_ANGLE_VAR_RTTI
}

// Typed from 00c2a8b0
pub fn planar_angle_var_get_target_float(e: &mut Engine, this: Ptr, value: Ptr) {
    get_target_float(e, this, OFF_PLANAR_ANGLE_VAR, value);
}

// Typed from 00c2b470
pub fn planar_angle_var_set_target_float(e: &mut Engine, this: Ptr, value: f32) {
    set_target_float(e, this, OFF_PLANAR_ANGLE_VAR, value);
}

// Typed from 00c2b480
pub fn planar_angle_var_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    create_clone(e, this, process, PLANAR_ANGLE_VAR_VTABLE)
}

// Typed from 00c2b4d0
pub fn planar_angle_var_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    get_viewer_strings(e, this, strings, PLANAR_ANGLE_VAR_RTTI);
}
