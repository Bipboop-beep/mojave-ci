//! Havok world, entity and constraint listener dispatch.

use super::{agents::profile_record, hkpworld_c, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const WORD: u32 = 4;
const SIZE: u32 = WORD;
const PROFILE_END: u32 = 0x010c_41f8;
const EXTENDED_LISTENERS: u32 = 0x214;
const ENTITY_LIST: u32 = 8;
const COLLISION_LIST: u32 = 0x200;
const CONSTRAINT_LIST: u32 = 0x20;
const CONSTRAINT_INSTANCE: u32 = 4;
const EVENT_OWNER: u32 = 8;
const ADDED_OWNER: u32 = 0xc;
const REMOVED_OWNER: u32 = 0x10;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Callback {
    label: u32,
    slot: u32,
}

const ACTION_LISTENERS: u32 = 0x11c;
const ENTITY_LISTENERS: u32 = 0x128;
const PHANTOM_LISTENERS: u32 = 0x134;
const CONSTRAINT_LISTENERS: u32 = 0x140;
const WORLD_LISTENERS: u32 = 0x14c;
const ISLAND_ACTIVATION_LISTENERS: u32 = 0x158;
const WORLD_POST_SIMULATION_LISTENERS: u32 = 0x164;
const POST_INTEGRATE_LISTENERS: u32 = 0x170;
const POST_COLLIDE_LISTENERS: u32 = 0x17c;
const ISLAND_POST_INTEGRATE_LISTENERS: u32 = 0x188;
const ISLAND_POST_COLLIDE_LISTENERS: u32 = 0x194;
const CONTACT_LISTENERS: u32 = 0x1a0;
const CONTACT_IMPULSE_LISTENERS: u32 = 0x1ac;

const ENTITY_ADDED: Callback = Callback {
    label: 0x010c_c9dc,
    slot: 0x4,
};
const ENTITY_REMOVED: Callback = Callback {
    label: 0x010c_c9e8,
    slot: 0x8,
};
const ENTITY_SHAPE_SET: Callback = Callback {
    label: 0x010c_c9f4,
    slot: 0xc,
};
const ENTITY_SET_MOTION_TYPE: Callback = Callback {
    label: 0x010c_ca04,
    slot: 0x10,
};
const ENTITY_DELETED: Callback = Callback {
    label: 0x010c_ca18,
    slot: 0x14,
};
const ENTITY_CONTACT_POINT: Callback = Callback {
    label: 0x010c_ca24,
    slot: 0x0,
};
const ENTITY_CONTACT_CONSTRAINT_ADDED: Callback = Callback {
    label: 0x010c_ca2c,
    slot: 0x4,
};
const ENTITY_CONTACT_CONSTRAINT_REMOVED: Callback = Callback {
    label: 0x010c_ca38,
    slot: 0x8,
};
const ENTITY_CONTACT_POINT_ADDED: Callback = Callback {
    label: 0x010c_ca44,
    slot: 0x10,
};
const ENTITY_CONTACT_POINT_REMOVED: Callback = Callback {
    label: 0x010c_ca50,
    slot: 0x14,
};
const ENTITY_CONTACT_PROCESS: Callback = Callback {
    label: 0x010c_ca5c,
    slot: 0x18,
};
const WORLD_ACTION_ADDED: Callback = Callback {
    label: 0x010c_ca68,
    slot: 0x4,
};
const WORLD_ACTION_REMOVED: Callback = Callback {
    label: 0x010c_ca74,
    slot: 0x8,
};
const WORLD_ENTITY_ADDED: Callback = Callback {
    label: 0x010c_c9dc,
    slot: 0x4,
};
const WORLD_ENTITY_REMOVED: Callback = Callback {
    label: 0x010c_c9e8,
    slot: 0x8,
};
const WORLD_ENTITY_SHAPE_SET: Callback = Callback {
    label: 0x010c_c9f4,
    slot: 0xc,
};
const WORLD_ENTITY_SET_MOTION_TYPE: Callback = Callback {
    label: 0x010c_ca04,
    slot: 0x10,
};
const WORLD_PHANTOM_ADDED: Callback = Callback {
    label: 0x010c_ca80,
    slot: 0x4,
};
const WORLD_PHANTOM_REMOVED: Callback = Callback {
    label: 0x010c_ca8c,
    slot: 0x8,
};
const WORLD_PHANTOM_SHAPE_SET: Callback = Callback {
    label: 0x010c_c9f4,
    slot: 0xc,
};
const WORLD_CONSTRAINT_ADDED: Callback = Callback {
    label: 0x010c_ca98,
    slot: 0x4,
};
const WORLD_CONSTRAINT_REMOVED: Callback = Callback {
    label: 0x010c_caa4,
    slot: 0x8,
};
const WORLD_CONSTRAINT_VIOLATED: Callback = Callback {
    label: 0x010c_cab0,
    slot: 0x10,
};
const WORLD_CONSTRAINT_BROKEN: Callback = Callback {
    label: 0x010c_cabc,
    slot: 0x14,
};
const WORLD_CONSTRAINT_REPAIRED: Callback = Callback {
    label: 0x010c_cacc,
    slot: 0x18,
};
const WORLD_CONTACT_POINT: Callback = Callback {
    label: 0x010c_ca24,
    slot: 0x0,
};
const WORLD_CONTACT_CONSTRAINT_ADDED: Callback = Callback {
    label: 0x010c_ca2c,
    slot: 0x4,
};
const WORLD_CONTACT_CONSTRAINT_REMOVED: Callback = Callback {
    label: 0x010c_ca38,
    slot: 0x8,
};
const WORLD_DELETED: Callback = Callback {
    label: 0x010c_cadc,
    slot: 0x4,
};
const WORLD_REMOVE_ALL: Callback = Callback {
    label: 0x010c_cadc,
    slot: 0x8,
};
const ISLAND_ACTIVATED: Callback = Callback {
    label: 0x010c_caf8,
    slot: 0x4,
};
const ENTITY_ISLAND_ACTIVATED: Callback = Callback {
    label: 0x010c_caec,
    slot: 0x8,
};
const ISLAND_DEACTIVATED: Callback = Callback {
    label: 0x010c_cb10,
    slot: 0x8,
};
const ENTITY_ISLAND_DEACTIVATED: Callback = Callback {
    label: 0x010c_cb04,
    slot: 0x4,
};
const POST_SIMULATION: Callback = Callback {
    label: 0x010c_cb1c,
    slot: 0x4,
};
const WORLD_POST_INTEGRATE: Callback = Callback {
    label: 0x010c_cb28,
    slot: 0x4,
};
const WORLD_POST_COLLIDE: Callback = Callback {
    label: 0x010c_cb34,
    slot: 0x4,
};
const WORLD_ISLAND_POST_INTEGRATE: Callback = Callback {
    label: 0x010c_cb28,
    slot: 0x4,
};
const WORLD_ISLAND_POST_COLLIDE: Callback = Callback {
    label: 0x010c_cb34,
    slot: 0x4,
};
const WORLD_CONTACT_IMPULSE_LIMIT_BREACHED: Callback = Callback {
    label: 0x010c_cb44,
    slot: 0x4,
};
const WORLD_INACTIVE_ENTITY_MOVED: Callback = Callback {
    label: 0x010c_cb54,
    slot: 0x8,
};
const WORLD_CONTACT_POINT_ADDED: Callback = Callback {
    label: 0x010c_ca44,
    slot: 0x10,
};
const WORLD_CONTACT_POINT_REMOVED: Callback = Callback {
    label: 0x010c_ca50,
    slot: 0x14,
};
const WORLD_CONTACT_PROCESS: Callback = Callback {
    label: 0x010c_cb60,
    slot: 0x18,
};
const CONSTRAINT_ADDED: Callback = Callback {
    label: 0x010c_ca98,
    slot: 0x4,
};
const CONSTRAINT_REMOVED: Callback = Callback {
    label: 0x010c_caa4,
    slot: 0x8,
};
const CONSTRAINT_DELETED: Callback = Callback {
    label: 0x010d_3824,
    slot: 0xc,
};
const CONSTRAINT_BROKEN: Callback = Callback {
    label: 0x010c_cabc,
    slot: 0x14,
};
const CONSTRAINT_REPAIRED: Callback = Callback {
    label: 0x010c_cacc,
    slot: 0x18,
};

fn listener_at(e: &Engine, list: u32, index: i32) -> u32 {
    let data = e.mem.u32(list);
    e.mem
        .u32(data.wrapping_add((index as u32).wrapping_mul(WORD)))
}

fn compact_short(e: &mut Engine, list: u32) {
    let length = list + SIZE;
    let mut index = i32::from(e.mem.u16(length));
    while index > 0 {
        index -= 1;
        if listener_at(e, list, index) != 0 {
            continue;
        }
        let size = e.mem.u16(length).wrapping_sub(1);
        e.mem.set_u16(length, size);
        let mut end = e.mem.u16(length);
        let mut dest = index;
        while dest < i32::from(end) {
            let data = e.mem.u32(list);
            let at = data.wrapping_add((dest as u32).wrapping_mul(WORD));
            let next = e.mem.u32(at.wrapping_add(WORD));
            e.mem.set_u32(at, next);
            dest += 1;
            end = e.mem.u16(length);
        }
    }
}

// Typed from 00cff9b0
pub fn compact_collision_list(e: &mut Engine, list: Ptr) {
    compact_short(e, list.addr());
}

// Typed from 00d00320
pub fn compact_island_list(e: &mut Engine, list: Ptr) {
    compact_short(e, list.addr());
}

// Typed from 00d85d40
pub fn compact_constraint_list(e: &mut Engine, list: Ptr) {
    compact_short(e, list.addr());
}

// Typed from 00d00370
pub fn compact_world_list(e: &mut Engine, list: Ptr) {
    let size = list.addr() + SIZE;
    let mut index = e.mem.i32(size).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(list.addr());
        let entry = data.wrapping_add((index as u32).wrapping_mul(WORD));
        if e.mem.u32(entry) == 0 {
            let remaining = e.mem.i32(size).wrapping_sub(1);
            e.mem.set_i32(size, remaining);
            let bytes = e
                .mem
                .i32(size)
                .wrapping_sub(index)
                .wrapping_mul(WORD as i32);
            if bytes > 0 {
                for offset in (0..bytes as u32).step_by(WORD as usize) {
                    let at = entry.wrapping_add(offset);
                    let next = e.mem.u32(at.wrapping_add(WORD));
                    e.mem.set_u32(at, next);
                }
            }
        }
        index -= 1;
    }
}

#[derive(Clone, Copy)]
enum Receiver {
    Retain,
    Reload,
}

fn notify_at(
    e: &mut Engine,
    list: u32,
    index: i32,
    callback: Callback,
    args: &[u32],
    receiver: Receiver,
) {
    let mut listener = listener_at(e, list, index);
    if listener != 0 {
        profile_record(e, callback.label);
        if matches!(receiver, Receiver::Reload) {
            listener = listener_at(e, list, index);
        }
        e.vcall(listener, callback.slot, args);
        profile_record(e, PROFILE_END);
    }
}

fn notify_short(e: &mut Engine, list: u32, callback: Callback, argument: u32) {
    let count = i32::from(e.mem.u16(list + SIZE));
    for index in (0..count).rev() {
        notify_at(e, list, index, callback, &[argument], Receiver::Reload);
    }
}

fn notify_world(e: &mut Engine, world: Ptr, offset: u32, callback: Callback, args: &[u32]) {
    // Only the world pair preserves EDI across TLS. The instance pair shares
    // its labels and slots but reloads through the short list.
    let receiver = match callback {
        WORLD_CONSTRAINT_BROKEN | WORLD_CONSTRAINT_REPAIRED => Receiver::Retain,
        _ => Receiver::Reload,
    };
    let list = world.addr().wrapping_add(offset);
    let mut index = e.mem.i32(list + SIZE).wrapping_sub(1);
    while index >= 0 {
        notify_at(e, list, index, callback, args, receiver);
        index -= 1;
    }
    typed_call!(FAMILY, 0x00d0_0370, compact_world_list(e, Ptr::new(list)));
}

fn notify_entity(e: &mut Engine, entity: Ptr, callback: Callback) {
    let extended = e.mem.u32(entity.addr() + EXTENDED_LISTENERS);
    if extended == 0 {
        return;
    }
    notify_short(e, extended + ENTITY_LIST, callback, entity.addr());
}

fn notify_collision(e: &mut Engine, entity: Ptr, callback: Callback, event: u32) {
    let list = entity.addr() + COLLISION_LIST;
    notify_short(e, list, callback, event);
    typed_call!(
        FAMILY,
        0x00cf_f9b0,
        compact_collision_list(e, Ptr::new(list)); inline
    );
}

fn notify_constraint(e: &mut Engine, owner: u32, callback: Callback, instance: u32) {
    let list = owner.wrapping_add(CONSTRAINT_LIST);
    notify_short(e, list, callback, instance);
    typed_call!(
        FAMILY,
        0x00d8_5d40,
        compact_constraint_list(e, Ptr::new(list)); inline
    );
}

#[derive(Clone, Copy)]
enum Attached {
    Master,
    Slave,
    Action,
}

fn drain_attached(e: &mut Engine, entity: Ptr, list: Attached) {
    const MASTER: u32 = 0xac;
    const SLAVE: u32 = 0xb4;
    const ACTIONS: u32 = 0x208;
    const REMOVE_CONSTRAINT: u32 = 0x10;
    const REMOVE_ACTION: u32 = 0x18;
    let (offset, slot) = match list {
        Attached::Master => (MASTER, REMOVE_CONSTRAINT),
        Attached::Slave => (SLAVE, REMOVE_CONSTRAINT),
        Attached::Action => (ACTIONS, REMOVE_ACTION),
    };
    let data = entity.addr() + offset;
    let size = data + SIZE;
    // Each callback removes its own entry. Both size and storage can change.
    while match list {
        Attached::Slave => e.mem.i32(size) != 0,
        Attached::Master | Attached::Action => e.mem.u16(size) != 0,
    } {
        profile_record(e, ENTITY_REMOVED.label);
        let first = e.mem.u32(e.mem.u32(data));
        e.vcall(first, slot, &args![entity]);
        profile_record(e, PROFILE_END);
    }
}

const WORLD_LOCKS: u32 = 0x94;
fn unlock_world(e: &mut Engine, world: Ptr) {
    const BLOCKED: u32 = 0x9c;
    const PENDING: u32 = 0x8c;
    const QUEUES: u32 = 0xa4;
    const BODIES: u32 = 0x90;
    let base = world.addr();
    let depth = e.mem.i32(base + WORLD_LOCKS).wrapping_sub(1);
    e.mem.set_i32(base + WORLD_LOCKS, depth);
    if depth == 0 && e.mem.u8(base + BLOCKED) == 0 {
        if e.mem.i32(base + PENDING) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1120,
                hkpworld_c::flush_pending_operations(e, world)
            );
        }
        if e.mem.i32(base + QUEUES) == 1 && e.mem.i32(base + BODIES) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1140,
                hkpworld_c::flush_body_operations(e, world)
            );
        }
    }
}

const ISLAND_ENTITIES: u32 = 0x48;
fn island_entity(e: &Engine, island: Ptr, index: i32) -> u32 {
    listener_at(e, island.addr() + ISLAND_ENTITIES, index)
}

fn notify_island(e: &mut Engine, world: Ptr, island: Ptr, outer: Callback, inner: Callback) {
    let lock = world.addr() + WORLD_LOCKS;
    let depth = e.mem.i32(lock);
    e.mem.set_i32(lock, depth.wrapping_add(1));
    notify_world(e, world, ISLAND_ACTIVATION_LISTENERS, outer, &args![island]);
    let size = island.addr() + ISLAND_ENTITIES + SIZE;
    let mut index = 0;
    while index < e.mem.i32(size) {
        let entity = island_entity(e, island, index);
        let list = e.mem.u32(entity.wrapping_add(EXTENDED_LISTENERS));
        if list != 0 {
            let count = i32::from(e.mem.u16(list + SIZE));
            for i in (0..count).rev() {
                if listener_at(e, list, i) != 0 {
                    profile_record(e, inner.label);
                    let listener = listener_at(e, list, i);
                    let argument = island_entity(e, island, index);
                    e.vcall(listener, inner.slot, &[argument]);
                    profile_record(e, PROFILE_END);
                }
            }
            typed_call!(FAMILY, 0x00d0_0320, compact_island_list(e, Ptr::new(list)));
        }
        index += 1;
    }
    unlock_world(e, world);
}

// Typed from 00cffa00
pub fn entity_added(e: &mut Engine, entity: Ptr) {
    notify_entity(e, entity, ENTITY_ADDED);
}

// Typed from 00cffab0
pub fn entity_removed(e: &mut Engine, entity: Ptr) {
    notify_entity(e, entity, ENTITY_REMOVED);
    drain_attached(e, entity, Attached::Master);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c860, crate::havok::entity_lifecycle::hkpentity_service::hkp_entity_sort_constraints_slaves_deterministically(e,crate::word_as(entity)));
    drain_attached(e, entity, Attached::Slave);
    drain_attached(e, entity, Attached::Action);
}

// Typed from 00cffcf0
pub fn entity_shape_set(e: &mut Engine, entity: Ptr) {
    notify_entity(e, entity, ENTITY_SHAPE_SET);
}

// Typed from 00cffda0
pub fn entity_set_motion_type(e: &mut Engine, entity: Ptr) {
    notify_entity(e, entity, ENTITY_SET_MOTION_TYPE);
}

// Typed from 00cffe50
pub fn entity_deleted(e: &mut Engine, entity: Ptr) {
    notify_entity(e, entity, ENTITY_DELETED);
}

// Typed from 00cfff00
pub fn entity_contact_point(e: &mut Engine, entity: Ptr, event: u32) {
    notify_collision(e, entity, ENTITY_CONTACT_POINT, event);
}

// Typed from 00cfffb0
pub fn entity_contact_constraint_added(e: &mut Engine, entity: Ptr, event: u32) {
    notify_collision(e, entity, ENTITY_CONTACT_CONSTRAINT_ADDED, event);
}

// Typed from 00d00060
pub fn entity_contact_constraint_removed(e: &mut Engine, entity: Ptr, event: u32) {
    notify_collision(e, entity, ENTITY_CONTACT_CONSTRAINT_REMOVED, event);
}

// Typed from 00d00110
pub fn entity_contact_point_added(e: &mut Engine, entity: Ptr, event: u32) {
    e.mem.set_u32(event + ADDED_OWNER, entity.addr());
    notify_collision(e, entity, ENTITY_CONTACT_POINT_ADDED, event);
}

// Typed from 00d001c0
pub fn entity_contact_point_removed(e: &mut Engine, entity: Ptr, event: u32) {
    e.mem.set_u32(event + REMOVED_OWNER, entity.addr());
    notify_collision(e, entity, ENTITY_CONTACT_POINT_REMOVED, event);
}

// Typed from 00d00270
pub fn entity_contact_process(e: &mut Engine, entity: Ptr, event: u32) {
    e.mem.set_u32(event + EVENT_OWNER, entity.addr());
    notify_collision(e, entity, ENTITY_CONTACT_PROCESS, event);
}

// Typed from 00d003c0
pub fn world_action_added(e: &mut Engine, world: Ptr, action: u32) {
    notify_world(
        e,
        world,
        ACTION_LISTENERS,
        WORLD_ACTION_ADDED,
        &args![action],
    );
}

// Typed from 00d00460
pub fn world_action_removed(e: &mut Engine, world: Ptr, action: u32) {
    notify_world(
        e,
        world,
        ACTION_LISTENERS,
        WORLD_ACTION_REMOVED,
        &args![action],
    );
}

// Typed from 00d00500
pub fn world_entity_added(e: &mut Engine, world: Ptr, entity: u32) {
    notify_world(
        e,
        world,
        ENTITY_LISTENERS,
        WORLD_ENTITY_ADDED,
        &args![entity],
    );
}

// Typed from 00d005a0
pub fn world_entity_removed(e: &mut Engine, world: Ptr, entity: u32) {
    notify_world(
        e,
        world,
        ENTITY_LISTENERS,
        WORLD_ENTITY_REMOVED,
        &args![entity],
    );
}

// Typed from 00d00640
pub fn world_entity_shape_set(e: &mut Engine, world: Ptr, entity: u32) {
    notify_world(
        e,
        world,
        ENTITY_LISTENERS,
        WORLD_ENTITY_SHAPE_SET,
        &args![entity],
    );
}

// Typed from 00d006e0
pub fn world_entity_set_motion_type(e: &mut Engine, world: Ptr, entity: u32) {
    notify_world(
        e,
        world,
        ENTITY_LISTENERS,
        WORLD_ENTITY_SET_MOTION_TYPE,
        &args![entity],
    );
}

// Typed from 00d00780
pub fn world_phantom_added(e: &mut Engine, world: Ptr, phantom: u32) {
    notify_world(
        e,
        world,
        PHANTOM_LISTENERS,
        WORLD_PHANTOM_ADDED,
        &args![phantom],
    );
}

// Typed from 00d00820
pub fn world_phantom_removed(e: &mut Engine, world: Ptr, phantom: u32) {
    notify_world(
        e,
        world,
        PHANTOM_LISTENERS,
        WORLD_PHANTOM_REMOVED,
        &args![phantom],
    );
}

// Typed from 00d008c0
pub fn world_phantom_shape_set(e: &mut Engine, world: Ptr, phantom: u32) {
    notify_world(
        e,
        world,
        PHANTOM_LISTENERS,
        WORLD_PHANTOM_SHAPE_SET,
        &args![phantom],
    );
}

// Typed from 00d00960
pub fn world_constraint_added(e: &mut Engine, world: Ptr, constraint: u32) {
    notify_world(
        e,
        world,
        CONSTRAINT_LISTENERS,
        WORLD_CONSTRAINT_ADDED,
        &args![constraint],
    );
}

// Typed from 00d00a00
pub fn world_constraint_removed(e: &mut Engine, world: Ptr, constraint: u32) {
    notify_world(
        e,
        world,
        CONSTRAINT_LISTENERS,
        WORLD_CONSTRAINT_REMOVED,
        &args![constraint],
    );
}

// Typed from 00d00aa0
pub fn world_constraint_violated(e: &mut Engine, world: Ptr, constraint: u32) {
    notify_world(
        e,
        world,
        CONSTRAINT_LISTENERS,
        WORLD_CONSTRAINT_VIOLATED,
        &args![constraint],
    );
}

// Typed from 00d00b40
pub fn world_constraint_broken(e: &mut Engine, world: Ptr, constraint: u32) {
    notify_world(
        e,
        world,
        CONSTRAINT_LISTENERS,
        WORLD_CONSTRAINT_BROKEN,
        &args![constraint],
    );
}

// Typed from 00d00bf0
pub fn world_constraint_repaired(e: &mut Engine, world: Ptr, constraint: u32) {
    notify_world(
        e,
        world,
        CONSTRAINT_LISTENERS,
        WORLD_CONSTRAINT_REPAIRED,
        &args![constraint],
    );
}

// Typed from 00d00ca0
pub fn world_contact_point(e: &mut Engine, world: Ptr, event: u32) {
    notify_world(
        e,
        world,
        CONTACT_LISTENERS,
        WORLD_CONTACT_POINT,
        &args![event],
    );
}

// Typed from 00d00d40
pub fn world_contact_constraint_added(e: &mut Engine, world: Ptr, event: u32) {
    notify_world(
        e,
        world,
        CONTACT_LISTENERS,
        WORLD_CONTACT_CONSTRAINT_ADDED,
        &args![event],
    );
}

// Typed from 00d00de0
pub fn world_contact_constraint_removed(e: &mut Engine, world: Ptr, event: u32) {
    notify_world(
        e,
        world,
        CONTACT_LISTENERS,
        WORLD_CONTACT_CONSTRAINT_REMOVED,
        &args![event],
    );
}

// Typed from 00d00e80
pub fn world_deleted(e: &mut Engine, world: Ptr) {
    notify_world(
        e,
        world,
        WORLD_LISTENERS,
        WORLD_DELETED,
        &args![world.addr()],
    );
}

// Typed from 00d00f30
pub fn world_remove_all(e: &mut Engine, world: Ptr) {
    notify_world(
        e,
        world,
        WORLD_LISTENERS,
        WORLD_REMOVE_ALL,
        &args![world.addr()],
    );
}

// Typed from 00d00fe0
pub fn world_island_activated(e: &mut Engine, world: Ptr, island: Ptr) {
    notify_island(e, world, island, ISLAND_ACTIVATED, ENTITY_ISLAND_ACTIVATED);
}

// Typed from 00d011b0
pub fn world_island_deactivated(e: &mut Engine, world: Ptr, island: Ptr) {
    notify_island(
        e,
        world,
        island,
        ISLAND_DEACTIVATED,
        ENTITY_ISLAND_DEACTIVATED,
    );
}

// Typed from 00d01380
pub fn world_post_simulation(e: &mut Engine, world: Ptr) {
    let list = world.addr().wrapping_add(WORLD_POST_SIMULATION_LISTENERS);
    let mut previous = e.mem.i32(list + SIZE);
    let mut index = previous.wrapping_sub(1);
    while index >= 0 {
        // Callbacks can shrink the list before the next iteration.
        let size = e.mem.i32(list + SIZE);
        if previous > size {
            index = index.wrapping_add(size.wrapping_sub(previous));
            previous = size;
        }
        notify_at(
            e,
            list,
            index,
            POST_SIMULATION,
            &args![world],
            Receiver::Reload,
        );
        index = index.wrapping_sub(1);
    }
    typed_call!(FAMILY, 0x00d0_0370, compact_world_list(e, Ptr::new(list)));
}

// Typed from 00d01440
pub fn world_post_integrate(e: &mut Engine, world: Ptr, argument: u32) {
    notify_world(
        e,
        world,
        POST_INTEGRATE_LISTENERS,
        WORLD_POST_INTEGRATE,
        &args![world, argument],
    );
}

// Typed from 00d014f0
pub fn world_post_collide(e: &mut Engine, world: Ptr, argument: u32) {
    notify_world(
        e,
        world,
        POST_COLLIDE_LISTENERS,
        WORLD_POST_COLLIDE,
        &args![world, argument],
    );
}

// Typed from 00d015a0
pub fn world_island_post_integrate(e: &mut Engine, world: Ptr, second: u32, third: u32) {
    notify_world(
        e,
        world,
        ISLAND_POST_INTEGRATE_LISTENERS,
        WORLD_ISLAND_POST_INTEGRATE,
        &args![second, third],
    );
}

// Typed from 00d01650
pub fn world_island_post_collide(e: &mut Engine, world: Ptr, second: u32, third: u32) {
    notify_world(
        e,
        world,
        ISLAND_POST_COLLIDE_LISTENERS,
        WORLD_ISLAND_POST_COLLIDE,
        &args![second, third],
    );
}

// Typed from 00d01700
pub fn world_contact_impulse_limit_breached(e: &mut Engine, world: Ptr, second: u32, third: u32) {
    notify_world(
        e,
        world,
        CONTACT_IMPULSE_LISTENERS,
        WORLD_CONTACT_IMPULSE_LIMIT_BREACHED,
        &args![second, third],
    );
}

// Typed from 00d017b0
pub fn world_inactive_entity_moved(e: &mut Engine, world: Ptr, entity: u32) {
    notify_world(
        e,
        world,
        WORLD_POST_SIMULATION_LISTENERS,
        WORLD_INACTIVE_ENTITY_MOVED,
        &args![entity],
    );
}

// Typed from 00d01850
pub fn world_contact_point_added(e: &mut Engine, world: Ptr, event: u32) {
    e.mem.set_u32(event + ADDED_OWNER, 0);
    notify_world(
        e,
        world,
        CONTACT_LISTENERS,
        WORLD_CONTACT_POINT_ADDED,
        &args![event],
    );
}

// Typed from 00d01900
pub fn world_contact_point_removed(e: &mut Engine, world: Ptr, event: Ptr) {
    e.mem.set_u32(event.addr() + REMOVED_OWNER, 0);
    notify_world(
        e,
        world,
        CONTACT_LISTENERS,
        WORLD_CONTACT_POINT_REMOVED,
        &args![event.addr()],
    );
}

// Typed from 00d019b0
pub fn world_contact_process(e: &mut Engine, world: Ptr, event: Ptr) {
    e.mem.set_u32(event.addr() + EVENT_OWNER, 0);
    notify_world(
        e,
        world,
        CONTACT_LISTENERS,
        WORLD_CONTACT_PROCESS,
        &args![event.addr()],
    );
}

// Typed from 00d85d90
pub fn constraint_added(e: &mut Engine, instance: Ptr) {
    notify_constraint(e, instance.addr(), CONSTRAINT_ADDED, instance.addr());
}

// Typed from 00d85e40
pub fn constraint_removed(e: &mut Engine, instance: Ptr) {
    notify_constraint(e, instance.addr(), CONSTRAINT_REMOVED, instance.addr());
}

// Typed from 00d85ef0
pub fn constraint_deleted(e: &mut Engine, instance: Ptr) {
    notify_constraint(e, instance.addr(), CONSTRAINT_DELETED, instance.addr());
}

// Typed from 00d85fa0
pub fn constraint_broken(e: &mut Engine, instance: u32) {
    let owner = e.mem.u32(instance + CONSTRAINT_INSTANCE);
    notify_constraint(e, owner, CONSTRAINT_BROKEN, instance);
}

// Typed from 00d86050
pub fn constraint_repaired(e: &mut Engine, instance: u32) {
    let owner = e.mem.u32(instance + CONSTRAINT_INSTANCE);
    notify_constraint(e, owner, CONSTRAINT_REPAIRED, instance);
}

const HANDLE_KIND: u32 = WORD;
const OWNER_DELTA: u32 = HANDLE_KIND + 1;
const OBJECT_DELTA: u32 = 0x10;
const PHANTOM_KIND: u8 = 2;
const BORDER_KIND: u8 = 3;
const PAIR_ADDED: u32 = 0x1c;
const PAIR_REMOVED: u32 = 0x24;

fn pair_owner(e: &Engine, handle: u32) -> u32 {
    handle.wrapping_add_signed(i32::from(e.mem.i8(handle + OWNER_DELTA)))
}

fn notify_handle(e: &mut Engine, handle: u32, other: u32, slot: u32) {
    let owner = pair_owner(e, handle);
    let listener = owner.wrapping_add_signed(i32::from(e.mem.i8(owner + OBJECT_DELTA)));
    let peer = pair_owner(e, other);
    e.vcall(listener, slot, &args![peer]);
}

fn notify_broad_phase_pair(e: &mut Engine, pair: u32, kind: u8, slot: u32) {
    let first = e.mem.u32(pair);
    if e.mem.u8(first + HANDLE_KIND) == kind {
        let second = e.mem.u32(pair + WORD);
        if kind == BORDER_KIND && e.mem.u8(second + HANDLE_KIND) == BORDER_KIND {
            return;
        }
        notify_handle(e, first, second, slot);
    }
    // A listener can replace either half of the pair.
    let second = e.mem.u32(pair + WORD);
    if e.mem.u8(second + HANDLE_KIND) == kind {
        let first = e.mem.u32(pair);
        notify_handle(e, second, first, slot);
    }
}

// Typed from 00d01fc0
pub fn phantom_pair_added(e: &mut Engine, _listener: Ptr, pair: u32) {
    notify_broad_phase_pair(e, pair, PHANTOM_KIND, PAIR_ADDED);
}

// Typed from 00d02020
pub fn phantom_pair_removed(e: &mut Engine, _listener: Ptr, pair: u32) {
    notify_broad_phase_pair(e, pair, PHANTOM_KIND, PAIR_REMOVED);
}

// Typed from 00d02080
pub fn border_pair_added(e: &mut Engine, _listener: Ptr, pair: u32) {
    notify_broad_phase_pair(e, pair, BORDER_KIND, PAIR_ADDED);
}

// Typed from 00d020f0
pub fn border_pair_removed(e: &mut Engine, _listener: Ptr, pair: u32) {
    notify_broad_phase_pair(e, pair, BORDER_KIND, PAIR_REMOVED);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00cf_f9b0, compact_collision_list(Ptr)),
        entry!(0x00cf_fa00, entity_added(Ptr)),
        entry!(0x00cf_fab0, entity_removed(Ptr)),
        entry!(0x00cf_fcf0, entity_shape_set(Ptr)),
        entry!(0x00cf_fda0, entity_set_motion_type(Ptr)),
        entry!(0x00cf_fe50, entity_deleted(Ptr)),
        entry!(0x00cf_ff00, entity_contact_point(Ptr, u32)),
        entry!(0x00cf_ffb0, entity_contact_constraint_added(Ptr, u32)),
        entry!(0x00d0_0060, entity_contact_constraint_removed(Ptr, u32)),
        entry!(0x00d0_0110, entity_contact_point_added(Ptr, u32)),
        entry!(0x00d0_01c0, entity_contact_point_removed(Ptr, u32)),
        entry!(0x00d0_0270, entity_contact_process(Ptr, u32)),
        entry!(0x00d0_0320, compact_island_list(Ptr)),
        entry!(0x00d0_0370, compact_world_list(Ptr)),
        entry!(0x00d0_03c0, world_action_added(Ptr, u32)),
        entry!(0x00d0_0460, world_action_removed(Ptr, u32)),
        entry!(0x00d0_0500, world_entity_added(Ptr, u32)),
        entry!(0x00d0_05a0, world_entity_removed(Ptr, u32)),
        entry!(0x00d0_0640, world_entity_shape_set(Ptr, u32)),
        entry!(0x00d0_06e0, world_entity_set_motion_type(Ptr, u32)),
        entry!(0x00d0_0780, world_phantom_added(Ptr, u32)),
        entry!(0x00d0_0820, world_phantom_removed(Ptr, u32)),
        entry!(0x00d0_08c0, world_phantom_shape_set(Ptr, u32)),
        entry!(0x00d0_0960, world_constraint_added(Ptr, u32)),
        entry!(0x00d0_0a00, world_constraint_removed(Ptr, u32)),
        entry!(0x00d0_0aa0, world_constraint_violated(Ptr, u32)),
        entry!(0x00d0_0b40, world_constraint_broken(Ptr, u32)),
        entry!(0x00d0_0bf0, world_constraint_repaired(Ptr, u32)),
        entry!(0x00d0_0ca0, world_contact_point(Ptr, u32)),
        entry!(0x00d0_0d40, world_contact_constraint_added(Ptr, u32)),
        entry!(0x00d0_0de0, world_contact_constraint_removed(Ptr, u32)),
        entry!(0x00d0_0e80, world_deleted(Ptr)),
        entry!(0x00d0_0f30, world_remove_all(Ptr)),
        entry!(0x00d0_0fe0, world_island_activated(Ptr, Ptr)),
        entry!(0x00d0_11b0, world_island_deactivated(Ptr, Ptr)),
        entry!(0x00d0_1380, world_post_simulation(Ptr)),
        entry!(0x00d0_1440, world_post_integrate(Ptr, u32)),
        entry!(0x00d0_14f0, world_post_collide(Ptr, u32)),
        entry!(0x00d0_15a0, world_island_post_integrate(Ptr, u32, u32)),
        entry!(0x00d0_1650, world_island_post_collide(Ptr, u32, u32)),
        entry!(
            0x00d0_1700,
            world_contact_impulse_limit_breached(Ptr, u32, u32)
        ),
        entry!(0x00d0_17b0, world_inactive_entity_moved(Ptr, u32)),
        entry!(0x00d0_1850, world_contact_point_added(Ptr, u32)),
        entry!(0x00d0_1900, world_contact_point_removed(Ptr, Ptr)),
        entry!(0x00d0_19b0, world_contact_process(Ptr, Ptr)),
        entry!(0x00d0_1fc0, phantom_pair_added(Ptr, u32)),
        entry!(0x00d0_2020, phantom_pair_removed(Ptr, u32)),
        entry!(0x00d0_2080, border_pair_added(Ptr, u32)),
        entry!(0x00d0_20f0, border_pair_removed(Ptr, u32)),
        entry!(0x00d8_5d40, compact_constraint_list(Ptr)),
        entry!(0x00d8_5d90, constraint_added(Ptr)),
        entry!(0x00d8_5e40, constraint_removed(Ptr)),
        entry!(0x00d8_5ef0, constraint_deleted(Ptr)),
        entry!(0x00d8_5fa0, constraint_broken(u32)),
        entry!(0x00d8_6050, constraint_repaired(u32)),
    ]
}
