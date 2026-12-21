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

// Typed from 0062e860
pub fn destroy_listener(e: &mut Engine, listener: Ptr) {
    let zone = listener.byte_add(0x14);
    e.mem.set_u32(listener.addr(), 0x0104_e450);
    e.mem.set_u32(zone.addr(), 0x0104_e440);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0063_1370,
        crate::havok::unplaced_a_006::water_listener_prune_contacts(
            e,
            crate::word_as(listener),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let levels = e.mem.u32(listener.addr() + 0x20);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, Ptr::new(levels))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_da00,
        crate::cell_refs::cell_walks::visited_cells_drop(e, listener.addr() + 0x34)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0062_0110,
        crate::havok::zone_target::listener_destructor_body(e, zone)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_45d0,
        crate::cell_refs::operations::tesobjectcell_invoke_2(e, listener)
    );
}

// Typed from 0062e750
pub fn delete_listener(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0062_e860, destroy_listener(e, this));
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
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(world))
    )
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

use engine_core::typed::leaf;

// Typed from 00630100
pub fn squared_length(e: &mut Engine, vector: u32, out: u32) -> u32 {
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b0a0,
        crate::env::vector::dot(
            e,
            crate::word_as(vector),
            crate::word_as(out),
            crate::word_as(vector)
        )
    );
    out
}

fn vector_address(e: &mut Engine, address: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, address))
}

// Typed from 00630b40
pub fn vector_length(e: &mut Engine, vector: u32, out: u32) -> u32 {
    e.with_stack(32, |e, scratch| {
        // This path reads the returned pointer even when it differs from the scratch buffer.
        let product = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b0a0,
            crate::env::vector::dot(
                e,
                crate::word_as(vector),
                crate::word_as(scratch),
                crate::word_as(vector)
            )
        )
        .addr();
        let data = vector_address(e, product);
        let mut lanes = load(e, data);
        lanes[0] = lanes[0].sqrt();
        let root = scratch.byte_add(16);
        store(e, root.addr(), lanes);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, Ptr::new(out), root)
        );
    });
    out
}

// Typed from 00631070
pub fn water_sign(e: &mut Engine, value: f32) -> f32 {
    let value = f64::from(x87_quiet(value));
    let zero = e.global::<f64>(0x0101_2060);
    if value > zero {
        1.0
    } else if value < zero {
        x87_quiet(e.mem.f32(0x0101_2054))
    } else {
        0.0
    }
}

// Typed from 00630bb0
pub fn rotate_buoyancy(e: &mut Engine, out: u32, rotation: u32, vector: u32) {
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();
        let constant = base + 0x60;
        let scalar = base + 0x50;
        let weight = base + 0x40;
        let sum = base + 0x30;
        let projection = base + 0x20;
        let scratch = base + 0x10;
        let normal = base;
        vector_address(e, constant);
        let data = vector_address(e, constant);
        let offset = load(e, 0x010c_71e0);
        store(e,data,offset);
        vector_address(e, scalar);
        typed_call!(super::FAMILY, 0x0063_0fa0, broadcast_from(e, scalar, rotation, 3); inline);
        vector_address(e, weight);
        typed_call!(super::FAMILY, 0x0063_0d90, offset_vector(e, weight, constant, scalar, scalar); inline);
        vector_address(e, sum);
        typed_call!(super::FAMILY, 0x0063_0ce0, multiply(e, sum, vector, weight); inline);
        vector_address(e, projection);
        let axis = vector_address(e, rotation);
        let product = engine_core::typed_call!(crate::env::FAMILY,0x0062_b0a0,crate::env::vector::dot(e,crate::word_as(axis),crate::word_as(scratch),crate::word_as(vector))).addr();
        let source = vector_address(e, product);
        let target = vector_address(e, projection);
        let lanes = load(e,source);
        store(e,target,lanes);
        typed_call!(super::FAMILY, 0x0063_0ed0, broadcast(e, projection, 0); inline);
        let axis = vector_address(e, rotation);
        typed_call!(super::FAMILY, 0x0063_0d30, accumulate(e, sum, projection, axis); inline);
        vector_address(e, normal);
        let axis = vector_address(e, rotation);
        typed_call!(super::FAMILY, 0x0063_0df0, cross(e, normal, axis, vector); inline);
        typed_call!(super::FAMILY, 0x0063_0d30, accumulate(e, sum, scalar, normal); inline);
        typed_call!(crate::cell_refs::FAMILY, 0x0045_8880, crate::cell_refs::tes_p2::fn_00458880(e, Ptr::new(out), Ptr::new(sum), Ptr::new(sum)));
    });
}

// Typed from 0062f2f0
/// Other callers use the same byte accessor for a topic flag or perk kind.
pub fn listener_enabled(e: &mut Engine, listener: Ptr) -> u8 {
    e.mem.u8(listener.addr() + 8)
}

// Typed from 0062f320
pub fn water_body(e: &mut Engine, _listener: Ptr, entity: Ptr) -> u32 {
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, entity)
    );
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, 0x0126_81c0u32, body)
    );
    // The proxy query also runs when the cast failed.
    let state = typed_call!(
        crate::forms::FAMILY,
        0x0051_7630,
        crate::forms::operations::query_object_proxy(e, Ptr::new(object))
    );
    if state == 5 || object == 0 {
        return 0;
    }
    e.with_stack(4, |e, slot| {
        let model = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, Ptr::new(object), slot)
        );
        let layer = typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, model)
        );
        match layer {
            4..=6 | 8 | 10 | 12..=14 | 29 => object,
            _ => 0,
        }
    })
}

fn with_entity(
    e: &mut Engine,
    listener: Ptr,
    collidable: Ptr,
    modify_entities: impl FnOnce(&mut Engine, Ptr, Ptr),
) {
    let entity = typed_call!(
        crate::forms::FAMILY,
        0x004b_59f0,
        crate::forms::operations::globalfunc_query_in_order(e, collidable)
    );
    e.with_stack(4, |e, pointer| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, pointer, Ptr::new(entity))
        );
        modify_entities(e, listener.byte_add(12), pointer);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, pointer)
        );
    });
}

// Typed from 0062f5b0
pub fn enter_water(e: &mut Engine, listener: Ptr, collidable: Ptr, _unused: u32) -> bool {
    with_entity(e, listener, collidable, |e, list, pointer| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0063_1540,
            crate::havok::unplaced_a_006::ni_pointer_list_push_front(
                e,
                crate::word_as(list),
                crate::word_as(pointer)
            )
        );
    });
    false
}

// Typed from 0062f630
pub fn leave_water(e: &mut Engine, listener: Ptr, collidable: Ptr, _unused: u32) -> bool {
    with_entity(e, listener, collidable, |e, list, pointer| {
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_1620,
            crate::pathing::obstacle_containers::obstacle_list_remove(e, list, pointer)
        );
    });
    true
}

fn initialize_listener(e: &mut Engine, listener: Ptr) {
    let zone = listener.byte_add(0x14);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_75d0,
        crate::dispatch::runtime_objects::construct_water_listener(e, listener)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0061_ffb0,
        crate::havok::zone_target::listener_construct(e, zone)
    );
    let base = listener.addr();
    e.mem.set_u32(base, 0x0104_e450);
    e.mem.set_u32(zone.addr(), 0x0104_e440);
    e.mem.set_f32(base + 0x1c, 1.0);
    typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, listener.byte_add(0x34))
    );
}

// Typed from 0062e710
pub fn set_cell_level(e: &mut Engine, listener: Ptr, value: f32, column: u32, row: u32) {
    let width = e.mem.u32(listener.addr().wrapping_add(0x28));
    let index = row.wrapping_mul(width).wrapping_add(column);
    let bits = engine_core::x87::x87_quiet_bits(value.to_bits());
    let converted=typed_call!(crate::dispatch::FAMILY,0x004a_3e90,crate::dispatch::math::havok_scale(e,crate::word_as(bits));registers bits).f64();
    let table = e.mem.u32(listener.addr().wrapping_add(0x20));
    e.mem.set_u32(
        table.wrapping_add(index.wrapping_mul(4)),
        engine_core::x87::x87_store32(converted),
    );
}

// Typed from 0062e630
pub fn construct_single_cell_listener(e: &mut Engine, listener: Ptr, level: f32) -> Ptr {
    initialize_listener(e, listener);
    let base = listener.addr();
    e.mem.set_u32(base.wrapping_add(0x28), 1);
    let table = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 4u32)
    );
    e.mem.set_u32(base.wrapping_add(0x20), table.addr());
    typed_call!(super::FAMILY,0x0062_e710,set_cell_level(e,listener,x87_quiet(level),0u32,0u32);inline);
    e.mem.set_u32(base.wrapping_add(0x2c), 0);
    e.mem.set_u32(base.wrapping_add(0x30), 0);
    listener
}

// Typed from 0062e780
pub fn construct_listener(e: &mut Engine, listener: Ptr) -> Ptr {
    initialize_listener(e, listener);
    let base = listener.addr();
    let setting = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, Ptr::new(0x011c_63cc))
    );
    let width = e.mem.u32(setting);
    e.mem.set_u32(base + 0x28, width);
    // Only the final conversion from cell count to bytes saturates.
    let bytes = width.wrapping_mul(width).saturating_mul(4);
    let table = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, bytes)
    );
    e.mem.set_u32(base + 0x20, table.addr());
    listener
}

// Typed from 0062f3d0
pub fn water_listener(e: &mut Engine) -> u32 {
    const INSTANCE: u32 = 0x011c_c54c;
    if e.global::<u32>(INSTANCE) == 0 {
        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x40u32)
        );
        let listener = if allocation.is_null() {
            0
        } else {
            typed_call!(super::FAMILY, 0x0062_e780, construct_listener(e, allocation); inline)
                .addr()
        };
        e.set_global(INSTANCE, listener);
    }
    e.global(INSTANCE)
}

fn grid_entry(e: &mut Engine, x: u32, y: u32) -> u32 {
    let tes = e.global::<u32>(0x011d_ea10);
    let slot = typed_call!(
        crate::game_update::FAMILY,
        0x0045_7050,
        crate::game_update::tes_helpers::grid_cell(e, Ptr::new(tes), x, y)
    );
    e.mem.u32(slot)
}

// Typed from 0062f460
pub fn refresh_levels(e: &mut Engine) {
    const DRY: u32 = 0x0101_5f5c;
    let listener = typed_call!(super::FAMILY,0x0062_f3d0,water_listener(e); inline);
    let dry = x87_quiet(e.mem.f32(DRY));
    e.mem.set_f32(listener + 0x24, dry);
    let width = e.mem.i32(listener + 0x28);
    for row in 0..width {
        for column in 0..width {
            let dry = x87_quiet(e.mem.f32(DRY));
            let cell = grid_entry(e, row as u32, column as u32);
            let level = if cell != 0
                && typed_call!(
                    crate::scene::FAMILY,
                    0x0045_18e0,
                    crate::scene::frame::cell_has_water(e, Ptr::new(cell))
                ) {
                typed_call!(crate::cell_refs::FAMILY,0x0054_71e0,crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e,crate::word_as(cell)); registers cell).f32()
            } else {
                dry
            };
            typed_call!(
                super::FAMILY,
                0x0062_e710,
                set_cell_level(e, Ptr::new(listener), level, row as u32, column as u32)
            );
            if level > x87_quiet(e.mem.f32(listener + 0x24)) {
                e.mem.set_f32(listener + 0x24, x87_quiet(level));
            }
        }
    }
    let origin = grid_entry(e, 0, 0);
    if origin != 0 {
        let x = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, origin)
        );
        e.mem.set_i32(listener + 0x2c, x);
        let y = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, origin)
        );
        e.mem.set_i32(listener + 0x30, y);
    }
    let tes = e.global::<u32>(0x011d_ea10);
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_36b0,
        crate::magic::alchemy_item::cost_override(e, Ptr::new(tes))
    ) == 0
        && f64::from(x87_quiet(e.mem.f32(listener + 0x24))) == e.global::<f64>(0x0102_41b0)
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0093_7090,
            crate::ai::records::set_modifier_list_b_zero_values_allowed(e, Ptr::new(listener), 0u8)
        );
    }
}

fn zone_target(e: &mut Engine, zone: Ptr, key: u32) -> u32 {
    if e.mem.u32(zone.addr() + 0x14) == 0 {
        return 0;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b730,
        crate::cell_refs::operations::tesobjectrefr_query_offset_5(e, zone, key)
    )
}

fn collidable_index(e: &mut Engine, list: Ptr, slot: Ptr) -> i32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0071_9b20,
        crate::dispatch::refs::array_find(e, list, slot.addr(), 0u32, 0x009a_3830u32)
    )
}

fn include_collidable(e: &mut Engine, list: Ptr, collidable: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), collidable);
        if collidable_index(e, list, slot) == -1 {
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(e, list, slot)
            );
        }
    });
}

// Typed from 0062e590
pub fn construct_target(e: &mut Engine, target: Ptr, key: u32, collidable: u32) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x0061_fba0,
        crate::havok::run_0061fba0::target_entry_construct(e, target, key, 0u32)
    );
    e.mem.set_u32(target.addr(), 0x0104_e438);
    let list = target.byte_add(0x50);
    typed_call!(super::FAMILY,0x0063_1750,construct_collidables(e,list);inline);
    include_collidable(e, list, collidable);
    target
}

// Typed from 0062e3d0
pub fn add_water_target(e: &mut Engine, zone: Ptr, key: u32, collidable: u32, data: u32) -> u32 {
    let found = zone_target(e, zone, key);
    if found != 0 {
        include_collidable(e, Ptr::new(found + 0x50), collidable);
        return found;
    }
    let memory = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3300,
        crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x60u32)
    );
    let target = if memory == 0 {
        0
    } else {
        typed_call!(super::FAMILY,0x0062_e590,construct_target(e,Ptr::new(memory),key,collidable);inline).addr()
    };
    // The translation continues with the embedded node even on allocation failure.
    let link = Ptr::new(target.wrapping_add(0x10));
    typed_call!(
        crate::havok::FAMILY,
        0x0062_0760,
        crate::havok::zone_target::update_link_flags(e, link, data, true)
    );
    let head = e.mem.u32(zone.addr() + 0x14);
    let next = if head == 0 { 0 } else { head + 0x10 };
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, link, next)
    );
    e.mem.set_u32(zone.addr() + 0x14, target);
    target
}

// Typed from 0062e500
pub fn remove_water_target(e: &mut Engine, zone: Ptr, key: u32, collidable: u32) {
    let target = zone_target(e, zone, key);
    if target == 0 {
        return;
    }
    let list = Ptr::new(target + 0x50);
    let index = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), collidable);
        collidable_index(e, list, slot)
    });
    if index != -1 {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_4320,
            crate::ai::methods::bs_simple_array_body_part_move_items(e, list, index as u32, 1u32)
        );
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list.addr())) == 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x0061_ff30,
            crate::havok::zone_target::set_current_target(e, zone, Ptr::new(target))
        );
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_0100, squared_length(u32,u32) -> u32),
        entry!(0x0063_0b40, vector_length(u32,u32) -> u32),
        entry!(0x0062_e3d0, add_water_target(Ptr,u32,u32,u32)->u32),
        entry!(0x0062_e500, remove_water_target(Ptr, u32, u32)),
        entry!(0x0062_e590, construct_target(Ptr,u32,u32)->Ptr),
        entry!(0x0062_e630,construct_single_cell_listener(Ptr,f32)->Ptr),
        entry!(0x0062_e710, set_cell_level(Ptr, f32, u32, u32)),
        entry!(0x0062_f460, refresh_levels()),
        entry!(0x0062_e780, construct_listener(Ptr) -> Ptr),
        entry!(0x0062_f3d0, water_listener() -> u32),
        entry!(0x0062_f2f0, listener_enabled(Ptr) -> u8),
        entry!(0x0062_f320, water_body(Ptr, Ptr) -> u32),
        entry!(0x0062_f5b0, enter_water(Ptr, Ptr, u32) -> bool),
        entry!(0x0062_f630, leave_water(Ptr, Ptr, u32) -> bool),
        entry!(0x0063_1070, water_sign(f32) -> f32),
        entry!(0x0063_0bb0, rotate_buoyancy(u32, u32, u32)),
        entry!(0x0062_fec0, water_holder(u32) -> u32),
        entry!(0x0062_fe80, water_entry(u32) -> u32),
        entry!(0x0063_0ae0, scale_buoyancy(u32, u32, u32)),
        entry!(0x0063_0ac0, exp_single(f32) -> f32),
        entry!(0x0063_0aa0, decay_factor(f32) -> f32),
        entry!(0x0063_10e0, motion_position(u32) -> u32),
        entry!(0x0063_10c0, body_position(u32) -> u32),
        entry!(0x0063_1100, apply_force(u32, f32, u32)),
        entry!(0x0063_1140, apply_force_at_point(u32, f32, u32, u32)),
        entry!(0x0062_e860, destroy_listener(Ptr)),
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
