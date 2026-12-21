//! Foreground mouse settings and the screen edges relative to its centre.
use engine_core::{
    prelude::*,
    x87::{x87_div, x87_quiet_bits, x87_store32},
};

// Typed from 00711d60
pub fn input_byte(e: &mut Engine, manager: Ptr) -> u8 {
    e.mem.u8(manager.addr() + 0x1b50)
}

// Typed from 00711d80
pub fn multiplier(e: &mut Engine, _manager: Ptr) -> f32 {
    f32::from_bits(super::framed::component_setting_float_bits(e, 0x011f_35f4))
}
// Typed from 00711da0
pub fn base_speed(e: &mut Engine, _manager: Ptr) -> f32 {
    f32::from_bits(super::framed::component_setting_float_bits(e, 0x011f_3600))
}
// Typed from 00711dc0
pub fn acceleration_top(e: &mut Engine, _manager: Ptr) -> f32 {
    f32::from_bits(super::framed::component_setting_float_bits(e, 0x011f_360c))
}
// Typed from 00711de0
pub fn acceleration_base(e: &mut Engine, _manager: Ptr) -> f32 {
    f32::from_bits(super::framed::component_setting_float_bits(e, 0x011f_3618))
}

// The dimension arrives in ST0. Round only after dividing by the stored double.
fn half(e: &Engine, dimension: f64) -> f32 {
    let divisor = e.global::<f64>(0x0101_1590);
    f32::from_bits(x87_quiet_bits(x87_store32(x87_div(dimension, divisor))))
}

// Typed from 00711e20
pub fn left(e: &mut Engine) -> f32 {
    let dimension = e.call(0x0071_5d40, &[]).f64();
    half(e, -dimension)
}

// Typed from 00711e40
pub fn right(e: &mut Engine) -> f32 {
    let dimension = e.call(0x0071_5d40, &[]).f64();
    half(e, dimension)
}

// Typed from 00711e60
pub fn bottom(e: &mut Engine) -> f32 {
    let dimension = e.call(0x0071_5da0, &[]).f64();
    half(e, -dimension)
}

// Typed from 00711e80
pub fn top(e: &mut Engine) -> f32 {
    let dimension = e.call(0x0071_5da0, &[]).f64();
    half(e, dimension)
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0071_1d60,input_byte(Ptr)->u8),
        entry!(0x0071_1d80,multiplier(Ptr)->f32),
        entry!(0x0071_1da0,base_speed(Ptr)->f32),
        entry!(0x0071_1dc0,acceleration_top(Ptr)->f32),
        entry!(0x0071_1de0,acceleration_base(Ptr)->f32),
        entry!(0x0071_1e20,left()->f32),
        entry!(0x0071_1e40,right()->f32),
        entry!(0x0071_1e60,bottom()->f32),
        entry!(0x0071_1e80,top()->f32),
    ]
}
