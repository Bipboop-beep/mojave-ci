//! Differential coverage for Havok listener dispatch.

use super::{
    agent_world, object, tls_slot, words, words_slot, world_with_fields, Hk, FLUSH_BODY_PENDING,
    FLUSH_PENDING, LOG, TLS_GET_VALUE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_havok::units::havok_sdk::hkpworldcallbackutil;
use engine_typed::havok::{listeners, HAVOK};

const WORD: u32 = 4;
const LIST_BYTES: u32 = 3 * WORD;
const LIST_SIZE: u32 = WORD;
const ENTITY_BYTES: u32 = 0x220;
const EXTENDED: u32 = 0x214;
const ENTITY_LIST: u32 = 8;
const COLLISION_LIST: u32 = 0x200;
const CONSTRAINT_LIST: u32 = 0x20;
const LISTENER: u32 = 0x00fb_2400;
const CALLBACK_ARG: u32 = 0x7654_1234;
const SORT_SLAVES: u32 = 0x00c9_c860;
const MASTER: u32 = 0xac;
const SLAVE: u32 = 0xb4;
const ACTIONS: u32 = 0x208;
const POINT: u32 = 0;
const ADDED: u32 = 4;
const CONSTRAINT_ADDED: u32 = 4;
const DELETED_WORLD: u32 = 4;
const ACTIVATED: u32 = 4;
const POST: u32 = 4;
const BREACHED: u32 = 4;
const CONSTRAINT_REMOVED: u32 = 8;
const REMOVED: u32 = 8;
const REMOVE_ALL_WORLD: u32 = 8;
const DEACTIVATED: u32 = 8;
const INACTIVE_ENTITY_MOVED_WORLD: u32 = 8;
const SHAPE: u32 = 0xc;
const DELETED_SLOT: u32 = 0xc;
const MOTION: u32 = 0x10;
const POINT_ADDED: u32 = 0x10;
const VIOLATED: u32 = 0x10;
const DELETED: u32 = 0x14;
const POINT_REMOVED: u32 = 0x14;
const BROKEN: u32 = 0x14;
const PROCESS: u32 = 0x18;
const REPAIRED: u32 = 0x18;
const ACTION_LISTENERS: u32 = 0x11c;
const ENTITY_LISTENERS: u32 = 0x128;
const PHANTOM_LISTENERS: u32 = 0x134;
const CONSTRAINT_LISTENERS: u32 = 0x140;
const WORLD_LISTENERS: u32 = 0x14c;
const SIMULATION_LISTENERS: u32 = 0x164;
const INTEGRATE_LISTENERS: u32 = 0x170;
const COLLIDE_LISTENERS: u32 = 0x17c;
const ISLAND_INTEGRATE_LISTENERS: u32 = 0x188;
const ISLAND_COLLIDE_LISTENERS: u32 = 0x194;
const CONTACT_LISTENERS: u32 = 0x1a0;
const IMPULSE_LISTENERS: u32 = 0x1ac;
const CASES: &[u32] = &[0, 1, 2, 3, 4];

fn endpoint(e: &mut Engine, slot: u32, context: u32) -> u32 {
    object(e, 2 * WORD, &[(slot, LISTENER + slot)], &[context])
}

#[derive(Clone, Copy)]
enum ListKind {
    Short,
    Full,
}

fn install_small_pointer_array(e: &mut Engine, list: u32, data: u32, count: u16, capacity: u16) {
    // hkSmallArray packs capacity next to the 16-bit count.
    words(
        e,
        list,
        &[data, u32::from(count) | (u32::from(capacity) << u16::BITS)],
    );
}

fn install_list(e: &mut Engine, list: u32, items: &[u32], kind: ListKind) {
    const CAPACITY: u16 = 8;
    let data = e.mem.alloc(u32::from(CAPACITY) * WORD);
    words(e, data, items);
    let count = u16::try_from(items.len()).unwrap();
    match kind {
        ListKind::Short => install_small_pointer_array(e, list, data, count, CAPACITY),
        ListKind::Full => words(e, list, &[data, u32::from(count), u32::from(CAPACITY)]),
    }
}

fn arrange(e: &mut Engine, list: u32, slot: u32, scenario: u32, kind: ListKind) {
    e.register(LISTENER + slot, words_slot);
    let first = endpoint(e, slot, list);
    let second = endpoint(e, slot, list);
    let order: &[u32] = match scenario {
        0 => &[],
        1 => &[0],
        2 => &[first],
        3 => &[0, first, 0, second, 0],
        _ => &[first, 0, 0, second, first],
    };
    install_list(e, list, order, kind);
}

fn entity(e: &mut Engine, scenario: u32, slot: u32) -> u32 {
    let owner = e.mem.alloc(ENTITY_BYTES);
    if scenario != 0 {
        let extended = e.mem.alloc(ENTITY_LIST + LIST_BYTES);
        e.mem.set_u32(owner + EXTENDED, extended);
        arrange(
            e,
            extended + ENTITY_LIST,
            slot,
            scenario - 1,
            ListKind::Short,
        );
    }
    owner
}

fn replace_during_profile(e: &mut Engine, list: u32, slot: u32) -> u32 {
    const REPLACEMENT: u32 = LOG + 0x3e00;
    let replacement = endpoint(e, slot, list);
    let new_data = e.mem.alloc(WORD);
    e.mem.set_u32(new_data, replacement);
    words(e, REPLACEMENT, &[list, new_data]);
    e.register(TLS_GET_VALUE, |e, a| {
        let list = e.mem.u32(REPLACEMENT);
        let data = e.mem.u32(REPLACEMENT + WORD);
        e.mem.set_u32(list, data);
        tls_slot(e, a)
    });
    replacement
}

fn event_record(e: &mut Engine) -> u32 {
    const FIELDS: usize = 6;
    let record = e.mem.alloc(WORD * u32::try_from(FIELDS).unwrap());
    words(e, record, &[CALLBACK_ARG; FIELDS]);
    record
}

fn detach(e: &mut Engine, a: &[u32]) -> Ret {
    let list = e.mem.u32(a[0] + WORD);
    let count = e.mem.u16(list + LIST_SIZE);
    e.mem.set_u16(list + LIST_SIZE, count - 1);
    let data = e.mem.u32(list);
    e.mem.set_u32(list, data + WORD);
    words_slot(e, a)
}

fn attached(e: &mut Engine, list: u32, count: u32, slot: u32, kind: ListKind) {
    const REMOVE: u32 = 0x00fb_2470;
    e.register(REMOVE, detach);
    let objects: Vec<u32> = (0..count)
        .map(|_| object(e, 2 * WORD, &[(slot, REMOVE)], &[list]))
        .collect();
    install_list(e, list, &objects, kind);
}

const REPLACE_ISLAND_LIST: u32 = 5;
const SHRINK_ISLAND: u32 = 6;
const ISLAND_ENTITIES: u32 = 0x48;

fn island_entities(e: &mut Engine, island: u32, slot: u32, scenario: u32) {
    let entities = island + ISLAND_ENTITIES;
    let owner = e.mem.alloc(ENTITY_BYTES);
    let listeners = e.mem.alloc(LIST_BYTES);
    e.mem.set_u32(owner + EXTENDED, listeners);
    if scenario == SHRINK_ISLAND {
        let callback = endpoint(e, slot, entities);
        e.register(LISTENER + slot, |e, a| {
            let entities = e.mem.u32(a[0] + WORD);
            e.mem.set_u32(entities + LIST_SIZE, 1);
            words_slot(e, a)
        });
        install_list(e, listeners, &[callback], ListKind::Short);
        // A cached island count would invoke the listener a second time.
        install_list(e, entities, &[owner, owner], ListKind::Full);
        return;
    }
    let absent = e.mem.alloc(ENTITY_BYTES);
    install_list(e, entities, &[absent, owner], ListKind::Full);
    if scenario == REPLACE_ISLAND_LIST {
        const SINGLE: u32 = 2;
        arrange(e, listeners, slot, SINGLE, ListKind::Short);
        replace_during_profile(e, listeners, slot);
    } else {
        arrange(e, listeners, slot, scenario, ListKind::Short);
    }
}

trait ListenerCases {
    fn compaction(self, kind: ListKind) -> Diff;
    fn entity_event(self, slot: u32) -> Diff;
    fn collision_event(self, slot: u32) -> Diff;
    fn constraint_event(self, slot: u32, indirect: bool) -> Diff;
    fn world_event(self, offset: u32, slot: u32, arity: usize) -> Diff;
    fn entity_removal(self) -> Diff;
    fn post_simulation(self) -> Diff;
    fn activation(self, slot: u32, entity_slot: u32) -> Diff;
    fn pair_event(self, kind: u8, slot: u32) -> Diff;
}

impl ListenerCases for Diff {
    fn compaction(self, kind: ListKind) -> Diff {
        const UNUSED_SLOT: u32 = 4;
        self.hk().inputs(&[Input::Of(CASES)]).setup(move |e, c| {
            let list = e.mem.alloc(LIST_BYTES);
            arrange(e, list, UNUSED_SLOT, c.word(0), kind);
            vec![list]
        })
    }

    fn entity_event(self, slot: u32) -> Diff {
        const REPLACE: u32 = 6;
        const SINGLE: u32 = 3;
        self.hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, REPLACE])])
            .setup(move |e, c| {
                agent_world(e);
                let owner = if c.word(0) == REPLACE {
                    let owner = entity(e, SINGLE, slot);
                    let list = e.mem.u32(owner + EXTENDED) + ENTITY_LIST;
                    replace_during_profile(e, list, slot);
                    owner
                } else {
                    entity(e, c.word(0), slot)
                };
                vec![owner]
            })
    }

    fn collision_event(self, slot: u32) -> Diff {
        self.hk().inputs(&[Input::Of(CASES)]).setup(move |e, c| {
            agent_world(e);
            let owner = e.mem.alloc(ENTITY_BYTES);
            arrange(e, owner + COLLISION_LIST, slot, c.word(0), ListKind::Short);
            vec![owner, event_record(e)]
        })
    }

    fn constraint_event(self, slot: u32, indirect: bool) -> Diff {
        self.hk().inputs(&[Input::Of(CASES)]).setup(move |e, c| {
            agent_world(e);
            let owner = e.mem.alloc(CONSTRAINT_LIST + LIST_BYTES);
            arrange(e, owner + CONSTRAINT_LIST, slot, c.word(0), ListKind::Short);
            if indirect {
                let instance = e.mem.alloc(2 * WORD);
                e.mem.set_u32(instance + WORD, owner);
                vec![instance]
            } else {
                vec![owner]
            }
        })
    }

    fn world_event(self, offset: u32, slot: u32, arity: usize) -> Diff {
        self.hk().inputs(&[Input::Of(CASES)]).setup(move |e, c| {
            agent_world(e);
            let world = world_with_fields(e, &[]);
            arrange(e, world + offset, slot, c.word(0), ListKind::Full);
            vec![world, event_record(e), CALLBACK_ARG][..arity].to_vec()
        })
    }

    fn entity_removal(self) -> Diff {
        const REMOVE_CONSTRAINT: u32 = 0x10;
        const REMOVE_ACTION: u32 = 0x18;
        const COUNTS: Input = Input::Of(&[0, 1, 2]);
        self.hk()
            .inputs(&[COUNTS, COUNTS, COUNTS, Input::Flag])
            .setup(|e, c| {
                agent_world(e);
                e.register(SORT_SLAVES, words_slot);
                const MIXED: u32 = 4;
                let owner = entity(e, c.word(3) * MIXED, REMOVED);
                attached(
                    e,
                    owner + MASTER,
                    c.word(0),
                    REMOVE_CONSTRAINT,
                    ListKind::Short,
                );
                attached(
                    e,
                    owner + SLAVE,
                    c.word(1),
                    REMOVE_CONSTRAINT,
                    ListKind::Full,
                );
                attached(
                    e,
                    owner + ACTIONS,
                    c.word(2),
                    REMOVE_ACTION,
                    ListKind::Short,
                );
                vec![owner]
            })
    }

    fn post_simulation(self) -> Diff {
        const LIST: u32 = 0x164;
        const SLOT: u32 = 4;
        self.hk()
            .inputs(&[Input::Of(CASES), Input::Flag])
            .setup(|e, c| {
                agent_world(e);
                let world = world_with_fields(e, &[]);
                let list = world + LIST;
                arrange(e, list, SLOT, c.word(0), ListKind::Full);
                if c.word(1) != 0 {
                    e.register(LISTENER + SLOT, |e, a| {
                        let list = e.mem.u32(a[0] + WORD);
                        let count = e.mem.u32(list + LIST_SIZE);
                        const MIXED_LENGTH: u32 = 5;
                        if count == MIXED_LENGTH {
                            e.mem.set_u32(list + LIST_SIZE, count - 1);
                        }
                        words_slot(e, a)
                    });
                }
                vec![world]
            })
    }

    fn activation(self, slot: u32, entity_slot: u32) -> Diff {
        const LIST: u32 = 0x158;
        const QUEUE: u32 = 0x88;
        const PENDING: u32 = 0x8c;
        const BODY_PENDING: u32 = 0x90;
        const LOCKS: u32 = 0x94;
        const BLOCKED: u32 = 0x9c;
        const QUEUE_COUNT: u32 = 0xa4;
        const ISLAND_BYTES: u32 = 0x60;
        const UNLOCKED: u32 = 0;
        // Lock nesting, blocked, no work, queue depth, and the two independent flushes.
        const STATES: &[[u32; 5]] = &[
            [1, 0, 1, 1, 1],
            [UNLOCKED, 1, 1, 1, 1],
            [UNLOCKED, 0, 0, 1, 0],
            [UNLOCKED, 0, 1, 2, 1],
            [UNLOCKED, 0, 0, 1, 1],
            [UNLOCKED, 0, 1, 1, 1],
        ];
        self.hk()
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, REPLACE_ISLAND_LIST, SHRINK_ISLAND]),
                Input::Of(&[0, 1, 2, 3, 4, 5]),
                Input::Flag,
            ])
            .setup(move |e, c| {
                agent_world(e);
                let [depth, blocked, operations, queues, bodies] = STATES[c.word(1) as usize];
                let queue = e.mem.alloc(WORD);
                let world = world_with_fields(
                    e,
                    &[
                        (QUEUE, queue),
                        (LOCKS, depth),
                        (BLOCKED, blocked),
                        (PENDING, operations),
                        (QUEUE_COUNT, queues),
                        (BODY_PENDING, bodies),
                    ],
                );
                for addr in [FLUSH_PENDING, FLUSH_BODY_PENDING] {
                    e.register(addr, words_slot);
                }
                let scenario = c.word(0);
                // Keep profiling out of the outer pass when mutating the inner list.
                let outer = if matches!(scenario, REPLACE_ISLAND_LIST | SHRINK_ISLAND) {
                    0
                } else {
                    scenario
                };
                arrange(e, world + LIST, slot, outer, ListKind::Full);
                let island = e.mem.alloc(ISLAND_BYTES);
                if c.word(2) != 0 {
                    island_entities(e, island, entity_slot, scenario);
                }
                vec![world, island]
            })
    }

    fn pair_event(self, kind: u8, slot: u32) -> Diff {
        const FIRST: u32 = 1;
        const SECOND: u32 = 2;
        const BOTH: u32 = FIRST | SECOND;
        const PAIR_CASES: &[u32] = &[0, FIRST, SECOND, BOTH, SWAP_PAIR, REPLACE_SECOND];
        self.hk()
            .inputs(&[Input::Of(PAIR_CASES)])
            .setup(move |e, c| {
                // The callback's stand-in logs at LOG, which only the world maps.
                agent_world(e);
                let scenario = c.word(0);
                let other_kind = if kind == PHANTOM_HANDLE {
                    BORDER_HANDLE
                } else {
                    PHANTOM_HANDLE
                };
                let first_kind = if scenario & FIRST != 0 || scenario >= SWAP_PAIR {
                    kind
                } else {
                    other_kind
                };
                let second_kind = if scenario & SECOND != 0 {
                    kind
                } else {
                    other_kind
                };
                let first = pair_handle(e, slot, first_kind);
                let second = pair_handle(e, slot, second_kind);
                let pair = e.mem.alloc(2 * WORD);
                words(e, pair, &[first, second]);
                let replacement = pair_handle(e, slot, kind);
                e.register_double(PAIR_CALLBACK, move |e, args| {
                    if scenario == SWAP_PAIR {
                        words(e, pair, &[second, first]);
                    } else if scenario == REPLACE_SECOND {
                        e.mem.set_u32(pair + WORD, replacement);
                    }
                    words_slot(e, args)
                });
                vec![0, pair]
            })
    }
}

#[test]
fn entity_profiles_bracket_each_live_callback_while_space_remains() {
    const STREAM: u32 = LOG + 0x3f40;
    const CURSOR: u32 = STREAM + WORD;
    const LIMIT: u32 = STREAM + 3 * WORD;
    const RECORD: u32 = 3 * WORD;
    const BEGIN: u32 = 0x010c_c9dc;
    const END: u32 = 0x010c_41f8;
    const MARKER: u32 = 0x7654_a987;
    const EXPECTED: &[u32] = &[BEGIN, END, BEGIN, END];
    const MIXED: u32 = 4;
    for available in 0..=EXPECTED.len() {
        let mut e = Engine::new();
        agent_world(&mut e);
        let owner = entity(&mut e, MIXED, ADDED);
        let data = e.mem.alloc(RECORD * u32::try_from(EXPECTED.len()).unwrap());
        for i in 0..EXPECTED.len() {
            words(
                &mut e,
                data + u32::try_from(i).unwrap() * RECORD,
                &[MARKER; 3],
            );
        }
        let limit = data + u32::try_from(available).unwrap() * RECORD;
        e.mem.set_u32(CURSOR, data);
        e.mem.set_u32(LIMIT, limit);
        listeners::entity_added(&mut e, Ptr::new(owner));
        assert_eq!(e.mem.u32(CURSOR), limit);
        for (i, &label) in EXPECTED.iter().enumerate() {
            let at = data + u32::try_from(i).unwrap() * RECORD;
            assert_eq!(e.mem.u32(at), if i < available { label } else { MARKER });
            // The low timestamp word comes from the host clock.
            if i >= available {
                assert_eq!(e.mem.u32(at + WORD), MARKER);
            }
            assert_eq!(e.mem.u32(at + 2 * WORD), MARKER);
        }
    }
}

#[test]
fn compact_short_lists() {
    Diff::new(entry!(0x00cf_f9b0, listeners::compact_collision_list(Ptr)))
        .compaction(ListKind::Short)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_0320, listeners::compact_island_list(Ptr)))
        .translation(
            entry!(
                0x00d0_0320,
                hkpworldcallbackutil::world_callback_util_cleanup_null_pointers(Ptr)
            )
            .1,
        )
        .compaction(ListKind::Short)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_5d40, listeners::compact_constraint_list(Ptr)))
        .compaction(ListKind::Short)
        .run()
        .assert_same();
}

#[test]
fn entity_changes() {
    Diff::new(entry!(0x00cf_fa00, listeners::entity_added(Ptr)))
        .entity_event(ADDED)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_fcf0, listeners::entity_shape_set(Ptr)))
        .entity_event(SHAPE)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_fda0, listeners::entity_set_motion_type(Ptr)))
        .entity_event(MOTION)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_fe50, listeners::entity_deleted(Ptr)))
        .entity_event(DELETED)
        .run()
        .assert_same();
}

#[test]
fn remove_entity_attachments() {
    Diff::new(entry!(0x00cf_fab0, listeners::entity_removed(Ptr)))
        .entity_removal()
        .run()
        .assert_same();
}

#[test]
fn entity_contacts() {
    Diff::new(entry!(
        0x00cf_ff00,
        listeners::entity_contact_point(Ptr, u32)
    ))
    .collision_event(POINT)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_ffb0,
        listeners::entity_contact_constraint_added(Ptr, u32)
    ))
    .collision_event(CONSTRAINT_ADDED)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0060,
        listeners::entity_contact_constraint_removed(Ptr, u32)
    ))
    .collision_event(CONSTRAINT_REMOVED)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0110,
        listeners::entity_contact_point_added(Ptr, u32)
    ))
    .collision_event(POINT_ADDED)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_01c0,
        listeners::entity_contact_point_removed(Ptr, u32)
    ))
    .collision_event(POINT_REMOVED)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0270,
        listeners::entity_contact_process(Ptr, u32)
    ))
    .collision_event(PROCESS)
    .run()
    .assert_same();
}

#[test]
fn compact_world_lists() {
    Diff::new(entry!(0x00d0_0370, listeners::compact_world_list(Ptr)))
        .translation(
            entry!(
                0x00d0_0370,
                hkpworldcallbackutil::world_callback_util_cleanup_null_pointers_ov2(Ptr)
            )
            .1,
        )
        .compaction(ListKind::Full)
        .run()
        .assert_same();
}

#[test]
fn notify_action_listeners() {
    Diff::new(entry!(0x00d0_03c0, listeners::world_action_added(Ptr, u32)))
        .world_event(ACTION_LISTENERS, ADDED, 2)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_0460,
        listeners::world_action_removed(Ptr, u32)
    ))
    .world_event(ACTION_LISTENERS, REMOVED, 2)
    .run()
    .assert_same();
}

#[test]
fn notify_entity_listeners() {
    Diff::new(entry!(0x00d0_0500, listeners::world_entity_added(Ptr, u32)))
        .world_event(ENTITY_LISTENERS, ADDED, 2)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_05a0,
        listeners::world_entity_removed(Ptr, u32)
    ))
    .world_event(ENTITY_LISTENERS, REMOVED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0640,
        listeners::world_entity_shape_set(Ptr, u32)
    ))
    .world_event(ENTITY_LISTENERS, SHAPE, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_06e0,
        listeners::world_entity_set_motion_type(Ptr, u32)
    ))
    .world_event(ENTITY_LISTENERS, MOTION, 2)
    .run()
    .assert_same();
}

#[test]
fn notify_phantom_listeners() {
    Diff::new(entry!(
        0x00d0_0780,
        listeners::world_phantom_added(Ptr, u32)
    ))
    .world_event(PHANTOM_LISTENERS, ADDED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0820,
        listeners::world_phantom_removed(Ptr, u32)
    ))
    .world_event(PHANTOM_LISTENERS, REMOVED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_08c0,
        listeners::world_phantom_shape_set(Ptr, u32)
    ))
    .world_event(PHANTOM_LISTENERS, SHAPE, 2)
    .run()
    .assert_same();
}

#[test]
fn constraint_receivers_across_profiling() {
    const WORLD_BROKEN: u32 = 0x00d0_0b40;
    const WORLD_REPAIRED: u32 = 0x00d0_0bf0;
    const WORLD_VIOLATED: u32 = 0x00d0_0aa0;
    const INSTANCE_BROKEN: u32 = 0x00d8_5fa0;
    const INSTANCE_REPAIRED: u32 = 0x00d8_6050;
    for (address, slot) in [
        (WORLD_BROKEN, BROKEN),
        (WORLD_REPAIRED, REPAIRED),
        (WORLD_VIOLATED, VIOLATED),
        (INSTANCE_BROKEN, BROKEN),
        (INSTANCE_REPAIRED, REPAIRED),
    ] {
        for mode in ["off", "havok"] {
            let mut e = Engine::new_untyped_for_test();
            agent_world(&mut e);
            e.typed_apply_for_test(&[&HAVOK], mode);
            let (list, kind, args) = if matches!(address, INSTANCE_BROKEN | INSTANCE_REPAIRED) {
                let owner = e.mem.alloc(CONSTRAINT_LIST + LIST_BYTES);
                let instance = e.mem.alloc(2 * WORD);
                e.mem.set_u32(instance + WORD, owner);
                (owner + CONSTRAINT_LIST, ListKind::Short, vec![instance])
            } else {
                let world = world_with_fields(&mut e, &[]);
                (
                    world + CONSTRAINT_LISTENERS,
                    ListKind::Full,
                    vec![world, CALLBACK_ARG],
                )
            };
            let original = endpoint(&mut e, slot, list);
            install_list(&mut e, list, &[original], kind);
            let replacement = replace_during_profile(&mut e, list, slot);
            let expected = match address {
                WORLD_BROKEN | WORLD_REPAIRED => original,
                _ => replacement,
            };
            let argument = *args.last().unwrap();
            let calls = super::block(&mut e, WORD, &[0]);
            e.register_double(LISTENER + slot, move |e, a| {
                assert_eq!(e.mem.u32(e.mem.u32(list)), replacement);
                assert_eq!(a, &[expected, argument], "{address:08x} {mode}");
                e.mem.set_u32(calls, e.mem.u32(calls) + 1);
                Ret::default()
            });
            assert_eq!(e.typed_direct(HAVOK.id, address), mode == "havok");
            e.call(address, &args);
            assert_eq!(e.mem.u32(calls), 1, "{address:08x} {mode}");
        }
    }
}

#[test]
fn notify_constraint_listeners() {
    Diff::new(entry!(
        0x00d0_0960,
        listeners::world_constraint_added(Ptr, u32)
    ))
    .world_event(CONSTRAINT_LISTENERS, ADDED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0a00,
        listeners::world_constraint_removed(Ptr, u32)
    ))
    .world_event(CONSTRAINT_LISTENERS, REMOVED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0aa0,
        listeners::world_constraint_violated(Ptr, u32)
    ))
    .world_event(CONSTRAINT_LISTENERS, VIOLATED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0b40,
        listeners::world_constraint_broken(Ptr, u32)
    ))
    .world_event(CONSTRAINT_LISTENERS, BROKEN, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0bf0,
        listeners::world_constraint_repaired(Ptr, u32)
    ))
    .world_event(CONSTRAINT_LISTENERS, REPAIRED, 2)
    .run()
    .assert_same();
}

#[test]
fn notify_contact_listeners() {
    Diff::new(entry!(
        0x00d0_0ca0,
        listeners::world_contact_point(Ptr, u32)
    ))
    .world_event(CONTACT_LISTENERS, POINT, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0d40,
        listeners::world_contact_constraint_added(Ptr, u32)
    ))
    .world_event(CONTACT_LISTENERS, CONSTRAINT_ADDED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_0de0,
        listeners::world_contact_constraint_removed(Ptr, u32)
    ))
    .world_event(CONTACT_LISTENERS, CONSTRAINT_REMOVED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_1850,
        listeners::world_contact_point_added(Ptr, u32)
    ))
    .world_event(CONTACT_LISTENERS, POINT_ADDED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_1900,
        listeners::world_contact_point_removed(Ptr, Ptr)
    ))
    .world_event(CONTACT_LISTENERS, POINT_REMOVED, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_19b0,
        listeners::world_contact_process(Ptr, Ptr)
    ))
    .world_event(CONTACT_LISTENERS, PROCESS, 2)
    .run()
    .assert_same();
}

#[test]
fn notify_world_listeners() {
    Diff::new(entry!(0x00d0_0e80, listeners::world_deleted(Ptr)))
        .world_event(WORLD_LISTENERS, DELETED_WORLD, 1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_0f30, listeners::world_remove_all(Ptr)))
        .world_event(WORLD_LISTENERS, REMOVE_ALL_WORLD, 1)
        .run()
        .assert_same();
}

#[test]
fn island_activation() {
    Diff::new(entry!(
        0x00d0_0fe0,
        listeners::world_island_activated(Ptr, Ptr)
    ))
    .activation(ACTIVATED, DEACTIVATED)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_11b0,
        listeners::world_island_deactivated(Ptr, Ptr)
    ))
    .activation(DEACTIVATED, ACTIVATED)
    .run()
    .assert_same();
}

#[test]
fn post_simulation_shrink() {
    Diff::new(entry!(0x00d0_1380, listeners::world_post_simulation(Ptr)))
        .post_simulation()
        .run()
        .assert_same();
}

#[test]
fn notify_integrate_listeners() {
    Diff::new(entry!(
        0x00d0_1440,
        listeners::world_post_integrate(Ptr, u32)
    ))
    .world_event(INTEGRATE_LISTENERS, POST, 2)
    .run()
    .assert_same();
}

#[test]
fn notify_collide_listeners() {
    Diff::new(entry!(0x00d0_14f0, listeners::world_post_collide(Ptr, u32)))
        .world_event(COLLIDE_LISTENERS, POST, 2)
        .run()
        .assert_same();
}

#[test]
fn notify_island_integrate_listeners() {
    Diff::new(entry!(
        0x00d0_15a0,
        listeners::world_island_post_integrate(Ptr, u32, u32)
    ))
    .world_event(ISLAND_INTEGRATE_LISTENERS, POST, 3)
    .run()
    .assert_same();
}

#[test]
fn notify_island_collide_listeners() {
    Diff::new(entry!(
        0x00d0_1650,
        listeners::world_island_post_collide(Ptr, u32, u32)
    ))
    .world_event(ISLAND_COLLIDE_LISTENERS, POST, 3)
    .run()
    .assert_same();
}

#[test]
fn notify_impulse_listeners() {
    Diff::new(entry!(
        0x00d0_1700,
        listeners::world_contact_impulse_limit_breached(Ptr, u32, u32)
    ))
    .world_event(IMPULSE_LISTENERS, BREACHED, 3)
    .run()
    .assert_same();
}

#[test]
fn notify_simulation_listeners() {
    Diff::new(entry!(
        0x00d0_17b0,
        listeners::world_inactive_entity_moved(Ptr, u32)
    ))
    .world_event(SIMULATION_LISTENERS, INACTIVE_ENTITY_MOVED_WORLD, 2)
    .run()
    .assert_same();
}

#[test]
fn constraint_changes() {
    Diff::new(entry!(0x00d8_5d90, listeners::constraint_added(Ptr)))
        .constraint_event(ADDED, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_5e40, listeners::constraint_removed(Ptr)))
        .constraint_event(REMOVED, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_5ef0, listeners::constraint_deleted(Ptr)))
        .constraint_event(DELETED_SLOT, false)
        .run()
        .assert_same();
}

#[test]
fn constraint_damage() {
    Diff::new(entry!(0x00d8_5fa0, listeners::constraint_broken(u32)))
        .constraint_event(BROKEN, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_6050, listeners::constraint_repaired(u32)))
        .constraint_event(REPAIRED, true)
        .run()
        .assert_same();
}

const PAIR_KIND: u32 = WORD;
const OWNER_OFFSET: u32 = PAIR_KIND + 1;
const OBJECT_OFFSET: u32 = 0x10;
const PAIR_CALLBACK: u32 = 0x00fb_24a0;
const PHANTOM_HANDLE: u8 = 2;
const BORDER_HANDLE: u8 = 3;
const PAIR_ADDED: u32 = 0x1c;
const PAIR_REMOVED: u32 = 0x24;
const SWAP_PAIR: u32 = 4;
const REPLACE_SECOND: u32 = 5;

fn pair_handle(e: &mut Engine, slot: u32, kind: u8) -> u32 {
    const TO_OWNER: u8 = 0x20;
    const TO_HANDLE: u8 = 8;
    const BLOCK_BYTES: u32 = 0x20 + OBJECT_OFFSET + WORD;
    let listener = object(e, BLOCK_BYTES, &[(slot, PAIR_CALLBACK)], &[]);
    let owner = listener + u32::from(TO_OWNER);
    let handle = owner + u32::from(TO_HANDLE);
    e.mem.set_u8(handle + PAIR_KIND, kind);
    e.mem
        .set_u8(handle + OWNER_OFFSET, TO_HANDLE.wrapping_neg());
    e.mem.set_u8(owner + OBJECT_OFFSET, TO_OWNER.wrapping_neg());
    handle
}

#[test]
fn phantom_pair_added() {
    Diff::new(entry!(0x00d0_1fc0, listeners::phantom_pair_added(Ptr, u32)))
        .pair_event(PHANTOM_HANDLE, PAIR_ADDED)
        .run()
        .assert_same();
}

#[test]
fn phantom_pair_removed() {
    Diff::new(entry!(
        0x00d0_2020,
        listeners::phantom_pair_removed(Ptr, u32)
    ))
    .pair_event(PHANTOM_HANDLE, PAIR_REMOVED)
    .run()
    .assert_same();
}

#[test]
fn border_pair_added() {
    Diff::new(entry!(0x00d0_2080, listeners::border_pair_added(Ptr, u32)))
        .pair_event(BORDER_HANDLE, PAIR_ADDED)
        .run()
        .assert_same();
}

#[test]
fn border_pair_removed() {
    Diff::new(entry!(
        0x00d0_20f0,
        listeners::border_pair_removed(Ptr, u32)
    ))
    .pair_event(BORDER_HANDLE, PAIR_REMOVED)
    .run()
    .assert_same();
}
