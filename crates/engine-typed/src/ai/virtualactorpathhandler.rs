use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `VirtualActorPathHandler` (Xbox PDB), 0x20 bytes: an
    /// `ActorPathHandler` (0x14) and the walk along the path.
    pub struct VirtualActorPathHandler: 0x20 {
        /// `pActor` (Xbox PDB, `ActorPathHandler`): `Actor*`.
        0x04 pActor: u32,
        /// `pActorMover` (Xbox PDB, `ActorPathHandler`): `ActorMover*`.
        0x08 pActorMover: u32,
        /// `spPath` (Xbox PDB, `ActorPathHandler`):
        /// `NiPointer<PathingSolution>`.
        0x0c spPath: u32,
        /// `spRequest` (Xbox PDB, `ActorPathHandler`):
        /// `NiPointer<PathingRequest>`.
        0x10 spRequest: u32,
        /// `iCurrentNodeIndex` (Xbox PDB).
        0x14 iCurrentNodeIndex: u32,
        /// `fDistanceTraveled` (Xbox PDB).
        0x18 fDistanceTraveled: f32,
        /// `fPathLength` (Xbox PDB).
        0x1c fPathLength: f32,
    }
}

/// The player character pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The calendar (`Calendar::GetTimeScale`'s `this`).
const CALENDAR: u32 = 0x011d_e7b8;
/// The zero point (`NiPoint3`, three words).
const ZERO_POINT: u32 = 0x011f_426c;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `3600.0` (`double`): seconds per hour.
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
/// A `double` the update divides by the time scale when the actor is not
/// waiting (the update's time step).
const WAIT_STEP: u32 = 0x0108_48d0;
/// A `float` the update subtracts the acquire object's value from.
const ACQUIRE_TIME: u32 = 0x011e_0358;
/// The distance (`double`) beyond which a teleport door's arrival counts as
/// wrong.
const DOOR_ARRIVAL_TOLERANCE: u32 = 0x0102_f078;
/// `"PATHFINDING: Actor %s used teleport door %s in cell %s and was not
/// moved to the expected pathing location, check teleport marker"`.
const DOOR_WARNING: u32 = 0x0109_2a80;
/// The text used for a door without a cell.
const NO_CELL_TEXT: u32 = 0x0101_1584;
/// `005a4320` (`thiscall`): the path's node count.
const PATH_NODE_COUNT: u32 = 0x005a_4320;
/// `006e78b0` (`thiscall`, `RET 4`): the path node at an index.
const PATH_NODE: u32 = 0x006e_78b0;
/// `006e7800` (`thiscall`): the path's length, in `ST0`.
const PATH_LENGTH: u32 = 0x006e_7800;
/// `PlayerCharacter::IsSleepingorResting` (engine map).
const IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
/// `Actor::IsFollowing_ov2` (engine map), `RET 4`.
const IS_FOLLOWING: u32 = 0x008b_c7f0;
/// `00493bb0` (`thiscall` on the actor): a test that keeps the given time
/// step (`AL`).
const KEEPS_TIME_STEP: u32 = 0x0049_3bb0;
/// `Calendar::GetTimeScale` (engine map), in `ST0`.
const GET_TIME_SCALE: u32 = 0x0086_7950;
/// `007df1f0` (`thiscall`): a value of the acquire object, in `ST0`.
const ACQUIRE_VALUE: u32 = 0x007d_f1f0;
/// `Actor::GetCurrentSpeed` (engine map), in `ST0`.
const CURRENT_SPEED: u32 = 0x008a_0b10;
/// `BaseProcess::GetActorPackageThatIsRunning` (engine map), on a node.
const NODE_PART: u32 = 0x0071_7e50;
/// `005c3420` (`thiscall`, `RET 4`): the node's point, into a local.
const NODE_POINT: u32 = 0x005c_3420;
/// `00439ef0` (`thiscall`, `RET 8`): `(point, result, other)`, the
/// difference of two points.
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `00589850` (`thiscall`): a point's length, in `ST0`.
const POINT_LENGTH: u32 = 0x0058_9850;
/// `GetZAngleFromVector` (engine map), `cdecl`: the point; in `ST0`.
const Z_ANGLE: u32 = 0x004b_13c0;
/// `006ca0c0` (`thiscall`): whether the node is a door (`AL`).
const NODE_IS_DOOR: u32 = 0x006c_a0c0;
/// `TESObjectREFR::GetWorldSpace` (engine map), on the actor.
const GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// `008d6f30` (`thiscall`): the reference's parent cell.
const PARENT_CELL: u32 = 0x008d_6f30;
/// `008ad1c0` (`thiscall`, `RET 0x18`): moves the actor
/// (point, angle, cell, world space, 1, 0).
const MOVE_ACTOR: u32 = 0x008a_d1c0;
/// `MobileObject::GetDesiredProcessLevel` (engine map).
const DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
/// `00439180` (`thiscall`, `RET 4`): scales a point.
const POINT_SCALE: u32 = 0x0043_9180;
/// `0063c8a0` (`thiscall`, `RET 4`): `point += other`.
const POINT_ADD: u32 = 0x0063_c8a0;
/// `009b0bd0` (`thiscall`): the request's target radius, in `ST0`.
const TARGET_RADIUS: u32 = 0x009b_0bd0;
/// `008c7aa0` (no parameters): whether doors are taken through the
/// teleport path (`AL`).
const DOORS_TELEPORT: u32 = 0x008c_7aa0;
/// `004537b0` (no parameters): the object the two door calls run on.
const DOOR_MANAGER: u32 = 0x0045_37b0;
/// `0087b650` (`thiscall`, `RET 8`): (actor, point).
const DOOR_MOVE: u32 = 0x0087_b650;
/// `0087b190` (`thiscall`, `RET 4`): (actor).
const DOOR_FINISH: u32 = 0x0087_b190;
/// `TESObjectREFR::SetLocationOnReference` (engine map), `RET 4`.
const SET_LOCATION: u32 = 0x0057_5830;
/// `0055b980` (`thiscall`): the node's door reference.
const NODE_DOOR: u32 = 0x0055_b980;
/// `TESObjectREFR::Activate` (engine map), `RET 0x10`.
const ACTIVATE: u32 = 0x0057_3170;
/// `00595c80` (`thiscall`): a point's length, in `ST0`.
const POINT_LENGTH_2: u32 = 0x0059_5c80;
/// `00439090` (`thiscall`, `RET 4`): whether two points differ (`AL`).
const POINTS_DIFFER: u32 = 0x0043_9090;
/// `00474cb0` (`thiscall`): a test on a cell or reference, choosing how its
/// name is read.
const NAME_TEST: u32 = 0x0047_4cb0;
/// `MapMarkerData::GetLocationName` (engine map).
const LOCATION_NAME: u32 = 0x0040_8da0;
/// `0055d520` (`thiscall`): a reference's name.
const REFERENCE_NAME: u32 = 0x0055_d520;
/// `005b5e40` (`cdecl`, varargs): the debug print.
const DEBUG_PRINT: u32 = 0x005b_5e40;

// Typed from 009ea820
/// `VirtualActorPathHandler::Init` (Xbox PDB; `RET 8`): the current node
/// index is `start` truncated (`FISTP` with rounding toward zero, low
/// word), the distance traveled 0 and the path length the path's
/// (`006e7800`); when `start` equals 0.0 (`0101 2060`) the answer is the
/// handler's slot +0xc with `time`, otherwise 0.
pub fn virtual_actor_path_handler_init(
    e: &mut Engine,
    this: Ptr<VirtualActorPathHandler>,
    start: f32,
    time: f32,
) -> u32 {
    let index = x87_fistp64_chop(X87Ext::load32(start.to_bits())) as u32;
    e.set(this, VirtualActorPathHandler::iCurrentNodeIndex, index);
    e.set(this, VirtualActorPathHandler::fDistanceTraveled, 0.0);
    let path = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xc)
    );
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x006e_7800,
        crate::pathing::solution::virtual_path_length(e, crate::word_as(path))
    )
    .into_ret()
    .f64();
    e.mem.set_u32(this.addr() + 0x1c, x87_store32(length));
    if x87_load32(start.to_bits()) == e.global::<f64>(ZERO) {
        e.vcall(this.addr(), 0xc, &args![x87_quiet_bits(time.to_bits())])
            .u32()
    } else {
        0
    }
}

/// The current path's node count (`005a4320` on `00559450(spPath)`).
fn path_node_count(e: &mut Engine, this: Ptr<VirtualActorPathHandler>) -> u32 {
    let path = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xc)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(path))
    )
    .into_ret()
    .u32()
}

/// The path node at the current index (`006e78b0`).
fn current_node(e: &mut Engine, this: Ptr<VirtualActorPathHandler>) -> u32 {
    let index = e.get(this, VirtualActorPathHandler::iCurrentNodeIndex);
    let path = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xc)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_78b0,
        crate::pathing::search::solution_node(e, crate::word_as(path), crate::word_as(index))
    )
    .into_ret()
    .u32()
}

/// Moves the actor to `point` facing `angle` (bits) in its world space and
/// cell (`008ad1c0`).
fn move_actor(e: &mut Engine, this: Ptr<VirtualActorPathHandler>, point: u32, angle: u32) {
    let actor = e.get(this, VirtualActorPathHandler::pActor);
    let world_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    let actor = e.get(this, VirtualActorPathHandler::pActor);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let actor = e.get(this, VirtualActorPathHandler::pActor);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_d1c0,
        crate::ai::actor_life_state::move_group(
            e,
            crate::word_as(actor),
            crate::word_as(point),
            crate::word_as(x87_quiet_bits(angle)),
            crate::word_as(cell),
            crate::word_as(world_space),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
}

/// Whether the actor has no process level and the player is not sleeping
/// or resting (the update's stop test).
fn actor_is_inactive(e: &mut Engine, this: Ptr<VirtualActorPathHandler>) -> bool {
    let actor = e.get(this, VirtualActorPathHandler::pActor);
    if e.call(DESIRED_PROCESS_LEVEL, &args![actor]).u32() != 0 {
        return false;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    !typed_call!(
        crate::ai::FAMILY,
        0x0094_df60,
        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
}

fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 009ea8a0
/// `VirtualActorPathHandler::Update` (Xbox PDB; `RET 4`): moves the actor
/// along the path without simulating it. Answers 0 when the actor's saved
/// acquire object is busy (its slot +0x4bc). The time step is `elapsed`, or
/// `3600 / time scale` when the player sleeps or rests or the actor follows
/// the player, or, unless `00493bb0` holds, `WAIT_STEP / time scale` and,
/// with an acquire object, `(ACQUIRE_TIME - 007df1f0) * 3600 / time scale`.
/// Answers 5 when the node index is past the path. Otherwise the actor walks
/// `speed * step` from its position: whole segments to the next nodes (each
/// adding to the distance traveled, turning the actor along the segment,
/// and either moving it (`008ad1c0`) and going to the next node, or for a
/// door node using the door, `009ead90`: answer 3 when that fails with -1 or
/// -2, 0 after a move when it answers 1), answering 5 when the path ends;
/// the rest of a segment is walked by scaling it, moving the actor, and
/// answering 5 (moving to the next node) when the last node is within the
/// target radius, otherwise 0. A stop test (no process level and the player
/// not sleeping) answers 0 after each move.
pub fn virtual_actor_path_handler_update(
    e: &mut Engine,
    this: Ptr<VirtualActorPathHandler>,
    elapsed: f32,
) -> u32 {
    let mut step = x87_quiet_bits(elapsed.to_bits());
    let actor = e.get(this, VirtualActorPathHandler::pActor);
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if acquire != 0 && e.vcall(acquire, 0x4bc, &[]).u32() != 0 {
        return 0;
    }
    let player = e.global::<u32>(PLAYER_POINTER);
    let mut hour_step = typed_call!(
        crate::ai::FAMILY,
        0x0094_df60,
        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
    )
    .into_ret()
    .bool();
    if !hour_step {
        let player = e.global::<u32>(PLAYER_POINTER);
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        hour_step = typed_call!(
            crate::ai::FAMILY,
            0x008b_c7f0,
            crate::ai::actor_p6b::is_following(e, crate::word_as(actor), crate::word_as(player))
        )
        .into_ret()
        .bool();
    }
    if hour_step {
        let time_scale = typed_call!(
            crate::save::FAMILY,
            0x0086_7950,
            crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
        )
        .into_ret()
        .f64();
        step = x87_store32(x87_div(e.global::<f64>(SECONDS_PER_HOUR), time_scale));
    } else {
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        if !typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            let time_scale = typed_call!(
                crate::save::FAMILY,
                0x0086_7950,
                crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
            )
            .into_ret()
            .f64();
            step = x87_store32(x87_div(e.global::<f64>(WAIT_STEP), time_scale));
            let actor = e.get(this, VirtualActorPathHandler::pActor);
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if acquire != 0 {
                let value = typed_call!(
                    crate::process::FAMILY,
                    0x007d_f1f0,
                    crate::process::levels::hour_last_processed(e, crate::word_as(acquire))
                )
                .into_ret()
                .f64();
                let left = x87_sub(x87_m32(e.global::<u32>(ACQUIRE_TIME)), value);
                let seconds = x87_mul(left, e.global::<f64>(SECONDS_PER_HOUR));
                let time_scale = typed_call!(
                    crate::save::FAMILY,
                    0x0086_7950,
                    crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
                )
                .into_ret()
                .f64();
                step = x87_store32(x87_div(seconds, time_scale));
            }
        }
    }
    if e.get(this, VirtualActorPathHandler::iCurrentNodeIndex) >= path_node_count(e, this) {
        return 5;
    }
    e.with_stack(0x3c, |e, locals| {
        let position = locals.addr();
        let direction = position + 0xc;
        let next = position + 0x18;
        let node_point = position + 0x24;
        let difference = position + 0x30;
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        let current = e.vcall(actor, 0x1f4, &[]).u32();
        copy_point(e, position, current);
        for i in 0..3 {
            let word = e.global::<u32>(ZERO_POINT + 4 * i);
            e.mem.set_u32(direction + 4 * i, word);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, next));
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        let speed = typed_call!(
            crate::ai::FAMILY,
            0x008a_0b10,
            crate::ai::actor_p3::actor_get_current_speed(e, crate::word_as(actor))
        )
        .into_ret()
        .f64();
        let mut remaining = x87_store32(x87_mul(speed, x87_m32(step)));
        let mut segment = 0f32.to_bits();
        loop {
            let left = x87_load32(remaining);
            let zero = e.global::<f64>(ZERO);
            if left < zero || left.is_nan() || zero.is_nan() {
                break;
            }
            let node = current_node(e, this);
            let part = typed_call!(
                crate::ai::FAMILY,
                0x0071_7e50,
                crate::ai::baseprocess::fn_00717e50(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let point = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(part),
                    crate::word_as(node_point)
                )
            )
            .addr();
            copy_point(e, next, point);
            let delta = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(next),
                    crate::word_as(difference),
                    crate::word_as(position)
                )
            )
            .addr();
            copy_point(e, direction, delta);
            segment = x87_store32(
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0058_9850,
                    crate::pathing::point::length_2d(e, crate::word_as(direction))
                )
                .into_ret()
                .f64(),
            );
            if !(x87_load32(segment) <= x87_load32(remaining)) {
                break;
            }
            let traveled = e.mem.u32(this.addr() + 0x18);
            let traveled = x87_add(x87_load32(traveled), x87_m32(segment));
            e.mem.set_u32(this.addr() + 0x18, x87_store32(traveled));
            remaining = x87_store32(x87_sub(x87_load32(remaining), x87_m32(segment)));
            copy_point(e, position, next);
            let angle = x87_store32(
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_13c0,
                    crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(direction))
                )
                .into_ret()
                .f64(),
            );
            let actor = e.get(this, VirtualActorPathHandler::pActor);
            e.vcall(actor, 0x2c4, &args![x87_quiet_bits(angle)]);
            let node = current_node(e, this);
            if typed_call!(
                crate::pathing::FAMILY,
                0x006c_a0c0,
                crate::pathing::builder_nodes::virtual_node_is_door(e, crate::word_as(node))
            )
            .into_ret()
            .bool()
            {
                let used = typed_call!(
                    crate::ai::FAMILY,
                    0x009e_ad90,
                    crate::ai::virtualactorpathhandler::virtual_actor_path_handler_use_door_at_node(
                        e,
                        crate::word_as(this),
                        crate::word_as(position)
                    )
                )
                .into_ret()
                .i32();
                if used >= -2 {
                    if used < 0 {
                        return 3;
                    }
                    if used == 1 {
                        move_actor(e, this, position, angle);
                        return 0;
                    }
                }
            } else {
                move_actor(e, this, position, angle);
                if actor_is_inactive(e, this) {
                    return 0;
                }
                let index = e.get(this, VirtualActorPathHandler::iCurrentNodeIndex);
                e.set(
                    this,
                    VirtualActorPathHandler::iCurrentNodeIndex,
                    index.wrapping_add(1),
                );
            }
            if e.get(this, VirtualActorPathHandler::iCurrentNodeIndex) >= path_node_count(e, this) {
                return 5;
            }
        }
        // The part of a segment that is left.
        let length = x87_load32(segment);
        let fraction = if length == e.global::<f64>(ZERO) {
            0.0
        } else {
            let walked = x87_div(x87_sub(length, x87_m32(remaining)), x87_m32(segment));
            x87_sub(1.0, walked)
        };
        let fraction = x87_store32(fraction);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(
                e,
                crate::word_as(direction),
                crate::word_as(x87_quiet_bits(fraction))
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(direction))
        );
        let walked = typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(direction))
        )
        .into_ret()
        .f64();
        let traveled = e.mem.u32(this.addr() + 0x18);
        e.mem.set_u32(
            this.addr() + 0x18,
            x87_store32(x87_add(walked, x87_m32(traveled))),
        );
        let angle = x87_store32(
            typed_call!(
                crate::forms::FAMILY,
                0x004b_13c0,
                crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(direction))
            )
            .into_ret()
            .f64(),
        );
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        e.vcall(actor, 0x2c4, &args![x87_quiet_bits(angle)]);
        move_actor(e, this, position, angle);
        if actor_is_inactive(e, this) {
            return 0;
        }
        if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, this.addr() + 0xc)
        ) != 0
        {
            let next_index = e
                .get(this, VirtualActorPathHandler::iCurrentNodeIndex)
                .wrapping_add(1);
            if next_index == path_node_count(e, this) {
                let request = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, this.addr() + 0x10)
                );
                let radius = typed_call!(
                    crate::ai::FAMILY,
                    0x009b_0bd0,
                    crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(request))
                )
                .into_ret()
                .f64();
                let reach = x87_add(radius, x87_m32(remaining));
                if x87_load32(segment) <= reach {
                    let index = e.get(this, VirtualActorPathHandler::iCurrentNodeIndex);
                    e.set(
                        this,
                        VirtualActorPathHandler::iCurrentNodeIndex,
                        index.wrapping_add(1),
                    );
                    return 5;
                }
            }
        }
        0
    })
}

// Typed from 009ead90
/// `VirtualActorPathHandler::UseDoorAtNode` (Xbox PDB; `RET 4`): puts the
/// actor at `point` (through the door manager, `0087b650` and `0087b190`,
/// when `008c7aa0` says so, otherwise `00575830`), takes the current node's
/// door (`0055b980`) and moves to the next node. Answers -1 when there is a
/// door and activating it (`00573170`) fails. When the path goes on and the
/// actor's position is farther than the tolerance from the next node, the
/// actor was not moved where expected: when the point differs from the
/// position (`00439090`) a warning names the actor, the door and the door's
/// cell (`005b5e40`), and the answer is -2. Otherwise `point` becomes the
/// actor's position, and the answer is 1 (moving to the next node and
/// clearing the distance traveled) when the stop test holds, else 0.
pub fn virtual_actor_path_handler_use_door_at_node(
    e: &mut Engine,
    this: Ptr<VirtualActorPathHandler>,
    point: u32,
) -> i32 {
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        let manager = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b650,
            crate::task_queue::interface::fn_0087b650(
                e,
                crate::word_as(manager),
                crate::word_as(actor),
                crate::word_as(point)
            )
        );
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        let manager = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b190,
            crate::task_queue::interface::fn_0087b190(
                e,
                crate::word_as(manager),
                crate::word_as(actor)
            )
        );
    } else {
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(actor),
                crate::word_as(point)
            )
        );
    }
    let node = current_node(e, this);
    let door = typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let index = e.get(this, VirtualActorPathHandler::iCurrentNodeIndex);
    e.set(
        this,
        VirtualActorPathHandler::iCurrentNodeIndex,
        index.wrapping_add(1),
    );
    if door != 0 {
        let actor = e.get(this, VirtualActorPathHandler::pActor);
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3170,
            crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                e,
                crate::word_as(door),
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            return -1;
        }
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xc)
    ) != 0
        && e.get(this, VirtualActorPathHandler::iCurrentNodeIndex) < path_node_count(e, this)
    {
        let far = e.with_stack(0x30, |e, locals| {
            let position = locals.addr();
            let node_point = position + 0xc;
            let difference = position + 0x18;
            let actor = e.get(this, VirtualActorPathHandler::pActor);
            let current = e.vcall(actor, 0x1f4, &[]).u32();
            copy_point(e, position, current);
            let node = current_node(e, this);
            let part = typed_call!(
                crate::ai::FAMILY,
                0x0071_7e50,
                crate::ai::baseprocess::fn_00717e50(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let next = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(part),
                    crate::word_as(node_point)
                )
            )
            .addr();
            let delta = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(difference),
                    crate::word_as(next)
                )
            )
            .addr();
            let distance = x87_store32(
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0059_5c80,
                    crate::pathing::point::length_xy_squared(e, crate::word_as(delta))
                )
                .into_ret()
                .f64(),
            );
            if x87_load32(distance) > e.global::<f64>(DOOR_ARRIVAL_TOLERANCE) {
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_9090,
                    crate::cell_refs::operations::multi_bound_marker_data_differs(
                        e,
                        crate::word_as(point),
                        crate::word_as(position)
                    )
                )
                .into_ret()
                .bool()
                {
                    let cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
                    )
                    .into_ret()
                    .u32();
                    let cell_name = if cell != 0 {
                        let cell = typed_call!(
                            crate::ai_queries::FAMILY,
                            0x008d_6f30,
                            crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
                        )
                        .into_ret()
                        .u32();
                        if e.call(NAME_TEST, &args![cell]).u32() != 0 {
                            let cell = typed_call!(
                                crate::ai_queries::FAMILY,
                                0x008d_6f30,
                                crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
                            )
                            .into_ret()
                            .u32();
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0040_8da0,
                                crate::cell_refs::methods::mapmarkerdata_get_offset(
                                    e,
                                    crate::word_as(cell.wrapping_add(0x18))
                                )
                            )
                            .into_ret()
                            .u32()
                        } else {
                            let cell = typed_call!(
                                crate::ai_queries::FAMILY,
                                0x008d_6f30,
                                crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
                            )
                            .into_ret()
                            .u32();
                            e.vcall(cell, 0x130, &[]).u32()
                        }
                    } else {
                        NO_CELL_TEXT
                    };
                    let actor = e.get(this, VirtualActorPathHandler::pActor);
                    let actor_name = if e.call(NAME_TEST, &args![actor]).u32() != 0 {
                        let actor = e.get(this, VirtualActorPathHandler::pActor);
                        e.vcall(actor, 0x130, &[]).u32()
                    } else {
                        let actor = e.get(this, VirtualActorPathHandler::pActor);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0055_d520,
                            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                        )
                        .into_ret()
                        .u32()
                    };
                    let door_name = e.vcall(door, 0x130, &[]).u32();
                    e.call(
                        DEBUG_PRINT,
                        &args![DOOR_WARNING, actor_name, door_name, cell_name],
                    );
                }
                true
            } else {
                false
            }
        });
        if far {
            return -2;
        }
    }
    let actor = e.get(this, VirtualActorPathHandler::pActor);
    let current = e.vcall(actor, 0x1f4, &[]).u32();
    copy_point(e, point, current);
    if actor_is_inactive(e, this) {
        let index = e.get(this, VirtualActorPathHandler::iCurrentNodeIndex);
        e.set(
            this,
            VirtualActorPathHandler::iCurrentNodeIndex,
            index.wrapping_add(1),
        );
        e.set(this, VirtualActorPathHandler::fDistanceTraveled, 0.0);
        return 1;
    }
    0
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009e_a820,
            virtual_actor_path_handler_init(Ptr<VirtualActorPathHandler>, f32, f32) -> u32
        ),
        entry!(
            0x009e_a8a0,
            virtual_actor_path_handler_update(Ptr<VirtualActorPathHandler>, f32) -> u32
        ),
        entry!(
            0x009e_ad90,
            virtual_actor_path_handler_use_door_at_node(Ptr<VirtualActorPathHandler>, u32) -> i32
        ),
    ]
}
