//! The contact-side classes of the Havok SDK: the response modifier (the surface velocity it puts
//! on a constraint instance, and the disable marker it adds or removes), the listener that rejects
//! chassis collisions, and the manager that reports contact points and time-of-impact events to the
//! world's and the entities' callbacks.
//!
//! `hkpReportContactMgr` (Xbox PDB; vtable `010cc86c`, 0x1C bytes) keeps the world's callback owner
//! at `+0xC`, its two entities at `+0x10` and `+0x14` and a countdown of 16 bits at `+0x18` (the
//! number of contact processings to skip). Its factory (vtable `010cc8bc`) keeps a word at `+8`.
//! The events the functions hand to the callback utilities are locals of the exe's stack frames,
//! modelled as zeroed blocks of the same size (the exe leaves what it does not write
//! uninitialised). An entity's `+0x204` (16 bits) says whether it has callbacks to run.
//!
//! Floats: the vector maths is SSE (`f32` lane by lane, the exe's operand order); the x87 copies of
//! the event fields are single moves (`x87_quiet_bits`), which only quiet a signalling NaN.

use super::agents::time_stamp_low;
use super::bounds::load;
use super::bv_tree_agent3::zip_with as zip;
use super::{agents, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, sync_direct, typed_call, Engine};

type Vec4 = [f32; 4];

/// The sign mask of the vector negation (`010c44d0`).
const SIGN_MASK: u32 = 0x010c_44d0;
/// The lookup of a modifier of a given type on an instance (`00d277c0`, cdecl: instance, type);
/// answers the modifier or 0.
/// Adds a modifier block to an instance (`00d27960`, cdecl: instance, owner, block).
/// Removes the modifier of a type from an instance (`00d27690`, cdecl: instance, owner, type).

/// The profiling labels of the three response-modifier functions.
const LABEL_SET_SURFACE_VELOCITY: u32 = 0x010c_b7dc;
const LABEL_DISABLE_CONSTRAINT: u32 = 0x010c_b80c;
const LABEL_ENABLE_CONSTRAINT: u32 = 0x010c_b81c;
/// The end label every record pair closes with, and the TLS slot of the stream.
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_SLOT: u32 = 0x0126_835c;

/// The modifier types: the surface velocity (block of 0x30 bytes) and the disable marker
/// (block of 0x20 bytes).
const TYPE_SURFACE_VELOCITY: u32 = 0x1a;
const TYPE_DISABLE: u32 = 0x1b;

/// The vtable the second base (`+8`) is left with (a table of the pure-virtual stub), and the
/// `hkBaseObject` vtable the object ends as.
const SECOND_BASE_VTABLE: u32 = 0x010c_925c;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;

/// `SHUFPS dst, src, imm`: lanes 0 and 1 from `dst`, lanes 2 and 3 from `src`.
pub(in crate::havok) fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

/// A 12-byte profiling record (`label`, time stamp) while the thread's stream has room.
fn profile_record(e: &mut Engine, label: u32) {
    let slot = e.mem.u32(PROFILE_SLOT);
    let stream = sync_direct::tls_get_value(e, slot);
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        let stamp = time_stamp_low();
        e.mem.set_u32(cursor.wrapping_add(4), stamp);
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0xc));
    }
}

/// The low 16 bits of a word, what a 16-bit store keeps.
fn low_half(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

/// A modifier block of `size` bytes with the type in its first 16 bits and the size at `+0x10`
/// (16 bits), from the memory router's allocator (slot 4); 0 when the allocator answers 0.
fn allocate_modifier(e: &mut Engine, kind: u32, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    if block != 0 {
        e.mem.set_u16(block, low_half(kind));
        e.mem.set_u16(block.wrapping_add(0x10), low_half(size));
    }
    block
}

// Typed from 00e360f0
pub fn reject_chassis_listener_destruct(e: &mut Engine, this: Ptr) {
    e.mem
        .set_u32(this.addr().wrapping_add(8), SECOND_BASE_VTABLE);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00cdfcd0
pub fn response_modifier_set_surface_velocity(
    e: &mut Engine,
    source: Ptr,
    entity: u32,
    owner: Ptr,
    velocity: Ptr,
) {
    let instance = e.vcall(source.addr(), 0x40, &args![]).u32();
    if instance == 0 {
        return;
    }
    e.vcall(owner.addr(), 0x18, &args![]);
    profile_record(e, LABEL_SET_SURFACE_VELOCITY);
    let mut vector = [0u32, 4, 8, 12].map(|lane| e.mem.u32(velocity.addr().wrapping_add(lane)));
    if e.mem.u32(instance.wrapping_add(0x14)) == entity {
        let mask = [0u32, 4, 8, 12].map(|lane| e.mem.u32(SIGN_MASK.wrapping_add(lane)));
        for lane in 0..4 {
            vector[lane] ^= mask[lane];
        }
    }
    let modifier = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_77c0, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_find_modifier(e,crate::word_as(instance),crate::word_as(TYPE_SURFACE_VELOCITY)); registers instance, TYPE_SURFACE_VELOCITY)
        .u32();
    if modifier != 0 {
        for lane in 0..4u32 {
            e.mem.set_u32(
                modifier.wrapping_add(0x20 + 4 * lane),
                vector[lane as usize],
            );
        }
    } else {
        let block = allocate_modifier(e, TYPE_SURFACE_VELOCITY, 0x30);
        if block == 0 {
            panic!("00cdfcd0: the new modifier block is null; the vector store at +0x20 faults");
        }
        for lane in 0..4u32 {
            e.mem
                .set_u32(block.wrapping_add(0x20 + 4 * lane), vector[lane as usize]);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7960, crate::havok::world_utilities::hkpworldconstraintutil_service::hkp_world_constraint_util_add_modifier(e,crate::word_as(instance),crate::word_as(owner),crate::word_as(block)));
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00cdff60
pub fn response_modifier_disable_constraint(e: &mut Engine, instance: Ptr, owner: Ptr) {
    e.vcall(owner.addr(), 0x18, &args![]);
    profile_record(e, LABEL_DISABLE_CONSTRAINT);
    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_77c0, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_find_modifier(e,crate::word_as(instance),crate::word_as(TYPE_DISABLE)); registers instance, TYPE_DISABLE).u32();
    if found == 0 {
        let block = allocate_modifier(e, TYPE_DISABLE, 0x20);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7960, crate::havok::world_utilities::hkpworldconstraintutil_service::hkp_world_constraint_util_add_modifier(e,crate::word_as(instance),crate::word_as(owner),crate::word_as(block)));
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00ce0020
pub fn response_modifier_enable_constraint(e: &mut Engine, instance: Ptr, owner: Ptr) {
    e.vcall(owner.addr(), 0x18, &args![]);
    profile_record(e, LABEL_ENABLE_CONSTRAINT);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7690, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_and_delete_modifier(e,crate::word_as(instance),crate::word_as(owner),crate::word_as(TYPE_DISABLE)));
    let internal = e.mem.u32(instance.addr().wrapping_add(0x30));
    let results = e.mem.u32(internal.wrapping_add(0x1c));
    if results != 0 {
        let data = e.mem.u32(instance.addr().wrapping_add(0xc));
        let count = e.with_stack(8, |e, record| {
            e.mem.set_u8(record.addr().wrapping_add(4), 1);
            let flag = e.mem.u32(record.addr().wrapping_add(4));
            e.vcall(data, 0x24, &args![flag, record]);
            e.mem.i32(record.addr().wrapping_add(4))
        });
        for index in 0..count.max(0) as u32 {
            e.mem.set_f32(results.wrapping_add(index * 8), 0.0);
            e.mem.set_f32(results.wrapping_add(index * 8 + 4), 0.0);
        }
    }
    profile_record(e, PROFILE_END);
}

/// The velocity of the point at offset `r` of a body: `w x r + linear`, the products in the order
/// the code multiplies them.
fn point_velocity(r: Vec4, w: Vec4, linear: Vec4) -> Vec4 {
    let first = zip(shufps(w, w, 0xc9), shufps(r, r, 0xd2), |a, b| a * b);
    let second = zip(shufps(w, w, 0xd2), shufps(r, r, 0xc9), |a, b| a * b);
    zip(zip(first, second, |a, b| a - b), linear, |a, b| a + b)
}

/// The event constructor (`00cfcba0`, `this` = the event, ten stack words, the last a float).
const EVENT_CONSTRUCT: u32 = 0x00cf_cba0;

/// The manager's vtable, and its factory's.
const REPORT_CONTACT_MGR_VTABLE: u32 = 0x010c_c86c;
const REPORT_CONTACT_MGR_FACTORY_VTABLE: u32 = 0x010c_c8bc;

/// Whether the entity has callbacks (`+0x204`, 16 bits, non-zero).
fn has_callbacks(e: &Engine, entity: u32) -> bool {
    e.mem.u16(entity.wrapping_add(0x204)) != 0
}

/// The smaller of the two 16-bit values at `+0xAA` of the objects, compared unsigned.
fn smaller_word(e: &Engine, first: u32, second: u32) -> u16 {
    e.mem
        .u16(first.wrapping_add(0xaa))
        .min(e.mem.u16(second.wrapping_add(0xaa)))
}

// Typed from 00cfc5a0
pub fn report_contact_mgr_construct(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    entity_a: Ptr,
    entity_b: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(8), 1);
    e.mem.set_u32(me, REPORT_CONTACT_MGR_VTABLE);
    let countdown = smaller_word(e, entity_b.addr(), entity_a.addr());
    e.mem.set_u32(me.wrapping_add(0x10), entity_a.addr());
    e.mem.set_u32(me.wrapping_add(0x14), entity_b.addr());
    e.mem.set_u16(me.wrapping_add(0x18), countdown);
    e.mem.set_u32(me.wrapping_add(0xc), owner);
    this
}

// Typed from 00cfc5f0
#[allow(clippy::too_many_arguments)]
pub fn report_contact_mgr_add_contact_point_impl(
    e: &mut Engine,
    this: Ptr,
    p1: u32,
    p2: u32,
    p3: u32,
    p4: Ptr,
    p5: u32,
    point: Ptr,
) -> u32 {
    let me = this.addr();
    let first = e.mem.u32(me.wrapping_add(0x10));
    let second = e.mem.u32(me.wrapping_add(0x14));
    let p = load(e, point.addr());
    let r_first = zip(p, load(e, first.wrapping_add(0x140)), |a, b| a - b);
    let r_second = zip(p, load(e, second.wrapping_add(0x140)), |a, b| a - b);
    let v_second = point_velocity(
        r_second,
        load(e, second.wrapping_add(0x1c0)),
        load(e, second.wrapping_add(0x1b0)),
    );
    let v_first = point_velocity(
        r_first,
        load(e, first.wrapping_add(0x1c0)),
        load(e, first.wrapping_add(0x1b0)),
    );
    let normal = load(e, point.addr().wrapping_add(0x10));
    let relative = zip(v_second, v_first, |a, b| a - b);
    let along = sum3(zip(relative, normal, |a, b| a * b));
    e.with_stack(0x40, |e, event| {
        e.call(
            EVENT_CONSTRUCT,
            &args![
                event,
                0u32,
                this,
                p3,
                p4,
                p1,
                p2,
                point,
                p5,
                0u32,
                x87_quiet_bits(along.to_bits())
            ],
        );
        let world = e.mem.u32(me.wrapping_add(0xc));
        typed_call!(
            FAMILY,
            0x00d0_1850,
            super::listeners::world_contact_point_added(e, Ptr::new(world), event.addr())
        );
        if has_callbacks(e, first) {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                super::listeners::entity_contact_point_added(e, Ptr::new(first), event.addr())
            );
        }
        if has_callbacks(e, second) {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                super::listeners::entity_contact_point_added(e, Ptr::new(second), event.addr())
            );
        }
        if e.mem.u32(event.addr().wrapping_add(0x20)) == 1 {
            let key = e.mem.u32(p4.addr().wrapping_add(4));
            e.vcall(me, 0x14, &args![0u32, key]);
            return 0xffff;
        }
        let countdown = e.mem.u16(event.addr().wrapping_add(0x32));
        e.mem.set_u16(me.wrapping_add(0x18), countdown);
        0
    })
}

// Typed from 00cfc760
#[allow(clippy::too_many_arguments)]
pub fn report_contact_mgr_add_toi_impl(
    e: &mut Engine,
    this: Ptr,
    p1: u32,
    p2: u32,
    p3: u32,
    p4: Ptr,
    p5: f32,
    p6: u32,
    p7: u32,
    fraction: Ptr,
    out: Ptr,
) -> u32 {
    let me = this.addr();
    e.mem.set_u8(out.addr().wrapping_add(0xc), 0);
    e.mem.set_u8(out.addr().wrapping_add(0xe), 0);
    e.mem.set_u8(out.addr().wrapping_add(0xd), 0);
    e.mem.set_u8(out.addr().wrapping_add(0xf), 1);
    let first = e.mem.u32(me.wrapping_add(0x10));
    let fraction_bits = x87_quiet_bits(e.mem.u32(fraction.addr()));
    let second = e.mem.u32(me.wrapping_add(0x14));
    e.with_stack(0x34, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at, p1);
        e.mem.set_u32(at.wrapping_add(0x10), p6);
        e.mem.set_u32(at.wrapping_add(4), p2);
        e.mem.set_u32(at.wrapping_add(0x14), p7);
        e.mem.set_u32(at.wrapping_add(0x1c), fraction_bits);
        e.mem.set_u32(at.wrapping_add(0x28), p3);
        e.mem.set_f32(at.wrapping_add(0x30), x87_quiet(p5));
        e.mem.set_u32(at.wrapping_add(0x2c), p4.addr());
        let world = e.mem.u32(me.wrapping_add(0xc));
        e.mem.set_u32(at.wrapping_add(8), 0);
        e.mem.set_u32(at.wrapping_add(0x18), out.addr());
        e.mem.set_u32(at.wrapping_add(0x24), me);
        e.mem.set_u32(at.wrapping_add(0x20), 0);
        typed_call!(
            FAMILY,
            0x00d0_1850,
            super::listeners::world_contact_point_added(e, Ptr::new(world), event.addr())
        );
        if has_callbacks(e, first) {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                super::listeners::entity_contact_point_added(e, Ptr::new(first), event.addr())
            );
        }
        if has_callbacks(e, second) {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                super::listeners::entity_contact_point_added(e, Ptr::new(second), event.addr())
            );
        }
        let status = e.mem.u32(at.wrapping_add(0x20));
        if status == 1 {
            let key = e.mem.u32(p4.addr().wrapping_add(4));
            e.vcall(me, 0x20, &args![key, out]);
            return e.mem.u32(at.wrapping_add(0x20));
        }
        let updated = x87_quiet_bits(e.mem.u32(at.wrapping_add(0x1c)));
        e.mem.set_u32(fraction.addr(), updated);
        status
    })
}

// Typed from 00cfc860
pub fn report_contact_mgr_remove_toi_impl(e: &mut Engine, this: Ptr, p1: u32, p2: u32) {
    let me = this.addr();
    let first = e.mem.u32(me.wrapping_add(0x10));
    let world = e.mem.u32(first.wrapping_add(8));
    let second = e.mem.u32(me.wrapping_add(0x14));
    e.with_stack(0x20, |e, event| {
        let at = event.addr();
        e.mem.set_u16(at, 0xffff);
        e.mem.set_u32(at.wrapping_add(4), p2);
        e.mem.set_u32(at.wrapping_add(0x14), me);
        e.mem.set_u32(at.wrapping_add(8), first);
        e.mem.set_u32(at.wrapping_add(0xc), second);
        e.mem.set_u32(at.wrapping_add(0x18), p1);
        typed_call!(
            FAMILY,
            0x00d0_1900,
            super::listeners::world_contact_point_removed(e, Ptr::new(world), event)
        );
        if has_callbacks(e, first) {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                super::listeners::entity_contact_point_removed(e, Ptr::new(first), event.addr())
            );
        }
        if has_callbacks(e, second) {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                super::listeners::entity_contact_point_removed(e, Ptr::new(second), event.addr())
            );
        }
    });
}

// Typed from 00cfc8e0
pub fn report_contact_mgr_remove_contact_point_impl(e: &mut Engine, this: Ptr, id: u16, p2: u32) {
    let me = this.addr();
    let first = e.mem.u32(me.wrapping_add(0x10));
    let second = e.mem.u32(me.wrapping_add(0x14));
    e.with_stack(0x20, |e, event| {
        let at = event.addr();
        e.mem.set_u16(at, id);
        e.mem.set_u32(at.wrapping_add(0x14), me);
        let world = e.mem.u32(me.wrapping_add(0xc));
        e.mem.set_u32(at.wrapping_add(4), 0);
        e.mem.set_u32(at.wrapping_add(8), first);
        e.mem.set_u32(at.wrapping_add(0xc), second);
        e.mem.set_u32(at.wrapping_add(0x18), p2);
        typed_call!(
            FAMILY,
            0x00d0_1900,
            super::listeners::world_contact_point_removed(e, Ptr::new(world), event)
        );
        if has_callbacks(e, first) {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                super::listeners::entity_contact_point_removed(e, Ptr::new(first), event.addr())
            );
        }
        if has_callbacks(e, second) {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                super::listeners::entity_contact_point_removed(e, Ptr::new(second), event.addr())
            );
        }
    });
}

// Typed from 00cfc960
pub fn report_contact_mgr_confirm_toi(
    e: &mut Engine,
    _this: Ptr,
    toi: Ptr,
    p2: u32,
    unused_2: u32,
) {
    let record = toi.addr();
    let first = e.mem.u32(record.wrapping_add(0xc));
    let second = e.mem.u32(record.wrapping_add(0x10));
    let third = e.mem.u32(record.wrapping_add(0x14));
    // The second and third argument words sit next to each other on the stack.
    e.with_stack(8, |e, words| {
        e.mem.set_u32(words.addr(), p2);
        e.mem.set_u32(words.addr().wrapping_add(4), unused_2);
        e.with_stack(0x34, |e, event| {
            let at = event.addr();
            e.mem.set_u32(at.wrapping_add(8), second);
            e.mem
                .set_u32(at.wrapping_add(0x14), record.wrapping_add(0x50));
            e.mem
                .set_u32(at.wrapping_add(0x18), record.wrapping_add(0x18));
            e.mem.set_u32(at.wrapping_add(0xc), third);
            e.mem.set_u32(at.wrapping_add(0x20), record.wrapping_add(4));
            e.mem.set_u32(at.wrapping_add(0x24), words.addr());
            e.mem.set_u32(at.wrapping_add(4), first);
            e.mem.set_u32(at.wrapping_add(0x10), 0);
            e.mem.set_u8(at.wrapping_add(0x1c), 0);
            e.mem.set_u8(at.wrapping_add(0x1d), 0);
            e.mem.set_u8(at.wrapping_add(0x1e), 0);
            e.mem.set_u32(at, 2);
            e.mem
                .set_u32(at.wrapping_add(0x28), record.wrapping_add(0x2c));
            e.mem.set_u32(at.wrapping_add(0x2c), 0);
            e.mem.set_u32(at.wrapping_add(0x30), 0);
            let world = e.mem.u32(first.wrapping_add(8));
            typed_call!(
                FAMILY,
                0x00d0_0ca0,
                super::listeners::world_contact_point(e, Ptr::new(world), event.addr())
            );
            e.mem.set_u32(at, 0);
            if has_callbacks(e, first) {
                typed_call!(
                    FAMILY,
                    0x00cf_ff00,
                    super::listeners::entity_contact_point(e, Ptr::new(first), event.addr())
                );
            }
            e.mem.set_u32(at, 1);
            if has_callbacks(e, second) {
                typed_call!(
                    FAMILY,
                    0x00cf_ff00,
                    super::listeners::entity_contact_point(e, Ptr::new(second), event.addr())
                );
            }
        });
    });
}

// Typed from 00cfca20
pub fn report_contact_mgr_factory_construct(e: &mut Engine, this: Ptr, owner: u32) -> Ptr {
    e.mem.set_u16(this.addr().wrapping_add(6), 1);
    e.mem
        .set_u32(this.addr(), REPORT_CONTACT_MGR_FACTORY_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(8), owner);
    this
}

// Typed from 00cfca40
pub fn report_contact_mgr_factory_create_contact_mgr(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    _unused_2: u32,
) -> Ptr {
    let offset_first = i32::from(e.mem.i8(first.addr().wrapping_add(0x10))) as u32;
    let entity_a = first.addr().wrapping_add(offset_first);
    let offset_second = i32::from(e.mem.i8(second.addr().wrapping_add(0x10))) as u32;
    let entity_b = second.addr().wrapping_add(offset_second);
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x1c);
    let owner = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        FAMILY,
        0x00cf_c5a0,
        report_contact_mgr_construct(
            e,
            Ptr::new(block),
            owner,
            Ptr::new(entity_a),
            Ptr::new(entity_b)
        )
    )
}

/// How many words the zeroing loop of `processContactImpl` clears below the contact words:
/// `span / 0x30 - 1` with the signed division the compiler does through the magic multiplier
/// `0x2AAAAAAB` (high word of the 64-bit product, shifted right by 3, plus its sign bit).
fn contact_slots(span: i32) -> i32 {
    let high = ((i64::from(span) * 0x2aaa_aaab) >> 32) as i32;
    let shifted = high >> 3;
    shifted
        .wrapping_add(((shifted as u32) >> 31) as i32)
        .wrapping_sub(1)
}

// Typed from 00cfca90
pub fn report_contact_mgr_process_contact_impl(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    _unused_2: u32,
    list: Ptr,
) {
    let me = this.addr();
    let counter = e.mem.u16(me.wrapping_add(0x18));
    e.mem
        .set_u16(me.wrapping_add(0x18), counter.wrapping_sub(1));
    if counter != 0 {
        return;
    }
    let offset_first = i32::from(e.mem.i8(first.addr().wrapping_add(0x10))) as u32;
    let entity_a = first.addr().wrapping_add(offset_first);
    let offset_second = i32::from(e.mem.i8(second.addr().wrapping_add(0x10))) as u32;
    let entity_b = second.addr().wrapping_add(offset_second);
    let countdown = smaller_word(e, entity_a, entity_b);
    e.mem.set_u16(me.wrapping_add(0x18), countdown);
    let end = e.mem.u32(list.addr());
    let span = end.wrapping_sub(list.addr()).wrapping_sub(0x10) as i32;
    let slots = contact_slots(span);
    e.with_stack(0x414, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at, first.addr());
        e.mem.set_u32(at.wrapping_add(4), second.addr());
        e.mem.set_u32(at.wrapping_add(0xc), list.addr());
        e.mem.set_u32(at.wrapping_add(0x410), me);
        if slots >= 0 {
            let mut slot = slots;
            loop {
                slot -= 1;
                let offset = 0x14u32.wrapping_add(4u32.wrapping_mul(slot as u32));
                assert!(
                    offset < 0x414,
                    "00cfca90: the contact words overrun the stack frame"
                );
                e.mem.set_u32(at.wrapping_add(offset), 0);
                if slot < 0 {
                    break;
                }
            }
        }
        let world = e.mem.u32(me.wrapping_add(0xc));
        typed_call!(
            FAMILY,
            0x00d0_19b0,
            super::listeners::world_contact_process(e, Ptr::new(world), event)
        );
        if has_callbacks(e, entity_a) {
            typed_call!(
                FAMILY,
                0x00d0_0270,
                super::listeners::entity_contact_process(e, Ptr::new(entity_a), event.addr())
            );
        }
        if has_callbacks(e, entity_b) {
            typed_call!(
                FAMILY,
                0x00d0_0270,
                super::listeners::entity_contact_process(e, Ptr::new(entity_b), event.addr())
            );
        }
    });
}
