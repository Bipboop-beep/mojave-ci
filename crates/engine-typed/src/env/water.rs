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

const ARRAY_TABLE: u32 = 0x0104_e4bc;
const MAP_TABLE: u32 = 0x0104_e4f0;
const BASE_TABLE: u32 = 0x0104_e510;

fn delete_if_owned(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0062e750
pub fn delete_listener(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0062_e860, &args![this]);
    delete_if_owned(e, this, flags)
}

// Typed from 00631840
pub fn delete_zone_listener(e: &mut Engine, zone: u32, flags: u32) -> u32 {
    let owner = Ptr::new(zone.wrapping_sub(0x14));
    typed_call!(super::FAMILY, 0x0062_e750, delete_listener(e, owner, flags); inline).addr()
}

// Typed from 00631750
pub fn construct_collidables(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_TABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 00631780
pub fn destroy_collidables(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_TABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 006317c0
pub fn delete_collidables(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0063_1780, destroy_collidables(e,this); inline);
    delete_if_owned(e, this, flags)
}

// Typed from 006317f0
pub fn construct_link(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(
        crate::scene::FAMILY,
        0x0055_9a40,
        crate::scene::helpers::pointer_copy(e, this, Ptr::new(source))
    );
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

// Typed from 006318b0
pub fn construct_map_base(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, BASE_TABLE);
    e.mem.set_u32(base + 4, buckets);
    e.mem.set_u32(base + 12, 0);
    let bytes = e.mem.u32(base + 4) << 2;
    let table = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, bytes)
    );
    e.mem.set_u32(base + 8, table.addr());
    // The allocator can change the bucket count before the clear.
    let clear_bytes = e.mem.u32(base + 4) << 2;
    let out = Ptr::new(e.mem.u32(base + 8));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, out, 0, clear_bytes)
    );
    this
}

// Typed from 00631850
pub fn construct_body_map(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0063_18b0, construct_map_base(e,this,buckets); inline);
    e.mem.set_u32(this.addr(), MAP_TABLE);
    this
}

fn clear_map(e: &mut Engine, this: Ptr, table: u32) {
    e.mem.set_u32(this.addr(), table);
    typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, this)
    );
}

// Typed from 00631980
pub fn destroy_map_base(e: &mut Engine, this: Ptr) {
    clear_map(e, this, BASE_TABLE);
    let table = Ptr::new(e.mem.u32(this.addr() + 8));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, table)
    );
}

// Typed from 00631920
pub fn destroy_body_map(e: &mut Engine, this: Ptr) {
    clear_map(e, this, MAP_TABLE);
    typed_call!(super::FAMILY, 0x0063_1980, destroy_map_base(e,this); inline);
}

// Typed from 00631880
pub fn delete_body_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0063_1920, destroy_body_map(e,this); inline);
    delete_if_owned(e, this, flags)
}

// Typed from 006319b0
pub fn delete_map_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0063_1980, destroy_map_base(e,this); inline);
    delete_if_owned(e, this, flags)
}

// Typed from 00630ac0
pub fn exp_single(e: &mut Engine, value: f32) -> f32 {
    let wide = f64::from(x87_quiet(value));
    crate::native::to_float(typed_call!(
        crate::crt::FAMILY,
        0x00ec_ae30,
        crate::crt::math_a::exp(e, wide)
    ))
}

// Typed from 00630aa0
pub fn decay_factor(e: &mut Engine, rate: f32) -> f32 {
    typed_call!(super::FAMILY, 0x0063_0ac0, exp_single(e, x87_quiet(rate)); inline)
}

fn body_motion(e: &mut Engine, body: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, Ptr::new(body))
    )
    .addr()
}

// Typed from 006310e0
pub fn motion_position(e: &mut Engine, motion: u32) -> u32 {
    let transform = Ptr::new(motion.wrapping_add(0x10));
    let column = typed_call!(
        crate::ai::FAMILY,
        0x0087_eaa0,
        crate::ai::actor_core::address_40(e, transform)
    );
    column.wrapping_add(0x10)
}

// Typed from 006310c0
pub fn body_position(e: &mut Engine, body: u32) -> u32 {
    let motion = body_motion(e, body);
    typed_call!(super::FAMILY, 0x0063_10e0, motion_position(e, motion); inline)
}

fn active_motion(e: &mut Engine, body: u32) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, Ptr::new(body))
    );
    body_motion(e, body)
}

// Typed from 00631100
pub fn apply_force(e: &mut Engine, body: u32, delta: f32, force: u32) {
    let motion = active_motion(e, body);
    e.vcall(motion, 0x5c, &args![x87_quiet(delta), force]);
}

// Typed from 00631140
pub fn apply_force_at_point(e: &mut Engine, body: u32, delta: f32, force: u32, point: u32) {
    let motion = active_motion(e, body);
    e.vcall(motion, 0x58, &args![x87_quiet(delta), force, point]);
}

// Typed from 0062fec0
pub fn water_holder(e: &mut Engine, reference: u32) -> u32 {
    if reference == 0 {
        return 0;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, reference)
    );
    if cell == 0 {
        return 0;
    }
    let world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, cell)
    );
    if world == 0 {
        return 0;
    }
    e.call(0x0059_bb30, &args![world]).u32()
}

// Typed from 0062fe80
pub fn water_entry(e: &mut Engine, reference: u32) -> u32 {
    let holder = typed_call!(super::FAMILY, 0x0062_fec0, water_holder(e,reference); inline);
    if holder == 0 {
        return 0;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6830,
        crate::cell_refs::methods::tesobjectrefr_query_offset(
            e,
            Ptr::new(holder + 0x14),
            reference
        )
    )
}

// Typed from 00630ae0
pub fn scale_buoyancy(e: &mut Engine, out: u32, scalar: u32, vector: u32) {
    // The vector is read before the call, including when it aliases the destination.
    let factors = load(e, vector);
    e.with_stack(16, |e, temp| {
        let source = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1240,
            crate::cell_refs::reference_lifecycle::splat_first_lane(e, Ptr::new(scalar), temp)
        );
        let lanes = load(e, source.addr());
        store(e, out, std::array::from_fn(|i| lanes[i] * factors[i]));
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_fec0, water_holder(u32) -> u32),
        entry!(0x0062_fe80, water_entry(u32) -> u32),
        entry!(0x0063_0ae0, scale_buoyancy(u32, u32, u32)),
        entry!(0x0063_0ac0, exp_single(f32) -> f32),
        entry!(0x0063_0aa0, decay_factor(f32) -> f32),
        entry!(0x0063_10e0, motion_position(u32) -> u32),
        entry!(0x0063_10c0, body_position(u32) -> u32),
        entry!(0x0063_1100, apply_force(u32, f32, u32)),
        entry!(0x0063_1140, apply_force_at_point(u32, f32, u32, u32)),
        entry!(0x0062_e750, delete_listener(Ptr,u32) -> Ptr),
        entry!(0x0063_1840, delete_zone_listener(u32,u32) -> u32),
        entry!(0x0063_1750, construct_collidables(Ptr) -> Ptr),
        entry!(0x0063_1780, destroy_collidables(Ptr)),
        entry!(0x0063_17c0, delete_collidables(Ptr,u32) -> Ptr),
        entry!(0x0063_17f0, construct_link(Ptr,u32) -> Ptr),
        entry!(0x0063_18b0, construct_map_base(Ptr,u32) -> Ptr),
        entry!(0x0063_1850, construct_body_map(Ptr,u32) -> Ptr),
        entry!(0x0063_1980, destroy_map_base(Ptr)),
        entry!(0x0063_1920, destroy_body_map(Ptr)),
        entry!(0x0063_1880, delete_body_map(Ptr,u32) -> Ptr),
        entry!(0x0063_19b0, delete_map_base(Ptr,u32) -> Ptr),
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
