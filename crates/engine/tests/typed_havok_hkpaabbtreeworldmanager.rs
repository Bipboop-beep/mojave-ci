//! Exercise the rest of hkpAABBTreeWorldManager at both precisions.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::hkpaabbtreeworldmanager;
use std::cell::RefCell;
use std::rc::Rc;

fn map_globals(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn manager(e: &mut Engine) -> u32 {
    e.mem.alloc(0x80)
}

fn returning(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| Ret {
        eax: value,
        ..Ret::default()
    });
}

const AABB_TREE_REMOVE: u32 = 0x00d9_c7d0;
const GET_TREE_DATA: u32 = 0x00d0_83e0;

fn entity(e: &mut Engine) -> u32 {
    e.mem.alloc(0x60)
}

fn manager_with_entities(e: &mut Engine, entities: &[u32]) -> u32 {
    let mgr = manager(e);
    e.mem.set_u8(mgr + 0x24, 1);
    let items: Vec<u32> = entities.iter().map(|entity| entity + 0x10).collect();
    set_active_list(e, mgr, &items, items.len() as u32);
    mgr
}

fn nothing(e: &mut Engine, addr: u32) {
    e.register_double(addr, |_, _| Ret::default());
}

fn set_active_list(e: &mut Engine, mgr: u32, items: &[u32], capacity_word: u32) {
    let data = put_words(e, items);
    e.mem.set_u32(mgr + 0x44, data);
    e.mem.set_u32(mgr + 0x48, items.len() as u32);
    e.mem.set_u32(mgr + 0x4c, capacity_word);
}

fn put_words(e: &mut Engine, words: &[u32]) -> u32 {
    let at = e.mem.alloc(4 * words.len() as u32 + 4);
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *word);
    }
    at
}

const AABB_TREE_CAST_RAY: u32 = 0x00d1_bd00;
const KD_TREE_CAST_RAY: u32 = 0x00d9_8ca0;
const MONITOR_SLOT: u32 = 0x0126_835c;
const RAY_COLLECTOR_CONSTRUCT: u32 = 0x00d9_a040;
const TLS_GET_VALUE: u32 = 0x00fd_f044;

type Words = Rc<RefCell<Vec<u32>>>;

fn monitor_stream(e: &mut Engine, room: bool) -> u32 {
    let stream = e.mem.alloc(0x400);
    e.mem.set_u32(stream + 4, stream + 0x40);
    e.mem
        .set_u32(stream + 0xc, stream + if room { 0x3f0 } else { 0x40 });
    e.mem.set_u32(MONITOR_SLOT, 5);
    e.register_double(TLS_GET_VALUE, move |_, a| {
        assert_eq!(a[0], 5);
        Ret {
            eax: stream,
            ..Ret::default()
        }
    });
    stream
}

fn ray_setup(e: &mut Engine) -> (u32, u32) {
    let ray = e.mem.alloc(0x20);
    let mgr = manager(e);
    e.mem.set_u32(mgr + 0x10, 0x7000);
    e.mem.set_u32(mgr + 0xc, 0x8000);
    e.mem.set_u8(mgr + 0x24, 1);
    (mgr, ray)
}

const OWNER_ACTIVITY_STATE: u32 = 0x00c9_bff0;

fn scan_setup(e: &mut Engine, flags: &[u8], inactive: &[usize]) -> Vec<u32> {
    let items: Vec<u32> = flags
        .iter()
        .map(|flag| {
            let item = e.mem.alloc(0x40);
            e.mem.set_u8(item + 0x18, *flag);
            item
        })
        .collect();
    let down: Vec<u32> = inactive.iter().map(|i| items[*i]).collect();
    e.register_double(OWNER_ACTIVITY_STATE, move |e, a| {
        e.mem.set_u8(a[1], if down.contains(&a[0]) { 0 } else { 2 });
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    items
}

const MEMORY_ROUTER: u32 = 0x00c8_5750;
const SET_TREE_DATA: u32 = 0x00d0_8400;

fn install_router(e: &mut Engine) -> Router {
    install_router_with(e, 0x16, 0)
}

struct Router {
    router: u32,
    allocator: u32,
}

fn install_router_with(e: &mut Engine, granted: u32, fail_size: u32) -> Router {
    let table = e.mem.alloc(0x20);
    for (slot, double) in [
        (4, TAKE),
        (8, FREE_BLOCK),
        (0xc, TAKE_SIZED),
        (0x10, FREE_DATA),
    ] {
        e.mem.set_u32(table + slot, double);
    }
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, table);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.register_double(TAKE, move |e, a| Ret {
        eax: if a[1] == fail_size {
            0
        } else {
            e.mem.alloc(a[1])
        },
        ..Ret::default()
    });
    e.register_double(TAKE_SIZED, move |e, a| {
        let wanted = e.mem.u32(a[1]);
        e.mem.set_u32(a[1], granted);
        Ret {
            eax: e.mem.alloc(wanted),
            ..Ret::default()
        }
    });
    nothing(e, FREE_BLOCK);
    nothing(e, FREE_DATA);
    Router { router, allocator }
}

const FREE_BLOCK: u32 = 0x0900_0002;
const FREE_DATA: u32 = 0x0900_0004;
const TAKE: u32 = 0x0900_0001;
const TAKE_SIZED: u32 = 0x0900_0003;
const KD_TREE_DESTRUCT: u32 = 0x00d9_7850;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;
const WORLD_REMOVE_LISTENERS: [u32; 4] = [0x00c9_17a0, 0x00c9_17f0, 0x00c9_1840, 0x00c9_18e0];

fn destruction_setup(e: &mut Engine) -> u32 {
    for remove in WORLD_REMOVE_LISTENERS {
        nothing(e, remove);
    }
    nothing(e, KD_TREE_DESTRUCT);
    nothing(e, SEMAPHORE_DESTRUCT);
    nothing(e, MAP_CLEAR_AND_DEALLOCATE);
    nothing(e, TREE_DELETE);
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(table, TREE_DELETE);
    let inactive = e.mem.alloc(0x10);
    e.mem.set_u32(inactive, table);
    let mgr = manager(e);
    let world = e.mem.alloc(0x100);
    e.mem.set_u32(mgr + 0x28, world);
    e.mem.set_u32(mgr + 0xc, inactive);
    e.mem.set_u32(mgr + 0x10, 0x7000);
    e.mem.set_u32(mgr + 0x3c, 0x7100);
    e.mem.set_u32(mgr + 0x6c, 0x7200);
    set_active_list(e, mgr, &[1, 2, 3], 3);
    mgr
}

const TREE_DELETE: u32 = 0x0900_0014;
const AABB_TREE_INSERT_ALL: u32 = 0x00d9_ce50;
const BOUNDS_W: u32 = 0x0101_1d78;
const RECIPROCAL_FILL: u32 = 0x010c_7170;
const UNSIGNED_BIAS: u32 = 0x0109_9378;

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(addr + 4 * lane as u32, value);
    }
}

type Vec4 = [f32; 4];

const SHAPE_AABB: u32 = 0x0900_0010;

fn box_collidable(e: &mut Engine, min: [u32; 3], max: [u32; 3]) -> u32 {
    let collidable = e.mem.alloc(0x60);
    for (i, value) in min.into_iter().enumerate() {
        e.mem.set_u32(collidable + 0x20 + 4 * i as u32, value);
    }
    for (i, value) in max.into_iter().enumerate() {
        e.mem.set_u32(collidable + 0x30 + 4 * i as u32, value);
    }
    collidable
}

fn install_insert_all(e: &mut Engine, seen: &Words, block: &Words) {
    let seen = Rc::clone(seen);
    let block = Rc::clone(block);
    e.register_double(AABB_TREE_INSERT_ALL, move |e, a| {
        let count = a[3];
        seen.borrow_mut().extend(read_words(e, a[1], 8 * count));
        seen.borrow_mut().extend(read_words(e, a[2], count));
        let handles = e.mem.alloc(2 * count + 2);
        for i in 0..count {
            e.mem.set_u16(handles + 2 * i, 0x11 * (i as u16 + 1));
        }
        block.borrow_mut().push(handles);
        e.mem.set_u32(a[4], handles);
        e.mem.set_u32(a[4] + 4, count);
        e.mem.set_u32(a[4] + 8, 4);
        Ret::default()
    });
}

fn set_bound_constants(e: &mut Engine) {
    e.mem.set_f32(UNSIGNED_BIAS, 4_294_967_296.0);
    e.mem.set_f32(BOUNDS_W, 2.5);
    e.mem.set_f32(RECIPROCAL_FILL + 12, 1.0);
}

fn set_bounds(e: &mut Engine, world: u32) {
    let data = e.mem.alloc(0x80);
    store_vec(e, data + 0x20, [1.375, -2.625, 3.1875, 0.5]);
    store_vec(e, data + 0x40, [2.3, 3.7, 7.1, 99.7]);
    e.mem.set_u32(world + 0x78, data);
}

fn read_words(e: &Engine, at: u32, count: u32) -> Vec<u32> {
    (0..count).map(|i| e.mem.u32(at + 4 * i)).collect()
}

const BUILD_TREE: u32 = 0x00d9_db30;
const KD_INFO_CONSTRUCT: u32 = 0x00d9_76d0;
const KD_TREE_CONSTRUCT: u32 = 0x00d9_7970;
const KD_TREE_RESET: u32 = 0x00d9_78d0;
const PROJECT_PRIMITIVES: u32 = 0x00d9_dab0;
const SOURCE_CONSTRUCT: u32 = 0x00d9_df50;
const SOURCE_COUNT: u32 = 0x00d9_e000;

fn build_setup(e: &mut Engine, size: u32) -> (u32, u32, u32) {
    let world = empty_world(e);
    let mgr = manager(e);
    e.mem.set_u32(mgr + 0x30, 0x7000);
    e.mem.set_u32(mgr + 0x28, world);
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 4, size);
    (mgr, world, array)
}

fn install_build_doubles(e: &mut Engine) {
    nothing(e, SOURCE_CONSTRUCT);
    returning(e, SOURCE_COUNT, 5);
    nothing(e, KD_INFO_CONSTRUCT);
    nothing(e, KD_TREE_RESET);
    returning_this(e, KD_TREE_CONSTRUCT);
    nothing(e, PROJECT_PRIMITIVES);
    nothing(e, BUILD_TREE);
}

fn empty_world(e: &mut Engine) -> u32 {
    let world = e.mem.alloc(0x120);
    let fixed = island(e, &[]);
    e.mem.set_u32(world + 0x20, fixed);
    give_world_object(e, world);
    world
}

fn returning_this(e: &mut Engine, addr: u32) {
    e.register_double(addr, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
}

fn give_world_object(e: &mut Engine, world: u32) {
    let table = e.mem.alloc(0x50);
    e.mem.set_u32(table + 0x40, WORLD_OBJECT_FILL);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, table);
    e.mem.set_u32(world + 0x58, object);
    let data = e.mem.alloc(0x80);
    e.mem.set_u32(world + 0x78, data);
    nothing(e, WORLD_OBJECT_FILL);
}

fn island(e: &mut Engine, entities: &[u32]) -> u32 {
    let island = e.mem.alloc(0x60);
    let list = put_words(e, entities);
    e.mem.set_u32(island + 0x48, list);
    e.mem.set_u32(island + 0x4c, entities.len() as u32);
    island
}

const WORLD_OBJECT_FILL: u32 = 0x0900_0011;
const AABB_TREE_CONSTRUCT: u32 = 0x00d9_c180;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
const WORLD_ADD_LISTENERS: [u32; 4] = [0x00c9_3820, 0x00c9_3860, 0x00c9_38a0, 0x00c9_3920];
const SIGNALLING_NAN: u32 = 0x7fa0_0000;

fn construction_setup(e: &mut Engine) -> (u32, u32) {
    nothing(e, MAP_RESERVE);
    returning_this(e, SEMAPHORE_CONSTRUCT);
    returning_this(e, AABB_TREE_CONSTRUCT);
    for add in WORLD_ADD_LISTENERS {
        nothing(e, add);
    }
    let world = e.mem.alloc(0x100);
    let data = e.mem.alloc(0x80);
    e.mem.set_u32(world + 0x78, data);
    (world, data)
}

const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

fn empty_word_array(e: &mut Engine) -> u32 {
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    array
}

fn gathering_world(e: &mut Engine) -> (u32, Vec<u32>) {
    let ents: Vec<u32> = (0..11).map(|_| entity(e)).collect();
    let world = e.mem.alloc(0x120);
    let active = [island(e, &ents[0..2]), island(e, &ents[2..3])];
    let list = put_words(e, &active);
    e.mem.set_u32(world + 0x28, list);
    e.mem.set_u32(world + 0x2c, 2);
    let listed = [ents[3], ents[4], ents[5]];
    for (ent, shape) in listed.iter().zip([0x11u32, 0, 0x33]) {
        e.mem.set_u32(ent + 0x10, shape);
    }
    let entity_list = put_words(e, &listed);
    e.mem.set_u32(world + 0x110, entity_list);
    e.mem.set_u32(world + 0x114, 3);
    let inactive = [island(e, &ents[6..7]), island(e, &ents[7..8])];
    let list = put_words(e, &inactive);
    e.mem.set_u32(world + 0x34, list);
    e.mem.set_u32(world + 0x38, 2);
    let fixed = island(e, &ents[8..11]);
    e.mem.set_u32(world + 0x20, fixed);
    e.mem.set_u32(world + 0x24, ents[9]);
    (world, ents)
}

fn install_reserve_more(e: &mut Engine) {
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let wanted = (capacity * 2).max(4);
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let block = e.mem.alloc(wanted * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(block + byte, value);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, wanted);
        Ret::default()
    });
}

const MAP_CLEAR: u32 = 0x00cb_1a60;

fn install_tree_data(e: &mut Engine) {
    nothing(e, SET_TREE_DATA);
    nothing(e, MAP_CLEAR);
}

const MAP_GET: u32 = 0x00cb_1980;
const MAP_INSERT: u32 = 0x00cb_1870;

fn install_map(e: &mut Engine, present: Vec<u32>) {
    e.register_double(MAP_GET, move |e, a| {
        assert_eq!(e.mem.u32(a[2]), a[1]);
        Ret {
            eax: u32::from(!present.contains(&a[1])),
            ..Ret::default()
        }
    });
    nothing(e, MAP_INSERT);
}

const AABB_TREE_INSERT: u32 = 0x00d9_c610;
const QUEUE_ADD_JOB: u32 = 0x00d0_4b50;
const QUEUE_FINISH: u32 = 0x00d0_51b0;
const SEMAPHORE_WAIT: u32 = 0x00d0_4380;
const FINISH_TREE: u32 = 0x00d9_d950;
const POOL_PROCESS: u32 = 0x0900_0012;
const POOL_WAIT: u32 = 0x0900_0013;

// Match the translation's run_distributed fixture. A full monitor buffer keeps
// host timestamps out of the comparison. The call trace includes both frees.
fn build_args(e: &mut Engine, size: u32) -> Vec<u32> {
    map_globals(e);
    let router = install_router(e);
    install_build_doubles(e);
    let (mgr, world, array) = build_setup(e, size);
    if size == 3 {
        let slot = e.mem.alloc(4);
        return args![mgr, slot, array, world, 0u32, 0u32].to_vec();
    }
    monitor_stream(e, false);
    let data = e.mem.alloc(0x100);
    e.mem.set_u32(array, data);
    e.mem.set_u32(world + 0x78, 0x444);
    let sync = e.mem.alloc(0x10);
    e.mem.set_u32(mgr + 0x3c, sync);
    e.mem.set_u32(mgr + 0x34, 0x222);
    e.mem.set_u32(mgr + 0x6c, 0x333);
    let tree = e.mem.alloc(0x40);
    for (offset, value) in [
        (0, 0xa0),
        (0x10, 0xa1),
        (0x14, 0xa2),
        (0x18, 0xa3),
        (0x1c, 0xa4),
    ] {
        e.mem.set_u32(tree + offset, value);
    }
    let slot = put_words(e, &[tree]);
    let table = e.mem.alloc(0x20);
    e.mem.set_u32(table + 0xc, POOL_PROCESS);
    e.mem.set_u32(table + 0x10, POOL_WAIT);
    let pool = put_words(e, &[table]);
    let queue = 0x5000u32;
    let blocks = Rc::new(RefCell::new(Vec::new()));
    let submitted = Rc::clone(&blocks);
    e.register_double(QUEUE_ADD_JOB, move |e, a| {
        assert_eq!(size, 32);
        assert_eq!((a[0], a[2]), (queue, 0));
        let job = a[1];
        assert_eq!(e.mem.bytes(job, 3), [6, 3, 1]);
        assert_eq!(e.mem.u32(job + 4), 0xffff_0060);
        assert_eq!(e.mem.u32(job + 0x14), sync);
        assert_eq!(e.mem.u32(sync), 4);
        assert_eq!(e.mem.u32(job + 0x50), data);
        submitted
            .borrow_mut()
            .extend([e.mem.u32(job + 0x30), e.mem.u32(job + 0x34)]);
        Ret::default()
    });
    for (addr, expected) in [
        (POOL_PROCESS, vec![pool, queue, 3]),
        (QUEUE_FINISH, vec![queue]),
        (POOL_WAIT, vec![pool]),
        (SEMAPHORE_WAIT, vec![0x333]),
    ] {
        e.register_double(addr, move |_, a| {
            assert_eq!(a, expected);
            Ret::default()
        });
    }
    let completed = Rc::clone(&blocks);
    e.register_double(FINISH_TREE, move |_, a| {
        assert_eq!(&a[..2], &[tree, size]);
        assert_eq!(&a[2..], completed.borrow().as_slice());
        Ret::default()
    });
    e.register_double(FREE_DATA, move |_, a| {
        // 0x16 bytes granted, rounded down to five words, released in reverse order.
        assert_eq!(
            a,
            [router.allocator, blocks.borrow_mut().pop().unwrap(), 20]
        );
        Ret::default()
    });
    args![mgr, slot, array, world, queue, pool].to_vec()
}

mod dispatch_ops {
    use super::*;
    #[test]
    fn removes_a_listed_collidable_by_moving_the_last_one_in() {
        Diff::new(entry!(
            0x00d0_8570,
            hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let handle: u32 = 7;

            map_globals(e);

            returning(e, GET_TREE_DATA, handle);
            nothing(e, AABB_TREE_REMOVE);
            let entities: Vec<u32> = (0..3).map(|_| entity(e)).collect();
            let mgr = manager_with_entities(e, &entities);
            e.mem.set_u32(mgr + 0xc, 0x1234);
            args![mgr, entities[case.word(0) as usize]].to_vec()
        })
        .goes_by_address(&[0x00d0_83e0])
        .run()
        .assert_same();
    }

    #[test]
    fn cast_ray() {
        Diff::new(entry!(
            0x00d0_85e0,
            hkpaabbtreeworldmanager::cast_ray(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[0x00d9_a040, 0x00d1_bd00])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_globals(e);

            monitor_stream(e, false);
            let (mgr, ray) = ray_setup(e);
            let filter_source = if case.word(0) == 0 {
                0
            } else {
                e.mem.alloc(0x20)
            };

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            nothing(e, RAY_COLLECTOR_CONSTRUCT);
            let kd_seen = Rc::clone(&seen);
            e.register_double(KD_TREE_CAST_RAY, move |e, a| {
                let slot_value = e.mem.u32(a[0]);
                let object = a[4];
                kd_seen.borrow_mut().push(slot_value);
                for field in [0, 4, 8, 0xc, 0x10, 0x14] {
                    kd_seen.borrow_mut().push(e.mem.u32(object + field));
                }
                Ret::default()
            });
            nothing(e, AABB_TREE_CAST_RAY);
            args![mgr, ray, filter_source, 0x9999u32].to_vec()
        })
        .goes_by_address(&[0x00d9_8ca0])
        .run()
        .assert_same();
    }

    #[test]
    fn scan_active_list_and_get_inactivated() {
        Diff::new(entry!(
            0x00d0_8800,
            hkpaabbtreeworldmanager::scan_active_list_and_get_inactivated(Ptr, u32) -> bool
        ))
        .goes_by_address(&[0x00c9_bff0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            map_globals(e);

            let items = scan_setup(e, &[1, 1, 0, 1, 1], &[1, 3]);
            let mgr = manager(e);
            set_active_list(e, mgr, &items, 5);
            // Full scan, clamped cursor, cursor exhaustion, and zero budget.
            let (full, cursor, budget) =
                [(1, 0, 0), (0, 10, 2), (0, 1, 3), (0, 4, 0)][case.word(0) as usize];
            e.mem.set_u8(mgr + 0x5c, full);
            e.mem.set_u32(mgr + 0x60, cursor);
            e.mem.set_u32(mgr + 0x64, budget);
            let out = e.mem.alloc(0x10);
            let out_data = e.mem.alloc(0x20);
            e.mem.set_u32(out, out_data);
            args![mgr, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_tree_world_manager_destruct() {
        Diff::new(entry!(
            0x00d0_8e80,
            hkpaabbtreeworldmanager::hkp_aabb_tree_world_manager_destruct(Ptr)
        ))
        .family(&engine_typed::crt::CRT)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            map_globals(e);

            install_router(e);
            let mgr = destruction_setup(e);
            if case.word(0) == 0 {
                e.mem.set_u32(mgr + 0x10, 0);
            }
            args![mgr].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_17a0,
            0x00c9_17f0,
            0x00c9_1840,
            0x00c9_18e0,
            0x00cb_1a90,
            0x00d0_4370,
            0x00d9_7850,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn build_inactive_tree() {
        const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
        Diff::new(entry!(
            0x00d0_9020,
            hkpaabbtreeworldmanager::build_inactive_tree(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            map_globals(e);

            let router = install_router(e);
            monitor_stream(e, false);
            nothing(e, SET_TREE_DATA);
            set_bound_constants(e);
            let mgr = manager(e);
            let world = e.mem.alloc(0x100);
            set_bounds(e, world);
            e.mem.set_u32(mgr + 0x28, world);
            e.mem.set_u32(mgr + 0xc, 0x5000);
            let region = e.mem.alloc(0x400);
            e.mem.set_u32(router.router, region);
            let ordered = box_collidable(
                e,
                [0x0100_0001, 20, 0x0100_0003],
                [0x0100_0005, 60, 0x0100_0007],
            );
            let unordered = box_collidable(e, [100, 0, 0], [50, 0, 0]);
            let negative = box_collidable(
                e,
                [0xffff_ff81, 0x8000_0001, 0xc000_0003],
                [0xffff_ffff, 0x8000_0081, 0xc000_0083],
            );
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x1c, SHAPE_AABB);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, table);
            e.mem.set_u32(unordered, shape);
            e.mem.set_u32(unordered + 8, 0x777);
            e.register_double(SHAPE_AABB, |e, a| {
                for i in 0..8 {
                    e.mem.set_u32(a[3] + 4 * i, 0xa000_0000 + i);
                }
                Ret::default()
            });
            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let handles: Words = Rc::new(RefCell::new(Vec::new()));
            install_insert_all(e, &seen, &handles);
            let array = e.mem.alloc(0x10);
            let data = put_words(e, &[ordered, unordered, negative]);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, case.word(0));
            args![mgr, array, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00d0_8400, 0x00d9_ce50])
        .run()
        .assert_same();
    }

    #[test]
    fn build_kd_tree() {
        Diff::new(entry!(
            0x00d0_94a0,
            hkpaabbtreeworldmanager::build_kd_tree(Ptr, u32, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[3, 31, 32])])
        .setup(|e, case| build_args(e, case.word(0)))
        .goes_by_address(&[QUEUE_ADD_JOB, QUEUE_FINISH, SEMAPHORE_WAIT, FINISH_TREE])
        .goes_by_address(&[
            0x00c8_5750,
            0x00d9_76d0,
            0x00d9_7970,
            0x00d9_dab0,
            0x00d9_db30,
            SOURCE_CONSTRUCT,
            0x00d9_e000,
        ])
        .goes_by_address(&[0x00d9_78d0])
        .run()
        .assert_same();
    }
}

mod service_ops {
    use super::*;
    #[test]
    fn hkp_aabb_tree_world_manager_construct() {
        Diff::new(entry!(
            0x00d0_8cf0,
            hkpaabbtreeworldmanager::hkp_aabb_tree_world_manager_construct(Ptr, u32, u32, f32) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[Input::F32Swept(SIGNALLING_NAN)])
        .setup(|e, case| {
            map_globals(e);

            install_router(e);
            let (world, _data) = construction_setup(e);
            let mgr = manager(e);
            e.mem.set_u8(mgr + 0x5c, 9);
            e.mem.set_u8(mgr + 0x68, 9);
            e.mem.set_u32(mgr + 0x48, 9);
            args![mgr, world, 0u32, case.f32(0)].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_3820,
            0x00c9_3860,
            0x00c9_38a0,
            0x00c9_3920,
            0x00d0_4350,
            0x00d0_8560, 0x00d9_c180])
        .goes_by_address(&[0x00cb_1fe0])
        .run()
        .assert_same();
    }
}

mod link_ops {
    use super::*;
    #[test]
    fn gathers_the_active_islands_and_the_world_entities() {
        Diff::new(entry!(
            0x00d0_8ac0,
            hkpaabbtreeworldmanager::gathers_the_active_islands_and_the_world_entities(u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_globals(e);

            install_router(e);
            install_reserve_more(e);
            let (world, _ents) = gathering_world(e);
            e.mem.set_u32(world + 0x2c, case.word(0));
            let array = empty_word_array(e);
            args![array, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn gathers_the_inactive_islands_and_the_fixed_island() {
        Diff::new(entry!(
            0x00d0_8b90,
            hkpaabbtreeworldmanager::gathers_the_inactive_islands_and_the_fixed_island(u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_globals(e);

            install_router(e);
            install_reserve_more(e);
            let (world, _ents) = gathering_world(e);
            e.mem.set_u32(world + 0x38, case.word(0));
            let array = empty_word_array(e);
            args![array, world].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn full_build() {
        Diff::new(entry!(
            0x00d0_9df0,
            hkpaabbtreeworldmanager::full_build(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_globals(e);

            install_router(e);
            monitor_stream(e, false);
            install_reserve_more(e);
            install_build_doubles(e);
            install_tree_data(e);
            let (world, _ents) = gathering_world(e);
            e.mem.set_u32(world + 0x2c, case.word(0));
            give_world_object(e, world);
            let mgr = manager(e);
            e.mem.set_u32(mgr + 0x28, world);
            e.mem.set_u32(mgr + 0x48, 7);
            args![mgr, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00d0_8400,
            0x00d0_8550,
            0x00d0_8ac0,
            0x00d0_8b90,
            0x00d0_99a0,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn update_from_world() {
        Diff::new(entry!(
            0x00d0_a060,
            hkpaabbtreeworldmanager::update_from_world(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_globals(e);

            let router = install_router(e);
            monitor_stream(e, false);
            install_build_doubles(e);
            install_tree_data(e);
            let world = empty_world(e);
            let region = e.mem.alloc(0x400);
            e.mem.set_u32(router.router, region);
            let mgr = manager(e);
            e.mem.set_u32(mgr + 0x28, world);
            e.mem.set_u8(mgr + 0x2c, case.word(0) as u8);
            nothing(e, 0x00d0_9df0);
            nothing(e, 0x00d0_99d0);
            args![mgr, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00d0_9df0, 0x00d0_99d0])
        .run()
        .assert_same();
    }
}

fn key_args(e: &mut Engine, key: u32) -> Vec<u32> {
    map_globals(e);

    install_router(e);
    install_map(e, vec![0x5555]);
    let mgr = manager(e);
    args![mgr, key].to_vec()
}

mod callback_ops {
    use super::*;
    #[test]
    fn inserts_an_absent_key_with_the_value_one() {
        Diff::new(entry!(
            0x00d0_8940,
            hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_one(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x4444, 0x5555])])
        .setup(|e, case| key_args(e, case.word(0)))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1980])
        .goes_by_address(&[0x00cb_1870])
        .run()
        .assert_same();
    }

    #[test]
    fn inserts_an_absent_key_with_the_value_minus_one() {
        Diff::new(entry!(
            0x00d0_8980,
            hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_minus_one(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x4444, 0x5555])])
        .setup(|e, case| key_args(e, case.word(0)))
        .goes_by_address(&[0x00c8_5750, 0x00cb_1980])
        .goes_by_address(&[0x00cb_1870])
        .run()
        .assert_same();
    }
}

fn island_args(e: &mut Engine, enabled: u32) -> Vec<u32> {
    map_globals(e);

    install_router(e);
    install_map(e, vec![]);
    let mgr = manager(e);
    let ents: Vec<u32> = (0..3).map(|_| entity(e)).collect();
    for (ent, flag) in ents.iter().zip([1u8, 0, 1]) {
        e.mem.set_u8(ent + 0x10 + 0x18, flag);
    }
    let isl = island(e, &ents);
    e.mem.set_u8(mgr + 0x24, enabled as u8);
    e.mem.set_u8(mgr + 0x68, 5);
    args![mgr + 0x1c, isl].to_vec()
}

mod patching_ops {
    use super::*;
    #[test]
    fn records_the_flagged_collidables_with_minus_one() {
        Diff::new(entry!(
            0x00d0_89f0,
            hkpaabbtreeworldmanager::records_the_flagged_collidables_with_minus_one(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Flag])
        .setup(|e, case| island_args(e, case.word(0)))
        .goes_by_address(&[MEMORY_ROUTER, MAP_GET, 0x00d0_8940, 0x00d0_8980])
        .run()
        .assert_same();
    }

    #[test]
    fn records_the_flagged_collidables_with_one() {
        Diff::new(entry!(
            0x00d0_8a40,
            hkpaabbtreeworldmanager::records_the_flagged_collidables_with_one(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Flag])
        .setup(|e, case| island_args(e, case.word(0)))
        .goes_by_address(&[MEMORY_ROUTER, MAP_GET, 0x00d0_8940, 0x00d0_8980])
        .run()
        .assert_same();
    }
}

mod agent_ops {
    use super::*;
    #[test]
    fn incremental_build() {
        Diff::new(entry!(
            0x00d0_99d0,
            hkpaabbtreeworldmanager::incremental_build(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            map_globals(e);

            let router = install_router(e);
            monitor_stream(e, false);
            install_build_doubles(e);
            install_tree_data(e);
            let world = empty_world(e);
            let region = e.mem.alloc(0x400);
            e.mem.set_u32(router.router, region);
            let items = scan_setup(e, &[1, 1, 0], &[1]);
            let mgr = manager(e);
            e.mem.set_u8(mgr + 0x24, 1);
            e.mem.set_u32(mgr + 0x28, world);
            e.mem.set_u32(mgr + 0xc, 0x5000);
            set_active_list(e, mgr, &items, 3);

            e.mem.set_u8(mgr + 0x69, case.word(0) as u8);
            e.mem.set_u8(mgr + 0x5c, 1);

            let table = e.mem.alloc(0x40);
            e.mem.set_u32(table + 0x1c, SHAPE_AABB);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(shape, table);
            e.mem.set_u32(items[1], shape);
            e.mem.set_u32(items[1] + 8, 0x777);
            nothing(e, SHAPE_AABB);
            returning(e, AABB_TREE_INSERT, 0xabcd_1234);
            nothing(e, AABB_TREE_REMOVE);

            let key_1 = e.mem.alloc(0x40);
            e.mem.set_u8(key_1 + 0x18, 1);
            let key_3 = e.mem.alloc(0x40);
            let slots = put_words(
                e,
                &[0xffff_ffff, 0, key_1, 1, 0xffff_ffff, 0, key_3, 0xffff_ffff],
            );
            e.mem.set_u32(mgr + 0x50, slots);
            e.mem
                .set_u32(mgr + 0x58, if case.word(0) == 0 { u32::MAX } else { 3 });
            e.register_double(GET_TREE_DATA, move |_, a| Ret {
                eax: if a[0] == key_1 { 5 } else { 0xffff },
                ..Ret::default()
            });
            args![mgr, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00d0_83e0,
            0x00d0_8400,
            0x00d0_8550,
            0x00d0_8800,
            0x00d0_8c90,
            0x00d0_99a0,
            0x00d9_c7d0,
            0x00d9_c610,
        ])
        .run()
        .assert_same();
    }
}
