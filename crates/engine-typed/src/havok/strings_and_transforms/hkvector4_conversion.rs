use crate::havok::collision_utilities::hkpconstraintatom_contact::load_lanes as load;
use crate::havok::convex_geometry::hkpconvexshape_sdk::store_lanes as store;
use crate::havok::vector_geometry::shuffle_lanes as shufps;
use engine_core::prelude::*;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}

fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}

fn rotate_by_quaternion(
    e: &Engine,
    quaternion: Lanes,
    vector: Lanes,
    cross: Lanes,
    products: Lanes,
) -> Lanes {
    let mut y_sum = splat(products, 1);
    y_sum[0] = engine_core::sse::add(y_sum[0], products[0]);
    let mut dot = splat(products, 2);
    dot[0] = engine_core::sse::add(dot[0], y_sum[0]);
    let w = shufps(quaternion, quaternion, 0xff);
    let cross_w = mul(cross, w);
    let w_squared = mul(w, w);
    let half_offsets = load(e, 0x010c_71e0);
    let biased = add_lanes(w_squared, half_offsets);
    let along = mul(biased, vector);
    let dot_q = mul(splat(dot, 0), quaternion);
    let combined = add_lanes(along, dot_q);
    let sum = add_lanes(cross_w, combined);
    add_lanes(sum, sum)
}

fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}

type Lanes = [f32; 4];

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

// Typed from 00c7f840
pub fn undoes_the_transform_of(e: &mut Engine, this: Ptr, transform: Ptr, vector: Ptr) {
    let t = transform.addr();
    let quaternion = load(e, t.wrapping_add(0x10));
    let translation = load(e, t);
    let difference = sub(load(e, vector.addr()), translation);
    let products = mul(quaternion, difference);
    let left = mul(
        shufps(quaternion, quaternion, 0xc9),
        shufps(difference, difference, 0xd2),
    );
    let right = mul(
        shufps(quaternion, quaternion, 0xd2),
        shufps(difference, difference, 0xc9),
    );
    let cross = sub(right, left);
    let rotated = rotate_by_quaternion(e, quaternion, difference, cross, products);
    store(e, this.addr(), rotated);
    let scale = load(e, t.wrapping_add(0x20));
    let estimate: Lanes = std::array::from_fn(|lane| engine_core::estimate::rcp(scale[lane]));
    let estimate_times_scale = mul(estimate, scale);
    let twice = add_lanes(estimate, estimate);
    let refined_part = mul(estimate_times_scale, estimate);
    let refined = sub(twice, refined_part);
    store(e, this.addr(), mul(refined, rotated));
}
