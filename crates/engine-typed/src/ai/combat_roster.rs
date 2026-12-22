use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
use engine_core::x87::x87_step;

engine_core::layout! {
pub struct CombatMember: 0x14 {
0x00 pActor: Ptr,
0x04 iGroupStrategyAssignment: u32,
0x10 pCluster: Ptr,
}
}

engine_core::layout! {
pub struct CombatSearchLocation: 0x1c {
0x10 fTimeStamp: f32,
0x14 iTargetID: u32,
0x18 fScore: f32,
}
}

engine_core::layout! {
pub struct CombatTarget: 0x68 {
0x00 pActor: Ptr,
0x04 iDetectionLevel: i32,
0x48 sLastSearchNoticed: u16,
0x4a sAttackerCount: u16,
0x4c fLastSeenTimeStamp: f32,
0x50 fLastDetectedTimeStamp: f32,
0x54 fDetectionLevelUpdateTimeStamp: f32,
0x58 fLastNoticedTimeStamp: f32,
0x5c fDetectionEventTimeStamp: f32,
0x60 fLastAttackedMemberTimeStamp: f32,
0x64 cMemberLOSCount: u8,
0x65 cMember360LOSCount: u8,
}
}
impl CombatTarget {
    const LAST_NOTICED_LOCATION: u32 = 0x08;
    const LAST_DETECTED_LOCATION: u32 = 0x18;
    const LAST_SEEN_LOCATION: u32 = 0x28;
    const LAST_ATTACKED_MEMBER_LOCATION: u32 = 0x38;
}

engine_core::layout! {
pub struct CombatGroup: 0x15c {
0xd0 iSearchCount: u32,
0xd4 spPathingLOSGridMap: Ptr,
0xe8 fSearchStartedTimeStamp: f32,
0xec pSearchingMember: Ptr,
0x10c fSearchRadius: f32,
0x130 spSearchDebugGeometry: Ptr,
0x134 bUpdateSearchDebugGeometry: bool,
}
}
impl CombatGroup {
    const TARGET_ARRAY: u32 = 0x08;
    const MEMBER_ARRAY: u32 = 0x18;
    const SEARCH_UPDATE_TIMER: u32 = 0xd8;
    const SEARCH_AREA_UPDATE_TIMER: u32 = 0xe0;
    const SEARCH_CENTER: u32 = 0xf0;
    const SEARCH_FOCAL_POINT: u32 = 0x100;
    const SEARCH_LOCATIONS: u32 = 0x110;
    const SEARCH_TELEPORT_DOORS: u32 = 0x120;
    const CLUSTER_ARRAY: u32 = 0x138;
}
struct ArrayInstance {
    element: u32,
    grow: u32,
    initialize_range: u32,
    move_tail: u32,
}
const ARRAY_MOVE_COUNT: u32 = 0x0042_f5a0;
const CLUSTER_AT: u32 = 0x006a_7ad0;
const CLUSTER_COMPARE: u32 = 0x009a_3830;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const CORNER_TABLE: u32 = 0x0108_d57c;
const FOUR_DOUBLE: u32 = 0x0101_db80;
const GET_WORLD_LOCATION: u32 = 0x0057_5650;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MAX_FLOAT: u32 = 0x0108_d540;
const MEMBER_ACTOR_AT: u32 = 0x0090_3600;
const MEMBER_ARRAY_INSTANCE: ArrayInstance = ArrayInstance {
    element: 0x14,
    grow: 0x009a_3c50,
    initialize_range: 0x0098_fb40,
    move_tail: 0x009a_3b20,
};
const MEMBER_COUNT: u32 = 0x0099_0890;
const POINT_NO_OP: u32 = 0x0068_15c0;
const SEARCH_LOCATION_ARRAY_INSTANCE: ArrayInstance = ArrayInstance {
    element: 0x1c,
    grow: 0x006b_ff60,
    initialize_range: 0x0098_fc70,
    move_tail: 0x006c_0010,
};
const SPHERE_MINIMUM_RADIUS: u32 = 0x0102_36e0;
const TARGET_ACTOR_AT: u32 = 0x0096_8630;
const TARGET_ARRAY_INSTANCE: ArrayInstance = ArrayInstance {
    element: 0x68,
    grow: 0x0098_fa00,
    initialize_range: 0x0098_f840,
    move_tail: 0x0098_f960,
};
const TARGET_COUNT: u32 = 0x005a_4320;
pub(super) const TINT_SETTING: u32 = 0x011f_1878;
const TWO_FLOAT: u32 = 0x0101_62c0;
const ZERO_POINT: u32 = 0x011f_426c;

pub(super) fn add_avoid_node(e: &mut Engine, array: Ptr, point: Ptr, first: f32, second: f32) {
    e.with_stack(0x24, |e, node| {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_15d0,
            crate::pathing::navmesh::avoid_node_base_new(
                e,
                crate::word_as(node),
                crate::word_as(point),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5450,
            crate::ai::process_tasks::bs_simple_array_pathing_avoid_node_add(
                e,
                crate::word_as(array),
                crate::word_as(node)
            )
        );
    });
}

fn array_init(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    reserve: u32,
    count: u32,
    initialize_range: u32,
) {
    e.set(this, BSSimpleArray::pBuffer, 0);
    e.set(this, BSSimpleArray::iSize, 0);
    e.set(this, BSSimpleArray::iReservedSize, 0);
    let reserve = reserve.max(count);
    if reserve != 0 {
        let buffer = e.vcall(this.addr(), 4, &args![reserve]).u32();
        e.set(this, BSSimpleArray::pBuffer, buffer);
        e.set(this, BSSimpleArray::iReservedSize, reserve);
    }
    if count != 0 {
        let buffer = e.get(this, BSSimpleArray::pBuffer);
        e.call(initialize_range, &args![this, buffer, count]);
        e.set(this, BSSimpleArray::iSize, count);
    }
}

fn array_remove_at(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    index: u32,
    count: u32,
    kind: &ArrayInstance,
) {
    let size = e.get(this, BSSimpleArray::iSize);
    let tail = e
        .call(
            ARRAY_MOVE_COUNT,
            &args![size.wrapping_sub(index).wrapping_sub(count), count],
        )
        .u32();
    let buffer = e.get(this, BSSimpleArray::pBuffer);
    let hole = index.wrapping_mul(kind.element).wrapping_add(buffer);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_ba80,
        crate::interface::fields::recipemenu_empty_callback(
            e,
            crate::word_as(this),
            crate::word_as(hole),
            crate::word_as(count)
        )
    );
    let size = e.get(this, BSSimpleArray::iSize);
    let buffer = e.get(this, BSSimpleArray::pBuffer);
    let from = size
        .wrapping_mul(kind.element)
        .wrapping_add(buffer)
        .wrapping_sub(tail.wrapping_mul(kind.element));
    let hole = index.wrapping_mul(kind.element).wrapping_add(buffer);
    e.call(kind.move_tail, &args![this, hole, from, tail]);
    let size = e.get(this, BSSimpleArray::iSize);
    e.set(this, BSSimpleArray::iSize, size.wrapping_sub(count));
}

fn array_reserve_slot(e: &mut Engine, this: Ptr<BSSimpleArray>, grow: u32) -> u32 {
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(this))
    ) {
        if e.get(this, BSSimpleArray::iReservedSize) == 0 {
            let buffer = e.vcall(this.addr(), 4, &args![4u32]).u32();
            e.set(this, BSSimpleArray::pBuffer, buffer);
            e.set(this, BSSimpleArray::iReservedSize, 4);
        } else {
            let reserve = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x009a_3910,
                crate::scene::helpers::array_next_capacity(e, crate::word_as(this))
            );
            let size = e.get(this, BSSimpleArray::iSize);
            e.call(grow, &args![this, reserve, size]);
            e.set(this, BSSimpleArray::iReservedSize, reserve);
        }
    }
    let size = e.get(this, BSSimpleArray::iSize).wrapping_add(1);
    e.set(this, BSSimpleArray::iSize, size);
    size.wrapping_sub(1)
}

fn array_set_size(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    new_size: u32,
    shrink: u8,
    kind: &ArrayInstance,
) {
    if new_size == 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), crate::word_as(u32::from(shrink))); words this, u32::from(shrink));
        return;
    }
    let reserved = e.get(this, BSSimpleArray::iReservedSize);
    let size = e.get(this, BSSimpleArray::iSize);
    if new_size > reserved {
        if reserved == 0 {
            let buffer = e.vcall(this.addr(), 4, &args![new_size]).u32();
            e.set(this, BSSimpleArray::pBuffer, buffer);
        } else {
            e.call(kind.grow, &args![this, new_size, size]);
        }
        e.set(this, BSSimpleArray::iReservedSize, new_size);
        let size = e.get(this, BSSimpleArray::iSize);
        let buffer = e.get(this, BSSimpleArray::pBuffer);
        e.call(
            kind.initialize_range,
            &args![
                this,
                size.wrapping_mul(kind.element).wrapping_add(buffer),
                new_size.wrapping_sub(size)
            ],
        );
        e.set(this, BSSimpleArray::iSize, new_size);
    } else if new_size < size {
        let buffer = e.get(this, BSSimpleArray::pBuffer);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(new_size.wrapping_mul(kind.element).wrapping_add(buffer)),
                crate::word_as(size - new_size)
            )
        );
        e.set(this, BSSimpleArray::iSize, new_size);
        if shrink != 0 && new_size <= e.get(this, BSSimpleArray::iReservedSize) >> 2 {
            e.call(kind.grow, &args![this, new_size, new_size]);
            e.set(this, BSSimpleArray::iReservedSize, new_size);
        }
    } else {
        let buffer = e.get(this, BSSimpleArray::pBuffer);
        e.call(
            kind.initialize_range,
            &args![
                this,
                size.wrapping_mul(kind.element).wrapping_add(buffer),
                new_size - size
            ],
        );
        e.set(this, BSSimpleArray::iSize, new_size);
    }
}

pub(super) fn avoid_array_or_new(e: &mut Engine, array: Ptr) -> Ptr {
    if !array.is_null() {
        return array;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18u32)
    );
    if block == 0 {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_3850,
            crate::pathing::requests::avoid_array_derived_new(e, crate::word_as(block))
        ))
        .ptr()
    }
}

pub(super) fn bool_setting(e: &mut Engine, setting: u32) -> bool {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(value) != 0
}

fn box_centre(e: &mut Engine, out: Ptr, add_corners: impl FnOnce(&mut Engine, Ptr)) -> f32 {
    e.with_stack(0x90, |e, frame| {
        let last_corner = frame.byte_add(0x54);
        let sum = frame.byte_add(0x60);
        let halved = frame.byte_add(0x6c);
        let difference = frame.byte_add(0x78);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(frame),
                0x0cu32,
                crate::word_as(8u32),
                crate::word_as(POINT_NO_OP)
            )
        );
        add_corners(e, frame);
        let two: f32 = e.global(TWO_FLOAT);
        let added = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(frame),
                crate::word_as(sum),
                crate::word_as(last_corner)
            )
        )
        .addr();
        let centre = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                crate::word_as(added),
                crate::word_as(halved),
                crate::word_as(two)
            )
        )
        .addr();
        copy_point(e, out, centre);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(frame),
                crate::word_as(difference),
                crate::word_as(last_corner)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x004a_7290,
            crate::pathing::point::length_squared(e, crate::word_as(difference))
        )
    })
}

fn combat_manager(e: &Engine) -> u32 {
    e.global::<u32>(COMBAT_MANAGER)
}

pub(crate) fn copy_location(e: &mut Engine, to: Ptr, from: Ptr) {
    for word in 0..4 {
        let value = e.mem.u32(from.addr() + 4 * word);
        e.mem.set_u32(to.addr() + 4 * word, value);
    }
}

pub(crate) fn copy_point(e: &mut Engine, to: Ptr, from: u32) {
    for word in 0..3 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to.addr() + 4 * word, value);
    }
}

fn expand_corners(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    corners: Ptr,
    keep: bool,
    count_at: u32,
    actor_at: u32,
) {
    if !keep {
        for corner in 0..8u32 {
            for axis in 0..3u32 {
                let flag = e.mem.u8(CORNER_TABLE + corner * 3 + axis);
                let maximum: f32 = e.global(MAX_FLOAT);
                let start = if flag != 0 { -maximum } else { maximum };
                let slot = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_51b0,
                    crate::cell_refs::methods::bgsprimitive_get_stride(
                        e,
                        crate::word_as(corners.addr() + corner * 12),
                        crate::word_as(axis)
                    )
                );
                e.mem.set_f32(slot, start);
            }
        }
    }
    let count = e.call(count_at, &args![this]).u32();
    let position = e.mem.alloc(12);
    for index in 0..count {
        let actor = e.call(actor_at, &args![this, index]).u32();
        let found = e.vcall(actor, 0x1f4, &args![]).u32();
        copy_point(e, Ptr::new(position), found);
        for corner in 0..8u32 {
            for axis in 0..3u32 {
                let own = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_51b0,
                    crate::cell_refs::methods::bgsprimitive_get_stride(
                        e,
                        crate::word_as(position),
                        crate::word_as(axis)
                    )
                );
                let value = e.mem.f32(own);
                let flag = e.mem.u8(CORNER_TABLE + corner * 3 + axis);
                let slot = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_51b0,
                    crate::cell_refs::methods::bgsprimitive_get_stride(
                        e,
                        crate::word_as(corners.addr() + corner * 12),
                        crate::word_as(axis)
                    )
                );
                let current = e.mem.f32(slot);
                let replace = if flag != 0 {
                    current < value
                } else {
                    current > value
                };
                if replace {
                    let slot = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_51b0,
                        crate::cell_refs::methods::bgsprimitive_get_stride(
                            e,
                            crate::word_as(corners.addr() + corner * 12),
                            crate::word_as(axis)
                        )
                    );
                    e.mem.set_f32(slot, value);
                }
            }
        }
    }
    e.mem.free(position);
}

pub(super) fn log_actor_message(e: &mut Engine, actor: Ptr, format: u32) {
    let name = if e.call(0x0047_4cb0, &args![actor]).u32() != 0 {
        e.vcall(actor.addr(), 0x130, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
    };
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
    e.call(LOG_MESSAGE, &args![format, form_id, name]);
}

// Typed from 0069cfe0
pub fn copy_search_doors(e: &mut Engine, this: Ptr<BSSimpleArray>, other: Ptr<BSSimpleArray>) {
    let size = e.get(this, BSSimpleArray::iSize);
    engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_cea0, crate::pathing::navmesh_bounds::vertex_array_set_size(e, crate::word_as(other), crate::word_as(size), 1u8); words other, size, 1u32);
    let mut index = 0;
    while index < e.get(this, BSSimpleArray::iSize) {
        let from = e.get(this, BSSimpleArray::pBuffer) + index * 0xc;
        let to = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_1440,
            crate::pathing::navmesh::entry_12(e, crate::word_as(other), crate::word_as(index))
        );
        for word in 0..3 {
            let value = e.mem.u32(from + 4 * word);
            e.mem.set_u32(to + 4 * word, value);
        }
        index += 1;
    }
}

// Typed from 00985410
pub fn initialize_target(
    e: &mut Engine,
    this: Ptr<CombatTarget>,
    actor: Ptr,
    search_noticed: u16,
) -> Ptr<CombatTarget> {
    e.set(this, CombatTarget::pActor, actor);
    e.set(this, CombatTarget::iDetectionLevel, 0);
    for location in [
        CombatTarget::LAST_NOTICED_LOCATION,
        CombatTarget::LAST_DETECTED_LOCATION,
        CombatTarget::LAST_SEEN_LOCATION,
        CombatTarget::LAST_ATTACKED_MEMBER_LOCATION,
    ] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0097_ede0,
            crate::forms::actor_forms::bgsworldlocation_initialize_count(
                e,
                crate::word_as(this.byte_add(location))
            )
        );
    }
    e.set(this, CombatTarget::sLastSearchNoticed, search_noticed);
    e.set(this, CombatTarget::sAttackerCount, 0);
    let lowest = -e.global::<f32>(MAX_FLOAT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(this.byte_add(CombatTarget::fLastSeenTimeStamp.off)),
            crate::word_as(lowest)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(this.byte_add(CombatTarget::fLastDetectedTimeStamp.off)),
            crate::word_as(lowest)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(
            e,
            crate::word_as(this.byte_add(CombatTarget::fDetectionLevelUpdateTimeStamp.off))
        )
    );
    let now = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(this.byte_add(CombatTarget::fLastNoticedTimeStamp.off)),
            crate::word_as(now)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(
            e,
            crate::word_as(this.byte_add(CombatTarget::fDetectionEventTimeStamp.off))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(this.byte_add(CombatTarget::fLastAttackedMemberTimeStamp.off)),
            crate::word_as(lowest)
        )
    );
    e.set(this, CombatTarget::cMemberLOSCount, 0);
    e.set(this, CombatTarget::cMember360LOSCount, 0);
    e.with_stack(0x10, |e, scratch| {
        let world = e
            .call(GET_WORLD_LOCATION, &args![actor, scratch])
            .ptr::<()>();
        copy_location(e, this.byte_add(CombatTarget::LAST_NOTICED_LOCATION), world);
    });
    this
}

// Typed from 00985520
pub fn merge_target(e: &mut Engine, this: Ptr<CombatTarget>, other: Ptr<CombatTarget>) {
    if e.get(this, CombatTarget::iDetectionLevel) < e.get(other, CombatTarget::iDetectionLevel) {
        let level = e.get(other, CombatTarget::iDetectionLevel);
        e.set(this, CombatTarget::iDetectionLevel, level);
    }

    let pairs = [
        (
            CombatTarget::fLastDetectedTimeStamp.off,
            Some(CombatTarget::LAST_DETECTED_LOCATION),
        ),
        (
            CombatTarget::fLastSeenTimeStamp.off,
            Some(CombatTarget::LAST_SEEN_LOCATION),
        ),
        (CombatTarget::fDetectionLevelUpdateTimeStamp.off, None),
        (CombatTarget::fLastNoticedTimeStamp.off, None),
        (
            CombatTarget::fLastAttackedMemberTimeStamp.off,
            Some(CombatTarget::LAST_ATTACKED_MEMBER_LOCATION),
        ),
    ];
    for (stamp, location) in pairs {
        let mine = super::combat_procedures::component_time_stamp(e, this.byte_add(stamp));
        let theirs = super::combat_procedures::component_time_stamp(e, other.byte_add(stamp));
        if theirs > mine {
            let value = e.mem.u32(other.addr() + stamp);
            e.mem.set_u32(this.addr() + stamp, value);
            if let Some(location) = location {
                copy_location(e, this.byte_add(location), other.byte_add(location));
            }
        }
    }
    let attackers = e
        .get(this, CombatTarget::sAttackerCount)
        .wrapping_add(e.get(other, CombatTarget::sAttackerCount));
    e.set(this, CombatTarget::sAttackerCount, attackers);
    let los = e
        .get(this, CombatTarget::cMemberLOSCount)
        .wrapping_add(e.get(other, CombatTarget::cMemberLOSCount));
    e.set(this, CombatTarget::cMemberLOSCount, los);
    let los_360 = e
        .get(this, CombatTarget::cMember360LOSCount)
        .wrapping_add(e.get(other, CombatTarget::cMember360LOSCount));
    e.set(this, CombatTarget::cMember360LOSCount, los_360);
}

// Typed from 00985a50
pub fn load_member(e: &mut Engine, this: Ptr<CombatMember>, buffer: Ptr, group: Ptr<CombatGroup>) {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
    for offset in [0x04u32, 0x08, 0x0c] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(offset)),
                4u32
            )
        );
    }
    let cluster_index = e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), 0xff);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(byte),
                1u32
            )
        );
        e.mem.i8(byte.addr())
    });
    let cluster = if cluster_index == -1 {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0098_de60, cluster_at(e, crate::word_as(group), crate::word_as(cluster_index as u8)); words group, cluster_index as u8))
            .ptr::<()>()
    };
    e.set(this, CombatMember::pCluster, cluster);
}

// Typed from 00985be0
pub fn search_location_color(e: &mut Engine, this: Ptr<CombatSearchLocation>, result: Ptr) -> Ptr {
    let alpha: f32 = e.global(0x0101_6248);
    e.with_stack(0x20, |e, scratch| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(scratch),
                0.0f32,
                0.0f32,
                0.0f32,
                0.0f32
            )
        );
        let remaining = e.inline_helper().call(0x0098_5bb0, &args![this]).f32() as f64;
        let upper: f64 = e.global(0x0101_e2c0);
        let lower: f64 = e.global(0x0101_db88);
        let chosen = scratch.byte_add(0x10);
        let (red, green, blue) = if remaining > upper {
            (1.0f32, 0.0f32, 1.0f32)
        } else if remaining > lower {
            (0.0, 0.0, 1.0)
        } else {
            (1.0, 1.0, 0.0)
        };
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(chosen),
                crate::word_as(red),
                crate::word_as(green),
                crate::word_as(blue),
                crate::word_as(alpha)
            )
        );
        for word in 0..4 {
            let value = e.mem.u32(chosen.addr() + 4 * word);
            e.mem.set_u32(result.addr() + 4 * word, value);
        }
    });
    result
}

// Typed from 00986410
pub fn add_target(e: &mut Engine, this: Ptr<CombatGroup>, actor: Ptr) -> bool {
    if actor.is_null() {
        return false;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0098_65b0,
        super::operations::combat_group_is_target(e, crate::word_as(this), crate::word_as(actor))
    ) {
        return true;
    }
    if !e
        .inline_helper()
        .call(0x0098_66d0, &args![this, actor])
        .bool()
    {
        return false;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0098_6a80,
        super::operations::combat_group_is_member(e, crate::word_as(this), crate::word_as(actor))
    ) {
        log_actor_message(e, actor, 0x0108_d5a8);
        return false;
    }
    #[allow(clippy::cast_possible_truncation)] // The exe passes the word; the callee reads 16 bits.
    let search_count = e.get(this, CombatGroup::iSearchCount) as u16;
    e.with_stack(CombatTarget::SIZE, |e, target| {
        typed_call!(
            crate::ai::FAMILY,
            0x0098_5410,
            crate::ai::combat_roster::initialize_target(e, target.cast(), actor, search_count)
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_eec0,
            append_target(
                e,
                crate::word_as(this.byte_add(CombatGroup::TARGET_ARRAY)),
                crate::word_as(target)
            )
        );
    });
    let manager = combat_manager(e);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_26c0,
        super::operations::combatmanager_invoke(
            e,
            crate::word_as(manager),
            crate::word_as(this),
            crate::word_as(actor)
        )
    );
    true
}

// Typed from 00986500
pub fn remove_target(e: &mut Engine, this: Ptr<CombatGroup>, actor: Ptr) {
    let targets = this.byte_add(CombatGroup::TARGET_ARRAY);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets)) {
        let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2b0,
            super::playercharacter_p4::fn_0096a2b0(
                e,
                crate::word_as(targets),
                crate::word_as(index)
            )
        ))
        .ptr::<CombatTarget>();
        if e.get(target, CombatTarget::pActor) == actor {
            typed_call!(
                crate::ai::FAMILY,
                0x0098_6560,
                crate::ai::combat_roster::remove_target_at(e, this, index)
            );
            return;
        }
        index += 1;
    }
}

// Typed from 00986560
pub fn remove_target_at(e: &mut Engine, this: Ptr<CombatGroup>, index: u32) {
    let targets = this.byte_add(CombatGroup::TARGET_ARRAY);
    let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2b0,
        super::playercharacter_p4::fn_0096a2b0(e, crate::word_as(targets), crate::word_as(index))
    ))
    .ptr::<CombatTarget>();
    let actor = e.get(target, CombatTarget::pActor);
    let manager = combat_manager(e);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_26e0,
        super::operations::combatmanager_invoke_2(
            e,
            crate::word_as(manager),
            crate::word_as(this),
            crate::word_as(actor)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_ef10,
        remove_targets(e, crate::word_as(targets), crate::word_as(index), 1u32)
    );
}

// Typed from 00986610
pub fn target_by_form_id(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    form_id: u32,
) -> Ptr<CombatTarget> {
    let targets = this.byte_add(CombatGroup::TARGET_ARRAY);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets)) {
        let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2b0,
            super::playercharacter_p4::fn_0096a2b0(
                e,
                crate::word_as(targets),
                crate::word_as(index)
            )
        ))
        .ptr::<CombatTarget>();
        let actor = e.get(target, CombatTarget::pActor);
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor)) == form_id {
            return target;
        }
        index += 1;
    }
    Ptr::NULL
}

// Typed from 00986670
pub fn member_by_form_id(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    form_id: u32,
) -> Ptr<CombatMember> {
    let members = this.byte_add(CombatGroup::MEMBER_ARRAY);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, members)) {
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(members), crate::word_as(index))
        ))
        .ptr::<CombatMember>();
        let actor = e.get(member, CombatMember::pActor);
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor)) == form_id {
            return member;
        }
        index += 1;
    }
    Ptr::NULL
}

// Typed from 00986740
pub fn copy_group_targets(e: &mut Engine, this: Ptr<CombatGroup>, other: Ptr<CombatGroup>) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_f580,
        copy_target_array(
            e,
            crate::word_as(other.byte_add(CombatGroup::TARGET_ARRAY)),
            crate::word_as(this.byte_add(CombatGroup::TARGET_ARRAY))
        )
    );
}

// Typed from 00986760
pub fn list_target_addresses(e: &mut Engine, this: Ptr<CombatGroup>, other: Ptr) {
    let targets = this.byte_add(CombatGroup::TARGET_ARRAY);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets));
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(other), crate::word_as(count), crate::word_as(1u32)); words other, count, 1u32);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets)) {
        let target = engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2b0,
            super::playercharacter_p4::fn_0096a2b0(
                e,
                crate::word_as(targets),
                crate::word_as(index)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a110,
            crate::forms::components::object_set(
                e,
                crate::word_as(other),
                crate::word_as(index),
                crate::word_as(target)
            )
        );
        index += 1;
    }
}

// Typed from 009869a0
pub fn remove_member(e: &mut Engine, this: Ptr<CombatGroup>, actor: Ptr) {
    let members = this.byte_add(CombatGroup::MEMBER_ARRAY);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, members)) {
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(members), crate::word_as(index))
        ))
        .ptr::<CombatMember>();
        if e.get(member, CombatMember::pActor) == actor {
            let manager = combat_manager(e);
            engine_core::typed_call!(
                super::FAMILY,
                0x008d_0600,
                super::process_lists::print_lists(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this),
                    crate::word_as(actor)
                )
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_f1f0,
                remove_members(e, crate::word_as(members), crate::word_as(index), 1u32)
            );
            if e.get(this, CombatGroup::pSearchingMember) == actor {
                e.set(this, CombatGroup::pSearchingMember, Ptr::NULL);
            }
            if bool_setting(e, TINT_SETTING) && e.vcall(actor.addr(), 0x1d0, &args![]).u32() != 0 {
                let node = e.vcall(actor.addr(), 0x1d0, &args![]).u32();
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_6630,
                    crate::forms::impact_records::un_tint_scenegraph(e, crate::word_as(node))
                );
            }
            return;
        }
        index += 1;
    }
}

// Typed from 00986b00
pub fn list_member_addresses(e: &mut Engine, this: Ptr<CombatGroup>, other: Ptr) {
    let members = this.byte_add(CombatGroup::MEMBER_ARRAY);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, members));
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(other), crate::word_as(count), crate::word_as(1u32)); words other, count, 1u32);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, members)) {
        let member = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(members), crate::word_as(index))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a110,
            crate::forms::components::object_set(
                e,
                crate::word_as(other),
                crate::word_as(index),
                crate::word_as(member)
            )
        );
        index += 1;
    }
}

// Typed from 00986bd0
pub fn unregister_members(e: &mut Engine, this: Ptr<CombatGroup>) {
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..members {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        let manager = combat_manager(e);
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_0600,
            super::process_lists::print_lists(
                e,
                crate::word_as(manager),
                crate::word_as(this),
                crate::word_as(actor)
            )
        );
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this.byte_add(CombatGroup::MEMBER_ARRAY)), 0u8); words this.byte_add(CombatGroup::MEMBER_ARRAY), 0u32);
}

// Typed from 00986c40
pub fn members_empty(e: &mut Engine, this: Ptr<CombatGroup>) -> bool {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(
            e,
            crate::word_as(this.byte_add(CombatGroup::MEMBER_ARRAY))
        )
    )
}

// Typed from 009871c0
pub fn target_at(e: &mut Engine, this: Ptr<CombatGroup>, index: u32) -> Ptr<CombatTarget> {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2b0,
        super::playercharacter_p4::fn_0096a2b0(
            e,
            crate::word_as(this.byte_add(CombatGroup::TARGET_ARRAY)),
            crate::word_as(index)
        )
    ))
    .ptr()
}

// Typed from 009877c0
pub fn cluster_count(e: &mut Engine, this: Ptr<CombatGroup>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.byte_add(CombatGroup::CLUSTER_ARRAY))
    )
}

// Typed from 009877e0
pub fn release_clusters(e: &mut Engine, this: Ptr<CombatGroup>) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this.byte_add(CombatGroup::CLUSTER_ARRAY)), 1u8); words this.byte_add(CombatGroup::CLUSTER_ARRAY), 1u32);
}

// Typed from 009890e0
pub fn last_detected_location(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    actor: Ptr,
    out: Ptr,
) -> bool {
    let target: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        super::operations::combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr();
    if target.is_null() {
        return false;
    }
    let location = target.byte_add(CombatTarget::LAST_DETECTED_LOCATION);
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location)) == 0 {
        return false;
    }
    copy_location(e, out, location);
    true
}

// Typed from 00989140
pub fn advance_last_seen_time(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    index: u32,
    out: Ptr,
    time: f32,
) -> bool {
    let target = typed_call!(
        crate::ai::FAMILY,
        0x0098_71c0,
        crate::ai::combat_roster::target_at(e, this, index)
    );
    if target.is_null() {
        return false;
    }
    let age = super::combat_procedures::component_time_stamp_age(
        e,
        target.byte_add(CombatTarget::fLastSeenTimeStamp.off),
    );
    let later = time > age;
    if !later {
        return false;
    }
    copy_location(e, out, target.byte_add(CombatTarget::LAST_SEEN_LOCATION));
    true
}

// Typed from 00989230
pub fn record_member_attacked(e: &mut Engine, this: Ptr<CombatGroup>, _unused_1: u32, actor: Ptr) {
    if actor.is_null() {
        return;
    }
    let target: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        super::operations::combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr();
    if target.is_null() {
        return;
    }

    e.with_stack(0x20, |e, frame| {
        let now = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5dd0,
            crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(frame),
                crate::word_as(now)
            )
        );
        let stamp = e.mem.u32(frame.addr());
        e.mem.set_u32(
            target.addr() + CombatTarget::fLastAttackedMemberTimeStamp.off,
            stamp,
        );
        let location = e
            .call(GET_WORLD_LOCATION, &args![actor, frame.byte_add(0x10)])
            .ptr();
        copy_location(
            e,
            target.byte_add(CombatTarget::LAST_ATTACKED_MEMBER_LOCATION),
            location,
        );
    });
}

// Typed from 00989490
pub fn avoid_group_bounds(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    array: Ptr,
) -> Ptr {
    e.with_stack(0x10, |e, centre| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, centre));
        let mut radius: f32 = e.global(SPHERE_MINIMUM_RADIUS);
        let squared = typed_call!(
            crate::ai::FAMILY,
            0x0098_9eb0,
            crate::ai::combat_roster::target_bounds_center(e, this, centre)
        );
        if squared as f64 > (x87_step(radius as f64) * radius as f64).value() {
            radius = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0045_79e0,
                crate::pathing::point::root_of(e, crate::word_as(squared))
            );
        }
        let array = avoid_array_or_new(e, array);
        let setting = super::process_tasks::component_setting_float(e, 0x011c_fcf8);
        let factor: f64 = e.global(FOUR_DOUBLE);
        #[allow(clippy::cast_possible_truncation)] // The exe stores the product as a float.
        let second = (x87_step(setting as f64) * factor).single();
        add_avoid_node(e, array, centre, radius, second);
        array
    })
}

// Typed from 00989e20
pub fn member_bounds_center(e: &mut Engine, this: Ptr<CombatGroup>, out: Ptr) -> f32 {
    box_centre(e, out, |e, corners| {
        typed_call!(
            crate::ai::FAMILY,
            0x0098_9f40,
            crate::ai::combat_roster::expand_bounds_for_members(e, this, corners, false)
        )
    })
}

// Typed from 00989eb0
pub fn target_bounds_center(e: &mut Engine, this: Ptr<CombatGroup>, out: Ptr) -> f32 {
    box_centre(e, out, |e, corners| {
        typed_call!(
            crate::ai::FAMILY,
            0x0098_a110,
            crate::ai::combat_roster::expand_bounds_for_targets(e, this, corners, false)
        )
    })
}

// Typed from 00989f40
pub fn expand_bounds_for_members(e: &mut Engine, this: Ptr<CombatGroup>, corners: Ptr, keep: bool) {
    expand_corners(e, this, corners, keep, MEMBER_COUNT, MEMBER_ACTOR_AT);
}

// Typed from 0098a110
pub fn expand_bounds_for_targets(e: &mut Engine, this: Ptr<CombatGroup>, corners: Ptr, keep: bool) {
    expand_corners(e, this, corners, keep, TARGET_COUNT, TARGET_ACTOR_AT);
}

// Typed from 0098a340
pub fn member_strategy(e: &mut Engine, this: Ptr<CombatGroup>, index: u32) -> u32 {
    let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_ad90,
        crate::pathing::search::entry_14_of(
            e,
            crate::word_as(this.byte_add(CombatGroup::MEMBER_ARRAY)),
            crate::word_as(index)
        )
    ))
    .ptr::<CombatMember>();
    e.get(member, CombatMember::iGroupStrategyAssignment)
}

// Typed from 0098a390
pub fn set_member_strategy(e: &mut Engine, this: Ptr<CombatGroup>, index: u32, assignment: u32) {
    let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_ad90,
        crate::pathing::search::entry_14_of(
            e,
            crate::word_as(this.byte_add(CombatGroup::MEMBER_ARRAY)),
            crate::word_as(index)
        )
    ))
    .ptr::<CombatMember>();
    e.set(member, CombatMember::iGroupStrategyAssignment, assignment);
}

// Typed from 0098a3c0
pub fn reset_member_strategies(e: &mut Engine, this: Ptr<CombatGroup>) {
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..count {
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(
                e,
                crate::word_as(this.byte_add(CombatGroup::MEMBER_ARRAY)),
                crate::word_as(index)
            )
        ))
        .ptr::<CombatMember>();
        e.set(member, CombatMember::iGroupStrategyAssignment, 0);
    }
}

// Typed from 0098bae0
pub fn end_search(e: &mut Engine, this: Ptr<CombatGroup>) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(CombatGroup::spPathingLOSGridMap.off)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(CombatGroup::spSearchDebugGeometry.off)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, CombatGroup::bUpdateSearchDebugGeometry, false);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0091_0b10,
        crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
            e,
            crate::word_as(this.byte_add(CombatGroup::SEARCH_UPDATE_TIMER))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0091_0b10,
        crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
            e,
            crate::word_as(this.byte_add(CombatGroup::SEARCH_AREA_UPDATE_TIMER))
        )
    );
    let lowest = -e.global::<f32>(MAX_FLOAT);
    e.with_stack(4, |e, stamp| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(lowest)
            )
        );
        let value = e.mem.f32(stamp.addr());
        e.set(this, CombatGroup::fSearchStartedTimeStamp, value);
    });
    e.set(this, CombatGroup::iSearchCount, 0);
    e.set(this, CombatGroup::fSearchRadius, 0.0);
    {
        e.inline_helper().call(
            0x0098_bbc0,
            &args![this.byte_add(CombatGroup::SEARCH_CENTER)],
        );
    };
    copy_point(
        e,
        this.byte_add(CombatGroup::SEARCH_FOCAL_POINT),
        ZERO_POINT,
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this.byte_add(CombatGroup::SEARCH_LOCATIONS)), 1u8); words this.byte_add(CombatGroup::SEARCH_LOCATIONS), 1u32);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS)), 1u8); words this.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS), 1u32);
}

// Typed from 0098bfb0
pub fn add_search_location(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    location: Ptr,
    score: f32,
    target_id: u32,
) {
    let array = this.byte_add(CombatGroup::SEARCH_LOCATIONS);
    let index = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_fd40,
        crate::pathing::arrays::push_bfd40(e, crate::word_as(array))
    );
    let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_f670,
        crate::pathing::portal_edge_swap::element_at(
            e,
            crate::word_as(array),
            crate::word_as(index)
        )
    ))
    .ptr::<()>();
    copy_location(e, entry, location);
    let now = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    );
    e.with_stack(4, |e, stamp| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(now)
            )
        );
        let bits = e.mem.u32(stamp.addr());
        let entry = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_f670,
            crate::pathing::portal_edge_swap::element_at(
                e,
                crate::word_as(array),
                crate::word_as(index)
            )
        );
        e.mem
            .set_u32(entry + CombatSearchLocation::fTimeStamp.off, bits);
    });
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_f670,
        crate::pathing::portal_edge_swap::element_at(
            e,
            crate::word_as(array),
            crate::word_as(index)
        )
    );
    e.mem
        .set_u32(entry + CombatSearchLocation::iTargetID.off, target_id);
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_f670,
        crate::pathing::portal_edge_swap::element_at(
            e,
            crate::word_as(array),
            crate::word_as(index)
        )
    );
    e.mem
        .set_f32(entry + CombatSearchLocation::fScore.off, score);
}

// Typed from 0098c590
pub fn find_search_door(e: &mut Engine, this: Ptr<CombatGroup>, reference: u32) -> Ptr {
    let doors = this.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS);
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) {
        let door = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7af0,
            crate::pathing::navmesh::entry_12_of(e, crate::word_as(doors), crate::word_as(index))
        );
        if e.mem.u32(door) == reference || e.mem.u32(door + 4) == reference {
            return Ptr::new(door);
        }
        index += 1;
    }
    Ptr::NULL
}

// Typed from 0098c600
pub fn remember_search_door(e: &mut Engine, this: Ptr<CombatGroup>, reference: u32) {
    if !typed_call!(
        crate::ai::FAMILY,
        0x0098_c590,
        crate::ai::combat_roster::find_search_door(e, this, reference)
    )
    .is_null()
    {
        return;
    }
    let teleport = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(reference)
        )
    );
    if teleport == 0 || typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport)) == 0 {
        return;
    }
    let doors = this.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS);
    let index = engine_core::typed_call!(
        super::FAMILY,
        0x0097_8bc0,
        super::process_lists::fn_00978bc0(e, crate::word_as(doors))
    );
    let door = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_1440,
        crate::pathing::navmesh::entry_12(e, crate::word_as(doors), crate::word_as(index))
    );
    e.mem.set_u32(door, reference);
    let linked = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
    let door = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_1440,
        crate::pathing::navmesh::entry_12(e, crate::word_as(doors), crate::word_as(index))
    );
    e.mem.set_u32(door + 4, linked);
    let door = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_1440,
        crate::pathing::navmesh::entry_12(e, crate::word_as(doors), crate::word_as(index))
    );
    e.mem.set_u8(door + 8, 0);
    let door = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_1440,
        crate::pathing::navmesh::entry_12(e, crate::word_as(doors), crate::word_as(index))
    );
    e.mem.set_u8(door + 0xa, 0);
    let door = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_1440,
        crate::pathing::navmesh::entry_12(e, crate::word_as(doors), crate::word_as(index))
    );
    e.mem.set_u8(door + 9, 0);
}

// Typed from 0098c7b0
pub fn search_ignore_locations(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    skip: Ptr,
    array: Ptr,
) -> bool {
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    if members <= 1 {
        return false;
    }
    let mut added = false;
    for index in 0..members {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        if actor == skip.addr() {
            continue;
        }
        let process = e.vcall(actor, 0x428, &args![]).u32();
        if process == 0
            || !engine_core::typed_call!(
                super::FAMILY,
                0x0098_1420,
                super::methods::combatcontroller_test_p_combat_group(e, crate::word_as(process))
            )
        {
            continue;
        }
        e.with_stack(0xc, |e, point| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x008b_3840,
                super::actor_pathing::current_pathfinding_goal(
                    e,
                    crate::word_as(actor),
                    crate::word_as(point)
                )
            ))
            .bool()
            {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0049_f210,
                    crate::pathing::pathfind_array_entries::parent_space_node_add(
                        e,
                        crate::word_as(array),
                        crate::word_as(point)
                    )
                );
                added = true;
            }
        });
    }
    added
}

// Typed from 0098de30
pub fn find_cluster(e: &mut Engine, this: Ptr<CombatGroup>, cluster: u32) -> u32 {
    let array = this.byte_add(CombatGroup::CLUSTER_ARRAY);
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), cluster);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0071_9b20,
            crate::dispatch::refs::array_find(
                e,
                crate::word_as(array),
                crate::word_as(value),
                0u32,
                crate::word_as(CLUSTER_COMPARE)
            )
        ))
        .u32()
    })
}

// Typed from 0098de60
pub fn cluster_at(e: &mut Engine, this: Ptr<CombatGroup>, index: i8) -> u32 {
    if index < 0 {
        return 0;
    }
    let slot = e
        .call(
            CLUSTER_AT,
            &args![this.byte_add(CombatGroup::CLUSTER_ARRAY), index as i32],
        )
        .u32();
    e.mem.u32(slot)
}

// Typed from 0098ed80
pub fn resize_targets(e: &mut Engine, this: Ptr<BSSimpleArray>, new_size: u32, shrink: u8) {
    array_set_size(e, this, new_size, shrink, &TARGET_ARRAY_INSTANCE);
}

// Typed from 0098eec0
pub fn append_target(e: &mut Engine, this: Ptr<BSSimpleArray>, element: Ptr<CombatTarget>) -> u32 {
    let index = typed_call!(
        crate::ai::FAMILY,
        0x0098_f7b0,
        crate::ai::combat_roster::reserve_target_slot(e, this)
    );
    let buffer = e.get(this, BSSimpleArray::pBuffer);
    let slot = index.wrapping_mul(0x68).wrapping_add(buffer);
    e.call(
        TARGET_ARRAY_INSTANCE.initialize_range,
        &args![this, slot, 1u32],
    );
    let buffer = e.get(this, BSSimpleArray::pBuffer);
    let slot = buffer.wrapping_add(index.wrapping_mul(0x68));
    for word in 0..0x1a {
        let value = e.mem.u32(element.addr() + 4 * word);
        e.mem.set_u32(slot + 4 * word, value);
    }
    index
}

// Typed from 0098ef10
pub fn remove_targets(e: &mut Engine, this: Ptr<BSSimpleArray>, index: u32, count: u32) {
    array_remove_at(e, this, index, count, &TARGET_ARRAY_INSTANCE);
}

// Typed from 0098f040
pub fn resize_members(e: &mut Engine, this: Ptr<BSSimpleArray>, new_size: u32, shrink: u8) {
    array_set_size(e, this, new_size, shrink, &MEMBER_ARRAY_INSTANCE);
}

// Typed from 0098f180
pub fn append_member(e: &mut Engine, this: Ptr<BSSimpleArray>, element: Ptr<CombatMember>) -> u32 {
    let index = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_81d0,
        crate::interface::methods::levelupmenu_update_array_is_full(e, crate::word_as(this))
    );
    let buffer = e.get(this, BSSimpleArray::pBuffer);
    let slot = index.wrapping_mul(0x14).wrapping_add(buffer);
    e.call(
        MEMBER_ARRAY_INSTANCE.initialize_range,
        &args![this, slot, 1u32],
    );
    let buffer = e.get(this, BSSimpleArray::pBuffer);
    let slot = buffer.wrapping_add(index.wrapping_mul(0x14));
    for word in 0..5 {
        let value = e.mem.u32(element.addr() + 4 * word);
        e.mem.set_u32(slot + 4 * word, value);
    }
    index
}

// Typed from 0098f1f0
pub fn remove_members(e: &mut Engine, this: Ptr<BSSimpleArray>, index: u32, count: u32) {
    array_remove_at(e, this, index, count, &MEMBER_ARRAY_INSTANCE);
}

// Typed from 0098f2f0
pub fn resize_search_locations(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    new_size: u32,
    shrink: u8,
) {
    array_set_size(e, this, new_size, shrink, &SEARCH_LOCATION_ARRAY_INSTANCE);
}

// Typed from 0098f430
pub fn remove_search_locations(e: &mut Engine, this: Ptr<BSSimpleArray>, index: u32, count: u32) {
    array_remove_at(e, this, index, count, &SEARCH_LOCATION_ARRAY_INSTANCE);
}

// Typed from 0098f580
pub fn copy_target_array(e: &mut Engine, this: Ptr<BSSimpleArray>, other: Ptr<BSSimpleArray>) {
    let size = e.get(this, BSSimpleArray::iSize);
    typed_call!(
        crate::ai::FAMILY,
        0x0098_ed80,
        crate::ai::combat_roster::resize_targets(e, other, size, 1)
    );
    let mut index = 0u32;
    while index < e.get(this, BSSimpleArray::iSize) {
        let from = e.get(this, BSSimpleArray::pBuffer) + index * 0x68;
        let to = engine_core::typed_call!(
            super::FAMILY,
            0x0096_a330,
            super::playercharacter_p4::fn_0096a330(e, crate::word_as(other), crate::word_as(index))
        );
        for word in 0..0x1a {
            let value = e.mem.u32(from + 4 * word);
            e.mem.set_u32(to + 4 * word, value);
        }
        index += 1;
    }
}

// Typed from 0098f7b0
pub fn reserve_target_slot(e: &mut Engine, this: Ptr<BSSimpleArray>) -> u32 {
    array_reserve_slot(e, this, TARGET_ARRAY_INSTANCE.grow)
}

// Typed from 0098fab0
pub fn initialize_targets(e: &mut Engine, this: Ptr<BSSimpleArray>, reserve: u32, count: u32) {
    array_init(
        e,
        this,
        reserve,
        count,
        TARGET_ARRAY_INSTANCE.initialize_range,
    );
}

// Typed from 0098fbe0
pub fn initialize_members(e: &mut Engine, this: Ptr<BSSimpleArray>, reserve: u32, count: u32) {
    array_init(
        e,
        this,
        reserve,
        count,
        MEMBER_ARRAY_INSTANCE.initialize_range,
    );
}

// Typed from 0098fd10
pub fn initialize_search_locations(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    reserve: u32,
    count: u32,
) {
    array_init(
        e,
        this,
        reserve,
        count,
        SEARCH_LOCATION_ARRAY_INSTANCE.initialize_range,
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0069_cfe0,
            copy_search_doors(Ptr<BSSimpleArray>, Ptr<BSSimpleArray>)
        ),
        entry!(
            0x0098_5410,
            initialize_target(Ptr<CombatTarget>, Ptr, u16) -> Ptr<CombatTarget>
        ),
        entry!(
            0x0098_5520,
            merge_target(Ptr<CombatTarget>, Ptr<CombatTarget>)
        ),
        entry!(
            0x0098_5a50,
            load_member(Ptr<CombatMember>, Ptr, Ptr<CombatGroup>)
        ),
        entry!(
            0x0098_5be0,
            search_location_color(Ptr<CombatSearchLocation>, Ptr) -> Ptr
        ),
        entry!(0x0098_6410, add_target(Ptr<CombatGroup>, Ptr) -> bool),
        entry!(0x0098_6500, remove_target(Ptr<CombatGroup>, Ptr)),
        entry!(0x0098_6560, remove_target_at(Ptr<CombatGroup>, u32)),
        entry!(
            0x0098_6610,
            target_by_form_id(Ptr<CombatGroup>, u32) -> Ptr<CombatTarget>
        ),
        entry!(
            0x0098_6670,
            member_by_form_id(Ptr<CombatGroup>, u32) -> Ptr<CombatMember>
        ),
        entry!(
            0x0098_6740,
            copy_group_targets(Ptr<CombatGroup>, Ptr<CombatGroup>)
        ),
        entry!(0x0098_6760, list_target_addresses(Ptr<CombatGroup>, Ptr)),
        entry!(0x0098_69a0, remove_member(Ptr<CombatGroup>, Ptr)),
        entry!(0x0098_6b00, list_member_addresses(Ptr<CombatGroup>, Ptr)),
        entry!(0x0098_6bd0, unregister_members(Ptr<CombatGroup>)),
        entry!(0x0098_6c40, members_empty(Ptr<CombatGroup>) -> bool),
        entry!(
            0x0098_71c0,
            target_at(Ptr<CombatGroup>, u32) -> Ptr<CombatTarget>
        ),
        entry!(0x0098_77c0, cluster_count(Ptr<CombatGroup>) -> u32),
        entry!(0x0098_77e0, release_clusters(Ptr<CombatGroup>)),
        entry!(
            0x0098_90e0,
            last_detected_location(Ptr<CombatGroup>, Ptr, Ptr) -> bool
        ),
        entry!(
            0x0098_9140,
            advance_last_seen_time(Ptr<CombatGroup>, u32, Ptr, f32) -> bool
        ),
        entry!(
            0x0098_9230,
            record_member_attacked(Ptr<CombatGroup>, u32, Ptr)
        ),
        entry!(
            0x0098_9490,
            avoid_group_bounds(Ptr<CombatGroup>, u32, u32, u32, Ptr) -> Ptr
        ),
        entry!(
            0x0098_9e20,
            member_bounds_center(Ptr<CombatGroup>, Ptr) -> f32
        ),
        entry!(
            0x0098_9eb0,
            target_bounds_center(Ptr<CombatGroup>, Ptr) -> f32
        ),
        entry!(
            0x0098_9f40,
            expand_bounds_for_members(Ptr<CombatGroup>, Ptr, bool)
        ),
        entry!(
            0x0098_a110,
            expand_bounds_for_targets(Ptr<CombatGroup>, Ptr, bool)
        ),
        entry!(0x0098_a340, member_strategy(Ptr<CombatGroup>, u32) -> u32),
        entry!(0x0098_a390, set_member_strategy(Ptr<CombatGroup>, u32, u32)),
        entry!(0x0098_a3c0, reset_member_strategies(Ptr<CombatGroup>)),
        entry!(0x0098_bae0, end_search(Ptr<CombatGroup>)),
        entry!(
            0x0098_bfb0,
            add_search_location(Ptr<CombatGroup>, Ptr, f32, u32)
        ),
        entry!(0x0098_c590, find_search_door(Ptr<CombatGroup>, u32) -> Ptr),
        entry!(0x0098_c600, remember_search_door(Ptr<CombatGroup>, u32)),
        entry!(
            0x0098_c7b0,
            search_ignore_locations(Ptr<CombatGroup>, Ptr, Ptr) -> bool
        ),
        entry!(0x0098_de30, find_cluster(Ptr<CombatGroup>, u32) -> u32),
        entry!(0x0098_de60, cluster_at(Ptr<CombatGroup>, i8) -> u32),
        entry!(0x0098_ed80, resize_targets(Ptr<BSSimpleArray>, u32, u8)),
        entry!(
            0x0098_eec0,
            append_target(Ptr<BSSimpleArray>, Ptr<CombatTarget>) -> u32
        ),
        entry!(0x0098_ef10, remove_targets(Ptr<BSSimpleArray>, u32, u32)),
        entry!(0x0098_f040, resize_members(Ptr<BSSimpleArray>, u32, u8)),
        entry!(
            0x0098_f180,
            append_member(Ptr<BSSimpleArray>, Ptr<CombatMember>) -> u32
        ),
        entry!(0x0098_f1f0, remove_members(Ptr<BSSimpleArray>, u32, u32)),
        entry!(
            0x0098_f2f0,
            resize_search_locations(Ptr<BSSimpleArray>, u32, u8)
        ),
        entry!(
            0x0098_f430,
            remove_search_locations(Ptr<BSSimpleArray>, u32, u32)
        ),
        entry!(
            0x0098_f580,
            copy_target_array(Ptr<BSSimpleArray>, Ptr<BSSimpleArray>)
        ),
        entry!(0x0098_f7b0, reserve_target_slot(Ptr<BSSimpleArray>) -> u32),
        entry!(
            0x0098_fab0,
            initialize_targets(Ptr<BSSimpleArray>, u32, u32)
        ),
        entry!(
            0x0098_fbe0,
            initialize_members(Ptr<BSSimpleArray>, u32, u32)
        ),
        entry!(
            0x0098_fd10,
            initialize_search_locations(Ptr<BSSimpleArray>, u32, u32)
        ),
    ]
}
