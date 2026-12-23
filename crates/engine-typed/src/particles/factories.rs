//! Stream `CreateObject` factory functions for `NiParticle` modifiers, controllers and data
//! (`gamebryo-048`: 29 functions).

use super::shared::copy_global_point3;
use super::{
    field_modifier, modifier_base, modifier_bool_ctlr, modifier_float_ctlr, NiPSysAgeDeathModifier,
    NiPSysBombModifier, NiPSysBoundUpdateModifier, NiPSysGrowFadeModifier, FAMILY,
};
use crate::nimain::helpers::ni_new;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

/// Shared float and vector globals.
const LAST_UPDATE_INIT: u32 = 0x0101_5f5c;
const UPDATE_TIME_INIT: u32 = 0x0102_2958;
const DEFAULT_BOMB_AXIS: u32 = 0x011a_946c;
const POINT_ZERO: u32 = 0x011f_426c;

/// Object sizes.
const POSITION_MODIFIER_SIZE: u32 = 0x18;
const BOUND_UPDATE_MODIFIER_SIZE: u32 = 0x20;
const AGE_DEATH_MODIFIER_SIZE: u32 = 0x20;
const EMITTER_CTLR_DATA_SIZE: u32 = 0x28;
const GROW_FADE_MODIFIER_SIZE: u32 = 0x2c;
const RADIAL_FIELD_SIZE: u32 = 0x34;
const RESET_ON_LOOP_CTLR_SIZE: u32 = 0x38;
const BOMB_MODIFIER_SIZE: u32 = 0x38;
const TURBULENCE_FIELD_SIZE: u32 = 0x3c;
const MODIFIER_ACTIVE_CTLR_SIZE: u32 = 0x40;
const DRAG_FIELD_SIZE: u32 = 0x40;

/// Class vtables.
const TURBULENCE_FIELD_VTABLE: u32 = 0x010b_e774;
const RESET_ON_LOOP_CTLR_VTABLE: u32 = 0x010b_e8e4;
const RADIAL_FIELD_VTABLE: u32 = 0x010b_e99c;
const POSITION_MODIFIER_VTABLE: u32 = 0x010b_ea54;
const MODIFIER_ACTIVE_CTLR_VTABLE: u32 = 0x010b_ebbc;
const INITIAL_ROT_SPEED_VAR_CTLR_VTABLE: u32 = 0x010b_ecbc;
const INITIAL_ROT_SPEED_CTLR_VTABLE: u32 = 0x010b_edbc;
const INITIAL_ROT_ANGLE_VAR_CTLR_VTABLE: u32 = 0x010b_eebc;
const INITIAL_ROT_ANGLE_CTLR_VTABLE: u32 = 0x010b_efbc;
const GROW_FADE_MODIFIER_VTABLE: u32 = 0x010b_f0bc;
const GRAVITY_STRENGTH_CTLR_VTABLE: u32 = 0x010b_f1ac;
const FIELD_MAX_DISTANCE_CTLR_VTABLE: u32 = 0x010b_f354;
const FIELD_MAGNITUDE_CTLR_VTABLE: u32 = 0x010b_f454;
const FIELD_ATTENUATION_CTLR_VTABLE: u32 = 0x010b_f554;
const EMITTER_SPEED_CTLR_VTABLE: u32 = 0x010b_f654;
const EMITTER_PLANAR_ANGLE_VAR_CTLR_VTABLE: u32 = 0x010b_f754;
const EMITTER_PLANAR_ANGLE_CTLR_VTABLE: u32 = 0x010b_f854;
const EMITTER_LIFE_SPAN_CTLR_VTABLE: u32 = 0x010b_f954;
const EMITTER_INITIAL_RADIUS_CTLR_VTABLE: u32 = 0x010b_fa54;
const EMITTER_DECLINATION_VAR_CTLR_VTABLE: u32 = 0x010b_fb54;
const EMITTER_DECLINATION_CTLR_VTABLE: u32 = 0x010b_fc54;
const EMITTER_CTLR_DATA_VTABLE: u32 = 0x010b_fd54;
const DRAG_FIELD_VTABLE: u32 = 0x010b_ff2c;
const BOUND_UPDATE_MODIFIER_VTABLE: u32 = 0x010c_0134;
const BOMB_MODIFIER_VTABLE: u32 = 0x010c_01ec;
const AGE_DEATH_MODIFIER_VTABLE: u32 = 0x010c_0304;
const AIR_FIELD_SPREAD_CTLR_VTABLE: u32 = 0x010c_03cc;
const AIR_FIELD_INHERIT_VELOCITY_CTLR_VTABLE: u32 = 0x010c_05e4;
const AIR_FIELD_AIR_FRICTION_CTLR_VTABLE: u32 = 0x010c_06e4;

/// Field offsets on constructed subclasses.
const FIELD_SUBCLASS_EXTRA: u32 = 0x30;
const TURBULENCE_UPDATE_TIME: u32 = 0x34;
const TURBULENCE_LAST_UPDATE: u32 = 0x38;
const RESET_ON_LOOP_LAST_TIME: u32 = 0x34;
const DRAG_FIELD_DIRECTION: u32 = 0x34;
const BOMB_AXIS_X: u32 = 0x1c;
const BOMB_AXIS_Y: u32 = 0x20;
const BOMB_AXIS_Z: u32 = 0x24;

// Typed from 00c27350
pub fn create_turbulence_field(e: &mut Engine) -> Ptr {
    let block = ni_new(e, TURBULENCE_FIELD_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c3_1ff0,
        field_modifier::construct(e, Ptr::new(block))
    );
    e.mem
        .set_u32(block.wrapping_add(FIELD_SUBCLASS_EXTRA), 0.0f32.to_bits());
    e.mem.set_u32(block, TURBULENCE_FIELD_VTABLE);
    let last = x87_quiet_bits(e.global::<u32>(LAST_UPDATE_INIT));
    e.mem
        .set_u32(block.wrapping_add(TURBULENCE_LAST_UPDATE), last);
    let update = x87_quiet_bits(e.global::<u32>(UPDATE_TIME_INIT));
    e.mem
        .set_u32(block.wrapping_add(TURBULENCE_UPDATE_TIME), update);
    Ptr::new(block)
}

// Typed from 00c283b0
pub fn create_reset_on_loop_ctlr(e: &mut Engine) -> Ptr {
    let block = ni_new(e, RESET_ON_LOOP_CTLR_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d220,
        crate::nimain::time_controller::construct(e, Ptr::new(block))
    );
    let value = x87_quiet_bits(e.global::<u32>(LAST_UPDATE_INIT));
    e.mem
        .set_u32(block.wrapping_add(RESET_ON_LOOP_LAST_TIME), value);
    e.mem.set_u32(block, RESET_ON_LOOP_CTLR_VTABLE);
    Ptr::new(block)
}

// Typed from 00c28570
pub fn create_radial_field(e: &mut Engine) -> Ptr {
    let block = ni_new(e, RADIAL_FIELD_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c3_1ff0,
        field_modifier::construct(e, Ptr::new(block))
    );
    e.mem
        .set_u32(block.wrapping_add(FIELD_SUBCLASS_EXTRA), 0.0f32.to_bits());
    e.mem.set_u32(block, RADIAL_FIELD_VTABLE);
    Ptr::new(block)
}

// Typed from 00c28b20
pub fn create_position_modifier(e: &mut Engine) -> Ptr {
    let block = ni_new(e, POSITION_MODIFIER_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, POSITION_MODIFIER_VTABLE);
    Ptr::new(block)
}

// Typed from 00c29d00
pub fn create_modifier_active_ctlr(e: &mut Engine) -> Ptr {
    let block = ni_new(e, MODIFIER_ACTIVE_CTLR_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c3_2b60,
        modifier_bool_ctlr::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, MODIFIER_ACTIVE_CTLR_VTABLE);
    Ptr::new(block)
}

// Typed from 00c29e50
pub fn create_initial_rot_speed_var_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, INITIAL_ROT_SPEED_VAR_CTLR_VTABLE)
}

// Typed from 00c29f50
pub fn create_initial_rot_speed_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, INITIAL_ROT_SPEED_CTLR_VTABLE)
}

// Typed from 00c2a050
pub fn create_initial_rot_angle_var_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, INITIAL_ROT_ANGLE_VAR_CTLR_VTABLE)
}

// Typed from 00c2a160
pub fn create_initial_rot_angle_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, INITIAL_ROT_ANGLE_CTLR_VTABLE)
}

// Typed from 00c2a2b0
pub fn create_grow_fade_modifier(e: &mut Engine) -> Ptr<NiPSysGrowFadeModifier> {
    let object = Ptr::<NiPSysGrowFadeModifier>::new(ni_new(e, GROW_FADE_MODIFIER_SIZE));
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, object.cast())
        );
        e.set(object, NiPSysGrowFadeModifier::m_fGrowTime, 0);
        e.set(object, NiPSysGrowFadeModifier::m_fFadeTime, 0);
        e.set(object, NiPSysGrowFadeModifier::m_usGrowGeneration, 0);
        e.set(object, NiPSysGrowFadeModifier::m_fBaseScale, 0);
        e.mem.set_u32(object.addr(), GROW_FADE_MODIFIER_VTABLE);
        e.set(object, NiPSysGrowFadeModifier::m_usFadeGeneration, 0);
    }
    object
}

// Typed from 00c2a870
pub fn create_gravity_strength_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, GRAVITY_STRENGTH_CTLR_VTABLE)
}

// Typed from 00c2b010
pub fn create_field_max_distance_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, FIELD_MAX_DISTANCE_CTLR_VTABLE)
}

// Typed from 00c2b110
pub fn create_field_magnitude_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, FIELD_MAGNITUDE_CTLR_VTABLE)
}

// Typed from 00c2b200
pub fn create_field_attenuation_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, FIELD_ATTENUATION_CTLR_VTABLE)
}

// Typed from 00c2b330
pub fn create_emitter_speed_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_SPEED_CTLR_VTABLE)
}

// Typed from 00c2b420
pub fn create_emitter_planar_angle_var_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_PLANAR_ANGLE_VAR_CTLR_VTABLE)
}

// Typed from 00c2b520
pub fn create_emitter_planar_angle_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_PLANAR_ANGLE_CTLR_VTABLE)
}

// Typed from 00c2b620
pub fn create_emitter_life_span_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_LIFE_SPAN_CTLR_VTABLE)
}

// Typed from 00c2b720
pub fn create_emitter_initial_radius_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_INITIAL_RADIUS_CTLR_VTABLE)
}

// Typed from 00c2b870
pub fn create_emitter_declination_var_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_DECLINATION_VAR_CTLR_VTABLE)
}

// Typed from 00c2b970
pub fn create_emitter_declination_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, EMITTER_DECLINATION_CTLR_VTABLE)
}

// Typed from 00c2ba60
pub fn create_emitter_ctlr_data(e: &mut Engine) -> Ptr {
    let block = ni_new(e, EMITTER_CTLR_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, Ptr::new(block))
    );
    for off in [8u32, 0xc, 0x10, 0x18, 0x1c, 0x20] {
        e.mem.set_u32(block.wrapping_add(off), 0);
    }
    e.mem.set_u32(block, EMITTER_CTLR_DATA_VTABLE);
    Ptr::new(block)
}

// Typed from 00c2c7b0
pub fn create_drag_field(e: &mut Engine) -> Ptr {
    let block = ni_new(e, DRAG_FIELD_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c3_1ff0,
        field_modifier::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, DRAG_FIELD_VTABLE);
    e.mem.set_u8(block.wrapping_add(FIELD_SUBCLASS_EXTRA), 0);
    copy_global_point3(e, block.wrapping_add(DRAG_FIELD_DIRECTION), POINT_ZERO);
    Ptr::new(block)
}

// Typed from 00c2d690
pub fn create_bound_update_modifier(e: &mut Engine) -> Ptr<NiPSysBoundUpdateModifier> {
    let object = Ptr::<NiPSysBoundUpdateModifier>::new(ni_new(e, BOUND_UPDATE_MODIFIER_SIZE));
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, object.cast())
        );
        e.set(object, NiPSysBoundUpdateModifier::m_sUpdateSkip, 0);
        e.set(object, NiPSysBoundUpdateModifier::m_pkSkipBounds, 0);
        e.mem.set_u32(object.addr(), BOUND_UPDATE_MODIFIER_VTABLE);
        e.set(object, NiPSysBoundUpdateModifier::m_usUpdateCount, 0);
    }
    object
}

// Typed from 00c2e4c0
pub fn create_bomb_modifier(e: &mut Engine) -> Ptr<NiPSysBombModifier> {
    let block = ni_new(e, BOMB_MODIFIER_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, Ptr::new(block))
    );
    let this = Ptr::<NiPSysBombModifier>::new(block);
    e.mem.set_u32(block, BOMB_MODIFIER_VTABLE);
    e.set(this, NiPSysBombModifier::m_pkBombObj, 0);
    let axis_x = e.global::<u32>(DEFAULT_BOMB_AXIS);
    e.mem.set_u32(block.wrapping_add(BOMB_AXIS_X), axis_x);
    let axis_y = e.global::<u32>(DEFAULT_BOMB_AXIS + 4);
    e.mem.set_u32(block.wrapping_add(BOMB_AXIS_Y), axis_y);
    let axis_z = e.global::<u32>(DEFAULT_BOMB_AXIS + 8);
    e.set(this, NiPSysBombModifier::m_fDecay, 0.0f32.to_bits());
    e.set(this, NiPSysBombModifier::m_fDeltaV, 0.0f32.to_bits());
    e.mem.set_u32(block.wrapping_add(BOMB_AXIS_Z), axis_z);
    e.set(this, NiPSysBombModifier::m_eDecayType, 0);
    e.set(this, NiPSysBombModifier::m_eSymmType, 0);
    this
}

// Typed from 00c2ef20
pub fn create_age_death_modifier(e: &mut Engine) -> Ptr<NiPSysAgeDeathModifier> {
    let object = Ptr::<NiPSysAgeDeathModifier>::new(ni_new(e, AGE_DEATH_MODIFIER_SIZE));
    if !object.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, object.cast())
        );
        e.mem.set_u32(object.addr(), AGE_DEATH_MODIFIER_VTABLE);
        e.set(object, NiPSysAgeDeathModifier::m_bSpawnOnDeath, 0);
        e.set(object, NiPSysAgeDeathModifier::m_pkSpawnModifier, 0);
    }
    object
}

// Typed from 00c2f3a0
pub fn create_air_field_spread_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, AIR_FIELD_SPREAD_CTLR_VTABLE)
}

// Typed from 00c30600
pub fn create_air_field_inherit_velocity_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, AIR_FIELD_INHERIT_VELOCITY_CTLR_VTABLE)
}

// Typed from 00c30790
pub fn create_air_field_air_friction_ctlr(e: &mut Engine) -> Ptr {
    modifier_float_ctlr::create_subclass(e, AIR_FIELD_AIR_FRICTION_CTLR_VTABLE)
}
