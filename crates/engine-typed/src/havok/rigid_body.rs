//! `hkpRigidBody` and its construction info: the body's destructor and constructors, the shape
//! and motion setters, the cached shape info, the queued operations of a locked world, the
//! construction info's round trip, the clone and the property copy.
//!
//! `hkpRigidBody` holds its Havok `hkpEntity` base words at their PC offsets: the world at `+8`,
//! the shape at `+0x10`, the motion state at `+0xF0`, the embedded motion at `+0xE0`, the motion
//! type at `+0xE8` and the `hkpWorldObject` properties at `+0x78`. A world's lock count is at
//! `+0x94`, its pending flag at `+0x9C`.
//!
//! Floats: the SSE vector maths is `f32` lane by lane in the exe's operand order; the x87 steps
//! run at the running thread's precision (`at_precision!`; the extent's product through
//! `x87_steps!`); the x87 copies are moves that only quiet a signalling NaN (`x87_quiet`).

use super::agents::copy_float as quiet_copy;
use super::world::router_alloc as allocate_block;
use super::{agents, world, FAMILY};
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};
use std::cmp::Ordering;

/// `hkReferencedObject::addReference` and `removeReference` (`00c90510`, `00c905b0`, `this`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

/// The cdecl helper `00d21960` (`(shape)`) answering a byte limit for the shape-key level.
/// The error reporter object the constructor reports through (a pointer at `01268360`).
const ERROR_REPORTER: u32 = 0x0126_8360;
/// The assertion text and the file name the constructor reports with line 0x149.
const ASSERT_MESSAGE: u32 = 0x010c_78d0;
const ASSERT_FILE: u32 = 0x010c_78b0;
/// The constant address `getAabb` (shape slot 0x1C) takes as its first argument.
const SHAPE_TRANSFORM: u32 = 0x0126_8370;
/// Floats and doubles of the exe's data read below.
const HALF: u32 = 0x0101_6248;
const EXTENT_SCALE: u32 = 0x010c_78a8;
const EXTENT_DEFAULT: u32 = 0x0101_e2bc;
const UNSET_VALUE_DOUBLE: u32 = 0x0104_e138;
const MINUS_ONE: u32 = 0x0101_2054;
const UNSET_VALUE: u32 = 0x0104_da48;
const DAMPING_TABLE: u32 = 0x010c_7948;
/// The vtable of the block `clone` makes for the extra data at +0x1F8.
const EXTRA_DATA_VTABLE: u32 = 0x010c_6c64;
/// The vtable `hkpRigidBody` writes at +0.
const RIGID_BODY_VTABLE: u32 = 0x010c_7888;
/// Vtables of the two motion constructors this unit holds.
const CHARACTER_MOTION_VTABLE: u32 = 0x010c_6ea4;
const SPHERE_MOTION_VTABLE: u32 = 0x010c_6d54;
/// The motion base constructor (`00c86530`, `this`, `(position, rotation, 0)`).
/// `hkpEntity::isActive` (`00c9bff0`, `this` = the entity, `(out)`).
/// `hkpSimulation::collideEntitiesBroadPhaseDiscrete` (`00cf9c60`, cdecl
/// `(entities, count, world)`).
/// `hkUFloat8::operator=(const float&)` (`00ca9360`, `this`, `(pointer to float)`).
/// The motion constructors `createDynamicRigidMotion` selects (`this` = the buffer,
/// `(position, rotation)`).
const SPHERE_MOTION_CONSTRUCT: u32 = 0x00ca_9270;
const BOX_MOTION_CONSTRUCT: u32 = 0x00d1_e690;
const MOTION_TYPE_SIX_CONSTRUCT: u32 = 0x00d2_1930;
const KEYFRAMED_MOTION_CONSTRUCT: u32 = 0x00d1_dfa0;
const CHARACTER_MOTION_CONSTRUCT: u32 = 0x00ca_9240;
const FIXED_MOTION_CONSTRUCT: u32 = 0x00d1_e160;
/// `0.8` as a `double` (`010217d8`) and the keyframed motion's `1.0e6f` (`0108cb00`).
const INERTIA_RATIO: u32 = 0x0102_17d8;
const KEYFRAMED_DAMPING: u32 = 0x0108_cb00;

/// Whether `value <= 0.0` with both sides ordered (`FLDZ`, `FCOMP`, `TEST AH,1`, `JNZ` skips
/// when `0.0 < value` or the compare is unordered).
fn is_non_positive(value: f32) -> bool {
    matches!(
        value.partial_cmp(&0.0),
        Some(Ordering::Less | Ordering::Equal)
    )
}

/// The low byte of a word, what an 8-bit store keeps.
fn low_byte(word: u32) -> u8 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u8
    }
}

/// The exe's `double` at `at` as `R` holds it: exactly, except as an `f32` (rounded to a float).
fn load_double<R: Real>(e: &Engine, at: u32) -> R {
    R::narrow(e.global::<f64>(at))
}

/// Copies `len` bytes (the exe's `MOVAPS` or dword copies).
fn copy_bytes(e: &mut Engine, from: u32, to: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}

/// The world of `body` (+8) when it is non-null and its lock count (+0x94) is non-zero.
fn locked_world(e: &Engine, body: Ptr) -> Option<u32> {
    let world = e.mem.u32(body.addr().wrapping_add(8));
    if world != 0 && e.mem.u32(world.wrapping_add(0x94)) != 0 {
        Some(world)
    } else {
        None
    }
}

/// The end of a locked-world operation: drops the lock count and, at 0 with no pending flag,
// runs the two world flushes.
fn unlock_world(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world.wrapping_add(0x94)).wrapping_sub(1);
    e.mem.set_u32(world.wrapping_add(0x94), count);
    if count == 0 && e.mem.u8(world.wrapping_add(0x9c)) == 0 {
        if e.mem.u32(world.wrapping_add(0x8c)) != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1120,
                crate::havok::hkpworld_c::flush_pending_operations(e, crate::word_as(world))
            );
        }
        if e.mem.u32(world.wrapping_add(0xa4)) == 1 && e.mem.u32(world.wrapping_add(0x90)) != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1140,
                crate::havok::hkpworld_c::flush_body_operations(e, crate::word_as(world))
            );
        }
    }
}

// Typed from 00ca80a0
pub fn rigid_body_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), RIGID_BODY_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_cf60,
        crate::havok::entity_simulation::hkp_entity_destruct(e, crate::word_as(this))
    );
}

// Typed from 00ca80b0
pub fn rigid_body_get_motion_state(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0xf0))
}

// Typed from 00ca80c0
/// Whether the byte at +0xE9 (set by `00ca8630`) is anything but 0xFF.
pub fn rigid_body_has_deactivation(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr().wrapping_add(0xe9)) != 0xff
}

// Typed from 00ca80d0
pub fn rigid_body_set_extent(e: &mut Engine, vector: Ptr, target: Ptr) {
    let v = vector.addr();
    let first = x87_quiet(e.mem.f32(v));
    let second = x87_quiet(e.mem.f32(v.wrapping_add(4)));
    let third = x87_quiet(e.mem.f32(v.wrapping_add(8)));
    let low = if second > first { first } else { second };
    let smallest = if third > low { low } else { third };
    let limit: f32 = e.global(HALF);
    if smallest < limit {
        // `FMUL QWORD` (00ca812c): the double 0.2 exactly, the product then rounded once.
        let product =
            x87_steps!((R::load(smallest.to_bits()) * load_double::<R>(e, EXTENT_SCALE)).store());
        e.mem
            .set_f32(target.addr().wrapping_add(0x4c), f32::from_bits(product));
    } else {
        quiet_copy(e, EXTENT_DEFAULT, target.addr().wrapping_add(0x4c));
    }
}

// Typed from 00ca8150
pub fn rigid_body_update_cached_shape_info(e: &mut Engine, this: Ptr, shape: Ptr, out: Ptr) {
    let t = this.addr();
    let distance = e.with_stack(0x20, |e, bounds| {
        let b = bounds.addr();
        e.vcall(shape.addr(), 0x1c, &args![SHAPE_TRANSFORM, 0.0f32, bounds]);
        let min = [0u32, 1, 2, 3].map(|i| e.mem.f32(b.wrapping_add(4 * i)));
        let max = [0u32, 1, 2, 3].map(|i| e.mem.f32(b.wrapping_add(0x10 + 4 * i)));
        for (i, (high, low)) in (0u32..).zip(max.iter().zip(min.iter())) {
            e.mem.set_f32(out.addr().wrapping_add(4 * i), high - low);
        }
        let centre = [0u32, 1, 2, 3].map(|i| e.mem.f32(t.wrapping_add(0x170 + 4 * i)));
        let squares = |edge: &[f32; 4]| {
            let lane = |i: usize| (edge[i] - centre[i]) * (edge[i] - centre[i]);
            lane(2) + (lane(1) + lane(0))
        };
        let from_max = squares(&max);
        let from_min = squares(&min);
        if from_min < from_max {
            from_max
        } else {
            from_min
        }
    });
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, f64::from(distance))
    );
    let stored = at_precision!(R::narrow(root).store());
    e.mem
        .set_f32(t.wrapping_add(0x190), x87_quiet(f32::from_bits(stored)));
}

// Typed from 00ca84b0
pub fn rigid_body_set_shape(e: &mut Engine, this: Ptr, shape: Ptr) -> bool {
    let t = this.addr();
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        if e.mem.u32(world.wrapping_add(0x94)) != 0 {
            e.with_stack(0xc, |e, record| {
                e.mem.set_u8(record.addr(), 5);
                e.mem.set_u32(record.addr().wrapping_add(4), t);
                e.mem.set_u32(record.addr().wrapping_add(8), shape.addr());
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_1160,
                    crate::havok::hkpworld_c::enqueue_operation(
                        e,
                        crate::word_as(world),
                        crate::word_as(record)
                    )
                );
            });
            return false;
        }
        let count = e.mem.u32(world.wrapping_add(0x94)).wrapping_add(1);
        e.mem.set_u32(world.wrapping_add(0x94), count);
        let world = e.mem.u32(t.wrapping_add(8));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb5c10,
            crate::havok::world_simulation::remove_entity_bp(
                e,
                crate::word_as(world),
                crate::word_as(this)
            )
        );
    }
    let old = e.mem.u32(t.wrapping_add(0x10));
    e.mem.set_u32(t.wrapping_add(0x10), shape.addr());
    e.call(ADD_REFERENCE, &args![shape]);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.with_stack(0x10, |e, extent| {
        typed_call!(
            FAMILY,
            0x00ca_8150,
            rigid_body_update_cached_shape_info(e, this, shape, extent)
        );
        if old != 0 {
            let value = x87_quiet(e.mem.f32(t.wrapping_add(0x5c)));
            let unset: f64 = e.global(UNSET_VALUE_DOUBLE);
            if f64::from(value) != unset {
                quiet_copy(e, MINUS_ONE, t.wrapping_add(0x5c));
            }
        }
        if is_non_positive(e.mem.f32(t.wrapping_add(0x5c))) {
            typed_call!(
                FAMILY,
                0x00ca_80d0,
                rigid_body_set_extent(e, extent, Ptr::new(t.wrapping_add(0x10)))
            );
        }
    });
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_c040,
            crate::havok::entity_simulation::hkp_entity_set_cached_shape_data(
                e,
                crate::word_as(this),
                crate::word_as(world),
                crate::word_as(shape)
            )
        );
    }
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00d0_0640,
            super::listeners::world_entity_shape_set(e, Ptr::new(world), this.addr())
        );
    }
    typed_call!(
        FAMILY,
        0x00cf_fcf0,
        super::listeners::entity_shape_set(e, this)
    );
    let world = e.mem.u32(t.wrapping_add(8));
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb59f0,
            crate::havok::world_simulation::add_entity_bp(
                e,
                crate::word_as(world),
                crate::word_as(this)
            )
        );
        let world = e.mem.u32(t.wrapping_add(8));
        unlock_world(e, world);
    }
    true
}

// Typed from 00ca85f0
pub fn rigid_body_set_center_of_mass_local(e: &mut Engine, this: Ptr, centre: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x2c, &args![centre]);
    let shape = e.mem.u32(this.addr().wrapping_add(0x10));
    e.with_stack(0x10, |e, extent| {
        typed_call!(
            FAMILY,
            0x00ca_8150,
            rigid_body_update_cached_shape_info(e, this, Ptr::new(shape), extent)
        );
    });
}

// Typed from 00ca8630
pub fn rigid_body_apply_deactivation(e: &mut Engine, this: Ptr, flag: u8) {
    let t = this.addr();
    if flag == 0 {
        e.mem.set_u8(t.wrapping_add(0xe9), 0xff);
        e.mem.set_u16(t.wrapping_add(0xea), 0);
        e.mem.set_u16(t.wrapping_add(0xec), 0);
        return;
    }
    let world = e.mem.u32(t.wrapping_add(8));
    let nibble = e.mem.u8(t.wrapping_add(0xd4)) & 0xf;
    let (first, second, third) = if world != 0 {
        (
            u32::from(e.mem.u8(world.wrapping_add(0x305))),
            u32::from(e.mem.u8(world.wrapping_add(0x306))),
            u32::from(e.mem.u8(world.wrapping_add(0x307))),
        )
    } else {
        (0, 0, 0)
    };
    e.mem.set_u8(t.wrapping_add(0xe9), nibble);
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_0ed0,
        crate::havok::hkpworld_d::motion_filter_bits(
            e,
            crate::word_as(t.wrapping_add(0xe0)),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
}

// Typed from 00ca8700
pub fn rigid_body_warped(e: &mut Engine, body: Ptr) {
    let world = e.mem.u32(body.addr().wrapping_add(8));
    if world == 0 {
        return;
    }
    if e.mem.u32(world.wrapping_add(0x94)) != 0 {
        e.with_stack(8, |e, operation| {
            e.mem.set_u8(operation.addr(), 0x16);
            e.mem.set_u32(operation.addr().wrapping_add(4), body.addr());
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    crate::word_as(world),
                    crate::word_as(operation)
                )
            );
        });
        return;
    }
    e.mem.set_u32(world.wrapping_add(0x94), 1);
    let simulation = e.mem.u32(world.wrapping_add(8));
    e.with_stack(4, |e, entities| {
        e.mem.set_u32(entities.addr(), body.addr());
        e.vcall(simulation, 0x20, &args![entities, 1u32, world, 7u32]);
        if e.mem.u32(body.addr().wrapping_add(0x10)) != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_9c60, crate::havok::simple_contacts::hkpsimulation_simulation_steps::hkp_simulation_collide_entities_broad_phase_discrete(e,crate::word_as(entities),crate::word_as(1u32),crate::word_as(world)));
        }
    });
    let active = e.with_stack(4, |e, out| {
        let flag = engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_bff0, crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(e,crate::word_as(body),crate::word_as(out)); registers body, out).u32();
        e.mem.u8(flag) != 0
    });
    if !active {
        if e.mem.u8(world.wrapping_add(0xd6)) != 0 && e.mem.u8(body.addr().wrapping_add(0xe8)) != 5
        {
            typed_call!(FAMILY, 0x00c9_c1d0, super::bodies::activate(e, body));
        }
        typed_call!(
            FAMILY,
            0x00d0_17b0,
            super::listeners::world_inactive_entity_moved(e, Ptr::new(world), body.addr())
        );
    }
    let listener = e.mem.u32(world.wrapping_add(0x5c));
    if listener != 0 {
        e.vcall(listener, 0x14, &args![0u32]);
    }
    unlock_world(e, world);
}

// Typed from 00ca8800
pub fn rigid_body_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x30, &args![position]);
    typed_call!(FAMILY, 0x00ca_8700, rigid_body_warped(e, this));
}

// Typed from 00ca8830
pub fn rigid_body_set_rotation(e: &mut Engine, this: Ptr, rotation: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x34, &args![rotation]);
    typed_call!(FAMILY, 0x00ca_8700, rigid_body_warped(e, this));
}

// Typed from 00ca8890
pub fn rigid_body_set_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x3c, &args![transform]);
    typed_call!(FAMILY, 0x00ca_8700, rigid_body_warped(e, this));
}

// Typed from 00ca88c0
pub fn rigid_body_set_motion_float_c(e: &mut Engine, this: Ptr, value: f32) {
    e.vcall(
        this.addr().wrapping_add(0xe0),
        0xc,
        &args![x87_quiet(value)],
    );
}

// Typed from 00ca88e0
pub fn rigid_body_set_motion_float_10(e: &mut Engine, this: Ptr, value: f32) {
    e.vcall(
        this.addr().wrapping_add(0xe0),
        0x10,
        &args![x87_quiet(value)],
    );
}

// Typed from 00ca8920
pub fn rigid_body_motion_slot_1c(e: &mut Engine, this: Ptr, out: Ptr) {
    e.vcall(this.addr().wrapping_add(0xe0), 0x1c, &args![out]);
}

// Typed from 00ca8960
pub fn rigid_body_move(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) {
    if let Some(world) = locked_world(e, this) {
        e.with_stack(0xc, |e, record| {
            e.mem.set_u8(record.addr(), 0x18);
            e.mem.set_u32(record.addr().wrapping_add(4), this.addr());
            let block = allocate_block(e, 0x20);
            e.mem.set_u32(record.addr().wrapping_add(8), block);
            copy_bytes(e, position.addr(), block, 0x10);
            copy_bytes(e, rotation.addr(), block.wrapping_add(0x10), 0x10);
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    crate::word_as(world),
                    crate::word_as(record)
                )
            );
        });
    } else {
        typed_call!(
            FAMILY,
            0x00ca_8860,
            world::body_set_position_and_rotation(e, this, position, rotation)
        );
    }
}

/// Shared body of `00ca8a80` and `00ca8b80`: with the world locked, queues `operation` (the
// body at +4, the three floats of `vector` copied at +8, +0xC and +0x10); otherwise
/// activates the body and jumps into the embedded motion's `slot` with `vector`.
fn queue_or_forward_vector(e: &mut Engine, this: Ptr, vector: Ptr, operation: u8, slot: u32) {
    if let Some(world) = locked_world(e, this) {
        e.with_stack(0x14, |e, record| {
            let r = record.addr();
            e.mem.set_u8(r, operation);
            e.mem.set_u32(r.wrapping_add(4), this.addr());
            quiet_copy(e, vector.addr(), r.wrapping_add(8));
            quiet_copy(e, vector.addr().wrapping_add(4), r.wrapping_add(0xc));
            quiet_copy(e, vector.addr().wrapping_add(8), r.wrapping_add(0x10));
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    crate::word_as(world),
                    crate::word_as(record)
                )
            );
        });
    } else {
        typed_call!(FAMILY, 0x00c9_c1d0, super::bodies::activate(e, this));
        e.vcall(this.addr().wrapping_add(0xe0), slot, &args![vector]);
    }
}

// Typed from 00ca8a80
pub fn rigid_body_queue_vector_1b(e: &mut Engine, this: Ptr, vector: Ptr) {
    queue_or_forward_vector(e, this, vector, 0x1b, 0x4c);
}

// Typed from 00ca8b80
pub fn rigid_body_queue_vector_1d(e: &mut Engine, this: Ptr, vector: Ptr) {
    queue_or_forward_vector(e, this, vector, 0x1d, 0x54);
}

// Typed from 00ca8af0
pub fn rigid_body_queue_pair_1c(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    if let Some(world) = locked_world(e, this) {
        e.with_stack(0xc, |e, record| {
            e.mem.set_u8(record.addr(), 0x1c);
            e.mem.set_u32(record.addr().wrapping_add(4), this.addr());
            let block = allocate_block(e, 0x20);
            e.mem.set_u32(record.addr().wrapping_add(8), block);
            copy_bytes(e, second.addr(), block, 0x10);
            copy_bytes(e, first.addr(), block.wrapping_add(0x10), 0x10);
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    crate::word_as(world),
                    crate::word_as(record)
                )
            );
        });
    } else {
        typed_call!(FAMILY, 0x00c9_c1d0, super::bodies::activate(e, this));
        e.vcall(this.addr().wrapping_add(0xe0), 0x50, &args![first, second]);
    }
}

// Typed from 00ca8bf0
/// Writes a byte at `out`: 0 without a shape (+0x10), else 1 unless a size check fails. For
/// motion types other than 4 and 5 and shape kinds (+0xC of the shape) 0xA or 8 the count
/// from slot 4 of the object slot 0x10 of the shape returns must not exceed 100. Shape kind
/// 0x17 or 7 asks the same of the object embedded at shape + 0x10, kind 9 likewise (using the
/// shape read first), and kind 0xF always fails. Answers `out`.
pub fn rigid_body_shape_key_fits(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let t = this.addr();
    let shape = e.mem.u32(t.wrapping_add(0x10));
    if shape == 0 {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    let motion = e.mem.u8(t.wrapping_add(0xe8));
    let kind = e.mem.u32(shape.wrapping_add(0xc));
    let mut fits = true;
    if motion != 5 && motion != 4 && (kind == 0xa || kind == 8) {
        let inner = e.vcall(shape, 0x10, &args![]).u32();
        if e.vcall(inner, 4, &args![]).i32() > 0x64 {
            fits = false;
        }
    }
    // Kinds 0x17 and 7 have separate but identical blocks in the exe.
    let embedded = match kind {
        0x17 | 7 => Some(e.mem.u32(t.wrapping_add(0x10)).wrapping_add(0x10)),
        0xf => {
            fits = false;
            None
        }
        9 => Some(shape.wrapping_add(0x10)),
        _ => None,
    };
    if let Some(object) = embedded {
        if e.vcall(object, 4, &args![]).i32() > 0x64 {
            fits = false;
        }
    }
    e.mem.set_u8(out.addr(), u8::from(fits));
    out
}

// Typed from 00ca9240
pub fn character_motion_construct(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6530,
        crate::havok::mopp_compilation::hkpmotion_callback::construct(
            e,
            crate::word_as(this),
            crate::word_as(position),
            crate::word_as(rotation),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr(), CHARACTER_MOTION_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(8), 7);
    this
}

// Typed from 00ca9270
pub fn sphere_motion_construct(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6530,
        crate::havok::mopp_compilation::hkpmotion_callback::construct(
            e,
            crate::word_as(this),
            crate::word_as(position),
            crate::word_as(rotation),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr(), SPHERE_MOTION_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(8), 2);
    this
}

// Typed from 00ca8420
pub fn rigid_body_set_motion_type(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    let world = e.mem.u32(this.addr().wrapping_add(8));
    if world != 0 && e.mem.u32(world.wrapping_add(0x94)) != 0 {
        e.with_stack(0xc, |e, operation| {
            let op = operation.addr();
            e.mem.set_u8(op, 4);
            e.mem.set_u32(op.wrapping_add(4), this.addr());
            e.mem.set_u8(op.wrapping_add(8), low_byte(first));
            e.mem.set_u8(op.wrapping_add(9), low_byte(second));
            e.mem.set_u8(op.wrapping_add(0xa), low_byte(third));
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    crate::word_as(world),
                    crate::word_as(operation)
                )
            );
        });
        return;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb6f70,
        crate::havok::world_simulation::set_rigid_body_motion_type(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    let world = e.mem.u32(this.addr().wrapping_add(8));
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00d0_06e0,
            super::listeners::world_entity_set_motion_type(e, Ptr::new(world), this.addr())
        );
    }
    typed_call!(
        FAMILY,
        0x00cf_fda0,
        super::listeners::entity_set_motion_type(e, this)
    );
}

// Typed from 00ca8240
/// `hkpRigidBody::createDynamicRigidMotion` (Xbox PDB): builds the motion for `motion_type`
/// in `buffer` with the constructor of its class (a null buffer gives a null motion): 1 picks
/// sphere (`00ca9270`) or box (`00d1e690`) from the diagonal of the inertia matrix (box
/// unless the smallest of the three entries is above 0.8 of the largest; an unordered
/// comparison also gives box), 2 sphere, 3 box, 4 keyframed (`00d1dfa0`; both damping values
/// become the constant `1.0e6` and the virtual set-up calls are skipped), 6 `00d21930`,
/// 7 character, anything else fixed. For every type but 4 the motion's vtable slots 0x1C
/// (the inertia), 0x2C (`sixth`) and 0xC (`mass`) are called. Then the two damping values
/// are assigned to the `hkUFloat8`s at +0xBC and +0xBD of the motion.
#[allow(clippy::too_many_arguments)]
pub fn create_dynamic_rigid_motion(
    e: &mut Engine,
    motion_type: u32,
    position: Ptr,
    rotation: Ptr,
    mass: f32,
    inertia: Ptr,
    sixth: u32,
    mut first_damping: f32,
    mut second_damping: f32,
    buffer: Ptr,
) {
    let constructor = match motion_type.wrapping_sub(1) {
        0 => {
            let diagonal =
                |e: &Engine, off: u32| x87_quiet(e.mem.f32(inertia.addr().wrapping_add(off)));
            let (a, b, c) = (diagonal(e, 0), diagonal(e, 0x14), diagonal(e, 0x28));
            let inner_min = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_e0f0,
                crate::havok::world_shapes::object_get(e, crate::word_as(b), crate::word_as(c))
            );
            let smallest = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_e0f0,
                crate::havok::world_shapes::object_get(
                    e,
                    crate::word_as(a),
                    crate::word_as(inner_min)
                )
            );
            let inner_max = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00c9_8210,
                crate::dispatch::runtime_objects::greater_float(
                    e,
                    crate::word_as(b),
                    crate::word_as(c)
                )
            ))
            .f32();
            let largest = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00c9_8210,
                crate::dispatch::runtime_objects::greater_float(
                    e,
                    crate::word_as(a),
                    crate::word_as(inner_max)
                )
            ))
            .f64();
            // `FCOMPP` then `TEST AH,0x41`: box unless `smallest > largest * 0.8`.
            let above = at_precision!(
                R::narrow(f64::from(smallest))
                    > R::narrow(largest) * load_double::<R>(e, INERTIA_RATIO)
            );
            if above {
                SPHERE_MOTION_CONSTRUCT
            } else {
                BOX_MOTION_CONSTRUCT
            }
        }
        1 => SPHERE_MOTION_CONSTRUCT,
        2 => BOX_MOTION_CONSTRUCT,
        3 => {
            let damping = x87_quiet(e.global::<f32>(KEYFRAMED_DAMPING));
            first_damping = damping;
            second_damping = damping;
            KEYFRAMED_MOTION_CONSTRUCT
        }
        5 => MOTION_TYPE_SIX_CONSTRUCT,
        6 => CHARACTER_MOTION_CONSTRUCT,
        _ => FIXED_MOTION_CONSTRUCT,
    };
    let motion = if buffer.addr() != 0 {
        match constructor {
            MOTION_TYPE_SIX_CONSTRUCT => typed_call!(
                FAMILY,
                0x00d2_1930,
                super::lifecycle::hkp_thin_box_motion_construct(
                    e,
                    buffer,
                    position.addr(),
                    rotation.addr()
                )
            )
            .addr(),
            FIXED_MOTION_CONSTRUCT => typed_call!(
                FAMILY,
                0x00d1_e160,
                super::lifecycle::hkp_fixed_rigid_motion_construct(e, buffer, position, rotation)
            )
            .addr(),
            _ => e
                .call(constructor, &args![buffer, position, rotation])
                .u32(),
        }
    } else {
        0
    };
    if motion_type != 4 {
        e.vcall(motion, 0x1c, &args![inertia]);
        e.vcall(motion, 0x2c, &args![sixth]);
        e.vcall(motion, 0xc, &args![x87_quiet(mass)]);
    }
    e.with_stack(8, |e, floats| {
        e.mem.set_f32(floats.addr(), first_damping);
        e.mem.set_f32(floats.addr().wrapping_add(4), second_damping);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(motion.wrapping_add(0xbc)),
                crate::word_as(floats)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(motion.wrapping_add(0xbd)),
                crate::word_as(floats.byte_add(4))
            )
        );
    });
}

// Typed from 00ca8c90
pub fn rigid_body_ctor(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    let t = this.addr();
    let c = cinfo.addr();
    let shape_word = e.mem.u32(c.wrapping_add(4));
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_cce0,
        crate::havok::methods::hkp_entity_construct(
            e,
            crate::word_as(this),
            crate::word_as(shape_word)
        )
    );
    e.mem.set_u32(t, RIGID_BODY_VTABLE);
    let flag = e.mem.u8(c.wrapping_add(0xc));
    e.mem.set_u8(t.wrapping_add(0x8c), flag);
    let word = e.mem.u16(c.wrapping_add(0xe));
    e.mem.set_u16(t.wrapping_add(0xaa), word);
    let first = e.mem.u32(c);
    e.mem.set_u32(t.wrapping_add(0x2c), first);
    let held = e.mem.u32(c.wrapping_add(8));
    if held != 0 {
        e.call(ADD_REFERENCE, &args![held]);
        let previous = e.mem.u32(t.wrapping_add(0x210));
        if previous != 0 {
            e.call(REMOVE_REFERENCE, &args![previous]);
        }
        e.mem.set_u32(t.wrapping_add(0x210), held);
        e.call(ADD_REFERENCE, &args![held]);
    }
    let motion = e.mem.u8(c.wrapping_add(0xb4));
    let extent_bits = if motion == 5 {
        let buffer = t.wrapping_add(0xe0);
        let built = if buffer != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00d1_e160,
                crate::havok::lifecycle::hkp_fixed_rigid_motion_construct(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(c.wrapping_add(0x10)),
                    crate::word_as(c.wrapping_add(0x20))
                )
            )
            .addr()
        } else {
            0
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(built.wrapping_add(0xbc)),
                crate::word_as(c.wrapping_add(0xa8))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(built.wrapping_add(0xbd)),
                crate::word_as(c.wrapping_add(0xac))
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_6420,
            crate::havok::fields::hkp_motion_set_deactivation_class(e, crate::word_as(built), 1u8)
        );
        e.mem.set_u32(t.wrapping_add(0x18), t.wrapping_add(0xf0));
        if is_non_positive(e.mem.f32(c.wrapping_add(0xb0))) {
            x87_quiet_bits(e.mem.u32(UNSET_VALUE))
        } else {
            x87_quiet_bits(e.mem.u32(c.wrapping_add(0xb0)))
        }
    } else {
        let mass = x87_quiet(e.mem.f32(c.wrapping_add(0x90)));
        let first_damping = x87_quiet(e.mem.f32(c.wrapping_add(0xa8)));
        let second_damping = x87_quiet(e.mem.f32(c.wrapping_add(0xac)));
        typed_call!(
            FAMILY,
            0x00ca_8240,
            create_dynamic_rigid_motion(
                e,
                i32::from(motion as i8) as u32,
                Ptr::new(c.wrapping_add(0x10)),
                Ptr::new(c.wrapping_add(0x20)),
                mass,
                Ptr::new(c.wrapping_add(0x50)),
                c.wrapping_add(0x80),
                first_damping,
                second_damping,
                Ptr::new(t.wrapping_add(0xe0)),
            )
        );
        let class = i32::from(e.mem.u8(c.wrapping_add(0xb6)) as i8) as u32;
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_6420,
            crate::havok::fields::hkp_motion_set_deactivation_class(
                e,
                crate::word_as(t.wrapping_add(0xe0)),
                crate::word_as(class)
            ); words t.wrapping_add(0xe0), class
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0056_16d0,
            crate::havok::keyframe::rigid_set_linear_velocity(
                e,
                crate::word_as(this),
                crate::word_as(c.wrapping_add(0x30))
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0056_1800,
            crate::havok::keyframe::rigid_set_angular_velocity(
                e,
                crate::word_as(this),
                crate::word_as(c.wrapping_add(0x40))
            )
        );
        e.mem.set_u32(t.wrapping_add(0x18), t.wrapping_add(0xf0));
        x87_quiet_bits(e.mem.u32(c.wrapping_add(0xb0)))
    };
    e.mem.set_u32(t.wrapping_add(0x5c), extent_bits);
    let enabled = u8::from(e.mem.u8(c.wrapping_add(0xb5)) != 0);
    typed_call!(
        FAMILY,
        0x00ca_8630,
        rigid_body_apply_deactivation(e, this, enabled)
    );
    quiet_copy(e, c.wrapping_add(0x94), t.wrapping_add(0x194));
    quiet_copy(e, c.wrapping_add(0x98), t.wrapping_add(0x198));
    let shape = e.mem.u32(t.wrapping_add(0x10));
    if shape != 0 {
        e.with_stack(0x10, |e, extent| {
            typed_call!(
                FAMILY,
                0x00ca_8150,
                rigid_body_update_cached_shape_info(e, this, Ptr::new(shape), extent)
            );
            if is_non_positive(e.mem.f32(t.wrapping_add(0x5c))) {
                typed_call!(
                    FAMILY,
                    0x00ca_80d0,
                    rigid_body_set_extent(e, extent, Ptr::new(t.wrapping_add(0x10)))
                );
            }
        });
    }
    let quality = e.mem.u8(c.wrapping_add(0xb7));
    let quality = if quality != 0xff {
        quality
    } else if e.mem.u8(t.wrapping_add(0xe8)) == 5 {
        0
    } else {
        u8::from(e.mem.u8(c.wrapping_add(0xb4)) != 4) + 1
    };
    e.mem.set_u8(t.wrapping_add(0x2a), quality);
    let byte = e.mem.u8(c.wrapping_add(0xb8));
    e.mem.set_u8(t.wrapping_add(0xd0), byte);
    if e.mem.u8(c.wrapping_add(0xbb)) != 0 {
        let flags = e.mem.u8(t.wrapping_add(0x21)) | 1;
        e.mem.set_u8(t.wrapping_add(0x21), flags);
    }
    quiet_copy(e, c.wrapping_add(0xa0), t.wrapping_add(0x90));
    quiet_copy(e, c.wrapping_add(0xa4), t.wrapping_add(0x94));
    let word = e.mem.u16(c.wrapping_add(0x9e));
    e.mem.set_u16(t.wrapping_add(0x1fe), word);
    let level = e.mem.u8(c.wrapping_add(0xba));
    if (level as i8) < 0 {
        let limit = low_byte(engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1960, crate::havok::pair_sorting_helpers::support_92_is_the_depth_of_the_hierarchy_dispatch::is_the_depth_of_the_hierarchy(e,crate::word_as(shape_word)); registers shape_word).u32());
        e.mem.set_u8(t.wrapping_add(0xd1), limit);
    } else {
        e.mem.set_u8(t.wrapping_add(0xd1), level);
        if level != 0 {
            let limit = low_byte(engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1960, crate::havok::pair_sorting_helpers::support_92_is_the_depth_of_the_hierarchy_dispatch::is_the_depth_of_the_hierarchy(e,crate::word_as(shape_word)); registers shape_word).u32());
            if level < limit {
                e.with_stack(0x210, |e, stream| {
                    let text = stream.addr().wrapping_add(0x10);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00cb_1600,
                        crate::havok::methods::hk_err_stream_construct(
                            e,
                            crate::word_as(stream),
                            crate::word_as(text),
                            0x200u32
                        )
                    );
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00cc_01c0,
                        crate::havok::operations::hkostream_query_offset(
                            e,
                            crate::word_as(stream),
                            crate::word_as(ASSERT_MESSAGE)
                        )
                    );
                    let reporter = e.mem.u32(ERROR_REPORTER);
                    e.vcall(
                        reporter,
                        0xc,
                        &args![1u32, 0x458a_1bb2u32, text, ASSERT_FILE, 0x149u32],
                    );
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00cc_00e0,
                        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
                    );
                });
            }
        }
    }
    let byte = e.mem.u8(c.wrapping_add(0xb9));
    e.mem.set_u8(t.wrapping_add(0xd2), byte);
    this
}

// Typed from 00ca8f50
pub fn rigid_body_get_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let t = this.addr();
    let c = cinfo.addr();
    let bit = e.mem.u8(t.wrapping_add(0x21)) & 1;
    e.mem.set_u8(c.wrapping_add(0xbb), bit);
    let byte = e.mem.u8(t.wrapping_add(0xd0));
    e.mem.set_u8(c.wrapping_add(0xb8), byte);
    let byte = e.mem.u8(t.wrapping_add(0xd1));
    e.mem.set_u8(c.wrapping_add(0xba), byte);
    let word = e.mem.u16(t.wrapping_add(0xaa));
    e.mem.set_u16(c.wrapping_add(0xe), word);
    let enabled = typed_call!(FAMILY, 0x00ca_80c0, rigid_body_has_deactivation(e, this));
    e.mem.set_u8(c.wrapping_add(0xb5), u8::from(enabled));
    let held = e.mem.u32(t.wrapping_add(0x210));
    e.mem.set_u32(c.wrapping_add(8), held);
    quiet_copy(e, t.wrapping_add(0x90), c.wrapping_add(0xa0));
    let byte = e.mem.u8(t.wrapping_add(0x8c));
    e.mem.set_u8(c.wrapping_add(0xc), byte);
    quiet_copy(e, t.wrapping_add(0x94), c.wrapping_add(0xa4));
    quiet_copy(e, t.wrapping_add(0x194), c.wrapping_add(0x94));
    quiet_copy(e, t.wrapping_add(0x198), c.wrapping_add(0x98));
    copy_bytes(e, t.wrapping_add(0x1b0), c.wrapping_add(0x30), 0x10);
    copy_bytes(e, t.wrapping_add(0x1c0), c.wrapping_add(0x40), 0x10);
    let mass = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6430, crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(e,crate::word_as(t.wrapping_add(0xe0))); registers t.wrapping_add(0xe0)).f32();
    e.mem.set_f32(c.wrapping_add(0x90), x87_quiet(mass));
    e.vcall(t.wrapping_add(0xe0), 0x14, &args![c.wrapping_add(0x50)]);
    let byte = e.mem.u8(t.wrapping_add(0xe8));
    e.mem.set_u8(c.wrapping_add(0xb4), byte);
    let byte = e.mem.u8(t.wrapping_add(0x19e));
    e.mem.set_u8(c.wrapping_add(0xb6), byte);
    let index = u32::from(e.mem.u8(t.wrapping_add(0x19c)));
    quiet_copy(e, DAMPING_TABLE + 4 * index, c.wrapping_add(0xa8));
    let index = u32::from(e.mem.u8(t.wrapping_add(0x19d)));
    quiet_copy(e, DAMPING_TABLE + 4 * index, c.wrapping_add(0xac));
    copy_bytes(e, t.wrapping_add(0x120), c.wrapping_add(0x10), 0x10);
    copy_bytes(e, t.wrapping_add(0x160), c.wrapping_add(0x20), 0x10);
    copy_bytes(e, t.wrapping_add(0x170), c.wrapping_add(0x80), 0x10);
    let shape = e.mem.u32(t.wrapping_add(0x10));
    e.mem.set_u32(c.wrapping_add(4), shape);
    let first = e.mem.u32(t.wrapping_add(0x2c));
    e.mem.set_u32(c, first);
    quiet_copy(e, t.wrapping_add(0x5c), c.wrapping_add(0xb0));
    let byte = e.mem.u8(t.wrapping_add(0x2a));
    e.mem.set_u8(c.wrapping_add(0xb7), byte);
    let shifted = (i32::from(e.mem.u16(t.wrapping_add(0x1fe)) as i16) << 16) as u32;
    e.mem.set_u32(c.wrapping_add(0x9c), x87_quiet_bits(shifted));
}

// Typed from 00ca90c0
pub fn rigid_body_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    let new = e.with_stack(0xc0, |e, cinfo| {
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_5ea0,
            crate::havok::rigid_body::rigid_body_cinfo_construct(e, crate::word_as(cinfo))
        );
        typed_call!(FAMILY, 0x00ca_8f50, rigid_body_get_cinfo(e, this, cinfo));
        let block = allocate_block(e, 0x220);
        e.mem.set_u16(block.wrapping_add(4), 0x220);
        typed_call!(
            FAMILY,
            0x00ca_8c90,
            rigid_body_ctor(e, Ptr::new(block), cinfo)
        )
        .addr()
    });
    copy_bytes(e, t.wrapping_add(0xe0), new.wrapping_add(0xe0), 0x120);
    let extra = e.mem.u32(t.wrapping_add(0x1f8));
    if extra != 0 {
        let copy = allocate_block(e, 0x120);
        e.mem.set_u16(copy.wrapping_add(4), 0x120);
        e.mem.set_u32(copy.wrapping_add(0x118), 0);
        e.mem.set_u32(copy, EXTRA_DATA_VTABLE);
        e.mem.set_u32(new.wrapping_add(0x1f8), copy);
        let source = e.mem.u32(t.wrapping_add(0x1f8));
        copy_bytes(e, source, copy, 0x120);
    }
    let motion_state = e.vcall(new, 0x10, &args![]).u32();
    e.mem.set_u32(new.wrapping_add(0x18), motion_state);
    typed_call!(
        FAMILY,
        0x00ca_92a0,
        rigid_body_copy_properties(e, Ptr::new(new), this)
    );
    let name = e.mem.u32(t.wrapping_add(0x74)) & 0xffff_fffe;
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(new.wrapping_add(0x74)),
            crate::word_as(name)
        )
    );
    let word = e.mem.u32(t.wrapping_add(0xc));
    e.mem.set_u32(new.wrapping_add(0xc), word);
    let property = e.mem.u32(t.wrapping_add(0xa0));
    if property != 0 {
        let cloned = e.vcall(property, 0xc, &args![new]).u32();
        e.mem.set_u32(new.wrapping_add(0xa0), cloned);
    }
    Ptr::new(new)
}

// Typed from 00ca92a0
pub fn rigid_body_copy_properties(e: &mut Engine, this: Ptr, other: Ptr) {
    let array = this.addr().wrapping_add(0x78);
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let size = e.mem.u32(array.wrapping_add(4)) as i32;
    let wanted = e.mem.u32(other.addr().wrapping_add(0x7c)) as i32;
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let keep = if wanted > size { size } else { wanted };
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            world::reserve(e, Ptr::new(allocator), Ptr::new(array), grown, 0x10)
        );
    }
    let mut source = e.mem.u32(other.addr().wrapping_add(0x78));
    let mut dest = e.mem.u32(array);
    for _ in 0..keep {
        copy_bytes(e, source, dest, 0x10);
        source = source.wrapping_add(0x10);
        dest = dest.wrapping_add(0x10);
    }
    let skipped = (keep as u32) << 4;
    let mut source = e
        .mem
        .u32(other.addr().wrapping_add(0x78))
        .wrapping_add(skipped);
    let mut dest = e.mem.u32(array).wrapping_add(skipped);
    let remaining = wanted.wrapping_sub(keep);
    for _ in 0..remaining {
        if dest != 0 {
            copy_bytes(e, source, dest, 0x10);
        }
        source = source.wrapping_add(0x10);
        dest = dest.wrapping_add(0x10);
    }
    e.mem.set_u32(array.wrapping_add(4), wanted as u32);
}

// Typed from 00ca9210
pub fn rigid_body_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00ca_80a0, rigid_body_destructor_body(e, this));
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let size = u32::from(e.mem.u16(this.addr().wrapping_add(4)));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00cf5ea0
pub fn rigid_body_cinfo_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for lane in [0u32, 4, 8, 12] {
        e.mem.set_u32(me.wrapping_add(0x10).wrapping_add(lane), 0);
    }
    let vector = [0u32, 4, 8, 12].map(|lane| e.mem.u32(CINFO_ROTATION_VECTOR.wrapping_add(lane)));
    for (lane, word) in (0u32..).zip(vector) {
        e.mem
            .set_u32(me.wrapping_add(0x20).wrapping_add(4 * lane), word);
    }
    for offset in [0x30u32, 0x40, 0x50, 0x60, 0x70] {
        for lane in [0u32, 4, 8, 12] {
            e.mem.set_u32(me.wrapping_add(offset).wrapping_add(lane), 0);
        }
    }
    e.mem.set_f32(me.wrapping_add(0x50), 1.0);
    e.mem.set_f32(me.wrapping_add(0x64), 1.0);
    e.mem.set_f32(me.wrapping_add(0x78), 1.0);
    e.mem.set_u8(me.wrapping_add(0xb4), 1);
    e.mem.set_f32(me.wrapping_add(0x90), 1.0);
    for lane in [0u32, 4, 8, 12] {
        e.mem.set_u32(me.wrapping_add(0x80).wrapping_add(lane), 0);
    }
    e.mem.set_f32(me.wrapping_add(0x94), 0.0);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_98));
    e.mem.set_u32(me.wrapping_add(0x98), bits);
    e.mem.set_f32(me.wrapping_add(0x9c), 1.0);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_A0));
    e.mem.set_u32(me.wrapping_add(0xa0), bits);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_A4));
    e.mem.set_u32(me.wrapping_add(0xa4), bits);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_A8_AC));
    e.mem.set_u32(me.wrapping_add(0xa8), bits);
    e.mem.set_u32(me.wrapping_add(0xac), bits);
    let bits = x87_quiet_bits(e.global::<u32>(CINFO_FLOAT_B0));
    e.mem.set_u32(me.wrapping_add(0xb0), bits);
    e.mem.set_u8(me.wrapping_add(0xb5), 1);
    e.mem.set_u8(me.wrapping_add(0xc), 1);
    e.mem.set_u16(me.wrapping_add(0xe), 0xffff);
    e.mem.set_u8(me.wrapping_add(0xb6), 2);
    e.mem.set_u8(me.wrapping_add(0xb7), 0xff);
    for offset in [0u32, 4, 8] {
        e.mem.set_u32(me.wrapping_add(offset), 0);
    }
    for offset in [0xb8u32, 0xb9, 0xba, 0xbb] {
        e.mem.set_u8(me.wrapping_add(offset), 0);
    }
    this
}

/// The cinfo constants: the vector stored at +0x20 and the floats loaded through the x87.
const CINFO_ROTATION_VECTOR: u32 = 0x010c_71b0;
const CINFO_FLOAT_98: u32 = 0x0101_81bc;
const CINFO_FLOAT_A0: u32 = 0x0101_6248;
const CINFO_FLOAT_A4: u32 = 0x0102_31a8;
const CINFO_FLOAT_A8_AC: u32 = 0x0102_226c;
const CINFO_FLOAT_B0: u32 = 0x0101_2054;
