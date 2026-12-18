use super::BhkRigidBody;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
}

fn property_record(e: &mut Engine, body: u32) -> u32 {
    let property = e.with_stack(8, |e, out| {
        let result = typed_call!(
            FAMILY,
            0x00c8_5ef0,
            crate::havok::bodies::world_object_property(e, out, body, PROPERTY_KEY)
        )
        .addr();
        e.mem.u32(result)
    });
    if property == 0 {
        0
    } else {
        e.vcall(property, 0x3c, &args![]).u32()
    }
}

const PROPERTY_KEY: u32 = 0x0126_7b70;

const ANGLE_THRESHOLD: u32 = 0x0101_6978;

const DEFAULT_VECTOR: u32 = 0x0126_7e30;

const HALF_VECTOR: u32 = 0x010c_71e0;

const ONES_VECTOR: u32 = 0x010e_c7f0;

const SIGN_MASK: u32 = 0x010c_4c00;

const VSLOT_GET_CENTER_OF_MASS_IN_WORLD: u32 = 0xf0;

const VSLOT_GET_CENTER_OF_MASS_LOCAL: u32 = 0xec;

const VSLOT_GET_ROTATION_OV2: u32 = 0xd8;

type Vector = [f32; 4];

fn add_vectors(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn hk_body(e: &Engine, this: Ptr<BhkRigidBody>) -> u32 {
    if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    }
}

fn load_vector(e: &Engine, address: u32) -> Vector {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}

fn multiply(a: Vector, b: Vector) -> Vector {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn rotate_half(c: Vector, q: Vector, bias: Vector) -> Vector {
    let product = multiply(c, q);
    let dot = product[2] + (product[1] + product[0]);
    let forward = multiply([c[2], c[0], c[1], c[3]], [q[1], q[2], q[0], q[3]]);
    let backward = multiply([c[1], c[2], c[0], c[3]], [q[2], q[0], q[1], q[3]]);
    let scalar = splat(q[3]);
    let cross = multiply(subtract(forward, backward), scalar);
    let along = multiply(add_vectors(multiply(scalar, scalar), bias), c);
    let toward = multiply(splat(dot), q);
    add_vectors(cross, add_vectors(along, toward))
}

fn splat(value: f32) -> Vector {
    [value; 4]
}

fn squared_length(vector: Vector) -> f32 {
    let squares = multiply(vector, vector);
    squares[2] + (squares[1] + squares[0])
}

fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

// Typed from 00c8dcb0
pub fn bhk_rigid_body_force_add(e: &mut Engine, this: Ptr<BhkRigidBody>, world: u32) -> bool {
    let added = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5810,
        crate::havok::world_object::add(e, crate::word_as(this), crate::word_as(world))
    );
    if added {
        typed_call!(
            FAMILY,
            0x00c8_dac0,
            crate::havok::ragdoll_motion::add_act_con_to_world(e, this.cast(), world)
        );
    }
    let body = if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    };
    let record = property_record(e, body);
    if record != 0 {
        e.mem.set_u32(record + 0x24, world);
    }
    added
}

// Typed from 00c8de20
pub fn blends_the_velocity_towards_the_target(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    position: Ptr,
    rotation: Ptr,
    rate: f32,
    blend: f32,
) {
    let object = this.addr();
    let bias = load_vector(e, HALF_VECTOR);
    let (mut linear, mut angular) = e.with_stack(0x60, |e, scratch| {
        let area = scratch.addr();
        let (vector, current, conjugate, difference, axis) =
            (area, area + 0x10, area + 0x20, area + 0x30, area + 0x40);
        let centre = e
            .vcall(object, VSLOT_GET_CENTER_OF_MASS_LOCAL, &args![vector])
            .u32();
        let centre = load_vector(e, centre);
        let q = load_vector(e, rotation.addr());
        let rotated = rotate_half(centre, q, bias);
        let target = add_vectors(
            add_vectors(rotated, rotated),
            load_vector(e, position.addr()),
        );
        let world_centre = e
            .vcall(object, VSLOT_GET_CENTER_OF_MASS_IN_WORLD, &args![vector])
            .u32();
        let world_centre = load_vector(e, world_centre);
        let mut linear = multiply(splat(rate), subtract(target, world_centre));
        let length = squared_length(linear).sqrt();
        let limit = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_7b50, crate::cell_refs::reference_streams::bhk_rigid_body_gethk_max_linear_velocity(e,crate::word_as(this)); registers this).f32();
        if limit < length {
            let scale = crate::native::to_float(limit as f64 / length as f64);
            linear = multiply(splat(scale), linear);
        }
        let current_rotation = e
            .vcall(object, VSLOT_GET_ROTATION_OV2, &args![current])
            .u32();
        let current_rotation = load_vector(e, current_rotation);
        let sign_mask = [0, 4, 8, 12].map(|lane| e.mem.u32(SIGN_MASK + lane));
        let conjugated: Vector = [0, 1, 2, 3]
            .map(|lane| f32::from_bits(current_rotation[lane].to_bits() ^ sign_mask[lane]));
        store_vector(e, conjugate, conjugated);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(difference),
                rotation,
                Ptr::new(conjugate)
            )
        );
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(difference))
        );
        let default = load_vector(e, DEFAULT_VECTOR);
        store_vector(e, axis, default);
        let angle = typed_call!(
            FAMILY,
            0x00c7_4c20,
            crate::havok::maths::quaternion_angle(e, Ptr::new(difference))
        );
        let mut angular = default;
        if angle as f64 > e.global::<f64>(ANGLE_THRESHOLD) {
            typed_call!(
                FAMILY,
                0x00c7_4c90,
                crate::havok::keyframe::quaternion_axis(e, Ptr::new(difference), Ptr::new(axis))
            );
            let scaled = crate::native::to_float(angle as f64 * rate as f64);
            angular = multiply(splat(scaled), load_vector(e, axis));
        }
        let length = squared_length(angular).sqrt();
        let limit = typed_call!(
            FAMILY,
            0x00c8_cd20,
            crate::havok::rigid_body_updates::bhkrigidbody_dispatch::bhk_rigid_body_get_max_angular_velocity(
                e,
                this.cast()
            )
        );
        if limit < length {
            let scale = crate::native::to_float(limit as f64 / length as f64);
            angular = multiply(splat(scale), angular);
        }
        (linear, angular)
    });
    let world = typed_call!(
        FAMILY,
        0x00c8_7a40,
        crate::havok::bodies::world_of(e, this.cast())
    );
    if world != 0 {
        let gravity = e.mem.f32(world + 0x10 + 8);
        linear[2] = crate::native::to_float(
            linear[2] as f64 - (gravity as f64 * blend as f64) / rate as f64,
        );
    }
    let body = hk_body(e, this);
    let old_linear = load_vector(
        e,
        if body == 0 {
            DEFAULT_VECTOR
        } else {
            body + 0x1b0
        },
    );
    let ones = load_vector(e, ONES_VECTOR);
    let mix = splat(blend);
    linear = add_vectors(
        multiply(subtract(ones, mix), old_linear),
        multiply(mix, linear),
    );
    let old_angular = load_vector(
        e,
        if body == 0 {
            DEFAULT_VECTOR
        } else {
            body + 0x1c0
        },
    );
    angular = add_vectors(
        multiply(subtract(ones, mix), old_angular),
        multiply(mix, angular),
    );
    if body != 0 {
        e.with_stack(0x10, |e, velocity| {
            store_vector(e, velocity.addr(), linear);
            lock(e, this);
            typed_call!(
                FAMILY,
                0x0056_16d0,
                crate::havok::keyframe::rigid_set_linear_velocity(e, Ptr::new(body), velocity)
            );
            lock(e, this);
        });
    }
    let body = hk_body(e, this);
    if body != 0 {
        e.with_stack(0x10, |e, velocity| {
            store_vector(e, velocity.addr(), angular);
            lock(e, this);
            typed_call!(
                FAMILY,
                0x0056_1800,
                crate::havok::keyframe::rigid_set_angular_velocity(e, Ptr::new(body), velocity)
            );
            lock(e, this);
        });
    }
}
