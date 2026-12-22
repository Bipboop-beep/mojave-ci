//! BV tree stream agent collision processing, filter updates and registration in FalloutNV.exe 1.4.0.525.
use super::animation_tracks::cross;
use super::bv_tree_agent3::zip_with;
use super::caching_shape_phantom::profile_record;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::gsk_contacts::hkpheightfieldagent_conversion::rows_times;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const GROWTH_FACTOR: u32 = 0x0102_31a8;
const HALF_F64: u32 = 0x0101_1588;
const LABEL_LT_BV_TREE3: u32 = 0x010c_e7ec;
const LABEL_ST_NARROW: u32 = 0x010c_e7d4;
const LABEL_ST_QUERY_TREE: u32 = 0x010c_e7e0;
const SWEEP_FACTOR: u32 = 0x0104_a494;
fn hit_storage_ready(e: &mut Engine, agent: u32, array: u32) -> bool {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let hits = e.mem.i32(array + 4);
    let wanted = (hits / 4)
        .wrapping_sub(e.mem.i32(agent + 0x34))
        .wrapping_add(1)
        << 9;
    if !e.vcall(allocator, 0x24, &args![wanted]).bool() {
        return false;
    }
    let hits = e.mem.i32(array + 4);
    if hits > 1 {
        let data = e.mem.u32(array);
        typed_call!(
            FAMILY,
            0x00d2_da70,
            crate::havok::bv_tree_agent3::quick_sort_recursive_u32(e, data, 0i32, hits - 1, 0u32)
        );
    }
    true
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

const LABEL_END: u32 = 0x0107_6f38;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

type Vec4 = [f32; 4];
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

const SIGN_MASK: u32 = 0x010c_44d0;

// Typed from 00d2df90
pub fn hkp_bv_tree_stream_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    if crate::native::float_precision() {
        collide::<crate::native::Main24>(e, this, body_a, body_b, input, output)
    } else {
        collide::<f64>(e, this, body_a, body_b, input, output)
    }
}

fn collide<R: crate::native::Real>(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let load = |v: f32| R::load(v.to_bits());
    let store = |v: R| f32::from_bits(v.store());
    profile_start_record(e, LABEL_LT_BV_TREE3, LABEL_ST_QUERY_TREE);
    let agent = this.addr();
    let input_address = input.addr();
    let state_a = e.mem.u32(body_a.addr() + 8);
    let state_b = e.mem.u32(body_b.addr() + 8);
    let shape_a = e.mem.u32(body_a.addr());
    let shape_b = e.mem.u32(body_b.addr());
    let half = R::narrow(e.global::<f64>(HALF_F64));
    // The exe's frame: the box at +0x20 (minimum) and +0x30 (maximum), the displacement in
    // B's frame at +0x40, the query block at +0x50, the relative transform at +0x70, the
    // displacement W at +0xC0, its inverse at +0xD0 and the stack array (data, size,
    // capacity) at +0x110 with its 0x80 entries at +0x11C.
    e.with_stack(0x320, |e, frame| {
        let frame = frame.addr();
        let bounds = frame + 0x20;
        let query = frame + 0x50;
        let transform = frame + 0x70;
        let inverse = frame + 0xd0;
        let array = frame + 0x110;
        e.mem.set_u32(query, body_a.addr());
        e.mem.set_u32(query + 4, body_b.addr());
        e.mem.set_u32(query + 8, 0);
        e.mem.set_u32(query + 0xc, input_address);
        e.mem.set_u32(query + 0x10, e.mem.u32(agent + 8));

        let time = x87_quiet(e.mem.f32(input_address + 0x58));
        let a_scale = store(load(x87_quiet(e.mem.f32(state_a + 0x5c))) * load(time));
        let b_scale = store((x87_step(load(time)) * load(e.mem.f32(state_b + 0x5c))).value());
        let a_offset = sub(load_vec(e, state_a + 0x40), load_vec(e, state_a + 0x50));
        let b_offset = sub(load_vec(e, state_b + 0x50), load_vec(e, state_b + 0x40));
        let mut moved = add_lanes(mul(b_offset, [b_scale; 4]), mul(a_offset, [a_scale; 4]));
        moved[3] = store(
            load(x87_quiet(e.mem.f32(state_b + 0x9c)))
                * load(b_scale)
                * load(e.mem.f32(state_b + 0xa0))
                + load(x87_quiet(e.mem.f32(state_a + 0x9c)))
                    * load(a_scale)
                    * load(e.mem.f32(state_a + 0xa0)),
        );
        store_vec(e, frame + 0xc0, moved);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(transform),
                Ptr::new(state_a),
                Ptr::new(state_b)
            )
        );
        e.mem.set_u32(array, frame + 0x11c);
        e.mem.set_u32(array + 8, 0x8000_0080);
        e.mem.set_u32(array + 0xc, 0xffff_ffff);
        e.mem.set_u32(array + 4, 1);
        typed_call!(
            FAMILY,
            0x00cb_21e0,
            crate::havok::maths::set_inverse(e, Ptr::new(inverse), Ptr::new(transform))
        );

        let rows = [
            load_vec(e, state_b),
            load_vec(e, state_b + 0x10),
            load_vec(e, state_b + 0x20),
        ];
        let carried = rows_times(moved, rows[0], rows[1], rows[2]);
        store_vec(e, frame + 0x40, carried);
        let sweeping = e.mem.u32(e.mem.u32(input_address + 0x60) + 0x10) != 0;
        let (lower, upper, extents, motion) = if sweeping {
            let radius = x87_quiet(e.mem.f32(state_b + 0x9c));
            let mass = e.mem.f32(state_b + 0xa0);
            let own_term = store((x87_step(load(radius)) * load(radius) * load(mass)).value());
            let other_radius = x87_quiet(e.mem.f32(state_a + 0x9c));
            let other_mass = e.mem.f32(state_a + 0xa0);
            let combined = store(((x87_step(load(other_radius)) + load(radius)) * load(other_mass)).value());
            let margin = load(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let tolerance = store((load(combined) + load(own_term)) + margin);
            e.vcall(shape_a, 0x1c, &args![inverse, tolerance, bounds]);
            let margin = load(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let growth = store((margin + load(e.mem.f32(state_a + 0xa0))) + load(own_term));
            let difference = sub(load_vec(e, state_a + 0x50), load_vec(e, state_b + 0x30));
            // Shape A can change B's motion during its bounds callback.
            let local = rows_times(
                difference,
                load_vec(e, state_b),
                load_vec(e, state_b + 0x10),
                load_vec(e, state_b + 0x20),
            );
            let box_lower = load_vec(e, bounds);
            let box_upper = load_vec(e, bounds + 0x10);
            let spread = [growth; 4];
            let widened_lower = zip_with(box_lower, sub(local, spread), maxps);
            let widened_upper = zip_with(box_upper, add_lanes(local, spread), minps);
            store_vec(e, bounds, widened_lower);
            store_vec(e, bounds + 0x10, widened_upper);
            let box_extents = sub(widened_upper, widened_lower);
            let radius_positive = 0.0 < e.mem.f32(state_b + 0x9c);
            let total = if radius_positive {
                let scale = store(
                    load(x87_quiet(e.mem.f32(state_b + 0x5c)))
                        * load(e.mem.f32(input_address + 0x58)),
                );
                let offset = sub(local, load_vec(e, state_b + 0x80));
                let spin = mul(cross(offset, load_vec(e, state_b + 0x90)), [scale; 4]);
                add_lanes(spin, carried)
            } else {
                carried
            };
            let zero = [0.0; 4];
            let below = zip_with(zero, total, minps);
            let above = zip_with(zero, total, maxps);
            let lower = add_lanes(below, widened_lower);
            let upper = add_lanes(above, widened_upper);
            store_vec(e, bounds, lower);
            store_vec(e, bounds + 0x10, upper);
            (lower, upper, box_extents, total)
        } else {
            let margin = load(x87_quiet(e.mem.f32(input_address + 8))) * half;
            e.vcall(shape_a, 0x1c, &args![inverse, store(margin), bounds]);
            let lower = load_vec(e, bounds);
            let upper = load_vec(e, bounds + 0x10);
            (lower, upper, sub(upper, lower), carried)
        };

        let cached = agent + 0x10;
        let cached_lower = load_vec(e, cached);
        let cached_upper = load_vec(e, cached + 0x10);
        let inside = (0..3)
            .all(|lane| cached_lower[lane] <= lower[lane] && upper[lane] <= cached_upper[lane]);
        if !inside {
            let margin = store(load(x87_quiet(e.mem.f32(input_address + 8))) * half);
            let growth_factor = x87_quiet(e.global::<f32>(GROWTH_FACTOR));
            let sweep_factor = x87_quiet(e.global::<f32>(SWEEP_FACTOR));
            let margin_vector = [margin; 4];
            let lowered = sub(lower, margin_vector);
            let raised = add_lanes(margin_vector, upper);
            let zero = [0.0; 4];
            let forward = mul([sweep_factor; 4], zip_with(zero, motion, maxps));
            let grown = mul([growth_factor; 4], extents);
            let sign = load_bits(e, SIGN_MASK);
            let negated: Vec4 =
                std::array::from_fn(|lane| f32::from_bits(grown[lane].to_bits() ^ sign[lane]));
            let backward = mul([sweep_factor; 4], zip_with(zero, motion, minps));
            let new_lower = add_lanes(zip_with(forward, negated, maxps), lowered);
            let new_upper = add_lanes(zip_with(backward, grown, minps), raised);
            store_vec(e, bounds, new_lower);
            store_vec(e, bounds + 0x10, new_upper);
            store_vec(e, cached, new_lower);
            store_vec(e, cached + 0x10, new_upper);
            e.vcall(shape_b, 0x30, &args![bounds, array]);
        }
        profile_record(e, LABEL_ST_NARROW);
        if inside || hit_storage_ready(e, agent, array) {
            let source = e.vcall(shape_b, 0x10, &args![]).u32();
            let data = if inside { 0 } else { e.mem.u32(array) };
            typed_call!(
                FAMILY,
                0x00da_4aa0,
                crate::havok::packfile_agents::hkpagent1nmachineprocess_agent_tracks::hk_agent1n_machine_process(
                    e,
                    Ptr::new(agent + 0x30),
                    Ptr::new(query),
                    Ptr::new(source),
                    Ptr::new(data),
                    output
                )
            );
        } else {
            typed_call!(
                FAMILY,
                0x00d8_8040,
                crate::havok::fields::hk_set_out_of_memory_state(e, 1u32)
            );
        }
        profile_record(e, LABEL_END);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
        }
    });
}
fn register_pair(
    e: &mut Engine,
    dispatcher: Ptr,
    other_type: u32,
    create_symmetric: u32,
    create_direct: u32,
) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, flag_b, type_a, type_b) in [
            (
                [create_symmetric, 0x00d2_e970, 0x00d2_e9b0, 0x00d2_e9f0],
                1u8,
                1u8,
                8u32,
                other_type,
            ),
            (
                [
                    create_direct,
                    STATIC_GET_PENETRATIONS,
                    STATIC_GET_CLOSEST_POINTS,
                    STATIC_LINEAR_CAST,
                ],
                0,
                1,
                other_type,
                8,
            ),
        ] {
            for (index, word) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    entry + 4 * u32::try_from(index).expect("index fits in a game word"),
                    word,
                );
            }
            e.mem.set_u8(entry + 0x10, flag_a);
            e.mem.set_u8(entry + 0x11, flag_b);
            typed_call!(
                FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    Ptr::new(dispatcher.addr()),
                    Ptr::new(entry),
                    type_a as i32,
                    type_b as i32
                )
            );
        }
    });
}

const STATIC_GET_CLOSEST_POINTS: u32 = 0x00d3_1110;
const STATIC_GET_PENETRATIONS: u32 = 0x00d3_12f0;
const STATIC_LINEAR_CAST: u32 = 0x00d3_0f50;
// Typed from 00d2e6d0
pub fn registration_for_the_types_8_and_0x12(e: &mut Engine, dispatcher: Ptr) {
    register_pair(e, dispatcher, 0x12, 0x00d2_e680, 0x00d2_df50);
}

// Typed from 00d2e760
pub fn registration_for_the_types_8_and_0x18(e: &mut Engine, dispatcher: Ptr) {
    register_pair(e, dispatcher, 0x18, 0x00d2_e680, 0x00d2_df50);
}

// Typed from 00d2e8e0
pub fn registration_for_the_types_8_and_0x16(e: &mut Engine, dispatcher: Ptr) {
    register_pair(e, dispatcher, 0x16, 0x00d2_e7f0, 0x00d2_e5a0);
}

// Typed from 00d2eb50
pub fn flip_toi_words_turns_the_block_at_this(e: &mut Engine, this: Ptr) {
    super::capsule_triangle_agent::flip_toi_words(e, this.addr());
}

// Typed from 00d2de20
pub fn hkp_bv_tree_stream_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    let this = this.addr();
    for word in 0..8 {
        e.mem.set_u32(this + 0x10 + 4 * word, 0);
    }
    let object = e.mem.u32(body_b.addr());
    let answer = e.vcall(object, 0x10, &args![]).u32();
    let contact_mgr = e.mem.u32(this + 8);
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        for (index, word) in [
            body_a.addr(),
            body_b.addr(),
            0,
            answer,
            third,
            contact_mgr,
            fourth,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(
                block + 4 * u32::try_from(index).expect("index fits in a game word"),
                word,
            );
        }
        typed_call!(
            FAMILY,
            0x00da_48e0,
            crate::havok::operations::hk_agent1n_machine_update_shape_collection_filter(
                e,
                Ptr::new(this + 0x30),
                Ptr::new(block)
            )
        );
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d2_e6d0, registration_for_the_types_8_and_0x12(Ptr)),
        entry!(0x00d2_e760, registration_for_the_types_8_and_0x18(Ptr)),
        entry!(0x00d2_e8e0, registration_for_the_types_8_and_0x16(Ptr)),
        entry!(0x00d2_eb50, flip_toi_words_turns_the_block_at_this(Ptr)),
        entry!(
            0x00d2_de20,
            hkp_bv_tree_stream_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d2_df90,
            hkp_bv_tree_stream_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
    ]
}
