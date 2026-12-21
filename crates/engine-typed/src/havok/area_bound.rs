//! `LoadedAreaBound`: six phantoms, the walls of a box around the loaded cells. A body that touches one
//! is pushed back in or moved to where it can stay.

use super::{filter, keyframe, maths, FAMILY};
use crate::multibound::GridCellArray;
use crate::{
    ai, cell_refs, collision, dispatch, extra_data, game_update, image, multibound, scene,
};
use engine_core::ptr::Ptr;
use engine_core::sse::{maxps, minps, mulps};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `hkVector4::set`, `setAll` and its copy; `hkAabb`'s constructor.
const VECTOR_COPY: u32 = 0x004a_3f10;
const PHANTOM_SIZE: u32 = 0x18;
const TRANSFORM_CONSTRUCT: u32 = 0x0056_ded0;
/// The floats the box's maximum and minimum start at, and the doubles that say neither moved.
const MAXIMUM_START: u32 = 0x0104_e148;
const MINIMUM_START: u32 = 0x0104_da48;
const MAXIMUM_EMPTY: u32 = 0x0104_e140;
const MINIMUM_EMPTY: u32 = 0x0104_e138;
/// The tolerance (`0.1f`) a body's shape is asked its box with.
const SHAPE_TOLERANCE: u32 = 0x0101_e2bc;
/// `-1.0`, a double.
const MINUS_ONE: u32 = 0x0101_a6b0;

/// `hkAabb::m_max`.
const AABB_MAXIMUM: u32 = 0x10;
const WALLS: u32 = 6;
/// The walls below and above the loaded cells.
const FLOOR: u32 = 0;
const CEILING: u32 = 1;
/// The collision layer of a character controller.
const LAYER_CHARACTER: u32 = 0x1e;
/// `hkpMotion::MotionType`s: keyframed, fixed, character.
const MOTIONS_LEFT_ALONE: [u32; 3] = [4, 5, 7];
/// `TESObjectREFR::IsActor`, `hkpShape::getAabb`, `hkpBroadPhase::getAabb`,
/// `bhkWorldObject::GethkWorld` and `bhkRigidBody::GetTransform`.
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_SHAPE_AABB: u32 = 0x1c;
const SLOT_BROAD_PHASE_AABB: u32 = 0x3c;
const SLOT_HAVOK_WORLD: u32 = 0x94;
const SLOT_TRANSFORM: u32 = 0xf4;

image! {
    /// `LoadedAreaBound` (Xbox PDB), an `NiRefObject`.
    pub struct LoadedAreaBound / LoadedAreaBoundImage: 0x44 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// The walls, counted pointers to `bhkAabbPhantom`s.
        0x08 spPhantomA: [u32; 6],
        0x20 pCurrentCell: u32,
        /// The walls (a bit each) every body touched at the last update.
        0x24 HitMap: [u32; 4],
        0x34 fBoundOffset: f32 = f32,
        0x38 fBoundDepth: f32 = f32,
        0x3C fSideWallHeightOffset: f32 = f32,
        0x40 fVelocityDampen: f32 = f32,
    }
}

fn wall_pointer(this: Ptr<LoadedAreaBound>, wall: u32) -> u32 {
    this.addr()
        .wrapping_add(LoadedAreaBound::spPhantomA.off + 4 * wall)
}

fn hit_map(this: Ptr<LoadedAreaBound>) -> u32 {
    this.addr().wrapping_add(LoadedAreaBound::HitMap.off)
}

/// The address of a vector's component.
fn component(e: &mut Engine, vector: u32, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0056_0d30,
        dispatch::math::lane(e, Ptr::new(vector), index)
    )
    .addr()
}

/// An `hkArray`'s size.
fn size(e: &mut Engine, array: u32) -> i32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, array)) as i32
}

/// The word in an `hkArray`'s element.
fn element(e: &mut Engine, array: u32, index: i32) -> u32 {
    let at = typed_call!(
        crate::env::FAMILY,
        0x0062_9ab0,
        crate::env::loadedareabound::fn_00629ab0(e, crate::word_as(array), crate::word_as(index))
    )
    .addr();
    e.mem.u32(at)
}

fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}

fn cell_world(e: &mut Engine, cell: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}

/// The member at `+8` of a Havok wrapper: the object it wraps.
fn wrapped(e: &mut Engine, wrapper: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0062_0b80,
        dispatch::scene::word_8(e, wrapper)
    )
}

/// The member at `+0x10` of an `hkpWorldObject`: its collidable.
fn collidable(e: &mut Engine, object: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(object))
    )
}

fn map_first(e: &mut Engine, map: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x004b_9ba0,
        scene::maths::map_first(e, Ptr::new(map))
    )
}

/// [`update`]'s locals that callees get by address, as offsets into its frame.
mod local {
    /// The loaded box, an `hkAabb`.
    pub const BOUNDS: u32 = 0x00;
    /// The walls every body touches now, a map like `LoadedAreaBound::HitMap`.
    pub const HITS: u32 = 0x20;
    /// `hkArray`s: the phantoms and the bodies a wall overlaps, the bodies moved so far and those
    /// moved together.
    pub const PHANTOMS: u32 = 0x30;
    pub const BODIES: u32 = 0x3c;
    pub const MOVED: u32 = 0x48;
    pub const GROUP: u32 = 0x54;
    /// The words appended to the first two, and the body looked for in the third.
    pub const OVERLAPPED_BODY: u32 = 0x60;
    pub const OVERLAPPED_PHANTOM: u32 = 0x64;
    pub const BODY: u32 = 0x68;
    /// Whether a wall overlaps nothing (an `hkBool`), and a collidable's filter word.
    pub const EMPTY: u32 = 0x6c;
    pub const FILTER: u32 = 0x70;
    /// A body's walls at the last update and now.
    pub const WALLS_BEFORE: u32 = 0x74;
    pub const WALLS_NOW: u32 = 0x78;
    /// The maps' iterator, key and value.
    pub const ITERATOR: u32 = 0x7c;
    pub const KEY: u32 = 0x80;
    pub const VALUE: u32 = 0x84;
    /// The velocity a body is turned back with and what scales it.
    pub const VELOCITY: u32 = 0x90;
    pub const SCALE: u32 = 0xa0;
    /// The bodies that touch no wall any more, a `BSSimpleArray`.
    pub const GONE: u32 = 0xb0;
    pub const SIZE: u32 = 0xc0;
}

// Typed from 006271b0
/// The area's update for the player's cell (`thiscall(this, cell, grid)`, `RET 8`; `grid` is the
/// exterior's cells). A new cell gets new walls. Each wall then goes through the bodies it overlaps:
/// the side walls and the ceiling of an exterior turn them back once per contact, the floor and an
/// interior's walls move them to where they can stay.
pub fn update(e: &mut Engine, this: Ptr<LoadedAreaBound>, cell: u32, grid: Ptr<GridCellArray>) {
    e.with_stack(local::SIZE, |e, frame| {
        let frame = frame.addr();
        if cell != e.get(this, LoadedAreaBound::pCurrentCell) && cell != 0 {
            let bounds = Ptr::new(frame + local::BOUNDS);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7c10,
                crate::cell_refs::methods::extradataobjects_construct_2(e, crate::word_as(bounds))
            );
            if !typed_call!(
                FAMILY,
                0x0062_81d0,
                loaded_bounds(e, this, cell, grid, bounds)
            ) {
                return;
            }
            typed_call!(FAMILY, 0x0062_7980, build_walls(e, this, cell, bounds));
            e.set(this, LoadedAreaBound::pCurrentCell, cell);
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_86f0, crate::havok::unplaced_a_006::loaded_area_bound_update(e, crate::word_as(this)); registers this);
        }
        if cell == 0 {
            e.set(this, LoadedAreaBound::pCurrentCell, 0);
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_8da0, crate::havok::unplaced_a_006::loaded_area_bound_clear(e, crate::word_as(this)); registers this);
            return;
        }

        typed_call!(
            crate::env::FAMILY,
            0x0062_99f0,
            crate::env::loadedareabound::fn_006299f0(
                e,
                crate::word_as(frame + local::HITS),
                0x25u32
            )
        );
        for wall in 0..WALLS {
            let current = e.get(this, LoadedAreaBound::pCurrentCell);
            let moves = is_interior(e, current) || wall == FLOOR;
            let phantom = e.mem.u32(wall_pointer(this, wall));
            let phantom = wrapped(e, phantom);
            let overlaps = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_c650,
                crate::cell_refs::tes_p2::fn_0045c650(e, crate::word_as(phantom))
            )
            .addr();
            let empty = engine_core::typed_call!(crate::env::FAMILY, 0x0062_e120, crate::env::trap::store_empty(e, crate::word_as(overlaps), crate::word_as(frame + local::EMPTY)); registers overlaps, frame + local::EMPTY);
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_09f0,
                crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(empty.u32()))
            ) {
                touch_wall(e, this, wall, moves, overlaps, frame);
            }
        }
        keep_hits(e, this, frame);
        typed_call!(
            crate::env::FAMILY,
            0x0062_9e50,
            crate::env::loadedareabound::fn_00629e50(e, crate::word_as(frame + local::HITS))
        );
    });
}

/// [`update`]'s loop body for a wall that overlaps something.
fn touch_wall(
    e: &mut Engine,
    this: Ptr<LoadedAreaBound>,
    wall: u32,
    moves: bool,
    overlaps: u32,
    frame: u32,
) {
    let phantoms = frame + local::PHANTOMS;
    let bodies = frame + local::BODIES;
    let moved = frame + local::MOVED;

    let count = size(e, overlaps);
    typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(phantoms))
    );
    typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(bodies))
    );
    let reserve = size(e, overlaps);
    typed_call!(
        crate::env::FAMILY,
        0x0062_9a20,
        crate::env::loadedareabound::fn_00629a20(
            e,
            crate::word_as(bodies),
            crate::word_as(reserve)
        )
    );
    for index in 0..count {
        let overlapped = element(e, overlaps, index);
        let body = typed_call!(
            crate::forms::FAMILY,
            0x004b_59f0,
            crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(overlapped))
        );
        let at = frame + local::OVERLAPPED_BODY;
        e.mem.set_u32(at, body);
        if body != 0 {
            typed_call!(
                crate::env::FAMILY,
                0x0062_99c0,
                crate::env::loadedareabound::fn_006299c0(
                    e,
                    crate::word_as(bodies),
                    crate::word_as(at)
                )
            );
            continue;
        }
        let overlapped = element(e, overlaps, index);
        let phantom = typed_call!(
            crate::forms::FAMILY,
            0x004b_5950,
            crate::forms::operations::globalfunc_query_limit(e, crate::word_as(overlapped))
        );
        let at = frame + local::OVERLAPPED_PHANTOM;
        e.mem.set_u32(at, phantom);
        if phantom != 0 {
            typed_call!(
                crate::env::FAMILY,
                0x0062_99c0,
                crate::env::loadedareabound::fn_006299c0(
                    e,
                    crate::word_as(phantoms),
                    crate::word_as(at)
                )
            );
        }
    }

    let mut index = 0;
    while index < size(e, phantoms) {
        if moves {
            warp_character(e, this, index, frame);
        }
        index += 1;
    }

    typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(moved))
    );
    let at = frame + local::BODY;
    let mut index = 0;
    while index < size(e, bodies) {
        let body = element(e, bodies, index);
        e.mem.set_u32(at, body);
        index += 1;
        let seen = typed_call!(
            crate::env::FAMILY,
            0x0062_9f10,
            crate::env::loadedareabound::fn_00629f10(
                e,
                crate::word_as(moved),
                crate::word_as(at),
                crate::word_as(0u32),
                crate::word_as(-1i32)
            )
        );
        if seen != -1 {
            continue;
        }
        let body = e.mem.u32(at);
        // The reference is found and not used.
        let of = collidable(e, body);
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b4e0,
            crate::env::shape::collidable_reference(e, crate::word_as(of))
        );
        if body == 0
            || MOTIONS_LEFT_ALONE.into_iter().any(|motion| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0051_7670,
                    crate::forms::operations::query_plus_e0(e, crate::word_as(body))
                ) == motion
            })
        {
            continue;
        }
        let body = typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(e, crate::word_as(body))
        );
        if moves {
            move_body(e, this, body, frame);
        } else {
            turn_back(e, this, wall, body, frame);
        }
    }
    typed_call!(
        crate::env::FAMILY,
        0x0062_9b40,
        crate::env::loadedareabound::fn_00629b40(e, crate::word_as(moved))
    );
    typed_call!(
        crate::env::FAMILY,
        0x0062_9b40,
        crate::env::loadedareabound::fn_00629b40(e, crate::word_as(bodies))
    );
    typed_call!(
        crate::env::FAMILY,
        0x0062_9b40,
        crate::env::loadedareabound::fn_00629b40(e, crate::word_as(phantoms))
    );
}

/// Warps the actor whose character controller is the phantom at `index`.
fn warp_character(e: &mut Engine, this: Ptr<LoadedAreaBound>, index: i32, frame: u32) {
    let phantoms = frame + local::PHANTOMS;
    let filter_word = Ptr::new(frame + local::FILTER);
    let phantom = element(e, phantoms, index);
    let of = collidable(e, phantom);
    let word = typed_call!(
        dispatch::FAMILY,
        0x0043_b540,
        dispatch::scene::handle_3d(e, of)
    );
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, filter_word, word)
    );
    let phantom = element(e, phantoms, index);
    let of = collidable(e, phantom);
    let actor = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b4e0,
        crate::env::shape::collidable_reference(e, crate::word_as(of))
    )
    .addr();
    let layer = typed_call!(FAMILY, 0x0043_b4d0, filter::layer_of(e, filter_word));
    if layer == LAYER_CHARACTER && actor != 0 && e.vcall(actor, SLOT_IS_ACTOR, &args![]).bool() {
        typed_call!(
            crate::env::FAMILY,
            0x0062_95e0,
            crate::env::loadedareabound::loaded_area_bound_warp_actor(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        );
    }
}

/// Moves `body` and what it is attached to.
fn move_body(e: &mut Engine, this: Ptr<LoadedAreaBound>, body: u32, frame: u32) {
    let group = frame + local::GROUP;
    typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(group))
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_8f90, crate::havok::unplaced_a_006::loaded_area_bound_warp_body(e, crate::word_as(this), crate::word_as(body), crate::word_as(group)); registers this, body, group);
    let mut index = 0;
    while index < size(e, group) {
        let item = typed_call!(
            crate::env::FAMILY,
            0x0062_9ab0,
            crate::env::loadedareabound::fn_00629ab0(
                e,
                crate::word_as(group),
                crate::word_as(index)
            )
        )
        .addr();
        typed_call!(
            crate::env::FAMILY,
            0x0062_99c0,
            crate::env::loadedareabound::fn_006299c0(
                e,
                crate::word_as(frame + local::MOVED),
                crate::word_as(item)
            )
        );
        index += 1;
    }
    typed_call!(
        crate::env::FAMILY,
        0x0062_9b40,
        crate::env::loadedareabound::fn_00629b40(e, crate::word_as(group))
    );
}

/// Turns `body` back unless it touched the wall at the last update already, and marks the wall.
fn turn_back(e: &mut Engine, this: Ptr<LoadedAreaBound>, wall: u32, body: u32, frame: u32) {
    let mask = 1u16 << wall;
    let before = frame + local::WALLS_BEFORE;
    let known = typed_call!(
        crate::env::FAMILY,
        0x0062_9cf0,
        crate::env::loadedareabound::fn_00629cf0(
            e,
            crate::word_as(hit_map(this)),
            crate::word_as(body),
            crate::word_as(before)
        )
    );
    if !(known && e.mem.u16(before) & mask != 0) {
        let velocity = Ptr::new(frame + local::VELOCITY);
        let scale = Ptr::new(frame + local::SCALE);
        let from = typed_call!(
            collision::FAMILY,
            0x0056_0d80,
            collision::body::linear_velocity(e, Ptr::new(body))
        );
        typed_call!(
            dispatch::FAMILY,
            0x004a_3c90,
            dispatch::math::copy_16(e, velocity, from)
        );
        let dampen = x87_load32(e.get(this, LoadedAreaBound::fVelocityDampen).to_bits());
        let factor = if wall == CEILING {
            dampen
        } else {
            x87_mul(dampen, e.global::<f64>(MINUS_ONE))
        };
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(
                e,
                scale,
                crate::word_as(x87_store32(factor))
            )
        );
        typed_call!(FAMILY, 0x0062_7920, scale_by(e, velocity, scale));
        let z = component(e, velocity.addr(), 2);
        let turned = x87_mul(x87_load32(e.mem.u32(z)), e.global::<f64>(MINUS_ONE));
        e.mem.set_u32(z, x87_store32(turned));
        typed_call!(
            FAMILY,
            0x0056_1690,
            keyframe::object_set_linear_velocity(e, Ptr::new(body), velocity)
        );
    }
    let hits = frame + local::HITS;
    let now = frame + local::WALLS_NOW;
    e.mem.set_u16(now, mask);
    if typed_call!(
        crate::env::FAMILY,
        0x0062_9cf0,
        crate::env::loadedareabound::fn_00629cf0(
            e,
            crate::word_as(hits),
            crate::word_as(body),
            crate::word_as(now)
        )
    ) {
        let walls = e.mem.u16(now) | mask;
        e.mem.set_u16(now, walls);
    }
    let walls = u32::from(e.mem.u16(now));
    typed_call!(
        crate::env::FAMILY,
        0x0062_9c10,
        crate::env::loadedareabound::fn_00629c10(
            e,
            crate::word_as(hits),
            crate::word_as(body),
            crate::word_as(walls)
        )
    );
}

/// Writes the walls touched now into the area's map and takes out the bodies that touch none.
fn keep_hits(e: &mut Engine, this: Ptr<LoadedAreaBound>, frame: u32) {
    let map = hit_map(this);
    let hits = frame + local::HITS;
    let gone = frame + local::GONE;
    let iterator = frame + local::ITERATOR;
    let body = frame + local::KEY;
    let walls = frame + local::VALUE;

    let first = map_first(e, hits);
    e.mem.set_u32(iterator, first);
    while e.mem.u32(iterator) != 0 {
        typed_call!(
            crate::env::FAMILY,
            0x0062_9d70,
            crate::env::loadedareabound::fn_00629d70(
                e,
                crate::word_as(hits),
                crate::word_as(iterator),
                crate::word_as(body),
                crate::word_as(walls)
            )
        );
        let (key, value) = (e.mem.u32(body), u32::from(e.mem.u16(walls)));
        typed_call!(
            crate::env::FAMILY,
            0x0062_9c10,
            crate::env::loadedareabound::fn_00629c10(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(value)
            )
        );
    }

    typed_call!(
        crate::env::FAMILY,
        0x0062_9fd0,
        crate::env::loadedareabound::fn_00629fd0(e, crate::word_as(gone))
    );
    let first = map_first(e, map);
    e.mem.set_u32(iterator, first);
    while e.mem.u32(iterator) != 0 {
        typed_call!(
            crate::env::FAMILY,
            0x0062_9d70,
            crate::env::loadedareabound::fn_00629d70(
                e,
                crate::word_as(map),
                crate::word_as(iterator),
                crate::word_as(body),
                crate::word_as(walls)
            )
        );
        let key = e.mem.u32(body);
        if !typed_call!(
            crate::env::FAMILY,
            0x0062_9cf0,
            crate::env::loadedareabound::fn_00629cf0(
                e,
                crate::word_as(hits),
                crate::word_as(key),
                crate::word_as(walls)
            )
        ) {
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(gone),
                    crate::word_as(body)
                )
            );
        }
    }
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, gone)) {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, gone, index)
        );
        let key = e.mem.u32(at);
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(map), key)
        );
        index += 1;
    }
    typed_call!(
        crate::env::FAMILY,
        0x0062_a000,
        crate::env::loadedareabound::fn_0062a000(e, crate::word_as(gone))
    );
}

// Typed from 00627920
/// `hkVector4::mul4` by an `hkSimdReal` (`thiscall(this, factor)`, `RET 4`).
pub fn scale_by(e: &mut Engine, this: Ptr, factor: Ptr) {
    let value = maths::load(e, this.addr());
    e.with_stack(0x10, |e, lanes| {
        let lanes = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1240,
            crate::cell_refs::reference_lifecycle::splat_first_lane(
                e,
                crate::word_as(factor),
                crate::word_as(lanes)
            )
        )
        .addr();
        let product = mulps(maths::load(e, lanes), value);
        maths::store(e, this.addr(), product);
    });
}

/// A wall's coordinate: the loaded box's minimum less a margin, or its maximum plus one. The upper
/// edge also has the side walls' height on it.
#[derive(Clone, Copy)]
enum Edge {
    Low(Margin),
    High(Margin),
}

#[derive(Clone, Copy)]
enum Margin {
    /// `fBoundOffset`.
    Offset,
    /// `fBoundDepth`.
    Depth,
}

use Edge::{High, Low};
use Margin::{Depth, Offset};

/// Each wall's two corners, maximum then minimum, as `x, y, z`.
const CORNERS: [[[Edge; 3]; 2]; WALLS as usize] = [
    [
        [High(Depth), High(Depth), Low(Offset)],
        [Low(Depth), Low(Depth), Low(Depth)],
    ],
    [
        [High(Depth), High(Depth), High(Depth)],
        [Low(Depth), Low(Depth), High(Offset)],
    ],
    [
        [High(Offset), Low(Offset), High(Offset)],
        [Low(Offset), Low(Depth), Low(Offset)],
    ],
    [
        [Low(Offset), High(Depth), High(Offset)],
        [Low(Depth), Low(Depth), Low(Offset)],
    ],
    [
        [High(Depth), High(Depth), High(Offset)],
        [High(Offset), Low(Depth), Low(Offset)],
    ],
    [
        [High(Offset), High(Depth), High(Offset)],
        [Low(Offset), High(Offset), Low(Offset)],
    ],
];

/// `height` is the bits of the side walls' height, on the z axis only.
fn coordinate(
    e: &mut Engine,
    this: Ptr<LoadedAreaBound>,
    bounds: Ptr,
    axis: u32,
    edge: Edge,
    height: Option<u32>,
) -> u32 {
    let (corner, margin) = match edge {
        Low(margin) => (bounds.addr(), margin),
        High(margin) => (bounds.addr().wrapping_add(AABB_MAXIMUM), margin),
    };
    let at = component(e, corner, axis);
    let start = x87_load32(e.mem.u32(at));
    let by = x87_m32(
        e.get(
            this,
            match margin {
                Offset => LoadedAreaBound::fBoundOffset,
                Depth => LoadedAreaBound::fBoundDepth,
            },
        )
        .to_bits(),
    );
    x87_store32(match (edge, height.map(x87_m32)) {
        (Low(_), _) => x87_sub(start, by),
        (High(_), None) => x87_add(start, by),
        // The exe adds the height after the depth and before the offset, which rounds differently.
        (High(Depth), Some(height)) => x87_add(x87_add(start, by), height),
        (High(Offset), Some(height)) => x87_add(x87_add(start, height), by),
    })
}

// Typed from 00627980
/// Replaces the six walls with new ones around `bounds`, an `hkAabb` (`thiscall(this, cell, bounds)`,
/// `RET 8`).
pub fn build_walls(e: &mut Engine, this: Ptr<LoadedAreaBound>, cell: u32, bounds: Ptr) {
    let world = cell_world(e, cell);
    // The construction info (its box at `+0x20`), a box, two corners and a filter word.
    e.with_stack(0x90, |e, frame| {
        let info = frame.addr();
        let aabb = info + 0x40;
        let corners = [info + 0x60, info + 0x70];
        let filter_word = info + 0x80;
        for (wall, edges) in (0u32..).zip(CORNERS) {
            let pointer = wall_pointer(this, wall);
            assign(e, pointer, 0);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e4e0,
                crate::cell_refs::operations::tesobjectrefr_construct_3(e, crate::word_as(info))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7c10,
                crate::cell_refs::methods::extradataobjects_construct_2(e, crate::word_as(aabb))
            );
            let height = if is_interior(e, cell) {
                0
            } else {
                x87_quiet_bits(
                    e.get(this, LoadedAreaBound::fSideWallHeightOffset)
                        .to_bits(),
                )
            };
            for (corner, [x, y, z]) in corners.into_iter().zip(edges) {
                let z = coordinate(e, this, bounds, 2, z, Some(height));
                let y = coordinate(e, this, bounds, 1, y, None);
                let x = coordinate(e, this, bounds, 0, x, None);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004b_4d50,
                    crate::scene::unplaced_a_004::store_four_floats_raw(
                        e,
                        crate::word_as(corner),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z),
                        crate::word_as(0.0f32)
                    )
                );
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3f10,
                crate::cell_refs::decal_picks::fn_004a3f10(
                    e,
                    crate::word_as(aabb + AABB_MAXIMUM),
                    crate::word_as(corners[0])
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3f10,
                crate::cell_refs::decal_picks::fn_004a3f10(
                    e,
                    crate::word_as(aabb),
                    crate::word_as(corners[1])
                )
            );
            typed_call!(
                FAMILY,
                0x0062_81a0,
                copy_box(e, Ptr::new(info + 0x20), Ptr::new(aabb))
            );
            let group = typed_call!(
                crate::scripts::FAMILY,
                0x005d_be10,
                crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
            );
            let word = typed_call!(
                crate::havok::FAMILY,
                0x0062_2290,
                crate::havok::cell_mopp::pack3(
                    e,
                    crate::word_as(filter_word),
                    0u32,
                    crate::word_as(group),
                    0u32
                )
            );
            let word = e.mem.u32(word.addr());
            e.mem.set_u32(info, word);
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, PHANTOM_SIZE)
            );
            let phantom = if memory == 0 {
                0
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_e550,
                    crate::cell_refs::components::bhk_aabb_phantom_new(
                        e,
                        crate::word_as(memory),
                        crate::word_as(info)
                    )
                )
                .addr()
            };
            assign(e, pointer, phantom);
            let phantom = e.mem.u32(pointer);
            typed_call!(
                cell_refs::FAMILY,
                0x0056_d2c0,
                cell_refs::havok_members::world_add(e, Ptr::new(world), Ptr::new(phantom))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d730,
                crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(info))
            );
        }
    });
}

/// `NiPointer`'s assignment from an object.
fn assign(e: &mut Engine, at: u32, object: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(at), Ptr::new(object))
    );
}

// Typed from 006281a0
/// `hkAabb`'s assignment (`thiscall(this, from)`, `RET 4`).
pub fn copy_box(e: &mut Engine, this: Ptr, from: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(this), crate::word_as(from))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(this.addr().wrapping_add(AABB_MAXIMUM)),
            crate::word_as(from.addr().wrapping_add(AABB_MAXIMUM))
        )
    );
    this
}

/// [`loaded_bounds`]'s locals: an object's `hkAabb`, the minimum and the maximum of all of them, and the
/// transform an object's shape is measured with.
#[derive(Clone, Copy)]
struct Boxes {
    object: u32,
    minimum: u32,
    maximum: u32,
    transform: u32,
}

// Typed from 006281d0
/// The box around what is loaded, into the `hkAabb` at `out` (`thiscall(this, cell, grid, out)`,
/// `RET 0xc`): the fixed island's bodies of an interior's world, or the bodies of the `CellMopp` of
/// every cell in the exterior's grid. False when there are none.
pub fn loaded_bounds(
    e: &mut Engine,
    _this: Ptr<LoadedAreaBound>,
    cell: u32,
    grid: Ptr<GridCellArray>,
    out: Ptr,
) -> bool {
    let world = match cell_world(e, cell) {
        0 => 0,
        world => typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_1c80,
            crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world))
        ),
    };
    if world == 0 {
        return false;
    }
    e.with_stack(0x80, |e, frame| {
        let boxes = Boxes {
            object: frame.addr(),
            minimum: frame.addr() + 0x20,
            maximum: frame.addr() + 0x30,
            transform: frame.addr() + 0x40,
        };
        let (minimum, maximum) = (boxes.minimum, boxes.maximum);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7c10,
            crate::cell_refs::methods::extradataobjects_construct_2(
                e,
                crate::word_as(boxes.object)
            )
        );
        let start = x87_quiet_bits(e.mem.u32(MAXIMUM_START));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_89c0,
            crate::cell_refs::tes_p2::fn_004589c0(
                e,
                crate::word_as(maximum),
                crate::word_as(start)
            )
        );
        let start = x87_quiet_bits(e.mem.u32(MINIMUM_START));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_89c0,
            crate::cell_refs::tes_p2::fn_004589c0(
                e,
                crate::word_as(minimum),
                crate::word_as(start)
            )
        );

        if is_interior(e, cell) {
            let island = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, world));
            let bodies = engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4700, crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(island)); registers island).u32();
            let mut index = 0;
            while index < size(e, bodies) {
                let body = element(e, bodies, index);
                let of = collidable(e, body);
                if e.mem.u32(of.addr()) != 0 {
                    collidable_box(e, world, of, boxes);
                    include(e, boxes);
                }
                index += 1;
            }
        } else if !grid.is_null() {
            let cells = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid));
            for x in 0..cells {
                for y in 0..cells {
                    let slot = typed_call!(
                        multibound::FAMILY,
                        0x004b_a490,
                        multibound::getters::grid_cell(e, grid, x, y)
                    );
                    if e.mem.u32(slot) != 0 {
                        let loaded = e.mem.u32(slot);
                        mopp_boxes(e, world, loaded, boxes);
                    }
                }
            }
        }

        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f10, crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(out), crate::word_as(minimum)));
        let out_maximum = out.addr().wrapping_add(AABB_MAXIMUM);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f10, crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(out_maximum), crate::word_as(maximum)));
        let x = component(e, maximum, 0);
        if x87_load32(e.mem.u32(x)) == e.global::<f64>(MAXIMUM_EMPTY) {
            return false;
        }
        let x = component(e, minimum, 0);
        x87_load32(e.mem.u32(x)) != e.global::<f64>(MINIMUM_EMPTY)
    })
}

/// The boxes of the bodies of a grid cell's `CellMopp`.
fn mopp_boxes(e: &mut Engine, world: u32, cell: u32, boxes: Boxes) {
    let mopp = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b30,
        crate::cell_refs::tesland::fn_00537b30(e, crate::word_as(cell))
    );
    let bodies = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, mopp)
    );
    let body = |e: &mut Engine, index: u32| {
        let at = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, bodies, index)
        );
        e.mem.u32(at)
    };
    let mut index = 0;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0065_8930,
            dispatch::scene::array_size(e, Ptr::new(bodies))
        ))
    {
        let wrapper = body(e, index);
        let of = typed_call!(
            dispatch::FAMILY,
            0x0043_b560,
            dispatch::scene::loaded_handle(e, Ptr::new(wrapper))
        );
        // The exe reads `[of]` through `00559450`, so a null `of` (no object in the wrapper) takes its
        // null answer: 0 with JIP LN NVSE's game patches in, else the game's read of address 0.
        let first = if of == 0 {
            leaf::word_at_0_of_null(e)
        } else {
            e.mem.u32(of)
        };
        if first != 0 {
            let wrapper = body(e, index);
            if e.vcall(wrapper, SLOT_HAVOK_WORLD, &args![]).u32() != 0 {
                collidable_box(e, world, Ptr::new(of), boxes);
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_ded0,
                    crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(boxes.transform))
                );
                let wrapper = body(e, index);
                e.vcall(wrapper, SLOT_TRANSFORM, &args![boxes.transform]);
                let wrapper = body(e, index);
                let shape = typed_call!(
                    scene::FAMILY,
                    0x004a_e6a0,
                    scene::containers::proxy_list_count(e, Ptr::new(wrapper))
                );
                let shape = Ptr::new(wrapped(e, shape));
                let tolerance = x87_quiet(e.global::<f32>(SHAPE_TOLERANCE));
                typed_call!(
                    FAMILY,
                    0x0062_86a0,
                    shape_box(e, shape, boxes.transform, tolerance, boxes.object)
                );
            }
            include(e, boxes);
        }
        index += 1;
    }
}

/// The box the world's broad phase has for a collidable.
fn collidable_box(e: &mut Engine, world: u32, collidable: Ptr, boxes: Boxes) {
    let broad_phase = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0062_86d0,
        crate::ai::methods::low_process_get_number_of_items_activated(e, crate::word_as(world))
    ))
    .u32();
    let handle = typed_call!(
        scene::FAMILY,
        0x007d_6bb0,
        scene::frame::member_at_14(e, collidable)
    );
    e.vcall(
        broad_phase,
        SLOT_BROAD_PHASE_AABB,
        &args![handle, boxes.object],
    );
}

fn include(e: &mut Engine, boxes: Boxes) {
    let (low, high) = (Ptr::new(boxes.minimum), Ptr::new(boxes.maximum));
    typed_call!(
        FAMILY,
        0x0062_8640,
        set_maximum(e, high, high, Ptr::new(boxes.object + AABB_MAXIMUM))
    );
    typed_call!(
        FAMILY,
        0x0062_85e0,
        set_minimum(e, low, low, Ptr::new(boxes.object))
    );
}

// Typed from 006285e0
/// `hkVector4::setMin4` (`thiscall(this, first, second)`, `RET 8`).
pub fn set_minimum(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let second_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
    let right = maths::load(e, second_at);
    let first_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
    let result = minps(maths::load(e, first_at), right);
    maths::store(e, this.addr(), result);
}

// Typed from 00628640
/// `hkVector4::setMax4` (`thiscall(this, first, second)`, `RET 8`).
pub fn set_maximum(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let second_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
    let right = maths::load(e, second_at);
    let first_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
    let result = maxps(maths::load(e, first_at), right);
    maths::store(e, this.addr(), result);
}

// Typed from 006286a0
/// `hkpShape::getAabb` through its slot (`thiscall(this, transform, tolerance, out)`, `RET 0xc`).
pub fn shape_box(e: &mut Engine, this: Ptr, transform: u32, tolerance: f32, out: u32) {
    e.vcall(
        this.addr(),
        SLOT_SHAPE_AABB,
        &args![transform, x87_quiet(tolerance), out],
    );
}
