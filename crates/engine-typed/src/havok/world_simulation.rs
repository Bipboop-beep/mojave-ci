//! Island maintenance, event partitioning and continuous simulation.
use super::components::{component_add_word as add_word, component_allocator as heap_allocator};
use engine_core::prelude::*;
use engine_core::time_stamp::time_stamp_low;
use engine_core::x87::x87_step;
layout! {

    pub struct HkpContinuousSimulation: 0x50 {

        0x00 vtable: u32,

        0x0c world: Ptr,

        0x10 byte_10: u8,

        0x14 float_14: f32,

        0x18 float_18: f32,

        0x1c float_1c: f32,

        0x20 float_20: f32,

        0x28 word_28: u32,

        0x30 event_data: u32,

        0x34 event_count: i32,

        0x38 event_capacity: u32,

        0x48 toi_resource_manager: Ptr,

        0x4c processed_toi_count: i32,
    }
}
const ABORT_FLAG: u32 = 0x0126_9200;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ADD_REFERENCES: u32 = 0x00c9_0670;
const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
const COLLISION_INPUT_STEP_INFO: u32 = 0x50;
const COMPARE_CONSTRAINTS: u32 = 0x00d0_bc80;
const COMPARE_ENTITIES: u32 = 0x00d0_bc60;
const TOI_SOLVER_FIRST_FACTOR: u32 = 0x0101_6248;
const TOI_SOLVER_SECOND_FACTOR: u32 = 0x0104_f498;
const CONSTRAINT_RECORD_BYTES: u32 = 0x30;
const CONTINUOUS_ADD_REFERENCE: u32 = 0x00c9_0510;
const CONTINUOUS_ENTITY_COLLIDABLE: u32 = 0x10;
const CONTINUOUS_ENTITY_MOTION_STATE: u32 = 0xf0;
const CONTINUOUS_ENTITY_MOTION_TYPE: u32 = 0xe8;
const CONTINUOUS_ENTITY_WORLD: u32 = 8;
const CONTINUOUS_ISLAND_ENTITY_COUNT: u32 = 0x4c;
const CONTINUOUS_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const CONTINUOUS_WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const CONTINUOUS_WORLD_BROAD_PHASE: u32 = 0x58;
const CONTINUOUS_WORLD_COLLISION_FILTER: u32 = 0x7c;
const CONTINUOUS_WORLD_COLLISION_INPUT: u32 = 0x78;
const CONTINUOUS_WORLD_SIMULATION: u32 = 8;
const DIRTY_ISLAND_LESS: u32 = 0x00cb_3f90;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const ENTITY_ACTIONS: u32 = 0x208;
const ENTITY_ACTIONS_SIZE: u32 = 0x20c;
const ENTITY_ANGULAR_VELOCITY: u32 = 0x1c0;
const ENTITY_BYTE_2A: u32 = 0x2a;
const ENTITY_CENTER_OF_MASS_0: u32 = 0x130;
const ENTITY_CENTER_OF_MASS_1: u32 = 0x140;
const ENTITY_COLLIDABLE: u32 = 0x10;
const ENTITY_DELTA_ANGLE: u32 = 0x180;
const ENTITY_INDEX_IN_ISLAND: u32 = 0xa8;
const ENTITY_INV_DELTA_TIME: u32 = 0x14c;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_LINEAR_VELOCITY: u32 = 0x1b0;
const ENTITY_MASTERS: u32 = 0xac;
const ENTITY_MASTERS_COUNT: u32 = 0xb0;
const ENTITY_MASTER_CONSTRAINTS: u32 = 0xac;
const ENTITY_MASTER_CONSTRAINT_COUNT: u32 = 0xb0;
const ENTITY_MASTER_COUNT: u32 = 0xb0;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_MOTION_STATE: u32 = 0xf0;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_QUALITY_TYPE: u32 = 0x2a;
const ENTITY_RANK_WORD_FIRST: u32 = 0xea;
const ENTITY_RANK_WORD_SECOND: u32 = 0xec;
const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
const ENTITY_SLAVE_CONSTRAINTS: u32 = 0xb4;
const ENTITY_SLAVE_CONSTRAINT_COUNT: u32 = 0xb8;
const ENTITY_SOLVER_DATA: u32 = 0xa4;
const ENTITY_STORAGE_INDEX: u32 = 0xa8;
const ENTITY_SWEPT_TRANSFORM: u32 = 0x130;
const ENTITY_TAG_BYTE_E9: u32 = 0xe9;
const ENTITY_UID: u32 = 0xd4;
const ENTITY_UNIQUE_ID: u32 = 0xd4;
const ENTITY_WORLD: u32 = 0x08;
const ENTRIES_DETERMINISTIC_UNCHECKED: u32 = 0x00d0_81d0;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
const ERROR_OBJECT: u32 = 0x0126_8360;
const ERROR_SOURCE_NAME: u32 = 0x010c_d4a8;
const EVENT_CONTACT_MANAGER: u32 = 0x14;
const EVENT_CONTACT_POINT: u32 = 0x50;
const EVENT_ENTITY_A: u32 = 0xc;
const EVENT_ENTITY_B: u32 = 0x10;
const EVENT_PROPERTIES: u32 = 0x18;
const EVENT_QUALITY_BYTE: u32 = 8;
const EVENT_SEPARATING_VELOCITY: u32 = 4;
const EVENT_TIME: u32 = 0;
const INSTANCE_DATA: u32 = 0xc;
const INSTANCE_INTERNAL: u32 = 0x30;
const INSTANCE_PRIORITY: u32 = 0x1c;
const INTERNAL_ENTITY_A: u32 = 4;
const INTERNAL_ENTITY_B: u32 = 8;
const ISLAND_AGENT_TRACK: u32 = 0x58;
const ISLAND_ARRAY_38: u32 = 0x38;
const ISLAND_BYTES_USED: u32 = 0x58;
const ISLAND_BYTE_24: u32 = 0x24;
const ISLAND_BYTE_INDEX: u32 = 0x24;
const ISLAND_CONSTRAINT_COUNT: u32 = 0x1c;
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const ISLAND_ENTITIES: u32 = 0x48;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_ENTITY_DATA: u32 = 0x48;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_FLAGS_26: u32 = 0x26;
const ISLAND_INDEX: u32 = 0x20;
const ISLAND_SECTORS: u32 = 0x5c;
const ISLAND_SECTOR_COUNT: u32 = 0x60;
const ISLAND_TIME: u32 = 0x44;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const MOTION_BYTES: u32 = 0x120;
const MOTION_COPY_VTABLE: u32 = 0x010c_6c64;
const MOTION_DEACTIVATION_ARGUMENT: u32 = 0x0126_7e30;
const MOTION_FIXED: u32 = 5;
const MOTION_FLOAT_TABLE: u32 = 0x010c_7948;
const MOTION_KEYFRAMED: u32 = 4;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
const OUTPUT_CONTACT_POINT: u32 = 0x3010;
const OUTPUT_EXTRA: u32 = 0x3080;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_SEPARATING_VELOCITY: u32 = 0x3034;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_LT: u32 = 0x0107_6f38;
const PROFILE_LT_BROAD_PHASE: u32 = 0x010c_c624;
const PROFILE_LT_TOI: u32 = 0x010c_d540;
const PROFILE_SLOT: u32 = 0x0126_835c;
const PROFILE_ST_3AXIS_SWEEP: u32 = 0x010c_c5fc;
const PROFILE_ST_ADD_AGENTS: u32 = 0x010c_c5d8;
const PROFILE_ST_COLLIDE: u32 = 0x010c_d514;
const PROFILE_ST_GATHER_AABBS: u32 = 0x010c_d3e8;
const PROFILE_ST_PENDING_OPERATIONS: u32 = 0x010c_d520;
const PROFILE_ST_REMOVE_AGENTS: u32 = 0x010c_c5e4;
const PROFILE_ST_REMOVE_DUP: u32 = 0x010c_c5f0;
const PROFILE_ST_SOLVE_TOI: u32 = 0x010c_d534;
const PROFILE_TT_COLLIDE: u32 = 0x010c_c64c;
const PROFILE_TT_ISLAND_POST_COLLIDE_CB: u32 = 0x010c_c634;
const PROFILE_TT_NARROW_PHASE: u32 = 0x010c_c54c;
const PROFILE_TT_NARROW_PHASE_TOI: u32 = 0x010c_d440;
const PROFILE_TT_RECOLLIDE_PSI: u32 = 0x010c_cd50;
const PROFILE_TT_SIMPLE_TOI: u32 = 0x010c_d4e4;
const PROFILE_TT_WAIT_FOR_EXPORT: u32 = 0x010c_d3d8;
const REMOVE_REFERENCES: u32 = 0x00c9_0740;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SIMULATION_VTABLE: u32 = 0x010c_d45c;
const SIM_ENTITIES_MAP: u32 = 0x3c;
const SIM_EVENT_ARRAY: u32 = 0x30;
const SOLVER_ACCUMULATORS_FIT: u32 = 0x00d8_8310;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TOI_EVENT_SIZE: u32 = 0x70;
const TOI_QUEUE_FULL_TEXT: u32 = 0x010c_cc70;
const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
const TOI_TIME_SENTINEL: u32 = 0x0104_e138;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_BLOCK_EXECUTING_PENDING_OPERATIONS: u32 = 0x9c;
const WORLD_BLOCK_PENDING: u32 = 0x9c;
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_BROAD_PHASE_DISPATCHER: u32 = 0x64;
const WORLD_BROAD_PHASE_QUERY_SIZE: u32 = 0x338;
const WORLD_BROAD_PHASE_UPDATE_SIZE: u32 = 0x33c;
const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
const WORLD_COLLISION_INPUT: u32 = 0x78;
const WORLD_CONSTRAINT_LISTENERS_SIZE: u32 = 0x144;
const WORLD_CRITICAL_ALLOWED: u32 = 0x9d;
const WORLD_CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const WORLD_CRITICAL_SECTION: u32 = 0xc0;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
const WORLD_DISPATCHER: u32 = 0x64;
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
const WORLD_INTEGER_2F4: u32 = 0x2f4;
const WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT: u32 = 0x198;
const WORLD_LOCK_COUNT: u32 = 0x94;
const WORLD_MIN_ISLAND_SIZE: u32 = 0xb4;
const WORLD_PENDING_BODY_OPERATIONS: u32 = 0x90;
const WORLD_PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const WORLD_PENDING_OPERATIONS: u32 = 0x8c;
const WORLD_PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const WORLD_PENDING_OPERATION_QUEUE_COUNT: u32 = 0xa4;
const WORLD_PENDING_QUEUE_COUNT: u32 = 0xa4;
const WORLD_RANKING_ENABLED: u32 = 0xd5;
const WORLD_RANK_BYTE_FIRST: u32 = 0x305;
const WORLD_RANK_BYTE_SECOND: u32 = 0x306;
const WORLD_ROTATE_NORMAL: u32 = 0xdc;
const WORLD_SCALED_2EC: u32 = 0x2ec;
const WORLD_SCALED_2F0: u32 = 0x2f0;
const WORLD_SIMULATION: u32 = 0x08;
const WORLD_SIZE_OF_TOI_EVENT_QUEUE: u32 = 0x334;
const WORLD_STEP_INFO: u32 = 0x1d0;
const WORLD_STEP_TIME: u32 = 0x1d0;
const WORLD_TAG_BYTE_307: u32 = 0x307;
const WORLD_VALUE_300: u32 = 0x300;
const WORLD_VIOLATED_CONSTRAINT_ARRAY: u32 = 0x1b8;
const WORLD_WANT_ISLANDS: u32 = 0xc8;

fn array_free_storage(e: &mut Engine, array: u32, element_bytes: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn broad_phase_lock(e: &mut Engine, broad_phase: u32) {
    if e.mem.u32(broad_phase + 0x10) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_7050,
            crate::havok::lifecycle::hkp_broad_phase_lock_implementation(
                e,
                crate::word_as(broad_phase)
            )
        );
    }
}

fn broad_phase_unlock(e: &mut Engine, broad_phase: u32) {
    if e.mem.u32(broad_phase + 0x10) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_7060,
            crate::havok::lifecycle::hkp_broad_phase_unlock_implementation(
                e,
                crate::word_as(broad_phase)
            )
        );
    }
}

fn collision_filter_interface(e: &Engine, world: u32) -> u32 {
    let filter = e.mem.u32(world + WORLD_COLLISION_FILTER);
    if filter != 0 {
        filter + 8
    } else {
        0
    }
}

pub(super) fn continuous_push_word(e: &mut Engine, array: u32, value: u32) {
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(e.mem.u32(array) + 4 * size, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn entity_rank(e: &Engine, world: u32, entity: u32) -> i32 {
    let mut second = i32::from(e.mem.u16(entity + ENTITY_RANK_WORD_SECOND));
    if i32::from(e.mem.u8(world + WORLD_RANK_BYTE_SECOND)) == second >> 14 {
        second >>= 7;
    }
    let mut first = i32::from(e.mem.u16(entity + ENTITY_RANK_WORD_FIRST));
    if i32::from(e.mem.u8(world + WORLD_RANK_BYTE_FIRST)) == first >> 14 {
        first >>= 7;
    }
    (second & 0x7f).max(first & 0x7f)
}

fn gather_aabbs(e: &mut Engine, entities: u32, count: i32, world: u32, aabbs: u32, handles: u32) {
    e.with_stack(4, |e, slot| {
        for i in 0..count {
            let body = e.mem.u32(entities + 4 * i as u32);
            e.mem.set_u32(handles + 4 * i as u32, body + 0x24);
            let bounds = body + 0x30;
            if e.mem.u32(bounds) > e.mem.u32(bounds + 0x10) {
                e.mem.set_u32(slot.addr(), body);
                let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_a330, crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(e,crate::word_as(input),crate::word_as(slot.addr()),crate::word_as(1u32)));
            }
            let shift = u32::from(e.mem.u8(bounds + 0xf)) & 31;
            let out = aabbs + 0x20 * i as u32;
            for axis in 0..3u32 {
                let low = e.mem.u32(bounds + 4 * axis);
                let low_offset = u32::from(e.mem.u8(bounds + 0xc + axis)) << shift;
                e.mem.set_u32(out + 4 * axis, low.wrapping_sub(low_offset));
                let high = e.mem.u32(bounds + 0x10 + 4 * axis);
                let high_offset = u32::from(e.mem.u8(bounds + 0x1c + axis)) << shift;
                e.mem
                    .set_u32(out + 0x10 + 4 * axis, high.wrapping_add(high_offset));
            }
        }
    });
}

fn heap_free(e: &mut Engine, pointer: u32, bytes: u32) {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 0x10, &args![pointer, bytes]);
}

fn inplace_array_init(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, array + 12);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0010);
}

fn invalidate_bodies_and_clear(e: &mut Engine, bodies: u32, input: u32) {
    let mut k = 0;
    while e.mem.i32(bodies + 4) > k {
        let body = e.mem.u32(e.mem.u32(bodies) + 4 * k as u32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0ea0, crate::havok::world_utilities::hkpworldagentutil_sdk::hkp_world_agent_util_invalidate_tim(e,crate::word_as(body),crate::word_as(input)));
        k += 1;
    }
    e.mem.set_u32(bodies + 4, 0);
}

fn is_fixed_or_keyframed(e: &Engine, body: u32) -> bool {
    let kind = e.mem.u8(body + CONTINUOUS_ENTITY_MOTION_TYPE);
    kind == 5 || kind == 4
}

fn map_first_used(e: &Engine, map: u32) -> i32 {
    map_scan(e, map, 0)
}

fn map_next_used(e: &Engine, map: u32, slot: i32) -> i32 {
    map_scan(e, map, slot + 1)
}

fn map_scan(e: &Engine, map: u32, from: i32) -> i32 {
    let hash_mask = e.mem.i32(map + 8);
    let mut slot = from;
    while slot <= hash_mask && e.mem.u32(e.mem.u32(map) + 8 * slot as u32) == 0xffff_ffff {
        slot += 1;
    }
    slot
}

fn mark_island_dirty(e: &mut Engine, world: u32, island: u32) {
    if e.mem.u16(island + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST {
        let dirty_count = e.mem.u16(world + WORLD_DIRTY_ISLANDS + 4);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, dirty_count);
        push_word(e, world + WORLD_DIRTY_ISLANDS, island);
    }
}

fn notify_event_island(e: &mut Engine, event: u32) {
    let first = e.mem.u32(event + EVENT_ENTITY_A);
    let island = if e.mem.u8(first + CONTINUOUS_ENTITY_MOTION_TYPE) == 5 {
        e.mem
            .u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_SIMULATION_ISLAND)
    } else {
        e.mem.u32(first + ENTITY_SIMULATION_ISLAND)
    };
    let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
    e.vcall(manager, 0x20, &args![island, event + EVENT_PROPERTIES]);
}

fn profile_record(e: &mut Engine, label: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}

fn profile_record_pair(e: &mut Engine, label: u32, second: u32) {
    let stream = profile_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

fn profile_stream(e: &mut Engine) -> u32 {
    let slot = e.global::<u32>(PROFILE_SLOT);
    e.call(TLS_GET_VALUE, &args![slot]).u32()
}

fn push_pair_grow(e: &mut Engine, array: u32, first: u32, second: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let element = e.mem.u32(array) + 8 * size;
    e.mem.set_u32(element, first);
    e.mem.set_u32(element + 4, second);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

pub(super) fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn push_word_grow(e: &mut Engine, array: u32, value: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    continuous_push_word(e, array, value);
}

fn read_vec4(e: &Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}

fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn release_critical_lock(e: &mut Engine, world: u32) {
    if add_word(e, world + WORLD_LOCK_COUNT, u32::MAX) == 0
        && e.mem.u8(world + WORLD_BLOCK_PENDING) == 0
    {
        run_pending_operations(e, world);
    }
}

fn release_solve_arrays(
    e: &mut Engine,
    manager_bodies: u32,
    solve_bodies: u32,
    records: u32,
    saved_top_slot: u32,
) {
    release_array(e, manager_bodies, 4);
    let saved = e.mem.u32(saved_top_slot);
    if saved == e.mem.u32(solve_bodies) {
        e.mem.set_u32(solve_bodies + 4, 0);
    }
    stack_release(e, saved);
    release_array(e, solve_bodies, 4);
    release_array(e, records, 12);
}

fn remove_event_at(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, index: i32) {
    let size = e.get(this, HkpContinuousSimulation::event_count) - 1;
    e.set(this, HkpContinuousSimulation::event_count, size);
    if size != index {
        let data = e.get(this, HkpContinuousSimulation::event_data);
        let last = e
            .mem
            .bytes(data + size as u32 * TOI_EVENT_SIZE, TOI_EVENT_SIZE);
        e.mem.write(data + index as u32 * TOI_EVENT_SIZE, &last);
    }
}

fn reserve_for_count(e: &mut Engine, array: u32, count: i32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(4u32)
            )
        );
    }
}

fn run_pending_operations(e: &mut Engine, world: u32) {
    if e.mem.u32(world + WORLD_PENDING_OPERATIONS) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, crate::word_as(world))
        );
    }
    if e.mem.u32(world + WORLD_PENDING_QUEUE_COUNT) == 1
        && e.mem.u32(world + WORLD_PENDING_BODY_OPERATIONS) != 0
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, crate::word_as(world))
        );
    }
}

fn scratch_array_create(e: &mut Engine, array: u32, world: u32) {
    let capacity = e.mem.u32(world + WORLD_BROAD_PHASE_QUERY_SIZE);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let saved = e.mem.u32(router);
    let bytes = capacity.wrapping_mul(8).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, bytes.wrapping_add(saved));
    e.mem.set_u32(array, saved);
    e.mem.set_u32(array + 8, capacity | 0x8000_0000);
    e.mem.set_u32(array + 0xc, saved);
}

fn scratch_array_destroy(e: &mut Engine, array: u32) {
    let saved = e.mem.u32(array + 0xc);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, saved);
    array_free_storage(e, array, 8);
}

fn set_body_state(e: &mut Engine, flags: u32, body: u32, state: u8) {
    let index = e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
    let table = e.mem.u32(flags);
    e.mem.set_u8(index.wrapping_add(table), state);
}

fn sort_compare(e: &mut Engine, compare: u32, slot: u32, a: u32, b: u32) -> bool {
    let result = e.call(compare, &args![slot, a, b]).u32();
    e.mem.u8(result) != 0
}

fn squeeze_null_entries(e: &mut Engine, list: u32) {
    let size = e.mem.u32(list + 4) as i32;
    let mut write: i32 = -1;
    let mut read: i32 = 0;
    if size > 0 {
        let mut at = e.mem.u32(list);
        while read < size {
            if e.mem.u32(at) == 0 {
                write = read;
                read += 1;
                break;
            }
            read += 1;
            at = at.wrapping_add(4);
        }
    }
    if read < size {
        loop {
            let data = e.mem.u32(list);
            let value = e.mem.u32(data.wrapping_add((read as u32).wrapping_mul(4)));
            if value != 0 {
                e.mem
                    .set_u32(data.wrapping_add((write as u32).wrapping_mul(4)), value);
                write = write.wrapping_add(1);
            }
            read += 1;
            if read >= e.mem.u32(list + 4) as i32 {
                break;
            }
        }
    }
    if write != -1 {
        reserve_for_count(e, list, write);
        e.mem.set_u32(list + 4, write as u32);
    }
}

fn stack_alloc(e: &mut Engine, bytes: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        top.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    top
}

fn stack_release(e: &mut Engine, top: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, top);
}

fn swap_records(e: &mut Engine, first: u32, second: u32) {
    let a = [e.mem.u32(first), e.mem.u32(first + 4), e.mem.u32(first + 8)];
    let b = [
        e.mem.u32(second),
        e.mem.u32(second + 4),
        e.mem.u32(second + 8),
    ];
    for (i, word) in (0u32..).zip(&b) {
        e.mem.set_u32(first + 4 * i, *word);
    }
    for (i, word) in (0u32..).zip(&a) {
        e.mem.set_u32(second + 4 * i, *word);
    }
}

fn take_record_to_front(e: &mut Engine, records: u32, counter: u32, record: u32) {
    let slot = e.mem.u32(counter);
    e.mem.set_u32(counter, slot.wrapping_add(1));
    let target = e.mem.u32(records) + 12u32.wrapping_mul(slot);
    swap_records(e, record, target);
}

fn time_was_set(e: &Engine, output: u32) -> bool {
    f64::from(e.mem.f32(output + OUTPUT_TOI_TIME)) != e.mem.f64(TOI_TIME_SENTINEL)
}

#[allow(clippy::too_many_arguments)]
fn toi_visit_constraint(
    e: &mut Engine,
    internal: u32,
    body: u32,
    min_priority: i32,
    time: f32,
    flags: u32,
    new_bodies: u32,
    constraints: u32,
) {
    let instance = e.mem.u32(internal);
    let priority = i32::from(e.mem.u8(instance + INSTANCE_PRIORITY));
    if min_priority > priority {
        return;
    }
    let other =
        e.mem.u32(internal + INTERNAL_ENTITY_B) ^ e.mem.u32(internal + INTERNAL_ENTITY_A) ^ body;
    if e.mem.u8(other + CONTINUOUS_ENTITY_MOTION_TYPE) == 5 {
        push_word_grow(e, constraints, instance);
        return;
    }
    let state_address = |e: &Engine| {
        e.mem
            .u32(flags)
            .wrapping_add(u32::from(e.mem.u16(other + ENTITY_STORAGE_INDEX)))
    };
    if e.mem.u8(state_address(e)) == 0x10 {
        return;
    }
    push_word_grow(e, constraints, instance);
    if e.mem.u8(state_address(e)) >= 2 {
        return;
    }
    push_word_grow(e, new_bodies, other);
    let address = state_address(e);
    if e.mem.u8(address) == 0 {
        e.mem.set_u8(address, 1);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1510, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_lerp2(e,crate::word_as(other + ENTITY_SWEPT_TRANSFORM),crate::word_as(x87_quiet(time)),crate::word_as(other + CONTINUOUS_ENTITY_MOTION_STATE)));
    }
    let address = state_address(e);
    e.mem.set_u8(address, 2);
}

fn union_find_entry(e: &Engine, union_find: u32, index: u32) -> u32 {
    let inner = e.mem.u32(union_find);
    let data = e.mem.u32(inner);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}

fn update_entity_bp_in_frame(e: &mut Engine, world_addr: u32, entity_addr: u32, frame: u32) {
    e.mem.set_u32(frame + 0x68, world_addr);
    e.mem.set_u32(frame + 0x6c, entity_addr);
    if e.mem.u32(world_addr + WORLD_LOCK_COUNT) != 0 {
        let record = frame + 0x18;
        e.mem.set_u8(record, 3);
        e.mem.set_u32(record + 4, entity_addr);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1160,
            crate::havok::hkpworld_c::enqueue_operation(
                e,
                crate::word_as(world_addr),
                crate::word_as(record)
            )
        );
        return;
    }
    e.mem.set_u32(world_addr + WORLD_LOCK_COUNT, 1);
    let collidable = entity_addr + ENTITY_COLLIDABLE;
    if e.mem.u32(collidable) != 0 {
        let added = frame + 0x30;
        let removed = frame + 0x20;
        let handle_slot = frame + 0x18;
        let entity_slot = frame + 0x6c;
        let aabb = frame + 0x40;
        scratch_array_create(e, added, world_addr);
        scratch_array_create(e, removed, world_addr);
        if e.mem.u32(entity_addr + 0x30) > e.mem.u32(entity_addr + 0x40) {
            let input = e.mem.u32(world_addr + WORLD_COLLISION_INPUT);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_a330, crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(e,crate::word_as(input),crate::word_as(entity_slot),crate::word_as(1u32)));
        }
        let shift = e.mem.u8(entity_addr + 0x3f) as u32;
        for lane in 0..3u32 {
            let low = e.mem.u32(entity_addr + 0x30 + lane * 4);
            let low_extent = (e.mem.u8(entity_addr + 0x3c + lane) as u32).wrapping_shl(shift);
            e.mem.set_u32(aabb + lane * 4, low.wrapping_sub(low_extent));
            let high = e.mem.u32(entity_addr + 0x40 + lane * 4);
            let high_extent = (e.mem.u8(entity_addr + 0x4c + lane) as u32).wrapping_shl(shift);
            e.mem
                .set_u32(aabb + 0x10 + lane * 4, high_extent.wrapping_add(high));
        }
        e.mem.set_u32(handle_slot, collidable + 0x14);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(
            broad_phase,
            0x2c,
            &args![handle_slot, aabb, 1u32, added, removed],
        );
        let total = e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4));
        if total > 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_7130, crate::havok::transform_and_triangle::hkptypedbroadphasedispatcher_dispatch::hkp_typed_broad_phase_dispatcher_remove_duplicates(e,crate::word_as(added),crate::word_as(removed)));
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let removed_data = e.mem.u32(removed);
            let removed_size = e.mem.u32(removed + 4);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_70f0,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_remove_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(removed_data),
                    crate::word_as(removed_size)
                )
            );
            let filter = collision_filter_interface(e, world_addr);
            let added_data = e.mem.u32(added);
            let added_size = e.mem.u32(added + 4);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_7080,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_add_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(added_data),
                    crate::word_as(added_size),
                    crate::word_as(filter)
                )
            );
        }
        scratch_array_destroy(e, removed);
        scratch_array_destroy(e, added);
    }
    release_critical_lock(e, world_addr);
}

fn with_aligned_stack<R>(e: &mut Engine, size: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(size + 0x10, |e, raw| f(e, (raw.addr() + 0xf) & !0xf))
}

pub(super) fn word_at(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(4))
}

fn world_lock(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT);
    e.mem.set_u32(
        world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT,
        count.wrapping_add(1),
    );
}

fn world_unlock(e: &mut Engine, world: u32) {
    let count = e
        .mem
        .u32(world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT)
        .wrapping_sub(1);
    e.mem
        .set_u32(world + WORLD_CRITICAL_OPERATIONS_LOCK_COUNT, count);
    if count == 0 && e.mem.u8(world + WORLD_BLOCK_EXECUTING_PENDING_OPERATIONS) == 0 {
        if e.mem.u32(world + WORLD_PENDING_OPERATIONS_COUNT) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1120,
                crate::havok::hkpworld_c::flush_pending_operations(e, crate::word_as(world))
            );
        }
        if e.mem.u32(world + WORLD_PENDING_OPERATION_QUEUE_COUNT) == 1
            && e.mem.u32(world + WORLD_PENDING_BODY_OPERATIONS_COUNT) != 0
        {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1140,
                crate::havok::hkpworld_c::flush_body_operations(e, crate::word_as(world))
            );
        }
    }
}

fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (i, lane) in (0u32..).zip(&value) {
        e.mem.set_f32(address + 4 * i, *lane);
    }
}

// Typed from 00cb3d10
pub fn find_small_sparse_active_island(
    e: &mut Engine,
    world: Ptr,
    array: Ptr,
    extra: i32,
    skip: Ptr,
) -> Ptr {
    let world_addr = world.addr();
    let minimum = e.mem.i32(world_addr + WORLD_MIN_ISLAND_SIZE);
    if extra >= minimum || e.mem.u8(world_addr + WORLD_WANT_ISLANDS) == 0 {
        return Ptr::new(0);
    }
    let size = e.mem.i32(array.addr() + 4);
    let below_window = size.wrapping_sub(0x14);
    let lowest = if below_window < 0 { 0 } else { below_window };
    let data = e.mem.u32(array.addr());
    let mut index = size.wrapping_sub(1);
    while index >= lowest {
        let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if island != skip.addr() {
            let entities = e.mem.i32(island + ISLAND_ENTITY_COUNT);
            let constraints = e.mem.i32(island + ISLAND_CONSTRAINT_COUNT);
            let island_size = if entities > constraints {
                entities
            } else {
                constraints
            };
            if e.mem.u8(island + ISLAND_FLAGS_26) & 0xc != 0
                && island_size.wrapping_add(extra) < minimum
            {
                let flags = e.mem.u8(island + ISLAND_FLAGS_25);
                e.mem.set_u8(island + ISLAND_FLAGS_25, (flags & 0xf7) | 4);
                return Ptr::new(island);
            }
        }
        index -= 1;
    }
    Ptr::new(0)
}

// Typed from 00cb3dd0
pub fn remove_constraint_immediately(e: &mut Engine, world: Ptr, constraint: Ptr, notify: u32) {
    let world_addr = world.addr();
    let constraint_addr = constraint.addr();
    let owner = e.mem.u32(constraint_addr + 8);
    let flags = e.mem.u8(owner + ISLAND_FLAGS_25);
    e.mem.set_u8(owner + ISLAND_FLAGS_25, (flags & 0xfd) | 1);
    let locked = e.mem.u32(world_addr + WORLD_LOCK_COUNT) != 0;
    if !locked {
        e.mem.set_u32(world_addr + WORLD_LOCK_COUNT, 1);
    }
    if notify != 0 && e.mem.u32(world_addr + WORLD_CONSTRAINT_LISTENERS_SIZE) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d00a00,
            crate::havok::listeners::world_constraint_removed(
                e,
                crate::word_as(world_addr),
                crate::word_as(constraint_addr)
            )
        );
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7820, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_constraint(e,crate::word_as(constraint_addr)));
    if !locked {
        release_critical_lock(e, world_addr);
    }
}

// Typed from 00cb4000
pub fn remove_island_slot(e: &mut Engine, world: Ptr, island: Ptr) {
    let world_addr = world.addr();
    let island_addr = island.addr();
    let list = if e.mem.u8(island_addr + ISLAND_FLAGS_26) & 3 != 0 {
        world_addr + WORLD_ACTIVE_ISLANDS
    } else {
        world_addr + WORLD_INACTIVE_ISLANDS
    };
    let slot = e.mem.u16(island_addr + ISLAND_INDEX) as u32;
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + 4);
    let last = e
        .mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
    e.mem.set_u32(data.wrapping_add(slot * 4), last);
    let index = e.mem.u16(island_addr + ISLAND_INDEX);
    let data = e.mem.u32(list);
    let moved = e.mem.u32(data.wrapping_add(index as u32 * 4));
    e.mem.set_u16(moved + ISLAND_INDEX, index);
    add_word(e, list + 4, u32::MAX);
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_3fd0,
        crate::havok::entity_simulation::hkp_world_operation_util_remove_island_from_dirty_list(
            e, world, island
        ); inline
    );
}

// Typed from 00cb4230
#[allow(clippy::cast_possible_truncation)]
pub fn replace_motion_object(
    e: &mut Engine,
    entity: Ptr,
    new_type: u32,
    new_is_dynamic: u32,
    old_is_dynamic: u32,
    world: Ptr,
) {
    let entity_addr = entity.addr();
    let world_addr = world.addr();
    let motion = entity_addr + ENTITY_MOTION;
    let new_is_dynamic = new_is_dynamic & 0xff != 0;
    let old_is_dynamic = old_is_dynamic & 0xff != 0;

    with_aligned_stack(e, 0x170, |e, frame| {
        let copy = frame + 0x20;
        let mut copied = false;
        if !new_is_dynamic {
            e.mem.set_u32(copy, MOTION_COPY_VTABLE);
            e.mem.set_u32(copy + 0x118, 0);
            let bytes = e.mem.bytes(motion, MOTION_BYTES);
            e.mem.write(copy, &bytes);
            copied = true;
            let new_motion;
            if new_type == MOTION_FIXED {
                new_motion = if motion != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00d1_e160,
                        crate::havok::lifecycle::hkp_fixed_rigid_motion_construct(
                            e,
                            crate::word_as(motion),
                            crate::word_as(entity_addr + 0x120),
                            crate::word_as(entity_addr + 0x160)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_6660,
                    crate::havok::world_shapes::hk_motion_state_assign(
                        e,
                        crate::word_as(new_motion + 0x10),
                        crate::word_as(copy + 0x10)
                    )
                );
                let flag = e.mem.u8(copy + 9);
                e.mem.set_u8(new_motion + 9, flag);
                let rate = e.mem.f32(copy + 0x6c);
                if rate != 0.0 {
                    let time = if world_addr != 0 {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00c9_1020,
                            crate::havok::hkpworld_a::current_time(e, crate::word_as(world_addr))
                        )
                    } else {
                        let start = e.mem.f32(copy + 0x5c);
                        (x87_step(1.0f64) / rate as f64 + start as f64).single()
                    };
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1d50, crate::havok::strings_and_transforms::hkswepttransformutil_motion_freeze::hk_swept_transform_util_freeze_motion_state(e,crate::word_as(time.to_bits()),crate::word_as(new_motion + 0x10)));
                }
            } else {
                new_motion = if motion != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_dfa0, crate::havok::linear_casting::hkpkeyframedrigidmotion_sdk::hkp_keyframed_rigid_motion_construct(e,crate::word_as(motion),crate::word_as(entity_addr + 0x120),crate::word_as(entity_addr + 0x160)); registers motion, entity_addr + 0x120, entity_addr + 0x160)
                    .u32()
                } else {
                    0
                };
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6610, crate::havok::world_shapes::hkp_motion_get_motion_state_and_velocities_and_deactivation_type(e, crate::word_as(copy), crate::word_as(new_motion)));
            }
            if old_is_dynamic {
                let router = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_5750,
                    crate::havok::agents::memory_router(e)
                );
                let allocator = e.mem.u32(router + 0x10);
                let block = e.vcall(allocator, 4, &args![MOTION_BYTES]).u32();

                e.mem
                    .set_u16(block + 4, u16::try_from(MOTION_BYTES).unwrap());
                e.mem.set_u32(block + 0x118, 0);
                e.mem.set_u32(block, MOTION_COPY_VTABLE);
                let bytes = e.mem.bytes(copy, MOTION_BYTES);
                e.mem.write(block, &bytes);
                e.mem
                    .set_u16(block + 4, u16::try_from(MOTION_BYTES).unwrap());
                e.mem.set_u16(block + 6, 1);
                e.mem.set_u32(new_motion + 0x118, block);
                let byte_2a = e.mem.i8(entity_addr + ENTITY_BYTE_2A);
                e.mem.set_i16(new_motion + 0x11c, byte_2a as i16);
                let shape = e.mem.u32(entity_addr + ENTITY_COLLIDABLE);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9c040,
                    crate::havok::entity_simulation::hkp_entity_set_cached_shape_data(
                        e,
                        crate::word_as(entity_addr),
                        crate::word_as(world_addr),
                        crate::word_as(shape)
                    )
                );
            } else {
                let saved = e.mem.u32(copy + 0x118);
                e.vcall(new_motion, 0x6c, &args![saved]);
                let word = e.mem.u16(copy + 0x11c);
                e.mem.set_u16(new_motion + 0x11c, word);
            }
            e.mem.set_u32(entity_addr + 0xa4, 0);
            e.mem.set_u8(
                entity_addr + ENTITY_BYTE_2A,
                (new_type != MOTION_FIXED) as u8,
            );
        } else {
            if !old_is_dynamic {
                let saved = e.mem.u32(entity_addr + 0x1f8);
                e.vcall(motion, 0x64, &args![saved]);
                e.mem.set_u16(saved + 0xa, 0);
                e.mem.set_u16(saved + 0xc, 0);
                let byte = e.mem.u8(motion + 0x11c);
                e.mem.set_u8(entity_addr + ENTITY_BYTE_2A, byte);
                let bytes = e.mem.bytes(saved, MOTION_BYTES);
                e.mem.write(motion, &bytes);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1280,
                    crate::dispatch::forward::hk_string_mem_set(
                        e,
                        crate::word_as(entity_addr + 0x200),
                        crate::word_as(0u32),
                        0u32
                    )
                );
                e.call(REMOVE_REFERENCE, &args![saved]);
                let shape = e.mem.u32(entity_addr + ENTITY_COLLIDABLE);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9c040,
                    crate::havok::entity_simulation::hkp_entity_set_cached_shape_data(
                        e,
                        crate::word_as(entity_addr),
                        crate::word_as(world_addr),
                        crate::word_as(shape)
                    )
                );
            }
            let old_type = e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32;
            if old_type != new_type && new_type != 1 {
                e.mem.set_u32(copy, MOTION_COPY_VTABLE);
                e.mem.set_u32(copy + 0x118, 0);
                let bytes = e.mem.bytes(motion, MOTION_BYTES);
                e.mem.write(copy, &bytes);
                copied = true;
                e.vcall(motion, 0x14, &args![copy + 0x120]);
                let second = e.mem.u8(copy + 0xbd) as u32;
                let first = e.mem.u8(copy + 0xbc) as u32;
                let second_value = x87_quiet_bits(e.mem.u32(MOTION_FLOAT_TABLE + second * 4));
                let first_value = x87_quiet_bits(e.mem.u32(MOTION_FLOAT_TABLE + first * 4));

                let mass = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6430, crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(e,crate::word_as(copy)); registers copy).f32();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00ca_8240,
                    crate::havok::rigid_body::create_dynamic_rigid_motion(
                        e,
                        crate::word_as(new_type),
                        crate::word_as(copy + 0x40),
                        crate::word_as(copy + 0x80),
                        crate::word_as(mass.to_bits()),
                        crate::word_as(copy + 0x120),
                        crate::word_as(copy + 0x90),
                        crate::word_as(first_value),
                        crate::word_as(second_value),
                        crate::word_as(motion)
                    )
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6610, crate::havok::world_shapes::hkp_motion_get_motion_state_and_velocities_and_deactivation_type(e, crate::word_as(copy), crate::word_as(motion)));
                let first_bits = x87_quiet_bits(e.mem.u32(copy + 0xb4));
                e.mem.set_u32(entity_addr + 0x194, first_bits);
                let second_bits = x87_quiet_bits(e.mem.u32(copy + 0xb8));
                e.mem.set_u32(entity_addr + 0x198, second_bits);
            }
        }
        if copied {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d1_dff0,
                crate::havok::methods::hkp_keyframed_rigid_motion_destruct(e, crate::word_as(copy))
            );
        }
    });
    e.mem
        .set_u32(entity_addr + 0x18, entity_addr + ENTITY_MOTION_STATE);
    if world_addr != 0 {
        let first = e.mem.u8(world_addr + 0x305) as u32;
        let second = e.mem.u8(world_addr + 0x306) as u32;
        let third = e.mem.u8(world_addr + 0x307) as u32;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0ed0,
            crate::havok::hkpworld_d::motion_filter_bits(
                e,
                crate::word_as(motion),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third)
            )
        );
    }
}

// Typed from 00cb4640
#[allow(clippy::cast_possible_truncation)]
pub fn add_entity_si(e: &mut Engine, world: Ptr, entity: Ptr, mode: u32) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    e.mem.set_u32(entity_addr + ENTITY_WORLD, world_addr);
    if e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32 == MOTION_FIXED {
        let fixed = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7420, crate::havok::island_solver::hkpsimulationisland_record::hkp_simulation_island_internal_add_entity(e,crate::word_as(fixed),crate::word_as(entity_addr)));
        return;
    }
    let island;
    if e.mem.u8(world_addr + WORLD_WANT_ISLANDS) == 0 {
        let active = e.mem.u32(world_addr + WORLD_ACTIVE_ISLANDS);
        island = e.mem.u32(active);
    } else {
        let sparse = mode == 1;
        let list;
        if sparse {
            list = world_addr + WORLD_ACTIVE_ISLANDS;
            let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_3d10,
                crate::havok::world_simulation::find_small_sparse_active_island(
                    e,
                    crate::word_as(world_addr),
                    crate::word_as(list),
                    crate::word_as(4u32),
                    crate::word_as(0u32)
                )
            ))
            .u32();
            if found != 0 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7420, crate::havok::island_solver::hkpsimulationisland_record::hkp_simulation_island_internal_add_entity(e,crate::word_as(found),crate::word_as(entity_addr)));
                return;
            }
        } else {
            list = world_addr + WORLD_INACTIVE_ISLANDS;
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let block = e.vcall(allocator, 4, &args![0x6cu32]).u32();
        e.mem.set_u16(block + 4, 0x6c);
        island = engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7830, crate::havok::island_solver::hkpsimulationisland_dispatch::hkp_simulation_island_hkp_simulation_island(e,crate::word_as(block),crate::word_as(world_addr)); registers block, world_addr).u32();
        let flag = sparse as u8;
        let old = e.mem.u8(island + ISLAND_FLAGS_26);
        e.mem.set_u8(
            island + ISLAND_FLAGS_26,
            (((flag << 2) | (old & 0xf3)) & 0xfc) | flag,
        );
        let count = e.mem.u16(list + 4);
        e.mem.set_u16(island + ISLAND_INDEX, count);
        e.mem.set_u8(island + ISLAND_BYTE_24, count as u8);
        push_word(e, list, island);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7420, crate::havok::island_solver::hkpsimulationisland_record::hkp_simulation_island_internal_add_entity(e,crate::word_as(island),crate::word_as(entity_addr)));
    let id = e.mem.u8(entity_addr + ENTITY_UNIQUE_ID);
    e.mem.set_u8(island + ISLAND_BYTE_24, id);
}

// Typed from 00cb4790
pub fn take_fixed_island_actions(e: &mut Engine, world: Ptr, entity: Ptr, out: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    if e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let actions = e.mem.u32(entity_addr + ENTITY_ACTIONS);
        let action = e.mem.u32(actions + index * 4);
        if e.mem.u32(action + 0xc) == e.mem.u32(world_addr + WORLD_FIXED_ISLAND) {
            push_word(e, out.addr(), action);
            e.call(ADD_REFERENCE, &args![action]);
            let island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7130, crate::havok::island_solver::hkpsimulationisland_group::remove_action_nulls_its_slot_and_flags_the_island(e,crate::word_as(island),crate::word_as(action)));
            let island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
            let flags = e.mem.u8(island + ISLAND_FLAGS_25);
            e.mem
                .set_u8(island + ISLAND_FLAGS_25, (flags & 0xdf) | 0x10);
            let island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
            mark_island_dirty(e, world_addr, island);
        }
        index += 1;
        if index >= e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) as u32 {
            break;
        }
    }
}

// Typed from 00cb4890
pub fn number_marked_groups(
    e: &mut Engine,
    entities: u32,
    union_find: u32,
    world: u32,
    parents: u32,
    group_flags: u32,
) {
    let count = e.mem.i32(parents + 4);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let marks = e.mem.u32(router);
    let size = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(marks));
    for index in 0..count.max(0) as u32 {
        e.mem.set_u32(marks + index * 4, 0);
    }
    let mut index = 0i32;
    while index < e.mem.i32(entities + 4) {
        let data = e.mem.u32(entities);
        let entity = e.mem.u32(word_at(data, index));
        if entity_rank(e, world, entity) <= 5 {
            let group = union_find_entry(e, union_find, index as u32);
            e.mem.set_u32(word_at(marks, group as i32), 1);
        }
        index += 1;
    }
    let flags = e.mem.u32(group_flags);
    e.mem.set_u8(flags, 1);
    let mut next = 1u32;
    for index in 0..count.max(0) {
        let slot = word_at(marks, index);
        if e.mem.u32(slot) != 0 {
            e.mem.set_u32(slot, 0);
        } else {
            e.mem.set_u32(slot, next);
            let flags = e.mem.u32(group_flags);
            e.mem.set_u8(flags.wrapping_add(next), 0);
            next += 1;
        }
    }
    if (next as i32) <= count {
        let restored = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), marks);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d2_82c0,
                crate::havok::strings_and_transforms::hkunionfind_link::hk_union_find_reindex(
                    e,
                    crate::word_as(union_find),
                    crate::word_as(slot),
                    crate::word_as(next),
                    crate::word_as(parents)
                )
            );
            e.mem.u32(slot.addr())
        });
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, restored);
    } else {
        let flags = e.mem.u32(group_flags);
        e.mem.set_u8(flags, 0);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, marks);
    }
}

// Typed from 00cb49e0
pub fn merge_light_groups(
    e: &mut Engine,
    world: u32,
    union_find: u32,
    entities: u32,
    parents: u32,
    group_flags: u32,
) {
    let count = e.mem.i32(parents + 4);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let weights = e.mem.u32(router);
    let size = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, size.wrapping_add(weights));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let marks = e.mem.u32(router);
    e.mem.set_u32(router, size.wrapping_add(marks));
    for index in 0..count.max(0) {
        e.mem.set_u32(word_at(marks, index), 0);
        e.mem.set_u32(word_at(weights, index), 0);
    }
    let ranked = e.mem.u8(world + WORLD_RANKING_ENABLED) != 0;
    let mut index = 0i32;
    while index < e.mem.i32(entities + 4) {
        let data = e.mem.u32(entities);
        let entity = e.mem.u32(word_at(data, index));
        let group = union_find_entry(e, union_find, index as u32);
        if !ranked || entity_rank(e, world, entity) <= 5 {
            e.mem.set_u32(word_at(marks, group as i32), 1);
        }
        let weight = u32::from(e.mem.u16(entity + ENTITY_MASTER_COUNT)).max(1);
        add_word(e, word_at(weights, group as i32), weight);
        index += 1;
    }
    for index in 0..count.max(0) {
        if e.mem.u32(word_at(marks, index)) == 0 {
            e.mem.set_u32(word_at(weights, index), 0xffff_ffff);
        }
    }
    let mut next_group = 0i32;
    if count > 0 {
        let mut weight_cursor = weights;
        let mut mark_cursor = marks;
        let mut first_later = 1i32;
        let mut remaining = count;
        loop {
            let mut running = e.mem.i32(weight_cursor);
            if running != -2 {
                let group = next_group;
                next_group += 1;
                let flags = e.mem.u32(group_flags);
                e.mem.set_u8(flags.wrapping_add(group as u32), 0);
                e.mem.set_i32(mark_cursor, group);
                if running >= 0 && first_later < count {
                    let mut later = first_later;
                    let mut cursor = weight_cursor + 4;
                    loop {
                        let limit = e.mem.i32(world + WORLD_MIN_ISLAND_SIZE);
                        if running.wrapping_add(10) >= limit {
                            break;
                        }
                        let other = e.mem.i32(cursor);
                        if other >= 0 {
                            let total = other.wrapping_add(running);
                            if total < limit {
                                let flags = e.mem.u32(group_flags);
                                e.mem.set_u8(flags.wrapping_add(group as u32), 1);
                                let mark = marks.wrapping_sub(weights).wrapping_add(cursor);
                                e.mem.set_i32(mark, group);
                                running = total;
                                e.mem.set_i32(cursor, -2);
                            }
                        }
                        later += 1;
                        cursor += 4;
                        if later >= count {
                            break;
                        }
                    }
                }
            }
            mark_cursor += 4;
            first_later += 1;
            weight_cursor += 4;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let restored = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), marks);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_82c0,
            crate::havok::strings_and_transforms::hkunionfind_link::hk_union_find_reindex(
                e,
                crate::word_as(union_find),
                crate::word_as(slot),
                crate::word_as(next_group as u32),
                crate::word_as(parents)
            )
        );
        e.mem.u32(slot.addr())
    });
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, restored);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, weights);
}

// Typed from 00cb4c60
#[allow(clippy::cast_possible_truncation)]
pub fn internal_merge_two_islands(e: &mut Engine, world: Ptr, first: Ptr, second: Ptr) {
    let world = world.addr();
    let (mut kept, mut gone) = (first.addr(), second.addr());
    let kept_entities = e.mem.u32(kept + ISLAND_ENTITY_COUNT) as i32;
    let gone_entities = e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32;
    let keep_first = kept_entities > gone_entities
        || (kept_entities == gone_entities
            && e.mem.u16(kept + ISLAND_INDEX) <= e.mem.u16(gone + ISLAND_INDEX));
    if !keep_first {
        std::mem::swap(&mut kept, &mut gone);
    }
    add_word(e, world + WORLD_LOCK_COUNT, 1);
    let kept_flags = e.mem.u8(kept + ISLAND_FLAGS_26);
    let kept_state = kept_flags & 3;
    let either_active = kept_state != 0 || e.mem.u8(gone + ISLAND_FLAGS_26) & 3 != 0;
    let either_marked = kept_flags & 0xc != 0 || e.mem.u8(gone + ISLAND_FLAGS_26) & 0xc != 0;
    if either_active {
        if kept_state == 0 {
            e.mem
                .set_u8(kept + ISLAND_FLAGS_26, (kept_flags & 0xf7) | 4);
            typed_call!(crate::havok::FAMILY, 0x00cb_5100, crate::havok::world_simulation::internal_activate_island(e,
                Ptr::new(world),
                Ptr::new(kept),
                0); inline);
        } else {
            let gone_flags = e.mem.u8(gone + ISLAND_FLAGS_26);
            if gone_flags & 3 == 0 {
                e.mem
                    .set_u8(gone + ISLAND_FLAGS_26, (gone_flags & 0xf7) | 4);
                typed_call!(crate::havok::FAMILY, 0x00cb_5100, crate::havok::world_simulation::internal_activate_island(e,
                    Ptr::new(world),
                    Ptr::new(gone),
                    0); inline);
            }
        }
    }
    let merged_bits = e.mem.u8(gone + ISLAND_FLAGS_25) & 0xc;
    let flags = e.mem.u8(kept + ISLAND_FLAGS_25);
    e.mem.set_u8(kept + ISLAND_FLAGS_25, flags | merged_bits);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7120,
        crate::havok::callbacks::hkpsimulationisland_empty_callback(e, crate::word_as(kept))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7120,
        crate::havok::callbacks::hkpsimulationisland_empty_callback(e, crate::word_as(gone))
    );
    let fixed_island = e.mem.u32(world + WORLD_FIXED_ISLAND);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7120,
        crate::havok::callbacks::hkpsimulationisland_empty_callback(
            e,
            crate::word_as(fixed_island)
        )
    );
    let arg0 = kept + ISLAND_AGENT_TRACK;
    let arg1 = gone + ISLAND_AGENT_TRACK;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_f290, crate::havok::collision_manifolds::hk_agent_nn_machine_append_track(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1);

    let kept_count = e.mem.u32(kept + ISLAND_ENTITY_COUNT);
    let total = (e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32).wrapping_add(kept_count as i32);
    let mut position = kept_count & 0xffff;
    let entities = kept + ISLAND_ENTITIES;
    reserve_for_count(e, entities, total);
    e.mem.set_u32(entities + 4, total as u32);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32) {
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        let kept_data = e.mem.u32(entities);
        e.mem
            .set_u32(kept_data.wrapping_add((position & 0xffff) * 4), entity);
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        e.mem.set_u32(entity + ENTITY_ISLAND, kept);
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        e.mem
            .set_u16(entity + ENTITY_INDEX_IN_ISLAND, position as u16);
        index += 1;
        position = position.wrapping_add(1);
    }

    let mut at = e.mem.u32(kept + ISLAND_ARRAY_38 + 4) as i32;
    let total = (e.mem.u32(gone + ISLAND_ARRAY_38 + 4) as i32).wrapping_add(at);
    let list = kept + ISLAND_ARRAY_38;
    reserve_for_count(e, list, total);
    e.mem.set_u32(list + 4, total as u32);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(gone + ISLAND_ARRAY_38 + 4) as i32) {
        let gone_list = e.mem.u32(gone + ISLAND_ARRAY_38);
        let value = e.mem.u32(gone_list.wrapping_add(index * 4));
        if value != 0 {
            let kept_list = e.mem.u32(list);
            e.mem
                .set_u32(kept_list.wrapping_add((at as u32).wrapping_mul(4)), value);
            let kept_list = e.mem.u32(list);
            let stored = e
                .mem
                .u32(kept_list.wrapping_add((at as u32).wrapping_mul(4)));
            e.mem.set_u32(stored + 0xc, kept);
            at = at.wrapping_add(1);
        }
        index += 1;
    }
    reserve_for_count(e, list, at);
    e.mem.set_u32(list + 4, at as u32);

    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32) {
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        let mut record = e.mem.u32(entity + ENTITY_MASTERS);
        let mut remaining = i32::from(e.mem.u16(entity + ENTITY_MASTERS_COUNT)) - 1;
        while remaining >= 0 {
            let instance = e.mem.u32(record);
            record = record.wrapping_add(CONSTRAINT_RECORD_BYTES);
            remaining -= 1;
            e.mem.set_u32(instance + 8, kept);
        }
        index += 1;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7180, crate::havok::island_solver::hkpsimulationisland_record::merge_constraint_info_takes_the_larger_schema_and_adds_the_rest(e,crate::word_as(kept),crate::word_as(gone)));
    let moved = e.mem.u32(gone + ISLAND_CONSTRAINT_COUNT);
    let total = e
        .mem
        .u32(kept + ISLAND_CONSTRAINT_COUNT)
        .wrapping_add(moved);
    e.mem.set_u32(kept + ISLAND_CONSTRAINT_COUNT, total);
    let gone_index = e.mem.u16(gone + ISLAND_INDEX);
    e.mem.set_u32(gone + ISLAND_CONSTRAINT_COUNT, 0);

    let gone_list = if e.mem.u8(gone + ISLAND_FLAGS_26) & 3 != 0 {
        world + WORLD_ACTIVE_ISLANDS
    } else {
        world + WORLD_INACTIVE_ISLANDS
    };
    let list_size = e.mem.u32(gone_list + 4) as i32;
    if i32::from(gone_index) < list_size.wrapping_sub(1) {
        let data = e.mem.u32(gone_list);
        let last = e.mem.u32(
            data.wrapping_add((list_size as u32).wrapping_mul(4))
                .wrapping_sub(4),
        );
        e.mem
            .set_u32(data.wrapping_add(u32::from(gone_index) * 4), last);
        let data = e.mem.u32(gone_list);
        let moved = e.mem.u32(data.wrapping_add(u32::from(gone_index) * 4));
        e.mem.set_u16(moved + ISLAND_INDEX, gone_index);
    }
    add_word(e, gone_list + 4, u32::MAX);

    let any_bits_01 = (e.mem.u8(kept + ISLAND_FLAGS_25) & 3 != 0
        || e.mem.u8(gone + ISLAND_FLAGS_25) & 3 != 0) as u8;
    let flags = e.mem.u8(kept + ISLAND_FLAGS_25);
    e.mem
        .set_u8(kept + ISLAND_FLAGS_25, flags ^ ((flags ^ any_bits_01) & 3));
    let flags = e.mem.u8(kept + ISLAND_FLAGS_25);
    let any_bits_45 = (flags & 0x30 != 0 || e.mem.u8(gone + ISLAND_FLAGS_25) & 0x30 != 0) as u8;
    e.mem.set_u8(
        kept + ISLAND_FLAGS_25,
        (((any_bits_45 << 4) ^ flags) & 0x30) ^ flags,
    );
    let marked = (u8::from(either_marked)) << 2;
    let flags = e.mem.u8(kept + ISLAND_FLAGS_26);
    e.mem
        .set_u8(kept + ISLAND_FLAGS_26, flags ^ ((marked ^ flags) & 0xc));
    if e.mem.u16(gone + ISLAND_DIRTY_INDEX) != NOT_IN_DIRTY_LIST
        && e.mem.u16(kept + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST
    {
        mark_island_dirty(e, world, kept);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_3fd0,
        crate::havok::entity_simulation::hkp_world_operation_util_remove_island_from_dirty_list(
            e, Ptr::new(world), Ptr::new(gone)
        ); inline
    );
    e.vcall(gone, 0, &args![1u32]);
    if e.mem.u8(kept + ISLAND_FLAGS_26) & 3 != 0 {
        let index = e.mem.u16(kept + ISLAND_INDEX);
        if index != 0 {
            let active = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
            let front = e.mem.u32(active);
            if (e.mem.u32(kept + ISLAND_ENTITY_COUNT) as i32)
                > (e.mem.u32(front + ISLAND_ENTITY_COUNT) as i32)
            {
                e.mem.set_u16(kept + ISLAND_INDEX, 0);
                e.mem.set_u16(front + ISLAND_INDEX, index);
                let active = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
                e.mem.set_u32(active, kept);
                let active = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
                e.mem
                    .set_u32(active.wrapping_add(u32::from(index) * 4), front);
            }
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_10a0,
        crate::havok::hkpworld_a::nothing_10a0(e, crate::word_as(world), crate::word_as(kept))
    );
    release_critical_lock(e, world);
}

// Typed from 00cb5000
pub fn remove_entity_constraints(e: &mut Engine, entity: Ptr, out: Ptr) {
    let entity_addr = entity.addr();
    let world = e.mem.u32(entity_addr + ENTITY_WORLD);
    let mut index = e.mem.u16(entity_addr + 0xb0) as i32 - 1;
    while index >= 0 {
        let data = e.mem.u32(entity_addr + 0xac);
        let constraint = e.mem.u32(data.wrapping_add(index as u32 * 0x30));
        e.call(ADD_REFERENCE, &args![constraint]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_3dd0,
            crate::havok::world_simulation::remove_constraint_immediately(
                e,
                crate::word_as(world),
                crate::word_as(constraint),
                0u32
            )
        );
        push_word(e, out.addr(), constraint);
        index -= 1;
    }
    let mut index = e.mem.i32(entity_addr + 0xb8) - 1;
    while index >= 0 {
        let data = e.mem.u32(entity_addr + 0xb4);
        let constraint = e.mem.u32(data.wrapping_add(index as u32 * 4));
        e.call(ADD_REFERENCE, &args![constraint]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_3dd0,
            crate::havok::world_simulation::remove_constraint_immediately(
                e,
                crate::word_as(world),
                crate::word_as(constraint),
                0u32
            )
        );
        push_word(e, out.addr(), constraint);
        index -= 1;
    }
}

// Typed from 00cb5100
#[allow(clippy::cast_possible_truncation)]
pub fn internal_activate_island(e: &mut Engine, world: Ptr, island: Ptr, flag: u32) {
    let (world, island) = (world.addr(), island.addr());

    let inactive_data = e.mem.u32(world + WORLD_INACTIVE_ISLANDS);
    let inactive_size = e.mem.u32(world + WORLD_INACTIVE_ISLANDS + 4);
    let last = e.mem.u32(
        inactive_data
            .wrapping_add(inactive_size.wrapping_mul(4))
            .wrapping_sub(4),
    );
    let slot = u32::from(e.mem.u16(island + ISLAND_INDEX));
    e.mem.set_u32(inactive_data.wrapping_add(slot * 4), last);
    let slot = e.mem.u16(island + ISLAND_INDEX);
    let inactive_data = e.mem.u32(world + WORLD_INACTIVE_ISLANDS);
    let moved = e.mem.u32(inactive_data.wrapping_add(u32::from(slot) * 4));
    e.mem.set_u16(moved + ISLAND_INDEX, slot);
    add_word(e, world + WORLD_INACTIVE_ISLANDS + 4, u32::MAX);

    push_word(e, world + WORLD_ACTIVE_ISLANDS, island);
    let active_size = e.mem.u16(world + WORLD_ACTIVE_ISLANDS + 4);
    e.mem.set_u32(island + 0x30, 0);
    e.mem.set_u32(island + 0x34, 0);
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem
        .set_u16(island + ISLAND_INDEX, active_size.wrapping_sub(1));
    e.mem.set_u8(island + ISLAND_FLAGS_26, (flags & 0xfd) | 1);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32) {
        let entities = e.mem.u32(island + ISLAND_ENTITIES);
        let entity = e.mem.u32(entities.wrapping_add(index * 4));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_1480,
            crate::havok::methods::hk_swept_transform_util_set_time_information(
                e,
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(entity + ENTITY_MOTION_STATE)
            )
        );
        e.mem.set_u16(entity + ENTITY_RANK_WORD_SECOND, 0);
        e.mem.set_u16(entity + ENTITY_RANK_WORD_FIRST, 0);
        let first_byte = u32::from(e.mem.u8(world + WORLD_RANK_BYTE_FIRST));
        let second_byte = u32::from(e.mem.u8(world + WORLD_RANK_BYTE_SECOND));
        let world_tag = e.mem.u8(world + WORLD_TAG_BYTE_307);
        let entity_tag = e.mem.u8(entity + ENTITY_TAG_BYTE_E9);
        let first = if (world_tag & 3) < (entity_tag & 3) {
            !first_byte
        } else {
            first_byte
        };
        let second = if world_tag < entity_tag {
            !second_byte
        } else {
            second_byte
        };
        e.mem
            .set_u16(entity + ENTITY_RANK_WORD_FIRST, (first << 14) as u16);
        e.mem
            .set_u16(entity + ENTITY_RANK_WORD_SECOND, (second << 14) as u16);
        index += 1;
    }
    let island_time = x87_quiet_bits(e.mem.u32(island + ISLAND_TIME));
    let step_time = x87_quiet_bits(e.mem.u32(world + WORLD_STEP_TIME));
    let collision_input = e.mem.u32(world + WORLD_COLLISION_INPUT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0ed0,
        crate::havok::world_utilities::hkpworldagentutil_sdk::hkp_world_agent_util_warp_time(
            e,
            crate::word_as(island),
            crate::word_as(island_time),
            crate::word_as(step_time),
            crate::word_as(collision_input)
        )
    );
    let entities = e.mem.u32(island + ISLAND_ENTITIES);
    let first_entity = e.mem.u32(entities);
    e.call(ADD_REFERENCE, &args![first_entity]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d00fe0,
        crate::havok::listeners::world_island_activated(
            e,
            crate::word_as(world),
            crate::word_as(island)
        )
    );
    if e.mem.u32(first_entity + ENTITY_ISLAND) != island {
        e.call(REMOVE_REFERENCE, &args![first_entity]);
        return;
    }
    e.call(REMOVE_REFERENCE, &args![first_entity]);
    if flag & 0xff != 0 {
        let by_constraints = (e.mem.u32(island + ISLAND_CONSTRAINT_COUNT) as i32).wrapping_add(3);
        let by_entities = (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32).wrapping_add(1);
        let wanted = if by_entities > by_constraints {
            by_entities
        } else {
            by_constraints
        };
        let partner = typed_call!(crate::havok::FAMILY, 0x00cb_3d10, crate::havok::world_simulation::find_small_sparse_active_island(e,
            Ptr::new(world),
            Ptr::new(world + WORLD_ACTIVE_ISLANDS),
            wanted,
            Ptr::new(island)); inline);
        if !partner.is_null() {
            typed_call!(crate::havok::FAMILY, 0x00cb_4c60, crate::havok::world_simulation::internal_merge_two_islands(e,
                Ptr::new(world),
                partner,
                Ptr::new(island)); inline);
            return;
        }
    }
    let index = e.mem.u16(island + ISLAND_INDEX);
    if index != 0 {
        let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
        let first_island = e.mem.u32(active_data);
        if (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32)
            > (e.mem.u32(first_island + ISLAND_ENTITY_COUNT) as i32)
        {
            e.mem.set_u16(island + ISLAND_INDEX, 0);
            e.mem.set_u16(first_island + ISLAND_INDEX, index);
            let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
            e.mem.set_u32(active_data, island);
            let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
            e.mem
                .set_u32(active_data.wrapping_add(u32::from(index) * 4), first_island);
        }
    }
}

// Typed from 00cb5310
pub fn internal_deactivate_island(e: &mut Engine, world: Ptr, island: Ptr) {
    let (world, island) = (world.addr(), island.addr());
    let entities = e.mem.u32(island + ISLAND_ENTITIES);
    let count = e.mem.u32(island + ISLAND_ENTITY_COUNT);
    let passes = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_8560, crate::havok::pair_sorting_helpers::support_92_is_true_for_an_empty_array_and_quiet_motions_geometry::is_true_for_an_empty_array_and_quiet_motions(e,crate::word_as(world + WORLD_STEP_TIME),crate::word_as(entities),crate::word_as(count),crate::word_as(0xe0u32)))
        ;
    if !passes {
        let flags = e.mem.u8(island + ISLAND_FLAGS_26);
        e.mem.set_u8(island + ISLAND_FLAGS_26, (flags & 0xf7) | 4);
        return;
    }
    push_word(e, world + WORLD_INACTIVE_ISLANDS, island);
    let active_size = e.mem.u32(world + WORLD_ACTIVE_ISLANDS + 4);
    let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
    let last = e.mem.u32(
        active_data
            .wrapping_add(active_size.wrapping_mul(4))
            .wrapping_sub(4),
    );
    let slot = u32::from(e.mem.u16(island + ISLAND_INDEX));
    e.mem.set_u32(active_data.wrapping_add(slot * 4), last);
    let slot = e.mem.u16(island + ISLAND_INDEX);
    let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
    let moved = e.mem.u32(active_data.wrapping_add(u32::from(slot) * 4));
    e.mem.set_u16(moved + ISLAND_INDEX, slot);
    add_word(e, world + WORLD_ACTIVE_ISLANDS + 4, u32::MAX);
    let inactive_size = e.mem.u16(world + WORLD_INACTIVE_ISLANDS + 4);
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xfc);
    e.mem
        .set_u16(island + ISLAND_INDEX, inactive_size.wrapping_sub(1));
    let step_time = x87_quiet_bits(e.mem.u32(world + WORLD_STEP_TIME));
    e.mem.set_u32(island + ISLAND_TIME, step_time);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32) {
        let entities = e.mem.u32(island + ISLAND_ENTITIES);
        let entity = e.mem.u32(entities.wrapping_add(index * 4));
        let island_time = x87_quiet_bits(e.mem.u32(island + ISLAND_TIME));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1d50, crate::havok::strings_and_transforms::hkswepttransformutil_motion_freeze::hk_swept_transform_util_freeze_motion_state(e,crate::word_as(island_time),crate::word_as(entity + ENTITY_MOTION_STATE)));
        e.vcall(
            entity + ENTITY_MOTION,
            0x40,
            &args![MOTION_DEACTIVATION_ARGUMENT],
        );
        e.vcall(
            entity + ENTITY_MOTION,
            0x44,
            &args![MOTION_DEACTIVATION_ARGUMENT],
        );
        index += 1;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d011b0,
        crate::havok::listeners::world_island_deactivated(
            e,
            crate::word_as(world),
            crate::word_as(island)
        )
    );
}

// Typed from 00cb5420
pub fn mark_island_inactive(e: &mut Engine, world: Ptr, island: Ptr) {
    let (world, island) = (world.addr(), island.addr());
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xf3);
    mark_island_dirty(e, world, island);
}

// Typed from 00cb5480
pub fn append_dirty_island_once(e: &mut Engine, world: Ptr, island: Ptr) {
    let (world, island) = (world.addr(), island.addr());
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xf3);
    let lock = e.mem.u32(world + WORLD_CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    mark_island_dirty(e, world, island);
    let lock = e.mem.u32(world + WORLD_CRITICAL_SECTION);
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}

// Typed from 00cb5500
pub fn queue_dirty_island(e: &mut Engine, world: Ptr, island: Ptr) {
    let island_addr = island.addr();
    let flags = e.mem.u8(island_addr + ISLAND_FLAGS_26);
    if flags & 0xc == 0 && flags & 3 != 0 {
        e.mem
            .set_u8(island_addr + ISLAND_FLAGS_26, (flags & 0xdf) | 0x10);
    }
    let flags = e.mem.u8(island_addr + ISLAND_FLAGS_26);
    e.mem
        .set_u8(island_addr + ISLAND_FLAGS_26, (flags & 0xf7) | 4);
    mark_island_dirty(e, world.addr(), island_addr);
}

// Typed from 00cb55d0
#[allow(clippy::cast_possible_truncation)]
pub fn cleanup_dirty_islands(e: &mut Engine, world: Ptr) {
    let world = world.addr();
    let count = e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4);
    if count == 0 {
        return;
    }
    if (count as i32) > 1 {
        let array = e.mem.u32(world + WORLD_DIRTY_ISLANDS);
        typed_call!(crate::havok::FAMILY, 0x00dd_7d00, crate::havok::world_simulation::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e,
            array,
            0,
            (count as i32).wrapping_sub(1),
            DIRTY_ISLAND_LESS); inline);
    }
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4) as i32) {
        let array = e.mem.u32(world + WORLD_DIRTY_ISLANDS);
        let island = e.mem.u32(array.wrapping_add(index * 4));
        if island != 0 {
            e.mem.set_u16(island + ISLAND_DIRTY_INDEX, index as u16);
        }
        index += 1;
    }
    while e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4) != 0 {
        let size = e.mem.u32(world + WORLD_DIRTY_ISLANDS + 4);
        let array = e.mem.u32(world + WORLD_DIRTY_ISLANDS);
        let island = e
            .mem
            .u32(array.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
        add_word(e, world + WORLD_DIRTY_ISLANDS + 4, u32::MAX);
        if island == 0 {
            continue;
        }
        e.mem
            .set_u16(island + ISLAND_DIRTY_INDEX, NOT_IN_DIRTY_LIST);
        if e.mem.u8(island + ISLAND_FLAGS_25) & 0x30 != 0 {
            squeeze_null_entries(e, island + ISLAND_ARRAY_38);
            let flags = e.mem.u8(island + ISLAND_FLAGS_25);
            e.mem.set_u8(island + ISLAND_FLAGS_25, flags & 0xcf);
        }
        let flags = e.mem.u8(island + ISLAND_FLAGS_26);
        let wanted_state = (flags >> 2) & 3;
        let state = flags & 3;
        if wanted_state != state {
            if wanted_state != 0 {
                typed_call!(crate::havok::FAMILY, 0x00cb_5100, crate::havok::world_simulation::internal_activate_island(e,
                    Ptr::new(world),
                    Ptr::new(island),
                    1); inline);
            } else {
                typed_call!(crate::havok::FAMILY, 0x00cb_5310, crate::havok::world_simulation::internal_deactivate_island(e,
                    Ptr::new(world),
                    Ptr::new(island)); inline);
            }
        } else if flags & 0x30 != 0 {
            e.mem.set_u8(island + ISLAND_FLAGS_26, flags & 0xcf);
            let by_constraints = e.mem.u32(island + ISLAND_CONSTRAINT_COUNT) as i32;
            let by_entities = e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32;
            let wanted = if by_entities > by_constraints {
                by_entities
            } else {
                by_constraints
            };
            let partner = typed_call!(crate::havok::FAMILY, 0x00cb_3d10, crate::havok::world_simulation::find_small_sparse_active_island(e,
                Ptr::new(world),
                Ptr::new(world + WORLD_ACTIVE_ISLANDS),
                wanted,
                Ptr::new(island)); inline);
            if !partner.is_null() {
                let entities = e.mem.u32(island + ISLAND_ENTITIES);
                let first_of_island = e.mem.u32(entities);
                let partner_entities = e.mem.u32(partner.addr() + ISLAND_ENTITIES);
                let first_of_partner = e.mem.u32(partner_entities);
                {
                    let parameters = args![
                        Ptr::<()>::new(world),
                        Ptr::<()>::new(first_of_island),
                        Ptr::<()>::new(first_of_partner)
                    ];
                    e.inline_helper().call(0x00cb_5570, &parameters);
                };
            }
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_10b0,
        crate::havok::hkpworld_a::check_determinism(e, crate::word_as(world))
    );
}

// Typed from 00cb5750
pub fn update_entity_bp(e: &mut Engine, world: Ptr, entity: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();

    with_aligned_stack(e, 0x70, |e, frame| {
        update_entity_bp_in_frame(e, world_addr, entity_addr, frame)
    });
}

// Typed from 00cb59f0
pub fn add_entity_bp(e: &mut Engine, world: Ptr, entity: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let collidable = entity_addr + ENTITY_COLLIDABLE;
    if e.mem.u32(collidable) == 0 {
        return;
    }

    with_aligned_stack(e, 0x50, |e, frame| {
        let array = frame + 0x10;
        let entity_slot = frame + 0x4c;
        e.mem.set_u32(frame + 0x48, world_addr);
        e.mem.set_u32(entity_slot, entity_addr);
        scratch_array_create(e, array, world_addr);
        let input = e.mem.u32(world_addr + WORLD_COLLISION_INPUT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_a330, crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(e,crate::word_as(input),crate::word_as(entity_slot),crate::word_as(1u32)));
        let aabb = e.mem.bytes(entity_addr + 0x30, 32);
        e.mem.write(frame + 0x20, &aabb);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(
            broad_phase,
            0x14,
            &args![collidable + 0x14, frame + 0x20, array],
        );
        let count = e.mem.i32(array + 4);
        if count > 0 {
            let filter = collision_filter_interface(e, world_addr);
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_7080,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_add_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(data),
                    crate::word_as(count as u32),
                    crate::word_as(filter)
                )
            );
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb5b10
pub fn add_phantom_bp(e: &mut Engine, world: Ptr, phantom: Ptr) {
    let world_addr = world.addr();
    let phantom_addr = phantom.addr();

    with_aligned_stack(e, 0x40, |e, frame| {
        let array = frame + 0x10;
        let aabb = frame + 0x20;
        scratch_array_create(e, array, world_addr);
        e.vcall(phantom_addr, 0x18, &args![aabb]);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(broad_phase, 0x10, &args![phantom_addr + 0x24, aabb, array]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7950, crate::havok::physics_context::hkpphantom_dispatch::hkp_phantom_set_bounding_volume_data(e,crate::word_as(phantom_addr),crate::word_as(aabb)));
        let count = e.mem.u32(array + 4);
        if count != 0 {
            let filter = collision_filter_interface(e, world_addr);
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_7080,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_add_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(data),
                    crate::word_as(count),
                    crate::word_as(filter)
                )
            );
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb5c10
pub fn remove_entity_bp(e: &mut Engine, world: Ptr, entity: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let collidable = entity_addr + ENTITY_COLLIDABLE;
    if e.mem.u32(collidable) == 0 {
        return;
    }

    e.with_stack(0x2c, |e, frame| {
        let frame = frame.addr();
        let array = frame + 0x10;
        let entity_slot = frame + 0x28;
        e.mem.set_u32(frame + 0x24, world_addr);
        e.mem.set_u32(entity_slot, entity_addr);
        let simulation = e.mem.u32(world_addr + WORLD_SIMULATION);
        e.vcall(
            simulation,
            0x20,
            &args![entity_slot, 1u32, world_addr, 1u32],
        );
        scratch_array_create(e, array, world_addr);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(broad_phase, 0x1c, &args![collidable + 0x14, array]);
        let count = e.mem.i32(array + 4);
        if count > 0 {
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_70f0,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_remove_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(data),
                    crate::word_as(count as u32)
                )
            );
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb5d00
pub fn remove_phantom_bp(e: &mut Engine, world: Ptr, phantom: Ptr) {
    let world_addr = world.addr();

    e.with_stack(0x1c, |e, frame| {
        let array = frame.addr() + 0xc;
        scratch_array_create(e, array, world_addr);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(broad_phase, 0x1c, &args![phantom.addr() + 0x24, array]);
        let count = e.mem.u32(array + 4);
        if count != 0 {
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_70f0,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_remove_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(data),
                    crate::word_as(count)
                )
            );
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb5dd0
pub fn move_fixed_actions(e: &mut Engine, world: Ptr, entity: Ptr, out: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let island = e.mem.u32(entity_addr + ENTITY_ISLAND);

    e.with_stack(0x60, |e, frame| {
        let list = frame.addr() + 0x14;
        inplace_array_init(e, list);
        if e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) != 0 {
            let mut index = 0u32;
            loop {
                let actions = e.mem.u32(entity_addr + ENTITY_ACTIONS);
                let action = e.mem.u32(actions + index * 4);
                e.vcall(action, 0x10, &args![list]);
                let count = e.mem.i32(list + 4);
                let data = e.mem.u32(list);
                let mut only_fixed_or_this = true;
                let mut position = 0i32;
                while position < count {
                    let other = e.mem.u32(data.wrapping_add(position as u32 * 4));
                    if e.mem.u8(other + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                        && other != entity_addr
                    {
                        only_fixed_or_this = false;
                        break;
                    }
                    position += 1;
                }
                if only_fixed_or_this {
                    push_word(e, out.addr(), action);
                    e.call(ADD_REFERENCE, &args![action]);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_7130, crate::havok::island_solver::hkpsimulationisland_group::remove_action_nulls_its_slot_and_flags_the_island(e,crate::word_as(island),crate::word_as(action)));
                    let flags = e.mem.u8(island + ISLAND_FLAGS_25);
                    e.mem
                        .set_u8(island + ISLAND_FLAGS_25, (flags & 0xdf) | 0x10);
                    mark_island_dirty(e, world_addr, island);
                }
                index += 1;
                if index >= e.mem.u16(entity_addr + ENTITY_ACTIONS_SIZE) as u32 {
                    break;
                }
            }
        }
        array_free_storage(e, list, 4);
    });
}

// Typed from 00cb5f50
pub fn add_actions_to_entitys_island(e: &mut Engine, world: Ptr, entity: Ptr, actions: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let island = e.mem.u32(entity_addr + ENTITY_ISLAND);

    e.with_stack(0x5c, |e, frame| {
        let list = frame.addr() + 0x10;
        inplace_array_init(e, list);
        if e.mem.i32(actions.addr() + 4) > 0 {
            let mut index = 0u32;
            loop {
                let data = e.mem.u32(actions.addr());
                let action = e.mem.u32(data + index * 4);
                let fixed_island = e.mem.u32(world_addr + WORLD_FIXED_ISLAND);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d0_7470,
                    crate::havok::components::hkp_simulation_island_add_action(
                        e,
                        crate::word_as(island),
                        crate::word_as(action)
                    )
                );
                e.call(REMOVE_REFERENCE, &args![action]);
                if island != fixed_island {
                    e.mem.set_u32(list + 4, 0);
                    e.vcall(action, 0x10, &args![list]);
                    let mut position = 0i32;
                    while position < e.mem.i32(list + 4) {
                        let other = e.mem.u32(e.mem.u32(list).wrapping_add(position as u32 * 4));
                        if other != entity_addr
                            && e.mem.u8(other + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                            && e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                            && e.mem.u32(other + ENTITY_ISLAND)
                                != e.mem.u32(entity_addr + ENTITY_ISLAND)
                        {
                            let other_world = e.mem.u32(other + ENTITY_WORLD);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb5570, crate::havok::entity_simulation::hkp_world_operation_util_merge_islands(e, crate::word_as(other_world), crate::word_as(other), crate::word_as(entity_addr)));
                        }
                        position += 1;
                    }
                }
                index += 1;
                if index as i32 >= e.mem.i32(actions.addr() + 4) {
                    break;
                }
            }
        }
        array_free_storage(e, list, 4);
    });
}

// Typed from 00cb6e70
#[allow(clippy::cast_possible_truncation)]
pub fn split_island_groups(e: &mut Engine, world: Ptr, island: Ptr) {
    let (world, island) = (world.addr(), island.addr());
    let original_flags = e.mem.u8(island + ISLAND_FLAGS_26);
    let state = original_flags & 3;
    let list = if state != 0 {
        world + WORLD_ACTIVE_ISLANDS
    } else {
        world + WORLD_INACTIVE_ISLANDS
    };
    let flags = e.mem.u8(island + ISLAND_FLAGS_25);
    e.mem.set_u8(island + ISLAND_FLAGS_25, flags & 0xfc);
    let old_size = e.mem.u32(list + 4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_6060,
        crate::havok::island_partition::split::split_simulation_island(
            e,
            Ptr::new(island),
            Ptr::new(world),
            Ptr::new(list),
            Ptr::NULL
        )
    );
    let wanted_state = (e.mem.u8(island + ISLAND_FLAGS_26) >> 2) & 3;
    let mut index = old_size;
    while (index as i32) < (e.mem.u32(list + 4) as i32) {
        let data = e.mem.u32(list);
        let created = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
        let created_flags = e.mem.u8(created + ISLAND_FLAGS_26);
        e.mem.set_u8(
            created + ISLAND_FLAGS_26,
            (((created_flags & 0xf3) | (state << 2)) & 0xfc) | state,
        );
        if state != 0 && wanted_state == 0 {
            typed_call!(crate::havok::FAMILY, 0x00cb_5420, crate::havok::world_simulation::mark_island_inactive(e, Ptr::new(world), Ptr::new(created)); inline);
        }
        let byte = e
            .mem
            .u8(island + ISLAND_BYTE_INDEX)
            .wrapping_sub(old_size as u8)
            .wrapping_add(index as u8);
        e.mem.set_u8(created + ISLAND_BYTE_INDEX, byte);
        index += 1;
    }
}

// Typed from 00cb6f30
pub fn split_simulation_islands(e: &mut Engine, world: Ptr) {
    let world = world.addr();
    if e.mem.u8(world + WORLD_WANT_ISLANDS) == 0 {
        return;
    }
    let mut index = (e.mem.u32(world + WORLD_ACTIVE_ISLANDS + 4) as i32).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
        let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        if e.mem.u8(island + ISLAND_FLAGS_25) & 3 != 0 {
            typed_call!(crate::havok::FAMILY, 0x00cb_6e70, crate::havok::world_simulation::split_island_groups(e,
                Ptr::new(world),
                Ptr::new(island)); inline);
        }
        index = index.wrapping_sub(1);
    }
}

// Typed from 00cb6f70
pub fn set_rigid_body_motion_type(
    e: &mut Engine,
    entity: Ptr,
    new_type: u32,
    mode: u32,
    filter_update: u32,
) {
    let entity_addr = entity.addr();
    let old_type = e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32;
    if old_type == new_type {
        return;
    }
    if old_type == MOTION_FIXED {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_8210, crate::havok::linear_casting::hkplinkedcollidable_dispatch::hkp_linked_collidable_sort_entries(e,crate::word_as(entity_addr + ENTITY_COLLIDABLE)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c860, crate::havok::entity_lifecycle::hkpentity_service::hkp_entity_sort_constraints_slaves_deterministically(e,crate::word_as(entity_addr)));
    }
    let new_is_dynamic = !(new_type == MOTION_FIXED || new_type == MOTION_KEYFRAMED);
    let old_is_dynamic = !(old_type == MOTION_FIXED || old_type == MOTION_KEYFRAMED);
    if new_is_dynamic && !old_is_dynamic && e.mem.u32(entity_addr + 0x1f8) == 0 {
        return;
    }
    e.call(ADD_REFERENCE, &args![entity_addr]);
    let world = e.mem.u32(entity_addr + ENTITY_WORLD);
    if world == 0 || (old_type == MOTION_FIXED) == (new_type == MOTION_FIXED) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_4230,
            crate::havok::world_simulation::replace_motion_object(
                e,
                crate::word_as(entity_addr),
                crate::word_as(new_type),
                new_is_dynamic as u32,
                old_is_dynamic as u32,
                crate::word_as(world)
            )
        );
        if world != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_46e0,
                crate::havok::hkpworld_k::update_collision_filter_on_entity(
                    e,
                    crate::word_as(world),
                    crate::word_as(entity_addr),
                    crate::word_as(filter_update),
                    1u32
                )
            );
        }
    } else {
        let frame = e.mem.alloc(0x100);
        let constraints = frame;
        let actions = frame + 0x50;
        let track = frame + 0xa0;
        let entries = frame + 0xc0;
        inplace_array_init(e, constraints);
        inplace_array_init(e, actions);
        e.mem.set_u32(track, 0x200);
        e.mem.set_u32(track + 4, track + 0x10);
        e.mem.set_u32(track + 8, 0);
        e.mem.set_u32(track + 0xc, 0x8000_0001);
        e.mem.set_u8(world + WORLD_BLOCK_PENDING, 1);
        e.mem.set_u8(world + WORLD_CRITICAL_ALLOWED, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_5000,
            crate::havok::world_simulation::remove_entity_constraints(
                e,
                crate::word_as(entity_addr),
                crate::word_as(constraints)
            )
        );
        if new_type == MOTION_FIXED {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_5dd0,
                crate::havok::world_simulation::move_fixed_actions(
                    e,
                    crate::word_as(world),
                    crate::word_as(entity_addr),
                    crate::word_as(actions)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_4790,
                crate::havok::world_simulation::take_fixed_island_actions(
                    e,
                    crate::word_as(world),
                    crate::word_as(entity_addr),
                    crate::word_as(actions)
                )
            );
        }
        let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_3ee0,
            crate::havok::island_partition::agents::remove_fixed_partner_agents(
                e,
                crate::word_as(island + ISLAND_AGENT_TRACK),
                crate::word_as(entity_addr),
                crate::word_as(track),
                crate::word_as(new_type)
            )
        );
        if old_type != MOTION_FIXED {
            let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
            if e.mem.i32(island + ISLAND_ENTITY_COUNT) > 2 {
                let flags = e.mem.u8(island + ISLAND_FLAGS_25);
                e.mem.set_u8(island + ISLAND_FLAGS_25, (flags & 0xfd) | 1);
            }
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_4740,
            crate::havok::methods::hkp_world_operation_util_remove_entity_si(
                e,
                crate::word_as(world),
                crate::word_as(entity_addr)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_4230,
            crate::havok::world_simulation::replace_motion_object(
                e,
                crate::word_as(entity_addr),
                crate::word_as(new_type),
                new_is_dynamic as u32,
                old_is_dynamic as u32,
                crate::word_as(world)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_4640,
            crate::havok::world_simulation::add_entity_si(
                e,
                crate::word_as(world),
                crate::word_as(entity_addr),
                crate::word_as(mode)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_5f50,
            crate::havok::world_simulation::add_actions_to_entitys_island(
                e,
                crate::word_as(world),
                crate::word_as(entity_addr),
                crate::word_as(actions)
            )
        );
        e.mem.set_u8(world + WORLD_CRITICAL_ALLOWED, 1);
        e.mem.set_u32(entries, 0);
        e.mem.set_u32(entries + 4, 0);
        e.mem.set_u32(entries + 8, 0x8000_0000);
        let mut index = 0i32;
        while index < e.mem.i32(constraints + 4) {
            let data = e.mem.u32(constraints);
            let constraint = e.mem.u32(data.wrapping_add(index as u32 * 4));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_3ca0,
                crate::havok::components::hkp_world_operation_util_add_constraint_immediately(
                    e,
                    crate::word_as(world),
                    crate::word_as(constraint),
                    0u32
                )
            );
            e.call(REMOVE_REFERENCE, &args![constraint]);
            index += 1;
        }
        if new_type != MOTION_FIXED {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_8260, crate::havok::linear_casting::hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(e,crate::word_as(entity_addr + ENTITY_COLLIDABLE),crate::word_as(entries)));
            let mut index = 0i32;
            while index < e.mem.i32(entries + 4) {
                let data = e.mem.u32(entries);
                let partner = e.mem.u32(data.wrapping_add(index as u32 * 8 + 4));
                let owner = partner.wrapping_add(e.mem.i8(partner + 0x10) as i32 as u32);
                if e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                    && e.mem.u8(owner + ENTITY_MOTION_TYPE) as u32 != MOTION_FIXED
                    && e.mem.u32(entity_addr + ENTITY_ISLAND) != e.mem.u32(owner + ENTITY_ISLAND)
                {
                    let entity_world = e.mem.u32(entity_addr + ENTITY_WORLD);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cb5570,
                        crate::havok::entity_simulation::hkp_world_operation_util_merge_islands(
                            e,
                            crate::word_as(entity_world),
                            crate::word_as(entity_addr),
                            crate::word_as(owner)
                        )
                    );
                }
                index += 1;
            }
        }
        let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
        let arg0 = island + ISLAND_AGENT_TRACK;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_f290, crate::havok::collision_manifolds::hk_agent_nn_machine_append_track(e, crate::word_as(arg0), crate::word_as(track)); registers arg0, track);
        if new_type == MOTION_FIXED {
            let step_time = x87_quiet_bits(e.mem.u32(world + WORLD_STEP_TIME));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1d50, crate::havok::strings_and_transforms::hkswepttransformutil_motion_freeze::hk_swept_transform_util_freeze_motion_state(e,crate::word_as(step_time),crate::word_as(entity_addr + ENTITY_MOTION_STATE)));
            add_word(e, world + WORLD_LOCK_COUNT, 1);
            e.mem.set_u32(frame + 0xd0, entity_addr);
            let simulation = e.mem.u32(world + WORLD_SIMULATION);
            e.vcall(simulation, 0x20, &args![frame + 0xd0, 1u32, world, 7u32]);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_9c60, crate::havok::simple_contacts::hkpsimulation_simulation_steps::hkp_simulation_collide_entities_broad_phase_discrete(e,crate::word_as(frame + 0xd0),crate::word_as(1u32),crate::word_as(world)));
            let entity_world = e.mem.u32(entity_addr + ENTITY_WORLD);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d017b0,
                crate::havok::listeners::world_inactive_entity_moved(
                    e,
                    crate::word_as(entity_world),
                    crate::word_as(entity_addr)
                )
            );
            add_word(e, world + WORLD_LOCK_COUNT, u32::MAX);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_46e0,
            crate::havok::hkpworld_k::update_collision_filter_on_entity(
                e,
                crate::word_as(world),
                crate::word_as(entity_addr),
                crate::word_as(filter_update),
                1u32
            )
        );
        e.mem.set_u8(world + WORLD_BLOCK_PENDING, 0);
        if e.mem.u32(world + WORLD_LOCK_COUNT) == 0 {
            run_pending_operations(e, world);
        }
        array_free_storage(e, entries, 8);
        array_free_storage(e, track + 4, 4);
        array_free_storage(e, actions, 4);
        array_free_storage(e, constraints, 4);
        e.mem.free(frame);
    }
    e.call(REMOVE_REFERENCE, &args![entity_addr]);
}

// Typed from 00cb7480
#[allow(clippy::cast_possible_truncation)]
pub fn detach_owner_info(e: &mut Engine, this: Ptr, instance: Ptr, info: Ptr) {
    if e.mem.u32(instance.addr() + 0x30) == 0 {
        return;
    }
    let (owner, info) = (this.addr(), info.addr());
    for (field, word) in [(0xc, 4), (0x10, 8), (0x14, 0xc)] {
        let amount = e.mem.u32(info + word);
        add_word(e, owner + field, amount.wrapping_neg());
    }
    let record = e.mem.u32(instance.addr() + 0x30);
    let first = u32::from(e.mem.u16(record + 0x14));
    let third = u32::from(e.mem.u16(record + 0x18));
    let first = first.wrapping_sub(e.mem.u32(info + 4));
    let third = third.wrapping_sub(e.mem.u32(info + 0xc));
    let second = e.mem.u16(info + 8);
    let current = e.mem.u16(record + 0x16);
    e.mem.set_u16(record + 0x16, current.wrapping_sub(second));
    e.mem.set_u16(record + 0x14, first as u16);
    e.mem.set_u16(record + 0x18, third as u16);
}

// Typed from 00cb74d0
#[allow(clippy::cast_possible_truncation)]
pub fn hkp_constraint_owner_add_constraint_info(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    info: Ptr,
) {
    let internal = e.mem.u32(constraint.addr() + 0x30);
    if internal == 0 {
        return;
    }
    let owner = this.addr();
    let info = info.addr();
    let first = e.mem.i32(info);
    let current = e.mem.i32(owner + 8);
    let mut maximum = if current > first { current } else { first };
    e.mem.set_i32(owner + 8, maximum);
    let second = e.mem.i32(info + 4);
    if maximum <= second {
        maximum = second;
    }
    e.mem.set_i32(owner + 8, maximum);
    let (second_word, third_word, fourth_word) = (
        e.mem.u32(info + 4),
        e.mem.u32(info + 8),
        e.mem.u32(info + 0xc),
    );
    add_word(e, owner + 0xc, second_word);
    add_word(e, owner + 0x10, third_word);
    add_word(e, owner + 0x14, fourth_word);
    let fourth_sum = (e.mem.u16(internal + 0x18) as u32).wrapping_add(e.mem.u32(info + 0xc));
    let second_sum = (e.mem.u16(internal + 0x14) as u32).wrapping_add(e.mem.u32(info + 4));
    let third = e.mem.u16(info + 8);
    let counter = e.mem.u16(internal + 0x16).wrapping_add(third);
    e.mem.set_u16(internal + 0x16, counter);
    e.mem.set_u16(internal + 0x18, fourth_sum as u16);
    e.mem.set_u16(internal + 0x14, second_sum as u16);
    let counter = e.mem.u16(internal + 0x14) as i32;
    let current = e.mem.i32(owner + 8);
    e.mem
        .set_i32(owner + 8, if current > counter { current } else { counter });
}

// Typed from 00d0bd30
pub fn hk_ls_are_velocities_ok(
    e: &mut Engine,
    scale: f32,
    info: u32,
    velocities: u32,
    count: i32,
    context: u32,
) -> i32 {
    let instance = e.mem.u32(info);
    let priority = e.mem.i8(instance + INSTANCE_PRIORITY) as i32;
    let dispatcher = e.mem.u32(context);
    let table_limit = e
        .mem
        .f32(dispatcher.wrapping_add((priority << 6) as u32) + 0x1c54);
    let mut limit = table_limit * e.mem.f32(info + 8);
    let mut found = -1;
    for i in 0..count {
        let velocity = e.mem.f32(velocities + 4 * i as u32);
        let scaled = velocity.abs() * scale;
        if limit < scaled {
            limit = scaled;
            found = i;
        }
    }
    found
}

// Typed from 00d0be80
pub fn partition_fixed_records(e: &mut Engine, array: u32, counter: u32, n: i32) {
    let size = e.mem.i32(array + 4);
    let mut i = size.wrapping_sub(n);
    while i < size {
        let record = e.mem.u32(array) + 12 * i as u32;
        let instance = e.mem.u32(record);
        let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
        let first = e.mem.u32(internal + INTERNAL_ENTITY_A);
        let second = e.mem.u32(internal + INTERNAL_ENTITY_B);
        if is_fixed_or_keyframed(e, first) || is_fixed_or_keyframed(e, second) {
            let slot = e.mem.u32(counter);
            e.mem.set_u32(counter, slot.wrapping_add(1));
            let target = e.mem.u32(array) + 12 * slot;
            swap_records(e, record, target);
        }
        i += 1;
    }
}

// Typed from 00d0bf30
pub fn hk_ls_toi_reset_velocity_accumulators_for_entities(
    e: &mut Engine,
    context: u32,
    entities: u32,
) {
    let mut i = 0;
    while e.mem.i32(entities + 4) > i {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
        let solver_data = e.mem.u32(body + ENTITY_SOLVER_DATA);
        let accumulator = e.mem.u32(context + 0xc).wrapping_add(solver_data);
        let velocity = e.mem.bytes(body + ENTITY_LINEAR_VELOCITY, 16);
        e.mem.write(accumulator + 0x10, &velocity);
        let saved = e.mem.bytes(accumulator + 0x50, 16);
        let table = e.mem.u32(context + 0x18);
        let source = table.wrapping_add((solver_data >> 7) << 5) + 0x10;
        let replacement = e.mem.bytes(source, 16);
        e.mem.write(accumulator + 0x50, &replacement);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                crate::word_as(accumulator + 0x20),
                crate::word_as(accumulator + 0x50),
                crate::word_as(body + ENTITY_ANGULAR_VELOCITY)
            )
        );
        e.mem.write(accumulator + 0x50, &saved);
        i += 1;
    }
}

// Typed from 00d0bfc0
pub fn remove_collision_information_for_agent(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entry: u32,
) {
    let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
    while i >= 0 {
        let events = e.get(this, HkpContinuousSimulation::event_data);
        let manager = e
            .mem
            .u32(events + i as u32 * TOI_EVENT_SIZE + EVENT_CONTACT_MANAGER);
        if manager == e.mem.u32(entry + ENTRY_CONTACT_MANAGER) {
            remove_event_at(e, this, i);
        }
        i -= 1;
    }
}

// Typed from 00d0c030
pub fn collide_entities_broad_phase_continuous_find_pairs(
    e: &mut Engine,
    entities: u32,
    n: i32,
    world: u32,
    added: u32,
    removed: u32,
) {
    if n == 0 {
        return;
    }
    profile_record_pair(e, PROFILE_LT_BROAD_PHASE, PROFILE_ST_GATHER_AABBS);
    let aabbs = stack_alloc(e, (n as u32) << 5);
    let handles = stack_alloc(e, (n as u32) << 2);
    gather_aabbs(e, entities, n, world, aabbs, handles);
    profile_record(e, PROFILE_ST_3AXIS_SWEEP);
    let broad_phase = e.mem.u32(world + CONTINUOUS_WORLD_BROAD_PHASE);
    broad_phase_lock(e, broad_phase);
    e.vcall(broad_phase, 0x2c, &args![handles, aabbs, n, added, removed]);
    let broad_phase = e.mem.u32(world + CONTINUOUS_WORLD_BROAD_PHASE);
    broad_phase_unlock(e, broad_phase);
    stack_release(e, handles);
    stack_release(e, aabbs);
    if e.mem.i32(added + 4).wrapping_add(e.mem.i32(removed + 4)) > 0 {
        profile_record(e, PROFILE_ST_REMOVE_DUP);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_7130, crate::havok::transform_and_triangle::hkptypedbroadphasedispatcher_dispatch::hkp_typed_broad_phase_dispatcher_remove_duplicates(e,crate::word_as(added),crate::word_as(removed)));
    }
    profile_record(e, PROFILE_LT);
}

// Typed from 00d0c290
pub fn cancel_body_events(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
) {
    if e.get(this, HkpContinuousSimulation::event_count) == 0 {
        return;
    }

    e.with_stack(0x1c, |e, frame| {
        let map = frame.addr() + 0x10;
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = heap_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(count)));
        for i in 0..count {
            let key = e.mem.u32(entities + 4 * i as u32);
            let allocator = heap_allocator(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(key),crate::word_as(0u32)));
        }
        let mut i = 0;
        while i < e.get(this, HkpContinuousSimulation::event_count) {
            let event =
                e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
            let first_key = e.mem.u32(event + EVENT_ENTITY_A);
            let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(first_key)); registers map, first_key).i32();
            let second_key = e.mem.u32(event + EVENT_ENTITY_B);
            let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(second_key)); registers map, second_key).i32();
            let hash_mod = e.mem.i32(map + 8);
            if first <= hash_mod || second <= hash_mod {
                notify_event_island(e, event);
                remove_event_at(e, this, i);
                i -= 1;
            }
            i += 1;
        }
        let allocator = heap_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
}

// Typed from 00d0c3e0
pub fn cancel_entity_events(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, entity: u32) {
    let mut i = 0;
    while e.get(this, HkpContinuousSimulation::event_count) > i {
        let event = e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
        if e.mem.u32(event + EVENT_ENTITY_A) == entity
            || e.mem.u32(event + EVENT_ENTITY_B) == entity
        {
            notify_event_island(e, event);
            remove_event_at(e, this, i);
            i -= 1;
        }
        i += 1;
    }
}

// Typed from 00d0c6d0
pub fn partition_inactive_records(e: &mut Engine, array: u32, counter: u32, flags: u32) {
    let mut i = e.mem.i32(counter);
    while i < e.mem.i32(array + 4) {
        let record = e.mem.u32(array) + 12 * i as u32;
        let instance = e.mem.u32(record);
        let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
        let first = e.mem.u32(internal + INTERNAL_ENTITY_A);
        let table = e.mem.u32(flags);
        let first_state = e
            .mem
            .u8(table + e.mem.u16(first + ENTITY_STORAGE_INDEX) as u32);
        if first_state == 0x10 {
            let second = e.mem.u32(internal + INTERNAL_ENTITY_B);
            let second_state = e
                .mem
                .u8(table + e.mem.u16(second + ENTITY_STORAGE_INDEX) as u32);
            if second_state == 0x10 {
                let slot = e.mem.u32(counter);
                e.mem.set_u32(counter, slot.wrapping_add(1));
                let target = e.mem.u32(array) + 12 * slot;
                swap_records(e, record, target);
            }
        }
        i += 1;
    }
}

// Typed from 00d0c790
pub fn hk_ls_restore_transform_on_bodies_with_updated_transform(
    e: &mut Engine,
    island: u32,
    flags: u32,
    context: u32,
) {
    let mut i = 0;
    while e.mem.i32(island + CONTINUOUS_ISLAND_ENTITY_COUNT) > i {
        let state = e.mem.u8(e.mem.u32(flags) + i as u32);
        if state == 1 || state == 2 {
            let body = e
                .mem
                .u32(e.mem.u32(island + ISLAND_ENTITY_DATA) + 4 * i as u32);
            let motion_state = body + CONTINUOUS_ENTITY_MOTION_STATE;
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_2d90,
                crate::havok::maths::rotation_from_quaternion(
                    e,
                    crate::word_as(motion_state),
                    crate::word_as(motion_state + 0x70)
                )
            );
            let vector = read_vec4(e, motion_state + 0x80);
            let row0 = read_vec4(e, motion_state);
            let row1 = read_vec4(e, motion_state + 0x10);
            let row2 = read_vec4(e, motion_state + 0x20);
            let base = read_vec4(e, motion_state + 0x50);
            let mut result = [0.0f32; 4];
            for lane in 0..4 {
                let sum = vector[1] * row1[lane] + vector[0] * row0[lane];
                result[lane] = base[lane] - (sum + vector[2] * row2[lane]);
            }
            write_vec4(e, motion_state + 0x30, result);
        }
        if state == 8 || state == 2 {
            let body = e
                .mem
                .u32(e.mem.u32(island + ISLAND_ENTITY_DATA) + 4 * i as u32);
            let solver_data = e.mem.u32(body + ENTITY_SOLVER_DATA);
            let accumulator = e.mem.u32(context + 0xc).wrapping_add(solver_data);
            let table = e.mem.u32(context + 0x18);
            let source = table.wrapping_add((solver_data >> 7) << 5) + 0x10;
            let replacement = e.mem.bytes(source, 16);
            e.mem.write(accumulator + 0x50, &replacement);
            let velocity = e.mem.bytes(accumulator + 0x10, 16);
            e.mem.write(body + ENTITY_LINEAR_VELOCITY, &velocity);
            let r0 = read_vec4(e, accumulator + 0x50);
            let r1 = read_vec4(e, accumulator + 0x60);
            let r2 = read_vec4(e, accumulator + 0x70);
            let v = read_vec4(e, accumulator + 0x20);

            let column0 = [r0[0], r1[0], r2[0], r2[1]];
            let column1 = [r0[1], r1[1], r2[1], r2[3]];
            let column2 = [r0[2], r1[2], r2[2], r2[3]];
            let mut result = [0.0f32; 4];
            for lane in 0..4 {
                let sum = v[1] * column1[lane] + v[0] * column0[lane];
                result[lane] = sum + v[2] * column2[lane];
            }
            write_vec4(e, body + ENTITY_ANGULAR_VELOCITY, result);
        }
        i += 1;
    }
}

// Typed from 00d0c9c0
#[allow(clippy::too_many_arguments)]
pub fn process_agent_nn_entries(
    e: &mut Engine,
    _this: u32,
    entries: u32,
    count: i32,
    input: u32,
    owner: u32,
    use_toi_quality: u32,
) {
    profile_record(e, PROFILE_TT_NARROW_PHASE_TOI);
    e.with_stack(0x3090, |e, output| {
        let output = output.addr();
        let mut i = 0;
        while i < count {
            let entry = e.mem.u32(entries + 4 * i as u32);
            let dispatcher = e.mem.u32(input);
            e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
            e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
            e.mem.set_u32(
                output + OUTPUT_TOI_TIME,
                x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
            );
            e.mem.set_u32(output, output + 0x10);
            e.mem.set_u32(output + 4, owner);
            e.mem.set_u32(output + OUTPUT_EXTRA, 0);
            let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
            let quality_info = if use_toi_quality & 0xff != 0 {
                dispatcher.wrapping_add(0x1de0)
            } else {
                dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c20)
            };
            e.mem.set_u32(input + 0x60, quality_info);
            let creation = e
                .mem
                .u32(dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c30));
            e.mem.set_u32(input + 0x14, creation);
            let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_edd0, crate::havok::agents::process_agent(e, crate::word_as(entry), crate::word_as(input), crate::word_as(output)); words entry, input, output; unused manager);
            if e.mem.u32(output) != output + 0x10 {
                let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                let first = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                let second = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                e.vcall(manager, 0x18, &args![first, second, input, output]);
            }
            i += 1;
        }
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d0cb00
#[allow(clippy::too_many_arguments)]
pub fn hk_ls_toi_check_validity_of_constraints(
    e: &mut Engine,
    context: u32,
    conversion_info: u32,
    records: u32,
    counter: u32,
    min_priority: i32,
    flags: u32,
    entities: u32,
    out_entities: u32,
) {
    let entity_count = e.mem.u32(entities + 4);
    let saved_top = stack_alloc(e, entity_count << 5);
    let mut cursor = saved_top;
    let mut i = 0;
    while e.mem.i32(entities + 4) > i {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
        let accumulator = e
            .mem
            .u32(body + ENTITY_SOLVER_DATA)
            .wrapping_add(e.mem.u32(context + 0xc));
        let linear = e.mem.bytes(accumulator + 0x10, 16);
        e.mem.write(cursor, &linear);
        cursor += 0x10;
        let angular = e.mem.bytes(accumulator + 0x20, 16);
        e.mem.write(cursor, &angular);
        cursor += 0x10;
        let start = read_vec4(e, body + ENTITY_CENTER_OF_MASS_0);
        let end = read_vec4(e, body + ENTITY_CENTER_OF_MASS_1);
        let factor = x87_quiet(e.mem.f32(body + ENTITY_INV_DELTA_TIME));
        let delta_angle = read_vec4(e, body + ENTITY_DELTA_ANGLE);
        let mut displacement = [0.0f32; 4];
        let mut angular_displacement = [0.0f32; 4];
        for lane in 0..4 {
            displacement[lane] = factor * (end[lane] - start[lane]);
            angular_displacement[lane] = factor * delta_angle[lane];
        }
        write_vec4(e, accumulator + 0x10, displacement);
        write_vec4(e, accumulator + 0x20, angular_displacement);
        i += 1;
    }
    let mut i = e.mem.i32(counter);
    if i < e.mem.i32(records + 4) {
        e.with_stack(0x400, |e, velocities| {
            while i < e.mem.i32(records + 4) {
                let record = e.mem.u32(records) + 12 * i as u32;
                let instance = e.mem.u32(record);
                let priority = e.mem.u8(instance + INSTANCE_PRIORITY) as i32;
                if min_priority <= priority {
                    let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
                    let first = e.mem.u32(internal + INTERNAL_ENTITY_A);
                    let table = e.mem.u32(flags);
                    let first_state = e
                        .mem
                        .u8(table + e.mem.u16(first + ENTITY_STORAGE_INDEX) as u32);
                    let other = if first_state == 0x10 {
                        e.mem.u32(internal + INTERNAL_ENTITY_B)
                    } else {
                        first
                    };
                    let other_slot = table + e.mem.u16(other + ENTITY_STORAGE_INDEX) as u32;
                    if e.mem.u8(other_slot) & 4 != 0 {
                        take_record_to_front(e, records, counter, record);
                    } else {
                        let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_f6f0, crate::havok::island_solver::hkpsolvergettoivelocities_vector::hk_solve_get_toi_violating_constraint_velocity(e,crate::word_as(e.mem.u32(context + 4)),crate::word_as(e.mem.u32(record + 4)),crate::word_as(e.mem.u32(context + 0xc)),crate::word_as(0x100u32),crate::word_as(velocities)); registers e.mem.u32(context + 4),
                                    e.mem.u32(record + 4),
                                    e.mem.u32(context + 0xc),
                                    0x100u32,
                                    velocities)
                            .i32();
                        let scale = x87_quiet(e.mem.f32(e.mem.u32(context) + 8));
                        let worst = typed_call!(crate::havok::FAMILY, 0x00d0_bd30, crate::havok::world_simulation::hk_ls_are_velocities_ok(e,
                            scale,
                            record,
                            velocities.addr(),
                            count,
                            conversion_info); inline);
                        if worst != -1 {
                            let state = e.mem.u8(other_slot);
                            e.mem.set_u8(other_slot, state | 4);
                            push_word_grow(e, out_entities, other);
                            take_record_to_front(e, records, counter, record);
                        }
                    }
                }
                i += 1;
            }
        });
    }
    let mut cursor = saved_top;
    let mut i = 0;
    while e.mem.i32(entities + 4) > i {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
        let accumulator = e
            .mem
            .u32(body + ENTITY_SOLVER_DATA)
            .wrapping_add(e.mem.u32(context + 0xc));
        let linear = e.mem.bytes(cursor, 16);
        e.mem.write(accumulator + 0x10, &linear);
        cursor += 0x10;
        let angular = e.mem.bytes(cursor, 16);
        e.mem.write(accumulator + 0x20, &angular);
        cursor += 0x10;
        i += 1;
    }
    stack_release(e, saved_top);
}

// Typed from 00d0cde0
pub fn hk_ls_backstep_and_freeze_entire_island(
    e: &mut Engine,
    time: f32,
    island: u32,
    flags: u32,
    added: u32,
) {
    let mut i = 0;
    while e.mem.i32(island + CONTINUOUS_ISLAND_ENTITY_COUNT) > i {
        let body = e
            .mem
            .u32(e.mem.u32(island + ISLAND_ENTITY_DATA) + 4 * i as u32);
        let motion_state = body + CONTINUOUS_ENTITY_MOTION_STATE;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1b10, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_back_step_motion_state(e,crate::word_as(x87_quiet(time)),crate::word_as(motion_state)));
        let state_slot = e.mem.u32(flags) + i as u32;
        if e.mem.u8(state_slot) != 0x10 {
            push_word_grow(e, added, body);
            e.mem.set_u8(e.mem.u32(flags) + i as u32, 0x10);
        }
        let end_center = e.mem.bytes(motion_state + 0x50, 16);
        e.mem.write(motion_state + 0x40, &end_center);
        let end_rotation = e.mem.bytes(motion_state + 0x70, 16);
        e.mem.write(motion_state + 0x60, &end_rotation);
        e.mem
            .set_u32(motion_state + 0x4c, x87_quiet_bits(time.to_bits()));
        let world = e.mem.u32(island + 0x18);
        let psi_time = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1030,
            crate::havok::hkpworld_a::current_psi_time(e, crate::word_as(world))
        );
        let inverse = (x87_step(1.0) / (x87_step(psi_time as f64) - time as f64)).single();
        e.mem.set_f32(motion_state + 0x5c, inverse);
        i += 1;
    }
}

// Typed from 00d0ceb0
#[allow(clippy::cast_possible_truncation)]
pub fn hk_ls_toi_check_final_validity_of_critical_constraints(
    e: &mut Engine,
    result: u32,
    context: u32,
    records: u32,
    conversion_info: u32,
    out_records: u32,
) -> u32 {
    let mut all_fine = 1u8;
    let stopped = e.mem.i32(records + 4) > 0
        && e.with_stack(0x400, |e, velocities| {
            let mut i = 0;
            while i < e.mem.i32(records + 4) {
                let record = e.mem.u32(records) + 12 * i as u32;
                let instance = e.mem.u32(record);
                if e.mem.u8(instance + INSTANCE_PRIORITY) == 5 {
                    let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_f6f0, crate::havok::island_solver::hkpsolvergettoivelocities_vector::hk_solve_get_toi_violating_constraint_velocity(e,crate::word_as(e.mem.u32(context + 4)),crate::word_as(e.mem.u32(record + 4)),crate::word_as(e.mem.u32(context + 0xc)),crate::word_as(0x100u32),crate::word_as(velocities)); registers e.mem.u32(context + 4),
                                e.mem.u32(record + 4),
                                e.mem.u32(context + 0xc),
                                0x100u32,
                                velocities)
                        .i32();
                    let scale = x87_quiet(e.mem.f32(e.mem.u32(context) + 8));
                    let worst = typed_call!(crate::havok::FAMILY, 0x00d0_bd30, crate::havok::world_simulation::hk_ls_are_velocities_ok(e,
                        scale,
                        record,
                        velocities.addr(),
                        count,
                        conversion_info); inline);
                    if worst >= 0 {
                        if out_records == 0 {
                            return true;
                        }
                        all_fine = 0;
                        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                        let capacity = e.mem.u32(out_records + 8) & 0x3fff_ffff;
                        if e.mem.u32(out_records + 4) == capacity {
                            let allocator = e.mem.u32(router + 0x10);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(allocator), crate::word_as(out_records), crate::word_as(0xcu32)));
                        }
                        let size = e.mem.u32(out_records + 4);
                        let element = e.mem.u32(out_records) + 12 * size;
                        e.mem.set_u32(out_records + 4, size + 1);
                        e.mem.set_u32(element, instance);
                        let data = e.mem.u32(instance + INSTANCE_DATA);
                        let kind = e.vcall(data, 0x20, &args![]).u32();
                        let (second, third) = if kind == 0xb {
                            let block = e.mem.u32(e.mem.u32(instance + INSTANCE_DATA) + 0x28);
                            let second =
                                ((worst as u32) << 5).wrapping_add(block).wrapping_add(0x30);
                            let block = e.mem.u32(e.mem.u32(instance + INSTANCE_DATA) + 0x28);
                            let stride = e.mem.u8(block + 0xa) as i32;
                            let by_index = stride.wrapping_mul(worst as i16 as i32) as u32;
                            let third = (e.mem.u16(block + 6) as u32)
                                .wrapping_shl(5)
                                .wrapping_add(by_index.wrapping_add(block))
                                .wrapping_add(0x30);
                            (second, third)
                        } else {
                            (0, 0)
                        };
                        e.mem.set_u32(element + 4, second);
                        e.mem.set_u32(element + 8, third);
                    }
                }
                i += 1;
            }
            false
        });

    e.mem.set_u8(result, if stopped { 0 } else { all_fine });
    result
}

// Typed from 00d0d020
pub fn new(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    world: u32,
) -> Ptr<HkpContinuousSimulation> {
    let this_address = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_87c0,
        crate::havok::methods::hkp_simulation_construct(
            e,
            crate::word_as(this),
            crate::word_as(world)
        )
    );
    e.set(this, HkpContinuousSimulation::vtable, SIMULATION_VTABLE);
    e.set(this, HkpContinuousSimulation::event_data, 0);
    e.set(this, HkpContinuousSimulation::event_count, 0);
    e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0000);
    let map = this_address + SIM_ENTITIES_MAP;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = heap_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    e.set(this, HkpContinuousSimulation::byte_10, 1);
    let allocator = heap_allocator(e);
    let manager = e.vcall(allocator, 4, &args![0x10u32]).u32();
    e.mem.set_u16(manager + 4, 0x10);
    let manager = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_fb90,
        crate::havok::lifecycle::hkpdefaulttoiresourcemgr_construct(e, crate::word_as(manager))
    )
    .addr();
    e.set(
        this,
        HkpContinuousSimulation::toi_resource_manager,
        Ptr::new(manager),
    );
    e.set(this, HkpContinuousSimulation::processed_toi_count, 0);
    let wanted = e.mem.i32(world + WORLD_SIZE_OF_TOI_EVENT_QUEUE);
    let allocator = heap_allocator(e);
    let capacity = (e.get(this, HkpContinuousSimulation::event_capacity) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let reserve = if wanted >= doubled { wanted } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(this_address + SIM_EVENT_ARRAY),
                crate::word_as(reserve),
                crate::word_as(TOI_EVENT_SIZE)
            )
        );
    }
    this
}

// Typed from 00d0d150
pub fn add_toi_event(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, output: u32, entry: u32) {
    let size = e.get(this, HkpContinuousSimulation::event_count);
    let capacity = e.get(this, HkpContinuousSimulation::event_capacity) & 0x3fff_ffff;
    if size as u32 == capacity {
        e.with_stack(0x220 + 0x10, |e, raw| {
            let frame = (raw.addr() + 0xf) & !0xf;
            let stream = frame + 0x14;
            let text_buffer = frame + 0x20;
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1600,
                crate::havok::methods::hk_err_stream_construct(
                    e,
                    crate::word_as(stream),
                    crate::word_as(text_buffer),
                    0x200u32
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(stream),
                    crate::word_as(TOI_QUEUE_FULL_TEXT)
                )
            );
            let error_object = e.mem.u32(ERROR_OBJECT);
            e.vcall(
                error_object,
                0xc,
                &args![
                    1u32,
                    0xf032_3454u32,
                    text_buffer,
                    ERROR_SOURCE_NAME,
                    0x43bu32
                ],
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
            );
        });
        return;
    }
    let data = e.get(this, HkpContinuousSimulation::event_data);
    e.set(this, HkpContinuousSimulation::event_count, size + 1);
    let event = data + size as u32 * TOI_EVENT_SIZE;
    e.mem.set_f32(event + 0x18, 0.0);
    e.mem.set_f32(event + 0x1c, 0.0);
    e.mem.set_u32(
        event + EVENT_TIME,
        x87_quiet_bits(e.mem.u32(output + OUTPUT_TOI_TIME)),
    );
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
    let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
    let quality_byte = e
        .mem
        .u8(dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c34));
    e.mem.set_u8(event + EVENT_QUALITY_BYTE, quality_byte);
    e.mem.set_u32(
        event + EVENT_SEPARATING_VELOCITY,
        x87_quiet_bits(e.mem.u32(output + OUTPUT_SEPARATING_VELOCITY)),
    );
    let contact_point = e.mem.bytes(output + OUTPUT_CONTACT_POINT, 32);
    e.mem.write(event + EVENT_CONTACT_POINT, &contact_point);
    let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
    let body_a =
        collidable_a.wrapping_add(e.mem.i8(collidable_a + COLLIDABLE_OWNER_OFFSET) as i32 as u32);
    e.mem.set_u32(event + EVENT_ENTITY_A, body_a);
    let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
    let body_b =
        collidable_b.wrapping_add(e.mem.i8(collidable_b + COLLIDABLE_OWNER_OFFSET) as i32 as u32);
    e.mem.set_u32(event + EVENT_ENTITY_B, body_b);
    for k in 0..5 {
        let word = e.mem.u32(output + OUTPUT_PROPERTIES + 4 * k);
        e.mem.set_u32(event + EVENT_PROPERTIES + 4 * k, word);
    }
    let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
    e.mem.set_u32(event + EVENT_CONTACT_MANAGER, manager);
    for k in 0..7 {
        let word = e.mem.u32(output + OUTPUT_PROPERTIES + 0x14 + 4 * k);
        e.mem.set_u32(event + EVENT_PROPERTIES + 0x14 + 4 * k, word);
    }
}

// Typed from 00d0d2c0
pub fn hk_ls_collect_agent_entries_to_process(
    e: &mut Engine,
    entity: u32,
    min_quality: i32,
    time: f32,
    flags: u32,
    output: u32,
) {
    e.with_stack(0x1c, |e, frame| {
        let local = frame.addr() + 0x10;
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_8260, crate::havok::linear_casting::hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(e,crate::word_as(entity + CONTINUOUS_ENTITY_COLLIDABLE),crate::word_as(local)));
        let mut i = 0;
        while e.mem.i32(local + 4) > i {
            let pair = e.mem.u32(local) + 8 * i as u32;
            let entry = e.mem.u32(pair);
            if min_quality <= e.mem.u8(entry + ENTRY_QUALITY_INDEX) as i32 {
                let collidable = e.mem.u32(pair + 4);
                let other = collidable
                    .wrapping_add(e.mem.i8(collidable + COLLIDABLE_OWNER_OFFSET) as i32 as u32);
                let mut collect = true;
                if e.mem.u8(other + CONTINUOUS_ENTITY_MOTION_TYPE) != 5 {
                    let slot = e.mem.u32(flags) + e.mem.u16(other + ENTITY_STORAGE_INDEX) as u32;
                    let state = e.mem.u8(slot);
                    if state >= 8 {
                        collect = false;
                    } else if state == 0 {
                        e.mem.set_u8(slot, 1);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1510, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_lerp2(e,crate::word_as(other + ENTITY_SWEPT_TRANSFORM),crate::word_as(x87_quiet(time)),crate::word_as(other + CONTINUOUS_ENTITY_MOTION_STATE)));
                    }
                }
                if collect {
                    push_word_grow(e, output, entry);
                }
            }
            i += 1;
        }
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(8));
        }
    });
}

// Typed from 00d0d3f0
pub fn collide_entities_broad_phase_continuous(
    e: &mut Engine,
    entities: u32,
    n: i32,
    world: u32,
    export_flag: u32,
) {
    if n == 0 {
        return;
    }
    profile_record_pair(e, PROFILE_LT_BROAD_PHASE, PROFILE_ST_GATHER_AABBS);

    e.with_stack(0x48, |e, frame| {
        let added = frame.addr() + 0x38;
        let removed = frame.addr() + 0x28;
        let pair_capacity = e.mem.u32(world + WORLD_BROAD_PHASE_UPDATE_SIZE);
        for array in [added, removed] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        let added_top = stack_alloc(e, pair_capacity.wrapping_mul(8));
        e.mem.set_u32(added + 8, pair_capacity | 0x8000_0000);
        e.mem.set_u32(added, added_top);
        let pair_capacity = e.mem.u32(world + WORLD_BROAD_PHASE_UPDATE_SIZE);
        let removed_top = stack_alloc(e, pair_capacity.wrapping_mul(8));
        e.mem.set_u32(removed, removed_top);
        e.mem.set_u32(removed + 8, pair_capacity | 0x8000_0000);
        let aabbs = stack_alloc(e, (n as u32) << 5);
        let handles = stack_alloc(e, (n as u32) << 2);
        gather_aabbs(e, entities, n, world, aabbs, handles);
        profile_record(e, PROFILE_ST_3AXIS_SWEEP);
        let broad_phase = e.mem.u32(world + CONTINUOUS_WORLD_BROAD_PHASE);
        broad_phase_lock(e, broad_phase);
        e.vcall(broad_phase, 0x2c, &args![handles, aabbs, n, added, removed]);
        let broad_phase = e.mem.u32(world + CONTINUOUS_WORLD_BROAD_PHASE);
        broad_phase_unlock(e, broad_phase);
        stack_release(e, handles);
        stack_release(e, aabbs);
        if e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4)) > 0 {
            profile_record(e, PROFILE_ST_REMOVE_DUP);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_7130, crate::havok::transform_and_triangle::hkptypedbroadphasedispatcher_dispatch::hkp_typed_broad_phase_dispatcher_remove_duplicates(e,crate::word_as(added),crate::word_as(removed)));
        }
        if export_flag != 0 {
            profile_record(e, PROFILE_TT_WAIT_FOR_EXPORT);
            loop {
                if e.mem.u8(export_flag) == 1 {
                    break;
                }
                if e.mem.u8(export_flag) == 2 {
                    break;
                }
            }
            profile_record(e, PROFILE_END);
        }
        if e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4)) > 0 {
            profile_record(e, PROFILE_ST_REMOVE_AGENTS);
            let island = e.mem.u32(e.mem.u32(entities) + ENTITY_SIMULATION_ISLAND);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_11d0,
                crate::havok::hkpworld_b::lock_island_for_constraint_update(
                    e,
                    crate::word_as(world),
                    crate::word_as(island)
                )
            );
            let dispatcher = e.mem.u32(world + WORLD_BROAD_PHASE_DISPATCHER);
            let removed_data = e.mem.u32(removed);
            let removed_size = e.mem.u32(removed + 4);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_70f0,
                crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_remove_pairs(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(removed_data),
                    crate::word_as(removed_size)
                )
            );
            let added_size = e.mem.u32(added + 4);
            let allocator = heap_allocator(e);
            let accepted = e.vcall(allocator, 0x24, &args![added_size << 10]).u8() != 0;
            if accepted {
                profile_record(e, PROFILE_ST_ADD_AGENTS);
                let filter = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_FILTER);
                let filter_part = if filter != 0 { filter + 8 } else { 0 };
                let dispatcher = e.mem.u32(world + WORLD_BROAD_PHASE_DISPATCHER);
                let added_data = e.mem.u32(added);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cf_7080,
                    crate::havok::inertia_vectors::hkp_typed_broad_phase_dispatcher_add_pairs(
                        e,
                        crate::word_as(dispatcher),
                        crate::word_as(added_data),
                        crate::word_as(added_size),
                        crate::word_as(filter_part)
                    )
                );
            }
            let island = e.mem.u32(e.mem.u32(entities) + ENTITY_SIMULATION_ISLAND);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1210,
                crate::havok::hkpworld_b::unlock_island_for_constraint_update(
                    e,
                    crate::word_as(world),
                    crate::word_as(island)
                )
            );
        }
        profile_record(e, PROFILE_LT);

        for (array, top) in [(removed, removed_top), (added, added_top)] {
            if e.mem.u32(array) == top {
                e.mem.set_u32(array + 4, 0);
            }
            stack_release(e, top);
            let capacity = e.mem.u32(array + 8);
            e.mem.set_u32(array + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(array);
                heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(8));
            }
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
    });
}

// Typed from 00d0d8b0
pub fn collide_island_narrow_phase_continuous(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    island: u32,
    input: u32,
) {
    profile_record(e, PROFILE_TT_NARROW_PHASE);
    e.with_stack(0x30b0, |e, output| {
        let output = output.addr();
        e.mem.set_u32(
            output + OUTPUT_TOI_TIME,
            x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
        );
        e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
        e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
        e.mem.set_u32(output + 4, island);
        let mut sector = 0;
        while sector < e.mem.i32(island + ISLAND_SECTOR_COUNT) {
            let start = e
                .mem
                .u32(e.mem.u32(island + ISLAND_SECTORS) + 4 * sector as u32);
            sector += 1;
            let end = if sector == e.mem.i32(island + ISLAND_SECTOR_COUNT) {
                e.mem.u32(island + ISLAND_BYTES_USED).wrapping_add(start)
            } else {
                start + 0x200
            };
            let mut entry = start;
            while entry < end {
                let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                let dispatcher = e.mem.u32(input);
                let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
                let quality_info = dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c20);
                e.mem.set_u32(input + 0x60, quality_info);
                e.mem.set_u32(
                    output + OUTPUT_TOI_TIME,
                    x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
                );
                let creation = e.mem.u32(quality_info + 0x10);
                e.mem.set_u32(input + 0x14, creation);
                e.mem.set_u32(output, output + 0x10);
                e.mem.set_u32(output + OUTPUT_EXTRA, 0);
                let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_edd0, crate::havok::agents::process_agent(e, crate::word_as(entry), crate::word_as(input), crate::word_as(output)); words entry, input, output; unused manager);
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    return;
                }
                if e.mem.u32(output) != output + 0x10 {
                    let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                    e.vcall(
                        manager,
                        0x18,
                        &args![collidable_a, collidable_b, input, output],
                    );
                }
                if time_was_set(e, output) {
                    typed_call!(crate::havok::FAMILY, 0x00d0_d150, crate::havok::world_simulation::add_toi_event(e, this, output, entry); inline);
                }
                entry = entry.wrapping_add(e.mem.u8(entry + 3) as u32);
            }
        }
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d0daa0
pub fn prepare_collision_pair(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr, third: Ptr) {
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    let start = x87_quiet_bits(e.global::<u32>(0x0104_da48));
    e.mem.set_u32(third.wrapping_add(0x3030), start);
    e.mem.set_u32(third.wrapping_add(0x3080), 0);
    let list = third.wrapping_add(0x10);
    e.mem.set_u32(third, list);
    let offset = (i32::from(e.mem.i8(first.wrapping_add(0xc))) << 6) as u32;
    let base = e.mem.u32(second);
    let record = offset.wrapping_add(base).wrapping_add(0x1c20);
    e.mem.set_u32(second.wrapping_add(0x60), record);
    let word = e.mem.u32(record.wrapping_add(0x10));
    e.mem.set_u32(second.wrapping_add(0x14), word);
    let owner = e.mem.u32(first.wrapping_add(8));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_edd0, crate::havok::agents::process_agent(e, crate::word_as(first), crate::word_as(second), crate::word_as(third)); words first, second, third; unused owner);
    if e.global::<u32>(0x0126_9200) != 1 {
        if e.mem.u32(third) != list {
            let object = e.mem.u32(first.wrapping_add(8));
            let second_word = e.mem.u32(first.wrapping_add(0x14));
            let first_word = e.mem.u32(first.wrapping_add(0x10));
            e.vcall(object, 0x18, &args![first_word, second_word, second, third]);
        }
        let value = x87_load32(e.mem.u32(third.wrapping_add(0x3030)));
        let limit: f64 = e.global(0x0104_e138);

        if value != limit {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_d150,
                crate::havok::world_simulation::add_toi_event(
                    e,
                    crate::word_as(this),
                    crate::word_as(third),
                    crate::word_as(first)
                )
            );
        }
    }
}

// Typed from 00d0db40
pub fn collide_entities_of_one_island_narrow_phase_continuous_toi_only(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
    input: u32,
    map: u32,
) {
    let first = e.mem.u32(entities);
    let island = e.mem.u32(first + ENTITY_SIMULATION_ISLAND);
    let island_size = e.mem.u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT);
    let flags = stack_alloc(e, island_size);
    let flags_capacity = island_size | 0x8000_0000;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1280,
        crate::dispatch::forward::hk_string_mem_set(
            e,
            crate::word_as(flags),
            crate::word_as(0u32),
            crate::word_as(island_size)
        )
    );
    e.with_stack(0x30c8, |e, output| {
        let output = output.addr();
        e.mem.set_u32(
            output + OUTPUT_TOI_TIME,
            x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
        );
        e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
        e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
        e.mem.set_u32(output + 4, island);
        profile_record(e, PROFILE_TT_NARROW_PHASE_TOI);
        let local = e.mem.alloc(12);
        let mut i = 0;
        'bodies: while i < count {
            let body = e.mem.u32(entities + 4 * i as u32);
            let storage_index = e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
            e.mem.set_u8(flags + storage_index, 1);
            e.mem.set_u32(local, 0);
            e.mem.set_u32(local + 4, 0);
            e.mem.set_u32(local + 8, 0x8000_0000);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_8260, crate::havok::linear_casting::hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(e,crate::word_as(body + CONTINUOUS_ENTITY_COLLIDABLE),crate::word_as(local)));
            let mut j = 0;
            while j < e.mem.i32(local + 4) {
                let pair = e.mem.u32(local) + 8 * j as u32;
                let other_collidable = e.mem.u32(pair + 4);
                let other = other_collidable.wrapping_add(
                    e.mem.i8(other_collidable + COLLIDABLE_OWNER_OFFSET) as i32 as u32,
                );
                let skip = e.mem.u32(other + ENTITY_SIMULATION_ISLAND) == island
                    && e.mem
                        .u8(flags + e.mem.u16(other + ENTITY_STORAGE_INDEX) as u32)
                        != 0;
                if !skip {
                    let entry = e.mem.u32(pair);
                    let world = e.get(this, HkpContinuousSimulation::world).addr();
                    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
                    let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
                    let quality_base = dispatcher.wrapping_add(quality as u32);
                    if e.mem.u32(quality_base + 0x1c30) != 0 && e.mem.u8(quality_base + 0x1c34) == 0
                    {
                        e.mem.set_u32(
                            output + OUTPUT_TOI_TIME,
                            x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
                        );
                        e.mem.set_u32(output, output + 0x10);
                        e.mem.set_u32(output + OUTPUT_EXTRA, 0);
                        let input_dispatcher = e.mem.u32(input);
                        let quality_info = input_dispatcher
                            .wrapping_add(
                                ((e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6) as u32,
                            )
                            .wrapping_add(0x1c20);
                        e.mem.set_u32(input + 0x60, quality_info);
                        let creation = e.mem.u32(quality_info + 0x10);
                        e.mem.set_u32(input + 0x14, creation);
                        let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_edd0, crate::havok::agents::process_agent(e, crate::word_as(entry), crate::word_as(input), crate::word_as(output)); words entry, input, output; unused manager);
                        if e.global::<u32>(ABORT_FLAG) == 1 {
                            release_array(e, local, 8);
                            break 'bodies;
                        }
                        if e.mem.u32(output) != output + 0x10 {
                            let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                            let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                            let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                            e.vcall(
                                manager,
                                0x18,
                                &args![collidable_a, collidable_b, input, output],
                            );
                        }
                        if time_was_set(e, output) {
                            typed_call!(crate::havok::FAMILY, 0x00d0_d150, crate::havok::world_simulation::add_toi_event(e, this, output, entry); inline);
                        }
                    } else {
                        let uid = e.mem.u32(body + ENTITY_UID);
                        let known = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(uid),crate::word_as(0u32)); registers map, uid, 0u32).u32();
                        if known == 0 {
                            e.call(CONTINUOUS_ADD_REFERENCE, &args![body]);
                            let uid = e.mem.u32(body + ENTITY_UID);
                            let allocator = heap_allocator(e);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(uid),crate::word_as(body)));
                        }
                    }
                }
                j += 1;
            }
            release_array(e, local, 8);
            i += 1;
        }
        e.mem.free(local);
    });
    profile_record(e, PROFILE_END);
    stack_release(e, flags);
    if (flags_capacity as i32) >= 0 {
        heap_free(e, flags, flags_capacity & 0x3fff_ffff);
    }
}

// Typed from 00d0de70
pub fn collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    input: u32,
    map: u32,
) {
    profile_record(e, PROFILE_TT_RECOLLIDE_PSI);
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, world);
    let visited = e.mem.alloc(12);
    e.mem.set_u32(visited, 0);
    e.mem.set_u32(visited + 4, 0);
    e.mem.set_u32(visited + 8, 0xffff_ffff);
    let allocator = heap_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(visited),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    let pairs = e.mem.alloc(12);
    e.mem.set_u32(pairs, 0);
    e.mem.set_u32(pairs + 4, 0);
    e.mem.set_u32(pairs + 8, 0x8000_0000);
    let mut slot = map_first_used(e, map);
    while slot <= e.mem.i32(map + 8) {
        let body = e.mem.u32(e.mem.u32(map) + 8 * slot as u32 + 4);
        let entries = e
            .call(
                ENTRIES_DETERMINISTIC_UNCHECKED,
                &args![body + CONTINUOUS_ENTITY_COLLIDABLE],
            )
            .u32();
        let entry_count = e.mem.i32(entries + 4);
        let mut j = 0;
        while j < entry_count {
            let entry = e.mem.u32(e.mem.u32(entries) + 8 * j as u32);
            let seen = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(visited),crate::word_as(entry),crate::word_as(0u32)); registers visited, entry, 0u32)
                .u32();
            if seen == 0 {
                let quality = (e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6;
                let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
                let block = dispatcher.wrapping_add(quality as u32).wrapping_add(0x1c20);
                let creation = e.mem.u32(block + 0x10);
                let byte = e.mem.u8(block + 0x14);
                let at_rest = 0.0f32 == e.mem.f32(body + ENTITY_INV_DELTA_TIME);
                if creation == 0 || (byte != 0 && at_rest) {
                    let mut island = e.mem.u32(body + ENTITY_SIMULATION_ISLAND);
                    if e.mem.u8(body + CONTINUOUS_ENTITY_MOTION_TYPE) == 5 {
                        let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                        let body_b = collidable_b.wrapping_add(
                            e.mem.i8(collidable_b + COLLIDABLE_OWNER_OFFSET) as i32 as u32,
                        );
                        let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                        let body_a = collidable_a.wrapping_add(
                            e.mem.i8(collidable_a + COLLIDABLE_OWNER_OFFSET) as i32 as u32,
                        );
                        let other = body_b ^ body_a ^ body;
                        island = e.mem.u32(other + ENTITY_SIMULATION_ISLAND);
                    }
                    let allocator = heap_allocator(e);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(visited),crate::word_as(allocator),crate::word_as(entry),crate::word_as(0u32)));
                    push_pair_grow(e, pairs, entry, island);
                }
            }
            j += 1;
        }
        e.call(CONTINUOUS_REMOVE_REFERENCE, &args![body]);
        slot = map_next_used(e, map, slot);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(map)));
    let pair_count = e.mem.i32(pairs + 4);
    if pair_count > 0 {
        e.with_stack(0x30c8, |e, output| {
            let output = output.addr();
            let mut k = 0;
            while k < pair_count {
                let pair = e.mem.u32(pairs) + 8 * k as u32;
                let entry = e.mem.u32(pair);
                let island = e.mem.u32(pair + 4);
                e.mem.set_u32(output + OUTPUT_PROPERTIES, 0);
                e.mem.set_u32(output + OUTPUT_PROPERTIES + 4, 0);
                e.mem.set_u32(output + 4, island);
                e.mem.set_u32(
                    output + OUTPUT_TOI_TIME,
                    x87_quiet_bits(e.mem.u32(TOI_TIME_NOT_SET)),
                );
                e.mem.set_u32(output, output + 0x10);
                e.mem.set_u32(output + OUTPUT_EXTRA, 0);
                let dispatcher = e.mem.u32(input);
                let quality_info = dispatcher
                    .wrapping_add(((e.mem.i8(entry + ENTRY_QUALITY_INDEX) as i32) << 6) as u32)
                    .wrapping_add(0x1c20);
                e.mem.set_u32(input + 0x60, quality_info);
                let creation = e.mem.u32(quality_info + 0x10);
                e.mem.set_u32(input + 0x14, creation);
                let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_edd0, crate::havok::agents::process_agent(e, crate::word_as(entry), crate::word_as(input), crate::word_as(output)); words entry, input, output; unused manager);
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    return;
                }
                if e.mem.u32(output) != output + 0x10 {
                    let manager = e.mem.u32(entry + ENTRY_CONTACT_MANAGER);
                    let collidable_a = e.mem.u32(entry + ENTRY_COLLIDABLE_A);
                    let collidable_b = e.mem.u32(entry + ENTRY_COLLIDABLE_B);
                    e.vcall(
                        manager,
                        0x18,
                        &args![collidable_a, collidable_b, input, output],
                    );
                }
                k += 1;
            }
        });
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, world);
    profile_record(e, PROFILE_END);
    let capacity = e.mem.u32(pairs + 8);
    e.mem.set_u32(pairs + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(pairs);
        heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(8));
    }
    e.mem.free(pairs);
    let allocator = heap_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(visited),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words visited);
    e.mem.free(visited);
}

// Typed from 00d0e210
pub fn handle_simple_toi(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    world: u32,
    event: u32,
    _unused_1: u32,
    time: f32,
) {
    profile_record(e, PROFILE_TT_SIMPLE_TOI);
    let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, simulation_world);
    e.with_stack(0x30, |e, block| {
        let first = block.addr();
        let second = first + 0xc;
        e.mem.set_u32(first, first + 0x18);
        e.mem.set_u32(first + 4, 0);
        e.mem.set_u32(first + 8, 0x8000_0002);
        let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
        e.vcall(manager, 0x48, &args![event, x87_quiet(time), first]);
        e.mem.set_u32(second, first + 0x20);
        e.mem.set_u32(second + 4, 0);
        e.mem.set_u32(second + 8, 0x8000_0002);
        for slot in [EVENT_ENTITY_A, EVENT_ENTITY_B] {
            let body = e.mem.u32(event + slot);
            if e.mem.u8(body + ENTITY_QUALITY_TYPE) == 3 {
                let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1d50, crate::havok::strings_and_transforms::hkswepttransformutil_motion_freeze::hk_swept_transform_util_freeze_motion_state(e,crate::word_as(event_time),crate::word_as(body + CONTINUOUS_ENTITY_MOTION_STATE)));
                let collision_input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0ea0, crate::havok::world_utilities::hkpworldagentutil_sdk::hkp_world_agent_util_invalidate_tim(e,crate::word_as(body),crate::word_as(collision_input)));
                let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
                while i >= 0 {
                    let queued = e.get(this, HkpContinuousSimulation::event_data)
                        + i as u32 * TOI_EVENT_SIZE;
                    if e.mem.u32(queued + EVENT_ENTITY_A) == body
                        || e.mem.u32(queued + EVENT_ENTITY_B) == body
                    {
                        notify_event_island(e, queued);
                        remove_event_at(e, this, i);
                    }
                    i -= 1;
                }
                continuous_push_word(e, second, body);
            }
        }
        notify_event_island(e, event);
        let moved = e.mem.u32(second + 4);
        if moved != 0 {
            let collision_input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
            let this_address = this.addr();
            let bodies = e.mem.u32(second);
            e.vcall(
                this_address,
                0x3c,
                &args![
                    bodies,
                    moved,
                    collision_input,
                    this_address + SIM_ENTITIES_MAP
                ],
            );
        }
        for array in [second, first] {
            let capacity = e.mem.u32(array + 8);
            e.mem.set_u32(array + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(array);
                heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(4));
            }
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
    });
    let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, simulation_world);
    profile_record(e, PROFILE_END);
}

// Typed from 00d0e4b0
#[allow(clippy::too_many_arguments)]
pub fn hk_ls_toi_activate_entities_and_check_constraints(
    e: &mut Engine,
    input: u32,
    min_priority: i32,
    time: f32,
    entities: u32,
    flags: u32,
    new_entities: u32,
    constraints: u32,
) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let saved_top = e.mem.u32(router);
    e.mem.set_u32(router, saved_top + 0x1000);

    e.with_stack(0x50 + 0x10, |e, raw| {
        let collected = ((raw.addr() + 0xf) & !0xf) + 0x30;
        e.mem.set_u32(collected, saved_top);
        e.mem.set_u32(collected + 4, 0);
        e.mem.set_u32(collected + 8, 0x8000_03e8);
        let mut i = 0;
        while i < e.mem.i32(entities + 4) {
            let body = e.mem.u32(e.mem.u32(entities) + 4 * i as u32);
            let slot = e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
            if e.mem.u8(slot) == 0 {
                e.mem.set_u8(slot, 1);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1510, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_lerp2(e,crate::word_as(body + ENTITY_SWEPT_TRANSFORM),crate::word_as(x87_quiet(time)),crate::word_as(body + CONTINUOUS_ENTITY_MOTION_STATE)));
            }
            let slot = e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
            e.mem.set_u8(slot, 8);
            typed_call!(crate::havok::FAMILY, 0x00d0_d2c0, crate::havok::world_simulation::hk_ls_collect_agent_entries_to_process(e, body, min_priority, time, flags, collected); inline);
            i += 1;
        }
        let old_start = e.mem.u32(input + 0x50);
        let old_end = e.mem.u32(input + 0x54);
        let old_delta = e.mem.u32(input + 0x58);
        let old_inverse = e.mem.u32(input + 0x5c);
        e.mem.set_u32(input + 0x54, x87_quiet_bits(time.to_bits()));
        let delta = crate::native::to_float(time as f64 - e.mem.f32(input + 0x50) as f64);
        e.mem.set_u32(input + 0x58, x87_quiet_bits(delta.to_bits()));
        let inverse = if 0.0 < delta {
            crate::native::to_float(1.0 / delta as f64)
        } else {
            0.0
        };
        e.mem.set_f32(input + 0x5c, inverse);
        let first_body = e.mem.u32(e.mem.u32(entities));
        let simulation = e
            .mem
            .u32(e.mem.u32(first_body + CONTINUOUS_ENTITY_WORLD) + CONTINUOUS_WORLD_SIMULATION);
        let island = e.mem.u32(first_body + ENTITY_SIMULATION_ISLAND);
        let flagged_simulation = (simulation & 0xffff_ff00) | 1;
        let collected_data = e.mem.u32(collected);
        let collected_size = e.mem.u32(collected + 4);
        e.vcall(
            simulation,
            0x48,
            &args![
                collected_data,
                collected_size,
                input,
                island,
                flagged_simulation
            ],
        );
        e.mem.set_u32(input + 0x50, old_start);
        e.mem.set_u32(input + 0x54, old_end);
        e.mem.set_u32(input + 0x58, old_delta);
        e.mem.set_u32(input + 0x5c, old_inverse);
        if saved_top == e.mem.u32(collected) {
            e.mem.set_u32(collected + 4, 0);
        }
        stack_release(e, saved_top);
        let capacity = e.mem.u32(collected + 8);
        e.mem.set_u32(collected + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(collected);
            heap_free(e, data, (capacity & 0x3fff_ffff).wrapping_mul(4));
        }
    });
    let mut k = 0;
    while k < e.mem.i32(entities + 4) {
        let body = e.mem.u32(e.mem.u32(entities) + 4 * k as u32);
        let slot = e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
        e.mem.set_u8(slot, 0x10);
        let master_count = e.mem.u16(body + ENTITY_MASTER_CONSTRAINT_COUNT) as u32;
        for j in 0..master_count {
            let internal = e.mem.u32(body + ENTITY_MASTER_CONSTRAINTS) + 0x30 * j;
            toi_visit_constraint(
                e,
                internal,
                body,
                min_priority,
                time,
                flags,
                new_entities,
                constraints,
            );
        }
        let constraints_before = e.mem.i32(constraints + 4);
        let entities_before = e.mem.i32(new_entities + 4);
        let slave_count = e.mem.i32(body + ENTITY_SLAVE_CONSTRAINT_COUNT);
        for m in 0..slave_count {
            let instance = e
                .mem
                .u32(e.mem.u32(body + ENTITY_SLAVE_CONSTRAINTS) + 4 * m as u32);
            let internal = e.mem.u32(instance + INSTANCE_INTERNAL);
            toi_visit_constraint(
                e,
                internal,
                body,
                min_priority,
                time,
                flags,
                new_entities,
                constraints,
            );
        }
        let added = e.mem.i32(constraints + 4) - constraints_before;
        if added > 1 {
            let start = e.mem.u32(constraints) + 4 * constraints_before as u32;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_7d00, crate::havok::world_simulation::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, crate::word_as(start), crate::word_as(0u32), crate::word_as(added - 1), crate::word_as(COMPARE_CONSTRAINTS)));
        }
        let added = e.mem.i32(new_entities + 4) - entities_before;
        if added > 1 {
            let start = e.mem.u32(new_entities) + 4 * entities_before as u32;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_7d00, crate::havok::world_simulation::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, crate::word_as(start), crate::word_as(0u32), crate::word_as(added - 1), crate::word_as(COMPARE_ENTITIES)));
        }
        k += 1;
    }
}

// Typed from 00d0e9c0
pub fn handle_all_tois_till(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, time: f32) -> u32 {
    e.with_stack(0x90, |e, scratch| {
        let result_byte = scratch.addr();
        let rotate_normal = scratch.addr() + 4;
        let copy = scratch.addr() + 0x10;
        loop {
            let locked_world = e.get(this, HkpContinuousSimulation::world).addr();
            world_lock(e, locked_world);
            loop {
                let mut best_time = x87_quiet(time);
                let world = e.get(this, HkpContinuousSimulation::world).addr();
                let rotate = x87_quiet(e.mem.f32(world + WORLD_ROTATE_NORMAL));
                e.mem.set_f32(rotate_normal, rotate);
                let mut best: i32 = -1;
                let events = e.get(this, HkpContinuousSimulation::event_data);
                let mut best_event = 0u32;
                let count = e.get(this, HkpContinuousSimulation::event_count);
                for i in 0..count {
                    let event = events + i as u32 * TOI_EVENT_SIZE;
                    let event_time = e.mem.f32(event + EVENT_TIME);
                    if best_time > event_time {
                        best = i;
                        best_time = x87_quiet(event_time);
                        best_event = event;
                    } else if best_time == event_time && best != -1 {
                        let first = e.mem.u32(e.mem.u32(event + EVENT_ENTITY_A) + ENTITY_UID);
                        let second = e.mem.u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_UID);
                        let best_first = e
                            .mem
                            .u32(e.mem.u32(best_event + EVENT_ENTITY_A) + ENTITY_UID);
                        let best_second = e
                            .mem
                            .u32(e.mem.u32(best_event + EVENT_ENTITY_B) + ENTITY_UID);
                        if first < best_first || (first == best_first && second < best_second) {
                            best = i;
                            best_time = x87_quiet(event_time);
                            best_event = event;
                        }
                    }
                }
                if best < 0 {
                    world_unlock(e, locked_world);
                    return 0;
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_bc20, crate::havok::methods::hkpcontinuoussimulation_get_event_flags(e, crate::word_as(result_byte), crate::word_as(best_event), crate::word_as(rotate_normal)));
                if e.mem.u8(result_byte) == 0 {
                    remove_event_at(e, this, best);
                    continue;
                }
                let bytes = e.mem.bytes(best_event, TOI_EVENT_SIZE);
                e.mem.write(copy, &bytes);
                remove_event_at(e, this, best);
                let event_time = x87_quiet(e.mem.f32(copy + EVENT_TIME));
                e.set(this, HkpContinuousSimulation::float_14, event_time);
                let end = x87_quiet(e.get(this, HkpContinuousSimulation::float_18));
                let delta = crate::native::to_float(end as f64 - event_time as f64);
                let inverse = if delta == 0.0 {
                    0.0
                } else {
                    crate::native::to_float(1.0 / delta as f64)
                };
                let step = [
                    event_time.to_bits(),
                    end.to_bits(),
                    delta.to_bits(),
                    inverse.to_bits(),
                ];
                let world = e.get(this, HkpContinuousSimulation::world).addr();
                let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
                for (k, word) in (0u32..).zip(&step) {
                    e.mem.set_u32(world + WORLD_STEP_INFO + 4 * k, *word);
                    e.mem
                        .set_u32(input + COLLISION_INPUT_STEP_INFO + 4 * k, *word);
                }
                let rotate = e.mem.f32(rotate_normal);
                let this_value = x87_quiet(e.get(this, HkpContinuousSimulation::float_1c));
                let world = e.get(this, HkpContinuousSimulation::world).addr();
                if e.mem.u8(copy + EVENT_QUALITY_BYTE) != 0 {
                    typed_call!(crate::havok::FAMILY, 0x00d0_e210, crate::havok::world_simulation::handle_simple_toi(e,
                        this,
                        world,
                        copy,
                        this_value.to_bits(),
                        rotate); inline);
                } else {
                    e.vcall(this.addr(), 0x44, &args![world, copy, this_value, rotate]);
                }
                let processed = e.get(this, HkpContinuousSimulation::processed_toi_count);
                e.set(
                    this,
                    HkpContinuousSimulation::processed_toi_count,
                    processed.wrapping_add(1),
                );
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    world_unlock(e, locked_world);
                    return 3;
                }
                world_unlock(e, locked_world);
                break;
            }
        }
    })
}

// Typed from 00d0ef40
pub fn collide_internal(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, step_info: u32) {
    profile_record(e, PROFILE_TT_COLLIDE);
    if e.get(this, HkpContinuousSimulation::word_28) != 0 {
        let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
        while i >= 0 {
            let event =
                e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
            notify_event_island(e, event);
            i -= 1;
        }
        e.set(this, HkpContinuousSimulation::event_count, 0);
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    for k in 0..4 {
        let word = e.mem.u32(step_info + 4 * k);
        e.mem.set_u32(world + WORLD_STEP_INFO + 4 * k, word);
    }
    let input = e
        .mem
        .u32(e.get(this, HkpContinuousSimulation::world).addr() + CONTINUOUS_WORLD_COLLISION_INPUT);
    for k in 0..4 {
        let word = e.mem.u32(step_info + 4 * k);
        e.mem
            .set_u32(input + COLLISION_INPUT_STEP_INFO + 4 * k, word);
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    let scaled = (x87_step(e.mem.f32(world + WORLD_VALUE_300) as f64)
        * e.mem.f32(step_info + 8) as f64)
        .value();
    e.mem
        .set_f32(world + WORLD_SCALED_2EC, crate::native::to_float(scaled));
    let scaled = (x87_step(e.mem.i32(world + WORLD_INTEGER_2F4) as f64)
        * e.mem.f32(step_info + 12) as f64)
        .value();
    e.mem
        .set_f32(world + WORLD_SCALED_2F0, crate::native::to_float(scaled));
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, world);
    let islands =
        e.get(this, HkpContinuousSimulation::world).addr() + CONTINUOUS_WORLD_ACTIVE_ISLANDS;
    let mut i = 0;
    while e.mem.i32(islands + 4) > i {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * i as u32);
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        let entities = e.mem.u32(island + ISLAND_ENTITY_DATA);
        let count = e.mem.i32(island + CONTINUOUS_ISLAND_ENTITY_COUNT);
        typed_call!(crate::havok::FAMILY, 0x00d0_d3f0, crate::havok::world_simulation::collide_entities_broad_phase_continuous(e, entities, count, world, 0); inline);
        if e.global::<u32>(ABORT_FLAG) == 1 {
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            world_unlock(e, world);
            profile_record(e, PROFILE_END);
            return;
        }
        i += 1;
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, world);
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_lock(e, world);
    let islands =
        e.get(this, HkpContinuousSimulation::world).addr() + CONTINUOUS_WORLD_ACTIVE_ISLANDS;
    let mut i = 0;
    while e.mem.i32(islands + 4) > i {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * i as u32);
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
        typed_call!(crate::havok::FAMILY, 0x00d0_d8b0, crate::havok::world_simulation::collide_island_narrow_phase_continuous(e, this, island, input); inline);
        if e.global::<u32>(ABORT_FLAG) == 1 {
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            world_unlock(e, world);
            profile_record(e, PROFILE_END);
            return;
        }
        let world = e.get(this, HkpContinuousSimulation::world).addr();
        if e.mem.u32(world + WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT) != 0 {
            profile_record(e, PROFILE_TT_ISLAND_POST_COLLIDE_CB);
            let world = e.get(this, HkpContinuousSimulation::world).addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d01650,
                crate::havok::listeners::world_island_post_collide(
                    e,
                    crate::word_as(world),
                    crate::word_as(island),
                    crate::word_as(step_info)
                )
            );
            profile_record(e, PROFILE_END);
        }
        i += 1;
    }
    let world = e.get(this, HkpContinuousSimulation::world).addr();
    world_unlock(e, world);
    profile_record(e, PROFILE_END);
}

// Typed from 00d0f300
#[allow(clippy::too_many_arguments)]
pub fn hk_ls_localized_solve_toi(
    e: &mut Engine,
    limits: u32,
    solver: u32,
    event: u32,
    manager: u32,
    world: u32,
    bodies: u32,
    flags: u32,
    time: f32,
) -> u32 {
    e.with_stack(0x810, |e, frame| {
        let b = frame.addr();

        let records = b + 0x500;
        let solve_bodies = b + 0x10;
        let manager_bodies = b + 0x40;
        let new_bodies = b + 0x150;
        let constraints = b + 0x260;
        let critical = b + 0x370;
        let counter = b + 0x24;
        let rounds_left = b + 0x28;
        let island_slot = b + 0x2c;
        let saved_top_slot = b + 0x1c;
        let first_slot = b + 0x34;
        let second_slot = b + 0x38;
        let counter_copy = b + 0x3c;
        let flag_byte = b + 0xf;
        let byte_a = b + 0x23;
        let byte_b = b + 0x33;

        e.mem.set_u32(records, b + 0x50c);
        e.mem.set_u32(records + 4, 0);
        e.mem.set_u32(records + 8, 0x8000_0040);
        e.mem.set_u32(counter, 0);
        let first_body = e.mem.u32(event + EVENT_ENTITY_A);
        let island = if e.mem.u8(first_body + CONTINUOUS_ENTITY_MOTION_TYPE) == 5 {
            e.mem
                .u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_SIMULATION_ISLAND)
        } else {
            e.mem.u32(first_body + ENTITY_SIMULATION_ISLAND)
        };
        let island_count = e.mem.u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT);
        e.mem.set_u32(island_slot, island);
        e.mem.set_u32(solve_bodies, 0);
        e.mem.set_u32(solve_bodies + 4, 0);
        e.mem.set_u32(solve_bodies + 8, 0x8000_0000);
        let saved_top = stack_alloc(e, island_count.wrapping_mul(4));
        e.mem.set_u32(solve_bodies + 8, island_count | 0x8000_0000);
        e.mem.set_u32(solve_bodies, saved_top);
        e.mem.set_u32(saved_top_slot, saved_top);

        let event_time = e.mem.f32(event + EVENT_TIME);
        for slot in [EVENT_ENTITY_A, EVENT_ENTITY_B] {
            let body = e.mem.u32(event + slot);
            if e.mem.u8(body + CONTINUOUS_ENTITY_MOTION_TYPE) != 5 {
                let size = e.mem.u32(solve_bodies + 4);
                e.mem.set_u32(e.mem.u32(solve_bodies) + 4 * size, body);
                e.mem.set_u32(solve_bodies + 4, size + 1);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1510, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_lerp2(e,crate::word_as(body + ENTITY_SWEPT_TRANSFORM),crate::word_as(x87_quiet(event_time)),crate::word_as(body + CONTINUOUS_ENTITY_MOTION_STATE)));
                set_body_state(e, flags, body, 2);
            }
        }

        e.mem.set_u32(manager_bodies, b + 0x4c);
        e.mem.set_u32(manager_bodies + 4, 0);
        e.mem.set_u32(manager_bodies + 8, 0x8000_0040);

        let contact_manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
        e.vcall(
            contact_manager,
            0x48,
            &args![event, x87_quiet(time), manager_bodies],
        );

        if e.mem.u32(manager_bodies + 4) == 0 {
            for slot in [EVENT_ENTITY_A, EVENT_ENTITY_B] {
                let body = e.mem.u32(event + slot);
                if e.mem.u8(body + CONTINUOUS_ENTITY_MOTION_TYPE) != 5 {
                    let motion_state = body + CONTINUOUS_ENTITY_MOTION_STATE;
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, crate::word_as(motion_state), crate::word_as(motion_state + 0x70)));
                    let vector = read_vec4(e, motion_state + 0x80);
                    let row_1 = read_vec4(e, motion_state + 0x10);
                    let row_0 = read_vec4(e, motion_state);
                    let row_2 = read_vec4(e, motion_state + 0x20);
                    let base = read_vec4(e, motion_state + 0x50);
                    let result: [f32; 4] = std::array::from_fn(|lane| {
                        let sum = vector[1] * row_1[lane] + vector[0] * row_0[lane];
                        base[lane] - (sum + vector[2] * row_2[lane])
                    });
                    write_vec4(e, motion_state + 0x30, result);
                }
            }
            release_solve_arrays(e, manager_bodies, solve_bodies, records, saved_top_slot);
            return 1;
        }

        let manager_data = e.mem.u32(manager_bodies);
        let first = e.mem.u32(manager_data);
        e.mem.set_u32(first_slot, first);
        if e.mem.i32(manager_bodies + 4) > 1 {
            let second = e.mem.u32(manager_data + 4);
            e.mem.set_u32(second_slot, second);
        } else {
            e.mem.set_u32(second_slot, 0);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_92d0, crate::havok::callbacks::hk_solve_upload(e));
        let data = e.mem.u32(solve_bodies);
        let size = e.mem.u32(solve_bodies + 4);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8670, crate::havok::constraint_tools::hkpconstraintsolversetup_sdk::internal_add_accumulators(e,crate::word_as(solver),crate::word_as(data),crate::word_as(size)));
        e.mem.set_u32(new_bodies, b + 0x15c);
        e.mem.set_u32(new_bodies + 8, 0x8000_0040);
        e.mem.set_u32(constraints + 8, 0x8000_0040);
        e.mem.set_u8(flag_byte, 1);
        e.mem.set_u32(new_bodies + 4, 0);
        e.mem.set_u32(constraints, b + 0x26c);
        e.mem.set_u32(constraints + 4, 0);
        let rounds = e.mem.i32(limits + 0x10);
        e.mem.set_i32(rounds_left, rounds);
        let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);

        if rounds > 0 {
            'rounds: loop {
                e.mem.set_u32(constraints + 4, 0);
                e.mem.set_u32(new_bodies + 4, 0);
                let current = e.mem.u32(counter);
                e.mem.set_u32(counter_copy, current);
                'round: {
                    if e.mem.u8(flag_byte) == 0 {
                        if (current as i32) >= e.mem.i32(records + 4) {
                            break 'round;
                        }
                        e.mem.set_u32(manager_bodies + 4, 0);
                        let min_priority = e.mem.i32(limits);
                        typed_call!(crate::havok::FAMILY, 0x00d0_cb00, crate::havok::world_simulation::hk_ls_toi_check_validity_of_constraints(e,
                            solver,
                            input,
                            records,
                            counter_copy,
                            min_priority,
                            flags,
                            solve_bodies,
                            manager_bodies); inline);
                        if e.mem.u32(manager_bodies + 4) == 0 {
                            break 'round;
                        }
                    }
                    let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                    let min_priority = e.mem.i32(limits);
                    typed_call!(crate::havok::FAMILY, 0x00d0_e4b0, crate::havok::world_simulation::hk_ls_toi_activate_entities_and_check_constraints(e,
                        input,
                        min_priority,
                        event_time,
                        manager_bodies,
                        flags,
                        new_bodies,
                        constraints); inline);
                    e.mem.set_u8(flag_byte, 0);
                    let fits = 'fits: {
                        let data = e.mem.u32(new_bodies);
                        let size = e.mem.u32(new_bodies + 4);
                        let r = e
                            .call(SOLVER_ACCUMULATORS_FIT, &args![byte_b, solver, data, size])
                            .u32();
                        if e.mem.u8(r) == 0 {
                            break 'fits false;
                        }
                        let data = e.mem.u32(constraints);
                        let size = e.mem.u32(constraints + 4);
                        let r = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8470, crate::havok::constraint_tools::hkpconstraintsolversetup_conversion::constraints_fit_buffers(e,crate::word_as(byte_a),crate::word_as(solver),crate::word_as(data),crate::word_as(size)); registers byte_a, solver, data, size)
                            .u32();
                        if e.mem.u8(r) == 0 {
                            break 'fits false;
                        }
                        let record_count = e.mem.i32(records + 4);
                        let constraint_count = e.mem.i32(constraints + 4);
                        if e.mem.i32(limits + 0xc) < constraint_count.wrapping_add(record_count) {
                            break 'fits false;
                        }
                        let result_size = e.mem.i32(bodies + 4);
                        let total = e
                            .mem
                            .i32(new_bodies + 4)
                            .wrapping_add(result_size)
                            .wrapping_add(e.mem.i32(solve_bodies + 4));
                        if e.mem.i32(limits + 4) < total {
                            break 'fits false;
                        }
                        let activated = e.mem.i32(manager_bodies + 4).wrapping_add(result_size);
                        if e.mem.i32(limits + 8) < activated {
                            break 'fits false;
                        }
                        true
                    };
                    if fits {
                        let data = e.mem.u32(new_bodies);
                        let size = e.mem.u32(new_bodies + 4);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8670, crate::havok::constraint_tools::hkpconstraintsolversetup_sdk::internal_add_accumulators(e,crate::word_as(solver),crate::word_as(data),crate::word_as(size)));
                        let data = e.mem.u32(constraints);
                        let size = e.mem.u32(constraints + 4);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8760, crate::havok::constraint_tools::hkpconstraintsolversetup_sdk::internal_add_jacobian_schemas(e,crate::word_as(solver),crate::word_as(data),crate::word_as(size),crate::word_as(records)));
                        let updated = e.mem.u32(counter_copy);
                        e.mem.set_u32(counter, updated);

                        let mut size = e.mem.i32(solve_bodies + 4);
                        let mut i = 0;
                        while i < size {
                            let data = e.mem.u32(solve_bodies);
                            let body = e.mem.u32(data + 4 * i as u32);
                            let slot =
                                e.mem.u32(flags) + e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32;
                            if e.mem.u8(slot) == 0x10 {
                                size -= 1;
                                e.mem.set_i32(solve_bodies + 4, size);
                                if size != i {
                                    let last = e.mem.u32(data + 4 * size as u32);
                                    e.mem.set_u32(data + 4 * i as u32, last);
                                }
                                i -= 1;
                            }
                            i += 1;
                        }

                        let append_at = e.mem.u32(bodies + 4);
                        let allocator = heap_allocator(e);
                        let data = e.mem.u32(manager_bodies);
                        let size = e.mem.u32(manager_bodies + 4);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_1e20, crate::havok::operations::hkvisualdebugger_invoke(e, crate::word_as(bodies), crate::word_as(allocator), crate::word_as(append_at), crate::word_as(data), crate::word_as(size)));
                        let needed = e
                            .mem
                            .i32(new_bodies + 4)
                            .wrapping_add(e.mem.i32(solve_bodies + 4));
                        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                        let allocator = e.mem.u32(router + 0x10);
                        let capacity = (e.mem.u32(solve_bodies + 8) & 0x3fff_ffff) as i32;
                        if capacity < needed {
                            let doubled = capacity.wrapping_add(capacity);
                            let wanted = if needed < doubled { doubled } else { needed };
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(solve_bodies), crate::word_as(wanted), crate::word_as(4u32)));
                        }
                        let mut k = 0;
                        while e.mem.i32(new_bodies + 4) > k {
                            let body = e.mem.u32(e.mem.u32(new_bodies) + 4 * k as u32);
                            if e.mem.u8(body + CONTINUOUS_ENTITY_MOTION_TYPE) != 4 {
                                let size = e.mem.u32(solve_bodies + 4);
                                e.mem.set_u32(e.mem.u32(solve_bodies) + 4 * size, body);
                                e.mem.set_u32(solve_bodies + 4, size.wrapping_add(1));
                            }
                            k += 1;
                        }
                        let constraint_count = e.mem.i32(constraints + 4);
                        typed_call!(crate::havok::FAMILY, 0x00d0_be80, crate::havok::world_simulation::partition_fixed_records(e, records, counter, constraint_count); inline);
                        typed_call!(crate::havok::FAMILY, 0x00d0_c6d0, crate::havok::world_simulation::partition_inactive_records(e, records, counter, flags); inline);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8340, crate::havok::geometry_vectors::sub_solve(e, crate::word_as(solver), crate::word_as(1u32)));
                        if e.mem.u32(constraints + 4) != 0 || e.mem.u32(new_bodies + 4) != 0 {
                            continue 'rounds;
                        }
                        break 'round;
                    }

                    let mut k = 0;
                    while e.mem.i32(manager_bodies + 4) > k {
                        let body = e.mem.u32(e.mem.u32(manager_bodies) + 4 * k as u32);
                        set_body_state(e, flags, body, 8);
                        k += 1;
                    }
                    let mut k = 0;
                    while e.mem.i32(new_bodies + 4) > k {
                        let body = e.mem.u32(e.mem.u32(new_bodies) + 4 * k as u32);
                        set_body_state(e, flags, body, 1);
                        k += 1;
                    }
                    if e.vcall(manager, 0x14, &args![]).u32() == 2 {
                        let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                        let island = e.mem.u32(island_slot);
                        typed_call!(crate::havok::FAMILY, 0x00d0_cde0, crate::havok::world_simulation::hk_ls_backstep_and_freeze_entire_island(e, event_time, island, flags, bodies); inline);
                        invalidate_bodies_and_clear(e, bodies, input);
                        release_array(e, constraints, 4);
                        release_array(e, new_bodies, 4);
                        release_solve_arrays(
                            e,
                            manager_bodies,
                            solve_bodies,
                            records,
                            saved_top_slot,
                        );
                        return 0;
                    }
                }

                engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8340, crate::havok::geometry_vectors::sub_solve(e, crate::word_as(solver), crate::word_as(0u32)));
                let left = e.mem.i32(rounds_left).wrapping_sub(1);
                e.mem.set_i32(rounds_left, left);
                if left <= 0 {
                    break;
                }
            }
        }

        'checked: {
            if e.mem.u32(solver + 0x30) == e.mem.u32(solver + 0x38) {
                break 'checked;
            }
            typed_call!(crate::havok::FAMILY, 0x00d0_bf30, crate::havok::world_simulation::hk_ls_toi_reset_velocity_accumulators_for_entities(e, solver, solve_bodies); inline);
            typed_call!(crate::havok::FAMILY, 0x00d0_ceb0, crate::havok::world_simulation::hk_ls_toi_check_final_validity_of_critical_constraints(e, flag_byte, solver, records, input, 0); inline);
            if e.mem.u8(flag_byte) != 0 {
                break 'checked;
            }
            let mut n = e.mem.i32(limits + 0x14).wrapping_sub(1);
            while n >= 0 {
                let first = e.mem.u32(solver + 4);
                let second = e.mem.u32(solver + 0x30);
                let third = e.mem.u32(solver + 0xc);
                let fourth = e.mem.u32(solver + 0x40);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_aac0, crate::havok::island_solver::solver::solve_step_jacobians(e,crate::word_as(first),crate::word_as(second),crate::word_as(third),crate::word_as(fourth)));
                typed_call!(crate::havok::FAMILY, 0x00d0_bf30, crate::havok::world_simulation::hk_ls_toi_reset_velocity_accumulators_for_entities(e, solver, solve_bodies); inline);
                let r = typed_call!(crate::havok::FAMILY, 0x00d0_ceb0, crate::havok::world_simulation::hk_ls_toi_check_final_validity_of_critical_constraints(e, byte_a, solver, records, input, 0); inline);
                if e.mem.u8(r) != 0 {
                    break 'checked;
                }
                n = n.wrapping_sub(1);
            }
            e.mem.set_u32(critical, b + 0x37c);
            e.mem.set_u32(critical + 4, 0);
            e.mem.set_u32(critical + 8, 0x8000_0020);
            typed_call!(crate::havok::FAMILY, 0x00d0_ceb0, crate::havok::world_simulation::hk_ls_toi_check_final_validity_of_critical_constraints(e, byte_a, solver, records, input, critical); inline);
            if e.vcall(manager, 0x10, &args![critical]).u32() == 2 {
                let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
                let island = e.mem.u32(island_slot);
                typed_call!(crate::havok::FAMILY, 0x00d0_cde0, crate::havok::world_simulation::hk_ls_backstep_and_freeze_entire_island(e, event_time, island, flags, bodies); inline);
                invalidate_bodies_and_clear(e, bodies, input);
                release_array(e, critical, 12);
                release_array(e, constraints, 4);
                release_array(e, new_bodies, 4);
                release_solve_arrays(e, manager_bodies, solve_bodies, records, saved_top_slot);
                return 0;
            }
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(critical + 8);
            e.mem.set_u32(critical + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(critical);
                e.vcall(
                    allocator,
                    0x10,
                    &args![data, (capacity & 0x3fff_ffff).wrapping_mul(12)],
                );
            }
        }

        if e.mem.u32(bodies + 4) == 0 {
            let allocator = heap_allocator(e);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00d1_0710, crate::dispatch::forward::hkpcontinuoussimulation_forward_array_insert_at(e, crate::word_as(bodies), crate::word_as(allocator), 0u32, crate::word_as(first_slot)));
            let first = e.mem.u32(e.mem.u32(bodies));
            set_body_state(e, flags, first, 0x10);
            if e.mem.u32(second_slot) != 0 {
                let allocator = heap_allocator(e);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00d1_0710, crate::dispatch::forward::hkpcontinuoussimulation_forward_array_insert_at(e, crate::word_as(bodies), crate::word_as(allocator), 1u32, crate::word_as(second_slot)));
                let second = e.mem.u32(e.mem.u32(bodies) + 4);
                set_body_state(e, flags, second, 0x10);
            }
        }
        let mut k = 0;
        while e.mem.i32(bodies + 4) > k {
            let body = e.mem.u32(e.mem.u32(bodies) + 4 * k as u32);
            let event_time = x87_quiet(e.mem.f32(event + EVENT_TIME));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1b10, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_back_step_motion_state(e,crate::word_as(event_time),crate::word_as(body + CONTINUOUS_ENTITY_MOTION_STATE)));
            k += 1;
        }
        let data = e.mem.u32(bodies);
        let size = e.mem.u32(bodies + 4);
        let first = e.mem.u32(solver + 4);
        let second = e.mem.u32(solver);
        let third = e.mem.u32(solver + 0xc);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8580, crate::havok::constraint_tools::hkpconstraintsolversetup_sdk::one_step_integrate(e,crate::word_as(first),crate::word_as(second),crate::word_as(third),crate::word_as(data),crate::word_as(size)));
        let island = e.mem.u32(island_slot);
        typed_call!(crate::havok::FAMILY, 0x00d0_c790, crate::havok::world_simulation::hk_ls_restore_transform_on_bodies_with_updated_transform(e, island, flags, solver); inline);
        let mut k = 0;
        while e.mem.i32(bodies + 4) > k {
            let body = e.mem.u32(e.mem.u32(bodies) + 4 * k as u32);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0ea0, crate::havok::world_utilities::hkpworldagentutil_sdk::hkp_world_agent_util_invalidate_tim(e,crate::word_as(body),crate::word_as(input)));
            k += 1;
        }
        release_array(e, constraints, 4);
        release_array(e, new_bodies, 4);
        release_solve_arrays(e, manager_bodies, solve_bodies, records, saved_top_slot);
        0
    })
}

// Typed from 00d0fed0
pub fn reintegrate_and_recollide_entities(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    entities: u32,
    count: i32,
    world: u32,
    mode: u32,
) {
    world_lock(e, world);
    let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    let start = x87_quiet(e.get(this, HkpContinuousSimulation::float_14));
    let saved = [
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO),
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO + 4),
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO + 8),
        e.mem.u32(input + COLLISION_INPUT_STEP_INFO + 12),
    ];
    let end = x87_quiet(e.get(this, HkpContinuousSimulation::float_18));
    let delta = crate::native::to_float(end as f64 - start as f64);
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0 / delta as f64)
    };
    let step = [
        start.to_bits(),
        end.to_bits(),
        delta.to_bits(),
        inverse.to_bits(),
    ];
    for (k, word) in (0u32..).zip(&step) {
        e.mem
            .set_u32(input + COLLISION_INPUT_STEP_INFO + 4 * k, *word);
    }
    let reintegrate = mode & 1 != 0;
    e.with_stack(0x10, |e, step_block| {
        for (k, word) in (0u32..).zip(&step) {
            e.mem.set_u32(step_block.addr() + 4 * k, *word);
        }
        if reintegrate {
            for i in 0..count {
                let body = e.mem.u32(entities + 4 * i as u32);
                if e.mem.u8(body + CONTINUOUS_ENTITY_MOTION_TYPE) != 5 {
                    let current = x87_quiet(e.get(this, HkpContinuousSimulation::float_14));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1b10, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_back_step_motion_state(e,crate::word_as(current),crate::word_as(body + CONTINUOUS_ENTITY_MOTION_STATE)));
                }
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_8680, crate::havok::contact_storage::hkprigidmotionutil_scene::hk_rigid_motion_util_step(e,crate::word_as(step_block.addr()),crate::word_as(entities),crate::word_as(count),crate::word_as(0xe0u32)));
            let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_a330, crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(e,crate::word_as(input),crate::word_as(entities),crate::word_as(count)));
        }
    });
    e.vcall(this.addr(), 0x20, &args![entities, count, world, 1u32]);
    if mode & 2 != 0 {
        typed_call!(crate::havok::FAMILY, 0x00d0_d3f0, crate::havok::world_simulation::collide_entities_broad_phase_continuous(e, entities, count, world, 0); inline);
    }
    if mode & 4 != 0 {
        let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00d0_f2e0, crate::dispatch::forward::hkpcontinuoussimulation_forward_base_simulation_callback_function(e, this.addr(), crate::word_as(entities), count as u32, crate::word_as(input)));
    } else if reintegrate {
        e.vcall(this.addr(), 0x20, &args![entities, count, world, 2u32]);
    }
    world_unlock(e, world);
    let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    for (k, word) in (0u32..).zip(&saved) {
        e.mem
            .set_u32(input + COLLISION_INPUT_STEP_INFO + 4 * k, *word);
    }
}

// Typed from 00d100a0
pub fn simulate_toi(
    e: &mut Engine,
    this: Ptr<HkpContinuousSimulation>,
    world: u32,
    event: u32,
    first_value: f32,
    second_value: f32,
) {
    e.with_stack(0x400, |e, frame| {
        let b = frame.addr();
        let limits = b + 0x30;
        let event_time_slot = b + 0x20;
        let solve_bodies = b + 0x50;
        let solver = b + 0x160;
        let solver_block = b + 0x1b0;
        let query_in = b + 0x2e0;
        let table_slot = b + 0x18;
        let island_slot = b + 0x14;
        let this_address = this.addr();
        let events_array = this_address + SIM_EVENT_ARRAY;

        for (k, word) in (0u32..).zip(&[3u32, 0x3e8, 0x3e8, 0x3e8, 4, 4, 0, 0]) {
            e.mem.set_u32(limits + 4 * k, *word);
        }
        let manager = e
            .get(this, HkpContinuousSimulation::toi_resource_manager)
            .addr();
        let answer = e
            .vcall(manager, 0xc, &args![event, events_array, limits])
            .u32();
        if answer == 1 {
            return;
        }
        let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
        world_lock(e, simulation_world);
        let event_time = x87_quiet(e.mem.f32(event));
        e.mem.set_f32(event_time_slot, event_time);
        e.mem.set_u32(solve_bodies, b + 0x5c);
        e.mem.set_u32(solve_bodies + 4, 0);
        e.mem.set_u32(solve_bodies + 8, 0x8000_0040);
        let psi_time = x87_quiet(engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_1030, crate::havok::hkpworld_a::current_psi_time(e, crate::word_as(world))));
        e.mem.set_f32(b + 0x24, psi_time);
        let delta = crate::native::to_float(psi_time as f64 - event_time as f64);
        e.mem.set_f32(b + 0x28, delta);
        let inverse = crate::native::to_float(1.0 / delta as f64);
        e.mem.set_f32(b + 0x2c, inverse);
        typed_call!(crate::havok::FAMILY, 0x00d1_05b0, crate::havok::world_simulation::copy_collision_block(e, solver_block, world + 0x1e0); inline);
        e.mem.set_f32(solver_block + 0x120, 1.0);
        let first = x87_quiet(first_value);
        e.mem.set_f32(solver_block + 0x10c, first);
        e.mem.set_u32(solver_block + 0x114, 1);
        e.mem
            .set_f32(solver_block + 0x110, crate::native::to_float(1.0 / first as f64));
        e.mem.set_u32(solver_block + 0x118, 1);
        write_vec4(e, solver_block + 0x10, [0.0; 4]);
        write_vec4(e, solver_block + 0x20, [0.0; 4]);
        let first_float = x87_quiet(e.global::<f32>(TOI_SOLVER_FIRST_FACTOR));
        let second_float = x87_quiet(e.global::<f32>(TOI_SOLVER_SECOND_FACTOR));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0e60, crate::havok::hkpworld_d::solver_info(e, crate::word_as(solver_block), crate::word_as(first_float), crate::word_as(second_float)));
        let violated = e.mem.u32(world + WORLD_VIOLATED_CONSTRAINT_ARRAY);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_a6e0, crate::havok::simple_contacts::hkpsimulation_link::hkp_constraint_query_in_set(e,crate::word_as(query_in),crate::word_as(solver_block),crate::word_as(event_time_slot),crate::word_as(violated)));
        let zero_a = e.mem.u32(b + 0x48);
        let zero_b = e.mem.u32(b + 0x4c);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_81d0, crate::havok::axis_selection_helpers::support_96_nothing_beyond_the_record_is_written_sdk::nothing_beyond_the_record_is_written(e,crate::word_as(event_time_slot),crate::word_as(solver_block),crate::word_as(query_in),crate::word_as(zero_a),crate::word_as(zero_b),crate::word_as(solver)));
        profile_record_pair(e, PROFILE_LT_TOI, PROFILE_ST_SOLVE_TOI);
        let first_body = e.mem.u32(event + EVENT_ENTITY_A);
        let island = if e.mem.u8(first_body + CONTINUOUS_ENTITY_MOTION_TYPE) == 5 {
            e.mem
                .u32(e.mem.u32(event + EVENT_ENTITY_B) + ENTITY_SIMULATION_ISLAND)
        } else {
            e.mem.u32(first_body + ENTITY_SIMULATION_ISLAND)
        };
        let island_count = e.mem.u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT);
        e.mem.set_u32(island_slot, island);
        let table = stack_alloc(e, island_count);
        e.mem.set_u32(b + 0xc, table);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e, crate::word_as(table), crate::word_as(0u32), crate::word_as(island_count)));
        e.mem.set_u32(table_slot, table);
        let solved = typed_call!(crate::havok::FAMILY, 0x00d0_f300, crate::havok::world_simulation::hk_ls_localized_solve_toi(e,
            limits,
            solver,
            event,
            manager,
            world,
            solve_bodies,
            table_slot,
            x87_quiet(second_value)); inline);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_8300, crate::havok::callbacks::shutdown_solver(e); words solver);
        notify_event_island(e, event);
        if solved == 0 {
            let mut i = e.get(this, HkpContinuousSimulation::event_count) - 1;
            while i >= 0 {
                let queued =
                    e.get(this, HkpContinuousSimulation::event_data) + i as u32 * TOI_EVENT_SIZE;
                let body_a = e.mem.u32(queued + EVENT_ENTITY_A);
                let body_b = e.mem.u32(queued + EVENT_ENTITY_B);
                let state_of = |e: &Engine, body: u32| {
                    e.mem
                        .u8(e.mem.u16(body + ENTITY_STORAGE_INDEX) as u32 + table)
                };
                let matches = (e.mem.u32(body_a + ENTITY_SIMULATION_ISLAND) == island
                    && state_of(e, body_a) == 0x10)
                    || (e.mem.u32(body_b + ENTITY_SIMULATION_ISLAND) == island
                        && state_of(e, body_b) == 0x10);
                if matches {
                    notify_event_island(e, queued);
                    remove_event_at(e, this, i);
                }
                i -= 1;
            }
            let data = e.mem.u32(solve_bodies);
            let size = e.mem.u32(solve_bodies + 4);
            e.call(ADD_REFERENCES, &args![data, size, 4u32]);
        } else {
            e.mem.set_u32(solve_bodies + 4, 0);
        }
        stack_release(e, table);
        e.vcall(manager, 0x18, &args![event, events_array, limits]);
        profile_record(e, PROFILE_ST_PENDING_OPERATIONS);
        profile_record(e, PROFILE_ST_COLLIDE);
        let mut size = e.mem.i32(solve_bodies + 4);
        if size != 0 {
            let mut i = size - 1;
            while i >= 0 {
                let data = e.mem.u32(solve_bodies);
                let body = e.mem.u32(data + 4 * i as u32);
                if e.mem.u32(body + CONTINUOUS_ENTITY_WORLD) == 0 {
                    size -= 1;
                    e.mem.set_i32(solve_bodies + 4, size);
                    if size != i {
                        let last = e.mem.u32(data + 4 * size as u32);
                        e.mem.set_u32(data + 4 * i as u32, last);
                    }
                    e.call(CONTINUOUS_REMOVE_REFERENCE, &args![body]);
                    size = e.mem.i32(solve_bodies + 4);
                }
                i -= 1;
            }
            let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
            let data = e.mem.u32(solve_bodies);
            if size != 0 {
                typed_call!(crate::havok::FAMILY, 0x00d0_d3f0, crate::havok::world_simulation::collide_entities_broad_phase_continuous(e, data, size, world, 0); inline);
                if e.global::<u32>(ABORT_FLAG) != 1 {
                    e.vcall(
                        this_address,
                        0x3c,
                        &args![data, size, input, this_address + SIM_ENTITIES_MAP],
                    );
                }
            }
            let data = e.mem.u32(solve_bodies);
            let size = e.mem.u32(solve_bodies + 4);
            e.call(REMOVE_REFERENCES, &args![data, size, 4u32]);
        }
        let simulation_world = e.get(this, HkpContinuousSimulation::world).addr();
        world_unlock(e, simulation_world);
        profile_record(e, PROFILE_LT);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(solve_bodies + 8);
        e.mem.set_u32(solve_bodies + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(solve_bodies);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
    });
}

// Typed from 00d105b0
pub fn copy_collision_block(e: &mut Engine, this: u32, source: u32) {
    const FLOATS: [u32; 14] = [
        0x0, 0x4, 0x8, 0xc, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x10c, 0x110, 0x11c, 0x120, 0x128,
    ];
    for offset in FLOATS {
        let bits = e.mem.u32(source + offset);
        e.mem.set_u32(this + offset, x87_quiet_bits(bits));
    }
    let bytes = e.mem.bytes(source + 0x10, 0x40);
    e.mem.write(this + 0x10, &bytes);
    let bytes = e.mem.bytes(source + 0x64, 0xa8);
    e.mem.write(this + 0x64, &bytes);
    let bytes = e.mem.bytes(source + 0x114, 8);
    e.mem.write(this + 0x114, &bytes);
    let bytes = e.mem.bytes(source + 0x124, 4);
    e.mem.write(this + 0x124, &bytes);
}

// Typed from 00dd7d00
pub fn hk_algorithm_quick_sort_recursive_hkp_simulation_island(
    e: &mut Engine,
    array: u32,
    low: i32,
    high: i32,
    compare: u32,
) {
    e.with_stack(4, |e, slots| {
        let (first_slot, second_slot) = (slots.addr() + 2, slots.addr() + 3);
        let mut low = low;
        loop {
            let mut lower = low;
            let mut upper = high;
            let pivot = e.mem.u32(word_at(array, lower.wrapping_add(upper) >> 1));
            loop {
                let mut candidate = e.mem.u32(word_at(array, lower));
                while sort_compare(e, compare, first_slot, candidate, pivot) {
                    candidate = e.mem.u32(word_at(array, lower.wrapping_add(1)));
                    lower = lower.wrapping_add(1);
                }
                let mut candidate = e.mem.u32(word_at(array, upper));
                while sort_compare(e, compare, second_slot, pivot, candidate) {
                    candidate = e.mem.u32(word_at(array, upper.wrapping_sub(1)));
                    upper = upper.wrapping_sub(1);
                }
                if upper < lower {
                    break;
                }
                if upper != lower {
                    let at_lower = e.mem.u32(word_at(array, lower));
                    let at_upper = e.mem.u32(word_at(array, upper));
                    e.mem.set_u32(word_at(array, upper), at_lower);
                    e.mem.set_u32(word_at(array, lower), at_upper);
                }
                upper = upper.wrapping_sub(1);
                lower = lower.wrapping_add(1);
                if lower > upper {
                    break;
                }
            }
            if low < upper {
                typed_call!(crate::havok::FAMILY, 0x00dd_7d00, crate::havok::world_simulation::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, array, low, upper, compare); inline);
            }
            low = lower;
            if lower >= high {
                break;
            }
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00cb_3d10, find_small_sparse_active_island(Ptr, Ptr, i32, Ptr) -> Ptr),
        entry!(0x00cb_3dd0, remove_constraint_immediately(Ptr, Ptr, u32)),
        entry!(0x00cb_4000, remove_island_slot(Ptr, Ptr)),
        entry!(0x00cb_4230, replace_motion_object(Ptr, u32, u32, u32, Ptr)),
        entry!(0x00cb_4640, add_entity_si(Ptr, Ptr, u32)),
        entry!(0x00cb_4790, take_fixed_island_actions(Ptr, Ptr, Ptr)),
        entry!(0x00cb_4890, number_marked_groups(u32, u32, u32, u32, u32)),
        entry!(0x00cb_49e0, merge_light_groups(u32, u32, u32, u32, u32)),
        entry!(0x00cb_4c60, internal_merge_two_islands(Ptr, Ptr, Ptr)),
        entry!(0x00cb_5000, remove_entity_constraints(Ptr, Ptr)),
        entry!(0x00cb_5100, internal_activate_island(Ptr, Ptr, u32)),
        entry!(0x00cb_5310, internal_deactivate_island(Ptr, Ptr)),
        entry!(0x00cb_5420, mark_island_inactive(Ptr, Ptr)),
        entry!(0x00cb_5480, append_dirty_island_once(Ptr, Ptr)),
        entry!(0x00cb_5500, queue_dirty_island(Ptr, Ptr)),
        entry!(0x00cb_55d0, cleanup_dirty_islands(Ptr)),
        entry!(0x00cb_5750, update_entity_bp(Ptr, Ptr)),
        entry!(0x00cb_59f0, add_entity_bp(Ptr, Ptr)),
        entry!(0x00cb_5b10, add_phantom_bp(Ptr, Ptr)),
        entry!(0x00cb_5c10, remove_entity_bp(Ptr, Ptr)),
        entry!(0x00cb_5d00, remove_phantom_bp(Ptr, Ptr)),
        entry!(0x00cb_5dd0, move_fixed_actions(Ptr, Ptr, Ptr)),
        entry!(0x00cb_5f50, add_actions_to_entitys_island(Ptr, Ptr, Ptr)),
        entry!(0x00cb_6e70, split_island_groups(Ptr, Ptr)),
        entry!(0x00cb_6f30, split_simulation_islands(Ptr)),
        entry!(0x00cb_6f70, set_rigid_body_motion_type(Ptr, u32, u32, u32)),
        entry!(0x00cb_7480, detach_owner_info(Ptr, Ptr, Ptr)),
        entry!(
            0x00cb_74d0,
            hkp_constraint_owner_add_constraint_info(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d0_bd30, hk_ls_are_velocities_ok(f32, u32, u32, i32, u32) -> i32),
        entry!(0x00d0_be80, partition_fixed_records(u32, u32, i32)),
        entry!(
            0x00d0_bf30,
            hk_ls_toi_reset_velocity_accumulators_for_entities(u32, u32)
        ),
        entry!(
            0x00d0_bfc0,
            remove_collision_information_for_agent(Ptr<HkpContinuousSimulation>, u32)
        ),
        entry!(
            0x00d0_c030,
            collide_entities_broad_phase_continuous_find_pairs(u32, i32, u32, u32, u32)
        ),
        entry!(
            0x00d0_c290,
            cancel_body_events(Ptr<HkpContinuousSimulation>, u32, i32)
        ),
        entry!(
            0x00d0_c3e0,
            cancel_entity_events(Ptr<HkpContinuousSimulation>, u32)
        ),
        entry!(0x00d0_c6d0, partition_inactive_records(u32, u32, u32)),
        entry!(
            0x00d0_c790,
            hk_ls_restore_transform_on_bodies_with_updated_transform(u32, u32, u32)
        ),
        entry!(
            0x00d0_c9c0,
            process_agent_nn_entries(u32, u32, i32, u32, u32, u32)
        ),
        entry!(
            0x00d0_cb00,
            hk_ls_toi_check_validity_of_constraints(u32, u32, u32, u32, i32, u32, u32, u32)
        ),
        entry!(
            0x00d0_cde0,
            hk_ls_backstep_and_freeze_entire_island(f32, u32, u32, u32)
        ),
        entry!(0x00d0_ceb0, hk_ls_toi_check_final_validity_of_critical_constraints(u32, u32, u32, u32, u32) -> u32),
        entry!(
            0x00d0_d020,
            new(Ptr<HkpContinuousSimulation>, u32) -> Ptr<HkpContinuousSimulation>
        ),
        entry!(
            0x00d0_d150,
            add_toi_event(Ptr<HkpContinuousSimulation>, u32, u32)
        ),
        entry!(
            0x00d0_d2c0,
            hk_ls_collect_agent_entries_to_process(u32, i32, f32, u32, u32)
        ),
        entry!(
            0x00d0_d3f0,
            collide_entities_broad_phase_continuous(u32, i32, u32, u32)
        ),
        entry!(
            0x00d0_d8b0,
            collide_island_narrow_phase_continuous(Ptr<HkpContinuousSimulation>, u32, u32)
        ),
        entry!(0x00d0_daa0, prepare_collision_pair(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00d0_db40,
            collide_entities_of_one_island_narrow_phase_continuous_toi_only(
                Ptr<HkpContinuousSimulation>,
                u32,
                i32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00d0_de70,
            collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(
                Ptr<HkpContinuousSimulation>,
                u32,
                u32,
            )
        ),
        entry!(
            0x00d0_e210,
            handle_simple_toi(Ptr<HkpContinuousSimulation>, u32, u32, u32, f32)
        ),
        entry!(
            0x00d0_e4b0,
            hk_ls_toi_activate_entities_and_check_constraints(u32, i32, f32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d0_e9c0,
            handle_all_tois_till(Ptr<HkpContinuousSimulation>, f32) -> u32
        ),
        entry!(
            0x00d0_ef40,
            collide_internal(Ptr<HkpContinuousSimulation>, u32)
        ),
        entry!(0x00d0_f300, hk_ls_localized_solve_toi(u32, u32, u32, u32, u32, u32, u32, f32) -> u32),
        entry!(
            0x00d0_fed0,
            reintegrate_and_recollide_entities(Ptr<HkpContinuousSimulation>, u32, i32, u32, u32)
        ),
        entry!(
            0x00d1_00a0,
            simulate_toi(Ptr<HkpContinuousSimulation>, u32, u32, f32, f32)
        ),
        entry!(0x00d1_05b0, copy_collision_block(u32, u32)),
        entry!(
            0x00dd_7d00,
            hk_algorithm_quick_sort_recursive_hkp_simulation_island(u32, i32, i32, u32)
        ),
    ]
}
