//! Water contact state, cell heights and the four-lane buoyancy calculations.
use engine_core::prelude::*;
use engine_core::x87::x87_quiet;

// Typed from 0062f310
pub fn set_water_form(e: &mut Engine, form: u32) {
    e.set_global(0x011c_7a3c, form);
}

// Typed from 0062f8e0
pub fn set_contact_flag(e: &mut Engine, active: bool) {
    e.set_global(0x011c_7a5a, active);
}

// Typed from 0062f8f0
pub fn set_contact_height(e: &mut Engine, height: f32) {
    e.set_global(0x011c_7a5c, x87_quiet(height));
}

// Typed from 00630120
pub fn cell_level(e: &mut Engine, listener: Ptr, x: i32, y: i32) -> f32 {
    let width = e.mem.u32(listener.addr() + 0x28);
    // The listener bounds the flattened index, so x can carry into the next row.
    let index = (y as u32).wrapping_mul(width).wrapping_add(x as u32);
    let slot = if index < width.wrapping_mul(width) {
        let levels = e.mem.u32(listener.addr() + 0x20);
        levels.wrapping_add(index.wrapping_mul(4))
    } else {
        0x0101_5f5c
    };
    x87_quiet(e.mem.f32(slot))
}

type Lanes = [f32; 4];

fn load(e: &Engine, address: u32) -> Lanes {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}

fn store(e: &mut Engine, out: u32, lanes: Lanes) {
    for (offset, value) in [0, 4, 8, 12].into_iter().zip(lanes) {
        e.mem.set_f32(out + offset, value);
    }
}

fn product(e: &Engine, a: u32, b: u32) -> Lanes {
    let left = load(e, a);
    let right = load(e, b);
    std::array::from_fn(|i| left[i] * right[i])
}

// Typed from 00630ce0
pub fn multiply(e: &mut Engine, out: u32, a: u32, b: u32) {
    let values = product(e, a, b);
    store(e, out, values);
}

fn add_product(e: &mut Engine, out: u32, base: u32, a: u32, b: u32) {
    // MULPS rounds before ADDPS. All inputs are read before any overlapping store.
    let delta = product(e, a, b);
    let start = load(e, base);
    store(e, out, std::array::from_fn(|i| start[i] + delta[i]));
}

// Typed from 00630d30
pub fn accumulate(e: &mut Engine, out: u32, a: u32, b: u32) {
    add_product(e, out, out, a, b);
}

// Typed from 00630d90
pub fn offset_vector(e: &mut Engine, out: u32, base: u32, a: u32, b: u32) {
    add_product(e, out, base, a, b);
}

// Typed from 00630df0
pub fn cross(e: &mut Engine, out: u32, a: u32, b: u32) {
    let left = load(e, a);
    let right = load(e, b);
    // Both shuffles retain W. Infinity or NaN can make the last difference NaN.
    let result =
        [(1, 2), (2, 0), (0, 1), (3, 3)].map(|(i, j)| left[i] * right[j] - left[j] * right[i]);
    store(e, out, result);
}

fn splat(e: &mut Engine, out: u32, source: u32, lane: u32) {
    if lane < 4 {
        let value = load(e, source)[lane as usize];
        store(e, out, [value; 4]);
    }
}

// Typed from 00630ed0
pub fn broadcast(e: &mut Engine, vector: u32, lane: u32) {
    splat(e, vector, vector, lane);
}

// Typed from 00630fa0
pub fn broadcast_from(e: &mut Engine, out: u32, source: u32, lane: u32) {
    splat(e, out, source, lane);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_f310, set_water_form(u32)),
        entry!(0x0062_f8e0, set_contact_flag(bool)),
        entry!(0x0062_f8f0, set_contact_height(f32)),
        entry!(0x0063_0120, cell_level(Ptr, i32, i32) -> f32),
        entry!(0x0063_0ce0, multiply(u32, u32, u32)),
        entry!(0x0063_0d30, accumulate(u32, u32, u32)),
        entry!(0x0063_0d90, offset_vector(u32, u32, u32, u32)),
        entry!(0x0063_0df0, cross(u32, u32, u32)),
        entry!(0x0063_0ed0, broadcast(u32, u32)),
        entry!(0x0063_0fa0, broadcast_from(u32, u32, u32)),
    ]
}
